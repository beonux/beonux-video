// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sound of a film.

use beonux_common::handover::words::{Piece, Samples, Sound};
use beonux_common::handover::Reader;

use crate::picture::SPARE;
use crate::sink::{part, Sink};

/// The bytes of one value.
const VALUE: usize = 4;

/// What the window can play, as GStreamer names it.
pub fn caps() -> gst::Caps {
    gst::Caps::builder("audio/x-raw")
        .field("format", "F32LE")
        .field("layout", "interleaved")
        .field("rate", gst::IntRange::new(8_000, 384_000))
        .field("channels", gst::IntRange::new(1, 8))
        .build()
}

/// Hands over the sound of a film, in places of `size` bytes.
pub struct Sounds {
    pub reader: Reader,
    pub sink: Sink,
    pub size: usize,
}

/// How many frames of a piece are heard. The times of Ogg and AAC are rounded, so one frame may
/// be too many at the start or at the end, and a song would not go over into the next one.
///
/// `begin` is the time of the piece and `length` how long it says it is. `stop` is the end of
/// the sound.
fn heard(count: usize, rate: u32, begin: u64, length: Option<u64>, stop: Option<u64>) -> usize {
    let frames = |time: u64| {
        let frames = (u128::from(time) * u128::from(rate) + 500_000_000) / 1_000_000_000;
        usize::try_from(frames).unwrap_or(usize::MAX)
    };
    if length.is_some_and(|length| frames(length) == 0) {
        return 0;
    }
    stop.map_or(count, |stop| frames(stop.saturating_sub(begin)).min(count))
}

/// The same for what GStreamer gives, and how fast it plays. At another speed it has put the
/// sound together anew.
fn heard_of(
    sample: &gst::Sample,
    buffer: &gst::BufferRef,
    count: usize,
    rate: u32,
) -> Option<(usize, f64)> {
    let segment = part(sample)?;
    let stop = segment.stop().filter(|_| segment.applied_rate() == 1.0);
    let [length, stop] = [buffer.duration(), stop].map(|time| time.map(gst::ClockTime::nseconds));
    let begin = buffer.pts().map(gst::ClockTime::nseconds);
    let count = begin.map_or(count, |begin| heard(count, rate, begin, length, stop));
    Some((count, segment.applied_rate()))
}

impl Sounds {
    /// Hand over a piece of sound. Nothing when it has not the form of [`caps`], or when the
    /// window is gone.
    pub fn hand(&mut self, sample: &gst::Sample) -> Option<()> {
        let Some((turn, start)) = self.sink.place(sample) else {
            return Some(());
        };
        let form = form(sample.caps()?)?;
        let frame = usize::from(form.channels) * VALUE;
        let most = self.size.checked_div(frame).filter(|&frames| frames > 0)?;
        let (bytes, (count, speed)) = sample.buffer().and_then(|buffer| {
            buffer.map_readable().ok().and_then(|bytes| {
                let heard = heard_of(sample, buffer, bytes.len() / frame, form.rate);
                heard.map(|heard| (bytes, heard))
            })
        })?;
        // At double speed one second of sound holds two seconds of the film.
        let second = 1e9 * speed;
        let mut parts = bytes[..count * frame].chunks(most * frame).enumerate();
        parts.try_for_each(|(number, bytes)| {
            let before = (number * most) as f64 * second / f64::from(form.rate);
            let frames = (bytes.len() / frame) as u32;
            let time = start + before as u64;
            self.send(turn, Sound { frames, ..form }, bytes, time)
        })
    }

    /// Send one part. When the window has begun another turn, it is not wanted any more.
    fn send(&self, turn: u32, sound: Sound, bytes: &[u8], time: u64) -> Option<()> {
        let Some(mut room) = self.reader.room_for_sound(turn, SPARE).ok()? else {
            return Some(());
        };
        let written = room.write(0, bytes);
        let sent = written.and_then(|()| room.send(Piece::Sound(sound), time));
        sent.ok()
    }
}

/// The form of a piece without a length.
fn form(caps: &gst::CapsRef) -> Option<Sound> {
    let form = caps.structure(0)?;
    let number = |name| u32::try_from(form.get::<i32>(name).ok()?).ok();
    Some(Sound {
        samples: Samples::F32,
        channels: u8::try_from(number("channels")?).ok()?,
        rate: number("rate")?,
        frames: 0,
    })
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use beonux_common::handover::{Event, Window};

    use super::*;
    use crate::sink::Turns;
    use crate::support::{next_piece, pair, sample, wait_for_the_end};

    fn sounds() -> (Window, Sounds) {
        let (window, out) = pair();
        let sink = Sink::new(&Turns::new(0, Some(0)));
        (
            window,
            Sounds {
                reader: out.reader,
                sink,
                size: 80,
            },
        )
    }

    fn form(channels: i32) -> gst::Caps {
        let sound = gst::Caps::builder("audio/x-raw").field("format", "F32LE");
        let sound = sound.field("layout", "interleaved").field("rate", 8_000);
        sound.field("channels", channels).build()
    }

    #[test]
    fn a_long_piece_is_handed_over_in_parts() {
        let (mut window, mut sounds) = sounds();
        // 24 frames of two channels, and ten of them have room.
        let given = sample(&form(2), vec![0; 192], Some(200));
        sounds.hand(&given).unwrap();
        for (frames, time) in [(10, 200_000_000), (10, 201_250_000), (4, 202_500_000)] {
            let wanted = Sound {
                samples: Samples::F32,
                channels: 2,
                rate: 8_000,
                frames,
            };
            let (held, seen) = next_piece(&mut window);
            assert_eq!((held.piece(), seen), (Piece::Sound(wanted), time));
        }
    }

    #[test]
    fn a_part_at_double_speed_lasts_twice_as_long_in_the_film() {
        let (mut window, mut sounds) = sounds();
        let mut part = gst::FormattedSegment::<gst::ClockTime>::new();
        part.set_applied_rate(2.0);
        let form = form(2);
        let one = sample(&form, vec![0; 160], Some(200));
        let bytes = one.buffer_owned().unwrap();
        let given = gst::Sample::builder().caps(&form).buffer(&bytes);
        sounds
            .hand(&given.segment(part.upcast_ref()).build())
            .unwrap();
        let first = next_piece(&mut window).1;
        assert_eq!(next_piece(&mut window).1 - first, 2_500_000);
    }

    #[test]
    fn a_frame_too_many_is_not_heard() {
        let ms = 1_000_000;
        // At 1,000 frames a second each frame lasts a millisecond.
        let count = |begin, length: Option<u64>, stop: Option<u64>| {
            heard(10, 1_000, begin * ms, length, stop.map(|stop| stop * ms))
        };
        assert_eq!(count(50, None, None), 10);
        assert_eq!(count(50, Some(1), Some(900)), 0, "it has no length");
        assert_eq!(
            count(50, Some(9 * ms), Some(900)),
            10,
            "that is only rounded"
        );
        assert_eq!(count(50, Some(10 * ms), Some(59)), 9);
        assert_eq!(count(50, None, Some(20)), 0, "it lies after the end");
        assert_eq!(heard(1, u32::MAX, 0, Some(u64::MAX), Some(u64::MAX)), 1);
    }

    #[test]
    fn sound_without_a_time_is_heard_whole() {
        let (mut window, mut sounds) = sounds();
        sounds.hand(&sample(&form(2), vec![0; 16], None)).unwrap();
        assert_eq!(next_piece(&mut window).0.bytes(), 16);
    }

    #[test]
    fn sound_before_the_wanted_place_is_left_out() {
        let (mut window, mut sounds) = sounds();
        let early = sample(&form(2), vec![0; 16], Some(60));
        assert_eq!(sounds.hand(&early), Some(()));
        sounds.reader.end(0).unwrap();
        assert!(matches!(window.hear().unwrap(), Event::End));
    }

    #[test]
    fn sound_of_an_old_turn_is_left_out() {
        let (window, mut sounds) = sounds();
        window.remote().new_turn(1, 0).unwrap();
        wait_for_the_end(&sounds.reader);
        let given = sample(&form(2), vec![0; 192], Some(200));
        assert_eq!(sounds.hand(&given), Some(()));
    }

    #[test]
    fn sound_of_no_known_form_is_not_handed_over() {
        let (_window, mut sounds) = sounds();
        let of = |text: &str| gst::Caps::from_str(text).unwrap();
        for caps in [
            gst::Caps::new_empty(),
            of("audio/x-raw, rate=8000"),
            of("audio/x-raw, rate=8000, channels=300"),
            of("audio/x-raw, channels=2"),
        ] {
            let given = sample(&caps, vec![0; 16], None);
            assert_eq!(sounds.hand(&given), None, "{caps}");
        }
        let buffer = gst::Buffer::from_slice([0; 16]);
        let bytes = gst::FormattedSegment::<gst::format::Bytes>::new();
        let given = gst::Sample::builder().buffer(&buffer);
        assert_eq!(sounds.hand(&given.build()), None, "it has no form");
        let form = form(2);
        let given = gst::Sample::builder().buffer(&buffer).caps(&form);
        let given = given.segment(&bytes).build();
        assert_eq!(sounds.hand(&given), None, "its part has no time");
    }

    #[test]
    fn sound_for_a_window_that_is_gone_is_an_end() {
        let (window, mut sounds) = sounds();
        drop(window);
        wait_for_the_end(&sounds.reader);
        let given = sample(&form(2), vec![0; 16], Some(200));
        assert_eq!(sounds.hand(&given), None);
    }

    #[test]
    fn a_place_must_have_room_for_one_moment() {
        let (_window, mut sounds) = sounds();
        sounds.size = 7;
        let given = sample(&form(2), vec![0; 16], Some(200));
        assert_eq!(sounds.hand(&given), None);
    }
}

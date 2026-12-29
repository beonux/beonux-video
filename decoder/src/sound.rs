// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sound of a film.

use beonux_common::handover::words::{Piece, Samples, Sound};
use beonux_common::handover::Reader;

use crate::picture::SPARE;
use crate::sink::Sink;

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

impl Sounds {
    /// Hand over a piece of sound. Nothing when it has not the form of [`caps`], or when the
    /// window is gone.
    pub fn hand(&mut self, sample: &gst::Sample) -> Option<()> {
        let Some((turn, start)) = self.sink.place(sample) else {
            return Some(());
        };
        let form = form(sample.caps()?)?;
        let frame = usize::from(form.channels) * VALUE;
        let bytes = sample.buffer()?.map_readable().ok()?;
        let most = self.size.checked_div(frame).filter(|&frames| frames > 0)?;
        // At double speed one second of sound holds two seconds of the film.
        let second = 1e9 * sample.segment()?.applied_rate();
        let mut parts = bytes.chunks(most * frame).enumerate();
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
        room.write(0, bytes).ok()?;
        room.send(Piece::Sound(sound), time).ok()
    }
}

/// The form of a piece without a length.
fn form(caps: &gst::CapsRef) -> Option<Sound> {
    let form = caps.structure(0)?;
    Some(Sound {
        samples: Samples::F32,
        channels: u8::try_from(form.get::<i32>("channels").ok()?).ok()?,
        rate: u32::try_from(form.get::<i32>("rate").ok()?).ok()?,
        frames: 0,
    })
}

#[cfg(test)]
mod tests {
    use beonux_common::handover::{Event, Window};

    use super::*;
    use crate::sink::Turns;
    use crate::support::{next_piece, pair, sample};

    fn sounds() -> (Window, Sounds) {
        let (window, out) = pair();
        let sink = Sink::new(&Turns::new(0, Some(0)));
        let (reader, size) = (out.reader, 80);
        (window, Sounds { reader, sink, size })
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
        while sounds.reader.room(0, 0).unwrap().is_some() {}
        let given = sample(&form(2), vec![0; 192], Some(200));
        assert_eq!(sounds.hand(&given), Some(()));
    }

    #[test]
    fn a_place_must_have_room_for_one_moment() {
        let (_window, mut sounds) = sounds();
        sounds.size = 7;
        let given = sample(&form(2), vec![0; 16], Some(200));
        assert_eq!(sounds.hand(&given), None);
    }
}

// SPDX-License-Identifier: MIT OR Apache-2.0
//! The chosen subtitles, on their way to the window.

use std::ops::Range;

use beonux_common::handover::words::{Bytes, Piece};
use beonux_common::handover::Reader;
use beonux_video::ask::{write_line, Line, LINE};
use beonux_video::lines::without_marks;

use crate::sink::Sink;

/// Text that this process hands on. Pictures of words are not among it.
const KINDS: [&str; 4] = [
    "text/x-raw",
    "application/x-ass",
    "application/x-ssa",
    "application/x-subtitle-vtt",
];

/// Words, with marks for their looks or without.
const MARKED: &str = "pango-markup";

/// What the sink of the subtitles takes.
pub fn caps() -> gst::Caps {
    let formats = gst::List::new([MARKED, "utf8"]);
    gst::Caps::builder("text/x-raw")
        .field("format", formats)
        .build()
}

/// Whether these subtitles are text.
pub fn is_text(stream: &gst::Stream) -> bool {
    let caps = stream.caps();
    let kind = caps.as_ref().and_then(|caps| caps.structure(0));
    kind.is_some_and(|kind| KINDS.contains(&kind.name().as_str()))
}

/// Hands the subtitles over.
pub struct Words {
    pub reader: Reader,
    pub sink: Sink,
}

impl Words {
    /// Hand one over. Nothing when the window is gone.
    pub fn hand(&self, sample: &gst::Sample) -> Option<()> {
        // What cannot be shown is left out.
        let line = read(sample, self.sink.start());
        line.map_or(Some(()), |line| {
            let bytes = write_line(&line);
            tell(
                &self.reader,
                self.sink.turn(),
                LINE,
                &bytes,
                line.shown.start,
            )
            .map(drop)
        })
    }
}

/// What this sample shows. The film begins at `start`.
fn read(sample: &gst::Sample, start: u64) -> Option<Line> {
    let shown = times(sample, start)?;
    let text = words(sample)?;
    let is_seen = shown.start < shown.end && !text.trim().is_empty();
    is_seen.then_some(Line { shown, text })
}

/// From when until when its words stand. After a jump, those that stand already begin at its
/// place.
fn times(sample: &gst::Sample, start: u64) -> Option<Range<u64>> {
    let buffer = sample.buffer()?;
    let from = buffer.pts()?;
    let to = from.saturating_add(buffer.duration()?);
    let segment = sample.segment()?.downcast_ref::<gst::ClockTime>()?;
    let (from, to) = segment.clip(from, to)?;
    let time = |time| Some(segment.to_stream_time(time)?.nseconds());
    let (from, to) = time(from).zip(time(to))?;
    Some(from.saturating_sub(start)..to.saturating_sub(start))
}

/// Its words without marks.
fn words(sample: &gst::Sample) -> Option<String> {
    let bytes = sample.buffer()?.map_readable().ok()?;
    let text = String::from_utf8_lossy(&bytes);
    let form = sample.caps()?.structure(0)?.get::<&str>("format").ok()?;
    Some(if form == MARKED {
        without_marks(&text)
    } else {
        text.into_owned()
    })
}

/// Give the window these bytes. False when it has begun another turn meanwhile, and nothing
/// when it is gone.
pub fn tell(reader: &Reader, turn: u32, about: u8, bytes: &[u8], time: u64) -> Option<bool> {
    let Some(mut room) = reader.room(turn, 0).ok()? else {
        return Some(false);
    };
    room.write(0, bytes).ok()?;
    let length = u32::try_from(bytes.len()).ok()?;
    let piece = Piece::Bytes(Bytes { about, length });
    room.send(piece, time).ok().map(|()| true)
}

#[cfg(test)]
mod tests {
    use beonux_video::ask::read_line;

    use super::*;
    use crate::sink::Turns;
    use crate::support::{next_piece, pair, sample};

    fn words(text: &str, format: &str, [time, length]: [u64; 2]) -> gst::Sample {
        let caps = gst::Caps::builder("text/x-raw").field("format", format);
        let mut sample = sample(&caps.build(), text.as_bytes().to_vec(), Some(time));
        let mut buffer = sample.buffer_owned().unwrap();
        let length = gst::ClockTime::from_mseconds(length);
        buffer.make_mut().set_duration(length);
        sample.make_mut().set_buffer(Some(&buffer));
        sample
    }

    #[test]
    fn subtitles_come_as_plain_text_with_their_times() {
        let (mut window, out) = pair();
        let sink = Sink::beside(&Turns::new(0, Some(0)));
        let reader = out.reader;
        let all = Words { reader, sink };
        // The part of the film that is wanted begins at 100 ms.
        for (text, format, times) in [
            ("gone", "utf8", [0, 50]),
            ("  ", "utf8", [200, 50]),
            ("<i>Good</i> day", MARKED, [50, 100]),
            ("<i> stays", "utf8", [200, 50]),
        ] {
            assert_eq!(all.hand(&words(text, format, times)), Some(()));
        }
        for (start, end, text) in [(100, 150, "Good day"), (200, 250, "<i> stays")] {
            let (held, time) = next_piece(&mut window);
            let mut bytes = vec![0; held.bytes()];
            held.copy(&mut bytes);
            let line = read_line(&bytes, time).unwrap();
            let shown = start * 1_000_000..end * 1_000_000;
            assert_eq!((line.shown, line.text.as_str()), (shown, text));
        }
        window.remote().new_turn(1, 0).unwrap();
        while all.reader.room(0, 0).unwrap().is_some() {}
        assert_eq!(
            tell(&all.reader, 0, LINE, &[], 0),
            Some(false),
            "an old turn"
        );
    }
}

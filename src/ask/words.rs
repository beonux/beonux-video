// SPDX-License-Identifier: MIT OR Apache-2.0
//! The film and its subtitles as bytes.

use std::ops::Range;

use beonux_common::fields::{Reader, Writer};

use super::{SIDE, TRACKS};
use crate::film::{Film, Time, Track};

/// The longest language and the longest name of a track, in bytes.
const LANGUAGE: u32 = 35;
const NAME: u32 = 200;
/// The longest subtitle, in bytes.
const TEXT: u32 = 2_000;

/// The film as bytes about [`super::FILM`]. Tracks after the first [`TRACKS`] are left out.
#[must_use]
pub fn write_film(film: &Film) -> Vec<u8> {
    let mut writer = Writer::default();
    writer.add_number(film.length.unwrap_or(0));
    let (width, height) = film.size.unwrap_or((0, 0));
    writer.add_number(width.into());
    writer.add_number(height.into());
    writer.add_number(film.turned.into());
    for tracks in [&film.sounds, &film.subtitles] {
        writer.add_number(tracks.len().min(TRACKS) as u64);
        for track in tracks.iter().take(TRACKS) {
            writer.add_number(track.number.into());
            writer.add_text(track.language.as_deref().unwrap_or(""), LANGUAGE);
            writer.add_text(track.name.as_deref().unwrap_or(""), NAME);
        }
    }
    writer.bytes()
}

/// The film of these bytes. Nothing when they describe none.
#[must_use]
pub fn read_film(bytes: &[u8]) -> Option<Film> {
    let mut reader = Reader::new(bytes);
    let film = Film {
        length: reader
            .number()
            .map(|length| (length > 0).then_some(length))?,
        size: read_size(reader.number()?, reader.number()?)?,
        turned: reader.number().and_then(quarters)?,
        sounds: read_tracks(&mut reader)?,
        subtitles: read_tracks(&mut reader)?,
    };
    reader.is_over().then_some(film)
}

/// A picture is turned by less than four quarters.
fn quarters(turned: u64) -> Option<u8> {
    u8::try_from(turned).ok().filter(|&turned| turned < 4)
}

/// No size at all is right too: a file with sound alone has none.
fn read_size(width: u64, height: u64) -> Option<Option<(u32, u32)>> {
    if (width, height) == (0, 0) {
        return Some(None);
    }
    let side = |points| {
        let points = u32::try_from(points).ok();
        points.filter(|points| (1..=SIDE).contains(points))
    };
    Some(Some((side(width)?, side(height)?)))
}

fn read_tracks(reader: &mut Reader<'_>) -> Option<Vec<Track>> {
    let count = reader.number().filter(|&count| count <= TRACKS as u64)?;
    (0..count)
        .map(|_| {
            Some(Track {
                number: u32::try_from(reader.number()?).ok()?,
                language: plain(reader.text(LANGUAGE)?),
                name: plain(reader.text(NAME)?),
            })
        })
        .collect()
}

/// A text for one row of a menu: without signs that no eye can see. Nothing when none is left.
fn plain(text: &str) -> Option<String> {
    let text = text.replace(char::is_control, " ");
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

/// Words that stand under the film for a while.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// From when until when. The first time is that of its piece in the hand-over.
    pub shown: Range<Time>,
    /// The words, in one row or more.
    pub text: String,
}

/// A subtitle as bytes about [`super::LINE`].
#[must_use]
pub fn write_line(line: &Line) -> Vec<u8> {
    let mut writer = Writer::default();
    writer.add_number(line.shown.end);
    writer.add_text(&line.text, TEXT);
    writer.bytes()
}

/// The subtitle of these bytes, shown from `start` on. Nothing when they hold none.
#[must_use]
pub fn read_line(bytes: &[u8], start: Time) -> Option<Line> {
    let mut reader = Reader::new(bytes);
    let end = reader.number().filter(|&end| end > start)?;
    let rows = reader.text(TEXT)?.lines().filter_map(plain);
    let text = rows.collect::<Vec<_>>().join("\n");
    (reader.is_over() && !text.is_empty()).then_some(Line {
        shown: start..end,
        text,
    })
}

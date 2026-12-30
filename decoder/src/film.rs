// SPDX-License-Identifier: MIT OR Apache-2.0
//! What GStreamer says about a film, in the words of the window.

use beonux_video::{Film, Track};
use gst::tags::{ImageOrientation, LanguageCode, Title};
use gst::{Stream, StreamCollection, StreamType, TagList};

use crate::text::is_text;

/// The streams of one kind, in the order of the film.
fn streams(all: &StreamCollection, kind: StreamType) -> impl Iterator<Item = Stream> + '_ {
    all.iter()
        .filter(move |stream| stream.stream_type().contains(kind))
}

/// The number of this stream among those of its kind.
pub fn number(all: &StreamCollection, stream: &Stream, kind: StreamType) -> Option<u32> {
    let id = stream.stream_id();
    let place = streams(all, kind).position(|other| other.stream_id() == id);
    place.and_then(|place| u32::try_from(place).ok())
}

fn tracks(all: &StreamCollection, kind: StreamType) -> Vec<Track> {
    let track = |(number, stream): (u32, Stream)| {
        let tags = stream.tags().unwrap_or_default();
        Track {
            number,
            language: tags.get::<LanguageCode>().map(|tag| tag.get().to_owned()),
            name: tags.get::<Title>().map(|tag| tag.get().to_owned()),
        }
    };
    let all = (0..).zip(streams(all, kind));
    // Pictures of words are left out, but keep their number.
    let all = all.filter(|(_, stream)| kind != StreamType::TEXT || is_text(stream));
    all.map(track).collect()
}

/// How many quarters to the right the pictures must be turned.
fn turned(tags: &TagList) -> u8 {
    let tag = tags.get::<ImageOrientation>();
    let turns = ["rotate-0", "rotate-90", "rotate-180", "rotate-270"];
    let place = tag.and_then(|tag| turns.iter().position(|&turn| turn == tag.get()));
    place.unwrap_or(0) as u8
}

/// The size of the pictures as a person sees them: with square points, and turned.
fn size(caps: &gst::CapsRef, turned: u8) -> Option<(u32, u32)> {
    let form = caps.structure(0)?;
    let side = |name| {
        let side = form.get::<i32>(name).ok();
        side.and_then(|side| u32::try_from(side).ok())
    };
    let width = side("width").and_then(|width| wide(width, form));
    let (width, height) = width.zip(side("height"))?;
    Some(if turned.is_multiple_of(2) {
        (width, height)
    } else {
        (height, width)
    })
}

/// So many square points are as wide as `width` points of this form.
fn wide(width: u32, form: &gst::StructureRef) -> Option<u32> {
    let shape = form.get::<gst::Fraction>("pixel-aspect-ratio");
    let shape = shape.unwrap_or(gst::Fraction::new(1, 1));
    let (over, under) = (i64::from(shape.numer()), i64::from(shape.denom()));
    let wide = (i64::from(width) * over).checked_div(under);
    wide.and_then(|wide| u32::try_from(wide).ok())
}

/// The film of these streams. `pictures`: the form of its pictures, when it has some.
pub fn describe(
    all: &StreamCollection,
    pictures: Option<&gst::CapsRef>,
    length: Option<gst::ClockTime>,
) -> Film {
    let tags = streams(all, StreamType::VIDEO).find_map(|stream| stream.tags());
    let turned = tags.as_ref().map_or(0, turned);
    Film {
        length: length.map(gst::ClockTime::nseconds),
        size: pictures.and_then(|caps| size(caps, turned)),
        turned,
        sounds: tracks(all, StreamType::AUDIO),
        subtitles: tracks(all, StreamType::TEXT),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_form_without_both_sides_has_no_size() {
        gst::init().unwrap();
        let form = || gst::Caps::builder("video/x-raw").field("height", 90);
        let whole = form().field("width", 160).build();
        assert_eq!(size(&whole, 0), Some((160, 90)));
        assert_eq!(size(&whole, 1), Some((90, 160)));
        for form in [
            gst::Caps::new_empty(),
            form().build(),
            form().field("width", -160).build(),
        ] {
            assert_eq!(size(&form, 0), None, "{form}");
        }
    }
}

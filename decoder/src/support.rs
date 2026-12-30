// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the unit tests share.

use std::fs::File;
use std::os::fd::OwnedFd;
use std::path::Path;
use std::sync::{Arc, Mutex};

use beonux_common::handover::{Event, Handover, Held, Reader, Window};

use crate::pipeline::Out;

/// Room for each picture of the films.
pub const SIZE: usize = 64 * 1024;

/// A window and where everything goes, both in this process.
pub fn pair() -> (Window, Out) {
    gst::init().unwrap();
    let Handover { mut window, files } = Handover::new(6, SIZE).unwrap();
    let cards = window.open_cards().unwrap();
    let files: [OwnedFd; 3] = files;
    let (reader, mut orders) = Reader::new(files, 6, SIZE).unwrap();
    std::thread::spawn(move || while orders.hear().is_ok() {});
    let cards = Arc::new(Mutex::new(reader.cards(cards, 5).unwrap()));
    let size = SIZE;
    let out = Out {
        reader,
        cards,
        size,
    };
    (window, out)
}

/// A film of the tests.
pub fn film(name: &str) -> File {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/films");
    File::open(folder.join(name)).unwrap()
}

/// What GStreamer hands to a sink: these bytes, at `time` milliseconds of the film.
pub fn sample(caps: &gst::Caps, bytes: Vec<u8>, time: Option<u64>) -> gst::Sample {
    let mut buffer = gst::Buffer::from_mut_slice(bytes);
    let time = time.map(gst::ClockTime::from_mseconds);
    buffer.get_mut().unwrap().set_pts(time);
    let mut part = gst::FormattedSegment::<gst::ClockTime>::new();
    part.set_start(gst::ClockTime::from_mseconds(100));
    part.set_time(gst::ClockTime::from_mseconds(100));
    let sample = gst::Sample::builder().caps(caps).buffer(&buffer);
    sample.segment(&part).build()
}

/// Wait until the first turn is over for this reader: the window has begun another, or is gone.
pub fn wait_for_the_end(reader: &Reader) {
    std::iter::from_fn(|| reader.room(0, 0).ok().flatten()).for_each(drop);
}

/// The next piece that comes, and its time. What comes before is left out.
pub fn next_piece(window: &mut Window) -> (Held, u64) {
    let events = std::iter::from_fn(|| window.hear().ok());
    let mut pieces = events.filter_map(|event| match event {
        Event::Piece(held, time) => Some((held, time)),
        _ => None,
    });
    pieces.next().expect("no piece came")
}

/// The next note that comes: what it is about, and its value. What comes before is left out.
pub fn next_note(window: &mut Window) -> (u8, u64) {
    let events = std::iter::from_fn(|| window.hear().ok());
    let mut notes = events.filter_map(|event| match event {
        Event::Note { about, value } => Some((about, value)),
        _ => None,
    });
    notes.next().expect("no note came")
}

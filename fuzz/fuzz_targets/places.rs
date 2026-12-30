// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whatever stands in the list of places, it gives 100 films at most, each of them once, and it
//! is written as it was read.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![no_main]

use beonux_video::places::{Places, MOST};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|text: &str| {
    let places = Places::read(text);
    let marks: Vec<_> = places.marks().collect();
    assert!(marks.len() <= MOST);
    for (number, mark) in marks.iter().enumerate() {
        assert!(places.place(*mark).is_some() && !marks[..number].contains(mark));
    }
    assert_eq!(Places::read(&places.to_text()), places);
});

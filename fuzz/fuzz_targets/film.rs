// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whatever the locked decoder says of a film, the window reads a film that can be, or none.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![no_main]

use beonux_video::ask::{read_film, write_film, SIDE, TRACKS};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    let Some(film) = read_film(bytes) else { return };
    assert!(film.turned < 4);
    if let Some((width, height)) = film.size {
        assert!((1..=SIDE).contains(&width) && (1..=SIDE).contains(&height));
    }
    assert!(film.sounds.len() <= TRACKS && film.subtitles.len() <= TRACKS);
    assert_eq!(read_film(&write_film(&film)), Some(film));
});

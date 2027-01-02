// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whatever the locked decoder sends as a line of the subtitles, the window reads one that it
//! can show, or none.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![no_main]

use beonux_video::ask::{read_line, write_line};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: (u64, &[u8])| {
    let (start, bytes) = input;
    if let Some(line) = read_line(bytes, start) {
        assert_eq!(read_line(&write_line(&line), start), Some(line));
    }
});

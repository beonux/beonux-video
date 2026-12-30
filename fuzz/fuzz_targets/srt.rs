// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whatever stands in a file with subtitles, the window reads lines that it can show, in the
//! order of their times, or none.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![no_main]

use beonux_video::lines::{read_lines, read_text, words_at};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    let lines = read_lines(&read_text(bytes.to_vec()));
    assert!(lines.is_sorted_by_key(|line| line.shown.start));
    for line in &lines {
        assert!(line.shown.start < line.shown.end && !line.text.is_empty());
        assert!(words_at(&lines, line.shown.start).contains(&line.text));
        assert!(!words_at(std::slice::from_ref(line), line.shown.end).contains(&line.text));
    }
});

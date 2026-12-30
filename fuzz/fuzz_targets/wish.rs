// SPDX-License-Identifier: MIT OR Apache-2.0
//! Any note is a wish that says the same when it is written again, or none.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![no_main]

use beonux_video::ask::{Trouble, Wish};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|note: (u8, u64)| {
    let (about, value) = note;
    if let Some(wish) = Wish::from_note(about, value) {
        assert_eq!(wish.note(), note);
    }
    let trouble = Trouble::from_number(value);
    assert_eq!(Trouble::from_number(trouble.number()), trouble);
});

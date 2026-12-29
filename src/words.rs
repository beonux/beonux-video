// SPDX-License-Identifier: MIT OR Apache-2.0
//! Times as a person reads them.

use crate::film::{Time, SECOND};

/// A time such as 12:34, or 1:02:03 from one hour on.
#[must_use]
pub fn clock(time: Time) -> String {
    let seconds = time / SECOND;
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours == 0 {
        format!("{minutes}:{seconds:02}")
    } else {
        format!("{hours}:{minutes:02}:{seconds:02}")
    }
}

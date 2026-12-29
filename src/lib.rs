// SPDX-License-Identifier: MIT OR Apache-2.0
//! One film and how it plays, without a window.
//!
//! [`Film`] is what is known about a film. [`Playing`] knows its place, whether it plays, how
//! fast and how loud, and which sound and subtitles a person has chosen. Neither reads a
//! file and neither asks for the time: the window says what time it is. [`ask`] is what the
//! window and the decoder say to each other.

pub mod ask;
pub mod film;
pub mod play;

pub use film::{Film, Track};
pub use play::{Playing, Speed};

// SPDX-License-Identifier: MIT OR Apache-2.0
//! One film and how it plays, without a window.
//!
//! [`Film`] is what is known about a film. [`Playing`] knows its place, whether it plays, how
//! fast and how loud, and which sound and subtitles a person has chosen. [`Follow`] keeps it with
//! the sound, and [`Queue`] holds the pictures until they are due. None of them reads a file or
//! asks for the time: the window says what time it is. [`ask`] is what the window and the
//! decoder say to each other, [`lines`] are subtitles, and [`places`] says where a person
//! stopped.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod ask;
pub mod film;
pub mod follow;
pub mod lines;
pub mod places;
pub mod play;
pub mod queue;
pub mod tint;
pub mod words;

pub use film::{Film, Track};
pub use follow::Follow;
pub use places::{Mark, Places};
pub use play::{Playing, Speed};
pub use queue::Queue;
pub use tint::{Set, Tint};

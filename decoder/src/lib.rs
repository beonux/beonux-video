// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads one film for the window of Video Player, and can reach nothing else.
//!
//! The window starts the program with two numbers, how many places the hand-over has and how
//! large they are, and hands over five open files: the film, the three of the hand-over, and
//! the one for pictures on the graphics card.
//!
//! Audio Player reads its songs with [`Source`] too.

#![deny(unsafe_code)]
#![warn(missing_docs)]

mod asked;
mod decoder;
mod film;
mod life;
mod marks;
mod parts;
mod picture;
mod pipeline;
pub mod serve;
mod sink;
mod sound;
mod source;
#[cfg(test)]
mod support;
mod text;

pub use life::Life;
pub use source::Source;

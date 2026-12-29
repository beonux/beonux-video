// SPDX-License-Identifier: MIT OR Apache-2.0
//! The window of Video Player.
//!
//! [`player::Player`] ties the decoder, the sound and the state of the film together and needs
//! no widget. The rest shows it: the film itself, the controls over it, and the window.

pub mod bar;
pub mod keys;
pub mod line;
pub mod message;
pub mod player;
pub mod program;
pub mod reader;
pub mod screen;
pub mod sound;
pub mod texts;
pub mod texture;
pub mod width;
pub mod window;

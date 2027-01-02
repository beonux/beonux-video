// SPDX-License-Identifier: GPL-3.0-or-later
//! The window of Video Player.
//!
//! [`player::Player`] ties the decoder, the sound and the state of the film together and needs
//! no widget. The rest shows it: the film itself, the controls over it, and the window.
//!
//! Audio Player takes [`sound::Sound`], [`dress`], [`menu::Menu`], the line with a knob and
//! [`CONTROLS`] from here.

#![deny(unsafe_code)]
#![warn(missing_docs)]

pub mod about;
pub mod bar;
pub mod dress;
pub mod keys;
pub mod line;
pub mod list;
pub mod menu;
pub mod message;
pub mod news;
pub mod player;
pub mod program;
pub mod reader;
pub mod remote;
pub mod screen;
#[cfg(test)]
mod sizes;
pub mod small;
pub mod sound;
pub mod start;
pub mod subtitles;
pub mod texts;
pub mod texture;
pub mod top;
pub mod tracks;
pub mod width;
pub mod window;

/// The rules of a bar with controls, as both players have it.
pub const CONTROLS: &str = include_str!("controls.css");

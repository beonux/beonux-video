// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the window asks of the decoder, and what the decoder says of a film.
//!
//! The hand-over of beonux-common carries pictures, sound, notes of one number and pieces of
//! bytes. This module says what the notes and the bytes mean. The window trusts none of them,
//! as a damaged film may have taken the decoder over: whatever comes gives a value that can
//! be, or nothing.

mod words;

pub use words::{read_film, read_line, write_film, write_line, Line};

use crate::film::Time;
use crate::play::Speed;

/// What the bytes of the decoder are about: the film, see [`read_film`]. They come first.
pub const FILM: u8 = 1;
/// Or a subtitle, see [`read_line`].
pub const LINE: u8 = 2;
/// A note of the decoder: why it shows nothing, or no more. See [`Trouble`].
pub const TROUBLE: u8 = 1;
/// Another note of the decoder: its pictures cannot stay on the graphics card. The window then
/// asks for [`Wish::Copies`] and jumps to the place where the film is.
pub const COPY: u8 = 2;

/// Longer and higher pictures than this are not shown.
pub const SIDE: u32 = 16_384;
/// So many sounds, and as many subtitles, can be chosen from.
pub const TRACKS: usize = 64;

/// What a person wants of the decoder.
///
/// A choice counts from the next jump on. So the window sends the choice first and then a
/// jump to the place where the film is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wish {
    /// Go on from this place. It begins a new turn of the hand-over.
    Jump(Time),
    /// Play this sound, by the number of its track.
    Sound(u32),
    /// Send these subtitles, or none.
    Subtitles(Option<u32>),
    /// Play at this speed, with voices as high as before.
    Speed(Speed),
    /// Copy every picture, as the graphics card cannot show those of the decoder.
    Copies,
}

impl Wish {
    /// The number of [`Wish::Jump`] in a note.
    const JUMP: u8 = 1;

    /// As a note: what it is about, and its number.
    #[must_use]
    pub fn note(self) -> (u8, u64) {
        match self {
            Self::Jump(place) => (Self::JUMP, place),
            Self::Sound(number) => (2, number.into()),
            Self::Subtitles(number) => (3, number.map_or(0, |number| u64::from(number) + 1)),
            Self::Speed(speed) => (4, speed.percent().into()),
            Self::Copies => (5, 0),
        }
    }

    /// From a note. Nothing when no wish looks like this.
    #[must_use]
    pub fn from_note(about: u8, value: u64) -> Option<Self> {
        match about {
            Self::JUMP => Some(Self::Jump(value)),
            2 => u32::try_from(value).ok().map(Self::Sound),
            3 => subtitles(value).map(Self::Subtitles),
            4 => Speed::from_percent(value).map(Self::Speed),
            5 => (value == 0).then_some(Self::Copies),
            _ => None,
        }
    }
}

/// 0 stands for no subtitles, and each track for its number plus one.
fn subtitles(value: u64) -> Option<Option<u32>> {
    let number = value.checked_sub(1).map(u32::try_from);
    number.transpose().ok()
}

/// Why a film does not play.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// It is damaged, or it is no film.
    Broken,
    /// Nothing here can read this kind of film.
    Unknown,
    /// It has neither pictures nor sound.
    Empty,
    /// It is protected against copying.
    Protected,
    /// Its pictures are larger than the window has room for.
    Large,
    /// This Linux cannot lock the decoder in, so it read nothing.
    Unlocked,
}

impl Trouble {
    const ALL: [Self; 6] = [
        Self::Broken,
        Self::Unknown,
        Self::Empty,
        Self::Protected,
        Self::Large,
        Self::Unlocked,
    ];

    /// As a number, for a note about [`TROUBLE`].
    #[must_use]
    pub const fn number(self) -> u64 {
        self as u64
    }

    /// From a number. One that is not known means that something is broken.
    #[must_use]
    pub fn from_number(number: u64) -> Self {
        let mut all = Self::ALL.into_iter();
        all.find(|trouble| trouble.number() == number)
            .unwrap_or(Self::Broken)
    }
}

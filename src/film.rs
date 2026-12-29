// SPDX-License-Identifier: MIT OR Apache-2.0
//! What is known about a film before it plays.

/// Thousand millionths of a second. All times in this library are counted in them.
pub type Time = u64;

/// One second.
pub const SECOND: Time = 1_000_000_000;

/// A sound or the subtitles of a film.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Track {
    /// The number by which the decoder knows it.
    pub number: u32,
    /// The language, as the film names it, such as `fr`.
    pub language: Option<String>,
    /// A name, such as "Commentary".
    pub name: Option<String>,
}

/// A film.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Film {
    /// How long it is. Some files do not say it.
    pub length: Option<Time>,
    /// Points from left to right and from top to bottom, as a person sees it. Nothing for a
    /// file with sound alone.
    pub size: Option<(u32, u32)>,
    /// How many quarters to the right the pictures must be turned before they are shown, 0 to
    /// 3. Phones that are held upright make such films.
    pub turned: u8,
    /// Its sounds. The first one plays when nobody chooses.
    pub sounds: Vec<Track>,
    /// Its subtitles. None of them is shown when nobody chooses.
    pub subtitles: Vec<Track>,
}

impl Film {
    /// The last time in the film. Without a known length there is no last one.
    #[must_use]
    pub fn end(&self) -> Time {
        self.length.unwrap_or(Time::MAX)
    }
}

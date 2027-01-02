// SPDX-License-Identifier: MIT OR Apache-2.0
//! Keeps the pictures with the sound.
//!
//! The clock of the sound card runs a little faster or slower than the one of the computer,
//! and a sound starts later than it was asked to. A person notices when lips and words are
//! apart, so the film is where the sound is.

mod alone;

use crate::film::Time;
use crate::play::Playing;

/// A sound that stands still for longer than this does not come any more, and the pictures go
/// on without it.
pub const PATIENCE: Time = 300_000_000;

/// How far the sound was heard since the last jump.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Follow {
    /// Where the film was when the sound began.
    start: Time,
    heard: Time,
    /// When the sound was heard to go on.
    moved: Time,
    /// The pictures have lost their patience and go on without the sound.
    is_alone: bool,
}

impl Follow {
    /// The sound begins with this place of the film.
    #[must_use]
    pub const fn new(start: Time, now: Time) -> Self {
        Self {
            start,
            heard: 0,
            moved: now,
            is_alone: false,
        }
    }

    /// The film goes on after a pause, so the sound may take its time again.
    pub fn go_on(&mut self, now: Time) {
        self.moved = now;
    }

    /// Whether the film goes on without its sound.
    #[must_use]
    pub fn is_alone(&self) -> bool {
        self.is_alone
    }

    /// How much of the sound would have been heard by now, had it come.
    #[must_use]
    pub fn missed(&self, playing: &Playing, now: Time) -> Time {
        playing.passed_since(self.start, now)
    }

    /// Take the film to where the sound is.
    ///
    /// `heard` is how much of the sound left the loudspeaker since the jump, and `there` how
    /// much of it has come from the decoder. Both count the time that passes for a person,
    /// whatever the speed of the film. When all of it was heard, the film goes on by the clock
    /// of the computer.
    pub fn hear(&mut self, heard: Time, there: Time, playing: &mut Playing, now: Time) {
        let moves = heard > self.heard;
        if moves {
            (self.heard, self.moved) = (heard, now);
        }
        let comes = moves || heard < there;
        let is_late = now.saturating_sub(self.moved) > PATIENCE;
        self.is_alone = alone::alone(moves, self.is_alone, comes, is_late);
        if comes && !self.is_alone {
            playing.follow(self.start, self.heard, now);
        }
    }
}

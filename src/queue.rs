// SPDX-License-Identifier: MIT OR Apache-2.0
//! Pictures that wait until they are due.

use std::collections::VecDeque;

use crate::film::Time;

/// The pictures of one turn, in the order of their times. The film goes on from another place
/// in each turn, and what belongs to an old one is dropped.
#[derive(Debug)]
pub struct Queue<P> {
    turn: u32,
    /// Nothing of this turn was shown yet.
    is_new: bool,
    /// Nothing more comes in this turn.
    ended: bool,
    waiting: VecDeque<(Time, P)>,
}

impl<P> Default for Queue<P> {
    fn default() -> Self {
        Self {
            turn: 0,
            is_new: true,
            ended: false,
            waiting: VecDeque::new(),
        }
    }
}

impl<P> Queue<P> {
    /// The turn whose pictures it takes.
    #[must_use]
    pub fn turn(&self) -> u32 {
        self.turn
    }

    /// Drop every picture and take those of another turn.
    pub fn begin(&mut self, turn: u32) {
        *self = Self {
            turn,
            ..Self::default()
        };
    }

    /// Add a picture. True when somebody waits for it, as nothing of this turn was shown yet.
    /// A picture of another turn is dropped.
    pub fn add(&mut self, turn: u32, time: Time, picture: P) -> bool {
        let ours = turn == self.turn;
        if ours {
            self.waiting.push_back((time, picture));
        }
        ours && self.is_new
    }

    /// Nothing more comes in this turn. False when another turn has begun.
    pub fn end(&mut self, turn: u32) -> bool {
        self.ended |= turn == self.turn;
        turn == self.turn
    }

    /// The picture to show when the film is at `place`, or nothing when the one that is shown
    /// stays. Those that it replaces are dropped. The first of a turn is always due: a person
    /// who jumps wants to see where to.
    pub fn take_due(&mut self, place: Time) -> Option<P> {
        let mut due = None;
        while self.is_next_due(place) {
            self.is_new = false;
            due = self.waiting.pop_front();
        }
        due.map(|(_, picture)| picture)
    }

    fn is_next_due(&self, place: Time) -> bool {
        let next = self.waiting.front();
        next.is_some_and(|(time, _)| self.is_new || *time <= place)
    }

    /// Whether nothing of this turn was shown yet.
    #[must_use]
    pub fn is_new(&self) -> bool {
        self.is_new
    }

    /// Whether everything of this turn was shown.
    #[must_use]
    pub fn is_over(&self) -> bool {
        self.ended && self.waiting.is_empty()
    }

    /// Whether nothing more comes in this turn. Some pictures may still wait.
    #[must_use]
    pub fn has_ended(&self) -> bool {
        self.ended
    }
}

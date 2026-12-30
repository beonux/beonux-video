// SPDX-License-Identifier: MIT OR Apache-2.0
//! How a film plays.

mod step;

use crate::film::{Film, Time, SECOND};

/// How fast a film plays.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Speed {
    /// Half as fast.
    Half,
    /// Three quarters.
    Slow,
    /// As it was made.
    #[default]
    Normal,
    /// A quarter faster.
    Quick,
    /// Half as fast again.
    Fast,
    /// Twice as fast.
    Double,
}

impl Speed {
    /// Every speed, the slowest first.
    pub const ALL: [Self; 6] = [
        Self::Half,
        Self::Slow,
        Self::Normal,
        Self::Quick,
        Self::Fast,
        Self::Double,
    ];

    /// The speed in hundredths of the normal one. It is never 0.
    #[must_use]
    pub const fn percent(self) -> u16 {
        match self {
            Self::Half => 50,
            Self::Slow => 75,
            Self::Normal => 100,
            Self::Quick => 125,
            Self::Fast => 150,
            Self::Double => 200,
        }
    }

    /// The speed of these hundredths. Nothing when there is no such speed.
    #[must_use]
    pub fn from_percent(percent: u64) -> Option<Self> {
        let mut all = Self::ALL.into_iter();
        all.find(|speed| u64::from(speed.percent()) == percent)
    }
}

/// The loudest a film can be, in hundredths.
pub const LOUDEST: u8 = 100;

/// A film that plays or stands still.
///
/// `now` is always the time of the same clock, one that never goes back: that of the sound
/// while there is sound, so that pictures follow what a person hears.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Playing {
    film: Film,
    /// The place in the film when it last began, stopped or jumped.
    base: Time,
    /// What the clock said then. Nothing while the film stands still.
    since: Option<Time>,
    speed: Speed,
    volume: u8,
    muted: bool,
    sound: Option<u32>,
    subtitles: Option<u32>,
}

impl Playing {
    /// A film at its start. It stands still until somebody lets it play.
    #[must_use]
    pub fn new(film: Film) -> Self {
        Self {
            sound: film.sounds.first().map(|track| track.number),
            film,
            base: 0,
            since: None,
            speed: Speed::default(),
            volume: LOUDEST,
            muted: false,
            subtitles: None,
        }
    }

    /// The film.
    #[must_use]
    pub fn film(&self) -> &Film {
        &self.film
    }

    /// The first picture came late, and only now its size is known. It stays the same after that.
    pub fn complete(&mut self, size: Option<(u32, u32)>) {
        self.film.size = self.film.size.or(size);
    }

    /// Whether it plays. At its end a film stands still, also when nobody stopped it.
    #[must_use]
    pub fn is_playing(&self, now: Time) -> bool {
        self.since.is_some() && !self.is_over(now)
    }

    /// Whether the film has come to its end.
    #[must_use]
    pub fn is_over(&self, now: Time) -> bool {
        self.place(now) == self.film.end()
    }

    /// The place in the film.
    #[must_use]
    pub fn place(&self, now: Time) -> Time {
        let passed = self.since.map_or(0, |since| now.saturating_sub(since));
        step::reached(self.base, passed, self.speed.percent(), self.film.end())
    }

    /// What the clock will say when the film comes to this place. Nothing while it stands
    /// still. A place that is over is due at once, so the answer may lie in the past.
    #[must_use]
    pub fn due(&self, place: Time) -> Option<Time> {
        let wait = step::wait(self.base, place, self.speed.percent());
        self.since.map(|since| since.saturating_add(wait))
    }

    /// Let the film play. When it is over it begins again.
    pub fn play(&mut self, now: Time) {
        if self.is_over(now) {
            self.jump_to(0, now);
        }
        self.settle(now);
        self.since = Some(now);
    }

    /// Let the film stand still.
    pub fn pause(&mut self, now: Time) {
        self.settle(now);
        self.since = None;
    }

    /// Go to a place in the film, or to its end when the place lies behind it. The answer is
    /// where the film is now, for the decoder.
    pub fn jump_to(&mut self, place: Time, now: Time) -> Time {
        self.base = place.min(self.film.end());
        self.since = self.since.map(|_| now);
        self.base
    }

    /// Go some seconds on, or back when the number is below 0. It stops at both ends.
    pub fn jump_by(&mut self, seconds: i32, now: Time) -> Time {
        let by = i64::from(seconds) * SECOND as i64;
        let place = self.place(now).saturating_add_signed(by);
        self.jump_to(place, now)
    }

    /// The sound is at `start` and what was `heard` since: the film goes there, and on from
    /// there when it plays.
    pub(crate) fn follow(&mut self, start: Time, heard: Time, now: Time) {
        let place = step::reached(start, heard, self.speed.percent(), self.film.end());
        self.jump_to(place, now);
    }

    /// How long a person waits from `start` to where the film is.
    pub(crate) fn passed_since(&self, start: Time, now: Time) -> Time {
        step::wait(start, self.place(now), self.speed.percent())
    }

    /// The film goes on at least to this place, also when its file said less.
    pub fn lengthen(&mut self, place: Time) {
        self.film.length = self.film.length.map(|length| length.max(place));
    }

    /// Nothing more comes, so the film is over here. A file may not say how long it is, or
    /// say it wrongly.
    pub fn finish(&mut self, now: Time) {
        let place = self.place(now);
        self.film.length = Some(place);
        self.jump_to(place, now);
        self.since = None;
    }

    /// How fast it plays.
    #[must_use]
    pub fn speed(&self) -> Speed {
        self.speed
    }

    /// Play faster or slower from this place on.
    pub fn set_speed(&mut self, speed: Speed, now: Time) {
        self.settle(now);
        self.speed = speed;
    }

    /// Count from this place on.
    fn settle(&mut self, now: Time) {
        self.jump_to(self.place(now), now);
    }

    /// How loud it is, from 0 to [`LOUDEST`]. A muted film is at 0.
    #[must_use]
    pub fn volume(&self) -> u8 {
        if self.muted {
            0
        } else {
            self.volume
        }
    }

    /// Make it louder or quieter. This ends muting, as a person wants to hear the change.
    pub fn set_volume(&mut self, volume: u8) {
        self.volume = volume.min(LOUDEST);
        self.muted = false;
    }

    /// Whether it is muted.
    #[must_use]
    pub fn is_muted(&self) -> bool {
        self.muted
    }

    /// Mute the film, or let it be as loud as before.
    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
    }

    /// The sound that plays. Nothing when the film has none.
    #[must_use]
    pub fn sound(&self) -> Option<u32> {
        self.sound
    }

    /// Choose another sound. False when the film does not have it.
    pub fn choose_sound(&mut self, number: u32) -> bool {
        let there = self.film.sounds.iter().any(|track| track.number == number);
        if there {
            self.sound = Some(number);
        }
        there
    }

    /// The subtitles that are shown.
    #[must_use]
    pub fn subtitles(&self) -> Option<u32> {
        self.subtitles
    }

    /// Choose subtitles, or none. False when the film does not have them.
    pub fn choose_subtitles(&mut self, number: Option<u32>) -> bool {
        let has = |number| {
            self.film
                .subtitles
                .iter()
                .any(|track| track.number == number)
        };
        let there = number.is_none_or(has);
        if there {
            self.subtitles = number;
        }
        there
    }
}

// SPDX-License-Identifier: MIT OR Apache-2.0
//! What came from the decoder and still waits to be shown or heard.
//!
//! One thread listens to the decoder, one belongs to the sound and one to the window. All
//! three meet here, behind one lock that is never held while anybody waits.

use std::collections::VecDeque;
use std::io::Result;
use std::sync::{Mutex, MutexGuard, PoisonError};

use beonux_common::handover::words::{self, Samples, Sound};
use beonux_common::handover::{Held, HeldCard, Remote};
use beonux_video::ask::Wish;
use beonux_video::film::{Time, SECOND};
use beonux_video::{Queue, Speed};
use gst_app::AppSrc;

use crate::sound::Waits;

/// So much sound lies ready for the sound server. Enough for a computer that is busy.
const AHEAD: gst::ClockTime = gst::ClockTime::from_mseconds(200);

/// A picture, on the graphics card or in the shared memory.
#[derive(Debug)]
pub enum Picture {
    /// On the graphics card.
    Card(HeldCard),
    /// In the memory. It still has to be copied.
    Copy(Held, words::Picture),
}

/// A piece of sound that waits.
#[derive(Debug)]
struct Piece {
    held: Held,
    sound: Sound,
    /// When it is due, counted from the last jump as a person hears it.
    at: Time,
}

#[derive(Debug)]
struct Waiting {
    pictures: Queue<Picture>,
    sounds: VecDeque<Piece>,
    /// Where the film was at the last jump, and how fast it plays since.
    start: Time,
    speed: Speed,
    /// The time of the last thing that came, in the film.
    newest: Time,
    /// So much sound has come since the last jump.
    there: Time,
    /// The sound may take what waits.
    is_open: bool,
    /// Nobody hears the sound, so it is dropped.
    is_deaf: bool,
    /// The sound knows that nothing more comes.
    is_told: bool,
}

/// What waits, and the way to the sound.
#[derive(Debug)]
pub struct Line {
    waiting: Mutex<Waiting>,
    source: AppSrc,
}

impl Line {
    /// Nothing waits yet. The sound goes to `source`.
    #[must_use]
    pub fn new(source: AppSrc) -> Self {
        source.set_max_time(AHEAD);
        source.set_max_bytes(0);
        source.set_max_buffers(0);
        source.set_min_percent(50);
        let waiting = Waiting {
            pictures: Queue::default(),
            sounds: VecDeque::new(),
            start: 0,
            speed: Speed::default(),
            newest: 0,
            there: 0,
            is_open: false,
            is_deaf: false,
            is_told: false,
        };
        Self {
            waiting: Mutex::new(waiting),
            source,
        }
    }

    fn waiting(&self) -> MutexGuard<'_, Waiting> {
        // It is whole after each step, also when another thread has panicked.
        self.waiting.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Ask the decoder to go on from `place`, and drop everything from before. The sound takes
    /// nothing until [`Line::open`].
    ///
    /// # Errors
    ///
    /// When the decoder has ended.
    pub fn begin(&self, remote: &Remote, place: Time, speed: Speed) -> Result<()> {
        // The lock is held, so that nothing of the new turn comes before its number is known.
        let mut waiting = self.waiting();
        let (about, value) = Wish::Jump(place).note();
        waiting.pictures.begin(remote.new_turn(about, value)?);
        waiting.sounds.clear();
        (waiting.start, waiting.speed) = (place, speed);
        waiting.there = 0;
        (waiting.is_open, waiting.is_told) = (false, false);
        Ok(())
    }

    /// Add a picture. True when somebody waits for it.
    pub fn add_picture(&self, turn: u32, time: Time, picture: Picture) -> bool {
        let mut waiting = self.waiting();
        // One of the turn before may still be on its way. It says nothing about this one.
        let ours = (turn == waiting.pictures.turn()).then_some(time);
        waiting.newest = waiting.newest.max(ours.unwrap_or_default());
        waiting.pictures.add(turn, time, picture)
    }

    /// Add a piece of sound.
    pub fn add_sound(&self, turn: u32, time: Time, held: Held, sound: Sound) {
        let mut waiting = self.waiting();
        if turn != waiting.pictures.turn() || waiting.is_deaf {
            return;
        }
        waiting.newest = waiting.newest.max(time);
        let since = time.saturating_sub(waiting.start);
        let at = since.saturating_mul(100) / u64::from(waiting.speed.percent());
        waiting.there = at.saturating_add(length(&sound));
        waiting.sounds.push_back(Piece { held, sound, at });
        waiting.pump(&self.source);
    }

    /// Nothing more comes in this turn. False for an old one.
    pub fn end(&self, turn: u32) -> bool {
        let mut waiting = self.waiting();
        let ours = waiting.pictures.end(turn);
        waiting.pump(&self.source);
        ours
    }

    /// Leave out the sound that is due before `heard`. It would only be in the way of the
    /// pictures, when nobody hears it.
    pub fn skip_sound(&self, heard: Time) {
        let mut waiting = self.waiting();
        while waiting.sounds.front().is_some_and(|piece| piece.at < heard) {
            waiting.sounds.pop_front();
        }
    }

    /// See [`Queue::take_due`].
    pub fn take_due(&self, place: Time) -> Option<Picture> {
        self.waiting().pictures.take_due(place)
    }

    /// The turn that belongs to the last jump.
    pub fn turn(&self) -> u32 {
        self.waiting().pictures.turn()
    }

    /// The place of the last thing that has come so far. The film is at least as long.
    pub fn newest(&self) -> Time {
        self.waiting().newest
    }

    /// Whether nobody hears the sound.
    pub fn is_deaf(&self) -> bool {
        self.waiting().is_deaf
    }

    /// How much sound there is to hear since the last jump.
    pub fn there(&self) -> Time {
        self.waiting().there
    }

    /// Whether the decoder still looks for the first picture after a jump.
    pub fn is_searching(&self) -> bool {
        let waiting = self.waiting();
        waiting.pictures.is_new() && !waiting.pictures.has_ended()
    }

    /// Whether nothing more comes, and every picture was shown.
    pub fn is_over(&self) -> bool {
        self.waiting().pictures.is_over()
    }

    /// Whether nothing more comes.
    pub fn has_ended(&self) -> bool {
        self.waiting().pictures.has_ended()
    }
}

impl Waits for Line {
    fn open(&self) {
        let mut waiting = self.waiting();
        waiting.is_open = true;
        waiting.pump(&self.source);
    }

    fn pump(&self) {
        self.waiting().pump(&self.source);
    }

    fn deafen(&self) {
        let mut waiting = self.waiting();
        waiting.is_deaf = true;
        waiting.sounds.clear();
        waiting.there = 0;
    }
}

/// How long this piece is heard.
#[must_use]
pub fn length(sound: &Sound) -> Time {
    u64::from(sound.frames) * SECOND / u64::from(sound.rate)
}

impl Waiting {
    /// Give the sound what it has room for.
    fn pump(&mut self, source: &AppSrc) {
        if !self.is_open {
            return;
        }
        while source.current_level_time() < AHEAD {
            let Some(piece) = self.sounds.pop_front() else {
                break;
            };
            // When the sound does not take it, it says so itself and nobody hears it.
            let _ = source.push_sample(&sample(&piece.held, &piece.sound, piece.at));
        }
        if self.pictures.has_ended() && self.sounds.is_empty() && !self.is_told {
            self.is_told = true;
            let _ = source.end_of_stream();
        }
    }
}

/// A piece of sound for GStreamer, to be heard at `at`: a copy, as the decoder may change the
/// bytes in the memory.
#[must_use]
pub fn sample(held: &Held, sound: &Sound, at: Time) -> gst::Sample {
    let mut bytes = vec![0; held.bytes()];
    held.copy(&mut bytes);
    let mut buffer = gst::Buffer::from_mut_slice(bytes);
    let whole = buffer.make_mut();
    whole.set_pts(gst::ClockTime::from_nseconds(at));
    whole.set_duration(gst::ClockTime::from_nseconds(length(sound)));
    let sample = gst::Sample::builder().buffer(&buffer);
    sample.caps(&caps(sound)).build()
}

/// The form of a sound, as GStreamer names it.
fn caps(sound: &Sound) -> gst::Caps {
    let format = match sound.samples {
        Samples::S16 => "S16LE",
        Samples::F32 => "F32LE",
    };
    let channels = i32::from(sound.channels);
    let caps = gst::Caps::builder("audio/x-raw")
        .field("format", format)
        .field("layout", "interleaved")
        .field("rate", sound.rate as i32)
        .field("channels", channels);
    if channels > 2 {
        // Which loudspeaker is which is not known here, so GStreamer mixes them as they come.
        caps.field("channel-mask", gst::Bitmask::new(0)).build()
    } else {
        caps.build()
    }
}

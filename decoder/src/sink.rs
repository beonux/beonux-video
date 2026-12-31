// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which turn the pictures and the sound belong to, and when all of them are over.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use beonux_common::handover::Reader;
use gst::prelude::*;
use gst_app::AppSink;

use crate::asked::Asked;
use crate::life::Life;

/// What the sinks of a film share.
#[derive(Debug)]
pub struct Turns {
    /// The turn of the last jump.
    wanted: AtomicU32,
    /// The time at which the film begins. For most films it is 0, for MPEG files it is not.
    start: AtomicU64,
    ends: Mutex<Ends>,
    outs: Mutex<Vec<Asked>>,
    /// What the sinks do.
    pub life: Life,
}

/// A film has more than one sink, and they do not come at the same time.
#[derive(Debug)]
struct Ends {
    /// So many sinks are expected.
    count: usize,
    /// For each sink that is there, whether its first piece came, or its end.
    begun: Vec<bool>,
    /// For each sink that is there, the turn that is over for it.
    over: Vec<Option<u32>>,
    /// The turn whose end the window was told.
    told_over: Option<u32>,
    /// The film failed before it was over.
    failed: bool,
    /// The turn and the time of the last bytes, such as a line of the subtitles.
    told: (u32, u64),
}

impl Ends {
    fn are_over(&self, turn: u32) -> bool {
        // The pictures may come long after the sound, when nobody expected them any more. And
        // a film without any sink has nothing that could be over.
        let there = !self.over.is_empty() && self.over.len() >= self.count;
        there && !self.failed && self.over.iter().all(|&over| over == Some(turn))
    }

    /// Whether the window has to be told now that this turn is over. It is told once.
    fn close(&mut self, turn: u32) -> bool {
        self.are_over(turn) && self.told_over.replace(turn) != Some(turn)
    }
}

impl Turns {
    /// `start`: the time at which the film begins, when it is known already.
    pub fn new(turn: u32, start: Option<u64>) -> Arc<Self> {
        Arc::new(Self {
            wanted: AtomicU32::new(turn),
            start: AtomicU64::new(start.unwrap_or(u64::MAX)),
            ends: Mutex::new(Ends {
                count: usize::MAX,
                begun: Vec::new(),
                over: Vec::new(),
                told_over: None,
                failed: false,
                told: (0, 0),
            }),
            outs: Mutex::default(),
            life: Life::default(),
        })
    }

    fn ends(&self) -> MutexGuard<'_, Ends> {
        self.ends.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The film will have so many sinks.
    pub fn expect(&self, count: usize) {
        self.ends().count = count;
    }

    /// How many sinks are there, and how many have no piece yet or are missing. GStreamer says
    /// that all are ready as soon as the sound is, when the pictures have no sink by then.
    pub fn count(&self) -> (usize, usize) {
        let ends = self.ends();
        let begun = ends.begun.iter().filter(|begun| **begun).count();
        (ends.over.len(), ends.count.saturating_sub(begun))
    }

    /// The time at which the film begins. It is known when every sink has its first piece.
    pub fn start(&self) -> u64 {
        match self.start.load(Ordering::SeqCst) {
            u64::MAX => 0,
            start => start,
        }
    }

    /// The turn of the last jump, or of the opening.
    pub fn wanted(&self) -> u32 {
        self.wanted.load(Ordering::SeqCst)
    }

    /// A jump begins. What comes out of the film from the next flush on belongs to `turn`.
    pub fn begin(&self, turn: u32) {
        self.wanted.store(turn, Ordering::SeqCst);
    }

    /// Whether every sink has come to the end of this turn, now that `sink` has.
    fn end(&self, sink: usize, turn: u32) -> bool {
        // Both under one lock, so that only one of two sinks is the last.
        let mut ends = self.ends();
        (ends.begun[sink], ends.over[sink]) = (true, Some(turn));
        ends.close(turn)
    }

    /// Ask the sinks whether they are at their end, and tell the window when all of them are.
    /// GStreamer says it once for each, and says nothing to a sink that just changes its
    /// state. And how many sinks a film has may be known only after the last of them has
    /// ended. True when the window was told now.
    pub fn catch_up(&self, turn: u32, reader: &Reader) -> bool {
        let outs = self.outs.lock().unwrap_or_else(PoisonError::into_inner);
        let mut ends = self.ends();
        for one in outs.iter().filter(|one| one.is_over()) {
            ends.over[one.number] = Some(one.turn());
        }
        let is_last = ends.close(turn);
        drop(ends);
        // When the window is gone, the orders say so.
        is_last && reader.end(turn).is_ok()
    }

    /// The film does not go on. False when the window was told already that this turn is over:
    /// it hears of the end or of the trouble, and never of both.
    pub fn fail(&self) -> bool {
        let mut ends = self.ends();
        ends.failed = ends.told_over != Some(self.wanted.load(Ordering::SeqCst));
        ends.failed
    }

    /// Whether the window was told that this turn is over.
    pub fn is_over(&self, turn: u32) -> bool {
        self.ends().told_over == Some(turn)
    }

    /// Send bytes that are due at `time`, or at the time of the last ones when that is later.
    /// Nothing when this turn is over. The window hears nobody any more who speaks after the
    /// end, or goes back in time.
    pub fn in_order<T>(&self, turn: u32, time: u64, send: impl FnOnce(u64) -> T) -> Option<T> {
        // The end is told only after this lock is open again.
        let mut ends = self.ends();
        if ends.told_over == Some(turn) {
            return None;
        }
        let last = if ends.told.0 == turn { ends.told.1 } else { 0 };
        ends.told = (turn, time.max(last));
        Some(send(ends.told.1))
    }
}

/// One way out of the film: that of the pictures or that of the sound.
#[derive(Clone, Debug)]
pub struct Sink {
    turns: Arc<Turns>,
    number: usize,
    now: Arc<AtomicU32>,
    /// The turn and the time of the last piece.
    last: (u32, u64),
}

impl Sink {
    pub fn new(turns: &Arc<Turns>) -> Self {
        let mut ends = turns.ends();
        ends.over.push(None);
        ends.begun.push(false);
        Self {
            turns: Arc::clone(turns),
            number: ends.over.len() - 1,
            now: Arc::new(AtomicU32::new(turns.wanted.load(Ordering::SeqCst))),
            last: (0, 0),
        }
    }

    /// A way out that nobody waits for, such as that of the subtitles: many films have none
    /// for minutes.
    pub fn beside(turns: &Arc<Turns>) -> Self {
        Self {
            turns: Arc::clone(turns),
            number: usize::MAX,
            now: Arc::new(AtomicU32::new(turns.wanted.load(Ordering::SeqCst))),
            last: (0, 0),
        }
    }

    /// The time at which the film begins.
    pub fn start(&self) -> u64 {
        self.turns.start()
    }

    /// What all sinks of the film share.
    pub fn turns(&self) -> &Turns {
        &self.turns
    }

    /// Follow the jumps that come through this pad. A jump empties the film first, and only
    /// what comes after that belongs to it.
    pub fn follow(&self, pad: &gst::Pad) {
        let (turns, now) = (Arc::clone(&self.turns), Arc::clone(&self.now));
        pad.add_probe(gst::PadProbeType::EVENT_FLUSH, move |_, probe| {
            if probe
                .event()
                .is_some_and(|event| event.type_() == gst::EventType::FlushStop)
            {
                now.store(turns.wanted.load(Ordering::SeqCst), Ordering::SeqCst);
            }
            gst::PadProbeReturn::Ok
        });
    }

    /// This is the part of GStreamer that can be asked whether this way is at its end.
    pub fn ask(&self, sink: &AppSink) {
        let outs = self.turns.outs.lock();
        let mut outs = outs.unwrap_or_else(PoisonError::into_inner);
        outs.push(Asked::new(sink, self.number, &self.now));
    }

    /// What all sinks of the film do.
    pub fn life(&self) -> &Life {
        &self.turns.life
    }

    /// The turn that comes out of the film now.
    pub fn turn(&self) -> u32 {
        self.now.load(Ordering::SeqCst)
    }

    /// This is the first sample of the film. It begins with the earliest one of all sinks.
    pub fn begin(&self, sample: &gst::Sample) {
        if let Some(time) = time(sample) {
            self.turns.start.fetch_min(time, Ordering::SeqCst);
        }
        self.turns.ends().begun[self.number] = true;
    }

    /// The turn of this sample, and its time in the film. Nothing when it lies before the
    /// place that a person jumped to. The time never goes back within a turn, whatever a
    /// damaged film says.
    pub fn place(&mut self, sample: &gst::Sample) -> Option<(u32, u64)> {
        let turn = self.turn();
        let last = if self.last.0 == turn { self.last.1 } else { 0 };
        let time = match sample.buffer()?.pts() {
            Some(_) => time(sample)?.saturating_sub(self.turns.start()),
            None => last,
        };
        self.last = (turn, time.max(last));
        Some(self.last)
    }

    /// This way has come to its end. The last one says it to the window.
    pub fn end(&self, reader: &Reader) {
        let turn = self.turn();
        if self.turns.end(self.number, turn) {
            // When the window is gone, the orders say so.
            let _ = reader.end(turn);
        }
    }
}

/// The time of a sample, as the film counts it. Nothing when it has none, or when it lies
/// outside the part that was asked for.
fn time(sample: &gst::Sample) -> Option<u64> {
    let segment = part(sample)?;
    let time = segment.to_stream_time(sample.buffer()?.pts()?)?;
    Some(time.nseconds())
}

/// The part of the film that this belongs to, when it is told in time.
pub fn part(sample: &gst::Sample) -> Option<&gst::FormattedSegment<gst::ClockTime>> {
    let part = sample.segment();
    part.and_then(|part| part.downcast_ref())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::support::sample;

    fn caps() -> gst::Caps {
        gst::init().unwrap();
        gst::Caps::builder("audio/x-raw").build()
    }

    #[test]
    fn a_film_begins_with_the_earliest_of_all_its_sinks() {
        let caps = caps();
        let turns = Turns::new(0, None);
        assert_eq!(turns.start(), 0, "it is not known yet");
        let (mut pictures, sound) = (Sink::new(&turns), Sink::new(&turns));
        pictures.begin(&sample(&caps, vec![0], Some(540)));
        sound.begin(&sample(&caps, vec![0], Some(500)));
        sound.begin(&sample(&caps, vec![0], None));
        assert_eq!(turns.start(), 500_000_000);
        let place = pictures.place(&sample(&caps, vec![0], Some(540)));
        assert_eq!(place, Some((0, 40_000_000)));
    }

    #[test]
    fn the_time_never_goes_back() {
        let caps = caps();
        let mut sink = Sink::new(&Turns::new(3, Some(0)));
        let mut place = |time| sink.place(&sample(&caps, vec![0], time));
        assert_eq!(place(Some(300)), Some((3, 300_000_000)));
        assert_eq!(place(Some(200)), Some((3, 300_000_000)));
        assert_eq!(
            place(None),
            Some((3, 300_000_000)),
            "it has no time of its own"
        );
        assert_eq!(place(Some(310)), Some((3, 310_000_000)));
        assert_eq!(
            place(Some(60)),
            None,
            "it lies before the part that was asked for"
        );
    }

    #[test]
    fn bytes_come_before_the_end_and_in_order() {
        let turns = Turns::new(0, Some(0));
        let sink = Sink::new(&turns);
        turns.expect(1);
        let send = |turn, time| turns.in_order(turn, time, |time| time);
        // A film may say its subtitles in any order, and what it is comes at 0.
        let times = [5, 9, 7, 0].map(|time| send(0, time));
        assert_eq!(times, [Some(5), Some(9), Some(9), Some(9)]);
        assert!(turns.end(sink.number, 0));
        assert_eq!(send(0, 10), None, "the window has heard the end");
        assert_eq!(send(1, 3), Some(3), "a jump begins anew");
    }

    #[test]
    fn a_sample_without_a_piece_or_a_part_has_no_time() {
        let caps = caps();
        let mut sink = Sink::new(&Turns::new(0, None));
        let whole = sample(&caps, vec![0], Some(500));
        let buffer = whole.buffer_owned().unwrap();
        let time = gst::FormattedSegment::<gst::ClockTime>::new();
        let bytes = gst::FormattedSegment::<gst::format::Bytes>::new();
        let of = gst::Sample::builder;
        for given in [of().segment(&time), of().buffer(&buffer).segment(&bytes)] {
            let given = given.build();
            sink.begin(&given);
            assert_eq!((sink.place(&given), sink.start()), (None, 0));
        }
    }

    #[test]
    fn a_sink_is_missing_until_its_first_piece_is_there() {
        let caps = caps();
        let turns = Turns::new(0, None);
        let (sound, pictures) = (Sink::new(&turns), Sink::new(&turns));
        turns.expect(2);
        assert_eq!(turns.count(), (2, 2));
        sound.begin(&sample(&caps, vec![0], Some(500)));
        sound.begin(&sample(&caps, vec![0], Some(520)));
        assert_eq!(turns.count(), (2, 1), "the pictures come later");
        // A stream may end without any piece, and then nobody waits for one.
        turns.end(pictures.number, 0);
        assert_eq!(turns.count(), (2, 0));
    }

    #[test]
    fn a_turn_is_over_when_every_sink_is_at_its_end() {
        gst::init().unwrap();
        let turns = Turns::new(1, None);
        let (first, second) = (Sink::new(&turns), Sink::new(&turns));
        assert_eq!(turns.count(), (2, usize::MAX), "nobody knows how many come");
        turns.expect(2);
        assert!(!turns.end(first.number, 1));
        assert!(!turns.end(second.number, 0), "that was the turn before");
        assert!(turns.end(second.number, 1));
        assert!(turns.is_over(1) && !turns.is_over(2));
    }

    #[test]
    fn a_sink_that_nobody_expected_counts_too() {
        gst::init().unwrap();
        let turns = Turns::new(1, None);
        let sound = Sink::new(&turns);
        turns.expect(2);
        assert!(!turns.end(sound.number, 1), "the pictures are missing");
        turns.expect(1);
        let pictures = Sink::new(&turns);
        assert!(!turns.end(sound.number, 1));
        assert!(turns.end(pictures.number, 1));
    }

    #[test]
    fn the_window_hears_of_the_end_or_of_the_trouble() {
        gst::init().unwrap();
        let film = |turn| {
            let turns = Turns::new(turn, None);
            turns.expect(1);
            (Sink::new(&turns), turns)
        };
        let (sink, turns) = film(1);
        assert!(turns.fail() && turns.fail());
        let empty = Turns::new(1, None);
        empty.expect(0);
        assert!(!empty.is_over(1) && empty.fail(), "nothing came out");
        assert!(!turns.end(sink.number, 1), "it failed before");
        let (sink, turns) = film(1);
        assert!(turns.end(sink.number, 1));
        assert!(!turns.fail(), "it was over before");
        turns.begin(2);
        assert!(turns.fail(), "the next turn is not over");
    }

    #[test]
    fn a_turn_begins_when_the_old_pieces_are_gone() {
        gst::init().unwrap();
        let turns = Turns::new(0, None);
        let sink = Sink::new(&turns);
        // As in a film: the event comes from the part before.
        let end = gst::ElementFactory::make("fakesink").build().unwrap();
        let (pad, into) = (
            gst::Pad::new(gst::PadDirection::Src),
            end.static_pad("sink"),
        );
        let into = into.unwrap();
        pad.link(&into).unwrap();
        for pad in [&pad, &into] {
            pad.set_active(true).unwrap();
        }
        sink.follow(&into);
        turns.begin(1);
        pad.push_event(gst::event::FlushStart::new());
        assert_eq!(sink.turn(), 0, "a piece may still be on its way");
        pad.push_event(gst::event::FlushStop::new(true));
        assert_eq!(sink.turn(), 1);
    }

    #[test]
    fn only_one_of_two_sinks_is_the_last() {
        for turn in 0..2_000 {
            let turns = Turns::new(turn, None);
            let sinks = [Sink::new(&turns), Sink::new(&turns)];
            turns.expect(2);
            let last = |sink: &Sink| u32::from(turns.end(sink.number, turn));
            let said = std::thread::scope(|scope| {
                let other = scope.spawn(|| last(&sinks[0]));
                last(&sinks[1]) + other.join().unwrap()
            });
            assert_eq!(said, 1);
        }
    }
}

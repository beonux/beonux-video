// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the decoder does when the window or GStreamer says something.

use std::fs::File;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use beonux_video::ask::{write_film, Trouble, Wish, FILM, TROUBLE};
use beonux_video::Speed;
use gst::StreamCollection;

use crate::film::describe;
use crate::pipeline::{trouble, Choice, News, Out, Way};
use crate::text::tell;

/// So long may the whole film take to say what is in it.
const PATIENCE: Duration = Duration::from_secs(10);
/// So long may its sound take after its pictures, or the other way round.
const REST: Duration = Duration::from_secs(2);

/// The decoder looks so often whether the film still moves.
const LOOK: Duration = Duration::from_secs(1);
/// When nothing moved in so many looks after each other, nothing will.
const LOOKS: u32 = 4;
/// A look that comes so late says nothing about the film: the whole computer stood still,
/// for example without memory.
const HELD_UP: Duration = Duration::from_millis(500);

/// What the decoder waits for.
#[derive(Debug)]
pub enum Call {
    /// A wish of the window, in this turn.
    Wish(u32, Wish),
    /// News of the way with this number.
    News(u32, News),
    /// Nothing came for as long as the decoder wants to wait.
    Late,
    /// The window is gone.
    Gone,
}

/// Reads one film.
pub struct Decoder {
    film: File,
    out: Out,
    tell: Sender<Call>,
    /// The way that is open.
    way: Option<Way>,
    /// The number of that way.
    number: u32,
    /// Its first picture is there.
    ready: bool,
    /// Something came out of it already.
    played: bool,
    /// Before it is ready: when the film plays with the sinks that it has. After that: when
    /// the decoder looks whether it still moves.
    until: Option<Instant>,
    /// What had moved when it looked last.
    moved: u64,
    /// In so many looks after each other nothing had moved.
    still: u32,
    /// The way has come to a bad end, and the window knows.
    failed: bool,
    streams: Option<StreamCollection>,
    /// Some part of the film cannot be read here.
    choice: Choice,
    speed: Speed,
    /// The turn that the window has begun last.
    turn: u32,
    /// The place of a jump that waits until the way is ready.
    jump: Option<u64>,
    /// The time at which the film begins, when it is known.
    start: Option<u64>,
    /// The window knows what the film is, and whether it knows the size of the pictures too.
    told: Option<bool>,
}

impl Decoder {
    pub fn new(film: File, choice: Choice, out: Out, tell: Sender<Call>) -> Self {
        Self {
            film,
            out,
            tell,
            way: None,
            number: 0,
            ready: false,
            played: false,
            until: None,
            moved: 0,
            still: 0,
            failed: false,
            streams: None,
            choice,
            speed: Speed::default(),
            turn: 0,
            jump: None,
            start: None,
            told: None,
        }
    }

    /// Open the film and do what the window says until it is gone.
    pub fn serve(&mut self, calls: &Receiver<Call>) {
        self.open();
        while self.heed(calls) {}
    }

    /// Do what the next call asks for. False when the window is gone.
    fn heed(&mut self, calls: &Receiver<Call>) -> bool {
        match self.next(calls) {
            Some(Call::Wish(turn, wish)) => self.follow(turn, wish),
            Some(Call::News(number, news)) if number == self.number => self.hear(news),
            // A way that is closed has nothing more to say.
            Some(Call::News(..)) => {}
            Some(Call::Late) if self.ready => self.look(),
            Some(Call::Late) => self.settle(),
            Some(Call::Gone) | None => return false,
        }
        true
    }

    fn next(&self, calls: &Receiver<Call>) -> Option<Call> {
        let Some(until) = self.until else {
            return calls.recv().ok();
        };
        let left = until.saturating_duration_since(Instant::now());
        match calls.recv_timeout(left) {
            Err(RecvTimeoutError::Timeout) => Some(Call::Late),
            call => call.ok(),
        }
    }

    /// Make a new way for the film, as it was chosen.
    fn open(&mut self) {
        // The old one must be closed first: both would write into the same places.
        self.way = None;
        self.number += 1;
        (self.ready, self.played, self.failed) = (false, false, false);
        self.streams = None;
        self.until = Some(Instant::now() + PATIENCE);
        let (tell, number) = (self.tell.clone(), self.number);
        let tell = move |news| {
            let _ = tell.send(Call::News(number, news));
        };
        let way = Way::new(
            &self.film,
            self.choice,
            self.turn,
            self.start,
            &self.out,
            tell,
        );
        self.way = way.map_err(|error| self.fail(trouble(&error))).ok();
    }

    fn follow(&mut self, turn: u32, wish: Wish) {
        match wish {
            Wish::Jump(place) => {
                (self.turn, self.jump) = (turn, Some(place));
                if self.failed {
                    // Perhaps the part that is wanted now is whole.
                    return self.open();
                }
                self.go();
            }
            Wish::Sound(number) => self.choice.sound = number,
            Wish::Speed(speed) => self.speed = speed,
            Wish::Copies => self.choice.copies = true,
            Wish::Subtitles(number) => self.choice.subtitles = number,
        }
    }

    fn hear(&mut self, news: News) {
        match news {
            News::Streams(streams) => {
                let is_readable = self.way.as_ref().is_none_or(|way| way.expect(&streams));
                self.streams = Some(streams);
                if !is_readable {
                    self.fail(Trouble::Unknown);
                }
            }
            News::Begun if self.ready => self.complete(),
            News::Begun => self.hurry(),
            News::Failed(why) => self.fail(why),
            News::Ready => self.begin(),
        }
    }

    /// The sinks that are there have their first piece. It is said again after every jump.
    fn begin(&mut self) {
        let missing = self.way.as_ref().map_or(0, |way| way.sinks().1);
        if missing == 0 && !self.ready {
            self.start();
        }
    }

    /// Wait only a little longer for the sinks that are missing.
    fn hurry(&mut self) {
        let rest = Instant::now() + REST;
        self.until = self.until.map(|until| until.min(rest));
    }

    /// The pictures came so late that the film was told without their size. Tell it again.
    fn complete(&mut self) {
        let way = self.way.as_ref().filter(|_| self.told == Some(false));
        let told = way.and_then(|way| self.describe(way));
        self.told = told.or(self.told);
    }

    /// Do not wait any more.
    fn settle(&mut self) {
        self.until = None;
        let Some(way) = &self.way else { return };
        if way.sinks().0 == 0 {
            return self.fail(Trouble::Empty);
        }
        way.settle();
        self.start();
    }

    /// See whether the film still moves.
    fn look(&mut self) {
        let Some(way) = &self.way else { return };
        let late = self.until.is_some_and(|until| until.elapsed() > HELD_UP);
        let stuck = way.is_stuck(self.turn, &mut self.moved);
        self.still = if stuck && !late { self.still + 1 } else { 0 };
        if self.still == LOOKS {
            eprintln!("Nothing moves any more.");
            return self.fail(Trouble::Broken);
        }
        // When all of it came out, there is nothing to watch until the next jump.
        self.until = (!way.is_over(self.turn)).then(|| Instant::now() + LOOK);
    }

    fn start(&mut self) {
        self.ready = true;
        self.go();
    }

    /// Whether the film must be opened again before it goes on from `place`.
    fn is_new_way_needed(&self, way: &Way, place: u64) -> bool {
        // GStreamer cannot go back to the beginning of an MPEG file.
        let is_back = place == 0 && way.start() > 0 && self.played;
        is_back || way.choice != self.choice
    }

    /// Do the jump that waits, if there is one, and let the film play.
    fn go(&mut self) {
        let Some(way) = self.way.as_ref().filter(|_| self.ready) else {
            return;
        };
        (self.until, self.still) = (Some(Instant::now() + LOOK), 0);
        self.start = Some(way.start());
        if self.told.is_none() {
            self.told = self.describe(way);
        }
        let Some(place) = self.jump else {
            self.played = true;
            return way.play();
        };
        if self.is_new_way_needed(way, place) {
            return self.open();
        }
        // What comes out belongs to the turn in which the way was opened, until a jump.
        let is_at_its_start = !self.played && place == 0 && way.turn() == self.turn;
        if !is_at_its_start || self.speed != Speed::Normal {
            way.jump(self.turn, place, f64::from(self.speed.percent()) / 100.0);
        }
        (self.jump, self.played) = (None, true);
        way.play();
    }

    /// Tell the window what the film is. Nothing when it has begun another turn meanwhile:
    /// then its jump is on the way, and the film is told with that.
    fn describe(&self, way: &Way) -> Option<bool> {
        let film = describe(
            self.streams.as_ref()?,
            way.pictures().as_deref(),
            way.length(),
        );
        let bytes = write_film(&film);
        let is_told = tell(&self.out.reader, self.turn, FILM, &bytes, 0)?;
        is_told.then_some(film.size.is_some())
    }

    /// The file was read, and there is nothing in it to see or to hear. A song is only heard.
    fn is_empty(&self) -> bool {
        let mut plays = gst::StreamType::AUDIO;
        plays.set(gst::StreamType::VIDEO, !self.choice.is_song);
        self.streams
            .as_ref()
            .is_some_and(|all| all.iter().all(|one| !one.stream_type().intersects(plays)))
    }

    /// Tell the window why the film does not play.
    fn fail(&mut self, why: Trouble) {
        if std::mem::replace(&mut self.failed, true) {
            return;
        }
        self.until = None;
        let guess = matches!(why, Trouble::Broken | Trouble::Empty);
        let why = match why {
            // GStreamer has no word of its own for a file with subtitles alone.
            _ if guess && self.is_empty() => Trouble::Empty,
            why => why,
        };
        if self.way.as_ref().is_none_or(Way::fail) {
            // When the window is gone, the orders say so.
            let _ = self.out.reader.note(self.turn, TROUBLE, why.number());
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::channel;

    use beonux_common::handover::words::Piece;
    use beonux_common::handover::{Event, Held, Window};

    use super::*;
    use crate::support;

    /// A decoder that is not locked in, with a film of the tests that is not opened yet.
    fn decoder(name: &str) -> (Window, Decoder, Receiver<Call>) {
        let (window, out) = support::pair();
        let (tell, calls) = channel();
        let film = support::film(name);
        let decoder = Decoder::new(film, Choice::default(), out, tell);
        (window, decoder, calls)
    }

    /// The same, and the film is ready.
    fn opened(name: &str) -> (Window, Decoder, Receiver<Call>) {
        let (window, mut decoder, calls) = decoder(name);
        decoder.open();
        while !decoder.ready {
            assert!(decoder.heed(&calls));
        }
        (window, decoder, calls)
    }

    /// The trouble that the window hears of.
    fn trouble_of(window: &mut Window) -> Trouble {
        loop {
            if let Event::Note { about, value } = window.hear().unwrap() {
                assert_eq!(about, TROUBLE);
                return Trouble::from_number(value);
            }
        }
    }

    #[test]
    fn a_film_without_a_way_out_is_empty() {
        let (mut window, mut decoder, _calls) = decoder("silent-wide.mp4");
        decoder.settle();
        assert!(!decoder.failed, "no film is open");
        decoder.open();
        decoder.begin();
        assert!(!decoder.ready, "nothing came out yet");
        decoder.settle();
        assert_eq!(trouble_of(&mut window), Trouble::Empty);
        decoder.fail(Trouble::Broken);
        decoder.out.reader.end(0).unwrap();
        assert!(
            matches!(window.hear().unwrap(), Event::End),
            "it says why once"
        );
    }

    #[test]
    fn a_film_without_sound_is_no_song() {
        let (mut window, mut decoder, calls) = decoder("silent-wide.mp4");
        decoder.choice.is_song = true;
        decoder.open();
        while !decoder.failed {
            assert!(decoder.heed(&calls));
        }
        assert_eq!(trouble_of(&mut window), Trouble::Empty);
    }

    #[test]
    fn a_film_plays_with_the_way_out_that_it_has() {
        let (mut window, mut decoder, calls) = decoder("h264.mp4");
        decoder.open();
        while decoder.way.as_ref().unwrap().sinks().0 == 0 {
            std::thread::yield_now();
        }
        decoder.settle();
        assert!(decoder.ready && !decoder.failed);
        drop(calls);
        while !matches!(window.hear().unwrap(), Event::End) {}
    }

    #[test]
    fn a_film_is_told_again_when_its_pictures_come_late() {
        let (mut window, mut decoder, _calls) = opened("h264.mp4");
        // As if only the sound had been there at first.
        decoder.told = Some(false);
        for _ in 0..3 {
            decoder.hear(News::Begun);
        }
        let is_told = |held: &Held| matches!(held.piece(), Piece::Bytes(_));
        let all = std::iter::from_fn(|| match window.hear().unwrap() {
            Event::End => None,
            event => Some(matches!(event, Event::Piece(held, _) if is_told(&held))),
        });
        let told = all.filter(|is_told| *is_told).count();
        assert_eq!(told, 2, "once at the start, and once with its size");
    }

    #[test]
    fn what_a_closed_way_says_does_not_count() {
        let (mut window, mut decoder, _) = decoder("silent-wide.mp4");
        let (tell, calls) = channel();
        let old = Call::News(0, News::Failed(Trouble::Protected));
        let no_subtitles = Call::Wish(0, Wish::Subtitles(None));
        for call in [old, no_subtitles, Call::Late, Call::Late, Call::Gone] {
            tell.send(call).unwrap();
        }
        decoder.serve(&calls);
        // The film was given no time to open, and nothing was wrong with it.
        assert_eq!(trouble_of(&mut window), Trouble::Empty);
    }

    #[test]
    fn a_ready_film_is_looked_after() {
        let (window, mut decoder, _) = opened("silent-wide.mp4");
        let (tell, calls) = channel();
        decoder.until = None;
        for call in [Call::Late, Call::Gone] {
            tell.send(call).unwrap();
        }
        // As `serve` does, without opening the film again.
        while decoder.heed(&calls) {}
        assert!(decoder.until.is_some() || decoder.way.as_ref().unwrap().is_over(0));
        // On a slow computer the film waits for a free place by now, and only this ends that.
        drop(window);
    }

    #[test]
    fn a_film_begins_in_the_turn_of_a_jump_to_its_start() {
        let (mut window, mut decoder, calls) = decoder("silent-wide.mp4");
        decoder.open();
        // A person goes back to the start before the first picture is there.
        let (about, place) = Wish::Jump(0).note();
        let turn = window.remote().new_turn(about, place).unwrap();
        decoder.follow(turn, Wish::Jump(0));
        while !decoder.ready {
            assert!(decoder.heed(&calls));
        }
        let ends =
            std::thread::spawn(move || while !matches!(window.hear().unwrap(), Event::End) {});
        let limit = Instant::now() + PATIENCE;
        while !ends.is_finished() && Instant::now() < limit {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(ends.is_finished(), "the window waits for ever");
    }

    #[test]
    fn a_film_that_does_not_move_any_more_is_broken() {
        let (mut window, mut decoder, _calls) = opened("silent-wide.mp4");
        // The window takes what comes, or a film on a slow computer would wait for it here.
        let hears = std::thread::spawn(move || trouble_of(&mut window));
        // Nobody lets anything out, so the film stands still.
        decoder.way.as_ref().unwrap().halt();
        while !decoder.failed {
            decoder.look();
        }
        assert_eq!(decoder.until, None);
        assert_eq!(hears.join().unwrap(), Trouble::Broken);
    }

    #[test]
    fn a_computer_that_stood_still_does_not_break_a_film() {
        let (mut window, mut decoder, _calls) = opened("silent-wide.mp4");
        let hears = std::thread::spawn(move || trouble_of(&mut window));
        decoder.way.as_ref().unwrap().halt();
        for _ in 0..=2 * LOOKS {
            decoder.until = Some(Instant::now() - 2 * HELD_UP);
            decoder.look();
            assert!(!decoder.failed, "the look came late");
        }
        let looks = (1..).find(|_| {
            decoder.look();
            decoder.failed
        });
        assert_eq!(looks, Some(LOOKS), "now each look is in time");
        assert_eq!(hears.join().unwrap(), Trouble::Broken);
    }

    #[test]
    fn after_the_end_no_trouble_is_told() {
        let (mut window, mut decoder, _calls) = opened("silent-wide.mp4");
        while !matches!(window.hear().unwrap(), Event::End) {}
        decoder.fail(Trouble::Broken);
        decoder.out.reader.end(0).unwrap();
        assert!(matches!(window.hear().unwrap(), Event::End));
        assert!(decoder.failed, "a jump opens the film again");
    }

    #[test]
    fn a_film_at_its_end_is_not_watched() {
        let (mut window, mut decoder, _calls) = opened("silent-wide.mp4");
        while !matches!(window.hear().unwrap(), Event::End) {}
        decoder.look();
        assert_eq!((decoder.until, decoder.failed), (None, false));
        decoder.follow(1, Wish::Jump(0));
        assert!(decoder.until.is_some(), "it plays again");
    }
}

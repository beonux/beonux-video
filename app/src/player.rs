// SPDX-License-Identifier: MIT OR Apache-2.0
//! One film that plays: the decoder, the sound and the state together, without a widget.

use std::fs::File;
use std::path::Path;
use std::sync::Arc;

use beonux_video::ask::{self, Trouble, Wish};
use beonux_video::film::{Time, SECOND};
use beonux_video::{Film, Follow, Playing, Speed};

use crate::line::{Line, Picture};
use crate::reader::{News, Reader};
use crate::sound::{Sound, Waits};
use crate::subtitles::Subtitles;

/// Some files say that they are longer than what is in them. The last picture then stays no
/// longer than this.
const REST: Time = 5 * SECOND;
/// A sound that comes later than this after the first picture is not waited for.
const LATE: Time = 200_000_000;

/// A film in a window.
#[derive(Debug)]
pub struct Player {
    playing: Playing,
    reader: Reader,
    sound: Sound<Line>,
    line: Arc<Line>,
    follow: Follow,
    /// A person wants it to play.
    is_wanted: bool,
    /// It does play: its clock runs.
    runs: bool,
    /// The decoder still works on a jump, so this one comes after it.
    next: Option<Time>,
    /// When the first picture after a jump was there.
    since: Option<Time>,
    /// When the last picture was shown and the last sound heard.
    over: Option<Time>,
    /// The film was not heard since the last jump.
    is_fresh: bool,
    /// The decoder has said what it is.
    is_known: bool,
    trouble: Option<Trouble>,
    /// The decoder has ended.
    is_gone: bool,
    /// The decoder was asked to copy the pictures.
    has_copies: bool,
    subtitles: Subtitles,
}

/// Why a film could not be opened.
#[derive(Debug)]
pub struct NotOpened(pub String);

impl Player {
    /// Open a film and play it as soon as its first picture is there. `decoder` is the program
    /// that reads it, `sink` the part of GStreamer that plays the sound, and `tell` is called
    /// on another thread: hand what it gets to [`Player::hear`].
    ///
    /// # Errors
    ///
    /// When the decoder or a part of GStreamer is not there.
    pub fn open(
        film: File,
        decoder: &Path,
        sink: &str,
        tell: impl Fn(News) + Send + 'static,
    ) -> Result<Self, NotOpened> {
        let sound = Sound::new(sink, Line::new).map_err(|error| NotOpened(error.to_string()))?;
        let line = Arc::clone(sound.line());
        let reader = Reader::open(decoder, film, Arc::clone(&line), tell);
        Ok(Self {
            playing: Playing::new(Film::default()),
            reader: reader.map_err(|error| NotOpened(error.to_string()))?,
            sound,
            line,
            follow: Follow::new(0, 0),
            is_wanted: true,
            runs: false,
            next: None,
            since: None,
            over: None,
            is_fresh: true,
            is_known: false,
            trouble: None,
            is_gone: false,
            has_copies: false,
            subtitles: Subtitles::default(),
        })
    }

    /// The film, and where it is.
    pub fn playing(&self) -> &Playing {
        &self.playing
    }

    /// The number of the process that reads the film.
    pub fn decoder(&self) -> u32 {
        self.reader.id()
    }

    /// Whether a person wants it to play. It may still look for its first picture.
    pub fn is_wanted(&self) -> bool {
        self.is_wanted
    }

    /// Whether the decoder has said what film it is.
    pub fn is_known(&self) -> bool {
        self.is_known
    }

    /// Why it does not go on.
    pub fn trouble(&self) -> Option<Trouble> {
        self.trouble
    }

    /// Whether play or a jump can lead anywhere. In a film with a damaged part a person can go
    /// on behind it, as long as its decoder is there.
    pub fn can_play(&self) -> bool {
        self.trouble.is_none() || self.is_known && !self.is_gone
    }

    /// Hear what the decoder says.
    pub fn hear(&mut self, news: News, now: Time) {
        match news {
            News::Film(film) => self.meet(film),
            // Only the first one says what is wrong.
            News::Trouble(turn, why) if turn == self.line.turn() => self.fail(why, now),
            News::Gone => {
                self.is_gone = true;
                self.fail(Trouble::Broken, now);
            }
            // Copies that cannot be shown either are no reason to ask for them again.
            News::Copies if self.has_copies => self.fail(Trouble::Broken, now),
            News::Copies => {
                self.has_copies = true;
                self.reader.wish(Wish::Copies);
                // The first picture never comes, so this does not wait for it.
                self.hold(now);
                self.begin(self.playing.place(now));
            }
            News::Line(turn, line) => self.hear_words(turn, line),
            News::Trouble(..) | News::Picture | News::End => (),
        }
    }

    fn hear_words(&mut self, turn: u32, line: ask::Line) {
        let is_new = turn == self.line.turn();
        is_new.then(|| self.subtitles.add(line));
    }

    fn meet(&mut self, film: Film) {
        // Told again, only the size can be new: when the pictures came long after the sound.
        if std::mem::replace(&mut self.is_known, true) {
            self.playing.complete(film.size);
            return;
        }
        let has_sound = !film.sounds.is_empty();
        let volume = self.playing.volume();
        self.playing = Playing::new(film);
        self.playing.set_volume(volume);
        if has_sound {
            self.sound.open();
        } else {
            self.line.deafen();
        }
    }

    fn fail(&mut self, why: Trouble, now: Time) {
        self.trouble.get_or_insert(why);
        self.pause(now);
    }

    /// Let it play. A film that is over begins again.
    pub fn play(&mut self, now: Time) {
        self.is_wanted = self.trouble.is_none();
        if self.playing.is_over(now) {
            self.jump_to(0, now);
        }
    }

    /// Hold it.
    pub fn pause(&mut self, now: Time) {
        self.is_wanted = false;
        self.hold(now);
    }

    fn hold(&mut self, now: Time) {
        self.runs = false;
        self.playing.pause(now);
        self.sound.pause();
    }

    /// Go to a place. Of many quick jumps only the last one counts.
    pub fn jump_to(&mut self, place: Time, now: Time) {
        self.hold(now);
        let place = self.playing.jump_to(place, now);
        self.next = Some(place);
        self.jump_next();
    }

    /// Go so many seconds on, or back.
    pub fn jump_by(&mut self, seconds: i32, now: Time) {
        let mut there = self.playing.clone();
        self.jump_to(there.jump_by(seconds, now), now);
    }

    /// Send the jump that waits, when the decoder is done with the one before.
    fn jump_next(&mut self) {
        let is_free = !self.is_searching() || self.trouble.is_some();
        if let Some(place) = self.next.take_if(|_| is_free) {
            self.begin(place);
        }
    }

    fn begin(&mut self, place: Time) {
        (self.next, self.since, self.over) = (None, None, None);
        self.is_fresh = true;
        self.subtitles.begin();
        let speed = self.playing.speed();
        let sent = self.line.begin(self.reader.remote(), place, speed);
        self.trouble = sent.err().map(|_| Trouble::Broken);
        // Nobody took the wish, so nobody will send a picture any more.
        self.is_gone = self.trouble.is_some();
        self.is_wanted &= !self.is_gone;
        self.sound.restart();
    }

    /// Play faster or slower, from the same place on.
    pub fn set_speed(&mut self, speed: Speed, now: Time) {
        self.playing.set_speed(speed, now);
        self.reader.wish(Wish::Speed(speed));
        self.jump_to(self.playing.place(now), now);
    }

    /// Play another sound of the film, from the same place on.
    pub fn choose_sound(&mut self, number: u32, now: Time) {
        if self.playing.sound() != Some(number) && self.playing.choose_sound(number) {
            self.reader.wish(Wish::Sound(number));
            self.jump_to(self.playing.place(now), now);
        }
    }

    /// Show these subtitles of the film, or none.
    pub fn choose_subtitles(&mut self, number: Option<u32>, now: Time) {
        self.subtitles = Subtitles::default();
        self.send_subtitles(number, now);
    }

    /// Show the subtitles of a file beside the film.
    pub fn show_file(&mut self, number: usize, lines: Vec<ask::Line>, now: Time) {
        self.subtitles = Subtitles::of_file(number, lines);
        self.send_subtitles(None, now);
    }

    /// Have the decoder send these. It begins with a jump to the same place.
    fn send_subtitles(&mut self, number: Option<u32>, now: Time) {
        if self.playing.subtitles() != number && self.playing.choose_subtitles(number) {
            self.reader.wish(Wish::Subtitles(number));
            self.jump_to(self.playing.place(now), now);
        }
    }

    /// The number of the file that the subtitles come from.
    pub fn file(&self) -> Option<usize> {
        self.subtitles.file()
    }

    /// What stands under the film now.
    pub fn words(&self, now: Time) -> String {
        self.subtitles.at(self.playing.place(now))
    }

    /// Make it louder or quieter, from 0 to 100. This ends muting.
    pub fn set_volume(&mut self, volume: u8) {
        self.playing.set_volume(volume);
        self.sound.set_volume(self.playing.volume());
    }

    /// Mute it, or let it be as loud as before.
    pub fn set_muted(&mut self, muted: bool) {
        self.playing.set_muted(muted);
        self.sound.set_volume(self.playing.volume());
    }

    /// The picture to show now, or nothing when the one that is shown stays. Ask once for each
    /// picture of the screen.
    pub fn tick(&mut self, now: Time) -> Option<Picture> {
        self.jump_next();
        self.playing.lengthen(self.line.newest());
        self.go_on(now);
        let due = self.line.take_due(self.playing.place(now));
        self.end_in_time(now);
        due
    }

    /// Stay with the sound, or begin as soon as there is something to see and to hear.
    fn go_on(&mut self, now: Time) {
        if self.runs {
            self.stay_with_the_sound(now);
        } else if self.is_wanted && self.is_ready(now) {
            self.start(now);
        }
    }

    fn end_in_time(&mut self, now: Time) {
        if self.is_at_its_end(now) {
            self.pause(now);
            self.playing.finish(now);
        }
    }

    /// Whether a picture may be due soon, so that somebody has to ask for it.
    pub fn is_busy(&self) -> bool {
        self.is_wanted || self.next.is_some()
    }

    /// Whether what a person sees and hears first is there.
    fn is_ready(&mut self, now: Time) -> bool {
        if self.next.is_some() || self.trouble.is_some() || self.is_searching() {
            return false;
        }
        let since = *self.since.get_or_insert(now);
        let is_silent = self.playing.film().sounds.is_empty();
        is_silent
            || self.line.there() > 0
            || self.line.has_ended()
            || now.saturating_sub(since) > LATE
    }

    /// Whether the decoder still works on the last jump. A film without pictures begins with
    /// its sound.
    fn is_searching(&self) -> bool {
        let is_sound_alone = self.is_known && self.playing.film().size.is_none();
        let is_heard = is_sound_alone && (self.line.there() > 0 || self.line.is_deaf());
        self.line.is_searching() && !is_heard
    }

    fn start(&mut self, now: Time) {
        self.runs = true;
        if std::mem::take(&mut self.is_fresh) {
            self.follow = Follow::new(self.playing.place(now), now);
        }
        self.follow.go_on(now);
        self.playing.play(now);
        self.sound.play();
    }

    fn stay_with_the_sound(&mut self, now: Time) {
        let (heard, there) = (self.sound.heard(), self.line.there());
        self.follow.hear(heard, there, &mut self.playing, now);
        if self.follow.is_alone() {
            // What nobody hears must not take the room of the pictures.
            self.line.skip_sound(self.follow.missed(&self.playing, now));
        }
    }

    /// The last picture was shown and the last sound heard.
    fn is_at_its_end(&mut self, now: Time) -> bool {
        const STEP: Time = SECOND / 20;
        let left = self.line.there().saturating_sub(self.sound.heard());
        let is_heard = left < STEP || self.follow.is_alone();
        if !self.runs || !self.line.is_over() || !is_heard {
            return false;
        }
        let over = *self.over.get_or_insert(now);
        let is_long = self.playing.film().length.is_some();
        !is_long || self.playing.is_over(now) || now.saturating_sub(over) > REST
    }
}

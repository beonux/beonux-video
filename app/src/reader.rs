// SPDX-License-Identifier: MIT OR Apache-2.0
//! The decoder, as the window sees it: a process that reads one film, and a thread that
//! listens to it.

use std::fs::File;
use std::io::Result;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::Duration;

use beonux_common::handover::words::{Bytes, Piece};
use beonux_common::handover::{hand, Event, Handover, Held, Remote, Window};
use beonux_video::ask::{self, read_film, read_line, Trouble, Wish, COPY, FILM, LINE, TROUBLE};
use beonux_video::Film;

use crate::line::{Line, Picture};

/// So many pictures and pieces of sound can be on their way.
const PLACES: u8 = 12;
/// A picture of 7680 by 4320 with 10 bits. Memory that nobody writes to costs nothing.
const PLACE: usize = 7680 * 4320 * 3;
/// A picture that the graphics card has not finished by then is left out.
const PAINTING: Duration = Duration::from_millis(100);

/// What the window hears while a film plays. Pictures and sound go to the [`Line`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum News {
    /// What is known about the film. It comes first.
    Film(Film),
    /// In this turn, these words stand under the film for a while.
    Line(u32, ask::Line),
    /// The first picture after a jump is there.
    Picture,
    /// Nothing more comes after this turn.
    End,
    /// The film does not go on in this turn. The decoder can try another place.
    Trouble(u32, Trouble),
    /// The graphics card cannot share its pictures with the window.
    Copies,
    /// The decoder has ended.
    Gone,
}

/// The decoder of one film. It ends when this is dropped.
#[derive(Debug)]
pub struct Reader {
    child: Child,
    remote: Remote,
}

impl Reader {
    /// Start `program` with a film. `tell` is called on another thread.
    ///
    /// # Errors
    ///
    /// When the program is not there, or when Linux has no memory left.
    pub fn open(
        program: &Path,
        film: File,
        line: Arc<Line>,
        tell: impl Fn(News) + Send + 'static,
    ) -> Result<Self> {
        let started = Handover::new(PLACES, PLACE).and_then(|made| {
            let Handover { mut window, files } = made;
            let cards = window.open_cards();
            let all = cards.map(|cards| [film.into()].into_iter().chain(files).chain([cards]));
            let mut command = Command::new(program);
            command.args([PLACES.to_string(), PLACE.to_string()]);
            command.stdin(Stdio::null()).stdout(Stdio::null());
            let child = all.and_then(|all| {
                hand(&mut command, all.collect());
                command.spawn()
            });
            child.map(|child| (child, window))
        });
        let (child, mut window) = started?;
        let remote = window.remote();
        std::thread::spawn(move || {
            while let Ok(event) = window.hear() {
                hear(&window, event, &line, &tell);
            }
            tell(News::Gone);
        });
        Ok(Self { child, remote })
    }

    /// The number of its process.
    pub fn id(&self) -> u32 {
        self.child.id()
    }

    /// The way to give orders.
    pub fn remote(&self) -> &Remote {
        &self.remote
    }

    /// Ask for something that counts from the next jump on. When the decoder has ended, the
    /// window hears of it.
    pub fn wish(&self, wish: Wish) {
        let (about, value) = wish.note();
        let _ = self.remote.note(about, value);
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        // It reads only, so it can end at any time. It must not stay behind as a zombie.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn hear(window: &Window, event: Event, line: &Line, tell: &impl Fn(News)) {
    let turn = window.turn();
    match event {
        Event::Card(held, time) if held.is_ready(PAINTING) => {
            show(line, turn, time, Picture::Card(held), tell);
        }
        Event::Piece(held, time) => piece(held, time, turn, line, tell),
        Event::End if line.end(turn) => tell(News::End),
        Event::Note {
            about: TROUBLE,
            value,
        } => tell(News::Trouble(turn, Trouble::from_number(value))),
        Event::Note { about: COPY, .. } => tell(News::Copies),
        // The graphics library would wait without an end for a picture that is not finished. The
        // others are the end of an old turn, and what only a newer decoder says.
        Event::Card(..) | Event::End | Event::Note { .. } => (),
    }
}

fn piece(held: Held, time: u64, turn: u32, line: &Line, tell: &impl Fn(News)) {
    match held.piece() {
        Piece::Picture(form) => show(line, turn, time, Picture::Copy(held, form), tell),
        Piece::Sound(sound) => line.add_sound(turn, time, held, sound),
        Piece::Bytes(Bytes { about: FILM, .. }) => {
            let mut bytes = vec![0; held.bytes()];
            held.copy(&mut bytes);
            let broken = News::Trouble(turn, Trouble::Broken);
            tell(read_film(&bytes).map_or(broken, News::Film));
        }
        Piece::Bytes(Bytes { about: LINE, .. }) => {
            let mut bytes = vec![0; held.bytes()];
            held.copy(&mut bytes);
            // One that cannot be shown is left out: the film is there without it.
            let line = read_line(&bytes, time);
            line.into_iter()
                .for_each(|line| tell(News::Line(turn, line)));
        }
        Piece::Bytes(_) => (),
    }
}

fn show(line: &Line, turn: u32, time: u64, picture: Picture, tell: &impl Fn(News)) {
    if line.add_picture(turn, time, picture) {
        tell(News::Picture);
    }
}

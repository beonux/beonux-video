// SPDX-License-Identifier: MIT OR Apache-2.0
//! A decoder that is none. It says what a real one says seldom or never.
//!
//! The window starts this very program in the place of the decoder. What it does is written in
//! the "film", as words.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::os::fd::{AsFd, OwnedFd};

use beonux_common::handover::card::{Card, Plane};
use beonux_common::handover::words::{Bytes, Order, Picture, Piece, Points, Samples, Sound};
use beonux_common::handover::{received, Reader, Shown};
use beonux_video::ask::{write_film, write_line, Line, Trouble, Wish, COPY, FILM, LINE, TROUBLE};
use beonux_video::film::{Track, SECOND};
use beonux_video::Film;

use crate::buffer::made;

const WIDE: u32 = 64;
const HIGH: u32 = 36;
/// An order of the points that no graphics card has.
const STRANGE: u64 = 0x7f00_0000_0000_0007;

/// Whether the window has started this program as a decoder: with two numbers.
pub fn is_wanted() -> bool {
    let words: Vec<String> = std::env::args().skip(1).collect();
    words.len() == 2 && words.iter().all(|word| word.parse::<usize>().is_ok())
}

struct Pretend {
    reader: Reader,
    cards: OwnedFd,
    turn: u32,
}

/// Do what the film says, again for each turn, until the window is gone.
pub fn read() {
    let [count, size] = [1, 2].map(|at| std::env::args().nth(at).unwrap().parse().unwrap());
    let files = <[OwnedFd; 5]>::try_from(received().unwrap()).unwrap();
    let [film, memory, pieces, orders, cards] = files;
    let (reader, mut orders) = Reader::new([memory, pieces, orders], count as u8, size).unwrap();
    let mut words = String::new();
    let mut film = File::from(film);
    film.seek(SeekFrom::Start(0)).unwrap();
    film.read_to_string(&mut words).unwrap();
    let mut pretend = Pretend {
        reader,
        cards,
        turn: 0,
    };
    let mut are_copies = false;
    pretend.play(&words, are_copies);
    while let Ok(order) = orders.hear() {
        match order {
            Order::Turn(turn) => {
                pretend.turn = turn;
                pretend.play(&words, are_copies);
            }
            Order::Note { about, value } => {
                are_copies |= Wish::from_note(about, value) == Some(Wish::Copies);
            }
            _ => (),
        }
    }
}

/// What is told about this film.
fn film(word: &str) -> Vec<u8> {
    let track = Track {
        number: 0,
        language: None,
        name: None,
    };
    let has_sound = !["silent-film", "endless-film"].contains(&word);
    let has_pictures = word != "heard-film";
    let film = Film {
        length: (word != "endless-film").then_some(SECOND),
        size: has_pictures.then_some((WIDE, HIGH)),
        sounds: if has_sound { vec![track] } else { Vec::new() },
        ..Film::default()
    };
    write_film(&film)
}

impl Pretend {
    fn play(&mut self, words: &str, are_copies: bool) {
        for word in words.split_whitespace().filter(|word| *word != "nothing") {
            self.obey(word, are_copies);
        }
    }

    fn obey(&mut self, word: &str, are_copies: bool) {
        match word {
            "copy" | "card" | "strange-card" if are_copies => {
                self.show(Points::Nv12, [2, 2, 2, 0], 0)
            }
            "copy" => self.reader.note(self.turn, COPY, 0).unwrap(),
            "card" => self.show_card(0),
            "strange-card" => self.show_card(STRANGE),
            "old-end" => (0..self.turn).for_each(|turn| self.reader.end(turn).unwrap()),
            "end" => self.reader.end(self.turn).unwrap(),
            _ => self.say(word),
        }
    }

    /// The first part is damaged, and what follows a jump is not.
    fn fail(&self) {
        if self.turn == 0 {
            let why = Trouble::Broken.number();
            self.reader.note(self.turn, TROUBLE, why).unwrap();
        }
    }

    fn say(&self, word: &str) {
        match word {
            "film" | "silent-film" | "heard-film" | "endless-film" => {
                self.send(FILM, &film(word));
            }
            "no-film" => self.send(FILM, &[7; 3]),
            "bytes" => self.send(99, &[7; 3]),
            "note" => self.reader.note(self.turn, 99, 7).unwrap(),
            "trouble" => self.fail(),
            "sound" => self.sound(),
            "lines" => {
                let (shown, text) = (0..SECOND, "x".repeat(2000));
                self.flood(LINE, write_line(&Line { shown, text }));
            }
            "films" => self.flood(FILM, film("silent-film")),
            _ => self.show_form(word),
        }
    }

    /// The same without an end, until the window takes no more or is gone.
    fn flood(&self, about: u8, bytes: Vec<u8>) {
        let (reader, turn, length) = (self.reader.clone(), self.turn, bytes.len() as u32);
        // On a thread of its own, as this one hears which places are free again.
        std::thread::spawn(move || {
            while let Ok(Some(mut room)) = reader.room(turn, 0) {
                room.write(0, &bytes).unwrap();
                if room.send(Piece::Bytes(Bytes { about, length }), 0).is_err() {
                    break;
                }
            }
        });
    }

    fn show_form(&self, word: &str) {
        let forms = [
            ("nv12", Points::Nv12, [2, 2, 2, 1], 0),
            ("i420", Points::I420, [1, 1, 1, 0], SECOND / 25),
            ("p010", Points::P010, [9, 16, 9, 0], SECOND / 12),
            ("bgra", Points::Bgra, [2, 2, 2, 0], 0),
        ];
        let form = forms.into_iter().find(|form| form.0 == word);
        let (_, points, colours, time) = form.expect("a word that is known");
        self.show(points, colours, time);
    }

    fn send(&self, about: u8, bytes: &[u8]) {
        let length = bytes.len() as u32;
        self.give(Piece::Bytes(Bytes { about, length }), bytes, 0);
    }

    fn give(&self, piece: Piece, bytes: &[u8], time: u64) {
        let room = self.reader.room(self.turn, 0).unwrap();
        let mut room = room.expect("nothing was asked for in between");
        room.write(0, bytes).unwrap();
        room.send(piece, time).unwrap();
    }

    fn show(&self, points: Points, colours: [u8; 4], time: u64) {
        let picture = Piece::Picture(Picture {
            points,
            width: WIDE,
            height: HIGH,
            row: WIDE * 4,
            colours,
        });
        self.give(picture, &vec![99; picture.bytes().unwrap()], time);
    }

    /// A second of silence for six loudspeakers.
    fn sound(&self) {
        let sound = Piece::Sound(Sound {
            samples: Samples::S16,
            channels: 6,
            rate: 8_000,
            frames: 8_000,
        });
        self.give(sound, &vec![0; sound.bytes().unwrap()], 0);
    }

    /// A buffer that no graphics card has made. Some cards show it, and others do not.
    fn show_card(&self, order: u64) {
        let plane = |start| Plane { start, row: 256 };
        let empty = Plane { start: 0, row: 0 };
        let card = Card {
            points: Points::Nv12,
            width: WIDE,
            height: HIGH,
            order,
            count: 2,
            planes: [plane(0), plane(256 * HIGH), empty, empty],
            colours: [2, 2, 2, 0],
        };
        let file = made(256 * 1024).unwrap();
        let mut cards = self
            .reader
            .cards(self.cards.try_clone().unwrap(), 5)
            .unwrap();
        let shown = cards.show(self.turn, &card, file.as_fd(), (), 0).unwrap();
        assert_eq!(shown, Shown::Sent);
    }
}

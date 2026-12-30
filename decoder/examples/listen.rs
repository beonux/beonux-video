// SPDX-License-Identifier: MIT OR Apache-2.0
//! Opens a film as the window does, takes what the decoder sends and says how much it was.
//!
//! `cargo run --release -p beonux-video-decoder --example listen -- FILM [SECONDS...]`

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::fs::File;
use std::io::Result;
use std::process::{Child, Command};
use std::time::Instant;

use beonux_common::handover::words::Piece;
use beonux_common::handover::{hand, Event, Handover, Held, Window};
use beonux_video::ask::{read_film, Trouble, Wish, TROUBLE};

const PLACES: u8 = 12;
/// A picture of 3840 by 2160 with 10 bits. Memory that nobody touches costs nothing.
const PLACE: usize = 3840 * 2160 * 3;

/// How many came, and the first and the last time of them in milliseconds.
#[derive(Debug, Default)]
struct Row(u32, Option<(u64, u64)>);

impl Row {
    fn add(&mut self, time: u64) {
        let time = time / 1_000_000;
        self.0 += 1;
        self.1 = Some((self.1.map_or(time, |(first, _)| first), time));
    }
}

/// What came in one turn.
#[derive(Debug, Default)]
struct Heard {
    cards: Row,
    copies: Row,
    sounds: Row,
}

impl Heard {
    fn piece(&mut self, held: &Held, time: u64) {
        match held.piece() {
            Piece::Picture(_) => self.copies.add(time),
            Piece::Sound(_) => self.sounds.add(time),
            Piece::Bytes(_) => {
                let mut bytes = vec![0; held.bytes()];
                held.copy(&mut bytes);
                println!("{:?}", read_film(&bytes));
            }
        }
    }

    fn pictures(&self) -> u32 {
        self.cards.0 + self.copies.0
    }
}

fn open(film: &str) -> Result<(Window, Child)> {
    let Handover { mut window, files } = Handover::new(PLACES, PLACE)?;
    let all = [File::open(film)?.into()].into_iter().chain(files);
    let all = all.chain([window.open_cards()?]).collect();
    let here = std::env::current_exe()?;
    let folder = here.ancestors().nth(2).expect("the folder of the build");
    let mut command = Command::new(folder.join("beonux-video-decoder"));
    command.args([PLACES.to_string(), PLACE.to_string()]);
    hand(&mut command, all);
    Ok((window, command.spawn()?))
}

/// Take everything until the turn is over. False when the film does not go on.
fn play(window: &mut Window) -> Result<bool> {
    let (start, mut heard) = (Instant::now(), Heard::default());
    loop {
        let before = heard.pictures();
        let goes_on = match window.hear()? {
            Event::Card(_, time) => {
                heard.cards.add(time);
                continue_after(before, start)
            }
            Event::Piece(held, time) => {
                heard.piece(&held, time);
                heard.pictures() == before || continue_after(before, start)
            }
            Event::Note { about, value } => {
                let trouble = (about == TROUBLE).then(|| Trouble::from_number(value));
                println!("note {about}: {trouble:?} after {heard:?}");
                trouble.is_none()
            }
            Event::End => {
                println!("{heard:?} in {:.0?}", start.elapsed());
                return Ok(true);
            }
        };
        if !goes_on {
            return Ok(false);
        }
    }
}

/// Say when the first picture came.
fn continue_after(pictures: u32, start: Instant) -> bool {
    if pictures == 0 {
        println!("first picture after {:.0?}", start.elapsed());
    }
    true
}

fn main() -> Result<()> {
    let mut words = std::env::args().skip(1);
    let (mut window, mut decoder) = open(&words.next().expect("the name of a film"))?;
    let mut plays = play(&mut window)?;
    for seconds in words.map(|word| word.parse::<u64>().expect("seconds")) {
        if plays {
            let (about, place) = Wish::Jump(seconds * 1_000_000_000).note();
            window.remote().new_turn(about, place)?;
            plays = play(&mut window)?;
        }
    }
    decoder.kill()?;
    decoder.wait().map(drop)
}

// SPDX-License-Identifier: MIT OR Apache-2.0
//! What goes between the window and the decoder comes back, and what cannot be is refused.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use beonux_common::fields::Writer;
use beonux_video::ask::{read_film, read_line, write_film, write_line, Line, Trouble, Wish};
use beonux_video::ask::{SIDE, TRACKS};
use beonux_video::film::SECOND;
use beonux_video::{Film, Speed, Track};

fn track(number: u32, language: &str, name: &str) -> Track {
    let some = |text: &str| (!text.is_empty()).then(|| text.to_owned());
    Track {
        number,
        language: some(language),
        name: some(name),
    }
}

fn film() -> Film {
    Film {
        length: Some(90 * SECOND),
        size: Some((1920, 1080)),
        turned: 0,
        sounds: vec![track(0, "fr", ""), track(u32::MAX, "", "Commentaire")],
        subtitles: vec![track(2, "", "")],
    }
}

fn line(text: &str) -> Line {
    Line {
        shown: 5..9,
        text: text.to_owned(),
    }
}

/// These numbers, and room for more behind them.
fn numbers(numbers: &[u64]) -> Writer {
    let mut writer = Writer::default();
    numbers.iter().for_each(|&number| writer.add_number(number));
    writer
}

#[test]
fn a_film_comes_back_as_it_was() {
    let song = Film {
        size: None,
        ..film()
    };
    for film in [film(), song, Film::default()] {
        assert_eq!(read_film(&write_film(&film)), Some(film));
    }
}

#[test]
fn only_the_first_tracks_are_handed_over() {
    let many = (0..).map(|number| track(number, "", ""));
    let film = Film {
        sounds: many.clone().take(TRACKS + 1).collect(),
        subtitles: many.take(TRACKS).collect(),
        ..film()
    };
    let read = read_film(&write_film(&film)).unwrap();
    assert_eq!(read.sounds, film.sounds[..TRACKS]);
    assert_eq!(read.subtitles, film.subtitles);
}

#[test]
fn a_name_is_one_row_that_can_be_seen() {
    let shown = |name: &str| {
        let film = Film {
            sounds: vec![track(1, "f\0r", name)],
            ..film()
        };
        read_film(&write_film(&film)).unwrap().sounds.remove(0)
    };
    assert_eq!(shown(" a\nb\u{7f} "), track(1, "f r", "a b"));
    assert_eq!(shown("\u{1b}\t"), track(1, "f r", ""));
    assert_eq!(shown(&"é".repeat(150)), track(1, "f r", &"é".repeat(100)));
}

#[test]
fn a_size_that_cannot_be_is_no_film() {
    let side = u64::from(SIDE);
    let read = |width, height| read_film(&numbers(&[0, width, height, 0, 0, 0]).bytes());
    assert_eq!(read(side, 1).unwrap().size, Some((SIDE, 1)));
    for (width, height) in [
        (side + 1, 1),
        (1, side + 1),
        (0, 1),
        (1, 0),
        (1 << 32 | 1, 1),
    ] {
        assert_eq!(read(width, height), None, "{width} x {height}");
    }
}

#[test]
fn a_film_is_turned_by_three_quarters_at_most() {
    let read = |turned| read_film(&numbers(&[0, 1, 1, turned, 0, 0]).bytes());
    for turned in 0..4 {
        assert_eq!(read(turned.into()).unwrap().turned, turned);
    }
    assert_eq!((read(4), read(u64::MAX)), (None, None));
}

#[test]
fn too_many_tracks_are_no_film() {
    let most = TRACKS as u64 + 1;
    let mut writer = numbers(&[0, 0, 0, 0, most]);
    for number in 0..most {
        writer.add_number(number);
        writer.add_text("", 0);
        writer.add_text("", 0);
    }
    writer.add_number(0);
    assert_eq!(read_film(&writer.bytes()), None);
}

#[test]
fn a_track_number_of_33_bits_is_no_film() {
    for (number, right) in [(u64::from(u32::MAX), true), (1 << 32, false)] {
        let mut writer = numbers(&[0, 0, 0, 0, 1, number]);
        writer.add_text("fr", 9);
        writer.add_text("", 0);
        writer.add_number(0);
        assert_eq!(read_film(&writer.bytes()).is_some(), right);
    }
}

#[test]
fn bytes_that_are_missing_or_too_many_are_refused() {
    let (mut film, mut words) = (write_film(&film()), write_line(&line("Hello")));
    for end in 0..film.len() {
        assert_eq!(read_film(&film[..end]), None, "{end}");
    }
    for end in 0..words.len() {
        assert_eq!(read_line(&words[..end], 5), None, "{end}");
    }
    film.push(0);
    words.push(0);
    assert_eq!((read_film(&film), read_line(&words, 5)), (None, None));
}

#[test]
fn a_subtitle_keeps_its_rows() {
    let read = |text| read_line(&write_line(&line(text)), 5);
    assert_eq!(read("Hello\nyou"), Some(line("Hello\nyou")));
    assert_eq!(read("\n Hello\0\r\n\n\tyou\n"), Some(line("Hello\nyou")));
    assert_eq!(read(" \n\0"), None);
    let long = read(&"é".repeat(1_500)).unwrap();
    assert_eq!(long.text, "é".repeat(1_000));
}

#[test]
fn a_subtitle_ends_after_it_began() {
    let bytes = write_line(&line("Hello"));
    assert!(read_line(&bytes, 8).is_some());
    assert_eq!((read_line(&bytes, 9), read_line(&bytes, 10)), (None, None));
}

#[test]
fn every_wish_comes_back_from_its_note() {
    let subtitles = [None, Some(0), Some(u32::MAX)].map(Wish::Subtitles);
    let wishes = [Wish::Jump(0), Wish::Jump(u64::MAX), Wish::Sound(u32::MAX)]
        .into_iter()
        .chain([Wish::Copies])
        .chain(subtitles)
        .chain(Speed::ALL.map(Wish::Speed));
    for wish in wishes {
        let (about, value) = wish.note();
        assert_eq!(Wish::from_note(about, value), Some(wish));
    }
}

#[test]
fn a_note_without_a_wish_is_nothing() {
    let large = 1 << 32;
    for (about, value) in [
        (0, 0),
        (2, large),
        (3, large + 1),
        (4, 0),
        (4, 101),
        (5, 1),
        (6, 0),
    ] {
        assert_eq!(Wish::from_note(about, value), None, "{about}: {value}");
    }
}

#[test]
fn an_unknown_trouble_means_a_broken_film() {
    let known = [
        Trouble::Broken,
        Trouble::Unknown,
        Trouble::Empty,
        Trouble::Protected,
        Trouble::Large,
        Trouble::Unlocked,
    ];
    for trouble in known {
        assert_eq!(Trouble::from_number(trouble.number()), trouble);
    }
    assert_eq!(Trouble::from_number(6), Trouble::Broken);
}

/// Random numbers that are the same in every run (xorshift).
struct Dice(u64);

impl Dice {
    fn throw(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % sides as u64) as usize
    }
}

#[test]
fn damaged_bytes_give_a_film_that_can_be_or_nothing() {
    let (whole, mut dice, mut read) = (write_film(&film()), Dice(29_122_026), 0);
    for _ in 0..50_000 {
        let mut bytes = whole.clone();
        for _ in 0..=dice.throw(3) {
            let place = dice.throw(bytes.len());
            bytes[place] = dice.throw(256) as u8;
        }
        let _ = read_line(&bytes, 0);
        let Some(film) = read_film(&bytes) else {
            continue;
        };
        read += 1;
        // What is shown has nothing left to clean, so it comes back as it is.
        assert_eq!(read_film(&write_film(&film)), Some(film));
    }
    assert!((1_000..49_000).contains(&read), "{read} films were read");
}

#[test]
fn a_language_is_as_long_as_the_longest_code() {
    let film = Film {
        sounds: vec![track(1, &"x".repeat(36), "")],
        ..film()
    };
    let read = read_film(&write_film(&film)).unwrap();
    assert_eq!(read.sounds, [track(1, &"x".repeat(35), "")]);
}

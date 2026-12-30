// SPDX-License-Identifier: MIT OR Apache-2.0
//! Films that play.

use std::time::Duration;

use beonux_common::handover::words::Piece;
use beonux_common::handover::Event;
use beonux_video::ask::Wish;
use beonux_video::Speed;

use super::window::{open, Turn};

/// Each has 50 pictures in two seconds.
const FILMS: [&str; 9] = [
    "h264.mp4",
    "two-sounds.mkv",
    "vp9.webm",
    "silent-av1.webm",
    "mpeg4.avi",
    "h264.ts",
    "mpeg2.mpg",
    "turned.mp4",
    "silent-wide.mp4",
];

/// The pictures from `first` on, each once, in their order and at their time.
fn are_complete(turn: &Turn, first: u64, name: &str) {
    let numbers: Vec<_> = turn
        .pictures
        .iter()
        .map(|seen| seen.number.unwrap())
        .collect();
    assert_eq!(numbers, (first..50).collect::<Vec<_>>(), "{name}");
    for seen in &turn.pictures {
        let off = seen.time.abs_diff(seen.number.unwrap() * 40);
        // An MPEG-2 file gives a time to some of its pictures only, an AVI file to none.
        let most = match name {
            "mpeg2.mpg" | "mpeg4.avi" => 60,
            _ => 20,
        };
        assert!(off <= most, "{name}: {seen:?}");
    }
}

/// The sound has no gap and goes from `first` to the end, in milliseconds.
fn is_whole(turn: &Turn, first: u64, name: &str) {
    let mut end = turn
        .sounds
        .first()
        .unwrap_or_else(|| panic!("{name} is silent"))
        .0;
    assert!(end.abs_diff(first) <= 30, "{name} begins at {end}");
    for (time, sound) in &turn.sounds {
        assert!(time.abs_diff(end) <= 2, "{name}: from {end} to {time}");
        end = time + u64::from(sound.frames) * 1000 / u64::from(sound.rate);
    }
    assert!((1_950..=2_080).contains(&end), "{name} ends at {end}");
}

pub fn every_kind() {
    for name in FILMS {
        let turn = open(name)
            .copied()
            .play()
            .unwrap_or_else(|why| panic!("{name}: {why:?}"));
        are_complete(&turn, 0, name);
        if name.starts_with("silent") {
            assert!(turn.sounds.is_empty());
        } else {
            is_whole(&turn, 0, name);
            assert!(
                (turn.tone() - 441.0).abs() < 12.0,
                "{name}: {}",
                turn.tone()
            );
        }
    }
    let song = open("sound.ogg").play().unwrap();
    assert!(song.pictures.is_empty() && song.film.unwrap().size.is_none());
}

/// This sound is not compressed, as in the films of many cameras, and half as long as the film.
pub fn short_sound() {
    let turn = open("short-sound.mkv").play().unwrap();
    assert_eq!(turn.pictures.len(), 50);
    let frames: u32 = turn.sounds.iter().map(|(_, sound)| sound.frames).sum();
    assert_eq!(frames, 8_000);
}

/// Whether the pictures stay there depends on the computer. All of them come in any case.
pub fn on_the_chip() {
    for name in FILMS {
        let turn = open(name).play().unwrap();
        assert_eq!(turn.pictures.len(), 50, "{name}");
        let times = turn.pictures.iter().map(|seen| seen.time);
        assert!(times.is_sorted() && turn.film.is_some(), "{name}");
    }
}

pub fn described() {
    let film = |name| open(name).play().unwrap().film.unwrap();
    let plain = film("h264.mp4");
    assert_eq!((plain.size, plain.turned), (Some((160, 90)), 0));
    assert!(
        plain.length.unwrap().abs_diff(2_000_000_000) < 60_000_000,
        "{plain:?}"
    );
    let turned = film("turned.mp4");
    assert_eq!((turned.size, turned.turned), (Some((90, 160)), 1));
    assert_eq!(film("silent-wide.mp4").size, Some((213, 90)));
    let two = film("two-sounds.mkv").sounds;
    let languages: Vec<_> = two.iter().map(|sound| sound.language.as_deref()).collect();
    assert_eq!(languages, [Some("fr"), Some("en")]);
    assert_eq!(two[1].name.as_deref(), Some("Commentary"));
    assert_eq!((two[0].number, two[1].number), (0, 1));
}

pub fn jumps() {
    // GStreamer does not find an exact place in an MPEG-2 file.
    for name in FILMS.into_iter().filter(|&name| name != "mpeg2.mpg") {
        let mut film = open(name).copied();
        film.play().unwrap();
        // A picture lasts until the next one, so at 1,010 ms it is still the one of 1,000 ms.
        for (time, first) in [(1_010, 25), (400, 10), (1_960, 49)] {
            film.jump(time);
            let turn = film.play().unwrap();
            // The pictures of an AVI file come one later than they should.
            let first = first - u64::from(name == "mpeg4.avi");
            are_complete(&turn, first, name);
            assert!(turn.film.is_none(), "it was told already");
        }
    }
}

pub fn many_jumps() {
    let mut film = open("h264.mp4").copied();
    for time in (0..40).map(|step| (step * 370) % 1_900) {
        film.jump(time);
    }
    film.jump(800);
    let turn = film.play().unwrap();
    are_complete(&turn, 20, "h264.mp4");
    is_whole(&turn, 800, "h264.mp4");
    assert!(turn.film.is_some());
}

pub fn early_jump() {
    let mut film = open("h264.mp4");
    film.jump(1_000);
    let turn = film.play().unwrap();
    assert_eq!((turn.pictures.len(), turn.pictures[0].time), (25, 1_000));
    assert!(
        turn.film.is_some(),
        "the film is told in the first turn that counts"
    );
}

fn lines(turn: &Turn) -> Vec<(u64, u64, &str)> {
    let all = turn.lines.iter();
    all.map(|(start, end, words)| (*start, *end, words.as_str()))
        .collect()
}

const ENGLISH: [(u64, u64, &str); 2] = [(200, 1_000, "Good day"), (1_200, 1_800, "Fish & chips")];
const FRENCH: [(u64, u64, &str); 2] = [(200, 1_000, "Bonjour"), (1_200, 1_800, "Deux\nrangs")];

pub fn subtitles() {
    for (name, all) in [
        ("subtitles.mkv", vec![ENGLISH, FRENCH]),
        ("subtitles.mp4", vec![ENGLISH]),
    ] {
        let mut film = open(name);
        let first = film.play().unwrap();
        assert!(first.lines.is_empty(), "nobody has chosen some");
        assert_eq!(first.film.unwrap().subtitles.len(), all.len(), "{name}");
        for (number, wanted) in (0..).zip(all) {
            film.wish(Wish::Subtitles(Some(number)));
            film.jump(0);
            let turn = film.play().unwrap();
            assert_eq!(lines(&turn), wanted, "{name} {number}");
            assert_eq!((turn.pictures.len(), turn.film.is_none()), (50, true));
        }
        film.wish(Wish::Subtitles(None));
        film.jump(0);
        assert!(film.play().unwrap().lines.is_empty(), "{name}");
    }
    let tracks = open("subtitles.mkv")
        .play()
        .unwrap()
        .film
        .unwrap()
        .subtitles;
    assert_eq!(tracks[1].language.as_deref(), Some("fr"));
    assert_eq!(tracks[1].name.as_deref(), Some("Complet"));
}

pub fn moved_subtitles() {
    let mut film = open("subtitles.mp4");
    film.wish(Wish::Subtitles(Some(0)));
    film.jump(1_400);
    let turn = film.play().unwrap();
    assert_eq!(
        lines(&turn),
        [(1_400, 1_800, "Fish & chips")],
        "it stands already"
    );
    film.wish(Wish::Speed(Speed::Double));
    film.jump(0);
    assert_eq!(lines(&film.play().unwrap()), ENGLISH);
}

pub fn other_sound() {
    let mut film = open("two-sounds.mkv").copied();
    let first = film.play().unwrap();
    assert!((first.tone() - 441.0).abs() < 12.0, "{}", first.tone());
    for (number, tone) in [(1, 882.0), (0, 441.0)] {
        film.wish(Wish::Sound(number));
        film.jump(1_000);
        let turn = film.play().unwrap();
        are_complete(&turn, 25, "two-sounds.mkv");
        is_whole(&turn, 1_000, "two-sounds.mkv");
        assert!(
            (turn.tone() - tone).abs() < 24.0,
            "{number}: {}",
            turn.tone()
        );
    }
}

pub fn double_speed() {
    let mut film = open("h264.mp4").copied();
    film.wish(Wish::Speed(Speed::Double));
    film.jump(0);
    let turn = film.play().unwrap();
    are_complete(&turn, 0, "h264.mp4");
    let frames: u32 = turn.sounds.iter().map(|(_, sound)| sound.frames).sum();
    assert!(frames.abs_diff(44_100) < 4_000, "{frames} in one second");
    assert!((turn.tone() - 441.0).abs() < 25.0, "{}", turn.tone());
    let last = turn.sounds.last().unwrap().0;
    assert!(
        (1_800..2_050).contains(&last),
        "the sound follows the film: {last}"
    );
}

pub fn again() {
    for name in ["vp9.webm", "mpeg2.mpg", "h264.ts"] {
        let mut film = open(name).copied();
        for _ in 0..3 {
            let turn = film.play().unwrap();
            are_complete(&turn, 0, name);
            is_whole(&turn, 0, name);
            film.jump(0);
        }
    }
}

pub fn slow_window() {
    let mut film = open("h264.mp4").copied();
    let turn = film
        .play_with(|| std::thread::sleep(Duration::from_millis(5)))
        .unwrap();
    are_complete(&turn, 0, "h264.mp4");
    // The window keeps every picture and plays the sound at once. Both still come.
    film.jump(0);
    let (mut held, mut sounds) = (Vec::new(), 0);
    while sounds < 40 || held.is_empty() {
        let Ok(event) = film.window.hear() else {
            panic!("it stops after {} pictures and {sounds} sounds", held.len())
        };
        match event {
            Event::Piece(piece, _) if matches!(piece.piece(), Piece::Sound(_)) => sounds += 1,
            Event::End => panic!("{} pictures and {sounds} sounds", held.len()),
            picture => held.push(picture),
        }
    }
    assert!(held.len() <= 4, "{} pictures", held.len());
}

// SPDX-License-Identifier: MIT OR Apache-2.0
//! How long each public step takes.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::hint::black_box;
use std::time::{Duration, Instant};

use beonux_video::ask::{read_film, read_line, write_film, write_line, Line, Wish};
use beonux_video::film::SECOND;
use beonux_video::lines::{read_lines, words_at};
use beonux_video::places::{Mark, Places, PART};
use beonux_video::tint::{from_hue, from_picture};
use beonux_video::words::clock;
use beonux_video::{Film, Follow, Playing, Queue, Speed, Track};

/// So many times is each step done in one run, as a single one is too short to measure.
const TIMES: u32 = 10_000;

/// The middle of 31 runs, after one that does not count. The computers of the CI are slow and
/// shared, so the limit is five times as high there.
fn time<T>(name: &str, limit: Duration, step: impl FnMut(u64) -> T) {
    time_often(TIMES, name, limit, step);
}

/// The same with so many steps in one run, for those that take long.
fn time_often<T>(times: u32, name: &str, limit: Duration, mut step: impl FnMut(u64) -> T) {
    let mut run = || {
        let start = Instant::now();
        for count in 0..u64::from(times) {
            black_box(step(black_box(count * 16_666_667)));
        }
        start.elapsed()
    };
    run();
    let mut runs: Vec<Duration> = (0..31).map(|_| run()).collect();
    runs.sort();
    let limit = if std::env::var_os("CI").is_some() {
        limit * 5
    } else {
        limit
    };
    let one = runs[15].as_secs_f64() * 1e9 / f64::from(times);
    println!("{name:<34} {one:>7.1} ns   limit {limit:?}");
    assert!(one < limit.as_nanos() as f64, "{name} is too slow");
}

const LIMIT: Duration = Duration::from_nanos(200);

fn playing() -> Playing {
    let tracks = |first: u32| {
        (first..first + 30).map(|number| Track {
            number,
            ..Track::default()
        })
    };
    let mut playing = Playing::new(Film {
        length: Some(7200 * SECOND),
        size: Some((3840, 2160)),
        turned: 0,
        sounds: tracks(1).collect(),
        subtitles: tracks(31).collect(),
    });
    playing.set_speed(Speed::Quick, 0);
    playing.play(0);
    playing
}

fn ask() {
    let playing = playing();
    time("where the film is", LIMIT, |now| playing.place(now));
    time("when a picture is due", LIMIT, |place| playing.due(place));
    time("whether it plays", LIMIT, |now| playing.is_playing(now));
}

fn press() {
    let mut film = playing();
    time("play and pause", LIMIT, |now| {
        film.play(now);
        film.pause(now);
    });
    let mut film = playing();
    time("jump ten seconds back", LIMIT, |now| film.jump_by(-10, now));
    time("another speed", LIMIT, |now| {
        film.set_speed(Speed::Half, now)
    });
}

fn choose() {
    let mut film = playing();
    time("louder, muted and not", LIMIT, |now| {
        film.set_volume((now % 100) as u8);
        film.set_muted(true);
        film.set_muted(false);
        film.volume()
    });
    time("the last of 30 sounds", LIMIT, |_| film.choose_sound(30));
    time("the last of 30 subtitles", LIMIT, |_| {
        film.choose_subtitles(Some(60))
    });
}

fn hand_over() {
    let film = playing().film().clone();
    let bytes = write_film(&film);
    let long = Duration::from_micros(20);
    time("write a film with 60 tracks", long, |_| write_film(&film));
    time("read a film with 60 tracks", long, |_| read_film(&bytes));
    let line = Line {
        shown: 0..SECOND,
        text: "Bonjour,\ncomment allez-vous ?".to_owned(),
    };
    let bytes = write_line(&line);
    let short = Duration::from_micros(2);
    time("write a subtitle", short, |_| write_line(&line));
    time("read a subtitle", short, |_| read_line(&bytes, 0));
    subtitles();
    time("a jump as a note and back", LIMIT, |place| {
        let (about, value) = Wish::Jump(place).note();
        Wish::from_note(about, value)
    });
}

fn show() {
    let mut film = playing();
    let mut follow = Follow::new(0, 0);
    time("go where the sound is", LIMIT, |now| {
        follow.hear(now, u64::MAX, &mut film, now);
    });
    let mut queue = Queue::default();
    time("a picture waits and is shown", LIMIT, |now| {
        queue.add(0, now, now);
        queue.take_due(now)
    });
    time("write a time", Duration::from_micros(1), clock);
}

fn main() {
    ask();
    press();
    choose();
    hand_over();
    show();
    dress();
    remember();
}

/// The mark of a film, and a place in a full list.
fn remember() {
    let part: Vec<u8> = (0..PART).map(|at| (at % 251) as u8).collect();
    let long = Duration::from_millis(1);
    time_often(100, "the mark of a film", long, |size| {
        Mark::new(size, &part, &part)
    });
    let mark = |size| Mark::new(size, b"first", b"last");
    let mut places = Places::default();
    (0..100).for_each(|size| places.note(mark(size), 3600 * SECOND, None));
    let short = Duration::from_micros(20);
    time("note a place in a full list", short, |size| {
        places.note(mark(size), 3600 * SECOND, None);
    });
    let text = places.to_text();
    let long = Duration::from_micros(200);
    time_often(100, "read a full list", long, |_| Places::read(&text));
}

/// The colours for a cover in the bar, which has 68 by 68 points.
fn dress() {
    let cover: Vec<[u8; 3]> = (0..68 * 68)
        .map(|at: u32| [at, at / 7, at / 23].map(|part| (part % 256) as u8))
        .collect();
    let long = Duration::from_millis(3);
    time_often(100, "the colours of a cover", long, |count| {
        from_picture(cover.iter().copied(), count % 2 == 0)
    });
    let short = Duration::from_micros(5);
    time("the colours of one hue", short, |hue| {
        from_hue(hue as f64, true)
    });
}

/// The subtitles of a long film, and a look at them for one picture.
fn subtitles() {
    let row = |at: u64| {
        let clock = |at: u64| format!("{}:{:02}:{:02},000", at / 3_600, at / 60 % 60, at % 60);
        let (start, end) = (clock(at * 4), clock(at * 4 + 3));
        format!("{at}\n{start} --> {end}\n<i>Bonjour,</i>\ncomment allez-vous ?\n\n")
    };
    let file: String = (0..2_000).map(row).collect();
    let lines = read_lines(&file);
    assert_eq!(lines.len(), 2_000);
    let long = Duration::from_millis(5);
    time_often(10, "read 2,000 subtitles of a file", long, |_| {
        read_lines(&file)
    });
    let short = Duration::from_micros(20);
    time("the words of one picture", short, |place| {
        words_at(&lines, place)
    });
}

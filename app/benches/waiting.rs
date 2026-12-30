// SPDX-License-Identifier: MIT OR Apache-2.0
//! How long a person waits for the window: until it is there, until it shows a film, after a
//! jump and after a key. It needs a screen, such as that of xvfb-run.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[allow(dead_code)]
#[path = "../tests/support/stage.rs"]
mod stage;

use std::time::{Duration, Instant};

use beonux_common::handover::words::{Piece, Points};
use beonux_common::handover::{words, Event, Handover, Reader};
use beonux_video_app::keys::Deed;
use beonux_video_app::line::Picture;
use beonux_video_app::texture::texture;
use beonux_video_app::window::Window;
use gtk::prelude::*;

use stage::{empty, film, made, place, playing, setup, until};

const WIDE: (i32, i32) = (1165, 720);

fn main() {
    gtk::init().expect("a screen, such as that of xvfb-run");
    beonux_look::style::install(beonux_video_app::window::STYLE);
    time("an empty window", 300, 15, || drop(empty("fr", WIDE)));
    let window = empty("fr", WIDE);
    for name in ["h264.mp4", "silent-av1.webm", "sound.ogg"] {
        time(&format!("open {name}"), 1_000, 15, || {
            window.open(&film(name));
            until("it plays", || is_there(&window));
        });
    }
    starts();
    let window = playing("h264.mp4");
    time("a jump", 300, 15, || {
        window.screen().show_picture(None);
        window.act(Deed::Begin);
        until("the picture", || window.screen().is_filled());
    });
    window.act(Deed::Toggle);
    time("a key, 100 times", 100, 15, || {
        (0..100).for_each(|_| window.act(Deed::Mute));
    });
    copies(&window);
}

fn is_there(window: &Window) -> bool {
    window.screen().is_filled() || place(window) > 0
}

/// The start page with the pictures of its first four films.
fn starts() {
    let mut setup = setup("fr");
    setup.films = film("");
    time("the start page", 1_500, 9, || {
        let window = made(setup.clone(), WIDE);
        until("its pictures", || {
            let films = window.start_page().tiles();
            !films.is_empty() && films.iter().all(|film| film.poster.is_filled())
        });
    });
}

/// A picture of 4K that the processor has decoded: copied out of the shared memory, for GTK.
fn copies(window: &Window) {
    let (width, height) = (3_840, 2_160);
    let picture = words::Picture {
        points: Points::Nv12,
        width,
        height,
        row: width,
        colours: [1, 1, 1, 0],
    };
    let bytes = Piece::Picture(picture).bytes().unwrap();
    let made = Handover::new(2, bytes.next_multiple_of(4096)).unwrap();
    let (mut ours, size) = (made.window, bytes.next_multiple_of(4096));
    let (reader, mut orders) = Reader::new(made.files, 2, size).unwrap();
    std::thread::spawn(move || while orders.hear().is_ok() {});
    let display = WidgetExt::display(window);
    time("copy a picture of 4K", 40, 31, || {
        let room = reader.room(0, 0).unwrap().unwrap();
        room.send(Piece::Picture(picture), 0).unwrap();
        let Event::Piece(held, _) = ours.hear().unwrap() else {
            panic!("a picture was sent");
        };
        assert!(texture(Picture::Copy(held, picture), &display).is_some());
    });
}

/// The middle of these runs, in milliseconds. The computers of the CI are slow and shared.
fn time(name: &str, limit: u64, count: usize, mut step: impl FnMut()) {
    let mut runs: Vec<Duration> = (0..count)
        .map(|_| {
            let start = Instant::now();
            step();
            start.elapsed()
        })
        .collect();
    runs.sort();
    let slow = 1 + 4 * u64::from(std::env::var_os("CI").is_some());
    let middle = runs[count / 2];
    println!("{name:<24} {middle:>9.2?}   limit {limit} ms");
    assert!(
        middle < Duration::from_millis(limit * slow),
        "{name} is too slow"
    );
}

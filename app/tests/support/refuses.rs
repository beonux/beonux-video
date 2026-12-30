// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a person reads when a film does not play.

use std::path::Path;
use std::process::Command;

use beonux_video::film::SECOND;
use beonux_video_app::keys::Deed;
use beonux_video_app::window::Window;
use gtk::prelude::*;

use crate::stage::{empty, film, is_wanted, place, playing, shoot, until, Stage};

pub fn no_film() {
    let window = empty("en_GB.UTF-8", (1165, 720));
    let nothing = "There is nothing to play in this file";
    let damaged = "This film is damaged";
    let unknown = "This kind of film cannot be played";
    for (name, titles) in [("words.srt", [nothing; 2]), ("make.sh", [damaged, unknown])] {
        window.open(&film(name));
        until("a word", || window.message().title().is_some());
        let title = window.message().title().unwrap();
        assert!(titles.contains(&title.as_str()), "{name}: {title}");
        assert!(!is_wanted(&window) && !window.screen().is_mapped());
        assert!(!window.is_revealed(), "there is nothing to play");
        shoot(&window, name);
    }
    window.open(&film("h264.mp4"));
    until("a picture", || window.screen().is_filled());
    assert_eq!(
        window.message().title(),
        None,
        "a good film after a bad one"
    );
}

pub fn not_there() {
    let window = playing("h264.mp4");
    // Nobody writes into this pipe, so opening it would never end.
    let pipe = std::env::temp_dir().join(format!("beonux-video-pipe-{}", std::process::id()));
    let made = std::process::Command::new("mkfifo").arg(&pipe).status();
    assert!(made.unwrap().success());
    for path in [
        Path::new("/nowhere/film.mp4"),
        Path::new("/tmp"),
        &pipe,
        Path::new(""),
    ] {
        window.open(path);
        let title = window.message().title();
        assert_eq!(title.as_deref(), Some("This film could not be opened"));
        assert!(!window.is_revealed() && window.ask(|_, _| ()).is_none());
    }
    std::fs::remove_file(pipe).unwrap();
}

/// Whether a process with this number is there.
fn lives(id: u32) -> bool {
    Path::new(&format!("/proc/{id}")).exists()
}

/// A film whose decoder has just been ended by somebody else.
fn bereft() -> Stage {
    let window = playing("h264.mp4");
    until("it plays", || place(&window) > SECOND / 5);
    let id = window.ask(|player, _| player.decoder()).unwrap();
    let ended = Command::new("kill").args(["-9", &id.to_string()]).status();
    assert!(ended.unwrap().success());
    let is_dead = || {
        let state = std::fs::read_to_string(format!("/proc/{id}/stat"));
        state.is_ok_and(|state| state.contains(") Z "))
    };
    while !is_dead() {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    window
}

/// The window says it and holds the film.
fn is_damaged(window: &Window) {
    let title = window.message().title();
    assert_eq!(title.as_deref(), Some("This film is damaged"));
    assert!(!is_wanted(window) && !window.screen().is_mapped());
    assert!(!window.is_revealed());
}

pub fn ended() {
    let window = bereft();
    until("a word", || window.message().title().is_some());
    is_damaged(&window);
    window.act(Deed::Toggle);
    window.act(Deed::Begin);
    is_damaged(&window);
}

pub fn ended_before_a_jump() {
    // What reads its news ends as well, a moment later, and then a jump finds nobody. The window
    // does no other work meanwhile, so it has not heard of the end. Only the first jump asks, so a
    // slow computer gets another film and twice the time.
    let says_so = |wait: u64| {
        let window = bereft();
        std::thread::sleep(std::time::Duration::from_millis(wait));
        window.act(Deed::Jump(10));
        let has_said = window.message().title().is_some();
        if has_said {
            is_damaged(&window);
        }
        has_said
    };
    assert!([200, 400, 800, 1600, 3200, 6400].into_iter().any(says_so));
}

pub fn closed() {
    let window = playing("h264.mp4");
    let id = window.ask(|player, _| player.decoder()).unwrap();
    assert!(lives(id));
    window.close();
    until("the decoder is gone", || !lives(id));
}

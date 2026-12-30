// SPDX-License-Identifier: MIT OR Apache-2.0
//! What happens seldom: decoders, sounds and graphics cards that do not do what they should.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use beonux_video::film::SECOND;
use beonux_video_app::keys::Deed;
use beonux_video_app::window::Setup;
use gtk::prelude::WidgetExt;

use crate::buffer::maker;
use crate::stage::{film, is_wanted, made, place, setup, until, Stage};

/// A window whose decoder does what these words say, see `pretend.rs`.
fn pretended(words: &str) -> Stage {
    let name = format!("beonux-video-{}.txt", std::process::id());
    let path = std::env::temp_dir().join(name);
    std::fs::write(&path, words).unwrap();
    let decoder = std::env::current_exe().unwrap();
    let setup = Setup {
        decoder,
        ..setup("en_GB.UTF-8")
    };
    let window = made(setup, (800, 500));
    window.open(&path);
    // It is open now, so the name is not needed any more.
    std::fs::remove_file(&path).unwrap();
    window
}

fn title(window: &Stage) -> Option<String> {
    window.message().title()
}

pub fn strange() {
    let window = pretended("film film bytes note old-end nv12 i420 p010 sound end");
    until("the end", || !is_wanted(&window));
    assert!(window.screen().is_filled());
    assert_eq!((title(&window), place(&window)), (None, SECOND));
    window.act(Deed::Begin);
    until("the first picture", || window.screen().is_filled());
    until("the end", || !is_wanted(&window));
    let window = pretended("no-film end");
    until("a word", || title(&window).is_some());
    assert_eq!(title(&window).as_deref(), Some("This film is damaged"));
}

pub fn colours() {
    let sheet = gtk::gdk::ColorState::srgb();
    for primaries in [1, 2, 5, 6, 9, 12] {
        for transfer in [1, 2, 6, 13, 14, 15, 16, 18] {
            for matrix in [1, 2, 5, 6, 9] {
                let numbers = [primaries, transfer, matrix, 0];
                let known = beonux_video_app::texture::colours(numbers, 1080);
                assert!(known != sheet, "{numbers:?}");
            }
        }
    }
}

pub fn copies() {
    let mut films = vec!["silent-film copy end"];
    match maker() {
        Ok(_) => films.push("silent-film card end"),
        Err(error) => println!("      left out: a buffer of a card, as {error}"),
    }
    for words in films {
        let window = pretended(words);
        until("a picture", || window.screen().is_filled());
        until("the end", || !is_wanted(&window));
        assert_eq!(title(&window), None, "{words}");
    }
    // Copies that cannot be shown either: the window says so and does not ask for ever.
    let window = pretended("silent-film bgra end");
    until("a word", || title(&window).is_some());
    assert_eq!(title(&window).as_deref(), Some("This film is damaged"));
    assert!(!window.screen().is_filled());
}

pub fn damaged_in_part() {
    let window = pretended("silent-film nv12 trouble end");
    until("a word", || title(&window).is_some());
    assert_eq!(title(&window).as_deref(), Some("This film is damaged"));
    assert!(window.is_revealed(), "a person can go on behind that part");
    window.act(Deed::Jump(10));
    window.act(Deed::Begin);
    window.act(Deed::Toggle);
    until("the end", || {
        !is_wanted(&window) && place(&window) == SECOND
    });
    assert_eq!((title(&window), window.screen().is_filled()), (None, true));
}

pub fn late() {
    for words in ["film nv12", "film nv12 end"] {
        let window = pretended(words);
        until("it plays", || place(&window) > SECOND / 5);
        assert!(window.screen().is_filled() && is_wanted(&window));
    }
}

/// The sound was ready long before the first picture, and the film was told without its size.
pub fn late_pictures() {
    let window = pretended("heard-film sound nv12 film i420");
    until("it plays", || place(&window) > SECOND / 5);
    assert_eq!(window.screen().size(), (64.0, 36.0));
    assert!(window.screen().is_filled() && is_wanted(&window));
    until("the shape", || window.width() < 800);
    assert_eq!(
        window.ask(|player, _| player.playing().film().size),
        Some(Some((64, 36)))
    );
}

/// A film with a sound whose way to the loudspeaker ends in this part of GStreamer.
fn heard_by(sink: &str) -> Stage {
    let setup = Setup {
        sink: sink.to_owned(),
        ..setup("en_GB.UTF-8")
    };
    made(setup, (800, 500))
}

pub fn deaf() {
    let steps = ["null-to-ready", "ready-to-paused", "paused-to-playing"];
    for step in steps {
        let window = heard_by(&format!("fakesink sync=true state-error={step}"));
        window.open(&film("h264.mp4"));
        until("it plays", || place(&window) > SECOND / 2);
        window.act(Deed::Begin);
        assert_eq!(place(&window), 0, "{step}");
        until("the end", || !is_wanted(&window));
        assert!(window.screen().is_filled() && title(&window).is_none());
        window.open(&film("sound.ogg"));
        until("it plays", || place(&window) > SECOND / 5);
    }
}

pub fn still() {
    // One loses the sound, and the other plays it a hundred seconds too late.
    let sinks = [
        "valve drop=true ! fakesink async=false",
        "fakesink sync=true ts-offset=100000000000",
    ];
    for sink in sinks {
        let window = heard_by(sink);
        window.open(&film("h264.mp4"));
        until("the end", || !is_wanted(&window));
        assert!(window.screen().is_filled() && title(&window).is_none());
    }
}

/// How many bytes of memory this process uses.
fn used() -> u64 {
    let about = std::fs::read_to_string("/proc/self/statm").unwrap();
    let pages = about.split(' ').nth(1).unwrap();
    pages.parse::<u64>().unwrap() * 4096
}

pub fn flooded() {
    let window = pretended("silent-film nv12 lines");
    until("the first picture", || window.screen().is_filled());
    let (before, start) = (used(), Instant::now());
    until("two seconds", || start.elapsed().as_secs() >= 2);
    // A window that is busy with something else.
    std::thread::sleep(Duration::from_secs(1));
    let more = used().saturating_sub(before) / 1_000_000;
    assert!(more < 30, "the window took {more} MB for words");
}

pub fn told_again() {
    let window = pretended("silent-film nv12 films");
    until("the first picture", || window.screen().is_filled());
    // Whoever looks for subtitles beside the film from now on would find this.
    let name = format!("beonux-video-{}.srt", std::process::id());
    let path = std::env::temp_dir().join(name);
    std::fs::write(&path, "").unwrap();
    let start = Instant::now();
    until("some time", || start.elapsed().as_millis() >= 300);
    std::fs::remove_file(&path).unwrap();
    let offered = window.bar().tracks.buttons.borrow().len();
    assert_eq!(offered, 0, "the folder is read once for each film");
}

pub fn parts() {
    let good = setup("en_GB.UTF-8");
    let sinks = [
        "there-is-no-such-part",
        "capsfilter caps=video/x-raw ! fakesink",
    ];
    let mut setups = Vec::from(sinks.map(|sink| Setup {
        sink: sink.to_owned(),
        ..good.clone()
    }));
    setups.push(Setup {
        decoder: PathBuf::from("/nowhere/decoder"),
        ..good
    });
    for setup in setups {
        let window = made(setup, (800, 500));
        window.open(&film("h264.mp4"));
        let said = title(&window);
        assert_eq!(said.as_deref(), Some("This film could not be opened"));
    }
}

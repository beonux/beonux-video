// SPDX-License-Identifier: MIT OR Apache-2.0
//! A person watches a film.

use std::time::{Duration, Instant};

use beonux_video::film::SECOND;
use beonux_video::Speed;
use beonux_video_app::keys::Deed;
use beonux_video_app::window::Window;
use gtk::gdk::{Key, ModifierType};
use gtk::prelude::*;
use gtk::ScrollType;

use crate::stage::{
    empty, film, for_a_while, is_wanted, place, playing, setup, step, unseen, until, LONGEST,
};

/// The films of the tests take two seconds.
const LENGTH: u64 = 2 * SECOND;

pub fn to_the_end() {
    let window = playing("h264.mp4");
    assert_eq!(window.title().as_deref(), Some("h264"));
    until("the end", || !is_wanted(&window));
    let play = &window.bar().play;
    assert_eq!(play.tooltip_text().as_deref(), Some("Play"));
    assert_eq!(window.bar().clocks()[1], "0:02");
    assert!(
        place(&window).abs_diff(LENGTH) < SECOND / 5,
        "{}",
        place(&window)
    );
    assert!(window.is_revealed(), "a person can begin again");
    play.emit_clicked();
    until("it begins again", || {
        is_wanted(&window) && (1..SECOND).contains(&place(&window))
    });
    assert_eq!(play.tooltip_text().as_deref(), Some("Pause"));
}

pub fn held() {
    let window = playing("two-sounds.mkv");
    until("it plays", || place(&window) > SECOND / 5);
    window.bar().play.emit_clicked();
    let held = place(&window);
    for_a_while(Duration::from_millis(300));
    assert_eq!((place(&window), is_wanted(&window)), (held, false));
    window.bar().play.emit_clicked();
    until("it goes on", || place(&window) > held + SECOND / 5);
    assert!(is_wanted(&window) && place(&window) < held + SECOND);
    window.act(Deed::Toggle);
    window.bar().forward.emit_clicked();
    assert_eq!(
        window.bar().clocks()[0],
        "0:02",
        "ten seconds are more than there are"
    );
    window.screen().show_picture(None);
    window.bar().back.emit_clicked();
    until("the picture of that place", || window.screen().is_filled());
    assert_eq!((place(&window), is_wanted(&window)), (0, false));
}

fn press(window: &Window, key: Key) {
    let _ = window.press(key, ModifierType::empty());
}

pub fn keys() {
    let window = playing("h264.mp4");
    let volume = || window.ask(|player, _| player.playing().volume()).unwrap();
    let speed = || window.ask(|player, _| player.playing().speed()).unwrap();
    press(&window, Key::space);
    assert!(!is_wanted(&window));
    press(&window, Key::Down);
    press(&window, Key::Down);
    press(&window, Key::Up);
    assert_eq!((volume(), window.bar().volume.value()), (95, 95.0));
    press(&window, Key::m);
    assert_eq!(volume(), 0);
    assert_eq!(
        window.bar().mute.tooltip_text().as_deref(),
        Some("Sound on")
    );
    press(&window, Key::m);
    assert_eq!(volume(), 95);
    press(&window, Key::greater);
    assert_eq!(
        (speed(), window.bar().speed.label().unwrap().as_str()),
        (Speed::Quick, "1.25×")
    );
    press(&window, Key::less);
    assert_eq!(speed(), Speed::Normal);
    press(&window, Key::Right);
    until("the end", || place(&window) >= LENGTH - SECOND / 5);
    press(&window, Key::Home);
    assert_eq!(place(&window), 0);
    // On a button the space bar presses the button, and GTK does that.
    window.bar().back.grab_focus();
    let left = window.press(Key::space, ModifierType::empty());
    assert_eq!(
        (left, is_wanted(&window)),
        (gtk::glib::Propagation::Proceed, false)
    );
    window.bar().volume.grab_focus();
    assert_eq!(
        window.press(Key::Left, ModifierType::empty()),
        gtk::glib::Propagation::Proceed
    );
}

pub fn knobs() {
    let window = playing("h264.mp4");
    window.act(Deed::Toggle);
    let bar = window.bar();
    let jump = |to: f64| {
        bar.place
            .emit_by_name::<bool>("change-value", &[&ScrollType::Jump, &to])
    };
    // As many as a hand makes, and only the last one counts.
    for step in 1..=20 {
        assert!(jump(f64::from(step) / 20.0));
    }
    assert_eq!(place(&window), SECOND);
    window.screen().show_picture(None);
    until("the picture of that place", || window.screen().is_filled());
    assert_eq!(bar.clocks()[0], "0:01");
    for (to, heard) in [(40.0, 40), (20.0, 20), (400.0, 100), (-3.0, 0)] {
        bar.volume
            .emit_by_name::<bool>("change-value", &[&ScrollType::Jump, &to]);
        assert_eq!(
            window.ask(|player, _| player.playing().volume()),
            Some(heard)
        );
    }
    bar.speeds[5].emit_clicked();
    assert_eq!(
        window.ask(|player, _| player.playing().speed()),
        Some(Speed::Double)
    );
    // A computer that is busy with something else starts late, so it may try again.
    let mut taken = (0..9).map(|_| {
        window.act(Deed::Begin);
        window.act(Deed::Toggle);
        let start = std::time::Instant::now();
        until("the end", || !is_wanted(&window));
        start.elapsed().as_secs_f64()
    });
    let fits = taken.find(|taken| (0.9..1.9).contains(taken));
    assert!(fits.is_some(), "two seconds at double speed take one");
}

pub fn kinds() {
    let window = empty("en_GB.UTF-8", (1165, 720));
    let films = [
        "silent-av1.webm",
        "silent-wide.mp4",
        "vp9.webm",
        "short-sound.mkv",
        "turned.mp4",
        "mpeg2.mpg",
        "mpeg4.avi",
        "h264.ts",
    ];
    for name in films {
        window.open(&film(name));
        until("a picture", || window.screen().is_filled());
        until("the end", || !is_wanted(&window));
        assert_eq!(window.message().title(), None, "{name}");
        assert!(
            place(&window).abs_diff(LENGTH) < SECOND / 2,
            "{name}: {}",
            place(&window)
        );
    }
    window.open(&film("sound.ogg"));
    until("the end", || !is_wanted(&window));
    assert!(place(&window).abs_diff(LENGTH) < SECOND / 5);
    assert!(!window.screen().is_filled(), "it has no pictures");
}

pub fn another() {
    let window = playing("two-sounds.mkv");
    for name in ["h264.mp4", "vp9.webm", "silent-av1.webm"] {
        window.open(&film(name));
        for_a_while(Duration::from_millis(30));
    }
    until("a picture", || window.screen().is_filled());
    assert_eq!(window.title().as_deref(), Some("silent-av1"));
    let sounds = window.ask(|player, _| player.playing().film().sounds.len());
    assert_eq!((sounds, window.message().title()), (Some(0), None));
}

pub fn full() {
    let window = playing("h264.mp4");
    if !WidgetExt::display(&window.0).backend().is_wayland() {
        println!("      left out: this screen has no desktop that makes a window full");
        window.tap(2, false);
        window.notify("fullscreened");
        window.act(Deed::Leave);
        for (is_full, name) in [(true, "Leave full screen"), (false, "Full screen")] {
            window.top().show_full(is_full);
            assert_eq!(window.top().full.tooltip_text().as_deref(), Some(name));
        }
        return;
    }
    window.tap(2, false);
    until("the full screen", || window.is_fullscreen());
    assert_eq!(
        window.top().full.tooltip_text().as_deref(),
        Some("Leave full screen")
    );
    press(&window, Key::Escape);
    until("the window", || !window.is_fullscreen());
    assert_eq!(
        window.top().full.tooltip_text().as_deref(),
        Some("Full screen")
    );
}

/// The desktop keeps its screen on for a window that it shows, and for no other.
pub fn awake() {
    let window = unseen(setup("en_GB.UTF-8"));
    window.open(&film("h264.mp4"));
    assert!(is_wanted(&window) && !window.is_keeping_awake());
    window.present();
    until("the computer stays awake", || window.is_keeping_awake());
    window.act(Deed::Toggle);
    assert!(!window.is_keeping_awake(), "a pause lets it sleep");
    window.act(Deed::Toggle);
    assert!(window.is_keeping_awake());
    until("the end lets it sleep", || !window.is_keeping_awake());
    // A hold that the desktop has lost meanwhile harms nobody.
    window.let_sleep(7);
    assert!(!window.is_keeping_awake());
}

/// Nothing black is above or beside a film, also when another one has another shape.
pub fn fits() {
    let window = playing("h264.mp4");
    let screen = window.screen();
    until("the shape of the film", || {
        (screen.width(), screen.height()) == (636, 358)
    });
    window.open(&film("turned.mp4"));
    until("the other film is known", || {
        screen.size().1 > screen.size().0
    });
    let start = Instant::now();
    while window.height() <= 640 || window.width() >= 636 {
        let (now, wanted) = ((window.width(), window.height()), window.default_size());
        assert!(
            start.elapsed() < LONGEST,
            "the window is {now:?} and wants {wanted:?}"
        );
        step();
    }
}

/// A film is known before the desktop has told on which screen the window is.
pub fn fits_early() {
    let window = unseen(setup("en_GB.UTF-8"));
    window.open(&film("h264.mp4"));
    until("the film is known", || window.screen().size().0 > 0.0);
    window.present();
    until("the window is there", || window.width() > 0);
    assert_eq!((window.width(), window.height()), (636, 358));
}

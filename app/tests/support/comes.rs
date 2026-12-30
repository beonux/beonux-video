// SPDX-License-Identifier: MIT OR Apache-2.0
//! The moment when a window comes to the screen.

use std::os::unix::fs::PermissionsExt;
use std::time::{Duration, Instant};

use beonux_video_app::window::PATIENCE;
use gtk::prelude::*;

use crate::stage::{film, setup, unseen, until};

/// A desktop with tiles keeps the size that a window comes with, so it waits for its film.
pub fn with_its_film() {
    let mut late = setup("en_GB.UTF-8");
    let script = std::env::temp_dir().join(format!("beonux-late-{}", std::process::id()));
    let words = format!(
        "#!/bin/sh\nsleep 0.7\nexec '{}' \"$@\"\n",
        late.decoder.display()
    );
    std::fs::write(&script, words).unwrap();
    std::fs::set_permissions(&script, PermissionsExt::from_mode(0o700)).unwrap();
    late.decoder.clone_from(&script);
    let window = unseen(late);
    window.set_default_size(1165, 720);
    let start = Instant::now();
    window.open(&film("h264.mp4"));
    window.appear();
    until("the window", || window.is_visible());
    assert!(start.elapsed() >= Duration::from_millis(700));
    assert_eq!(window.default_size(), (636, 358), "the shape of its film");
    std::fs::remove_file(&script).unwrap();
}

/// A person who waits for a film sees at least a window.
pub fn after_all() {
    let mut silent = setup("en_GB.UTF-8");
    // It sleeps for as many seconds as its two numbers say.
    silent.decoder = "/bin/sleep".into();
    let (window, start) = (unseen(silent), Instant::now());
    window.open(&film("h264.mp4"));
    window.appear();
    until("the window", || window.is_visible());
    assert!(start.elapsed() >= PATIENCE);
    let mut missing = setup("en_GB.UTF-8");
    missing.decoder = "/nowhere".into();
    let (window, start) = (unseen(missing), Instant::now());
    window.open(&film("h264.mp4"));
    window.appear();
    until("the window", || window.is_visible());
    assert!(start.elapsed() < PATIENCE, "it has something to say");
}

/// Two screens of different size: the one that the window comes to counts.
pub fn with_its_room() {
    for (room, wanted) in [((1280, 800), (636, 358)), ((683, 512), (537, 302))] {
        let window = unseen(setup("en_GB.UTF-8"));
        window.open(&film("h264.mp4"));
        until("the film", || window.screen().size().0 > 0.0);
        assert_eq!(window.take_room(room), Some(wanted));
        assert_eq!(window.default_size(), wanted);
        assert_eq!(window.take_room((300, 200)), None, "it is there already");
    }
}

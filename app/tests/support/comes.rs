// SPDX-License-Identifier: MIT OR Apache-2.0
//! The moment when a window comes to the screen.

use std::os::unix::fs::PermissionsExt;
use std::time::{Duration, Instant};

use beonux_video_app::window::PATIENCE;
use gtk::prelude::*;

use crate::stage::{film, for_a_while, setup, unseen, until};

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
        assert_eq!(window.take_room(room), None, "it is there already");
    }
}

/// A film that is carried to another screen keeps its shape there, and on the way back.
pub fn from_screen_to_screen() {
    let (large, small) = ((1280, 706), (683, 418));
    let window = unseen(setup("en_GB.UTF-8"));
    window.open(&film("h264.mp4"));
    until("the film", || window.screen().size().0 > 0.0);
    assert_eq!(window.take_room(large), Some((636, 358)));
    assert_eq!(window.take_room(small), Some((537, 302)));
    assert_eq!(window.take_room(large), Some((636, 358)));
    window.take_scale(1.5);
    assert_eq!(window.take_room(small), Some((536, 302)), "whole pixels");
    for_a_while(Duration::from_millis(550));
    // This desktop speaks of the pixels of the other screen before it speaks of the room there.
    window.take_scale(1.0);
    assert_eq!(window.default_size(), (537, 302));
    assert_eq!(window.take_room(large), Some((636, 358)), "nobody chose it");
    for_a_while(Duration::from_millis(550));
    window.set_default_size(500, 400);
    window.take_scale(1.5);
    assert_eq!(window.default_size(), (500, 400), "a person has chosen it");
    window.take_scale(1.0);
    window.take_room(large);
    assert_eq!(window.take_room(small), None, "a person has chosen it");
    assert_eq!(window.default_size(), (500, 400));
    window.set_default_size(700, 500);
    window.take_room(large);
    assert_eq!(
        window.take_room(small),
        Some((537, 302)),
        "it was too large"
    );
    if !WidgetExt::display(&window.0).backend().is_wayland() {
        println!("      left out: this screen has no desktop that makes a window full");
        return;
    }
    window.present();
    window.set_fullscreened(true);
    until("the full screen", || window.is_fullscreen());
    assert_eq!(window.take_room(large), None, "the full screen stays");
    assert_eq!(window.default_size(), (636, 358), "for later");
}

/// On a small screen the list ends above its button, and its last line comes when one goes there.
pub fn scrolls() {
    let window = unseen(setup("en_GB.UTF-8"));
    window.open(&film("h264.mp4"));
    window.set_default_size(537, 302);
    window.present();
    until("a picture", || window.screen().is_filled());
    let surface = window.surface().expect("a window on the screen");
    let size = window.default_size();
    surface.notify("scale");
    assert_eq!(window.default_size(), size, "it is the same scale");
    window.wake();
    let (opener, speeds) = (&window.bar().speed, &window.bar().speeds);
    until("the controls", || opener.is_mapped());
    window.take_room((683, 426));
    opener.popup();
    let popover = opener.popover().expect("a list");
    let lines = popover.child().and_downcast::<gtk::ScrolledWindow>();
    let lines = lines.expect("lines that scroll");
    until("the list", || lines.height() > 0);
    let range = lines.vadjustment();
    let (whole, seen) = (range.upper(), range.page_size());
    assert!(whole > seen, "{seen} of {whole}");
    let last = speeds.last().expect("a speed");
    last.grab_focus();
    until("the last line", || {
        let place = last.compute_bounds(&lines).expect("a place");
        place.y() >= 0.0 && place.y() + place.height() <= lines.height() as f32
    });
}

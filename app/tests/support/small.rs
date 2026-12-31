// SPDX-License-Identifier: MIT OR Apache-2.0
//! The small player, which is only the film.

use std::rc::Rc;

use beonux_texts::Language;
use beonux_video::film::SECOND;
use beonux_video::Set;
use beonux_video_app::dress::Dress;
use beonux_video_app::keys::Deed;
use beonux_video_app::small::Small;
use beonux_video_app::window::Window;
use gtk::prelude::*;

use crate::stage::{
    assert_that_the_handle_has_room, empty, film, is_wanted, place, playing, shoot, until,
};

/// The window has this size, on a desktop that lets it choose.
fn until_as_large(window: &Window, size: (i32, i32)) {
    assert_eq!(window.default_size(), size);
    if WidgetExt::display(window).backend().is_wayland() {
        until("its size", || (window.width(), window.height()) == size);
    }
}

/// A film that is made small before its size is known is a square for a moment, and then takes its shape.
pub fn learns_its_shape() {
    let window = empty("en_GB.UTF-8", (1165, 720));
    window.open(&film("long.mp4"));
    window.set_small(true);
    assert_eq!(window.default_size(), (300, 300));
    until("the shape of the film", || {
        window.default_size() == (377, 212)
    });
    assert!(window.is_small());
}

/// One press makes it small, every control works there, and one press brings the old size back.
pub fn shrinks() {
    let window = playing("long.mp4");
    let before = window.default_size();
    let (small, opener) = (window.small(), &window.top().small);
    assert_eq!(opener.tooltip_text().as_deref(), Some("Small player"));
    opener.emit_clicked();
    assert!(window.is_small());
    until_as_large(&window, (377, 212));
    until("its controls", || {
        small.play.is_mapped() && small.play.width() > 0
    });
    assert!(!window.bar().all.is_mapped() && !window.top().full.is_visible());
    assert_that_the_handle_has_room(&window);
    shoot(&window, "small");
    for part in [&small.back, &small.play, &small.on, opener] {
        let place = part.compute_bounds(&window.0).unwrap();
        assert!(place.width() >= 44.0 && place.height() >= 44.0, "{place:?}");
    }
    // Play is what the small player is there for.
    let play = small.play.compute_bounds(&window.0).unwrap();
    assert_eq!([play.width(), play.height()], [55.0, 55.0]);
    small.on.emit_clicked();
    small.on.emit_clicked();
    assert!(place(&window) >= 20 * SECOND);
    small.back.emit_clicked();
    assert!(place(&window) < 20 * SECOND);
    until("the line goes on", || small.part() > 0.0);
    small.play.emit_clicked();
    assert!(!is_wanted(&window));
    assert_eq!(small.play.tooltip_text().as_deref(), Some("Play"));
    small.play.emit_clicked();
    until("the controls go", || !window.is_revealed());
    assert_eq!(
        opener.tooltip_text().as_deref(),
        Some("Leave the small player")
    );
    opener.emit_clicked();
    assert!(!window.is_small());
    until_as_large(&window, before);
    until("the large bar", || window.bar().all.is_mapped());
}

/// Over a film the controls lie on dark, also when the window wears light colours. A dark set
/// keeps its own.
pub fn stays_dark() {
    let window = playing("long.mp4");
    let dress = Dress::new(&WidgetExt::display(&*window));
    window.act(Deed::Small);
    let play = &window.small().play;
    for (set, wanted) in [
        (Set::Paper, "rgb(13,13,24)"),
        (Set::Amber, "rgb(26,18,6)"),
        (Set::Meadow, "rgb(4,20,11)"),
        (Set::Paper, "rgb(13,13,24)"),
    ] {
        dress.wear(set.tint().as_ref());
        until("its ink", || play.color().to_str() == wanted);
    }
    dress.wear(None);
    until("our own", || play.color().to_str() == "rgb(13,13,24)");
}

/// Audio Player gives it the names of the song. What is empty takes no room.
pub fn names() {
    let language = Rc::new(Language::new("en_GB.UTF-8", ""));
    let small = Small::new(
        language,
        [("go-previous-symbolic", "Back"), ("go-next-symbolic", "On")],
    );
    let height = || small.all.measure(gtk::Orientation::Vertical, -1).1;
    let without = height();
    small.show_names("Low Water", "Ana Ferreira");
    assert_eq!(small.title(), "Low Water");
    assert!(height() >= without + 34, "two lines");
    small.show(true, 30 * SECOND, Some(60 * SECOND));
    assert_eq!(small.part(), 0.5);
    small.show(true, 90 * SECOND, Some(60 * SECOND));
    assert_eq!(small.part(), 1.0, "a length that is too short");
    small.show(true, 90 * SECOND, None);
    assert_eq!(small.part(), 0.0, "nobody knows how long it is");
    small.show_names("", "");
    assert_eq!(height(), without);
}

/// The other ways into it and out of it: the full screen, a key, and a film that is damaged.
pub fn leaves() {
    let window = empty("en_GB.UTF-8", (1165, 720));
    window.act(Deed::Small);
    assert!(!window.is_small(), "nothing can shrink");
    window.open(&film("h264.mp4"));
    until("a picture", || window.screen().is_filled());
    window.act(Deed::Small);
    assert!(window.is_small());
    window.act(Deed::Full);
    assert!(!window.is_small(), "the full screen is the other way");
    window.act(Deed::Small);
    assert!(window.is_small() && !window.is_fullscreen());
    window.act(Deed::Leave);
    assert!(!window.is_small());
    window.act(Deed::Small);
    window.open(&film("nothing.mp4"));
    assert!(!window.is_small(), "what is said needs room");
}

// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a person sees, and whether a finger finds it.

use std::time::Duration;

use beonux_video::Set;
use beonux_video_app::dress::Dress;
use beonux_video_app::keys::Deed;
use beonux_video_app::window::Window;
use gtk::graphene::Rect;
use gtk::prelude::*;
use gtk::{Orientation, Widget};

use crate::stage::{
    assert_that_the_handle_has_room, empty as window, film, for_a_while, is_wanted, playing, shoot,
    shoot_list, until, CALM,
};

pub fn empty() {
    let window = window("en_GB.UTF-8", (1165, 720));
    assert_eq!(window.message().title().as_deref(), Some("Choose a film"));
    assert_eq!(window.title().as_deref(), Some("Video Player"));
    assert!(!window.is_revealed() && !window.screen().is_mapped());
    window.act(Deed::Toggle);
    assert!(!window.is_revealed(), "there is nothing to play");
    shoot(&window, "empty");
}

/// The windows wear another set of colours at once, and take it off again.
pub fn dressed() {
    let window = playing("h264.mp4");
    let play = &window.bar().play;
    let ink = || play.color().to_str().to_string();
    let before = ink();
    let dress = Dress::new(&WidgetExt::display(&*window));
    for (set, wanted) in [
        (Set::Amber, "rgb(26,18,6)"),
        (Set::Paper, "rgb(255,255,255)"),
        (Set::Meadow, "rgb(4,20,11)"),
    ] {
        dress.wear(set.tint().as_ref());
        until("the set is worn", || ink() == wanted);
        shoot(&window, set.name());
    }
    dress.wear(None);
    until("our own colours are back", || ink() == before);
}

/// Everything in the bar that can be pressed or moved.
fn controls(window: &Window) -> Vec<(&'static str, Widget)> {
    let bar = window.bar();
    vec![
        ("menu", window.top().menu.opener.clone().upcast()),
        ("full", window.top().full.clone().upcast()),
        ("back", bar.back.clone().upcast()),
        ("play", bar.play.clone().upcast()),
        ("forward", bar.forward.clone().upcast()),
        ("loud", bar.loud.clone().upcast()),
        ("speed", bar.speed.clone().upcast()),
        ("place", bar.place.clone().upcast()),
    ]
}

/// Where each control lies in the window.
fn places(window: &Window) -> Vec<(&'static str, Rect)> {
    let place = |(name, control): (&'static str, Widget)| {
        (name, control.compute_bounds(window).expect("a place"))
    };
    controls(window).into_iter().map(place).collect()
}

pub fn room_for_a_finger() {
    let window = playing("h264.mp4");
    until("the controls", || window.is_revealed());
    for (name, place) in places(&window) {
        assert!(
            place.width() >= 44.0 && place.height() >= 44.0,
            "{name}: {place:?}"
        );
    }
    window.bar().speed.popup();
    for button in &window.bar().speeds {
        let size =
            [Orientation::Horizontal, Orientation::Vertical].map(|side| button.measure(side, -1).0);
        assert!(size.iter().all(|&side| side >= 44), "{size:?}");
    }
    shoot(&window, "speeds");
    shoot_list(&window.bar().speed, "list-speeds");
    window.bar().speed.popdown();
    window.bar().loud.popup();
    for part in [
        window.bar().mute.upcast_ref::<Widget>(),
        window.bar().volume.upcast_ref(),
    ] {
        let size = [Orientation::Horizontal, Orientation::Vertical];
        let size = size.map(|side| part.measure(side, -1).0);
        assert!(size.iter().all(|&side| side >= 44), "{size:?}");
    }
    shoot_list(&window.bar().loud, "list-loud");
    window.bar().loud.popdown();
    let bar = window.bar().all.compute_bounds(&window.0).expect("a place");
    assert_eq!(bar.width(), 610.0, "all that a small window has");
    let open = &window.message().open;
    assert!(open.measure(Orientation::Vertical, -1).0 >= 44);
    assert_that_the_handle_has_room(&window);
    shoot(&window, "plays");
}

/// Beonux gives every button of every app a height for fingers, and that rule outranks ours.
pub fn round_play() {
    let desktop = gtk::CssProvider::new();
    desktop.load_from_string("window button { min-height: 34px; }");
    let display = gtk::gdk::Display::default().unwrap();
    let level = gtk::STYLE_PROVIDER_PRIORITY_USER;
    gtk::style_context_add_provider_for_display(&display, &desktop, level);
    let window = playing("h264.mp4");
    let play = window.bar().play.clone();
    let size = [Orientation::Horizontal, Orientation::Vertical].map(|way| play.measure(way, -1).0);
    gtk::style_context_remove_provider_for_display(&display, &desktop);
    assert_eq!(size, [44, 44]);
}

pub fn narrow() {
    let window = window("fr_FR.UTF-8", (520, 841));
    shoot(&window, "narrow-empty");
    window.open(&film("turned.mp4"));
    until("a picture", || window.screen().is_filled());
    // A person makes the window narrow again. It had taken the shape of the film. A quarter of a
    // screen of 1280 points is 304 wide, and once the bar was cut there.
    for width in [520, 400, 302] {
        window.set_default_size(width, 680);
        until("a narrow window", || window.width() == width);
        assert_that_nothing_is_cut(&window);
        shoot(&window, &format!("narrow-{width}"));
    }
    // The most that the bar can have: a choice of tracks, and the longest speed.
    let bar = window.bar();
    bar.tracks.opener.set_visible(true);
    bar.speed.set_label("1,25×");
    bar.fit();
    assert_that_nothing_is_cut(&window);
    shoot(&window, "narrow-302-all");
}

/// Run this with the largest letters that System Settings offers.
fn with_large_letters(attempt: impl FnOnce()) {
    let settings = gtk::Settings::default().unwrap();
    let usual = settings.gtk_xft_dpi();
    settings.set_gtk_xft_dpi(usual * 3 / 2);
    attempt();
    settings.set_gtk_xft_dpi(usual);
}

pub fn large() {
    with_large_letters(narrow);
}

fn assert_that_nothing_is_cut(window: &Window) {
    let end = std::time::Instant::now() + std::time::Duration::from_millis(100);
    until("the parts have their places", || {
        std::time::Instant::now() > end
    });
    let whole = Rect::new(0.0, 0.0, window.width() as f32, window.height() as f32);
    let places = places(window);
    for (number, (name, place)) in places.iter().enumerate() {
        assert!(
            whole.contains_rect(place),
            "{name} is outside {}: {place:?}",
            window.width()
        );
        for (other, beside) in &places[..number] {
            assert!(
                place.intersection(beside).is_none(),
                "{name} lies on {other}"
            );
        }
    }
    assert!(
        window.bar().place.width() >= 55,
        "the line has a length, and not {}",
        window.bar().place.width()
    );
    assert_that_the_handle_has_room(window);
}

/// Every text and every name that a screen reader says.
fn texts(widget: &Widget, found: &mut Vec<String>) {
    found.extend(widget.tooltip_text().map(String::from));
    if let Some(label) = widget.downcast_ref::<gtk::Label>() {
        found.push(label.label().into());
    }
    let mut child = widget.first_child();
    while let Some(one) = child {
        texts(&one, found);
        child = one.next_sibling();
    }
}

pub fn french() {
    let window = window("fr_FR.UTF-8", (1165, 720));
    shoot(&window, "french-empty");
    window.open(&film("h264.mp4"));
    until("a picture", || window.screen().is_filled());
    let mut found = Vec::new();
    texts(window.upcast_ref(), &mut found);
    for text in [
        "Mettre en pause",
        "Reculer de 10 secondes",
        "Couper le son",
        "Vitesse 1×",
        "1,25×",
    ] {
        assert!(
            found.iter().any(|one| one == text),
            "no {text} in {found:?}"
        );
    }
    let english = |line: &str| {
        line.split_once(" = ")
            .map(|(english, french)| (english.to_owned(), english == french))
    };
    let lines = beonux_video_app::texts::FRENCH.lines().filter_map(english);
    for (text, _) in lines.filter(|(_, is_same)| !is_same) {
        assert!(!found.contains(&text), "{text} is English");
    }
    shoot(&window, "french");
}

/// Wait until nobody sees the controls. The films are short, so one that is over plays again.
pub fn go_away(window: &Window) {
    until("they go away", || {
        if !is_wanted(window) {
            window.act(Deed::Toggle);
        }
        !window.is_revealed() && !window.bar().play.is_mapped()
    });
}

pub fn calm() {
    let window = playing("h264.mp4");
    until("the controls are there", || {
        window.wake();
        window.is_revealed() && window.bar().play.is_mapped()
    });
    go_away(&window);
    window.follow_pointer((300.0, 200.0));
    assert!(window.is_revealed(), "a movement brings them back");
    go_away(&window);
    window.follow_pointer((300.0, 200.0));
    assert!(!window.is_revealed(), "a pointer that rests does not");
    window.act(Deed::Toggle);
    window.wake();
    for_a_while(CALM + Duration::from_millis(100));
    assert!(
        window.is_revealed(),
        "they stay while the film stands still"
    );
}

/// The controls stay while the film plays.
fn stay(window: &Window) {
    window.act(Deed::Begin);
    for_a_while(CALM + Duration::from_millis(100));
    assert!(window.is_revealed() && is_wanted(window));
}

/// GTK takes the last place of a finger for a pointer that rests there.
pub fn used() {
    let window = playing("h264.mp4");
    let bar = &window.bar().all;
    bar.set_state_flags(gtk::StateFlags::PRELIGHT, false);
    window.wake();
    go_away(&window);
    let place = bar.compute_bounds(&*window).expect("a place").center();
    window.follow_pointer((place.x().into(), place.y().into()));
    stay(&window);
    window.forget_pointer();
    go_away(&window);
    window.forget_pointer();
    assert!(!window.is_revealed(), "nobody wants them");
    window.act(Deed::Toggle);
    window.wake();
    for_a_while(CALM + Duration::from_millis(100));
    window.act(Deed::Begin);
    window.act(Deed::Toggle);
    for_a_while(CALM + Duration::from_millis(300));
    assert!(
        is_wanted(&window) && !window.is_revealed(),
        "their time began"
    );
    let menu = &window.top().menu.opener;
    for opener in window.bar().openers().into_iter().chain([menu]) {
        opener.set_visible(true);
        window.wake();
        until("the controls", || opener.is_mapped());
        opener.popup();
        stay(&window);
        opener.popdown();
        go_away(&window);
    }
}

pub fn finger() {
    let window = playing("h264.mp4");
    window.wake();
    window.tap(1, true);
    assert!(!window.is_revealed());
    window.tap(1, true);
    assert!(window.is_revealed());
    window.tap(1, false);
    assert!(window.is_revealed(), "a mouse shows them only");
}

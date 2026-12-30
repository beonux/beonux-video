// SPDX-License-Identifier: MIT OR Apache-2.0
//! The menu behind the Beonux symbol.

use std::path::PathBuf;

use beonux_video_app::dress::offer;
use beonux_video_app::tracks::Choice;
use beonux_video_app::window::{Window, SETS};
use gtk::prelude::*;
use gtk::{gdk, Orientation};

use crate::program::dialog;
use crate::stage::{empty, memory, playing, shoot_list, until, Stage};

fn open(window: &Window) {
    let menu = &window.top().menu;
    until("the symbol", || menu.opener.is_mapped());
    menu.opener.popup();
    until("the menu", || menu.is_open());
}

/// A person opens a film from the menu, which closes for it.
pub fn film() {
    let window = empty("en_GB.UTF-8", (800, 500));
    let menu = &window.top().menu;
    assert_eq!(menu.opener.tooltip_text().as_deref(), Some("Menu"));
    assert!(menu.opener.is_mapped(), "it is there without a film");
    open(&window);
    let lines = window.lines();
    for line in [&lines.open, &lines.colours] {
        assert!(line.measure(Orientation::Vertical, -1).0 >= 44);
    }
    assert!(!lines.tracks.is_visible(), "there is nothing to choose");
    shoot_list(&menu.opener, "menu");
    lines.open.emit_clicked();
    until("a dialog", || dialog(&window).is_some());
    assert!(!menu.is_open());
    dialog(&window).unwrap().close();
    until("it is closed", || dialog(&window).is_none());
}

/// The sounds and subtitles are one list, which the bar and the menu both show.
pub fn tracks() {
    let window = playing("two-sounds.mkv");
    let (menu, lines) = (&window.top().menu, window.lines());
    let list = &window.bar().tracks.list;
    open(&window);
    assert!(lines.tracks.is_visible());
    lines.tracks.emit_clicked();
    assert_eq!(menu.page(), "Sound and subtitles");
    assert!(list.is_ancestor(&menu.opener));
    shoot_list(&menu.opener, "menu-tracks");
    let buttons = window.bar().tracks.buttons.borrow();
    let (choice, second) = buttons[1].clone();
    drop(buttons);
    second.emit_clicked();
    assert_eq!(choice, Choice::Sound(1));
    let sound = window.ask(|player, _| player.playing().sound());
    assert_eq!(sound, Some(Some(1)));
    until("the menu closes", || !menu.is_open());
    until("its first page", || menu.page() == "first");
    let opener = &window.bar().tracks.opener;
    window.wake();
    until("the bar", || opener.is_mapped());
    opener.popup();
    until("the list is back in the bar", || list.is_ancestor(opener));
    opener.popdown();
}

/// The colour of the text on the button for playing.
fn ink(window: &Window) -> String {
    window.bar().play.color().to_str().into()
}

/// A film, and what the colours in its menu are written into.
fn dressed() -> (Stage, PathBuf) {
    let window = playing("silent-av1.webm");
    let file = memory().join("colours");
    assert!(!window.lines().sets[1].is_sensitive(), "nobody offers them");
    offer(&program(&window), &display(), file.clone());
    until("ours are marked", || window.lines().sets[0].is_active());
    (window, file)
}

fn program(window: &Window) -> gtk::Application {
    window.application().expect("a program")
}

fn display() -> gdk::Display {
    gdk::Display::default().expect("a screen")
}

/// A person chooses other colours, and every window wears them.
pub fn colours() {
    let (window, file) = dressed();
    let lines = window.lines();
    open(&window);
    lines.colours.emit_clicked();
    assert_eq!(window.top().menu.page(), "Colours");
    shoot_list(&window.top().menu.opener, "menu-colours");
    let before = ink(&window);
    for (button, set) in lines.sets.iter().zip(SETS).skip(1) {
        button.emit_clicked();
        until("the button is marked", || button.is_active());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), set.name());
        assert!(window.top().menu.is_open(), "a person tries another one");
    }
    until("green is worn", || ink(&window) == "rgb(4,20,11)");
    lines.sets[0].emit_clicked();
    until("ours are back", || ink(&window) == before);
    std::fs::remove_dir_all(memory()).unwrap();
}

/// The next start has the same colours. What cannot be written down holds until the end.
pub fn remembered() {
    std::fs::create_dir_all(memory()).unwrap();
    std::fs::write(memory().join("colours"), "Amber\n").unwrap();
    let window = playing("silent-av1.webm");
    let app = program(&window);
    offer(&app, &display(), memory().join("colours"));
    until("yellow is worn", || ink(&window) == "rgb(26,18,6)");
    assert!(window.lines().sets[1].is_active());
    std::fs::remove_dir_all(memory()).unwrap();
    std::fs::write(memory(), "no folder").unwrap();
    window.lines().sets[3].emit_clicked();
    until("green is worn", || ink(&window) == "rgb(4,20,11)");
    std::fs::remove_file(memory()).unwrap();
    app.activate_action("colours", Some(&"no such set".to_variant()));
    until("ours are back", || window.lines().sets[0].is_active());
    std::fs::remove_dir_all(memory()).unwrap();
}

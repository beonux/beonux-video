// SPDX-License-Identifier: MIT OR Apache-2.0
//! Sounds and subtitles: what is offered, and the words under the film.

use std::path::PathBuf;
use std::time::Duration;

use beonux_video_app::keys::Deed;
use beonux_video_app::tracks::Choice;
use beonux_video_app::window::Window;
use gtk::graphene::Rect;
use gtk::prelude::*;
use gtk::Orientation;

use crate::looks::go_away;
use crate::stage::{empty, film, for_a_while, is_wanted, playing, shoot, until, Stage};

/// The names in the list.
fn offered(window: &Window) -> Vec<String> {
    let buttons = window.bar().tracks.buttons.borrow();
    let name = |button: &gtk::ToggleButton| {
        let label = button.child().and_downcast::<gtk::Label>();
        label.unwrap().label().to_string()
    };
    buttons.iter().map(|(_, button)| name(button)).collect()
}

fn choose(window: &Window, wanted: Choice) {
    let buttons = window.bar().tracks.buttons.borrow();
    let button = buttons.iter().find(|(choice, _)| *choice == wanted);
    let button = button.expect("it is offered").1.clone();
    drop(buttons);
    button.emit_clicked();
}

fn marked(window: &Window) -> Vec<Choice> {
    let buttons = window.bar().tracks.buttons.borrow();
    let marked = buttons.iter().filter(|(_, button)| button.is_active());
    marked.map(|(choice, _)| *choice).collect()
}

/// These words stand under the film while it plays.
fn reads(window: &Window, wanted: &str) {
    until(wanted, || {
        window.words().is_visible() && window.words().label() == wanted
    });
}

pub fn inside() {
    let window = playing("subtitles.mkv");
    assert!(window.bar().tracks.opener.is_visible());
    assert_eq!(offered(&window), ["None", "English", "Français, Complet"]);
    assert_eq!(marked(&window), [Choice::Subtitles(None)]);
    assert!(!window.words().is_visible());
    choose(&window, Choice::Subtitles(Some(0)));
    window.act(Deed::Begin);
    reads(&window, "Good day");
    reads(&window, "Fish & chips");
    until("they go", || !window.words().is_visible());
    choose(&window, Choice::Subtitles(Some(1)));
    window.act(Deed::Begin);
    reads(&window, "Bonjour");
    assert_eq!(marked(&window), [Choice::Subtitles(Some(1))]);
    choose(&window, Choice::Subtitles(None));
    assert!(!window.words().is_visible());
}

pub fn list() {
    let window = playing("two-sounds.mkv");
    until("the controls", || window.is_revealed());
    assert_eq!(offered(&window), ["Français", "English, Commentary"]);
    choose(&window, Choice::Sound(1));
    let sound = || window.ask(|player, _| player.playing().sound()).flatten();
    assert_eq!(
        (sound(), marked(&window)),
        (Some(1), vec![Choice::Sound(1)])
    );
    let turn = window.ask(|player, _| player.is_busy());
    choose(&window, Choice::Sound(1));
    assert_eq!((sound(), turn), (Some(1), Some(true)), "nothing changes");
    let opener = &window.bar().tracks.opener;
    let sides = [Orientation::Horizontal, Orientation::Vertical];
    assert!(sides.iter().all(|&side| opener.measure(side, -1).0 >= 44));
    opener.popup();
    for (_, button) in window.bar().tracks.buttons.borrow().iter() {
        assert!(sides.iter().all(|&side| button.measure(side, -1).0 >= 44));
        let name = button.child().expect("a name");
        let whole = name.measure(Orientation::Horizontal, -1).1;
        until("the whole name", || name.width() >= whole);
    }
    shoot(&window, "tracks");
    window.open(&film("h264.mp4"));
    until("another film", || !opener.is_visible());
}

/// A film in a folder of its own, with these files beside it.
fn beside(files: &[(&str, &str)]) -> (PathBuf, Stage) {
    let folder = std::env::temp_dir().join(format!("beonux-words-{}", std::process::id()));
    std::fs::create_dir(&folder).unwrap();
    std::fs::copy(film("h264.mp4"), folder.join("Film.mp4")).unwrap();
    for (file, text) in files {
        std::fs::write(folder.join(file), text).unwrap();
    }
    let window = empty("fr_FR.UTF-8", (1165, 720));
    window.open(&folder.join("Film.mp4"));
    until("a picture", || window.screen().is_filled());
    (folder, window)
}

/// The words lie in the window, and above the bar.
fn have_room(window: &Window) {
    let place = |widget: &gtk::Widget| widget.compute_bounds(window).expect("a place");
    let words = place(window.words().upcast_ref());
    let bar = place(window.bar().all.upcast_ref());
    let whole = Rect::new(0.0, 0.0, window.width() as f32, window.height() as f32);
    assert!(whole.contains_rect(&words), "{words:?}");
    assert!(words.intersection(&bar).is_none(), "{words:?} {bar:?}");
}

pub fn from_a_file() {
    let long = "0:00,000 --> 0:59,000\n<i>Des mots qui restent</i> tout le film, et assez longs \
                pour prendre deux rangs dans une petite fenêtre";
    let (folder, window) = beside(&[("Film.srt", "no subtitles"), ("Film.fr.srt", long)]);
    assert_eq!(offered(&window), ["Aucun", "Français", "Depuis un fichier"]);
    choose(&window, Choice::File(1));
    assert!(!window.words().is_visible(), "there is nothing in it");
    choose(&window, Choice::File(0));
    until("the words", || window.words().is_visible());
    let words = window.words().label();
    assert!(words.starts_with("Des mots qui restent tout"));
    assert_eq!(marked(&window), [Choice::File(0)]);
    until("the bar begins to go", || {
        if !is_wanted(&window) {
            window.act(Deed::Toggle);
        }
        !window.is_revealed()
    });
    for_a_while(Duration::from_millis(50));
    assert!(window.bar().play.is_mapped(), "it fades");
    have_room(&window);
    go_away(&window);
    window.act(Deed::Toggle);
    for_a_while(Duration::from_millis(300));
    have_room(&window);
    shoot(&window, "words");
    window.set_default_size(520, 841);
    until("a narrow window", || window.width() == 520);
    window.wake();
    for_a_while(Duration::from_millis(300));
    have_room(&window);
    shoot(&window, "words-narrow");
    window.act(Deed::Begin);
    assert!(window.words().is_visible(), "a jump leaves them there");
    std::fs::remove_dir_all(&folder).unwrap();
}

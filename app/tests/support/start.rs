// SPDX-License-Identifier: MIT OR Apache-2.0
//! The start page: the films to go on with, and the new ones.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use beonux_video::film::{Time, SECOND};
use beonux_video::Places;
use beonux_video_app::keys::Deed;
use beonux_video_app::start::peek::peek;
use beonux_video_app::start::poster::shrunk;
use beonux_video_app::start::Tile;
use beonux_video_app::window::places::{mark, read};
use beonux_video_app::window::Window;
use gtk::gdk::{self, Key, ModifierType};
use gtk::glib;
use gtk::prelude::*;

use crate::stage::{
    assert_that_the_handle_has_room, film, made, memory, place, setup, shoot, until, Stage,
};

const MINUTE: Time = 60 * SECOND;

fn folder() -> PathBuf {
    memory().join("Videos")
}

/// A window of a person with these films, who stopped in the long one after three minutes.
fn at_home(films: &[(&str, &str)], locale: &str, size: (i32, i32)) -> Stage {
    fs::create_dir_all(folder()).unwrap();
    for (from, to) in films {
        fs::copy(film(from), folder().join(to)).unwrap();
    }
    let mut places = Places::default();
    let long = mark(&film("long.mp4")).unwrap();
    places.note(long, 3 * MINUTE, Some(10 * MINUTE));
    fs::write(memory().join("places"), places.to_text()).unwrap();
    let mut setup = setup(locale);
    setup.films = folder();
    made(setup, size)
}

fn until_filled(window: &Window, count: usize) {
    until("the films", || window.start_page().tiles().len() == count);
    let is_filled = |tile: &Tile| tile.poster.is_filled();
    until("their pictures", || {
        window.start_page().tiles().iter().all(is_filled)
    });
}

fn names(window: &Window) -> Vec<String> {
    let name = |tile: &Tile| tile.path().file_stem().unwrap().to_string_lossy().into();
    window.start_page().tiles().iter().map(name).collect()
}

const FILMS: [(&str, &str); 5] = [
    ("long.mp4", "The Harbour.mp4"),
    ("h264.mp4", "Beacon.mp4"),
    ("turned.mp4", "Low Tide.mp4"),
    ("silent-wide.mp4", "Late Work.mp4"),
    ("mpeg4.avi", "Morning Glass.avi"),
];

/// The picture of a film has the points that the widest window needs, and none that the film lacks.
fn is_sharp(window: &Window, tile: &Tile) {
    // The film is 160 by 90, and its sides are cut.
    assert_eq!(tile.poster.points(), 146);
    let room = tile.poster.finest();
    assert!(
        room.0 >= tile.poster.width() as f32 && room.0 >= 602.0,
        "{room:?}"
    );
    let renderer = window.renderer().unwrap();
    let grey = glib::Bytes::from_owned(vec![99; 1_600 * 900 * 3]);
    let format = gdk::MemoryFormat::R8g8b8;
    let large = gdk::MemoryTexture::new(1_600, 900, format, &grey, 1_600 * 3);
    let picture = shrunk(large.as_ref(), ((1_600, 900), 0), (602.0, 372.0), &renderer);
    assert_eq!(picture.unwrap().width(), 602);
}

/// A film with its picture and what is left of it. A press goes on with it.
pub fn continues() {
    let window = at_home(&FILMS, "en_GB.UTF-8", (1165, 720));
    until_filled(&window, 5);
    assert_eq!(window.top().name(), "Continue");
    assert_eq!(window.message().title(), None);
    let tiles = window.start_page().tiles();
    let first = &tiles[0];
    assert_eq!(names(&window)[0], "The Harbour");
    assert_eq!(first.more(), "7 min left");
    let part = first.poster.part().unwrap();
    assert!((part - 0.3).abs() < 0.01, "{part}");
    assert!(tiles[1].poster.part().is_none() && tiles[1].more() == "1 min");
    for tile in &tiles {
        let place = tile.button.compute_bounds(&window.0).unwrap();
        assert!(place.width() >= 187.0 && place.height() >= 144.0);
    }
    is_sharp(&window, first);
    let open = &window.start_page().open;
    let button = open.compute_bounds(&window.0).unwrap();
    assert!(button.height() >= 44.0 && open.is_mapped());
    shoot(&window, "start");
    assert!(window.lines().forget.get_visible());
    assert_eq!(
        window.press(Key::Right, ModifierType::empty()),
        glib::Propagation::Proceed,
        "it goes from film to film"
    );
    first.button.emit_clicked();
    until("it plays", || window.screen().is_filled());
    assert!(
        !window.lines().forget.get_visible(),
        "it would take the film away"
    );
    until("it goes on", || place(&window) >= 3 * MINUTE);
    assert!(!window.start_page().all.is_visible());
    assert_eq!(window.top().name(), "The Harbour");
    assert!(window.start_page().tiles().is_empty(), "nothing is kept");
    drop(window);
    fs::remove_dir_all(memory()).unwrap();
}

/// One line of the menu empties the list. The film is a new one again.
pub fn forgets() {
    let window = at_home(&FILMS[..2], "fr_FR.UTF-8", (400, 720));
    until_filled(&window, 2);
    assert_that_the_handle_has_room(&window);
    shoot(&window, "start-narrow");
    // Beside the symbol is no room, so the heading stands above the films.
    let (title, _) = window.start_page().title();
    assert_eq!(
        (title.as_str(), window.top().name()),
        ("Reprendre", title.clone())
    );
    let full = window.top().full.compute_bounds(&window.0).unwrap();
    assert!(full.x() + full.width() <= window.width() as f32, "{full:?}");
    let forget = window.lines().forget.clone();
    assert!(forget.get_visible());
    forget.emit_clicked();
    assert_eq!(read(&memory().join("places")).unwrap().marks().count(), 0);
    until_filled(&window, 2);
    assert_eq!(window.top().name(), "Ajouts récents dans Vidéos");
    assert!(!forget.get_visible(), "nothing is left to forget");
    let tiles = window.start_page().tiles();
    assert!(tiles.iter().all(|tile| tile.poster.part().is_none()));
    drop(window);
    fs::remove_dir_all(memory()).unwrap();
}

/// What cannot be read has no picture, and says why when a person wants it.
pub fn unreadable() {
    fs::create_dir_all(folder()).unwrap();
    fs::write(folder().join("Broken.mp4"), "no film").unwrap();
    let window = at_home(
        &[("sound.ogg", "Only sound.ogv")],
        "en_GB.UTF-8",
        (770, 720),
    );
    until("the films", || window.start_page().tiles().len() == 2);
    let tiles = window.start_page().tiles();
    let broken = tiles
        .iter()
        .find(|tile| tile.path().ends_with("Broken.mp4"));
    let broken = broken.unwrap();
    broken.button.emit_clicked();
    until("it is told", || window.message().title().is_some());
    assert!(!broken.poster.is_filled() && broken.more().is_empty());
    assert_ne!(window.top().name(), "New in Videos", "that page is gone");
    assert!(!window.start_page().all.is_visible());
    drop(window);
    fs::remove_dir_all(memory()).unwrap();
}

/// The disk needs long. The window says something meanwhile, and the films come all the same.
pub fn slow() {
    fs::create_dir_all(folder()).unwrap();
    let list = memory().join("places");
    let window = at_home(&FILMS[..1], "en_GB.UTF-8", (1165, 720));
    drop(window);
    fs::remove_file(&list).unwrap();
    // Reading it waits for somebody who writes.
    let pipe = std::process::Command::new("mkfifo").arg(&list).status();
    assert!(pipe.unwrap().success());
    let mut setup = setup("en_GB.UTF-8");
    setup.films = folder();
    let window = made(setup, (1165, 720));
    until("it is told", || window.message().all.opacity() > 0.5);
    assert_eq!(window.message().title().as_deref(), Some("Choose a film"));
    fs::write(&list, "").unwrap();
    until_filled(&window, 1);
    assert_eq!(window.message().title(), None);
    drop(window);
    fs::remove_dir_all(memory()).unwrap();
}

/// A film from a USB key is not in the folder. Its place can be forgotten.
pub fn away() {
    let window = at_home(&[], "en_GB.UTF-8", (1165, 720));
    until("it is told", || window.message().all.opacity() > 0.5);
    let forget = window.lines().forget.clone();
    assert!(forget.get_visible());
    forget.emit_clicked();
    assert_eq!(read(&memory().join("places")).unwrap().marks().count(), 0);
    until("it is told", || window.message().all.opacity() > 0.5);
    assert!(!forget.get_visible());
    drop(window);
    fs::remove_dir_all(memory()).unwrap();
}

/// The graphics card refuses the picture, so a copy of it comes. Nobody knows the length.
pub fn endless() {
    fs::create_dir_all(folder()).unwrap();
    fs::write(folder().join("Endless.mp4"), "endless-film strange-card").unwrap();
    let mut setup = setup("en_GB.UTF-8");
    setup.films = folder();
    setup.decoder = std::env::current_exe().unwrap();
    let window = made(setup, (1165, 720));
    until_filled(&window, 1);
    assert_eq!(window.start_page().tiles()[0].more(), "");
    drop(window);
    fs::remove_dir_all(memory()).unwrap();
}

/// The computer has much to do, and the first look at a film is too late. The next one is not.
pub fn late() {
    fs::create_dir_all(folder()).unwrap();
    let late = folder().join("Late.mp4");
    fs::write(&late, "nothing").unwrap();
    let mut setup = setup("en_GB.UTF-8");
    setup.films = folder();
    setup.decoder = std::env::current_exe().unwrap();
    let window = made(setup, (1165, 720));
    until("the film", || window.start_page().tiles().len() == 1);
    let start = Instant::now();
    until("the first look has begun", || {
        start.elapsed() > Duration::from_secs(1)
    });
    assert!(!window.start_page().tiles()[0].poster.is_filled());
    fs::write(&late, "film copy").unwrap();
    until_filled(&window, 1);
    drop(window);
    fs::remove_dir_all(memory()).unwrap();
}

/// Without a film in the folder the window asks for one. Nothing is said before that is known.
pub fn without_films() {
    let window = at_home(&[], "en_GB.UTF-8", (1165, 720));
    until("it is told", || window.message().all.opacity() > 0.5);
    assert_eq!(window.message().title().as_deref(), Some("Choose a film"));
    assert!(!window.start_page().all.is_visible());
    window.act(Deed::Toggle);
    assert!(window.ask(|_, _| ()).is_none());
    drop(window);
    fs::remove_dir_all(memory()).unwrap();
}

/// The picture is that of the place, also when the graphics card keeps its own.
pub fn peeks() {
    let decoder = setup("en_GB.UTF-8").decoder;
    for name in ["h264.mp4", "mpeg4.avi", "vp9.webm", "h264.ts"] {
        for has_copies in [false, true] {
            // It gives up after three seconds, and a computer that builds may be busy.
            let mut tries =
                std::iter::repeat_with(|| peek(&film(name), &decoder, None, has_copies));
            let seen = tries.by_ref().take(3).flatten().next();
            let size = seen.and_then(|seen| seen.film.size);
            assert!(size.is_some(), "{name} {has_copies}");
        }
    }
    for name in ["words.srt", "nobody.mp4", ""] {
        assert!(peek(&film(name), &decoder, None, false).is_err(), "{name}");
    }
    let nowhere = Path::new("/nowhere/decoder");
    assert!(peek(&film("h264.mp4"), nowhere, None, false).is_err());
}

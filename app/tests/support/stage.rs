// SPDX-License-Identifier: MIT OR Apache-2.0
//! A window to try things with.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use beonux_video::film::Time;
use beonux_video_app::window::{Setup, Window};
use gtk::prelude::*;
use gtk::{gio, glib};

#[path = "reach.rs"]
pub mod reach;

/// No step takes so long.
pub const LONGEST: Duration = Duration::from_secs(20);

pub fn film(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    folder.join("../decoder/tests/films").join(name)
}

/// The controls go away sooner than for a person, as the films are short.
pub const CALM: Duration = Duration::from_millis(500);

/// The program that the build has put beside the player.
fn decoder() -> PathBuf {
    let here = Path::new(env!("CARGO_BIN_EXE_beonux-video"));
    here.with_file_name("beonux-video-decoder")
}

/// A folder for what these tests remember.
pub fn memory() -> PathBuf {
    std::env::temp_dir().join(format!("beonux-video-memory-{}", std::process::id()))
}

/// An empty window of a person with this language. It is closed when it is dropped.
pub struct Stage(pub Window);

impl std::ops::Deref for Stage {
    type Target = Window;

    fn deref(&self) -> &Window {
        &self.0
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            reach::assert_that_each_control_is_reached(&self.0);
        }
        self.0.close();
        while glib::MainContext::default().iteration(false) {}
    }
}

thread_local! {
    /// One for all windows, as in the program.
    static APP: gtk::Application = {
        let app = gtk::Application::new(None::<&str>, gio::ApplicationFlags::NON_UNIQUE);
        app.register(gio::Cancellable::NONE).unwrap();
        app
    };
}

pub fn empty(locale: &str, size: (i32, i32)) -> Stage {
    made(setup(locale), size)
}

pub fn setup(locale: &str) -> Setup {
    Setup {
        decoder: decoder(),
        sink: "fakesink sync=true".to_owned(),
        locale: locale.to_owned(),
        calm: CALM,
        memory: memory(),
        films: memory().join("nobody has films here"),
        has_buttons: false,
    }
}

/// A window that is not on the screen yet.
pub fn unseen(setup: Setup) -> Stage {
    Stage(APP.with(|app| Window::new(app, setup)))
}

pub fn made(setup: Setup, size: (i32, i32)) -> Stage {
    let window = unseen(setup);
    window.set_default_size(size.0, size.1);
    window.present();
    until("the window is there", || window.width() > 0);
    window
}

/// A window in which this film shows its first picture.
pub fn playing(name: &str) -> Stage {
    let window = empty("en_GB.UTF-8", (1165, 720));
    window.open(&film(name));
    // The size can be told a moment after the first picture, when the computer is busy.
    until("a picture and its size", || {
        window.screen().is_filled() && window.screen().size().0 > 0.0
    });
    window
}

/// The handle of a window stands at the middle of its top edge, and no control lies there.
pub fn assert_that_the_handle_has_room(window: &Window) {
    let middle = f64::from(window.width()) / 2.0;
    for side in [-18.0, 0.0, 18.0] {
        for depth in [2.0, 22.0, 42.0] {
            let hit = window.pick(middle + side, depth, gtk::PickFlags::DEFAULT);
            let button = hit.and_then(|hit| hit.ancestor(gtk::Button::static_type()));
            assert!(button.is_none(), "{button:?} lies at {side}, {depth}");
        }
    }
}

/// Let GTK's dialog know no recent files. It asks for each of them, and when the dialog is closed
/// before the answer, GTK 4.24 uses a list that is gone. What a person opened is not ours to read
/// either. Only GLib looks in the empty folder: the fonts stay where they are.
pub fn forget_recent_files() {
    const DATA: &str = "XDG_DATA_HOME";
    let before = std::env::var_os(DATA);
    let empty = std::env::temp_dir().join("beonux-tests-without-recent-files");
    std::env::set_var(DATA, &empty);
    // It asks once and keeps the answer.
    assert_eq!(glib::user_data_dir(), empty);
    match before {
        Some(before) => std::env::set_var(DATA, before),
        None => std::env::remove_var(DATA),
    }
}

/// Let the window work until this holds.
pub fn until(what: &str, holds: impl Fn() -> bool) {
    let start = Instant::now();
    while !holds() {
        assert!(start.elapsed() < LONGEST, "never: {what}");
        step();
    }
}

/// Let the window work for a moment.
pub fn step() {
    glib::MainContext::default().iteration(false);
    std::thread::sleep(Duration::from_millis(1));
}

pub fn for_a_while(time: Duration) {
    let start = Instant::now();
    until("a while passes", || start.elapsed() >= time);
}

pub fn place(window: &Window) -> Time {
    window
        .ask(|player, now| player.playing().place(now))
        .unwrap()
}

pub fn is_wanted(window: &Window) -> bool {
    window.ask(|player, _| player.is_wanted()).unwrap()
}

/// Save what the window looks like, when somebody wants to see it.
pub fn shoot(window: &Window, name: &str) {
    window.wake();
    save(window, name);
}

/// Save what this button has opened.
pub fn shoot_list(opener: &gtk::MenuButton, name: &str) {
    save(&opener.popover().expect("it opens something"), name);
}

fn save(part: &(impl IsA<gtk::Native> + IsA<gtk::Widget>), name: &str) {
    let Some(folder) = std::env::var_os("SHOTS") else {
        return;
    };
    for_a_while(Duration::from_millis(300));
    let (width, height) = (part.width(), part.height());
    let snapshot = gtk::Snapshot::new();
    // Two points for each one of the window, as on a fine screen.
    snapshot.scale(2.0, 2.0);
    let paintable = gtk::WidgetPaintable::new(Some(part));
    paintable.snapshot(&snapshot, width.into(), height.into());
    let node = snapshot.to_node().expect("something is drawn");
    let renderer = part.renderer().expect("something that is shown");
    let file = Path::new(&folder).join(format!("{name}.png"));
    renderer
        .render_texture(node, None)
        .save_to_png(file)
        .unwrap();
}

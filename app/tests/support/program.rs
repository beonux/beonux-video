// SPDX-License-Identifier: MIT OR Apache-2.0
//! The way from the desktop to the film: dialogs, events of GTK and the command line.

use std::process::{Child, Command};
use std::time::{Duration, Instant};

use beonux_video::Speed;
use beonux_video_app::keys::Deed;
use beonux_video_app::window::Window;
use gtk::glib::translate::IntoGlib;
use gtk::prelude::*;
use gtk::{gdk, gio, glib};

use crate::looks::go_away;
use crate::stage::{empty, film, is_wanted, playing, until};

/// The dialog that GTK shows when no desktop has one of its own.
pub fn dialog(window: &Window) -> Option<gtk::Window> {
    let all = gtk::Window::list_toplevels().into_iter();
    let mut windows = all.filter_map(|widget| widget.downcast::<gtk::Window>().ok());
    windows.find(|one| one.transient_for().as_ref() == Some(window.upcast_ref()))
}

#[allow(deprecated)]
pub fn choose() {
    let window = empty("en_GB.UTF-8", (1165, 720));
    window.message().open.emit_clicked();
    until("a dialog", || dialog(&window).is_some());
    let shown = dialog(&window).unwrap();
    assert_eq!(shown.title().as_deref(), Some("Open a film"));
    shown.close();
    until("it is closed", || dialog(&window).is_none());
    assert!(window.ask(|_, _| ()).is_none(), "nothing was chosen");
    window.act(Deed::Open);
    until("a dialog", || dialog(&window).is_some());
    let shown = dialog(&window).unwrap();
    let chooser = shown.downcast_ref::<gtk::FileChooserDialog>().unwrap();
    let wanted = gio::File::for_path(film("h264.mp4"));
    chooser.set_file(&wanted).unwrap();
    until("the file", || chooser.file().is_some());
    chooser.response(gtk::ResponseType::Accept);
    until("a picture", || window.screen().is_filled());
    window.act(Deed::Close);
    assert!(window.ask(|_, _| ()).is_none());
}

/// The first listener of this kind on a widget.
fn listener<T: IsA<glib::Object>>(widget: &impl IsA<gtk::Widget>) -> T {
    let all = widget.observe_controllers();
    let mut all = all.iter::<glib::Object>().flatten();
    all.find_map(|one| one.downcast::<T>().ok())
        .expect("a listener")
}

pub fn events() {
    let window = playing("h264.mp4");
    let motion: gtk::EventControllerMotion = listener(&window.0);
    window.act(Deed::Begin);
    go_away(&window);
    motion.emit_by_name::<()>("motion", &[&40.0, &40.0]);
    assert!(window.is_revealed());
    // GTK has key listeners of its own, so this tries each of them.
    let keys = window.observe_controllers();
    let keys = keys.iter::<glib::Object>().flatten();
    let space = gdk::Key::space.into_glib();
    let none = gdk::ModifierType::empty();
    let taken = keys
        .filter_map(|one| one.downcast::<gtk::EventControllerKey>().ok())
        .filter(|one| one.propagation_phase() == gtk::PropagationPhase::Capture)
        .filter(|one| one.emit_by_name::<bool>("key-pressed", &[&space, &0_u32, &none]));
    assert_eq!((taken.count(), is_wanted(&window)), (1, false));
    let press: gtk::GestureClick = listener(window.screen());
    press.emit_by_name::<()>("released", &[&1, &40.0, &40.0]);
    assert!(window.is_revealed());
    window.bar().speeds[0].emit_clicked();
    assert_eq!(
        window.ask(|player, _| player.playing().speed()),
        Some(Speed::Half)
    );
    let drop: gtk::DropTarget = listener(&window.0);
    let files = gdk::FileList::from_array(&[gio::File::for_path(film("vp9.webm"))]);
    let dropped = |value: glib::Value| {
        drop.emit_by_name::<bool>("drop", &[&glib::BoxedValue(value), &40.0, &40.0])
    };
    assert!(!dropped(7.to_value()), "that is no file");
    assert!(dropped(files.to_value()));
    until("the other film", || {
        window.title().as_deref() == Some("vp9")
    });
}

/// The processes that this one has started.
fn children(program: &Child) -> Vec<String> {
    let id = program.id();
    let list = std::fs::read_to_string(format!("/proc/{id}/task/{id}/children"));
    list.unwrap_or_default()
        .split_whitespace()
        .map(String::from)
        .collect()
}

fn ends(mut program: Child) {
    let started = children(&program);
    program.kill().unwrap();
    program.wait().unwrap();
    let is_there = |id: &String| std::fs::read_to_string(format!("/proc/{id}/comm")).is_ok();
    until("its decoders are gone", || !started.iter().any(is_there));
}

/// A program that lies alone finds no decoder beside it, and looks where it was installed.
fn run_alone() {
    let folder = std::env::temp_dir().join(format!("beonux-video-{}", std::process::id()));
    std::fs::create_dir(&folder).unwrap();
    let copy = folder.join("beonux-video");
    std::fs::copy(env!("CARGO_BIN_EXE_beonux-video"), &copy).unwrap();
    let mut program = Command::new(&copy)
        .arg(film("silent-av1.webm"))
        .spawn()
        .unwrap();
    std::thread::sleep(Duration::from_millis(700));
    assert!(program.try_wait().unwrap().is_none(), "it says why");
    ends(program);
    std::fs::remove_dir_all(&folder).unwrap();
}

pub fn run() {
    run_alone();
    let mut program = Command::new(env!("CARGO_BIN_EXE_beonux-video"));
    // Films without sound, so nobody who builds this hears them.
    program.args([film("silent-av1.webm"), film("silent-wide.mp4")]);
    let mut program = program.env("LANG", "fr_FR.UTF-8").spawn().unwrap();
    until("a decoder for each film", || children(&program).len() == 2);
    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(500) {
        assert!(program.try_wait().unwrap().is_none(), "it runs");
    }
    ends(program);
    let mut empty = Command::new(env!("CARGO_BIN_EXE_beonux-video"))
        .spawn()
        .unwrap();
    std::thread::sleep(Duration::from_millis(700));
    assert!(empty.try_wait().unwrap().is_none() && children(&empty).is_empty());
    ends(empty);
}

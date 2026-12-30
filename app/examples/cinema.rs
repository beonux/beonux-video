// SPDX-License-Identifier: MIT OR Apache-2.0
//! Watches a whole film in the window, and says how it went.
//!
//! `cargo run --release -p beonux-video-app --example cinema -- FILM [EVERY] [JUMPS]`
//!
//! Every EVERY seconds (60) it prints how far the film is behind the clock, how many pictures
//! were shown, and the memory of the window and of its decoder. With JUMPS it does not watch
//! the film but goes to so many places in it, and says how long a person waits for the picture.
//! With `SHOTS=FOLDER` it saves what the window looks like each time.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

use beonux_video::film::{Time, SECOND};
use beonux_video::words::clock;
use beonux_video_app::window::{Setup, Window, CALM, STYLE};
use gtk::prelude::*;
use gtk::{gio, glib};

/// No picture takes so long.
const LONGEST: Duration = Duration::from_secs(20);

/// Let the window work until this holds. False when it never does.
fn until(holds: impl Fn() -> bool, longest: Duration) -> bool {
    let start = Instant::now();
    while !holds() {
        if start.elapsed() > longest {
            return false;
        }
        glib::MainContext::default().iteration(false);
        std::thread::sleep(Duration::from_micros(500));
    }
    true
}

fn opened(film: &Path) -> Window {
    let app = gtk::Application::new(None::<&str>, gio::ApplicationFlags::NON_UNIQUE);
    app.register(gio::Cancellable::NONE).expect("a program");
    beonux_look::style::install(STYLE);
    let here = std::env::current_exe().expect("this program");
    let folder = here.ancestors().nth(2).expect("the folder of the build");
    let setup = Setup {
        decoder: folder.join("beonux-video-decoder"),
        sink: "pulsesink".to_owned(),
        locale: String::new(),
        calm: CALM,
        memory: std::env::temp_dir().join("beonux-video-cinema"),
        films: std::env::temp_dir().join("beonux-video-cinema"),
        has_buttons: false,
    };
    let window = Window::new(&app, setup);
    window.present();
    window.open(film);
    window
}

/// The memory of a process in millions of bytes. What it shares counts in part.
fn memory(id: u32) -> u64 {
    let rows = std::fs::read_to_string(format!("/proc/{id}/smaps_rollup")).unwrap_or_default();
    // What Linux has put into the swap file belongs to it as well.
    let ours = ["Pss:", "SwapPss:"];
    let rows = rows.lines().map(|row| row.split_whitespace());
    let numbers = rows.filter_map(|mut words| {
        let is_ours = words.next().is_some_and(|name| ours.contains(&name));
        words.next().filter(|_| is_ours)?.parse::<u64>().ok()
    });
    numbers.sum::<u64>() / 1000
}

fn place(window: &Window) -> Time {
    let place = window.ask(|player, now| player.playing().place(now));
    place.unwrap_or(0)
}

/// Save what the window looks like, when somebody wants to see it.
fn shoot(window: &Window, name: &str) {
    let folder = std::env::var_os("SHOTS").map(PathBuf::from);
    let snapshot = gtk::Snapshot::new();
    let (width, height) = (window.width().into(), window.height().into());
    gtk::WidgetPaintable::new(Some(window)).snapshot(&snapshot, width, height);
    let drawn = snapshot.to_node().zip(window.renderer());
    if let (Some(folder), Some((node, renderer))) = (folder, drawn) {
        let texture = renderer.render_texture(node, None);
        let saved = texture.save_to_png(folder.join(name));
        saved.expect("a folder for the pictures");
    }
}

/// Counts every new picture on the screen.
fn counted(window: &Window) -> Rc<Cell<u32>> {
    let shown = Rc::new(Cell::new(0));
    let (count, last) = (Rc::clone(&shown), Cell::new(None));
    window.screen().add_tick_callback(move |screen, _| {
        let picture = screen.picture();
        if picture != last.replace(picture.clone()) {
            count.set(count.get() + 1);
        }
        glib::ControlFlow::Continue
    });
    shown
}

fn watch(window: &Window, every: Duration) {
    let shown = counted(window);
    let decoder = window.ask(|player, _| player.decoder()).unwrap_or(0);
    let (start, first) = (Instant::now(), place(window));
    let plays = || window.ask(|player, _| player.is_wanted()) == Some(true);
    let mut before = 0;
    while plays() {
        let next = Instant::now() + every;
        until(|| !plays() || Instant::now() > next, every * 2);
        let place = place(window);
        let behind = start.elapsed().as_millis() as i64 - (place - first) as i64 / 1_000_000;
        println!(
            "{:>8}  {behind:>5} ms behind the clock  {:>5} pictures  {} MB and {} MB",
            clock(place),
            shown.get() - before,
            memory(std::process::id()),
            memory(decoder),
        );
        shoot(window, &format!("at-{}.png", place / SECOND));
        before = shown.get();
    }
    let said = window.message().title();
    println!("over: {before} pictures, said: {said:?}");
}

/// Go to places all over the film, in an order like that of a person who looks for one.
fn jump(window: &Window, count: u64) {
    let length = window.ask(|player, _| player.playing().film().length);
    let length = length.flatten().expect("a film that says how long it is");
    let mut waits = Vec::new();
    for number in 1..=count {
        let there = length / 1000 * (number * 619 % 1000);
        let seconds = there as f64 / SECOND as f64;
        window.screen().show_picture(None);
        let start = Instant::now();
        let place = &window.bar().place;
        place.emit_by_name::<bool>("change-value", &[&gtk::ScrollType::Jump, &seconds]);
        let came = until(|| window.screen().is_filled(), LONGEST);
        waits.push(start.elapsed().as_millis());
        let said = window.message().title();
        assert!(came && said.is_none(), "at {}: {said:?}", clock(there));
        shoot(window, &format!("jump-{number}.png"));
    }
    waits.sort_unstable();
    let [middle, most, longest] = [50, 95, 100].map(|part| waits[(waits.len() - 1) * part / 100]);
    println!("{count} jumps: a picture after {middle} ms, 95 of 100 within {most} ms, the longest {longest} ms");
}

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let word = |at: usize| words.get(at).map(|word| word.parse().expect("a number"));
    gtk::init().expect("a screen");
    let window = opened(Path::new(words.first().expect("the name of a film")));
    let start = Instant::now();
    let is_there = until(|| window.screen().is_filled(), LONGEST);
    assert!(is_there, "no picture: {:?}", window.message().title());
    println!("the first picture after {} ms", start.elapsed().as_millis());
    match word(2) {
        Some(count) => jump(&window, count),
        None => watch(&window, Duration::from_secs(word(1).unwrap_or(60))),
    }
    window.close();
}

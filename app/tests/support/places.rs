// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a person stopped in a film.

use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};

use beonux_video::film::{Time, SECOND};
use beonux_video_app::keys::Deed;
use beonux_video_app::window::places::{mark, read};

use crate::stage::{film, made, memory, place, playing, setup, until, Stage};

const MINUTE: Time = 60 * SECOND;

/// The long film, which has stood at this place and was put away.
fn stopped_at(there: Time) -> Stage {
    let window = playing("long.mp4");
    jump(&window, there);
    window.open(&film("silent-av1.webm"));
    window
}

/// Go to a place, after the window has found out which film it is.
fn jump(window: &Stage, there: Time) {
    until("the film is recognized", || window.is_recognized());
    window.act(Deed::Begin);
    window.act(Deed::Jump((there / SECOND) as i32));
    until("the place", || place(window) >= there);
}

/// It goes on, also under another name. The list says neither name nor folder.
pub fn goes_on() {
    let window = stopped_at(3 * MINUTE);
    let list = memory().join("places");
    let text = fs::read_to_string(&list).unwrap();
    let numbers = text
        .trim()
        .split(' ')
        .map(|word| u64::from_str_radix(word, 16));
    assert_eq!(numbers.filter(Result::is_ok).count(), 3, "{text}");
    let rights = |path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
    assert_eq!((rights(&list), rights(&memory())), (0o600, 0o700));
    let other = memory().join("another name.mp4");
    fs::copy(film("long.mp4"), &other).unwrap();
    window.open(&other);
    until("it goes on", || place(&window) >= 3 * MINUTE);
    until("a picture", || window.screen().is_filled());
    window.act(Deed::Jump(70));
    let kept = || read(&list).unwrap().place(mark(&other).unwrap());
    until("the minute is written down", || kept() >= Some(4 * MINUTE));
    drop(window);
    fs::remove_dir_all(memory()).unwrap();
}

/// A film that is closed before anybody knows how long it is keeps its place.
pub fn too_early() {
    drop(stopped_at(3 * MINUTE));
    let mut silent = setup("en_GB.UTF-8");
    // It sleeps for as many seconds as its two numbers say.
    silent.decoder = "/bin/sleep".into();
    let window = made(silent, (1165, 720));
    window.open(&film("long.mp4"));
    until("the film is recognized", || window.is_recognized());
    drop(window);
    let kept = read(&memory().join("places"))
        .unwrap()
        .place(mark(&film("long.mp4")).unwrap());
    assert!(kept >= Some(3 * MINUTE), "{kept:?}");
    fs::remove_dir_all(memory()).unwrap();
}

/// A film on a stick that was pulled out cannot be read, and a folder has nothing to read.
pub fn unmarked() {
    assert!(mark(&film("long.mp4")).is_ok());
    for path in ["/nowhere/film.mp4", env!("CARGO_MANIFEST_DIR")] {
        assert!(mark(path.as_ref()).is_err(), "{path}");
    }
}

/// Behind the last minutes there is nothing to go on with.
pub fn over() {
    drop(stopped_at(3 * MINUTE));
    let window = stopped_at(10 * MINUTE - 5 * SECOND);
    assert_eq!(read(&memory().join("places")).unwrap().marks().count(), 0);
    window.open(&film("long.mp4"));
    until("the film is recognized", || window.is_recognized());
    until("a picture", || window.screen().is_filled());
    assert!(place(&window) < MINUTE);
    drop(window);
    fs::remove_dir_all(memory()).unwrap();
}

/// The film plays all the same when the disk refuses the list.
pub fn unwritten() {
    // There is no list, and no folder can be made for one.
    symlink("/nowhere/beonux", memory()).unwrap();
    let window = stopped_at(3 * MINUTE);
    until("the next film", || window.screen().is_filled());
    fs::remove_file(memory()).unwrap();
    fs::create_dir_all(memory().join("places.next")).unwrap();
    drop(window);
    drop(stopped_at(3 * MINUTE));
    assert!(!memory().join("places").exists());
    fs::remove_dir_all(memory()).unwrap();
}

/// The computer went off while the list was written: half of a new one lies beside the old one.
pub fn half_written() {
    drop(stopped_at(3 * MINUTE));
    let (list, next) = (memory().join("places"), memory().join("places.next"));
    let whole = fs::read(&list).unwrap();
    fs::write(&next, &whole[..whole.len() / 2]).unwrap();
    let window = playing("long.mp4");
    until("it goes on with the old list", || {
        place(&window) >= 3 * MINUTE
    });
    until("the film is recognized", || window.is_recognized());
    window.act(Deed::Jump(70));
    let kept = || read(&list).unwrap().place(mark(&film("long.mp4")).unwrap());
    until("the new place is written", || kept() >= Some(4 * MINUTE));
    drop(window);
    assert!(!next.exists(), "nothing is left of the half");
    fs::remove_dir_all(memory()).unwrap();
}

/// A list that is there and cannot be read stays as it is. One new place is not worth all others.
pub fn unread() {
    drop(stopped_at(3 * MINUTE));
    let list = memory().join("places");
    let before = fs::read(&list).unwrap();
    let lock = |rights| fs::set_permissions(&list, fs::Permissions::from_mode(rights)).unwrap();
    lock(0o200);
    let window = stopped_at(6 * MINUTE);
    until("the next film", || window.screen().is_filled());
    drop(window);
    lock(0o600);
    assert_eq!(fs::read(&list).unwrap(), before);
    fs::remove_dir_all(memory()).unwrap();
}

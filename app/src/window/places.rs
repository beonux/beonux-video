// SPDX-License-Identifier: MIT OR Apache-2.0
//! Goes on with a film where a person stopped.

use std::fs::{self, File};
use std::io;
use std::os::unix::fs::{DirBuilderExt, FileExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use beonux_video::film::{Time, SECOND};
use beonux_video::places::PART;
use beonux_video::{Mark, Places};
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gio, glib};

use super::Window;

/// A place is written down once in so much of a film, in case the computer goes off.
pub(super) const STEP: Time = 60 * SECOND;

/// The mark of this film.
///
/// # Errors
///
/// When the file cannot be read.
pub fn mark(path: &Path) -> io::Result<Mark> {
    let opened = File::open(path);
    let opened = opened.and_then(|film| film.metadata().map(|about| (film, about.len())));
    opened.and_then(|(film, size)| {
        let part = size.min(PART as u64);
        let mut parts = [vec![0; part as usize], vec![0; part as usize]];
        let mut from = [0, size - part].into_iter().zip(&mut parts);
        let read = from.try_for_each(|(from, part)| film.read_exact_at(part, from));
        read.map(|()| Mark::new(size, &parts[0], &parts[1]))
    })
}

/// The list in this file. Without one it is empty.
///
/// # Errors
///
/// When there is a list and it cannot be read.
pub fn read(file: &Path) -> io::Result<Places> {
    let text = fs::read(file).or_else(|error| match error.kind() {
        io::ErrorKind::NotFound => Ok(Vec::new()),
        _ => Err(error),
    });
    text.map(|text| Places::read(&String::from_utf8_lossy(&text)))
}

/// Write the list, which nobody but the person can read. It is there whole or not at all.
fn write(file: &Path, places: &Places) -> io::Result<()> {
    let folder = file.parent().unwrap_or(file);
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true).mode(0o700).create(folder)?;
    let next = file.with_extension("next");
    // One that was left behind may have other rights.
    fs::remove_file(&next).or_else(|error| match error.kind() {
        io::ErrorKind::NotFound => Ok(()),
        _ => Err(error),
    })?;
    let mut options = File::options();
    let new = options.write(true).create_new(true).mode(0o600);
    let text = places.to_text();
    let opened = new.open(&next);
    let written = opened.and_then(|new| {
        // On the disk before it takes the place of the old one, in case the computer goes off.
        new.write_all_at(text.as_bytes(), 0)
            .and_then(|()| new.sync_all())
    });
    written.and_then(|()| fs::rename(next, file))
}

impl Window {
    pub(super) fn list(&self) -> PathBuf {
        self.parts().setup.memory.join("places")
    }

    /// Find out which film this is, away from the window, as the disk may be slow.
    pub(super) fn recognize(&self, path: &Path) {
        let (path, list) = (path.to_owned(), self.list());
        let known = gio::spawn_blocking(move || {
            let mark = mark(&path).ok();
            // Without its list a film begins at the beginning, and is known all the same.
            mark.map(|mark| (mark, read(&list).unwrap_or_default().place(mark)))
        });
        let (window, film) = (self.downgrade(), self.imp().film.get());
        glib::spawn_future_local(async move {
            let known = known.await.ok().flatten();
            let window = window.upgrade();
            let window = window.filter(|window| window.imp().film.get() == film);
            let found = window.zip(known).into_iter();
            found.for_each(|(window, (mark, place))| {
                window.imp().mark.set(Some(mark));
                window.imp().stopped.set(place);
                window.go_on();
            });
        });
    }

    /// Whether it is known which film this is, for a program that tests it.
    pub fn is_recognized(&self) -> bool {
        self.imp().mark.get().is_some()
    }

    /// Go to where a person stopped, as soon as the film is known. Somebody who has gone
    /// further by then stays there.
    pub(super) fn go_on(&self) {
        let is_ready = self.ask(|player, now| {
            player
                .is_known()
                .then(|| player.playing().place(now) < STEP)
        });
        let Some(is_near_the_beginning) = is_ready.flatten() else {
            return;
        };
        let place = self.imp().stopped.take();
        let place = place.filter(|_| is_near_the_beginning);
        place.into_iter().for_each(|place| {
            self.imp().noted.set(place);
            self.change(|player, now| player.jump_to(place, now));
        });
    }

    /// Write down where the film is, when it is this far from the last place that was written.
    /// A film that nobody knows yet has not moved, so its old place stays.
    pub(super) fn remember(&self, step: Time) {
        let film = self.ask(|player, now| {
            let playing = player.playing();
            let place = playing.place(now);
            // A film that does not say its length is over with its last picture.
            let end = playing.is_over(now).then_some(place);
            let film = (place, playing.film().length.or(end));
            player.is_known().then_some(film)
        });
        let film = film.flatten();
        let film = film.filter(|(place, _)| place.abs_diff(self.imp().noted.get()) >= step);
        let known = self.imp().mark.get().zip(film).into_iter();
        known.for_each(|(mark, (place, length))| {
            self.imp().noted.set(place);
            let places = read(&self.list()).map(|mut places| {
                places.note(mark, place, length);
                places
            });
            // One new place is not worth all others: a list that cannot be read stays.
            self.tell(places.and_then(|places| write(&self.list(), &places)));
        });
    }

    /// Write an empty list.
    pub(super) fn forget_places(&self) {
        self.tell(write(&self.list(), &Places::default()));
    }

    /// A film plays all the same when the disk refuses the list.
    fn tell(&self, written: io::Result<()>) {
        let list = self.list();
        written.unwrap_or_else(|error| eprintln!("beonux-video: {}: {error}", list.display()));
    }
}

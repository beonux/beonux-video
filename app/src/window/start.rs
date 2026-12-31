// SPDX-License-Identifier: MIT OR Apache-2.0
//! The start page in the window. It is there until a film was opened.

use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gio, glib};

use super::places::read;
use super::Window;
use crate::start::find::{find, Found};
use crate::start::{Chooser, Start};
use crate::texts;
use crate::top::Top;

/// A disk that needs longer lets the window ask for a film meanwhile.
const QUICK: Duration = Duration::from_secs(1);

impl Window {
    /// Look for films, away from the window, as the disk may be slow. Nothing is said until it
    /// is known what there is, or for a second.
    pub(super) fn welcome(&self) {
        if self.was_used() {
            return;
        }
        self.message().all.set_opacity(0.0);
        let (folder, list) = (self.parts().setup.films.clone(), self.list());
        let found = gio::spawn_blocking(move || find(&folder, &read(&list).unwrap_or_default()));
        let window = self.downgrade();
        glib::spawn_future_local(async move {
            let found = found.await.unwrap_or_default();
            window.upgrade().inspect(|window| window.show_start(found));
        });
        let window = self.downgrade();
        glib::timeout_add_local_once(QUICK, move || {
            let window = window.upgrade();
            window.inspect(|window| window.message().all.set_opacity(1.0));
        });
    }

    /// Whether a person has opened something here, also when it did not play.
    fn was_used(&self) -> bool {
        !self.imp().path.borrow().as_os_str().is_empty()
    }

    fn show_start(&self, found: Found) {
        let parts = self.parts();
        parts.message.all.set_opacity(1.0);
        let was_used = self.was_used();
        parts
            .lines
            .forget
            .set_visible(found.has_places && !was_used);
        if found.is_empty() || was_used {
            return;
        }
        parts.message.say(None, &parts.language);
        let window = self.downgrade();
        let choose: Chooser = Rc::new(move |path: &Path| {
            // The page goes away with the button that was pressed, so not before it is done.
            let (window, path) = (window.clone(), path.to_owned());
            glib::idle_add_local_once(move || {
                window.upgrade().inspect(|window| window.open(&path));
            });
        });
        let decoder = parts.setup.decoder.clone();
        parts.start.show(found, decoder, &choose);
        parts.top.show_page(&parts.start.title().0);
        self.make_room();
    }

    /// Hears when the window gets another size. Nothing of it is seen.
    pub(super) fn ruler(&self) -> gtk::DrawingArea {
        let ruler = gtk::DrawingArea::builder().can_target(false).build();
        let window = self.downgrade();
        ruler.connect_resize(move |_, _, _| {
            let window = window.clone();
            // Not while GTK gives everything its size.
            glib::idle_add_local_once(move || {
                window.upgrade().inspect(Self::make_room);
            });
        });
        ruler
    }

    fn make_room(&self) {
        let (parts, width) = (self.parts(), self.width());
        parts.top.make_room(width);
        parts.bar.make_room(width);
        if parts.start.all.is_visible() {
            let has_room = Top::has_room(parts.start.title().1, width);
            parts.top.show_title(has_room);
            parts.start.show_title(!has_room);
        }
    }

    /// The page goes away, and the line of the menu with it, which would take a film away.
    pub(super) fn leave_start(&self) {
        let parts = self.parts();
        parts.message.all.set_opacity(1.0);
        parts.start.clear();
        parts.lines.forget.set_visible(false);
    }

    /// Forget where a person stopped in every film.
    pub(super) fn forget(&self) {
        self.top().menu.close();
        self.forget_places();
        self.parts().start.clear();
        self.say(Some(texts::EMPTY));
        self.welcome();
    }

    /// The start page, for a program that tests it.
    pub fn start_page(&self) -> &Start {
        &self.parts().start
    }
}

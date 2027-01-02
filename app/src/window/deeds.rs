// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person can do with a film, and the controls that come and go with it.

use std::time::{Duration, Instant};

use beonux_video::film::Time;
use beonux_video::Speed;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, gio, glib};

use super::{Window, PATIENCE};
use crate::keys::Deed;
use crate::list::limit;
use crate::player::Player;
use crate::screen::window_size;
use crate::small::shape;

/// A desktop needs no longer to carry a window to another screen.
const CARRY: Duration = Duration::from_millis(500);

impl Window {
    /// Take the shape of the film, so that nothing black is beside it. A desktop with tiles
    /// may give the window another size. Then the film lies in the middle.
    pub(super) fn fit(&self) {
        // A window that has not come yet asks again when it does.
        let (width, height) = self.imp().room.get().unwrap_or((1280, 720));
        let room = (width as f32, height as f32);
        let scale = self.imp().scale.get().max(1.0);
        let film = self.screen().size();
        let (width, height) = if self.is_small() {
            shape(film)
        } else {
            window_size(film, room, scale)
        };
        self.set_default_size(width, height);
        self.imp().taken.set((width, height));
    }

    /// A list never goes over the edge of the screen, where nobody could reach its end.
    pub(super) fn limit(&self, opener: &gtk::MenuButton) {
        let (_, height) = self.imp().room.get().unwrap_or((0, 0));
        limit(opener, height);
        self.top().menu.limit(height);
    }

    /// Come to the screen in the shape of the film: a desktop with tiles keeps the size that a
    /// window comes with. One that has something to say, or no film for too long, comes as well.
    pub fn appear(&self) {
        self.imp().is_awaited.set(true);
        self.come_if_ready();
        let window = self.downgrade();
        glib::timeout_add_local_once(PATIENCE, move || {
            window.upgrade().inspect(Self::come);
        });
    }

    pub(super) fn come_if_ready(&self) {
        let is_known = self.screen().size().0 > 0.0;
        if self.is_visible() || is_known || self.message().title().is_some() {
            self.come();
        }
    }

    fn come(&self) {
        if self.imp().is_awaited.take() {
            self.present();
        }
    }

    /// The desktop chooses the screen when the window comes, and says then how much room there is.
    pub(super) fn ask_for_room(&self) {
        let surface = self.surface().and_downcast::<gdk::Toplevel>();
        let surface = surface.expect("a window");
        // The desktop says how large its points are after it has chosen the screen.
        let window = self.downgrade();
        surface.connect_scale_notify(move |surface| {
            let window = window.upgrade();
            window.inspect(|window| window.take_scale(surface.scale()));
        });
        let window = self.downgrade();
        surface.connect_compute_size(move |_, size| {
            let window = window.upgrade();
            window.inspect(|window| {
                let wanted = window.take_room(size.bounds());
                wanted.inspect(|&(width, height)| size.set_size(width, height));
                window.settle();
            });
        });
    }

    /// So many pixels of the screen are a point now. A size that a person has chosen stays.
    pub fn take_scale(&self, scale: f64) {
        self.imp().scale.set(scale);
        let is_own = self.default_size() == self.imp().taken.get();
        if is_own && self.screen().size().0 > 0.0 {
            self.fit();
            // Some desktops say this before they say how much room there is. Nobody has chosen
            // this size.
            self.imp().before.set(self.default_size());
        }
    }

    /// A desktop that carries the window to another screen cuts it to the room there, and says so
    /// after the room. So for a moment the shape of the film has the last word.
    fn settle(&self) {
        if self.is_carried() {
            let window = self.downgrade();
            glib::idle_add_local_once(move || {
                window.upgrade().inspect(Self::fit);
            });
        }
    }

    /// The full screen may have been left on another screen than the one where it began.
    pub(super) fn leave_full(&self) {
        let room = self.imp().room.get().filter(|_| !self.is_fullscreen());
        let room = room.filter(|room| !self.is_chosen(*room));
        self.imp().carried.set(room.map(|_| Instant::now()));
        self.settle();
    }

    /// There is so much room. When the window has just come with its film, or was carried to
    /// another screen, this is its new size.
    pub fn take_room(&self, room: (i32, i32)) -> Option<(i32, i32)> {
        let before = self.imp().room.replace(Some(room));
        let is_known = self.screen().size().0 > 0.0;
        let is_wanted = before.is_none() || before != Some(room) && !self.is_chosen(room);
        if is_known && is_wanted {
            self.fit();
            self.imp().carried.set(before.map(|_| Instant::now()));
        }
        self.imp().before.set(self.default_size());
        // On the full screen the size is for later.
        let is_free = !self.is_fullscreen() && !self.is_maximized();
        (is_known && is_wanted && is_free).then(|| self.default_size())
    }

    fn is_carried(&self) -> bool {
        let carried = self.imp().carried.get();
        carried.is_some_and(|carried| carried.elapsed() < CARRY)
    }

    /// Whether a person has chosen the size of the window, and it fits into this room.
    fn is_chosen(&self, room: (i32, i32)) -> bool {
        let before = self.imp().before.get();
        let fits = before.0 <= room.0 && before.1 <= room.1;
        before != self.imp().taken.get() && fits && !self.is_carried()
    }

    /// Whether the window asks the computer to stay awake.
    pub fn is_keeping_awake(&self) -> bool {
        self.imp().awake.get().is_some()
    }

    /// The computer does not go to sleep while a film plays.
    pub(super) fn stay_awake(&self) {
        let is_wanted = self.ask(|player, _| player.is_wanted()).unwrap_or(false);
        let app = self.application().expect("a window of a program");
        let awake = &self.imp().awake;
        // GTK asks the desktop itself for a window that is on the screen. Before that it would
        // ask a portal, and there nobody hears which app it is.
        match (awake.get(), is_wanted && self.is_mapped()) {
            (None, true) => {
                // An idle computer dims its screen first and sleeps later, so this is enough.
                let flags = gtk::ApplicationInhibitFlags::IDLE;
                let reason = self.parts().language.say("A film plays");
                awake.set(Some(app.inhibit(Some(self), flags, Some(&reason))));
            }
            (Some(cookie), false) => {
                self.let_sleep(cookie);
                awake.set(None);
            }
            _ => (),
        }
    }

    /// Give this hold of the desktop back. 0 says that it had none to give.
    pub fn let_sleep(&self, hold: u32) {
        let app = self.application().filter(|_| hold > 0);
        app.inspect(|app| app.uninhibit(hold));
    }

    /// Do what a person asks for with a key.
    pub fn act(&self, deed: Deed) {
        match deed {
            Deed::Full => {
                self.set_small(false);
                self.set_fullscreened(!self.is_fullscreen());
            }
            Deed::Small => self.set_small(!self.is_small()),
            Deed::Leave => {
                self.set_small(false);
                self.set_fullscreened(false);
            }
            Deed::Open => self.choose(),
            Deed::Close => self.close(),
            Deed::Quit => self.quit(),
            Deed::Guide => {
                crate::about::guide(self, &self.parts().language);
            }
            _ => self.change(|player, now| obey(player, deed, now)),
        }
        // A person sees what it did, and then the controls go away.
        self.wake();
    }

    /// Close every window. Each of them keeps the place in its film.
    fn quit(&self) {
        let app = self.application().expect("a window of a program");
        app.windows().iter().for_each(gtk::Window::close);
    }

    /// Let a person choose a film.
    fn choose(&self) {
        let say = |text| self.parts().language.say(text);
        let films = gtk::FileFilter::new();
        films.set_name(Some(&say("Films")));
        films.add_mime_type("video/*");
        let all = gtk::FileFilter::new();
        all.set_name(Some(&say("All files")));
        all.add_pattern("*");
        let filters = gio::ListStore::new::<gtk::FileFilter>();
        filters.append(&films);
        filters.append(&all);
        let dialog = gtk::FileDialog::builder()
            .title(say("Open a film"))
            .filters(&filters)
            .build();
        let window = self.downgrade();
        dialog.open(Some(self), gio::Cancellable::NONE, move |chosen| {
            // Nothing is chosen when a person closes the dialog.
            let path = chosen.ok().and_then(|file| file.path());
            let window = window.upgrade().zip(path);
            window.inspect(|(window, path)| window.open(path));
        });
    }

    /// Show the controls, and hide them again when nobody does anything.
    pub fn wake(&self) {
        self.reveal(true);
        let moves = self.imp().moves.get().wrapping_add(1);
        self.imp().moves.set(moves);
        let window = self.downgrade();
        glib::timeout_add_local_once(self.parts().setup.calm, move || {
            let window = window.upgrade();
            window.inspect(|window| window.rest(moves));
        });
    }

    /// Nobody did anything since this move, so the controls go away.
    fn rest(&self, moves: u32) {
        let is_wanted = self.ask(|player, _| player.is_wanted()).unwrap_or(false);
        let is_used = self.is_open() || self.is_pointed_at();
        if moves == self.imp().moves.get() && is_wanted && !is_used {
            self.reveal(false);
        }
    }

    /// Show the controls or hide them. Without a film there is no bar, and the menu stays.
    pub(super) fn reveal(&self, wanted: bool) {
        let is_there = self.imp().player.borrow().is_some();
        let can_play = self.ask(|player, _| player.can_play()).unwrap_or(false);
        let parts = self.parts();
        let is_shown = [
            (&parts.above, wanted || !is_there),
            (&parts.bottom, wanted && can_play),
            (&parts.foot, wanted && can_play),
        ];
        for (part, is_shown) in is_shown {
            // What nobody sees must not catch a finger or the keys.
            part.set_can_target(is_shown);
            part.set_reveal_child(is_shown);
        }
        let is_hidden = !wanted && is_there;
        self.set_cursor_from_name(is_hidden.then_some("none"));
        if wanted {
            self.show_bar();
        }
        self.show_words();
    }

    /// The film was pressed: once shows the controls, and with a finger hides them again. Twice
    /// goes to the full screen and back.
    pub fn tap(&self, count: i32, is_touch: bool) {
        if count == 2 {
            self.act(Deed::Full);
        } else if is_touch && self.is_revealed() {
            self.reveal(false);
        } else {
            self.wake();
        }
    }
}

/// Do to the film what a person asks for. The rest is for the window.
fn obey(player: &mut Player, deed: Deed, now: Time) {
    match deed {
        Deed::Jump(seconds) => player.jump_by(seconds, now),
        Deed::Begin => player.jump_to(0, now),
        Deed::Louder(by) => {
            let volume = i32::from(player.playing().volume()) + by;
            player.set_volume(volume.clamp(0, 100) as u8);
        }
        Deed::Mute => player.set_muted(!player.playing().is_muted()),
        Deed::Faster(is_faster) => {
            let speed = beside(player.playing().speed(), is_faster);
            player.set_speed(speed, now);
        }
        _ => toggle(player, now),
    }
}

pub(super) fn toggle(player: &mut Player, now: Time) {
    if player.is_wanted() {
        player.pause(now);
    } else {
        player.play(now);
    }
}

/// The next speed in this direction, or the same at the end of the list.
fn beside(speed: Speed, is_faster: bool) -> Speed {
    let mut all = Speed::ALL.into_iter();
    if is_faster {
        all.find(|other| *other > speed).unwrap_or(speed)
    } else {
        all.rfind(|other| *other < speed).unwrap_or(speed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speeds_go_from_one_to_the_next() {
        assert_eq!(beside(Speed::Normal, true), Speed::Quick);
        assert_eq!(beside(Speed::Normal, false), Speed::Slow);
        assert_eq!(beside(Speed::Double, true), Speed::Double);
        assert_eq!(beside(Speed::Half, false), Speed::Half);
    }
}

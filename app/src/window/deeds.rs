// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a person can do with a film, and the controls that come and go with it.

use beonux_video::film::Time;
use beonux_video::Speed;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, gio, glib};

use super::{Window, PATIENCE};
use crate::keys::Deed;
use crate::player::Player;
use crate::screen::window_size;

impl Window {
    /// Take the shape of the film, so that nothing black is beside it. A desktop with tiles
    /// may give the window another size. Then the film lies in the middle.
    pub(super) fn fit(&self) {
        let (width, height) = window_size(self.parts().screen.size(), self.room());
        self.set_default_size(width, height);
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

    /// The size of the screen that the window is on, or of the smallest one as long as the
    /// desktop has not told which it is.
    fn room(&self) -> (f32, f32) {
        let display = WidgetExt::display(self);
        let here = self.surface();
        let here = here.and_then(|surface| display.monitor_at_surface(&surface));
        let all = display.monitors();
        let all = all.iter::<gdk::Monitor>().flatten();
        let sizes = here.map_or_else(|| all.collect(), |here| vec![here]);
        let sizes = sizes.iter().map(|monitor| monitor.geometry());
        let smallest = sizes.min_by_key(|size| size.width() * size.height());
        // A desktop without any screen: a small one is as good as any.
        smallest.map_or((1280.0, 720.0), |size| {
            (size.width() as f32, size.height() as f32)
        })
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
                // 0 says that this desktop has no such hold to give.
                let held = (cookie > 0).then_some(cookie);
                held.inspect(|cookie| app.uninhibit(*cookie));
                awake.set(None);
            }
            _ => (),
        }
    }

    /// Do what a person asks for with a key.
    pub fn act(&self, deed: Deed) {
        match deed {
            Deed::Full => self.set_fullscreened(!self.is_fullscreen()),
            Deed::Leave => self.set_fullscreened(false),
            Deed::Open => self.choose(),
            Deed::Close => self.close(),
            _ => self.change(|player, now| obey(player, deed, now)),
        }
        // A person sees what it did, and then the controls go away.
        self.wake();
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
        let is_used = self.bar().is_open() || self.is_pointed_at();
        if moves == self.imp().moves.get() && is_wanted && !is_used {
            self.reveal(false);
        }
    }

    /// Show the controls or hide them. Without a film there are none.
    pub(super) fn reveal(&self, wanted: bool) {
        let is_there = self.imp().player.borrow().is_some();
        let can_play = self.ask(|player, _| player.can_play()).unwrap_or(false);
        let parts = self.parts();
        for (part, has_sense) in [(&parts.top, is_there), (&parts.bottom, can_play)] {
            // What nobody sees must not catch a finger or the keys.
            part.set_can_target(wanted && has_sense);
            part.set_reveal_child(wanted && has_sense);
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

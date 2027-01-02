// SPDX-License-Identifier: GPL-3.0-or-later
//! Every way in which a person reaches the film: buttons, knobs, keys, a pointer, a finger and
//! files that are dropped.

use beonux_video::film::{Time, SECOND};
use beonux_video::Speed;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, glib};

use super::Window;
use crate::keys::{deed, moves, Deed, Focus};
use crate::player::Player;

impl Window {
    pub(super) fn listen(&self) {
        self.listen_to_buttons();
        self.listen_to_knobs();
        self.listen_to_keys();
        self.listen_to_the_pointer();
        self.listen_to_files();
        // A list that was open has held the controls. Now their time begins.
        let menu = &self.top().menu;
        for opener in self.bar().openers().into_iter().chain([&menu.opener]) {
            let window = self.downgrade();
            opener.connect_active_notify(move |_| {
                window.upgrade().inspect(Self::wake);
            });
            let window = self.downgrade();
            opener.set_create_popup_func(move |opener| {
                window.upgrade().inspect(|window| window.limit(opener));
            });
        }
        self.connect_fullscreened_notify(|window| {
            window.leave_full();
            window.top().show_full(window.is_fullscreen());
            window.wake();
        });
    }

    /// Show the window on the app itself.
    fn show_about(&self) {
        crate::about::open(self, &self.parts().language);
    }

    fn listen_to_buttons(&self) {
        let window = self.downgrade();
        self.lines().forget.connect_clicked(move |_| {
            window.upgrade().inspect(Self::forget);
        });
        let window = self.downgrade();
        self.lines().about.connect_clicked(move |_| {
            window.upgrade().inspect(Self::show_about);
        });
        let lines = self.lines();
        let bar = self.bar();
        let buttons = [
            (&lines.guide, Deed::Guide),
            (&lines.quit, Deed::Quit),
            (&bar.play, Deed::Toggle),
            (&bar.back, Deed::Jump(-10)),
            (&bar.forward, Deed::Jump(10)),
            (&bar.mute, Deed::Mute),
            (&self.top().full, Deed::Full),
            (&self.top().small, Deed::Small),
            (&self.small().back, Deed::Jump(-10)),
            (&self.small().play, Deed::Toggle),
            (&self.small().on, Deed::Jump(10)),
            (&self.message().open, Deed::Open),
            (&self.start_page().open, Deed::Open),
            (&self.lines().open, Deed::Open),
        ];
        for (button, deed) in buttons {
            let window = self.downgrade();
            button.connect_clicked(move |_| {
                let window = window.upgrade();
                window.inspect(|window| window.act(deed));
            });
        }
        for (button, speed) in bar.speeds.iter().zip(Speed::ALL) {
            let window = self.downgrade();
            button.connect_clicked(move |_| {
                let window = window.upgrade();
                window.inspect(|window| window.take_speed(speed));
            });
        }
    }

    fn take_speed(&self, speed: Speed) {
        self.bar().speed.popdown();
        self.change(|player, now| player.set_speed(speed, now));
    }

    fn listen_to_knobs(&self) {
        let bar = self.bar();
        self.listen_to_knob(&bar.place, |player, seconds, now| {
            player.jump_to((seconds.max(0.0) * SECOND as f64) as Time, now);
        });
        self.listen_to_knob(&bar.volume, |player, volume, _| {
            player.set_volume(volume.clamp(0.0, 100.0) as u8);
        });
    }

    fn listen_to_knob(&self, knob: &gtk::Scale, deed: fn(&mut Player, f64, Time)) {
        let window = self.downgrade();
        knob.connect_change_value(move |_, _, value| {
            let window = window.upgrade();
            window.inspect(|window| {
                window.change(|player, now| deed(player, value, now));
                window.wake();
            });
            glib::Propagation::Stop
        });
    }

    fn listen_to_keys(&self) {
        let keys = gtk::EventControllerKey::new();
        // Before the controls, as GTK moves between them with the arrows.
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        let window = self.downgrade();
        keys.connect_key_pressed(move |_, key, _, held| {
            let window = window.upgrade();
            window.map_or(glib::Propagation::Proceed, |window| window.press(key, held))
        });
        self.add_controller(keys);
    }

    fn focus_kind(&self) -> Focus {
        match GtkWindowExt::focus(self) {
            Some(widget) if widget.is::<gtk::Scale>() => Focus::Knob,
            Some(widget) if widget.is::<gtk::Button>() => Focus::Button,
            _ => Focus::Film,
        }
    }

    /// A key was pressed. The controls come back for it.
    pub fn press(&self, key: gdk::Key, held: gdk::ModifierType) -> glib::Propagation {
        self.wake();
        // On the start page the arrows go from one film to the next.
        let is_for_gtk = self.start_page().all.is_visible() && moves(key).is_some();
        if is_for_gtk || self.is_open() {
            return glib::Propagation::Proceed;
        }
        let deed = deed(key, held, self.focus_kind());
        deed.inspect(|&deed| self.act(deed));
        deed.map_or(glib::Propagation::Proceed, |_| glib::Propagation::Stop)
    }

    fn listen_to_the_pointer(&self) {
        let motion = gtk::EventControllerMotion::new();
        let window = self.downgrade();
        motion.connect_motion(move |_, x, y| {
            let window = window.upgrade();
            window.inspect(|window| window.follow_pointer((x, y)));
        });
        let window = self.downgrade();
        motion.connect_leave(move |_| {
            window.upgrade().inspect(Self::forget_pointer);
        });
        self.add_controller(motion);
        self.listen_to_presses(self.screen());
        // The film goes on behind the dark edge above.
        self.listen_to_presses(&self.top().all);
    }

    fn listen_to_presses(&self, part: &impl IsA<gtk::Widget>) {
        let press = gtk::GestureClick::new();
        let window = self.downgrade();
        press.connect_released(move |press, count, _, _| {
            let device = press.current_event_device();
            let source = device.as_ref().map(DeviceExt::source);
            let is_touch = source == Some(gdk::InputSource::Touchscreen);
            let window = window.upgrade();
            window.inspect(|window| window.tap(count, is_touch));
        });
        part.add_controller(press);
    }

    /// Whether the menu or a list of the bar is open.
    pub(super) fn is_open(&self) -> bool {
        self.bar().is_open() || self.top().menu.is_open()
    }

    /// GTK tells of a pointer that rests as well, whenever something below it changes.
    pub fn follow_pointer(&self, place: (f64, f64)) {
        self.imp().is_inside.set(true);
        if self.imp().pointer.replace(place) != place {
            self.wake();
        }
    }

    /// The pointer has left the window.
    pub fn forget_pointer(&self) {
        self.imp().is_inside.set(false);
        if self.is_revealed() {
            self.wake();
        }
    }

    /// Whether the pointer rests on something to press. GTK's own answer stays yes after a finger.
    pub(super) fn is_pointed_at(&self) -> bool {
        let (x, y) = self.imp().pointer.get();
        let place = gtk::graphene::Point::new(x as f32, y as f32);
        let bar: &gtk::Widget = if self.is_small() {
            self.small().buttons.upcast_ref()
        } else {
            self.bar().all.upcast_ref()
        };
        let parts = self.top().parts().into_iter().chain([bar]);
        let mut parts = parts.filter_map(|part| part.compute_bounds(self));
        self.imp().is_inside.get() && parts.any(|part| part.contains_point(&place))
    }

    fn listen_to_files(&self) {
        let drop = gtk::DropTarget::new(gdk::FileList::static_type(), gdk::DragAction::COPY);
        let window = self.downgrade();
        drop.connect_drop(move |_, value, _, _| {
            let files = value.get::<gdk::FileList>().map(|list| list.files());
            let first = files.ok().and_then(|files| files.into_iter().next());
            let path = first.and_then(|file| file.path());
            let window = window.upgrade();
            window
                .zip(path)
                .map(|(window, path)| window.open(&path))
                .is_some()
        });
        self.add_controller(drop);
    }
}

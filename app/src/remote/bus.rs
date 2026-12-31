// SPDX-License-Identifier: MIT OR Apache-2.0
//! The way to a desktop of Linux.
//!
//! It speaks MPRIS 2.2 on the bus of the session: <https://specifications.freedesktop.org/mpris/latest/>.

use std::rc::Rc;

use gtk::gio::{self, prelude::*};
use gtk::glib::{self, Variant, VariantDict};

use super::facts::{short, Fact};
use super::order::{asked, changed};
use super::{Desk, Shared};

const PATH: &str = "/org/mpris/MediaPlayer2";
const PLAYER: &str = "org.mpris.MediaPlayer2.Player";
const FORM: &str = include_str!("mpris.xml");

/// The player as others find it on the bus.
pub(super) struct Bus {
    bus: gio::DBusConnection,
    objects: Vec<gio::RegistrationId>,
    name: Option<gio::OwnerId>,
}

impl Bus {
    pub(super) fn new(bus: &gio::DBusConnection, shared: &Rc<Shared>) -> Result<Self, glib::Error> {
        let name = format!("org.mpris.MediaPlayer2.{}", shared.about.entry);
        let form = gio::DBusNodeInfo::for_xml(&form(shared.about.has_lists));
        let mut desk = Self {
            bus: bus.clone(),
            objects: Vec::new(),
            name: None,
        };
        // What is there when one fails goes with `desk`.
        form.and_then(|form| {
            form.interfaces().iter().try_for_each(|part| {
                let object = desk.register(part, shared);
                object.map(|object| desk.objects.push(object))
            })
        })?;
        let flags = gio::BusNameOwnerFlags::NONE;
        let owner = gio::bus_own_name_on_connection(bus, &name, flags, |_, _| (), |_, _| ());
        desk.name = Some(owner);
        Ok(desk)
    }

    fn register(
        &self,
        part: &gio::DBusInterfaceInfo,
        shared: &Rc<Shared>,
    ) -> Result<gio::RegistrationId, glib::Error> {
        let [calls, reads, writes] = [(); 3].map(|()| Rc::clone(shared));
        self.bus
            .register_object(PATH, part)
            .method_call(move |_, _, _, _, method, words, call| {
                call.return_value(None);
                let order = asked(method, &words, &calls.now.borrow(), calls.place());
                calls.ask(order);
            })
            .property(move |_, _, _, _, name| reads.fact(name))
            .set_property(move |_, _, _, _, name, value| writes.ask(changed(name, &value)))
            .build()
    }

    /// A bus that is gone has nobody who listens, so nothing is lost.
    fn say(&self, part: &str, name: &str, words: &Variant) {
        let said = self.bus.emit_signal(None, PATH, part, name, Some(words));
        said.unwrap_or_default();
    }
}

impl Desk for Bus {
    fn hear(&self, shared: &Shared, before: &[Fact], is_jump: bool) {
        let news = VariantDict::new(None);
        for (fact, old) in shared.facts().iter().zip(before) {
            (fact != old).then(|| news.insert_value(fact.0, &fact.1));
        }
        let news = news.end();
        if news.n_children() > 0 {
            let nothing = Vec::<String>::new().to_variant();
            let words = Variant::tuple_from_iter([PLAYER.to_variant(), news, nothing]);
            self.say(
                "org.freedesktop.DBus.Properties",
                "PropertiesChanged",
                &words,
            );
        }
        if is_jump {
            let place = short(shared.now.borrow().place);
            self.say(PLAYER, "Seeked", &(place,).to_variant());
        }
    }
}

/// What the desktop may ask. A player without lists has no order to change.
fn form(has_lists: bool) -> String {
    let is_wanted = |line: &&str| has_lists || !line.contains("Shuffle") && !line.contains("Loop");
    FORM.lines().filter(is_wanted).collect()
}

impl Drop for Bus {
    fn drop(&mut self) {
        self.name.take().into_iter().for_each(gio::bus_unown_name);
        for object in self.objects.drain(..) {
            self.bus.unregister_object(object).unwrap_or_default();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_player_without_lists_offers_no_order() {
        assert!(form(true).contains("LoopStatus") && form(true).contains("Shuffle"));
        assert!(!form(false).contains("LoopStatus") && !form(false).contains("Shuffle"));
        for has_lists in [true, false] {
            let form = gio::DBusNodeInfo::for_xml(&form(has_lists)).unwrap();
            assert_eq!(form.interfaces().len(), 2);
        }
    }
}

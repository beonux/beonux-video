// SPDX-License-Identifier: MIT OR Apache-2.0
//! The media keys and the lock screen reach a player through this.
//!
//! They speak MPRIS 2.2 on the bus of the session: <https://specifications.freedesktop.org/mpris/latest/>.
//! One [`Remote`] belongs to the whole program, as the bus knows programs and not windows. The
//! window that holds it is heard and told.

use std::cell::{Cell, RefCell};
use std::fmt;
use std::path::PathBuf;
use std::rc::Rc;

use beonux_video::film::{Time, SECOND};
use gtk::gio::{self, prelude::*};
use gtk::glib::{self, Variant, VariantDict};

mod facts;
mod order;

use order::{asked, changed};

const PATH: &str = "/org/mpris/MediaPlayer2";
const PLAYER: &str = "org.mpris.MediaPlayer2.Player";
const FORM: &str = include_str!("mpris.xml");
/// A place that is off by more than this was reached by a jump.
const NEAR: Time = SECOND;

/// What never changes about a player.
#[derive(Clone, Debug)]
pub struct About {
    /// The name that a person reads.
    pub name: String,
    /// The entry in the menu, without its ending.
    pub entry: &'static str,
    /// The kinds of files that it opens.
    pub kinds: Vec<String>,
    /// The slowest and the fastest that it plays.
    pub speeds: (f64, f64),
    /// Whether it plays lists, which have an order and an end.
    pub has_lists: bool,
}

/// The kinds of files that this entry of the menu names.
#[must_use]
pub fn kinds(entry: &str) -> Vec<String> {
    let mut lines = entry.lines();
    let kinds = lines.find_map(|line| line.strip_prefix("MimeType="));
    let kinds = kinds.unwrap_or_default().split_terminator(';');
    kinds.map(str::to_owned).collect()
}

/// Whether something is heard.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Status {
    /// Nothing is open.
    #[default]
    Stopped,
    /// It is held.
    Paused,
    /// It plays.
    Playing,
}

/// What happens at the end of the list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Again {
    /// The music ends.
    #[default]
    Never,
    /// This song plays again.
    One,
    /// The list plays again.
    All,
}

/// The film or the song.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Item {
    /// Another one has another number.
    pub number: u64,
    /// Where the file is.
    pub path: PathBuf,
    /// Its name.
    pub title: String,
    /// Who plays it.
    pub artist: Option<String>,
    /// The album it is from.
    pub album: Option<String>,
    /// How long it is, when that is known.
    pub length: Option<Time>,
    /// A file with its picture.
    pub picture: Option<PathBuf>,
}

/// What a player does now.
#[derive(Clone, Debug, PartialEq)]
pub struct Now {
    /// Whether something is heard.
    pub status: Status,
    /// What is open.
    pub item: Option<Item>,
    /// Where it is.
    pub place: Time,
    /// From 0 to 100.
    pub volume: u8,
    /// How fast it plays. 1 is as it was made.
    pub speed: f64,
    /// Whether the order is by chance, and what happens at its end. Nothing without a list.
    pub order: Option<(bool, Again)>,
}

impl Default for Now {
    fn default() -> Self {
        Self {
            status: Status::Stopped,
            item: None,
            place: 0,
            volume: 100,
            speed: 1.0,
            order: None,
        }
    }
}

/// What the desktop asks for.
#[derive(Clone, Debug, PartialEq)]
pub enum Order {
    /// Show the window.
    Raise,
    /// End.
    Quit,
    /// Go to the next song.
    Next,
    /// Go to the song before.
    Previous,
    /// Play.
    Play,
    /// Hold it.
    Pause,
    /// Play or hold it, the other of the two.
    Toggle,
    /// Stop. After that it plays from the start again.
    Stop,
    /// Go to this place.
    Jump(Time),
    /// Open this file and play it.
    Open(PathBuf),
    /// As loud as this, from 0 to 100.
    Volume(u8),
    /// As fast as this.
    Speed(f64),
    /// By chance or in order.
    Shuffle(bool),
    /// What happens at the end.
    Again(Again),
}

type Holder = Rc<dyn Fn(Order)>;

struct Shared {
    about: About,
    now: RefCell<Now>,
    /// When that was told, in millionths of a second.
    told: Cell<i64>,
    holder: RefCell<Option<Holder>>,
}

impl Shared {
    /// Where the film or the song is by now.
    fn place(&self) -> Time {
        let now = self.now.borrow();
        if now.status != Status::Playing {
            return now.place;
        }
        let since = u64::try_from(glib::monotonic_time() - self.told.get()).unwrap_or(0);
        let place = now.place + (since as f64 * 1_000.0 * now.speed) as Time;
        let length = now.item.as_ref().and_then(|item| item.length);
        length.map_or(place, |length| place.min(length))
    }

    /// The window is asked. False when there is nothing to ask for.
    fn ask(&self, order: Option<Order>) -> bool {
        let is_known = order.is_some();
        // It may let this go while it does what it is asked for.
        let holder = self.holder.borrow().clone();
        if let Some((holder, order)) = holder.zip(order) {
            holder(order);
        }
        is_known
    }
}

/// What the desktop holds in its hand.
pub struct Remote {
    bus: gio::DBusConnection,
    shared: Rc<Shared>,
    objects: Vec<gio::RegistrationId>,
    name: Option<gio::OwnerId>,
}

impl fmt::Debug for Remote {
    fn fmt(&self, form: &mut fmt::Formatter<'_>) -> fmt::Result {
        form.debug_struct("Remote").finish_non_exhaustive()
    }
}

/// One window's end of it. The window lets go when this is dropped.
pub struct Hold {
    remote: Rc<Remote>,
    holder: Holder,
}

impl fmt::Debug for Hold {
    fn fmt(&self, form: &mut fmt::Formatter<'_>) -> fmt::Result {
        form.debug_struct("Hold").finish_non_exhaustive()
    }
}

impl Remote {
    /// Tell the desktop that there is a player.
    ///
    /// # Errors
    ///
    /// When this program has one on this bus already.
    pub fn new(bus: &gio::DBusConnection, about: About) -> Result<Rc<Self>, glib::Error> {
        let name = format!("org.mpris.MediaPlayer2.{}", about.entry);
        let shared = Rc::new(Shared {
            about,
            now: RefCell::default(),
            told: Cell::new(0),
            holder: RefCell::default(),
        });
        let form = gio::DBusNodeInfo::for_xml(&form(shared.about.has_lists));
        let mut remote = Self {
            bus: bus.clone(),
            shared,
            objects: Vec::new(),
            name: None,
        };
        // What is there when one fails goes with `remote`.
        form.and_then(|form| {
            form.interfaces().iter().try_for_each(|part| {
                let object = remote.register(part);
                object.map(|object| remote.objects.push(object))
            })
        })?;
        let flags = gio::BusNameOwnerFlags::NONE;
        let owner = gio::bus_own_name_on_connection(bus, &name, flags, |_, _| (), |_, _| ());
        remote.name = Some(owner);
        Ok(Rc::new(remote))
    }

    fn register(&self, part: &gio::DBusInterfaceInfo) -> Result<gio::RegistrationId, glib::Error> {
        let [calls, reads, writes] = [(); 3].map(|()| Rc::clone(&self.shared));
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

    /// An end for a window. It is heard and told after [`Hold::take`].
    pub fn hold(self: &Rc<Self>, act: impl Fn(Order) + 'static) -> Hold {
        Hold {
            remote: Rc::clone(self),
            holder: Rc::new(act),
        }
    }

    fn tell(&self, now: Now) {
        let shared = &self.shared;
        let (expected, before) = (shared.place(), shared.facts());
        let is_same = shared.now.borrow().item == now.item;
        let place = now.place;
        shared.now.replace(now);
        shared.told.set(glib::monotonic_time());
        let news = VariantDict::new(None);
        for (fact, old) in shared.facts().into_iter().zip(before) {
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
        if is_same && place.abs_diff(expected) > NEAR {
            self.say(PLAYER, "Seeked", &(facts::short(place),).to_variant());
        }
    }
}

impl Hold {
    /// This window is heard and told from now on, and no other one.
    pub fn take(&self) {
        let shared = &self.remote.shared;
        shared.holder.replace(Some(Rc::clone(&self.holder)));
    }

    /// Whether this window is the one that is heard.
    #[must_use]
    pub fn is_heard(&self) -> bool {
        let holder = self.remote.shared.holder.borrow();
        let holder = holder.as_ref();
        holder.is_some_and(|holder| Rc::ptr_eq(holder, &self.holder))
    }

    /// Tell the desktop what goes on, as often as you like: it only hears what is new. A window
    /// that is not heard tells nothing.
    pub fn tell(&self, now: Now) {
        if self.is_heard() {
            self.remote.tell(now);
        }
    }
}

impl Drop for Hold {
    fn drop(&mut self) {
        if self.is_heard() {
            self.remote.tell(Now::default());
            self.remote.shared.holder.take();
        }
    }
}

/// What the desktop may ask. A player without lists has no order to change.
fn form(has_lists: bool) -> String {
    let is_wanted = |line: &&str| has_lists || !line.contains("Shuffle") && !line.contains("Loop");
    FORM.lines().filter(is_wanted).collect()
}

impl Drop for Remote {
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
    fn an_entry_names_the_kinds_of_files() {
        let entry = "[Desktop Entry]\nMimeType=video/mp4;video/webm;\n";
        assert_eq!(kinds(entry), ["video/mp4", "video/webm"]);
        assert_eq!(kinds("[Desktop Entry]").len(), 0);
    }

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

// SPDX-License-Identifier: MIT OR Apache-2.0
//! The media keys and the lock screen reach a player through this.
//!
//! Linux hears it on the bus of the session, and macOS through its Media Player framework. One
//! [`Remote`] belongs to the whole program, as both know programs and not windows. The window that
//! holds it is heard and told.

use std::cell::{Cell, RefCell};
use std::fmt;
use std::path::PathBuf;
use std::rc::Rc;

use beonux_video::film::{Time, SECOND};
use gtk::gio;
use gtk::glib;
#[cfg(not(target_os = "macos"))]
use gtk::prelude::*;

mod bus;
mod facts;
#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
pub use mac::follow_the_look;
mod order;

use bus::Bus;
use facts::Fact;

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

/// One way to a desktop.
trait Desk {
    /// Something has changed since `before`, or the place was reached by a jump.
    fn hear(&self, shared: &Shared, before: &[Fact], is_jump: bool);
}

/// What the desktop holds in its hand.
pub struct Remote {
    shared: Rc<Shared>,
    desk: Box<dyn Desk>,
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

impl Shared {
    fn new(about: About) -> Rc<Self> {
        Rc::new(Self {
            about,
            now: RefCell::default(),
            told: Cell::new(0),
            holder: RefCell::default(),
        })
    }
}

impl Remote {
    /// Tell the desktop of this program that there is a player. None where there is no desktop.
    #[cfg(not(target_os = "macos"))]
    #[must_use]
    pub fn find(app: &gtk::Application, about: About) -> Option<Rc<Self>> {
        let bus = app.dbus_connection();
        bus.and_then(|bus| Self::new(&bus, about).ok())
    }

    /// Tell macOS that there is a player. The program may have one.
    #[cfg(target_os = "macos")]
    #[must_use]
    pub fn find(_: &gtk::Application, about: About) -> Option<Rc<Self>> {
        let shared = Shared::new(about);
        let desk = Box::new(mac::Mac::new(&shared));
        Some(Rc::new(Self { shared, desk }))
    }

    /// Tell a desktop on this bus that there is a player.
    ///
    /// # Errors
    ///
    /// When this program has one on this bus already.
    pub fn new(bus: &gio::DBusConnection, about: About) -> Result<Rc<Self>, glib::Error> {
        let shared = Shared::new(about);
        let desk = Bus::new(bus, &shared);
        desk.map(|desk| {
            let desk = Box::new(desk);
            Rc::new(Self { shared, desk })
        })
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
        let is_jump = is_same && place.abs_diff(expected) > NEAR;
        self.desk.hear(shared, &before, is_jump);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_entry_names_the_kinds_of_files() {
        let entry = "[Desktop Entry]\nMimeType=video/mp4;video/webm;\n";
        assert_eq!(kinds(entry), ["video/mp4", "video/webm"]);
        assert_eq!(kinds("[Desktop Entry]").len(), 0);
    }
}

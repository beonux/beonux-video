// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the media keys, the control centre and the lock screen do to a film.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use beonux_video_app::keys::Deed;
use beonux_video_app::program::about;
use beonux_video_app::remote::{Again, Hold, Item, Now, Order, Remote, Status};
use gtk::glib::variant::ObjectPath;
use gtk::glib::{Variant, VariantDict};
use gtk::prelude::*;
use gtk::{gio, glib};

use crate::stage::{empty, film, for_a_while, is_wanted, place, playing, until};

const PATH: &str = "/org/mpris/MediaPlayer2";
const NAME: &str = "org.mpris.MediaPlayer2.org.beonux.Video";
const PLAYER: &str = "org.mpris.MediaPlayer2.Player";
const FACTS: &str = "org.freedesktop.DBus.Properties";

type Answer = Result<Variant, glib::Error>;

fn bus() -> gio::DBusConnection {
    gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE).expect("a bus")
}

/// Ask as the desktop does, over the bus.
fn ask(part: &str, method: &str, words: Option<&Variant>) -> Answer {
    let answer: Rc<RefCell<Option<Answer>>> = Rc::default();
    let told = Rc::clone(&answer);
    let flags = gio::DBusCallFlags::NONE;
    let done = move |said| {
        told.replace(Some(said));
    };
    let nobody = gio::Cancellable::NONE;
    bus().call(
        Some(NAME),
        PATH,
        part,
        method,
        words,
        None,
        flags,
        5_000,
        nobody,
        done,
    );
    until("an answer", || answer.borrow().is_some());
    answer.take().unwrap()
}

fn call(method: &str) {
    ask(PLAYER, method, None).unwrap();
}

fn fact(name: &str) -> Variant {
    let part = if ["Identity", "CanRaise", "SupportedMimeTypes"].contains(&name) {
        "org.mpris.MediaPlayer2"
    } else {
        PLAYER
    };
    let fact = ask(FACTS, "Get", Some(&(part, name).to_variant())).unwrap();
    fact.child_value(0).as_variant().unwrap()
}

fn status() -> String {
    fact("PlaybackStatus").get().unwrap()
}

fn set(name: &str, value: impl ToVariant) -> Answer {
    ask(
        FACTS,
        "Set",
        Some(&(PLAYER, name, value.to_variant()).to_variant()),
    )
}

fn tag<T: glib::variant::FromVariant>(name: &str) -> Option<T> {
    VariantDict::new(Some(&fact("Metadata")))
        .lookup(name)
        .unwrap()
}

fn remote() -> Rc<Remote> {
    let remote = Remote::new(&bus(), about("fr_FR.UTF-8")).unwrap();
    until("the name", || {
        let owner = (NAME,).to_variant();
        let bus_name = "org.freedesktop.DBus";
        let flags = gio::DBusCallFlags::NONE;
        let nobody = gio::Cancellable::NONE;
        let owned = bus().call_sync(
            Some(bus_name),
            "/",
            bus_name,
            "NameHasOwner",
            Some(&owner),
            None,
            flags,
            5_000,
            nobody,
        );
        owned.unwrap().get::<(bool,)>().unwrap().0
    });
    remote
}

pub fn keys() {
    let remote = remote();
    assert!(
        Remote::new(&bus(), about("C")).is_err(),
        "one for each program"
    );
    let window = empty("fr_FR.UTF-8", (1165, 720));
    window.hold(&remote);
    assert_eq!(fact("Identity").get::<String>().unwrap(), "Lecteur vidéo");
    assert_eq!(fact("SupportedMimeTypes").n_children(), 9);
    assert!(fact("CanRaise").get::<bool>().unwrap());
    assert_eq!(
        (status().as_str(), fact("CanPlay").get()),
        ("Stopped", Some(false))
    );
    call("Play");
    let address = gio::File::for_path(film("h264.mp4")).uri();
    ask(PLAYER, "OpenUri", Some(&(address.as_str(),).to_variant())).unwrap();
    until("it plays", || window.screen().is_filled());
    assert_eq!(status(), "Playing");
    assert_eq!(tag::<String>("xesam:title").unwrap(), "h264");
    assert_eq!(tag::<String>("xesam:url").unwrap(), address);
    assert!(tag::<i64>("mpris:length").unwrap() > 1_000_000);
    call("PlayPause");
    assert_eq!((status().as_str(), is_wanted(&window)), ("Paused", false));
    call("Play");
    assert!(is_wanted(&window));
    call("Pause");
    assert!(!is_wanted(&window));
    let id = tag::<ObjectPath>("mpris:trackid").unwrap();
    ask(PLAYER, "SetPosition", Some(&(id, 700_000_i64).to_variant())).unwrap();
    assert_eq!(
        (place(&window), fact("Position").get()),
        (700_000_000, Some(700_000_i64))
    );
    ask(PLAYER, "Seek", Some(&(-200_000_i64,).to_variant())).unwrap();
    assert_eq!(place(&window), 500_000_000);
    call("Next");
    set("Rate", 1.5).unwrap();
    assert_eq!(fact("Rate").get(), Some(1.5));
    set("Volume", 0.3).unwrap();
    assert_eq!(fact("Volume").get(), Some(0.3));
    window.act(Deed::Mute);
    assert_eq!(fact("Volume").get(), Some(0.0));
    assert!(set("Shuffle", true).is_err(), "a film has no order");
    call("Stop");
    assert_eq!((place(&window), is_wanted(&window)), (0, false));
    ask("org.mpris.MediaPlayer2", "Raise", None).unwrap();
    ask("org.mpris.MediaPlayer2", "Quit", None).unwrap();
    until("the window is closed", || !window.is_visible());
    assert_eq!(status(), "Stopped");
}

/// Two films at the same time: the keys go to the window that a person uses.
pub fn windows() {
    let remote = remote();
    let [first, second] = ["h264.mp4", "vp9.webm"].map(|name| {
        let window = playing(name);
        window.hold(&remote);
        window
    });
    assert_eq!(tag::<String>("xesam:title").unwrap(), "vp9");
    first.take_turn(true);
    assert_eq!(tag::<String>("xesam:title").unwrap(), "h264");
    // On some screens the second window is in use now, on others none is.
    second.notify("is-active");
    let used = if second.is_active() { "vp9" } else { "h264" };
    assert_eq!(tag::<String>("xesam:title").unwrap(), used);
    first.take_turn(true);
    second.take_turn(false);
    assert_eq!(tag::<String>("xesam:title").unwrap(), "h264");
    call("Pause");
    assert_eq!((is_wanted(&first), is_wanted(&second)), (false, true));
}

/// What this window was asked for.
fn hold(remote: &Rc<Remote>) -> (Hold, Rc<RefCell<Vec<Order>>>) {
    let heard: Rc<RefCell<Vec<Order>>> = Rc::default();
    let own = Rc::clone(&heard);
    let hold = remote.hold(move |order| own.borrow_mut().push(order));
    (hold, heard)
}

/// A film of two seconds that has begun just now.
fn some(number: u64) -> Now {
    let item = Item {
        number,
        artist: Some("Ida".into()),
        album: Some("Winter".into()),
        length: Some(2_000_000_000),
        picture: Some("/a cover.png".into()),
        ..Item::default()
    };
    Now {
        status: Status::Playing,
        item: Some(item),
        order: Some((true, Again::One)),
        ..Now::default()
    }
}

pub fn turns() {
    let remote = remote();
    let [(first, one), (second, two)] = [hold(&remote), hold(&remote)];
    call("Next");
    first.take();
    call("Next");
    second.take();
    call("Previous");
    assert_eq!(
        (one.take(), two.take()),
        (vec![Order::Next], vec![Order::Previous])
    );
    first.tell(some(1));
    assert_eq!(status(), "Stopped", "that window is not heard");
    second.tell(some(2));
    assert_eq!(status(), "Playing");
    assert_eq!(tag::<Vec<String>>("xesam:artist").unwrap(), ["Ida"]);
    assert_eq!(tag::<String>("xesam:album").unwrap(), "Winter");
    assert_eq!(
        tag::<String>("mpris:artUrl").unwrap(),
        "file:///a%20cover.png"
    );
    drop(first);
    assert_eq!(status(), "Playing");
    drop(second);
    assert_eq!(
        (status().as_str(), fact("Metadata").n_children()),
        ("Stopped", 0)
    );
    call("Next");
    assert!(format!("{remote:?} {:?}", hold(&remote).0).contains("Hold"));
}

pub fn news() {
    let remote = remote();
    let (hold, _) = hold(&remote);
    hold.take();
    let heard: Rc<RefCell<Vec<(String, Variant)>>> = Rc::default();
    let own = Rc::clone(&heard);
    let flags = gio::DBusSignalFlags::NONE;
    let listening = bus().subscribe_to_signal(
        Some(NAME),
        None,
        None,
        Some(PATH),
        None,
        flags,
        move |news| {
            own.borrow_mut()
                .push((news.signal_name.to_owned(), news.parameters.clone()));
        },
    );
    let quiet = || {
        for_a_while(Duration::from_millis(60));
        heard.take()
    };
    hold.tell(some(1));
    let told = quiet();
    assert_eq!(told.len(), 1);
    assert_eq!(told[0].0, "PropertiesChanged");
    // Playing, the tags and that it may play: but not the volume, which is as it was.
    let facts = VariantDict::new(Some(&told[0].1.child_value(1)));
    assert!(facts.contains("Metadata") && facts.contains("CanPlay") && !facts.contains("Volume"));
    hold.tell(Now {
        place: 60_000_000,
        ..some(1)
    });
    assert_eq!(quiet().len(), 0, "nothing has changed");
    hold.tell(Now {
        place: 1_900_000_000,
        ..some(1)
    });
    let told = quiet();
    assert_eq!((told.len(), told[0].0.as_str()), (1, "Seeked"));
    assert_eq!(told[0].1.child_value(0).get(), Some(1_900_000_i64));
    for_a_while(Duration::from_millis(100));
    assert_eq!(
        fact("Position").get(),
        Some(2_000_000_i64),
        "not behind the end"
    );
    hold.tell(some(2));
    let told = quiet();
    assert_eq!((told.len(), told[0].0.as_str()), (1, "PropertiesChanged"));
    drop(listening);
}

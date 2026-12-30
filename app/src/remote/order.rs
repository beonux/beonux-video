// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the words of the desktop mean for a player.

use std::path::PathBuf;

use beonux_video::film::Time;
use gtk::gio::{self, prelude::*};
use gtk::glib::variant::ObjectPath;
use gtk::glib::Variant;

use super::facts::{path, AGAIN};
use super::{Now, Order};

/// The orders without any more words.
const PLAIN: [(&str, Order); 8] = [
    ("Raise", Order::Raise),
    ("Quit", Order::Quit),
    ("Next", Order::Next),
    ("Previous", Order::Previous),
    ("Play", Order::Play),
    ("Pause", Order::Pause),
    ("PlayPause", Order::Toggle),
    ("Stop", Order::Stop),
];

/// The order behind this call. None when it means nothing now.
pub(super) fn asked(method: &str, words: &Variant, now: &Now, place: Time) -> Option<Order> {
    match method {
        "Seek" => words
            .get::<(i64,)>()
            .and_then(|(by,)| moved(by, now, place)),
        "SetPosition" => {
            let (id, place) = words.get::<(ObjectPath, i64)>()?;
            placed(id.as_str(), place, now)
        }
        "OpenUri" => words
            .get::<(String,)>()
            .and_then(|(address,)| file(&address))
            .map(Order::Open),
        _ => PLAIN
            .into_iter()
            .find(|(name, _)| *name == method)
            .map(|(_, order)| order),
    }
}

/// A jump by so many millionths of a second. Behind the end the next song begins.
fn moved(by: i64, now: &Now, place: Time) -> Option<Order> {
    let item = now.item.as_ref()?;
    let place = place.saturating_add_signed(by.saturating_mul(1_000));
    let is_behind = item.length.is_some_and(|length| place > length);
    Some(if is_behind {
        Order::Next
    } else {
        Order::Jump(place)
    })
}

/// A jump to a place in this item. One that is late, or outside, does not count.
fn placed(id: &str, place: i64, now: &Now) -> Option<Order> {
    let item = now.item.as_ref().filter(|item| path(item) == id)?;
    let place = Time::try_from(place).ok()?.saturating_mul(1_000);
    let is_inside = item.length.is_none_or(|length| place <= length);
    is_inside.then_some(Order::Jump(place))
}

/// The file behind this address. A player opens nothing from the internet.
fn file(address: &str) -> Option<PathBuf> {
    let file = gio::File::for_uri(address);
    file.has_uri_scheme("file").then(|| file.path())?
}

/// The order behind a fact that the desktop has set. None when it cannot be so.
pub(super) fn changed(name: &str, value: &Variant) -> Option<Order> {
    match name {
        "Volume" => value.get().map(as_loud_as),
        "Rate" => value.get().map(as_fast_as),
        "Shuffle" => value.get().map(Order::Shuffle),
        _ => {
            let wanted = value.str()?;
            let known = AGAIN.into_iter().find(|(_, name)| *name == wanted);
            known.map(|(again, _)| Order::Again(again))
        }
    }
}

fn as_loud_as(volume: f64) -> Order {
    Order::Volume((volume.clamp(0.0, 1.0) * 100.0).round() as u8)
}

/// By the rules nobody sets 0, and a player that hears it holds the song.
fn as_fast_as(speed: f64) -> Order {
    if speed == 0.0 {
        Order::Pause
    } else {
        Order::Speed(speed)
    }
}

#[cfg(test)]
mod tests {
    use super::super::Item;
    use super::*;

    fn now(length: Option<Time>) -> Now {
        let item = Item {
            number: 7,
            length,
            ..Item::default()
        };
        Now {
            item: Some(item),
            ..Now::default()
        }
    }

    #[test]
    fn a_jump_behind_the_end_goes_to_the_next_song() {
        let song = now(Some(10_000));
        assert_eq!(moved(3, &song, 5_000), Some(Order::Jump(8_000)));
        assert_eq!(moved(6, &song, 5_000), Some(Order::Next));
        assert_eq!(moved(-9, &song, 5_000), Some(Order::Jump(0)));
        assert_eq!(
            moved(i64::MAX, &now(None), 5_000),
            Some(Order::Jump(5_000 + i64::MAX as Time))
        );
        assert_eq!(moved(1, &Now::default(), 0), None);
    }

    #[test]
    fn a_late_or_wild_place_does_not_count() {
        let song = now(Some(10_000));
        assert_eq!(
            placed("/org/beonux/item/7", 10, &song),
            Some(Order::Jump(10_000))
        );
        assert_eq!(placed("/org/beonux/item/7", 11, &song), None);
        assert_eq!(placed("/org/beonux/item/7", -1, &song), None);
        assert_eq!(placed("/org/beonux/item/6", 1, &song), None);
        assert_eq!(placed("/org/beonux/item/7", 1, &Now::default()), None);
    }

    #[test]
    fn only_files_of_this_computer_are_opened() {
        assert_eq!(file("file:///a%20song.flac"), Some("/a song.flac".into()));
        assert_eq!(file("https://example.org/a.flac"), None);
        assert_eq!(file("a.flac"), None);
    }

    #[test]
    fn a_fact_that_is_set_becomes_an_order() {
        let changed = |name, value: Variant| changed(name, &value);
        assert_eq!(changed("Volume", 0.5.to_variant()), Some(Order::Volume(50)));
        assert_eq!(
            changed("Volume", 7.0.to_variant()),
            Some(Order::Volume(100))
        );
        assert_eq!(
            changed("Volume", f64::NAN.to_variant()),
            Some(Order::Volume(0))
        );
        assert_eq!(changed("Rate", 0.0.to_variant()), Some(Order::Pause));
        assert_eq!(changed("Rate", 2.0.to_variant()), Some(Order::Speed(2.0)));
        assert_eq!(
            changed("Shuffle", true.to_variant()),
            Some(Order::Shuffle(true))
        );
        assert_eq!(
            changed("LoopStatus", "Track".to_variant()),
            Some(Order::Again(super::super::Again::One))
        );
        assert_eq!(changed("LoopStatus", "Twice".to_variant()), None);
        assert_eq!(changed("LoopStatus", 1.to_variant()), None);
    }

    #[test]
    fn a_call_becomes_an_order() {
        let song = now(Some(10_000));
        let asked = |method, words: Variant| asked(method, &words, &song, 0);
        let id = ObjectPath::try_from("/org/beonux/item/7").unwrap();
        assert_eq!(asked("PlayPause", ().to_variant()), Some(Order::Toggle));
        assert_eq!(
            asked("Seek", (4_i64,).to_variant()),
            Some(Order::Jump(4_000))
        );
        assert_eq!(
            asked("SetPosition", (id, 2_i64).to_variant()),
            Some(Order::Jump(2_000))
        );
        assert_eq!(asked("SetPosition", ().to_variant()), None);
        assert_eq!(
            asked("OpenUri", ("file:///a",).to_variant()),
            Some(Order::Open("/a".into()))
        );
        assert_eq!(asked("Dance", ().to_variant()), None);
    }
}

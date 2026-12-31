// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the desktop reads about a player.

use beonux_video::film::Time;
use gtk::gio::{self, prelude::*};
use gtk::glib::variant::ObjectPath;
use gtk::glib::{Variant, VariantDict};

use super::{Again, Item, Now, Shared, Status};

pub(super) type Fact = (&'static str, Variant);

/// A time as the desktop counts it, in millionths of a second.
pub(super) fn short(time: Time) -> i64 {
    i64::try_from(time / 1_000).unwrap_or(i64::MAX)
}

/// The name of an item on the bus.
pub(super) fn path(item: &Item) -> String {
    format!("/org/beonux/item/{}", item.number)
}

impl Shared {
    /// What may change while the player runs. The place is not told, as it always changes.
    pub(super) fn facts(&self) -> Vec<Fact> {
        let now = self.now.borrow();
        let is_there = now.item.is_some();
        let (is_shuffled, again) = now.order.unwrap_or_default();
        let can_skip = is_there && now.order.is_some();
        vec![
            ("PlaybackStatus", status(&now).to_variant()),
            ("LoopStatus", called(again).to_variant()),
            ("Shuffle", is_shuffled.to_variant()),
            ("Rate", now.speed.to_variant()),
            ("Volume", (f64::from(now.volume) / 100.0).to_variant()),
            ("Metadata", tags(now.item.as_ref())),
            ("CanGoNext", can_skip.to_variant()),
            ("CanGoPrevious", can_skip.to_variant()),
            ("CanPlay", is_there.to_variant()),
            ("CanPause", is_there.to_variant()),
            ("CanSeek", is_there.to_variant()),
        ]
    }

    fn lasting_facts(&self) -> [Fact; 9] {
        let about = &self.about;
        [
            ("Identity", about.name.to_variant()),
            ("DesktopEntry", about.entry.to_variant()),
            ("SupportedMimeTypes", about.kinds.to_variant()),
            ("SupportedUriSchemes", ["file"].as_slice().to_variant()),
            ("HasTrackList", false.to_variant()),
            ("MinimumRate", about.speeds.0.to_variant()),
            ("MaximumRate", about.speeds.1.to_variant()),
            ("Position", short(self.place()).to_variant()),
            ("CanControl", true.to_variant()),
        ]
    }

    /// The fact with this name.
    pub(super) fn fact(&self, name: &str) -> Variant {
        let mut all = self.facts().into_iter().chain(self.lasting_facts());
        let fact = all.find(|(other, _)| *other == name);
        // The two that are left: it can come to the front, and it can end.
        fact.map_or_else(|| true.to_variant(), |(_, fact)| fact)
    }
}

fn status(now: &Now) -> &'static str {
    match now.status {
        Status::Stopped => "Stopped",
        Status::Paused => "Paused",
        Status::Playing => "Playing",
    }
}

pub(super) const AGAIN: [(Again, &str); 3] = [
    (Again::Never, "None"),
    (Again::One, "Track"),
    (Again::All, "Playlist"),
];

fn called(again: Again) -> &'static str {
    AGAIN[again as usize].1
}

fn tags(item: Option<&Item>) -> Variant {
    let tags = VariantDict::new(None);
    if let Some(item) = item {
        let id = ObjectPath::try_from(path(item)).expect("a path of letters and digits");
        tags.insert("mpris:trackid", id);
        tags.insert("xesam:title", item.title.as_str());
        tags.insert("xesam:url", address(&item.path));
        item.artist
            .iter()
            .for_each(|text| tags.insert("xesam:artist", vec![text.as_str()]));
        item.album
            .iter()
            .for_each(|text| tags.insert("xesam:album", text.as_str()));
        item.length
            .iter()
            .for_each(|&length| tags.insert("mpris:length", short(length)));
        item.picture
            .iter()
            .for_each(|file| tags.insert("mpris:artUrl", address(file)));
    }
    tags.end()
}

fn address(path: &std::path::Path) -> String {
    gio::File::for_path(path).uri().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_way_to_repeat_has_its_name() {
        for (again, name) in AGAIN {
            assert_eq!(called(again), name);
        }
    }

    #[test]
    fn a_time_without_end_stays_a_time() {
        assert_eq!(short(1_999), 1);
        assert_eq!(short(Time::MAX), (Time::MAX / 1_000) as i64);
    }
}

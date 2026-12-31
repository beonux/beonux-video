// SPDX-License-Identifier: MIT OR Apache-2.0
//! The way to macOS: the media keys, the buttons of headphones, the song in the control centre,
//! and whether the desktop is light or dark.
//!
//! This is the one file that calls the frameworks of macOS. Its calls are marked `unsafe`, as
//! the compiler cannot read the promises of a framework. Each one says why it holds.
#![allow(unsafe_code)]

use std::cell::RefCell;
use std::path::Path;
use std::ptr::NonNull;
use std::rc::{Rc, Weak};

use beonux_video::film::{Time, SECOND};
use block2::RcBlock;
use gtk::glib;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::AnyThread;
use objc2_app_kit::NSImage;
use objc2_foundation::{
    NSDictionary, NSDistributedNotificationCenter, NSNotification, NSNumber, NSString,
    NSUserDefaults,
};
use objc2_media_player::{
    MPChangePlaybackPositionCommandEvent, MPMediaItemArtwork, MPMediaItemPropertyAlbumTitle,
    MPMediaItemPropertyArtist, MPMediaItemPropertyArtwork, MPMediaItemPropertyPlaybackDuration,
    MPMediaItemPropertyTitle, MPNowPlayingInfoCenter, MPNowPlayingInfoPropertyElapsedPlaybackTime,
    MPNowPlayingInfoPropertyPlaybackRate, MPNowPlayingPlaybackState, MPRemoteCommand,
    MPRemoteCommandCenter, MPRemoteCommandEvent, MPRemoteCommandHandlerStatus,
};

use super::facts::Fact;
use super::{Desk, Item, Now, Order, Shared, Status};

/// Hears whether macOS is dark.
type Told = Rc<dyn Fn(bool)>;

thread_local! {
    /// The player that is asked. Only the thread of the windows has one.
    static ASKED: RefCell<Weak<Shared>> = const { RefCell::new(Weak::new()) };
    /// Who wants to know whether macOS is dark. They stay for the whole run.
    static LOOK: RefCell<Vec<Told>> = const { RefCell::new(Vec::new()) };
}

/// Tell whether macOS is dark, now and whenever that changes, as GTK does not say it.
pub fn follow_the_look(told: impl Fn(bool) + 'static) {
    told(is_dark());
    LOOK.with_borrow_mut(|look| look.push(Rc::new(told)));
    let changed = RcBlock::new(|_: NonNull<NSNotification>| {
        glib::idle_add_once(tell_the_look);
    });
    let name = NSString::from_str("AppleInterfaceThemeChangedNotification");
    let centre = NSDistributedNotificationCenter::defaultCenter();
    // SAFETY: the block holds nothing, so it may be called on any thread. The centre keeps it.
    unsafe {
        centre.addObserverForName_object_queue_usingBlock(Some(&name), None, None, &changed);
    }
}

/// macOS keeps this word only while it is dark.
fn is_dark() -> bool {
    let name = NSString::from_str("AppleInterfaceStyle");
    let word = NSUserDefaults::standardUserDefaults().stringForKey(&name);
    word.is_some_and(|word| word.to_string() == "Dark")
}

fn tell_the_look() {
    let look = LOOK.with_borrow(Vec::clone);
    look.iter().for_each(|told| told(is_dark()));
}

/// A key of macOS, and what holds our answer to it.
struct Key {
    command: Retained<MPRemoteCommand>,
    answer: Retained<AnyObject>,
    /// Whether it needs a list of songs.
    skips: bool,
}

/// The player as macOS shows it.
pub(super) struct Mac {
    centre: Retained<MPNowPlayingInfoCenter>,
    keys: Vec<Key>,
}

impl Mac {
    pub(super) fn new(shared: &Rc<Shared>) -> Self {
        ASKED.set(Rc::downgrade(shared));
        // SAFETY: both only give the one object of this program, which lives as long as it.
        let (centre, keys) = unsafe {
            (
                MPNowPlayingInfoCenter::defaultCenter(),
                MPRemoteCommandCenter::sharedCommandCenter(),
            )
        };
        // SAFETY: they only read which key is which.
        let jump = unsafe { keys.changePlaybackPositionCommand() };
        let plain = unsafe {
            [
                (keys.playCommand(), Order::Play),
                (keys.pauseCommand(), Order::Pause),
                (keys.togglePlayPauseCommand(), Order::Toggle),
                (keys.stopCommand(), Order::Stop),
                (keys.nextTrackCommand(), Order::Next),
                (keys.previousTrackCommand(), Order::Previous),
            ]
        };
        let mut keys = vec![key(Retained::into_super(jump), false, jumped)];
        keys.extend(plain.map(|(command, order)| {
            let skips = matches!(order, Order::Next | Order::Previous);
            key(command, skips, move |_| Some(order.clone()))
        }));
        let desk = Self { centre, keys };
        desk.show(&shared.now.borrow());
        desk
    }

    /// Show this, and take only the keys that do something now.
    fn show(&self, now: &Now) {
        let state = match now.status {
            Status::Stopped => MPNowPlayingPlaybackState::Stopped,
            Status::Paused => MPNowPlayingPlaybackState::Paused,
            Status::Playing => MPNowPlayingPlaybackState::Playing,
        };
        let words = now.item.as_ref().map(|item| words(item, now));
        // SAFETY: every word has the kind that the framework asks for under its name: see `words`.
        unsafe {
            self.centre.setNowPlayingInfo(words.as_deref());
            self.centre.setPlaybackState(state);
        }
        for key in &self.keys {
            let is_useful = now.item.is_some() && (!key.skips || now.order.is_some());
            // SAFETY: it sets a flag of a key that this struct holds.
            unsafe { key.command.setEnabled(is_useful) };
        }
    }
}

impl Desk for Mac {
    /// macOS counts on by itself from the place, so it only hears what it cannot know.
    fn hear(&self, shared: &Shared, before: &[Fact], is_jump: bool) {
        if is_jump || shared.facts() != before {
            self.show(&shared.now.borrow());
        }
    }
}

impl Drop for Mac {
    fn drop(&mut self) {
        self.show(&Now::default());
        for key in &self.keys {
            // SAFETY: the answer is the one that `addTargetWithHandler` gave for this very key.
            unsafe { key.command.removeTarget(Some(&key.answer)) };
        }
    }
}

/// Answer a key with the order that `meaning` reads out of its event.
fn key(
    command: Retained<MPRemoteCommand>,
    skips: bool,
    meaning: impl Fn(&MPRemoteCommandEvent) -> Option<Order> + Send + 'static,
) -> Key {
    let answer = RcBlock::new(move |event: NonNull<MPRemoteCommandEvent>| {
        // SAFETY: macOS hands over an event that lives until the answer.
        let order = meaning(unsafe { event.as_ref() });
        order.map_or(MPRemoteCommandHandlerStatus::CommandFailed, |order| {
            ask(order);
            MPRemoteCommandHandlerStatus::Success
        })
    });
    // SAFETY: the block holds nothing of a thread, so it may be called on any.
    let answer = unsafe { command.addTargetWithHandler(&answer) };
    Key {
        command,
        answer,
        skips,
    }
}

/// Ask the player on the thread of the windows, whichever thread macOS has called on.
fn ask(order: Order) {
    glib::idle_add_once(move || {
        let shared = ASKED.with_borrow(Weak::upgrade);
        shared.inspect(|shared| {
            let is_there = is_there(&order, &shared.now.borrow());
            shared.ask(is_there.then_some(order));
        });
    });
}

/// Whether the order means something now. A jump may come late, when a shorter song plays.
fn is_there(order: &Order, now: &Now) -> bool {
    now.item.as_ref().is_some_and(|item| match *order {
        Order::Jump(place) => item.length.is_none_or(|length| place <= length),
        _ => true,
    })
}

/// The place in this event.
fn jumped(event: &MPRemoteCommandEvent) -> Option<Order> {
    let event = event.downcast_ref::<MPChangePlaybackPositionCommandEvent>()?;
    // SAFETY: it only reads a number.
    Some(to_second(unsafe { event.positionTime() }))
}

/// macOS counts in seconds. What is no time becomes the start.
fn to_second(seconds: f64) -> Order {
    Order::Jump((seconds * SECOND as f64) as Time)
}

/// What macOS shows of a song or a film.
fn words(item: &Item, now: &Now) -> Retained<NSDictionary<NSString, AnyObject>> {
    let seconds = |time: Time| number(time as f64 / SECOND as f64);
    let speed = if now.status == Status::Playing {
        now.speed
    } else {
        0.0
    };
    let text = |text: &String| Retained::<AnyObject>::from(NSString::from_str(text));
    // SAFETY: the names are texts of the framework that never change.
    let all = unsafe {
        [
            (MPMediaItemPropertyTitle, Some(text(&item.title))),
            (MPMediaItemPropertyArtist, item.artist.as_ref().map(text)),
            (MPMediaItemPropertyAlbumTitle, item.album.as_ref().map(text)),
            (
                MPMediaItemPropertyPlaybackDuration,
                item.length.map(seconds),
            ),
            (
                MPNowPlayingInfoPropertyElapsedPlaybackTime,
                Some(seconds(now.place)),
            ),
            (MPNowPlayingInfoPropertyPlaybackRate, Some(number(speed))),
            (
                MPMediaItemPropertyArtwork,
                item.picture.as_deref().and_then(cover),
            ),
        ]
    };
    let known = all
        .into_iter()
        .filter_map(|(name, word)| Some(name).zip(word));
    let (names, words): (Vec<_>, Vec<_>) = known.unzip();
    NSDictionary::from_retained_objects(&names, &words)
}

/// The cover in this file, which the player has written itself. No picture of a stranger is read.
fn cover(file: &Path) -> Option<Retained<AnyObject>> {
    let name = NSString::from_str(file.to_str()?);
    let picture = NSImage::initWithContentsOfFile(NSImage::alloc(), &name)?;
    let size = picture.size();
    let give = RcBlock::new(move |_| NonNull::from(&*picture));
    let art = MPMediaItemArtwork::alloc();
    // SAFETY: the block holds the picture, so what it points at lives as long as the block.
    let art = unsafe { MPMediaItemArtwork::initWithBoundsSize_requestHandler(art, size, &give) };
    Some(art.into())
}

fn number(value: f64) -> Retained<AnyObject> {
    NSNumber::new_f64(value).into()
}

#[cfg(test)]
mod tests {
    use super::super::About;
    use super::*;
    use gtk::prelude::TextureExt;

    fn song() -> Now {
        Now {
            status: Status::Playing,
            item: Some(Item {
                number: 1,
                title: "Prélude".into(),
                artist: Some("Claude Debussy".into()),
                length: Some(200 * SECOND),
                ..Item::default()
            }),
            place: 61 * SECOND + SECOND / 2,
            order: Some((false, super::super::Again::Never)),
            ..Now::default()
        }
    }

    /// The word that macOS has under this name.
    fn shown(desk: &Mac, name: &NSString) -> Option<Retained<AnyObject>> {
        // SAFETY: it only reads what `show` has set.
        let words = unsafe { desk.centre.nowPlayingInfo() };
        words.and_then(|words| words.objectForKey(name))
    }

    fn said(desk: &Mac, name: &NSString) -> Option<String> {
        let word = shown(desk, name)?;
        word.downcast_ref::<NSString>().map(ToString::to_string)
    }

    fn counted(desk: &Mac, name: &NSString) -> Option<f64> {
        let word = shown(desk, name)?;
        word.downcast_ref::<NSNumber>().map(NSNumber::as_f64)
    }

    fn is_on(desk: &Mac) -> bool {
        // SAFETY: it only reads a flag.
        let mut flags = desk
            .keys
            .iter()
            .map(|key| unsafe { key.command.isEnabled() });
        flags.all(|is_on| is_on)
    }

    fn shows_the_song(desk: &Mac) {
        // SAFETY: the names are texts that never change, and the state is only read.
        unsafe {
            let title = said(desk, MPMediaItemPropertyTitle);
            assert_eq!(title.as_deref(), Some("Prélude"));
            let artist = said(desk, MPMediaItemPropertyArtist);
            assert_eq!(artist.as_deref(), Some("Claude Debussy"));
            assert_eq!(said(desk, MPMediaItemPropertyAlbumTitle), None);
            let length = counted(desk, MPMediaItemPropertyPlaybackDuration);
            assert_eq!(length, Some(200.0));
            let place = counted(desk, MPNowPlayingInfoPropertyElapsedPlaybackTime);
            assert_eq!(place, Some(61.5));
            let state = desk.centre.playbackState();
            assert_eq!(state, MPNowPlayingPlaybackState::Playing);
        }
    }

    /// A key comes on a thread of its own, and a jump behind the end comes too late.
    fn hears_its_keys(shared: &Shared) -> Rc<RefCell<Vec<Order>>> {
        let heard = Rc::new(RefCell::new(Vec::new()));
        let own = Rc::clone(&heard);
        let holder = move |order| own.borrow_mut().push(order);
        shared.holder.replace(Some(Rc::new(holder)));
        let places = [7, 201 * SECOND].map(Order::Jump);
        let pressed = || [Order::Next].into_iter().chain(places).for_each(ask);
        std::thread::spawn(pressed).join().unwrap();
        while glib::MainContext::default().iteration(false) {}
        assert_eq!(*heard.borrow(), [Order::Next, Order::Jump(7)]);
        heard
    }

    /// One test, as the program has one control centre and one main loop.
    #[test]
    fn macos_shows_the_song_and_its_keys_reach_the_player() {
        let shared = Shared::new(About {
            name: "Audio Player".into(),
            entry: "org.beonux.Music",
            kinds: Vec::new(),
            speeds: (1.0, 1.0),
            has_lists: true,
        });
        let desk = Mac::new(&shared);
        assert!(!is_on(&desk), "nothing is open");
        let before = shared.facts();
        shared.now.replace(song());
        desk.hear(&shared, &before, false);
        assert!(is_on(&desk));
        shows_the_song(&desk);
        let heard = hears_its_keys(&shared);

        let now = Now {
            order: None,
            status: Status::Paused,
            ..song()
        };
        desk.show(&now);
        assert!(!is_on(&desk), "without a list there is no next song");
        // SAFETY: the name is a text that never changes.
        let speed = counted(&desk, unsafe { MPNowPlayingInfoPropertyPlaybackRate });
        assert_eq!(speed, Some(0.0), "the time stands still");
        let centre = desk.centre.clone();
        drop(desk);
        // SAFETY: it only reads what is shown.
        assert_eq!(unsafe { centre.nowPlayingInfo() }, None);
        drop(shared);
        ask(Order::Play);
        while glib::MainContext::default().iteration(false) {}
        assert_eq!(heard.borrow().len(), 2, "the player has gone");
    }

    #[test]
    fn a_cover_reaches_the_control_centre_in_its_size() {
        // SAFETY: the name is a text that never changes, and the other calls only read.
        let of = |picture: std::path::PathBuf| unsafe {
            let item = Item {
                picture: Some(picture),
                ..Item::default()
            };
            let words = words(&item, &Now::default());
            let art = words.objectForKey(MPMediaItemPropertyArtwork)?;
            let art = art.downcast::<MPMediaItemArtwork>().unwrap();
            let size = art.bounds().size;
            let given = art.imageWithSize(size).map(|given| given.size());
            assert_eq!(given, Some(size), "the picture lives as long as its words");
            Some((size.width, size.height))
        };
        let folder = std::env::temp_dir().join(format!("beonux-cover-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join("cover.png");
        let points = glib::Bytes::from_owned(vec![200_u8; 8 * 4 * 3]);
        let form = gtk::gdk::MemoryFormat::R8g8b8;
        let picture = gtk::gdk::MemoryTexture::new(8, 4, form, &points, 24);
        picture.save_to_png(&file).unwrap();
        assert_eq!(of(file), Some((8.0, 4.0)));
        assert_eq!(of(folder.join("none.png")), None);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_change_between_light_and_dark_is_told() {
        let heard = Rc::new(RefCell::new(Vec::new()));
        let own = Rc::clone(&heard);
        follow_the_look(move |is_dark| own.borrow_mut().push(is_dark));
        assert_eq!(*heard.borrow(), [is_dark()], "it is told at once");
        tell_the_look();
        assert_eq!(*heard.borrow(), [is_dark(); 2]);
    }

    /// The events themselves come from macOS only: it lets nobody else make one.
    #[test]
    fn a_place_in_seconds_becomes_a_jump() {
        assert_eq!(to_second(1.5), Order::Jump(SECOND + SECOND / 2));
        for wild in [-1.0, f64::NAN, f64::NEG_INFINITY] {
            assert_eq!(to_second(wild), Order::Jump(0));
        }
    }
}

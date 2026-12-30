// SPDX-License-Identifier: MIT OR Apache-2.0
//! The controls below the film.

use std::cell::RefCell;
use std::rc::Rc;

use beonux_look::button;
use beonux_texts::Language;
use beonux_video::film::{Time, SECOND};
use beonux_video::words::clock;
use beonux_video::Speed;
use gtk::accessible::Property;
use gtk::prelude::*;
use gtk::{Align, Orientation};

use crate::texts;
use crate::tracks::Tracks;

/// What a person sees in the bar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State {
    /// The film plays, or would if it had its first picture.
    pub is_wanted: bool,
    /// Where the film is.
    pub place: Time,
    /// How long it is, if that is known.
    pub length: Option<Time>,
    /// From 0 to 100. 0 when it is muted.
    pub volume: u8,
    /// How fast it plays.
    pub speed: Speed,
    /// The film fills the screen.
    pub is_full: bool,
}

/// The bar with its controls.
#[derive(Debug)]
pub struct Bar {
    /// All of it.
    pub all: gtk::Box,
    /// Mutes the film.
    pub mute: gtk::Button,
    /// How loud it is, from 0 to 100.
    pub volume: gtk::Scale,
    /// Ten seconds back.
    pub back: gtk::Button,
    /// Play or pause.
    pub play: gtk::Button,
    /// Ten seconds on.
    pub forward: gtk::Button,
    /// The sounds and the subtitles.
    pub tracks: Tracks,
    /// Opens the list of speeds.
    pub speed: gtk::MenuButton,
    /// One button for each speed, as in [`Speed::ALL`].
    pub speeds: Vec<gtk::ToggleButton>,
    /// Full screen, or back to the window.
    pub full: gtk::Button,
    /// Where the film is, in seconds.
    pub place: gtk::Scale,
    now: gtk::Label,
    whole: gtk::Label,
    language: Rc<Language>,
    shown: RefCell<Option<State>>,
}

fn row(spacing: i32) -> gtk::Box {
    gtk::Box::new(Orientation::Horizontal, spacing)
}

/// A line with a knob, from 0 to `most`.
#[must_use]
pub fn scale(name: &str, most: f64, [step, page]: [f64; 2]) -> gtk::Scale {
    let scale = gtk::Scale::with_range(Orientation::Horizontal, 0.0, most, step);
    scale.set_increments(step, page);
    scale.set_draw_value(false);
    scale.update_property(&[Property::Label(name)]);
    scale
}

/// The symbol and the name of the button beside the volume.
#[must_use]
pub fn loudness(volume: u8) -> (&'static str, &'static str) {
    match volume {
        0 => ("audio-volume-muted-symbolic", "Sound on"),
        1..=33 => ("audio-volume-low-symbolic", "Mute"),
        34..=66 => ("audio-volume-medium-symbolic", "Mute"),
        _ => ("audio-volume-high-symbolic", "Mute"),
    }
}

/// The button that shows the speed, and the list behind it.
fn speeds(language: &Language) -> (gtk::MenuButton, Vec<gtk::ToggleButton>) {
    let list = gtk::Box::new(Orientation::Vertical, 0);
    let mut all: Vec<gtk::ToggleButton> = Vec::new();
    for speed in Speed::ALL {
        let button = gtk::ToggleButton::with_label(&texts::speed(speed, language));
        button.set_group(all.first());
        list.append(&button);
        all.push(button);
    }
    let popover = gtk::Popover::builder()
        .child(&list)
        .has_arrow(false)
        .position(gtk::PositionType::Top)
        .css_classes(["speeds"])
        .build();
    let opener = gtk::MenuButton::builder()
        .popover(&popover)
        .css_classes(["speed"])
        .valign(Align::Center)
        .build();
    (opener, all)
}

impl Bar {
    /// The bar with its names in this language.
    pub fn new(language: Rc<Language>) -> Self {
        let round = |symbol, name: String| button::round(symbol, &name);
        let play = round("media-playback-start-symbolic", language.say("Play"));
        play.add_css_class("large");
        // Not in the style alone: a rule of the desktop for all buttons would make it an egg.
        play.set_size_request(55, 55);
        let (speed, speeds) = speeds(&language);
        let label = || gtk::Label::builder().css_classes(["clock"]).build();
        let volume = scale(&language.say("Volume"), 100.0, [5.0, 10.0]);
        volume.set_size_request(89, -1);
        let bar = Self {
            all: gtk::Box::new(Orientation::Vertical, 0),
            mute: round("audio-volume-high-symbolic", language.say("Mute")),
            volume,
            back: round(
                "media-seek-backward-symbolic",
                language.say("Back 10 seconds"),
            ),
            play,
            forward: round(
                "media-seek-forward-symbolic",
                language.say("Forward 10 seconds"),
            ),
            tracks: Tracks::new(Rc::clone(&language)),
            speed,
            speeds,
            full: round("view-fullscreen-symbolic", language.say("Full screen")),
            place: scale(&language.say("Place in the film"), 1.0, [10.0, 60.0]),
            now: label(),
            whole: label(),
            language,
            shown: RefCell::new(None),
        };
        bar.arrange();
        bar
    }

    /// Put the controls into their places: the sound on the left, play in the middle.
    fn arrange(&self) {
        let sides: [&[&gtk::Widget]; 3] = [
            &[self.mute.upcast_ref(), self.volume.upcast_ref()],
            &[
                self.back.upcast_ref(),
                self.play.upcast_ref(),
                self.forward.upcast_ref(),
            ],
            &[
                self.tracks.opener.upcast_ref(),
                self.speed.upcast_ref(),
                self.full.upcast_ref(),
            ],
        ];
        let [left, middle, right] = sides.map(|widgets| {
            let side = row(3);
            widgets.iter().for_each(|&widget| side.append(widget));
            side
        });
        middle.set_spacing(8);
        let controls = gtk::CenterBox::new();
        controls.set_start_widget(Some(&left));
        controls.set_center_widget(Some(&middle));
        controls.set_end_widget(Some(&right));
        let places = row(5);
        places.append(&self.now);
        places.append(&self.place);
        places.append(&self.whole);
        self.place.set_hexpand(true);
        for class in ["floating", "bar"] {
            self.all.add_css_class(class);
        }
        self.all.append(&controls);
        self.all.append(&places);
    }

    /// Whether one of its lists is open.
    pub fn is_open(&self) -> bool {
        self.speed.is_active() || self.tracks.opener.is_active()
    }

    /// Show this. What is the same as before is left alone.
    pub fn show(&self, state: State) {
        let before = self.shown.replace(Some(state));
        self.show_buttons(&state, before.as_ref());
        self.show_choices(&state, before.as_ref());
        self.show_place(&state, before.as_ref());
    }

    fn show_buttons(&self, state: &State, before: Option<&State>) {
        if before.map(|state| state.is_wanted) != Some(state.is_wanted) {
            self.show_play(state.is_wanted);
        }
        if before.map(|state| state.is_full) != Some(state.is_full) {
            self.show_full(state.is_full);
        }
    }

    fn show_choices(&self, state: &State, before: Option<&State>) {
        if before.map(|state| state.volume) != Some(state.volume) {
            self.show_volume(state.volume);
        }
        if before.map(|state| state.speed) != Some(state.speed) {
            self.show_speed(state.speed);
        }
        if before.map(|state| state.length) != Some(state.length) {
            self.show_length(state.length);
        }
    }

    fn change(&self, button: &gtk::Button, symbol: &str, name: &str) {
        button::change(button, symbol, &self.language.say(name));
    }

    fn show_play(&self, is_wanted: bool) {
        let (symbol, name) = if is_wanted {
            ("media-playback-pause-symbolic", "Pause")
        } else {
            ("media-playback-start-symbolic", "Play")
        };
        self.change(&self.play, symbol, name);
    }

    fn show_full(&self, is_full: bool) {
        let (symbol, name) = if is_full {
            ("view-restore-symbolic", "Leave full screen")
        } else {
            ("view-fullscreen-symbolic", "Full screen")
        };
        self.change(&self.full, symbol, name);
    }

    fn show_volume(&self, volume: u8) {
        let (symbol, name) = loudness(volume);
        self.change(&self.mute, symbol, name);
        self.volume.set_value(volume.into());
    }

    fn show_speed(&self, speed: Speed) {
        let text = texts::speed(speed, &self.language);
        let name = self.language.say(&format!("Speed {text}"));
        self.speed.set_label(&text);
        self.speed.set_tooltip_text(Some(&name));
        self.speed.update_property(&[Property::Label(&name)]);
        let place = Speed::ALL.iter().position(|&one| one == speed);
        let button = place.and_then(|place| self.speeds.get(place));
        button.inspect(|button| button.set_active(true));
    }

    /// Without a length there is no place to jump to.
    fn show_length(&self, length: Option<Time>) {
        let seconds = length.unwrap_or(0) as f64 / SECOND as f64;
        self.place.set_range(0.0, seconds.max(1.0));
        self.place.set_sensitive(length.is_some());
        self.whole.set_label(&length.map(clock).unwrap_or_default());
    }

    /// The knob goes on when that can be seen, and the clock once a second.
    fn show_place(&self, state: &State, before: Option<&State>) {
        let step = state.length.unwrap_or(0) / 1_000;
        let seen = (self.place.value() * SECOND as f64) as Time;
        if state.place.abs_diff(seen) >= step {
            self.place.set_value(state.place as f64 / SECOND as f64);
        }
        let second = |state: &State| state.place / SECOND;
        if before.map(second) != Some(second(state)) {
            let text = clock(state.place);
            self.now.set_label(&text);
            self.place.update_property(&[Property::ValueText(&text)]);
        }
    }

    /// The time that is read now, and the length beside it.
    pub fn clocks(&self) -> [String; 2] {
        [&self.now, &self.whole].map(|label| label.label().into())
    }
}

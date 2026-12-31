// SPDX-License-Identifier: MIT OR Apache-2.0
//! The controls below the film.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use beonux_look::button;
use beonux_texts::Language;
use beonux_video::film::{Time, SECOND};
use beonux_video::words::clock;
use beonux_video::Speed;
use gtk::accessible::Property;
use gtk::prelude::*;
use gtk::Orientation;

use crate::list::opener;
use crate::texts;
use crate::tracks::Tracks;

/// What the bar needs beside its controls: the space around it, inside it, and its edge.
const EDGES: i32 = 2 * (13 + 8 + 1);
/// The symbols and the names of the two buttons beside play.
pub(crate) const BACK: (&str, &str) = ("media-seek-backward-symbolic", "Back 10 seconds");
pub(crate) const FORWARD: (&str, &str) = ("media-seek-forward-symbolic", "Forward 10 seconds");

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
}

/// The bar with its controls.
#[derive(Debug)]
pub struct Bar {
    /// All of it.
    pub all: gtk::Grid,
    /// The film, the time and what a person chooses.
    parts: [gtk::Box; 3],
    /// How wide the window is.
    room: Cell<i32>,
    /// Opens the two below.
    pub loud: gtk::MenuButton,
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
    /// Where the film is, in seconds.
    pub place: gtk::Scale,
    now: gtk::Label,
    whole: gtk::Label,
    language: Rc<Language>,
    shown: RefCell<Option<State>>,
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
    let opener = opener(&list, &["lines", "speeds"]);
    opener.add_css_class("speed");
    (opener, all)
}

/// The button that shows how loud the film is, and above it a line that stands upright.
fn loud(language: &Language, volume: &gtk::Scale, mute: &gtk::Button) -> gtk::MenuButton {
    volume.set_orientation(Orientation::Vertical);
    // Louder is up.
    volume.set_inverted(true);
    volume.set_size_request(-1, 144);
    let list = gtk::Box::new(Orientation::Vertical, 0);
    list.append(volume);
    list.append(mute);
    let popover = gtk::Popover::builder()
        .child(&list)
        .has_arrow(false)
        .position(gtk::PositionType::Top)
        .css_classes(["lines", "loud"])
        .build();
    let name = language.say("Volume");
    let opener = gtk::MenuButton::builder()
        .popover(&popover)
        .icon_name(loudness(100).0)
        .tooltip_text(&name)
        .css_classes(["opens"])
        .valign(gtk::Align::Center)
        .build();
    opener.update_property(&[Property::Label(&name)]);
    opener
}

impl Bar {
    /// The bar with its names in this language.
    pub fn new(language: Rc<Language>) -> Self {
        let round = |symbol, name: String| button::round(symbol, &name);
        let play = round("media-playback-start-symbolic", language.say("Play"));
        button::ground(&play, true);
        let (speed, speeds) = speeds(&language);
        let label = || gtk::Label::builder().css_classes(["clock"]).build();
        let volume = scale(&language.say("Volume"), 100.0, [5.0, 10.0]);
        let mute = round("audio-volume-high-symbolic", language.say("Mute"));
        let bar = Self {
            all: gtk::Grid::new(),
            parts: [(); 3].map(|()| gtk::Box::new(Orientation::Horizontal, 0)),
            room: Cell::new(i32::MAX),
            loud: loud(&language, &volume, &mute),
            mute,
            volume,
            back: round(BACK.0, language.say(BACK.1)),
            play,
            forward: round(FORWARD.0, language.say(FORWARD.1)),
            tracks: Tracks::new(Rc::clone(&language)),
            speed,
            speeds,
            place: scale(&language.say("Place in the film"), 1.0, [10.0, 60.0]),
            now: label(),
            whole: label(),
            language,
            shown: RefCell::new(None),
        };
        bar.arrange();
        bar
    }

    /// Put the controls into their places: the film on the left, the time in the middle, and
    /// what a person chooses on the right.
    fn arrange(&self) {
        let widgets: [[&gtk::Widget; 3]; 3] = [
            [
                self.back.upcast_ref(),
                self.play.upcast_ref(),
                self.forward.upcast_ref(),
            ],
            [
                self.now.upcast_ref(),
                self.place.upcast_ref(),
                self.whole.upcast_ref(),
            ],
            [
                self.tracks.opener.upcast_ref(),
                self.loud.upcast_ref(),
                self.speed.upcast_ref(),
            ],
        ];
        for (at, (part, widgets)) in self.parts.iter().zip(widgets).enumerate() {
            widgets.iter().for_each(|&widget| part.append(widget));
            self.all.attach(part, at as i32, 0, 1, 1);
        }
        self.parts[2].set_halign(gtk::Align::End);
        // So much of the line is needed to go to a place.
        self.place.set_size_request(89, -1);
        self.now.set_margin_start(8);
        self.whole.set_margin_end(8);
        self.place.set_hexpand(true);
        for class in ["floating", "bar", "row"] {
            self.all.add_css_class(class);
        }
    }

    /// In a window of this width.
    pub fn make_room(&self, width: i32) {
        self.room.set(width);
        self.fit();
    }

    /// Where one row has no room for all, the time stands above the buttons.
    pub fn fit(&self) {
        let need = |part: &gtk::Box| part.measure(Orientation::Horizontal, -1).0;
        let is_low = self.room.get() < self.parts.iter().map(need).sum::<i32>() + EDGES;
        let places = if is_low {
            [[0, 1, 1], [0, 0, 2], [1, 1, 1]]
        } else {
            [[0, 0, 1], [1, 0, 1], [2, 0, 1]]
        };
        let grid = self.all.layout_manager();
        for (part, [column, row, wide]) in self.parts.iter().zip(places) {
            let child = grid.as_ref().map(|grid| grid.layout_child(part));
            child
                .and_downcast::<gtk::GridLayoutChild>()
                .inspect(|child| {
                    child.set_column(column);
                    child.set_row(row);
                    child.set_column_span(wide);
                });
        }
        if is_low {
            self.all.add_css_class("two");
        } else {
            self.all.remove_css_class("two");
        }
    }

    /// The buttons that open something above the bar.
    #[must_use]
    pub fn openers(&self) -> [&gtk::MenuButton; 3] {
        [&self.tracks.opener, &self.loud, &self.speed]
    }

    /// Whether one of its lists is open.
    pub fn is_open(&self) -> bool {
        self.openers().iter().any(|opener| opener.is_active())
    }

    /// Show this. What is the same as before is left alone.
    pub fn show(&self, state: State) {
        let before = self.shown.replace(Some(state));
        if before.map(|state| state.is_wanted) != Some(state.is_wanted) {
            self.show_play(state.is_wanted);
        }
        self.show_choices(&state, before.as_ref());
        self.show_place(&state, before.as_ref());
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

    fn show_volume(&self, volume: u8) {
        let (symbol, name) = loudness(volume);
        self.change(&self.mute, symbol, name);
        self.loud.set_icon_name(symbol);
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
        self.fit();
    }

    /// Without a length there is no place to jump to.
    fn show_length(&self, length: Option<Time>) {
        let seconds = length.unwrap_or(0) as f64 / SECOND as f64;
        self.place.set_range(0.0, seconds.max(1.0));
        self.place.set_sensitive(length.is_some());
        self.whole.set_label(&length.map(clock).unwrap_or_default());
        self.fit();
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

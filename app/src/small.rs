// SPDX-License-Identifier: MIT OR Apache-2.0
//! The small player: only the picture, and controls over it that come when somebody wants them.
//! Both players use this part.

use std::cell::Cell;
use std::rc::Rc;

use beonux_look::button;
use beonux_texts::Language;
use beonux_video::film::Time;
use gtk::accessible::Property;
use gtk::prelude::*;
use gtk::{Align, Orientation};

/// The side of a square one.
pub const SIDE: i32 = 300;
/// The longer side of one with a film.
const LONG: f32 = 377.0;
/// The controls need so much room.
const LEAST: (i32, i32) = (187, 144);

/// The size of a small window with a picture of this shape. Without one it is a square.
#[must_use]
pub fn shape((width, height): (f32, f32)) -> (i32, i32) {
    let long = width.max(height);
    if long <= 0.0 {
        return (SIDE, SIDE);
    }
    let side = |side: f32| (side * LONG / long).round() as i32;
    (side(width).max(LEAST.0), side(height).max(LEAST.1))
}

/// What a person sees of the song or the film.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct State {
    is_playing: bool,
    /// The part that is over, from 0 to 1.
    part: f64,
}

/// The lower part of the picture with its controls.
#[derive(Debug)]
pub struct Small {
    /// All of it.
    pub all: gtk::Box,
    /// The three buttons.
    pub buttons: gtk::Box,
    /// To what was before.
    pub back: gtk::Button,
    /// Play or pause.
    pub play: gtk::Button,
    /// To what comes.
    pub on: gtk::Button,
    title: gtk::Label,
    owner: gtk::Label,
    line: gtk::ProgressBar,
    language: Rc<Language>,
    shown: Cell<Option<State>>,
}

fn line(class: &str) -> gtk::Label {
    gtk::Label::builder()
        .css_classes([class])
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .xalign(0.0)
        .visible(false)
        .build()
}

impl Small {
    /// With its names in this language. The symbol and the name of each button beside play are
    /// what the player calls them.
    #[must_use]
    pub fn new(language: Rc<Language>, [back, on]: [(&str, &str); 2]) -> Self {
        let round = |(symbol, name)| button::round(symbol, &language.say(name));
        let play = round(("media-playback-start-symbolic", "Play"));
        button::ground(&play, true);
        let small = Self {
            all: gtk::Box::new(Orientation::Vertical, 0),
            buttons: gtk::Box::builder()
                .spacing(13)
                .halign(Align::Center)
                .build(),
            back: round(back),
            play,
            on: round(on),
            title: line("title"),
            owner: line("quiet"),
            line: gtk::ProgressBar::new(),
            language,
            shown: Cell::default(),
        };
        // The large player has a line with a name and a knob. This one is only to look at.
        small
            .line
            .set_accessible_role(gtk::AccessibleRole::Presentation);
        for button in [&small.back, &small.play, &small.on] {
            small.buttons.append(button);
        }
        let parts: [&gtk::Widget; 4] = [
            small.title.upcast_ref(),
            small.owner.upcast_ref(),
            small.buttons.upcast_ref(),
            small.line.upcast_ref(),
        ];
        parts.into_iter().for_each(|part| small.all.append(part));
        small.all.add_css_class("small");
        small
    }

    /// The song has this title, and this person plays it. What is empty takes no room.
    pub fn show_names(&self, title: &str, owner: &str) {
        for (label, text) in [(&self.title, title), (&self.owner, owner)] {
            label.set_label(text);
            label.set_visible(!text.is_empty());
        }
    }

    /// Show whether it plays, and how much of it is over.
    pub fn show(&self, is_playing: bool, place: Time, length: Option<Time>) {
        // The line is so many pixels wide, so finer steps cannot be seen.
        let steps = f64::from(SIDE);
        let part = place as f64 / length.unwrap_or(0).max(1) as f64;
        let part = (part * steps).floor().min(steps) / steps;
        let part = if length.is_some() { part } else { 0.0 };
        let state = State { is_playing, part };
        let before = self.shown.replace(Some(state));
        if before.map(|state| state.is_playing) != Some(is_playing) {
            let (symbol, name) = if is_playing {
                ("media-playback-pause-symbolic", "Pause")
            } else {
                ("media-playback-start-symbolic", "Play")
            };
            button::change(&self.play, symbol, &self.language.say(name));
        }
        if before != Some(state) {
            self.line.set_fraction(part);
        }
    }

    /// How much of it is over, as it is seen here.
    #[must_use]
    pub fn part(&self) -> f64 {
        self.line.fraction()
    }

    /// The title that is read here.
    #[must_use]
    pub fn title(&self) -> String {
        self.title.label().into()
    }
}

/// The button that makes a player small.
#[must_use]
pub fn opener(language: &Language) -> gtk::Button {
    button::round("pip-in-symbolic", &language.say("Small player"))
}

/// Let that button lead to the small player, or back from it.
pub fn turn(opener: &gtk::Button, is_small: bool, language: &Language) {
    let (symbol, name) = if is_small {
        ("pip-out-symbolic", "Leave the small player")
    } else {
        ("pip-in-symbolic", "Small player")
    };
    let name = language.say(name);
    button::change(opener, symbol, &name);
    opener.update_property(&[Property::Label(&name)]);
}

#[cfg(test)]
mod tests {
    use beonux_look::colours::{Colours, DUSK, PORCELAIN};
    use beonux_video::tint::{contrast, Colour};
    use beonux_video::Set;

    use super::*;

    #[test]
    fn a_small_window_has_the_shape_of_its_film() {
        assert_eq!(shape((1920.0, 1080.0)), (377, 212));
        assert_eq!(shape((640.0, 480.0)), (377, 283));
        assert_eq!(shape((500.0, 500.0)), (377, 377));
        // The controls need their room, so something black is beside these.
        assert_eq!(shape((2390.0, 1000.0)), (377, 158));
        assert_eq!(shape((4000.0, 1000.0)), (377, 144));
        assert_eq!(shape((1080.0, 2400.0)), (187, 377));
        assert_eq!(shape((0.0, 0.0)), (300, 300), "nobody knows it yet");
    }

    fn read(text: &str) -> Colour {
        let part = |at| u8::from_str_radix(&text[at..at + 2], 16).unwrap();
        [part(1), part(3), part(5)]
    }

    /// The ground lets so little through that the text is AAA over any picture.
    #[test]
    fn the_names_can_be_read_over_any_picture() {
        let rule = crate::CONTROLS.split(".small {").nth(1).unwrap();
        let ground = rule.split("var(--bx-page) ").nth(1).unwrap();
        let ground: f64 = ground.split('%').next().unwrap().parse().unwrap();
        let ours = |theme: &Colours| [theme.page, theme.text, theme.quiet].map(read);
        let sets = Set::ALL.into_iter().filter_map(Set::tint);
        let sets = sets.map(|tint| [tint.page, tint.text, tint.quiet]);
        for [page, text, quiet] in sets.chain([ours(&DUSK), ours(&PORCELAIN)]) {
            for picture in [[0; 3], [255; 3]] {
                let mix = |at: usize| {
                    let (page, picture) = (f64::from(page[at]), f64::from(picture[at]));
                    ((page * ground + picture * (100.0 - ground)) / 100.0).round() as u8
                };
                let below = [mix(0), mix(1), mix(2)];
                let least = contrast(text, below).min(contrast(quiet, below));
                assert!(least >= 7.0, "{page:?} over {picture:?}: {least}");
            }
        }
    }
}

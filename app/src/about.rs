// SPDX-License-Identifier: GPL-3.0-or-later
//! The windows behind the last lines of the menu: the guide, and the one on Video Player itself.

use beonux_look::about::{self, About};
use beonux_texts::Language;
use gtk::prelude::*;

/// The manual, which is a part of the program.
const MANUAL: &str = include_str!("USER-MANUAL.md");

/// Open the user guide beside the window of the app.
pub fn guide(over: &impl IsA<gtk::Window>, language: &Language) -> gtk::Window {
    beonux_look::guide::open(over, &language.say("Video Player User Guide"), MANUAL)
}

/// Open it over the window of the app.
pub fn open(over: &impl IsA<gtk::Window>, language: &Language) -> gtk::Window {
    let say = |text: &str| language.say(text);
    let licence = [
        say("© 2026 Sebastien Rousseau and Beonux contributors"),
        say(concat!("Free software, ", env!("CARGO_PKG_LICENSE"))),
    ];
    about::open(
        over,
        &About {
            title: &say("About Video Player"),
            name: &say("Video Player"),
            version: &say(concat!("Version ", env!("CARGO_PKG_VERSION"))),
            sentence: &say("Watch a film from this computer"),
            licence: &licence.join("\n"),
            page: (&say("Website"), "https://beonux.com"),
            close: &say("Close"),
        },
    )
}

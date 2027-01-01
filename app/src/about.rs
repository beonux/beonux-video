// SPDX-License-Identifier: GPL-3.0-or-later
//! The window on Video Player itself, behind the last line of its menu.

use beonux_look::about::{self, About};
use beonux_texts::Language;
use gtk::prelude::*;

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

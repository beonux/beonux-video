// SPDX-License-Identifier: GPL-3.0-or-later
//! The windows behind the last lines of the menu: the guide, and the one on Video Player itself.

use beonux_look::about::{self, About};
use beonux_texts::Language;
use gtk::prelude::*;

/// The manual in both languages, which is a part of the program.
const MANUAL: &str = include_str!("USER-MANUAL.md");
const FRENCH: &str = include_str!("USER-MANUAL.fr.md");

/// The manual in the language of the person.
fn manual(language: &Language) -> &'static str {
    if language.is_other() {
        FRENCH
    } else {
        MANUAL
    }
}

/// Open the user guide beside the window of the app.
pub fn guide(over: &impl IsA<gtk::Window>, language: &Language) -> gtk::Window {
    beonux_look::guide::open(
        over,
        &language.say("Video Player User Guide"),
        manual(language),
    )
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everybody_gets_the_guide_in_their_language() {
        for (locale, text) in [
            ("fr_FR.UTF-8", FRENCH),
            ("en_GB.UTF-8", MANUAL),
            ("de_DE.UTF-8", MANUAL),
        ] {
            assert_eq!(
                manual(&Language::new(locale, "Clock = Horloge")),
                text,
                "{locale}"
            );
        }
    }
}

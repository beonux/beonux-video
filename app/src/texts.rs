// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a person reads.

use beonux_texts::Language;
use beonux_video::ask::Trouble;
use beonux_video::Speed;

/// The French of every text, `English = French`.
pub const FRENCH: &str = include_str!("fr.txt");

/// A title, and a line that says more.
pub type Said = (&'static str, &'static str);

/// Before a film was chosen.
pub const EMPTY: Said = ("Choose a film", "Open one, or drop it here.");

/// A file that is not there, or that this person may not read.
pub const NOT_OPENED: Said = (
    "This film could not be opened",
    "It may have been moved, or it is not on this computer.",
);

/// Why a film does not play.
#[must_use]
pub fn trouble(why: Trouble) -> Said {
    match why {
        Trouble::Broken => ("This film is damaged", "It cannot be played any further."),
        Trouble::Unknown => (
            "This kind of film cannot be played",
            "Nothing on this computer can read it.",
        ),
        Trouble::Empty => (
            "There is nothing to play in this file",
            "It has neither pictures nor sound.",
        ),
        Trouble::Protected => (
            "This film is protected",
            "Its maker does not let other players read it.",
        ),
        Trouble::Large => (
            "The pictures of this film are too large",
            "They are larger than 8K.",
        ),
        Trouble::Unlocked => (
            "This computer cannot open films safely",
            "Its Linux cannot lock the reader in, so nothing was read.",
        ),
    }
}

/// A speed such as 1.25×.
#[must_use]
pub fn speed(speed: Speed, language: &Language) -> String {
    let number = f64::from(speed.percent()) / 100.0;
    let number = number.to_string();
    let number = if language.is_other() {
        number.replace('.', ",")
    } else {
        number
    };
    format!("{number}×")
}

#[cfg(test)]
mod tests {
    use super::*;
    use beonux_video::Set;

    const ALL: [Trouble; 6] = [
        Trouble::Broken,
        Trouble::Unknown,
        Trouble::Empty,
        Trouble::Protected,
        Trouble::Large,
        Trouble::Unlocked,
    ];

    #[test]
    fn everything_that_can_go_wrong_is_said_in_both_languages() {
        let french = Language::new("fr_FR.UTF-8", FRENCH);
        for (title, more) in ALL.map(trouble).into_iter().chain([EMPTY, NOT_OPENED]) {
            assert_ne!(french.say(title), title);
            assert_ne!(french.say(more), more);
        }
    }

    #[test]
    fn every_set_of_colours_but_ours_has_a_french_name() {
        let french = Language::new("fr", FRENCH);
        let same = Set::ALL.into_iter();
        let same = same.filter(|set| french.say(set.name()) == set.name());
        assert_eq!(same.collect::<Vec<_>>(), [Set::Beonux]);
    }

    #[test]
    fn a_speed_is_written_as_its_language_writes_numbers() {
        let (english, french) = (Language::default(), Language::new("fr", FRENCH));
        let all = Speed::ALL.map(|one| speed(one, &english));
        assert_eq!(all, ["0.5×", "0.75×", "1×", "1.25×", "1.5×", "2×"]);
        assert_eq!(speed(Speed::Quick, &french), "1,25×");
    }

    /// The source of every file with texts. A text in it is `say("...")` or a pair above.
    #[test]
    fn the_menu_calls_the_app_as_its_window_does() {
        let entry = include_str!("../data/org.beonux.Video.desktop");
        let french = Language::new("fr", FRENCH).say("Video Player");
        for line in [
            "Name=Video Player".to_owned(),
            format!("Name[fr]={french}"),
            // Without %F a click on a film would open an empty window.
            "Exec=beonux-video %F".to_owned(),
        ] {
            assert!(entry.lines().any(|found| found == line), "no line {line}");
        }
    }

    #[test]
    fn no_text_of_the_window_lacks_its_french() {
        let french = Language::new("fr", FRENCH);
        let sources = [
            include_str!("bar.rs"),
            include_str!("top.rs"),
            include_str!("window/menu.rs"),
            include_str!("tracks.rs"),
            include_str!("window/mod.rs"),
            include_str!("window/deeds.rs"),
            include_str!("message.rs"),
        ];
        let texts = sources
            .iter()
            .flat_map(|source| source.split("say(\"").skip(1));
        let mut count = 0;
        for text in texts.filter_map(|rest| rest.split('"').next()) {
            count += 1;
            let line = format!("\n{text} = ");
            assert!(FRENCH.contains(&line), "no French for {text}");
            assert!(!french.say(text).is_empty());
        }
        assert!(count > 10, "the texts are found");
    }
}

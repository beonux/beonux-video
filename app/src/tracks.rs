// SPDX-License-Identifier: MIT OR Apache-2.0
//! The list of sounds and subtitles that a person can choose from.

use std::cell::RefCell;
use std::rc::Rc;

use beonux_texts::Language;
use beonux_video::{Film, Track};
use gtk::accessible::Property;
use gtk::prelude::*;
use gtk::{Align, Orientation};

use crate::subtitles::Beside;

/// What a person chooses in the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    /// This sound of the film.
    Sound(u32),
    /// These subtitles of the film, or none at all.
    Subtitles(Option<u32>),
    /// The subtitles of this file beside the film.
    File(usize),
}

/// The button in the bar, and the list behind it.
#[derive(Debug)]
pub struct Tracks {
    /// Opens the list. It is there when there is something to choose.
    pub opener: gtk::MenuButton,
    /// What can be chosen, and the button for it.
    pub buttons: RefCell<Vec<(Choice, gtk::ToggleButton)>>,
    list: gtk::Box,
    language: Rc<Language>,
}

/// Languages as those who speak them write them, with both codes that films use.
const LANGUAGES: [(&str, &str, &str); 34] = [
    ("ar", "ara", "العربية"),
    ("bg", "bul", "Български"),
    ("ca", "cat", "Català"),
    ("cs", "ces", "Čeština"),
    ("da", "dan", "Dansk"),
    ("de", "deu", "Deutsch"),
    ("el", "ell", "Ελληνικά"),
    ("en", "eng", "English"),
    ("es", "spa", "Español"),
    ("et", "est", "Eesti"),
    ("fa", "fas", "فارسی"),
    ("fi", "fin", "Suomi"),
    ("fr", "fra", "Français"),
    ("he", "heb", "עברית"),
    ("hi", "hin", "हिन्दी"),
    ("hr", "hrv", "Hrvatski"),
    ("hu", "hun", "Magyar"),
    ("id", "ind", "Bahasa Indonesia"),
    ("it", "ita", "Italiano"),
    ("ja", "jpn", "日本語"),
    ("ko", "kor", "한국어"),
    ("nl", "nld", "Nederlands"),
    ("no", "nor", "Norsk"),
    ("pl", "pol", "Polski"),
    ("pt", "por", "Português"),
    ("ro", "ron", "Română"),
    ("ru", "rus", "Русский"),
    ("sk", "slk", "Slovenčina"),
    ("sv", "swe", "Svenska"),
    ("th", "tha", "ไทย"),
    ("tr", "tur", "Türkçe"),
    ("uk", "ukr", "Українська"),
    ("vi", "vie", "Tiếng Việt"),
    ("zh", "zho", "中文"),
];

/// The name of a language. A code that is not known stays as it is.
fn language_name(code: &str) -> String {
    let main = code.split(['-', '_']).next().unwrap_or(code).to_lowercase();
    let known = LANGUAGES
        .iter()
        .find(|(short, long, _)| [*short, *long].contains(&main.as_str()));
    known.map_or(code, |(_, _, name)| name).to_owned()
}

/// What stands on the button of a track. `other` is for one without language and name.
fn track_name(language: Option<&str>, name: Option<&str>, other: String) -> String {
    let language = language.filter(|&code| code != "und").map(language_name);
    match (language, name) {
        (Some(language), Some(name)) if name != language => format!("{language}, {name}"),
        (Some(language), _) => language,
        (None, Some(name)) => name.to_owned(),
        (None, None) => other,
    }
}

impl Tracks {
    /// An empty list.
    pub fn new(language: Rc<Language>) -> Self {
        let list = gtk::Box::new(Orientation::Vertical, 0);
        let room = gtk::ScrolledWindow::builder()
            .child(&list)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .propagate_natural_width(true)
            .max_content_height(377)
            .build();
        let popover = gtk::Popover::builder()
            .child(&room)
            .has_arrow(false)
            .position(gtk::PositionType::Top)
            .css_classes(["speeds", "tracks"])
            .build();
        let name = language.say("Sound and subtitles");
        let opener = gtk::MenuButton::builder()
            .popover(&popover)
            .icon_name("media-view-subtitles-symbolic")
            .tooltip_text(&name)
            .css_classes(["speed"])
            .valign(Align::Center)
            .visible(false)
            .build();
        opener.update_property(&[Property::Label(&name)]);
        Self {
            opener,
            buttons: RefCell::default(),
            list,
            language,
        }
    }

    /// Offer what this film has, and these files beside it. `choose` hears what a person takes.
    pub fn offer(&self, film: &Film, files: &[Beside], choose: impl Fn(Choice) + Clone + 'static) {
        while let Some(old) = self.list.first_child() {
            self.list.remove(&old);
        }
        self.buttons.take();
        let name = |track: &Track, kind: &str| {
            let other = format!("{} {}", self.language.say(kind), track.number + 1);
            track_name(track.language.as_deref(), track.name.as_deref(), other)
        };
        let sounds = film.sounds.iter();
        let sounds = sounds.map(|one| (Choice::Sound(one.number), name(one, "Sound")));
        let inside = film.subtitles.iter();
        let inside = inside.map(|one| {
            let choice = Choice::Subtitles(Some(one.number));
            (choice, name(one, "Subtitles"))
        });
        let beside = files.iter().enumerate().map(|(number, file)| {
            let other = self.language.say("From a file");
            let name = track_name(file.language.as_deref(), None, other);
            (Choice::File(number), name)
        });
        let sounds: Vec<_> = sounds.collect();
        let mut words = vec![(Choice::Subtitles(None), self.language.say("None"))];
        words.extend(inside.chain(beside));
        let parts = [("Sound", sounds), ("Subtitles", words)];
        let parts = parts.into_iter().filter(|(_, all)| all.len() > 1);
        parts.for_each(|(title, all)| self.add_part(title, all, &choose));
        let is_there = !self.buttons.borrow().is_empty();
        self.opener.set_visible(is_there);
    }

    /// A title, and below it one button for each.
    fn add_part(
        &self,
        title: &str,
        all: Vec<(Choice, String)>,
        choose: &(impl Fn(Choice) + Clone + 'static),
    ) {
        let title = gtk::Label::builder()
            .label(self.language.say(title))
            .css_classes(["title"])
            .xalign(0.0)
            .build();
        self.list.append(&title);
        let mut first: Option<gtk::ToggleButton> = None;
        for (choice, name) in all {
            let label = gtk::Label::builder()
                .label(&name)
                .xalign(0.0)
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .max_width_chars(34)
                .build();
            let button = gtk::ToggleButton::builder().child(&label).build();
            button.set_group(first.as_ref());
            first.get_or_insert_with(|| button.clone());
            let choose = choose.clone();
            button.connect_clicked(move |_| choose(choice));
            self.list.append(&button);
            self.buttons.borrow_mut().push((choice, button));
        }
    }

    /// Mark what is chosen.
    pub fn show(&self, chosen: &[Choice]) {
        let buttons = self.buttons.borrow();
        let marked = buttons.iter().filter(|(choice, _)| chosen.contains(choice));
        marked.for_each(|(_, button)| button.set_active(true));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_track_is_named_as_well_as_the_film_allows() {
        let name = |language, name| track_name(language, name, "Sound 1".to_owned());
        assert_eq!(name(None, None), "Sound 1");
        assert_eq!(name(Some("und"), None), "Sound 1");
        assert_eq!(name(None, Some("Director")), "Director");
        assert_eq!(name(Some("fra"), None), "Français");
        assert_eq!(name(Some("fr-CA"), Some("Complet")), "Français, Complet");
        assert_eq!(name(Some("en"), Some("English")), "English");
        assert_eq!(name(Some("tlh"), None), "tlh");
    }
}

// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sounds and the subtitles of the film in the window.

use beonux_video::film::Time;
use beonux_video::Film;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

use super::Window;
use crate::player::Player;
use crate::subtitles::{found, read};
use crate::tracks::Choice;

/// The space below the words, and between them and the bar.
const SPACE: i32 = 34;

impl Window {
    /// Meet the film. Told again, only its size can be new, when the pictures came long after
    /// the sound. So a decoder cannot keep the window busy by telling it without an end.
    pub(super) fn meet(&self, film: &Film) {
        let known = self.ask(|player, _| (player.is_known(), player.playing().film().size));
        let (is_known, old) = known.unwrap_or_default();
        if !is_known {
            self.offer(film);
        }
        if let (None, Some(size)) = (old, film.size) {
            self.parts().screen.set_shape(size, film.turned);
            self.fit();
        }
    }

    /// Let a person choose from what this film has, and from the files beside it.
    fn offer(&self, film: &Film) {
        let files = found(&self.imp().path.borrow());
        let window = self.downgrade();
        self.bar().tracks.offer(film, &files, move |choice| {
            let window = window.upgrade();
            window.inspect(|window| window.choose_track(choice));
        });
        self.imp().files.replace(files);
    }

    fn choose_track(&self, choice: Choice) {
        self.bar().tracks.opener.popdown();
        self.top().menu.close();
        match choice {
            Choice::File(number) => {
                let files = self.imp().files.borrow();
                let lines = files.get(number).map(|file| read(&file.path));
                let lines = lines.unwrap_or_default();
                drop(files);
                self.change(|player, now| player.show_file(number, lines, now));
            }
            Choice::Sound(number) => {
                self.change(|player, now| player.choose_sound(number, now));
            }
            Choice::Subtitles(number) => {
                self.change(|player, now| player.choose_subtitles(number, now));
            }
        }
    }

    /// Mark what is chosen, and put the words of now under the film.
    pub(super) fn show_tracks(&self) {
        let chosen = self.ask(|player, _| chosen(player)).unwrap_or_default();
        self.bar().tracks.show(&chosen);
        self.bar().fit();
        self.show_words();
    }

    /// The words of now, above the bar when it is there.
    pub(super) fn show_words(&self) {
        let now = |player: &Player, now: Time| player.words(now);
        let words = self.ask(now).unwrap_or_default();
        let parts = self.parts();
        let label = self.words();
        let (bar, space) = if self.is_small() {
            (&parts.foot, 8)
        } else {
            (&parts.bottom, SPACE)
        };
        // They stay above a bar that fades, until it is gone.
        let is_there = bar.reveals_child() || bar.is_child_revealed();
        let below = if is_there { bar.height() } else { 0 };
        label.set_margin_bottom(space + below);
        if label.label() != words {
            label.set_css_classes(&["words", size(self.height())]);
            label.set_label(&words);
            label.set_visible(!words.is_empty());
        }
    }

    /// The words under the film.
    pub fn words(&self) -> &gtk::Label {
        &self.parts().words
    }
}

/// How large the words are in a window of this height: about a thirtieth of it.
fn size(height: i32) -> &'static str {
    match height {
        ..=300 => "tiny",
        301..987 => "small",
        987..1597 => "large",
        1597.. => "huge",
    }
}

fn chosen(player: &Player) -> Vec<Choice> {
    let playing = player.playing();
    let words = player.file().map(Choice::File);
    let words = words.unwrap_or(Choice::Subtitles(playing.subtitles()));
    let sound = playing.sound().map(Choice::Sound);
    sound.into_iter().chain([words]).collect()
}

#[cfg(test)]
mod tests {
    use super::size;

    #[test]
    fn words_grow_with_the_window() {
        let sizes = [300, 360, 986, 987, 1_440, 1_597, 2_160].map(size);
        assert_eq!(
            sizes,
            ["tiny", "small", "small", "large", "large", "huge", "huge"]
        );
    }
}

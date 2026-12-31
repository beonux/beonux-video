// SPDX-License-Identifier: MIT OR Apache-2.0
//! The top edge: the menu on the left, what the window can do on the right, and nothing between
//! them, as there the desktop shows its own controls.

use std::cell::Cell;
use std::rc::Rc;

use beonux_look::button;
use beonux_texts::Language;
use gtk::prelude::*;
use gtk::{Align, Orientation};

use crate::menu::Menu;
use crate::small;

/// The controls of the desktop are so wide.
const FREE: i32 = 310;
/// So much of a name is good to have, and so much stays free for the handle in any window.
const NAME: i32 = 89;
/// A button of 44 so far from the edge has its middle 29 from it.
pub(crate) const SPACE: i32 = 7;
/// A button takes so much for a finger.
pub(crate) const BUTTON: i32 = 44;

/// The top edge of the window.
#[derive(Debug)]
pub struct Top {
    /// All of it.
    pub all: gtk::WindowHandle,
    /// What the player can do.
    pub menu: Menu,
    /// Full screen, or back to the window.
    pub full: gtk::Button,
    /// The small player, or back from it. It is there with a film.
    pub small: gtk::Button,
    is_small: Cell<bool>,
    /// A name has no room.
    is_tight: Cell<bool>,
    middle: gtk::Box,
    right: gtk::Box,
    name: gtk::Label,
    left: gtk::Box,
    language: Rc<Language>,
}

impl Top {
    /// With its names in this language.
    #[must_use]
    pub fn new(language: Rc<Language>) -> Self {
        let name = gtk::Label::builder()
            .css_classes(["name"])
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .xalign(0.0)
            .build();
        let menu = Menu::new(&language.say("Menu"));
        let full = button::round("view-fullscreen-symbolic", &language.say("Full screen"));
        let left = gtk::Box::new(Orientation::Horizontal, SPACE);
        left.append(&menu.opener);
        left.append(&name);
        let middle = gtk::Box::builder().width_request(FREE).build();
        let small = small::opener(&language);
        let right = gtk::Box::new(Orientation::Horizontal, SPACE);
        right.append(&small);
        right.append(&full);
        let row = gtk::CenterBox::builder()
            .start_widget(&left)
            .center_widget(&middle)
            .end_widget(&right)
            .valign(Align::Start)
            .margin_start(SPACE)
            .margin_end(SPACE)
            .margin_top(SPACE)
            .margin_bottom(SPACE)
            .build();
        let all = gtk::WindowHandle::builder()
            .child(&row)
            .css_classes(["top"])
            .build();
        Self {
            all,
            menu,
            full,
            small,
            is_small: Cell::default(),
            is_tight: Cell::default(),
            middle,
            right,
            name,
            left,
            language,
        }
    }

    /// The film has this name.
    pub fn show_name(&self, name: &str) {
        self.name.set_label(name);
        self.name.set_tooltip_text(Some(name));
    }

    /// Without a film, this is what the page below shows.
    pub fn show_page(&self, title: &str) {
        self.name.set_label(title);
        self.name.set_tooltip_text(None);
        self.name.add_css_class("page");
    }

    /// Whether a title that is so wide has room beside the symbol, in a window of this width.
    #[must_use]
    pub fn has_room(title: i32, width: i32) -> bool {
        (width - FREE) / 2 >= SPACE + BUTTON + SPACE + title
    }

    /// Show that title, or leave its place free.
    pub fn show_title(&self, is_shown: bool) {
        self.name.set_visible(is_shown);
    }

    /// In a window of this width. A narrow one has less room for the controls of the desktop.
    pub fn make_room(&self, width: i32) {
        // A button and the beginning of a name on the left, two buttons on the right.
        let others = 3 * BUTTON + 6 * SPACE;
        let middle = FREE.min(width - others - 2 * NAME).max(NAME);
        self.middle.set_width_request(middle);
        // A name of which nobody can read a word is only dots.
        let rest = (width - middle) / 2 - 3 * SPACE - BUTTON;
        self.is_tight.set(rest < 55);
        if self.small.is_visible() {
            self.show_film_name(true);
        }
    }

    fn show_film_name(&self, is_film: bool) {
        self.name
            .set_visible(is_film && !self.is_small.get() && !self.is_tight.get());
    }

    /// The name of the film, as it is read here.
    #[must_use]
    pub fn name(&self) -> String {
        self.name.label().into()
    }

    /// Lie over a film, which gets darker behind it, or on the colour of the window.
    pub fn lie_over(&self, is_film: bool) {
        self.show_film_name(is_film);
        self.name.remove_css_class("page");
        self.small.set_visible(is_film);
        let parts: [(&gtk::Widget, &str); 2] = [
            (self.all.upcast_ref(), "shade"),
            (self.menu.opener.upcast_ref(), "over"),
        ];
        for (part, class) in parts {
            if is_film {
                part.add_css_class(class);
            } else {
                part.remove_css_class(class);
            }
        }
    }

    /// The window is the small player, or not. There nothing but the menu and the way back has
    /// room.
    pub fn show_small(&self, is_small: bool) {
        self.is_small.set(is_small);
        self.show_film_name(true);
        for part in [
            self.middle.upcast_ref::<gtk::Widget>(),
            self.full.upcast_ref(),
        ] {
            part.set_visible(!is_small);
        }
        small::turn(&self.small, is_small, &self.language);
    }

    /// The film fills the screen, or not.
    pub fn show_full(&self, is_full: bool) {
        let (symbol, name) = if is_full {
            ("view-restore-symbolic", "Leave full screen")
        } else {
            ("view-fullscreen-symbolic", "Full screen")
        };
        button::change(&self.full, symbol, &self.language.say(name));
    }

    /// What can be pressed here. The rest belongs to the film.
    #[must_use]
    pub fn parts(&self) -> [&gtk::Widget; 2] {
        [self.left.upcast_ref(), self.right.upcast_ref()]
    }
}

#[cfg(test)]
mod tests {
    use super::SPACE;
    use beonux_video::tint::contrast;

    /// The numbers in a rule of our style that follow this word.
    fn numbers(rule: &str, word: &str) -> Vec<f64> {
        let rest = rule.split(word).skip(1);
        let number = |rest: &str| {
            let mut words = rest.split([')', '%', 'p']);
            words.next().and_then(|word| word.trim().parse().ok())
        };
        rest.filter_map(number).collect()
    }

    /// White stands on black that lets a part of the film through, so a white film is the worst.
    #[test]
    fn small_headings_have_the_font_of_text() {
        assert!(!crate::window::STYLE.contains("Beonux Display"));
    }

    #[test]
    fn white_can_be_read_above_any_film() {
        let rule = crate::CONTROLS.split(".top.shade {").nth(1);
        let rule = rule.and_then(|rule| rule.split('}').next()).unwrap();
        let shades = numbers(rule, "rgba(0,0,0,");
        let height = numbers(rule, "min-height:")[0];
        assert_eq!((shades.len(), height), (3, 110.0));
        // The second shade is in the middle, and what stands there ends above it.
        assert!(rule.contains("50%") && f64::from(2 * (SPACE + 44)) <= height);
        for shade in &shades[..2] {
            let grey = (255.0 * (1.0 - shade)).ceil() as u8;
            assert!(contrast([255; 3], [grey; 3]) >= 7.0, "{shade}");
        }
    }
}

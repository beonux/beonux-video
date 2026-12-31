// SPDX-License-Identifier: MIT OR Apache-2.0
//! The start page: the films to go on with, the new ones, and a button for any other.

pub mod find;
pub mod peek;
pub mod poster;

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use beonux_look::button::{self, Weight};
use beonux_texts::Language;
use gtk::accessible::Property;
use gtk::prelude::*;
use gtk::{gio, glib, Align, Orientation};

use crate::texts::{left, long};
use crate::texture::texture;
use find::{Film, Found, CONTINUED, NEW};
use peek::{peek, Missed, Peek};
use poster::{shrunk, Poster, Shelf};

/// What the page says above the films that go on.
pub const CONTINUE: &str = "Continue";
/// What it says above the new ones.
pub const NEWEST: &str = "New in Videos";
/// A picture has so many points for each one of the page, for screens with small ones.
const FINE: f32 = 2.0;
/// So often is a film looked at that takes too long.
const LOOKS: usize = 3;

/// A film on the page.
#[derive(Clone, Debug)]
pub struct Tile {
    /// All of it. A press plays the film.
    pub button: gtk::Button,
    /// Its picture.
    pub poster: Poster,
    /// It stands there until the picture comes, and for good without one.
    note: gtk::Image,
    more: gtk::Label,
    film: Film,
    name: String,
}

/// The page.
#[derive(Debug)]
pub struct Start {
    /// All of it.
    pub all: gtk::Overlay,
    /// Opens a film from elsewhere.
    pub open: gtk::Button,
    continued: Shelf,
    new: Shelf,
    /// Above the first films, where the top edge has no room for it.
    first: gtk::Label,
    heading: gtk::Label,
    tiles: RefCell<Vec<Tile>>,
    /// Counts what was shown, so that no picture comes to an older page.
    count: Rc<Cell<u32>>,
    language: Rc<Language>,
}

/// What a press on a film does.
pub type Chooser = Rc<dyn Fn(&Path)>;

fn label(class: &str) -> gtk::Label {
    gtk::Label::builder()
        .css_classes([class])
        .xalign(0.0)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .build()
}

impl Tile {
    fn new(film: Film, choose: &Chooser) -> Self {
        let name = film.path.file_stem().unwrap_or_default().to_string_lossy();
        // A name can have more than one line. Here it has one.
        let name = name.replace(char::is_control, " ");
        let (title, more) = (label("title"), label("more"));
        title.set_label(&name);
        let poster = Poster::default();
        let note = gtk::Image::from_icon_name("video-x-generic-symbolic");
        note.set_pixel_size(34);
        note.set_can_target(false);
        let picture = gtk::Overlay::builder().child(&poster).build();
        picture.add_overlay(&note);
        let all = gtk::Box::new(Orientation::Vertical, 0);
        let parts: [&gtk::Widget; 3] =
            [picture.upcast_ref(), title.upcast_ref(), more.upcast_ref()];
        parts.into_iter().for_each(|part| all.append(part));
        let button = gtk::Button::builder()
            .child(&all)
            .css_classes(["film"])
            .tooltip_text(&name)
            .build();
        button.update_property(&[Property::Label(&name)]);
        let (choose, path) = (Rc::clone(choose), film.path.clone());
        button.connect_clicked(move |_| choose(&path));
        Self {
            button,
            poster,
            note,
            more,
            film,
            name,
        }
    }

    /// The film that it stands for.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.film.path
    }

    /// How long the film is, or how much of it is left.
    #[must_use]
    pub fn more(&self) -> String {
        self.more.label().into()
    }

    /// Say how long the film is, or how much of it is left.
    fn tell(&self, length: Option<u64>, language: &Language) {
        let text = match (self.film.stopped, length) {
            (Some(stopped), Some(length)) => {
                self.poster.show_part(stopped as f32 / length.max(1) as f32);
                left(length.saturating_sub(stopped), language)
            }
            (None, Some(length)) => long(length, language),
            (_, None) => return,
        };
        self.more.set_label(&text);
        let name = format!("{}, {text}", self.name);
        self.button.update_property(&[Property::Label(&name)]);
    }

    /// Look into the film. A graphics card that cannot share its picture is asked for a copy.
    /// True when it took too long, so that another look may help.
    async fn look(
        &self,
        decoder: &Path,
        language: &Language,
        is_wanted: impl Fn() -> bool,
    ) -> bool {
        for has_copies in [false, true] {
            let (path, decoder) = (self.film.path.clone(), decoder.to_owned());
            let stopped = self.film.stopped;
            let look = move || peek(&path, &decoder, stopped, has_copies);
            let seen = gio::spawn_blocking(look).await;
            // The page may be gone by now.
            let seen = match seen.unwrap_or(Err(Missed::Unreadable)) {
                Ok(seen) if is_wanted() => seen,
                missed => return matches!(missed, Err(Missed::Late)),
            };
            self.tell(seen.film.length, language);
            if self.show(seen) {
                break;
            }
        }
        false
    }

    /// Show the picture. False when the window cannot read it.
    fn show(&self, Peek { picture, film }: Peek) -> bool {
        let renderer = self.button.native().and_then(|native| native.renderer());
        let picture = texture(picture, &self.button.display());
        let (Some(picture), Some(renderer), Some(size)) = (picture, renderer, film.size) else {
            return false;
        };
        let room = [self.poster.width(), self.poster.height()];
        let [width, height] = room.map(|side| side.max(1) as f32 * FINE);
        let picture = shrunk(&picture, (size, film.turned), (width, height), &renderer);
        picture
            .into_iter()
            .for_each(|picture| self.poster.show_picture(picture));
        self.note.set_visible(!self.poster.is_filled());
        true
    }
}

impl Start {
    /// Without a film, and not seen yet.
    #[must_use]
    pub fn new(language: Rc<Language>) -> Self {
        let (continued, new) = (Shelf::new(CONTINUED), Shelf::new(NEW));
        let [first, heading] = [CONTINUE, NEWEST].map(|text| {
            let heading = label("heading");
            heading.set_label(&language.say(text));
            heading.set_accessible_role(gtk::AccessibleRole::Heading);
            heading
        });
        first.add_css_class("first");
        let page = gtk::Box::new(Orientation::Vertical, 0);
        let parts: [&gtk::Widget; 4] = [
            first.upcast_ref(),
            continued.upcast_ref(),
            heading.upcast_ref(),
            new.upcast_ref(),
        ];
        parts.into_iter().for_each(|part| page.append(part));
        let scrolled = gtk::ScrolledWindow::builder()
            .child(&page)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .build();
        let open = button::words(&language.say("Open a film"), Weight::Main);
        open.set_halign(Align::Center);
        open.set_valign(Align::End);
        open.set_margin_bottom(8);
        let all = gtk::Overlay::builder()
            .child(&scrolled)
            .css_classes(["start"])
            .visible(false)
            .build();
        all.add_overlay(&open);
        Self {
            all,
            open,
            continued,
            new,
            first,
            heading,
            tiles: RefCell::default(),
            count: Rc::default(),
            language,
        }
    }

    /// Show these films. Their pictures come one after the other, read by this decoder.
    pub fn show(self: &Rc<Self>, found: Found, decoder: PathBuf, choose: &Chooser) {
        self.clear();
        let has_both = !found.continued.is_empty() && !found.new.is_empty();
        self.heading.set_visible(has_both);
        let title = if found.continued.is_empty() {
            NEWEST
        } else {
            CONTINUE
        };
        self.first.set_label(&self.language.say(title));
        for (films, shelf) in [(found.continued, &self.continued), (found.new, &self.new)] {
            shelf.set_visible(!films.is_empty());
            for film in films {
                let tile = Tile::new(film, choose);
                shelf.add(&tile.button);
                self.tiles.borrow_mut().push(tile);
            }
        }
        self.all.set_visible(true);
        let (start, mine) = (Rc::clone(self), self.count.get());
        let mut tiles = self.tiles();
        glib::spawn_future_local(async move {
            let is_wanted = || start.count.get() == mine;
            for _ in 0..LOOKS {
                let mut late = Vec::new();
                for tile in tiles {
                    if !is_wanted() {
                        return;
                    }
                    if tile.look(&decoder, &start.language, is_wanted).await {
                        late.push(tile);
                    }
                }
                tiles = late;
            }
        });
    }

    /// The first heading, and how wide it is.
    #[must_use]
    pub fn title(&self) -> (String, i32) {
        let title = self.first.label();
        let layout = self.first.create_pango_layout(Some(&title));
        (title.into(), layout.pixel_size().0)
    }

    /// Show the first heading here, or not.
    pub fn show_title(&self, is_shown: bool) {
        self.first.set_visible(is_shown);
    }

    /// Give the pictures back. The page goes away.
    pub fn clear(&self) {
        self.count.set(self.count.get().wrapping_add(1));
        self.all.set_visible(false);
        self.tiles.take();
        self.continued.clear();
        self.new.clear();
    }

    /// The films that are shown: first those that go on.
    #[must_use]
    pub fn tiles(&self) -> Vec<Tile> {
        self.tiles.borrow().clone()
    }
}

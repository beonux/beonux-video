// SPDX-License-Identifier: MIT OR Apache-2.0
//! The picture of a film on the start page, and the shelf on which the films stand.

use std::cell::{Cell, RefCell};

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, glib, graphene, gsk, Orientation};

/// The width of a picture for a height of 1,000.
const GOLDEN: i32 = 1_618;
/// How round its corners are.
const ROUND: f32 = 8.0;
/// The line of the place is so high, and so far from the edges.
const LINE: f32 = 5.0;
const BESIDE: f32 = 13.0;
/// Between two films.
const GAP: i32 = 21;
/// A film is as wide as this at least, where there is room.
const LEAST: i32 = 187;

mod imp {
    use super::*;

    /// See [`super::Poster`].
    #[derive(Debug, Default)]
    pub struct Poster {
        pub picture: RefCell<Option<gdk::Texture>>,
        /// The part that was seen, when a person stopped in it.
        pub part: Cell<Option<f32>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Poster {
        const NAME: &'static str = "BeonuxVideoPoster";
        type Type = super::Poster;
        type ParentType = gtk::Widget;

        fn class_init(class: &mut Self::Class) {
            class.set_css_name("poster");
        }
    }

    impl ObjectImpl for Poster {}
    impl WidgetImpl for Poster {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(&self, side: Orientation, room: i32) -> (i32, i32, i32, i32) {
            let height = if side == Orientation::Vertical {
                room.max(0) * 1_000 / GOLDEN
            } else {
                0
            };
            (height, height, -1, -1)
        }

        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let widget = self.obj();
            let (width, height) = (widget.width() as f32, widget.height() as f32);
            let all = graphene::Rect::new(0.0, 0.0, width, height);
            if let Some(picture) = self.picture.borrow().as_ref() {
                snapshot.push_rounded_clip(&gsk::RoundedRect::from_rect(all, ROUND));
                // It is larger than here in a small window, and stays sharp when the window grows.
                snapshot.append_scaled_texture(picture, gsk::ScalingFilter::Trilinear, &all);
                snapshot.pop();
            }
            let part = self.part.get();
            part.inspect(|&part| draw_line(snapshot, (width, height), part));
        }
    }

    /// See [`super::Shelf`].
    #[derive(Debug, Default)]
    pub struct Shelf {
        pub most: Cell<i32>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Shelf {
        const NAME: &'static str = "BeonuxVideoShelf";
        type Type = super::Shelf;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for Shelf {
        fn dispose(&self) {
            self.obj().clear();
        }
    }

    impl WidgetImpl for Shelf {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(&self, side: Orientation, room: i32) -> (i32, i32, i32, i32) {
            if side == Orientation::Horizontal {
                return (LEAST, LEAST, -1, -1);
            }
            let shelf = self.obj();
            let (columns, width) = columns(room.max(LEAST), self.most.get());
            let rows = shelf.films().len().div_ceil(columns as usize) as i32;
            let height = rows * shelf.row(width) + (rows - 1).max(0) * GAP;
            (height, height, -1, -1)
        }

        fn size_allocate(&self, width: i32, _: i32, _: i32) {
            let shelf = self.obj();
            let (columns, width) = columns(width, self.most.get());
            let height = shelf.row(width);
            for (number, film) in (0..).zip(shelf.films()) {
                let (across, down) = (number % columns, number / columns);
                let place = [across * (width + GAP), down * (height + GAP)];
                let place = gtk::Allocation::new(place[0], place[1], width, height);
                film.size_allocate(&place, -1);
            }
        }
    }
}

glib::wrapper! {
    /// The picture of a film, as wide as there is room, and a line for the part that was seen.
    pub struct Poster(ObjectSubclass<imp::Poster>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

glib::wrapper! {
    /// Films beside each other, all of one size, in one row or in several.
    pub struct Shelf(ObjectSubclass<imp::Shelf>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

/// White on nearly black, so it is seen over any film.
fn draw_line(snapshot: &gtk::Snapshot, (width, height): (f32, f32), part: f32) {
    let all = width - 2.0 * BESIDE;
    let line = |length, colour: &gdk::RGBA| {
        let place = graphene::Rect::new(BESIDE, height - BESIDE, length, LINE);
        let place = gsk::RoundedRect::from_rect(place, LINE / 2.0);
        snapshot.push_rounded_clip(&place);
        snapshot.append_color(colour, place.bounds());
        snapshot.pop();
    };
    line(all, &gdk::RGBA::new(0.02, 0.02, 0.05, 0.8));
    line(all * part.clamp(0.0, 1.0), &gdk::RGBA::WHITE);
}

/// How many films stand in a row, and how wide each is. There is no row with a single film below
/// a full one: all stand beside each other, or half as many, or one.
fn columns(room: i32, most: i32) -> (i32, i32) {
    let width = |columns: i32| (room - (columns - 1) * GAP) / columns;
    let half = if most % 2 == 0 { most / 2 } else { 1 };
    let fitting = [most, half].into_iter().find(|&one| width(one) >= LEAST);
    let columns = fitting.unwrap_or(half).max(1);
    (columns, width(columns))
}

/// The widest that a film stands in any window up to this wide.
fn widest(room: i32, most: i32) -> i32 {
    let widths = (LEAST..=room.max(LEAST)).map(|room| columns(room, most).1);
    widths.max().unwrap_or(LEAST)
}

/// This picture of a film, as small as the room and as large as it must be to fill it, and never
/// larger than the film. A film of 4K takes 12 megabytes in the memory, and this one a few.
pub fn shrunk(
    picture: &gdk::Texture,
    (size, turned): ((u32, u32), u8),
    room: (f32, f32),
    renderer: &gsk::Renderer,
) -> Option<gdk::Texture> {
    let size = (size.0.max(1) as f32, size.1.max(1) as f32);
    let factor = (room.0 / size.0).max(room.1 / size.1);
    // More points than the film has would make nothing sharper.
    let room = (room.0 / factor.max(1.0), room.1 / factor.max(1.0));
    let factor = factor.min(1.0);
    let (width, height) = (size.0 * factor, size.1 * factor);
    let (width, height) = if turned.is_multiple_of(2) {
        (width, height)
    } else {
        (height, width)
    };
    let snapshot = gtk::Snapshot::new();
    snapshot.translate(&graphene::Point::new(room.0 / 2.0, room.1 / 2.0));
    snapshot.rotate(f32::from(turned) * 90.0);
    let place = graphene::Rect::new(-width / 2.0, -height / 2.0, width, height);
    snapshot.append_scaled_texture(picture, gsk::ScalingFilter::Trilinear, &place);
    let seen = graphene::Rect::new(0.0, 0.0, room.0, room.1);
    let node = snapshot.to_node();
    node.map(|node| renderer.render_texture(node, Some(&seen)))
}

impl Default for Poster {
    fn default() -> Self {
        glib::Object::new()
    }
}

impl Poster {
    /// Show this picture.
    pub fn show_picture(&self, picture: gdk::Texture) {
        self.imp().picture.replace(Some(picture));
        self.queue_draw();
    }

    /// How many points the picture has across.
    #[must_use]
    pub fn points(&self) -> i32 {
        let picture = self.imp().picture.borrow();
        picture.as_ref().map_or(0, TextureExt::width)
    }

    /// How many points a picture needs to be sharp in every size of the window, on each screen.
    #[must_use]
    pub fn finest(&self) -> (f32, f32) {
        let shelf = self.ancestor(Shelf::static_type());
        let most = shelf
            .and_downcast::<Shelf>()
            .map_or(1, |shelf| shelf.imp().most.get());
        let screens = self.display().monitors();
        let screens = screens.iter::<gdk::Monitor>().flatten();
        let width = screens
            .map(|screen| f64::from(widest(screen.geometry().width(), most)) * screen.scale())
            .fold(f64::from(LEAST), f64::max) as f32;
        (width, width * 1_000.0 / GOLDEN as f32)
    }

    /// Whether a picture is shown.
    #[must_use]
    pub fn is_filled(&self) -> bool {
        self.imp().picture.borrow().is_some()
    }

    /// So much of the film was seen, from 0 to 1.
    pub fn show_part(&self, part: f32) {
        self.imp().part.set(Some(part));
        self.queue_draw();
    }

    /// See [`Poster::show_part`].
    #[must_use]
    pub fn part(&self) -> Option<f32> {
        self.imp().part.get()
    }
}

impl Shelf {
    /// With so many films in a row at most.
    #[must_use]
    pub fn new(most: usize) -> Self {
        let shelf: Self = glib::Object::new();
        shelf.imp().most.set(most as i32);
        shelf
    }

    /// Put a film at the end.
    pub fn add(&self, film: &impl IsA<gtk::Widget>) {
        film.set_parent(self);
    }

    /// Take all films away.
    pub fn clear(&self) {
        self.films().iter().for_each(WidgetExt::unparent);
    }

    fn films(&self) -> Vec<gtk::Widget> {
        std::iter::successors(self.first_child(), WidgetExt::next_sibling).collect()
    }

    /// The height of a row, when a film is so wide.
    fn row(&self, width: i32) -> i32 {
        let films = self.films().into_iter();
        let heights = films.map(|film| film.measure(Orientation::Vertical, width).1);
        heights.max().unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_film_stands_alone_in_a_row() {
        // The room of a new window, and of a narrow one.
        assert_eq!(columns(1_123, 3), (3, 360));
        assert_eq!(columns(1_123, 4), (4, 265));
        assert_eq!(columns(728, 3), (3, 228));
        assert_eq!(columns(728, 4), (2, 353));
        assert_eq!(columns(358, 3), (1, 358));
        assert_eq!(columns(358, 4), (2, 168));
    }

    #[test]
    fn a_film_is_widest_alone_or_on_a_wide_screen() {
        // Just before three stand side by side, one stands alone.
        assert_eq!(widest(602, 3), 602);
        assert_eq!(widest(1_280, 3), 602);
        assert_eq!(widest(2_560, 3), 839);
        assert_eq!(widest(100, 3), LEAST);
    }
}

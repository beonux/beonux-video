// SPDX-License-Identifier: MIT OR Apache-2.0
//! The part of the window that shows the film.

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, glib, graphene};

mod imp {
    use std::cell::{Cell, RefCell};

    use super::*;

    /// See [`super::Screen`].
    #[derive(Debug, Default)]
    pub struct Screen {
        pub picture: RefCell<Option<gdk::Texture>>,
        /// Width and height as a person sees them.
        pub size: Cell<(f32, f32)>,
        pub turned: Cell<u8>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Screen {
        const NAME: &'static str = "BeonuxVideoScreen";
        type Type = super::Screen;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for Screen {}

    impl WidgetImpl for Screen {
        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let picture = self.picture.borrow();
            let Some(picture) = picture.as_ref() else {
                return;
            };
            let widget = self.obj();
            let room = (widget.width() as f32, widget.height() as f32);
            let (width, height) = fitted(self.size.get(), room);
            snapshot.translate(&graphene::Point::new(room.0 / 2.0, room.1 / 2.0));
            let turned = self.turned.get();
            snapshot.rotate(f32::from(turned) * 90.0);
            // What is wide lies in the film as high when a phone was held upright.
            let (width, height) = if turned.is_multiple_of(2) {
                (width, height)
            } else {
                (height, width)
            };
            let place = graphene::Rect::new(-width / 2.0, -height / 2.0, width, height);
            snapshot.append_texture(picture, &place);
        }
    }
}

glib::wrapper! {
    /// Shows one picture as large as there is room for, in its own shape.
    pub struct Screen(ObjectSubclass<imp::Screen>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for Screen {
    fn default() -> Self {
        glib::Object::builder()
            .property("hexpand", true)
            .property("vexpand", true)
            .build()
    }
}

/// The largest width and height of the shape `size` inside `room`. What would leave less than
/// a point free fills it: a window has whole points, and a film seldom fits them.
fn fitted(size: (f32, f32), room: (f32, f32)) -> (f32, f32) {
    let factor = (room.0 / size.0).min(room.1 / size.1);
    let whole = |side: f32, room: f32| if room - side < 1.0 { room } else { side };
    (
        whole(size.0 * factor, room.0),
        whole(size.1 * factor, room.1),
    )
}

/// A window takes this part of each side of the room at most, and so the golden share of
/// the whole room.
const SHARE: f32 = 0.786;
/// The controls and the space beside them.
const CONTROLS: f32 = 636.0;

/// The size of a window that a film of this size fills, where a desktop gives it so much room. The film is
/// as large as it is, but not larger than there is room, and as wide as the controls.
pub fn window_size(film: (f32, f32), room: (f32, f32)) -> (i32, i32) {
    let most = (room.0 / film.0).min(room.1 / film.1) * SHARE;
    let factor = (CONTROLS / film.0).max(1.0).min(most);
    let side = |side: f32| (side * factor).round() as i32;
    (side(film.0), side(film.1))
}

impl Screen {
    /// A film of this size as a person sees it, turned by so many quarters.
    pub fn set_shape(&self, (width, height): (u32, u32), turned: u8) {
        let imp = self.imp();
        imp.size.set((width.max(1) as f32, height.max(1) as f32));
        imp.turned.set(turned % 4);
        self.queue_draw();
    }

    /// The size of the film as a person sees it.
    pub fn size(&self) -> (f32, f32) {
        self.imp().size.get()
    }

    /// Show a picture, or nothing.
    pub fn show_picture(&self, picture: Option<gdk::Texture>) {
        self.imp().picture.replace(picture);
        self.queue_draw();
    }

    /// The picture that is shown.
    pub fn picture(&self) -> Option<gdk::Texture> {
        self.imp().picture.borrow().clone()
    }

    /// Whether a picture is shown.
    pub fn is_filled(&self) -> bool {
        self.picture().is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::{fitted, window_size};

    #[test]
    fn a_line_beside_the_film_is_never_thinner_than_a_point() {
        assert_eq!(fitted((1920.0, 1038.0), (1006.0, 544.0)), (1006.0, 544.0));
        assert_eq!(fitted((1920.0, 1038.0), (1006.0, 546.0)).0, 1006.0);
        assert!(fitted((1920.0, 1038.0), (1006.0, 546.0)).1 < 544.0);
    }

    #[test]
    fn a_window_has_the_shape_of_its_film() {
        let screen = (1920.0, 1080.0);
        assert_eq!(window_size((1280.0, 720.0), screen), (1280, 720));
        assert_eq!(window_size((3840.0, 2160.0), screen), (1509, 849));
        assert_eq!(window_size((320.0, 240.0), screen), (636, 477));
        assert_eq!(window_size((1080.0, 1920.0), screen), (477, 849));
        // Hardly any room: the film is not larger than it.
        assert_eq!(window_size((320.0, 240.0), (400.0, 800.0)), (314, 236));
    }

    #[test]
    fn a_film_fills_one_side_and_keeps_its_shape() {
        assert_eq!(fitted((1920.0, 1080.0), (960.0, 960.0)), (960.0, 540.0));
        assert_eq!(fitted((90.0, 160.0), (640.0, 320.0)), (180.0, 320.0));
        assert_eq!(fitted((160.0, 90.0), (0.0, 0.0)), (0.0, 0.0));
    }
}

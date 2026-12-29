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

/// The largest width and height of the shape `size` inside `room`.
fn fitted(size: (f32, f32), room: (f32, f32)) -> (f32, f32) {
    let factor = (room.0 / size.0).min(room.1 / size.1);
    (size.0 * factor, size.1 * factor)
}

impl Screen {
    /// A film of this size as a person sees it, turned by so many quarters.
    pub fn set_shape(&self, (width, height): (u32, u32), turned: u8) {
        let imp = self.imp();
        imp.size.set((width.max(1) as f32, height.max(1) as f32));
        imp.turned.set(turned % 4);
        self.queue_draw();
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
    use super::fitted;

    #[test]
    fn a_film_fills_one_side_and_keeps_its_shape() {
        assert_eq!(fitted((1920.0, 1080.0), (960.0, 960.0)), (960.0, 540.0));
        assert_eq!(fitted((90.0, 160.0), (640.0, 320.0)), (180.0, 320.0));
        assert_eq!(fitted((160.0, 90.0), (0.0, 0.0)), (0.0, 0.0));
    }
}

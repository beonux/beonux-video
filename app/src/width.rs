// SPDX-License-Identifier: MIT OR Apache-2.0
//! A place that is as wide as it should be when there is room, and narrower when there is not.

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

mod imp {
    use std::cell::Cell;

    use super::*;

    /// See [`super::Width`].
    #[derive(Debug, Default)]
    pub struct Width {
        pub wanted: Cell<i32>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Width {
        const NAME: &'static str = "BeonuxVideoWidth";
        type Type = super::Width;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for Width {
        fn dispose(&self) {
            self.obj().first_child().inspect(WidgetExt::unparent);
        }
    }

    impl WidgetImpl for Width {
        fn measure(&self, side: gtk::Orientation, room: i32) -> (i32, i32, i32, i32) {
            let child = self.obj().first_child();
            let (least, usual, ..) =
                child.map_or((0, 0, -1, -1), |child| child.measure(side, room));
            if side == gtk::Orientation::Horizontal {
                (least, usual.max(self.wanted.get()), -1, -1)
            } else {
                (least, usual, -1, -1)
            }
        }

        fn size_allocate(&self, width: i32, height: i32, baseline: i32) {
            let child = self.obj().first_child();
            child.inspect(|child| child.allocate(width, height, baseline, None));
        }
    }
}

glib::wrapper! {
    /// Gives its child a width that it would like to have.
    pub struct Width(ObjectSubclass<imp::Width>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Width {
    /// `child`, `wanted` wide when there is room.
    pub fn new(child: &impl IsA<gtk::Widget>, wanted: i32) -> Self {
        let width: Self = glib::Object::new();
        width.imp().wanted.set(wanted);
        child.set_parent(&width);
        width
    }
}

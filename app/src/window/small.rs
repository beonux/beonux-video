// SPDX-License-Identifier: MIT OR Apache-2.0
//! The small player: the window shrinks to its film, and comes back in the size that it had.

use gtk::prelude::*;
use gtk::subclass::prelude::*;

use super::Window;

impl Window {
    /// Whether this is the small player.
    #[must_use]
    pub fn is_small(&self) -> bool {
        self.imp().kept.get().is_some()
    }

    /// Become the small player, or the large one again. Without a film there is nothing to shrink.
    pub fn set_small(&self, is_small: bool) {
        if is_small == self.is_small() {
            return;
        }
        if !is_small {
            self.grow();
        } else if self.imp().player.borrow().is_some() {
            self.shrink();
        }
        // Nobody has chosen this size.
        self.imp().before.set(self.default_size());
        self.show_small();
        self.wake();
    }

    fn shrink(&self) {
        // On the full screen GTK still knows the size from before.
        self.unfullscreen();
        self.unmaximize();
        let sizes = [self.default_size(), self.imp().taken.get()];
        self.imp().kept.set(Some(sizes));
        self.fit();
    }

    /// Take the size again that the window had before.
    fn grow(&self) {
        let kept = self.imp().kept.take();
        kept.inspect(|&[(width, height), taken]| {
            self.set_default_size(width, height);
            self.imp().taken.set(taken);
        });
    }

    fn show_small(&self) {
        let (parts, is_small) = (self.parts(), self.is_small());
        parts.top.show_small(is_small);
        parts.bottom.set_visible(!is_small);
        parts.foot.set_visible(is_small);
    }
}

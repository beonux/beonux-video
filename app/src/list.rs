// SPDX-License-Identifier: MIT OR Apache-2.0
//! A list that opens above or below its button, and scrolls when there is little room.

use gtk::graphene::Point;
use gtk::prelude::*;

/// No list needs more: about eight lines.
pub(crate) const MOST: i32 = 377;
/// Two lines, so that a person sees that there are more.
const LEAST: i32 = 89;
/// The edge of the list, and the space to the edge of the screen.
const EDGE: i32 = 21;

/// The button, and behind it the list.
pub fn opener(list: &gtk::Box, classes: &[&str]) -> gtk::MenuButton {
    let lines = gtk::ScrolledWindow::builder()
        .child(list)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .propagate_natural_width(true)
        .max_content_height(MOST)
        .build();
    let popover = gtk::Popover::builder()
        .child(&lines)
        .has_arrow(false)
        .position(gtk::PositionType::Top)
        .css_classes(classes)
        .build();
    gtk::MenuButton::builder()
        .popover(&popover)
        .css_classes(["opens"])
        .valign(gtk::Align::Center)
        .build()
}

/// The height for a list between a button and the edge of the screen, when the window ends so
/// far from the button. Desktops put a window in the middle, so half of the room that it leaves
/// is on that side.
#[must_use]
pub fn height_beside(button: i32, window: i32, room: i32) -> i32 {
    let outside = (room - window).max(0) / 2;
    (outside + button - EDGE).clamp(LEAST, MOST)
}

/// How far a button is below the top of its window, how far above its lower edge, and how high
/// the window is.
fn place(opener: &gtk::MenuButton) -> (i32, i32, i32) {
    let window = opener.root().and_upcast::<gtk::Widget>();
    let place = window.as_ref();
    let place = place.and_then(|window| opener.compute_point(window, &Point::zero()));
    let above = place.map_or(0, |place| place.y() as i32);
    let height = window.map_or(0, |window| window.height());
    (above, height - above - opener.height(), height)
}

/// Let the list of this button be as high as there is room above it.
pub fn limit(opener: &gtk::MenuButton, room: i32) {
    let (above, _, window) = place(opener);
    let lines = opener.popover().and_then(|popover| popover.child());
    let lines = lines.and_downcast::<gtk::ScrolledWindow>();
    lines.inspect(|lines| lines.set_max_content_height(height_beside(above, window, room)));
}

/// The height for a list below this button, on a screen so high.
pub(crate) fn room_below(opener: &gtk::MenuButton, room: i32) -> i32 {
    let (_, below, window) = place(opener);
    height_beside(below, window, room)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_takes_the_room_beside_its_button() {
        // A small screen, a common one, a film that fills the screen, and a window without room.
        assert_eq!(height_beside(182, 302, 426), 223);
        assert_eq!(height_beside(470, 555, 706), MOST);
        assert_eq!(height_beside(300, 400, 300), 279);
        assert_eq!(height_beside(40, 100, 100), LEAST);
    }
}

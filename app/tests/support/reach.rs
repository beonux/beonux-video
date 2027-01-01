// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a press reaches: nothing that nobody sees may lie over a control.

use std::cell::Cell;
use std::time::{Duration, Instant};

use gtk::glib;
use gtk::graphene::Point;
use gtk::prelude::*;

thread_local! {
    /// So many controls were tried.
    static TRIED: Cell<usize> = const { Cell::new(0) };
}

/// The middle of a control, and a place near each of its edges, as parts of its size.
const PLACES: [(f32, f32); 5] = [(0.5, 0.5), (0.1, 0.5), (0.9, 0.5), (0.5, 0.1), (0.5, 0.9)];

/// Every control in this window that is in sight gets the press of its own place. A part that is
/// just going away has a moment for it.
pub fn assert_that_each_control_is_reached(window: &impl IsA<gtk::Widget>) {
    let all = window.upcast_ref::<gtk::Widget>();
    let end = Instant::now() + Duration::from_secs(5);
    loop {
        let mut controls = Vec::new();
        collect(all, &mut controls);
        let wrong = controls.iter().filter_map(|one| trouble(all, one));
        let wrong: Vec<_> = wrong.collect();
        if wrong.is_empty() {
            return TRIED.set(TRIED.get() + controls.len());
        }
        assert!(
            Instant::now() < end,
            "something else gets the press: {wrong:#?}"
        );
        glib::MainContext::default().iteration(false);
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// The check above would also pass if it never saw a control.
pub fn assert_that_so_many_were_tried(least: usize) {
    let tried = TRIED.get();
    assert!(tried >= least, "only {tried} controls were tried");
    println!("ok    a press reached each of {tried} controls");
}

/// Each control that can be used now. What a control is made of belongs to it.
fn collect(widget: &gtk::Widget, controls: &mut Vec<gtk::Widget>) {
    if !widget.is_mapped() || !widget.is_sensitive() || !widget.can_target() {
        return;
    }
    if is_control(widget) {
        controls.push(widget.clone());
    }
    let next = |one: &gtk::Widget| one.next_sibling();
    // A list that opens is a window of its own.
    std::iter::successors(widget.first_child(), next)
        .filter(|one| !one.is::<gtk::Popover>())
        .for_each(|one| collect(&one, controls));
}

fn is_control(widget: &gtk::Widget) -> bool {
    let kinds = [
        gtk::Button::static_type(),
        gtk::MenuButton::static_type(),
        gtk::Switch::static_type(),
        gtk::Scale::static_type(),
        gtk::Editable::static_type(),
        gtk::ListBoxRow::static_type(),
    ];
    kinds.iter().any(|kind| widget.type_().is_a(*kind))
}

/// What takes the press from this control, if something does.
fn trouble(all: &gtk::Widget, one: &gtk::Widget) -> Option<String> {
    let (wide, high) = (one.width() as f32, one.height() as f32);
    let hits = PLACES.into_iter().filter_map(|(x, y)| {
        let place = Point::new(wide * x, high * y);
        let at = one.compute_point(all, &place)?;
        is_in_sight(one, &place)
            .then(|| all.pick(at.x().into(), at.y().into(), gtk::PickFlags::DEFAULT))
    });
    let others: Vec<_> = hits
        .flatten()
        .filter(|hit| hit != one && !hit.is_ancestor(one) && !may_cover(hit, one))
        .map(|hit| format!("{} {:?}", hit.type_(), hit.css_classes()))
        .collect();
    let name = format!(
        "{} {:?} {:?}",
        one.type_(),
        one.tooltip_text(),
        one.css_classes()
    );
    (!others.is_empty()).then(|| format!("{name} lies below {others:?}"))
}

/// Two things may lie over a control: both are seen, and both go out of its way.
fn may_cover(hit: &gtk::Widget, one: &gtk::Widget) -> bool {
    is_told(hit) || has(hit, "bottom") && rolls_on(one)
}

/// A notice that a person sees may cover what is below. One that is hidden may not.
fn is_told(hit: &gtk::Widget) -> bool {
    let frame = hit.ancestor(gtk::Revealer::static_type());
    let frame = frame.and_downcast::<gtk::Revealer>();
    has(hit, "floating") && frame.is_some_and(|frame| frame.reveals_child() && hit != &frame)
}

/// This widget, or one that it lies in, has this class.
fn has(one: &gtk::Widget, class: &str) -> bool {
    std::iter::successors(Some(one.clone()), |one| one.parent()).any(|one| one.has_css_class(class))
}

/// The lower bar lies over the end of a list, and a person rolls the line up. The last line has to
/// come out of it.
fn rolls_on(one: &gtk::Widget) -> bool {
    let list = one.ancestor(gtk::ScrolledWindow::static_type());
    let list = list.and_downcast::<gtk::ScrolledWindow>();
    list.is_some_and(|list| {
        let way = list.vadjustment();
        way.value() + way.page_size() < way.upper() - 1.0
    })
}

/// A list that rolls shows a part of its lines only.
fn is_in_sight(one: &gtk::Widget, place: &Point) -> bool {
    let mut whole = one.parent();
    while let Some(part) = whole {
        let at = one.compute_point(&part, place);
        let is_inside = at.is_some_and(|at| part.contains(at.x().into(), at.y().into()));
        if !is_inside && part.overflow() == gtk::Overflow::Hidden {
            return false;
        }
        whole = part.parent();
    }
    true
}

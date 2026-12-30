// SPDX-License-Identifier: MIT OR Apache-2.0
//! The way of the news from the thread that listens to a reader to the thread of the window.

use std::sync::mpsc::sync_channel;
use std::sync::{Arc, Mutex, PoisonError};

use gtk::{gdk, glib};

/// So many news may be on their way. Then the thread that listens waits, and with it the
/// reader, so one that never stops talking cannot fill the memory.
pub const MOST: usize = 64;

/// A function for the listening thread that has `hear` called on the thread of the window, in
/// the same order.
///
/// News are heard before the window draws. Their places are free again only after it had the
/// time to draw, so news without an end cannot keep it from that.
pub fn passed_on<T: Send + 'static>(
    hear: impl Fn(T) + Clone + Send + 'static,
) -> impl Fn(T) + Send + 'static {
    let (take, taken) = sync_channel(MOST);
    let taken = Arc::new(Mutex::new(taken));
    let drawing = glib::Priority::from(gdk::PRIORITY_REDRAW as i32);
    move |news| {
        // It cannot fail, as the other end lives as long as this function.
        let _ = take.send(());
        let (hear, taken, mut news) = (hear.clone(), Arc::clone(&taken), Some(news));
        glib::idle_add_full(glib::Priority::DEFAULT, move || {
            news.take().into_iter().for_each(&hear);
            let taken = Arc::clone(&taken);
            glib::idle_add_full(drawing, move || {
                let _ = taken
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .try_recv();
                glib::ControlFlow::Break
            });
            glib::ControlFlow::Break
        });
    }
}

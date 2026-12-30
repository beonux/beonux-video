// SPDX-License-Identifier: MIT OR Apache-2.0
//! The way of the news from the thread that listens to a reader to the thread of the window.

use std::sync::mpsc::sync_channel;
use std::sync::{Arc, Mutex, PoisonError};

use gtk::glib;

/// So many news may wait for the window. Then the thread that listens waits too, and with it
/// the reader, so one that never stops talking cannot fill the memory.
pub const MOST: usize = 64;

/// A function for the listening thread that has `hear` called on the thread of the window, in
/// the same order. Drawing goes first, so the window never stands still.
pub fn passed_on<T: Send + 'static>(
    hear: impl Fn(T) + Clone + Send + 'static,
) -> impl Fn(T) + Send + 'static {
    let (put, waiting) = sync_channel(MOST);
    let waiting = Arc::new(Mutex::new(waiting));
    move |news| {
        // It cannot fail, as the other end lives as long as this function.
        let _ = put.send(news);
        let (hear, waiting) = (hear.clone(), Arc::clone(&waiting));
        glib::idle_add_once(move || {
            let waiting = waiting.lock().unwrap_or_else(PoisonError::into_inner);
            let news = waiting.try_recv();
            drop(waiting);
            news.into_iter().for_each(hear);
        });
    }
}

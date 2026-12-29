// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether a film still moves.
//!
//! The parts of GStreamer wait for each other, and a damaged film can make them wait for
//! ever. So everything that moves is counted, and who waits for the window or for the disk
//! says so.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;

/// What moved, and how many wait for somebody else.
#[derive(Clone, Debug, Default)]
pub struct Life(Arc<(AtomicU64, AtomicU32)>);

impl Life {
    /// Something moved.
    pub fn step(&self) {
        self.0 .0.fetch_add(1, Ordering::SeqCst);
    }

    /// Do something that may wait for the window or the disk as long as they like.
    pub fn wait_for<T>(&self, work: impl FnOnce() -> T) -> T {
        self.0 .1.fetch_add(1, Ordering::SeqCst);
        let done = work();
        // First the step, so that nobody sees neither.
        self.step();
        self.0 .1.fetch_sub(1, Ordering::SeqCst);
        done
    }

    /// Whether nothing moved since `last` was seen here, and nobody waits.
    pub fn is_still(&self, last: &mut u64) -> bool {
        let waits = self.0 .1.load(Ordering::SeqCst) > 0;
        let now = self.0 .0.load(Ordering::SeqCst);
        std::mem::replace(last, now) == now && !waits
    }
}

#[cfg(test)]
mod tests {
    use super::Life;

    #[test]
    fn nothing_that_moved_is_still() {
        let (life, mut last) = (Life::default(), 0);
        assert!(life.is_still(&mut last));
        life.step();
        assert!(!life.is_still(&mut last));
        assert!(life.is_still(&mut last));
    }

    #[test]
    fn who_waits_for_the_window_is_not_still() {
        let (life, mut last) = (Life::default(), 0);
        let seen = life.wait_for(|| {
            life.is_still(&mut last);
            life.is_still(&mut last)
        });
        assert!(!seen);
        assert!(!life.is_still(&mut last), "the end of the work is a step");
        assert!(life.is_still(&mut last));
    }
}

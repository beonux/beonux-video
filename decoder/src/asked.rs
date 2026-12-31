// SPDX-License-Identifier: MIT OR Apache-2.0
//! A sink that can be asked whether it is at its end.
//!
//! GStreamer says it once, and to nobody while the sink just changes its state.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use gst::glib::WeakRef;
use gst::prelude::*;
use gst_app::AppSink;

/// One sink that the end of the film waits for.
#[derive(Debug)]
pub struct Asked {
    sink: WeakRef<AppSink>,
    /// Its number among the sinks of the film.
    pub number: usize,
    now: Arc<AtomicU32>,
}

impl Asked {
    /// `now`: the turn that comes out of it.
    pub fn new(sink: &AppSink, number: usize, now: &Arc<AtomicU32>) -> Self {
        Self {
            sink: sink.downgrade(),
            number,
            now: Arc::clone(now),
        }
    }

    /// The turn that comes out of it now.
    pub fn turn(&self) -> u32 {
        self.now.load(Ordering::SeqCst)
    }

    /// Whether it runs and is at its end. GStreamer says of a sink that has not begun yet that
    /// it is at its end too.
    pub fn is_over(&self) -> bool {
        let runs = |sink: &AppSink| sink.current_state() >= gst::State::Paused;
        let sink = self.sink.upgrade();
        sink.is_some_and(|sink| runs(&sink) && sink.is_eos())
    }
}

#[cfg(test)]
mod tests {
    use beonux_common::handover::Event;

    use super::*;
    use crate::sink::{Sink, Turns};
    use crate::support::pair;

    #[test]
    fn a_sink_that_did_not_say_its_end_is_asked() {
        gst::init().unwrap();
        let (mut window, out) = pair();
        let turns = Turns::new(0, Some(0));
        turns.expect(1);
        let way = gst::parse::launch("audiotestsrc num-buffers=3 ! appsink name=out").unwrap();
        let way = way.downcast::<gst::Pipeline>().unwrap();
        let sink = way.by_name("out").and_downcast::<AppSink>().unwrap();
        Sink::new(&turns).ask(&sink);
        assert!(!turns.catch_up(0, &out.reader), "it has not even begun");
        way.set_state(gst::State::Playing).unwrap();
        while sink.pull_sample().is_ok() {}
        assert!(!turns.is_over(0), "nobody said it");
        assert!(turns.catch_up(0, &out.reader) && turns.is_over(0));
        assert!(!turns.catch_up(0, &out.reader), "it is told once");
        way.set_state(gst::State::Null).unwrap();
        assert!(matches!(window.hear().unwrap(), Event::End));
    }
}

// SPDX-License-Identifier: MIT OR Apache-2.0
//! The parts of GStreamer that a film goes through, and how they are put together.

use std::fs::File;
use std::sync::Arc;

use beonux_common::handover::Reader;
use gst::glib;
use gst::prelude::*;
use gst::{Pipeline, StreamCollection, StreamType};
use gst_app::{AppSink, AppSinkCallbacks};

use crate::film::number;
use crate::life::Life;
use crate::picture::{self, Pictures};
use crate::pipeline::{Choice, Out, BEGUN};
use crate::sink::{Sink, Turns};
use crate::sound::{self, Sounds};
use crate::source::Source;
use crate::text::{self, Words};

type Done<T> = Result<T, glib::BoolError>;

/// The film, what decodes it, and the sinks as soon as its streams are known.
pub fn connected(film: &File, choice: Choice, out: &Out, turns: &Arc<Turns>) -> Done<Pipeline> {
    let pipeline = Pipeline::new();
    let life = turns.life.clone();
    pipeline.connect_deep_element_added(move |_, _, part| {
        leave_unreadable(part);
        leave_room(part);
        watch(part, &life);
    });
    let source = Source::new(film, &turns.life).map_err(|error| glib::bool_error!("{error}"))?;
    let decode = gst::ElementFactory::make("decodebin3").build();
    let added = decode.and_then(|decode| {
        choose(&decode, choice);
        follow(&pipeline, &decode, choice, out, turns);
        let parts = [source.upcast(), decode];
        let added = pipeline.add_many(&parts);
        added.and_then(|()| gst::Element::link_many(&parts))
    });
    added.map(|()| pipeline)
}

/// New parts of these names, in this order.
fn made(names: &[&str]) -> Done<Vec<gst::Element>> {
    let parts = names
        .iter()
        .map(|name| gst::ElementFactory::make(name).build());
    parts.collect()
}

/// Add a sink for each stream that comes out of the decoder.
fn follow(into: &Pipeline, decode: &gst::Element, choice: Choice, out: &Out, turns: &Arc<Turns>) {
    let (into, out, turns) = (into.downgrade(), out.clone(), Arc::clone(turns));
    decode.connect_pad_added(move |_, pad| {
        // When a part cannot be linked, GStreamer says so itself.
        let _ = into.upgrade().map(|into| match pad.name().get(..5) {
            Some("video") => add_pictures(&into, pad, choice, &out, &turns),
            Some("text_") => add_text(&into, pad, &out, &turns),
            _ => add_sound(&into, pad, &out, &turns),
        });
    });
}

/// Have only these streams decoded.
fn choose(decode: &gst::Element, choice: Choice) {
    decode.connect("select-stream", false, move |values| {
        let all = values[1].get::<StreamCollection>().ok();
        let both = all.zip(values[2].get::<gst::Stream>().ok());
        both.map(|(all, stream)| i32::from(is_wanted(&all, &stream, choice)).to_value())
    });
}

/// The first pictures, unless it is a song, the chosen sound and the chosen subtitles. Nothing
/// else is decoded.
pub fn is_wanted(all: &StreamCollection, stream: &gst::Stream, choice: Choice) -> bool {
    let is = |kind, wanted| {
        stream.stream_type().contains(kind) && number(all, stream, kind) == Some(wanted)
    };
    !choice.is_song && is(StreamType::VIDEO, 0)
        || is(StreamType::AUDIO, choice.sound)
        || choice
            .subtitles
            .is_some_and(|number| is(StreamType::TEXT, number))
}

/// Give the streams that nobody chose room for a gap in the times of the film. They wait until
/// the others have come to their time, and with less room they would keep the others out.
fn leave_room(part: &gst::Element) {
    if part
        .factory()
        .is_some_and(|made| made.name() == "multiqueue")
    {
        part.set_property(
            "unlinked-cache-time",
            gst::ClockTime::from_seconds(24 * 3600),
        );
    }
}

/// Count what a decoder takes in. After a jump it may read for long before a picture comes out.
fn watch(part: &gst::Element, life: &Life) {
    let decodes = part
        .factory()
        .is_some_and(|made| made.has_type(gst::ElementFactoryType::DECODER));
    let Some(pad) = part.static_pad("sink").filter(|_| decodes) else {
        return;
    };
    let life = life.clone();
    pad.add_probe(gst::PadProbeType::BUFFER, move |_, _| {
        life.step();
        gst::PadProbeReturn::Ok
    });
}

/// Have the part that takes a film apart leave a stream alone that nothing here can read.
/// GStreamer would look for a form that some decoder takes, find none, and give up the film.
fn leave_unreadable(part: &gst::Element) {
    if part.factory().is_none_or(|made| made.name() != "parsebin") {
        return;
    }
    part.connect("autoplug-continue", false, |values| {
        let caps = values[2].get::<gst::Caps>().ok();
        caps.map(|caps| (!is_unreadable(&caps)).to_value())
    });
}

/// These are pictures or sound, and there is neither a decoder for them nor a part that
/// finds more streams in them.
pub fn is_unreadable(caps: &gst::Caps) -> bool {
    let kind = gst::ElementFactoryType::DECODER | gst::ElementFactoryType::DEMUXER;
    // What is raw needs no decoder.
    let plays = caps.structure(0).is_some_and(|first| {
        let name = first.name();
        ["audio/", "video/"]
            .iter()
            .any(|kind| name.starts_with(kind))
            && !name.ends_with("/x-raw")
    });
    let takes = |part: &gst::ElementFactory| {
        part.static_pad_templates()
            .iter()
            .any(|pad| pad.direction() == gst::PadDirection::Sink && pad.caps().can_intersect(caps))
    };
    // Those of a lower rank are never chosen. Some of them say that they take everything.
    plays
        && !gst::ElementFactory::factories_with_type(kind, gst::Rank::MARGINAL)
            .iter()
            .any(takes)
}

/// A sink of this name that takes `caps`, and gives each sample to `hand`.
fn sink(
    name: &str,
    caps: &gst::Caps,
    shared: &Sink,
    reader: &Reader,
    mut hand: impl FnMut(&gst::Sample) -> Option<()> + Send + 'static,
) -> AppSink {
    let (ending, reader) = (shared.clone(), reader.clone());
    let (beginning, life) = (shared.clone(), shared.life().clone());
    let callbacks = AppSinkCallbacks::builder()
        .new_preroll(move |sink| {
            begin(sink, &beginning);
            Ok(gst::FlowSuccess::Ok)
        })
        .new_sample(move |sink| take(sink, &life, &mut hand))
        .eos(move |_| ending.end(&reader))
        // The rows of a picture may be longer than the picture is wide.
        .propose_allocation(|_, query| {
            query.add_allocation_meta::<gst_video::VideoMeta>(None);
            true
        })
        .build();
    let sink = AppSink::builder()
        .name(name)
        .caps(caps)
        .sync(false)
        .max_buffers(1)
        .callbacks(callbacks)
        .build();
    let pad = sink.static_pad("sink");
    pad.iter().for_each(|pad| shared.follow(pad));
    shared.ask(&sink);
    sink
}

/// Give the next sample to `hand`.
fn take(
    sink: &AppSink,
    life: &Life,
    hand: impl FnOnce(&gst::Sample) -> Option<()>,
) -> Result<gst::FlowSuccess, gst::FlowError> {
    let sample = sink.pull_sample().map_err(|_| gst::FlowError::Flushing);
    sample.and_then(|sample| {
        let done = life.wait_for(|| hand(&sample));
        done.map(|()| gst::FlowSuccess::Ok)
            .ok_or(gst::FlowError::Error)
    })
}

/// The first piece is there: remember its time, and say so.
fn begin(sink: &AppSink, shared: &Sink) {
    let first = sink.pull_preroll();
    first.iter().for_each(|sample| shared.begin(sample));
    let begun = gst::Structure::new_empty(BEGUN);
    let _ = sink.post_message(gst::message::Application::new(begun));
}

/// Add these parts, one behind the other, behind `pad`.
fn add(into: &Pipeline, pad: &gst::Pad, parts: &[gst::Element]) -> Done<()> {
    let first = parts.first().and_then(|part| part.static_pad("sink"));
    let first = first.ok_or_else(|| glib::bool_error!("no way in"))?;
    let added = into.add_many(parts);
    let linked = added.and_then(|()| gst::Element::link_many(parts));
    let mut last_first = parts.iter().rev();
    let ready = linked.and_then(|()| last_first.try_for_each(ElementExt::sync_state_with_parent));
    ready.and_then(|()| {
        let way_in = pad.link(&first).map(drop);
        way_in.map_err(|error| glib::bool_error!("{error}"))
    })
}

fn add_pictures(
    into: &Pipeline,
    pad: &gst::Pad,
    choice: Choice,
    out: &Out,
    turns: &Arc<Turns>,
) -> Done<()> {
    let shared = Sink::new(turns);
    let mut pictures = Pictures {
        reader: out.reader.clone(),
        cards: Arc::clone(&out.cards),
        sink: shared.clone(),
        size: out.size,
    };
    let caps = if choice.copies {
        picture::copies()
    } else {
        picture::any()
    };
    let sink = sink("pictures", &caps, &shared, &out.reader, move |sample| {
        pictures.hand(sample)
    });
    // It lets pictures pass that the window can show already, also on the graphics card.
    let parts = made(&["videoconvert"]);
    parts.and_then(|parts| add(into, pad, &[&parts[..], &[sink.upcast()]].concat()))
}

fn add_sound(into: &Pipeline, pad: &gst::Pad, out: &Out, turns: &Arc<Turns>) -> Done<()> {
    let shared = Sink::new(turns);
    let mut sounds = Sounds {
        reader: out.reader.clone(),
        sink: shared.clone(),
        size: out.size,
    };
    let sink = sink(
        "sound",
        &sound::caps(),
        &shared,
        &out.reader,
        move |sample| sounds.hand(sample),
    );
    // The second one gives another speed with voices as high as before.
    let parts = made(&["audioconvert", "scaletempo"]);
    parts.and_then(|parts| add(into, pad, &[&parts[..], &[sink.upcast()]].concat()))
}

/// Subtitles come one by one, with nothing for minutes. So no other sink waits for this one.
fn add_text(into: &Pipeline, pad: &gst::Pad, out: &Out, turns: &Arc<Turns>) -> Done<()> {
    let shared = Sink::beside(turns);
    let life = shared.life().clone();
    let words = Words {
        reader: out.reader.clone(),
        sink: shared.clone(),
    };
    let callbacks = AppSinkCallbacks::builder()
        .new_sample(move |sink| take(sink, &life, |sample| words.hand(sample)));
    let sink = AppSink::builder()
        .name("subtitles")
        .caps(&text::caps())
        .sync(false)
        .async_(false)
        .callbacks(callbacks.build())
        .build();
    let way_in = sink.static_pad("sink");
    way_in.iter().for_each(|pad| shared.follow(pad));
    add(into, pad, &[sink.upcast()])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_sound_needs_no_decoder() {
        gst::init().unwrap();
        let of = |name: &str| is_unreadable(&gst::Caps::builder(name).build());
        assert!(!of("audio/x-raw") && !of("video/x-raw"));
        assert!(of("audio/x-nobody-knows") && !of("text/x-raw"));
    }

    #[test]
    fn parts_that_do_not_fit_are_not_added() {
        gst::init().unwrap();
        let into = Pipeline::new();
        let from = gst::ElementFactory::make("audiotestsrc").build().unwrap();
        let pictures = gst::ElementFactory::make("videoconvert").build().unwrap();
        into.add(&from).unwrap();
        let pad = from.static_pad("src").unwrap();
        assert!(add(&into, &pad, &[]).is_err(), "there is no way in");
        assert!(add(&into, &pad, &[pictures]).is_err(), "it takes no sound");
    }
}

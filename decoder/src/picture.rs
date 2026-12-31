// SPDX-License-Identifier: MIT OR Apache-2.0
//! The pictures of a film.

use std::os::fd::{BorrowedFd, RawFd};
use std::sync::{Arc, Mutex, PoisonError};

use beonux_common::handover::card::{Card, Plane};
use beonux_common::handover::words::{Part, Picture, Piece, Points};
use beonux_common::handover::{Cards, Reader, Room, Shown};
use beonux_video::ask::{Trouble, COPY, TROUBLE};
use gst_video::prelude::*;
use gst_video::{
    VideoColorRange, VideoColorimetry, VideoFormat, VideoFrameRef, VideoInfo, VideoInfoDmaDrm,
};

use crate::sink::Sink;

/// So many places stay free for the sound.
pub const SPARE: u8 = 2;

/// The pictures in memory that the window can show.
pub fn copies() -> gst::Caps {
    let formats = [VideoFormat::Nv12, VideoFormat::P01010le, VideoFormat::I420];
    gst_video::VideoCapsBuilder::new()
        .format_list(formats)
        .build()
}

/// Those on the graphics card first, then the others.
pub fn any() -> gst::Caps {
    let mut caps = gst::Caps::builder("video/x-raw")
        .features(["memory:DMABuf"])
        .field("format", "DMA_DRM")
        .build();
    caps.merge(copies());
    caps
}

/// Hands over the pictures of a film, in places of `size` bytes.
pub struct Pictures {
    pub reader: Reader,
    pub cards: Arc<Mutex<Cards>>,
    pub sink: Sink,
    pub size: usize,
}

impl Pictures {
    /// Hand over a picture. Nothing when it cannot be shown, or when the window is gone.
    pub fn hand(&mut self, sample: &gst::Sample) -> Option<()> {
        let Some((turn, time)) = self.sink.place(sample) else {
            return Some(());
        };
        let (buffer, caps) = sample.buffer().zip(sample.caps())?;
        if !gst_video::is_dma_drm_caps(caps) {
            return self.copy(buffer, caps, turn, time);
        }
        match self.stay(sample, (buffer, caps), turn, time)? {
            Shown::Copy => self.reader.note(turn, COPY, 0).ok(),
            _ => Some(()),
        }
    }

    /// Leave the picture on the graphics card and tell the window where it is.
    fn stay(
        &self,
        sample: &gst::Sample,
        (buffer, caps): (&gst::BufferRef, &gst::CapsRef),
        turn: u32,
        time: u64,
    ) -> Option<Shown> {
        let Some(card) = card(caps, buffer) else {
            return Some(Shown::Copy);
        };
        let memory = buffer.peek_memory(0);
        let number = open_file(memory)?;
        // SAFETY: the sample owns the open file, and it lives longer than this borrow.
        #[allow(unsafe_code)]
        let file = unsafe { BorrowedFd::borrow_raw(number) };
        let mut cards = self.cards.lock().unwrap_or_else(PoisonError::into_inner);
        cards.show(turn, &card, file, sample.clone(), time).ok()
    }

    /// Copy the picture into a free place. When the window has begun another turn, it is not
    /// wanted any more.
    fn copy(
        &self,
        buffer: &gst::BufferRef,
        caps: &gst::CapsRef,
        turn: u32,
        time: u64,
    ) -> Option<()> {
        let info = VideoInfo::from_caps(caps).ok()?;
        let (piece, parts) = self.fitting(picture(&info)?, turn)?;
        let frame = VideoFrameRef::from_buffer_ref_readable(buffer, &info).ok()?;
        let Some(mut room) = self.reader.room(turn, SPARE).ok()? else {
            return Some(());
        };
        let mut parts = (0..).zip(parts);
        let written = parts.try_for_each(|(number, part)| write(&mut room, &frame, number, part));
        written.and_then(|()| room.send(piece, time).ok())
    }

    /// The piece and its parts, when a place has room for them. When not, the window hears why.
    fn fitting(&self, picture: Picture, turn: u32) -> Option<(Piece, [Part; 3])> {
        let piece = Piece::Picture(picture);
        let (bytes, parts) = piece.bytes().zip(picture.parts())?;
        let fits = bytes <= self.size;
        if !fits {
            // GStreamer tells of a failure after this. The window goes by the first word.
            let _ = self.reader.note(turn, TROUBLE, Trouble::Large.number());
        }
        fits.then_some((piece, parts))
    }
}

/// The open file of a buffer on the graphics card.
#[cfg(target_os = "linux")]
fn open_file(memory: &gst::MemoryRef) -> Option<RawFd> {
    let memory = memory.downcast_memory_ref::<gst_allocators::DmaBufMemory>();
    memory.map(|memory| memory.fd())
}

/// Only Linux has open files for them. Elsewhere GStreamer gives copies from the start.
#[cfg(not(target_os = "linux"))]
fn open_file(_: &gst::MemoryRef) -> Option<RawFd> {
    None
}

/// Write one part of a picture, its light or its colours. In GStreamer its rows may be longer.
fn write(
    room: &mut Room,
    frame: &VideoFrameRef<&gst::BufferRef>,
    number: u32,
    part: Part,
) -> Option<()> {
    if part.rows == 0 {
        return Some(());
    }
    let row = frame.plane_stride().get(number as usize);
    let row = row.and_then(|&row| usize::try_from(row).ok());
    let (from, row) = frame.plane_data(number).ok().zip(row)?;
    let places = (part.start..).step_by(part.row);
    let mut rows = places.zip(from.chunks(row)).take(part.rows);
    rows.try_for_each(|(place, from)| {
        let from = from.get(..part.row);
        from.and_then(|from| room.write(place, from).ok())
    })
}

/// How the window knows this format. Nothing for one that is not in [`copies`].
fn points(format: VideoFormat) -> Option<Points> {
    match format {
        VideoFormat::Nv12 => Some(Points::Nv12),
        VideoFormat::P01010le => Some(Points::P010),
        VideoFormat::I420 => Some(Points::I420),
        _ => None,
    }
}

/// The colours as the numbers of ITU-T H.273, and whether they use the full range.
fn colours(meant: &VideoColorimetry) -> [u8; 4] {
    let number = |number: u32| u8::try_from(number).unwrap_or(2);
    [
        number(meant.primaries().to_iso()),
        number(meant.transfer().to_iso()),
        number(meant.matrix().to_iso()),
        u8::from(meant.range() == VideoColorRange::Range0_255),
    ]
}

/// The picture with rows as short as they can be.
fn picture(info: &VideoInfo) -> Option<Picture> {
    let pairs = info.width().checked_next_multiple_of(2);
    let (points, pairs) = points(info.format()).zip(pairs)?;
    Some(Picture {
        points,
        width: info.width(),
        height: info.height(),
        row: if points == Points::P010 {
            pairs * 2
        } else {
            pairs
        },
        colours: colours(&info.colorimetry()),
    })
}

/// The picture of a buffer on the graphics card. Nothing when the window does not know its
/// form, or when it is in more than one piece.
fn card(caps: &gst::CapsRef, buffer: &gst::BufferRef) -> Option<Card> {
    let form = VideoInfoDmaDrm::from_caps(caps).ok()?;
    let format = gst_video::dma_drm_fourcc_to_format(form.fourcc()).ok();
    let points = format.and_then(points)?;
    let meta = buffer.meta::<gst_video::VideoMeta>()?;
    if buffer.n_memory() != 1 || points == Points::I420 {
        return None;
    }
    let count = u8::try_from(meta.n_planes()).ok();
    let planes = planes(meta.offset(), meta.stride());
    count.zip(planes).map(|(count, planes)| Card {
        points,
        width: form.width(),
        height: form.height(),
        order: form.modifier(),
        count,
        planes,
        colours: colours(&form.colorimetry()),
    })
}

/// Where the parts of a picture begin in its buffer, and how long their rows are.
fn planes(starts: &[usize], rows: &[i32]) -> Option<[Plane; 4]> {
    let mut planes = [Plane::default(); 4];
    for (plane, (&start, &row)) in planes.iter_mut().zip(starts.iter().zip(rows)) {
        *plane = Plane {
            start: u32::try_from(start).ok()?,
            row: u32::try_from(row).ok()?,
        };
    }
    Some(planes)
}

#[cfg(test)]
mod tests {
    use std::io::{Seek, Write};
    use std::os::fd::OwnedFd;

    use beonux_common::handover::{Event, Window};
    use gst_allocators::prelude::*;

    use super::*;
    use crate::pipeline::Out;
    use crate::sink::Turns;
    use crate::support::{next_note, next_piece, pair, sample, wait_for_the_end};

    fn pictures() -> (Window, Pictures) {
        let (window, out) = pair();
        let sink = Sink::new(&Turns::new(0, Some(0)));
        let Out {
            reader,
            cards,
            size,
        } = out;
        let pictures = Pictures {
            reader,
            cards,
            sink,
            size,
        };
        (window, pictures)
    }

    fn form(format: &str) -> gst::Caps {
        let video = gst::Caps::builder("video/x-raw").field("format", format);
        let video = video.field("width", 16).field("height", 8);
        video.field("framerate", gst::Fraction::new(25, 1)).build()
    }

    /// A picture on a graphics card, as the driver describes it. Its buffer is a file.
    fn on_a_card(kind: &str, pieces: usize) -> gst::Sample {
        let caps = gst::Caps::builder("video/x-raw")
            .features(["memory:DMABuf"])
            .field("format", "DMA_DRM")
            .field("drm-format", kind)
            .field("width", 16)
            .field("height", 8)
            .field("framerate", gst::Fraction::new(25, 1))
            .build();
        let mut buffer = gst::Buffer::new();
        let into = buffer.get_mut().unwrap();
        into.set_pts(gst::ClockTime::from_mseconds(200));
        for _ in 0..pieces {
            let name = std::env::temp_dir().join(format!("beonux-card-{:?}", into.as_ptr()));
            let mut file = std::fs::File::options()
                .read(true)
                .write(true)
                .create(true)
                .truncate(true)
                .open(&name)
                .unwrap();
            std::fs::remove_file(name).unwrap();
            file.write_all(&[7; 192]).unwrap();
            file.rewind().unwrap();
            let cards = gst_allocators::DmaBufAllocator::new();
            // SAFETY: the file is open and belongs to the memory from now on.
            #[allow(unsafe_code)]
            let memory = unsafe { cards.alloc_dmabuf(OwnedFd::from(file), 192) };
            into.append_memory(memory.unwrap());
        }
        let (flags, format) = (gst_video::VideoFrameFlags::empty(), VideoFormat::Nv12);
        gst_video::VideoMeta::add_full(into, flags, format, 16, 8, &[0, 128], &[16, 16]).unwrap();
        let mut part = gst::FormattedSegment::<gst::ClockTime>::new();
        part.set_start(gst::ClockTime::ZERO);
        gst::Sample::builder()
            .caps(&caps)
            .buffer(&buffer)
            .segment(&part)
            .build()
    }

    #[test]
    fn a_picture_is_copied_row_by_row() {
        let (mut window, mut pictures) = pictures();
        for (kind, length) in [("NV12", 192), ("I420", 192), ("P010_10LE", 384)] {
            let bytes: Vec<u8> = (0..length).map(|number| number as u8).collect();
            let given = sample(&form(kind), bytes.clone(), Some(140));
            pictures.hand(&given).unwrap();
            let (held, time) = next_piece(&mut window);
            assert_eq!((held.bytes(), time), (length, 140_000_000), "{kind}");
            let mut seen = vec![0; length];
            held.copy(&mut seen);
            assert_eq!(seen, bytes, "{kind}");
        }
    }

    #[test]
    fn copied_pictures_leave_places_for_the_sound() {
        let (mut window, mut pictures) = pictures();
        let given = sample(&form("NV12"), vec![0; 192], Some(200));
        for _ in 0..4 {
            pictures.hand(&given).unwrap();
        }
        let held: Vec<_> = (0..4).map(|_| next_piece(&mut window)).collect();
        let reader = pictures.reader.clone();
        let next = std::thread::spawn(move || pictures.hand(&given));
        assert!(reader.room_for_sound(0, SPARE).unwrap().is_some());
        std::thread::sleep(std::time::Duration::from_millis(50));
        assert!(!next.is_finished(), "the last two places are not its own");
        drop(held);
        assert_eq!(next.join().unwrap(), Some(()));
    }

    #[test]
    fn a_picture_before_the_wanted_place_is_left_out() {
        let (mut window, mut pictures) = pictures();
        let early = sample(&form("NV12"), vec![0; 192], Some(60));
        assert_eq!(pictures.hand(&early), Some(()));
        pictures.reader.end(0).unwrap();
        assert!(matches!(window.hear().unwrap(), Event::End));
    }

    #[test]
    fn a_picture_of_an_old_turn_is_left_out() {
        let (window, pictures) = pictures();
        window.remote().new_turn(1, 0).unwrap();
        let given = sample(&form("NV12"), vec![0; 192], Some(140));
        wait_for_the_end(&pictures.reader);
        let (buffer, caps) = given.buffer().zip(given.caps()).unwrap();
        assert_eq!(pictures.copy(buffer, caps, 0, 140), Some(()));
    }

    #[test]
    fn a_picture_that_the_window_does_not_know_is_not_copied() {
        let (_window, mut pictures) = pictures();
        let given = sample(&form("RGB"), vec![0; 384], Some(140));
        assert_eq!(pictures.hand(&given), None);
        pictures.size = 191;
        let given = sample(&form("NV12"), vec![0; 192], Some(140));
        assert_eq!(pictures.hand(&given), None, "it is one byte too large");
    }

    #[test]
    fn a_picture_that_is_not_whole_is_not_handed_over() {
        let (_window, mut pictures) = pictures();
        let buffer = gst::Buffer::from_slice([0; 16]);
        let given = gst::Sample::builder().buffer(&buffer).build();
        assert_eq!(pictures.hand(&given), None, "it has no form");
        let wide = gst::Caps::builder("video/x-raw").field("format", "NV12");
        let wide = wide.field("width", 70_000).field("height", 8).build();
        let sound = gst::Caps::new_empty_simple("audio/x-raw");
        for caps in [form("NV12"), wide, sound] {
            let given = sample(&caps, vec![0; 16], None);
            assert_eq!(pictures.hand(&given), None, "{caps}");
        }
        let of_card = on_a_card("NV12", 1);
        let of_card = &of_card.caps_owned().unwrap();
        let mut plain = gst::Buffer::from_slice([0; 192]);
        let (flags, format) = (gst_video::VideoFrameFlags::empty(), VideoFormat::Nv12);
        let into = plain.get_mut().unwrap();
        assert!(
            card(of_card, into).is_none(),
            "nobody says where its parts are"
        );
        gst_video::VideoMeta::add_full(into, flags, format, 16, 8, &[0, 128], &[16, 16]).unwrap();
        let bare = gst::Caps::new_empty_simple("video/x-raw");
        assert!(card(&bare, into).is_none(), "it is of no form");
        let given = gst::Sample::builder().buffer(&plain);
        let given = given.caps(of_card).build();
        assert_eq!(pictures.hand(&given), None, "it is not on a card");
    }

    #[test]
    fn a_picture_for_a_window_that_is_gone_is_an_end() {
        let (window, mut pictures) = pictures();
        drop(window);
        wait_for_the_end(&pictures.reader);
        let given = sample(&form("NV12"), vec![0; 192], Some(140));
        assert_eq!(pictures.hand(&given), None);
    }

    #[test]
    fn a_part_that_a_picture_does_not_have_is_not_written() {
        let (_window, pictures) = pictures();
        let given = sample(&form("NV12"), vec![0; 192], None);
        let info = VideoInfo::from_caps(given.caps().unwrap()).unwrap();
        let frame = VideoFrameRef::from_buffer_ref_readable(given.buffer().unwrap(), &info);
        let mut room = pictures.reader.room(0, 0).unwrap().unwrap();
        let [part, ..] = picture(&info).unwrap().parts().unwrap();
        assert_eq!(write(&mut room, &frame.unwrap(), 9, part), None);
        assert!(planes(&[usize::MAX], &[16]).is_none());
        assert!(planes(&[0], &[-16]).is_none(), "its rows go backwards");
    }

    /// The films of the tests show this with real buffers, where there is a graphics chip.
    #[test]
    fn a_picture_on_the_card_is_handed_over_as_it_is() {
        let (mut window, mut pictures) = pictures();
        pictures.hand(&on_a_card("NV12", 1)).unwrap();
        // It came, and the window saw that this is a file and no buffer of a card.
        assert_eq!(window.hear().unwrap_err().kind(), std::io::ErrorKind::Other);
    }

    #[test]
    fn copies_are_asked_for_when_the_window_cannot_show_the_card() {
        for (kind, pieces) in [("NV12", 2), ("YU12", 1), ("XR24", 1)] {
            let (mut window, mut pictures) = pictures();
            pictures.hand(&on_a_card(kind, pieces)).unwrap();
            assert_eq!(next_note(&mut window), (COPY, 0), "{kind}");
        }
        let (mut window, mut pictures) = pictures();
        pictures.hand(&on_a_card("NV12", 2)).unwrap();
        let copy = sample(&form("NV12"), vec![0; 192], Some(140));
        pictures.hand(&copy).unwrap();
        let (held, _) = next_piece(&mut window);
        assert_eq!(held.bytes(), 192, "the decoder sends copies from there on");
    }
}

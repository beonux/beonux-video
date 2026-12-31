// SPDX-License-Identifier: MIT OR Apache-2.0
//! Pictures of a film as GTK draws them.

#[cfg(target_os = "linux")]
use std::os::fd::AsRawFd;
#[cfg(target_os = "linux")]
use std::sync::{Arc, Mutex, PoisonError};

use beonux_common::handover::words::{self, Part, Points};
use beonux_common::handover::{Held, HeldCard};
use gtk::{gdk, glib};

use crate::line::Picture;

/// A picture for GTK. Nothing when it cannot be shown. For one on the graphics card that means
/// that the window asks for copies.
pub fn texture(picture: Picture, display: &gdk::Display) -> Option<gdk::Texture> {
    match picture {
        Picture::Card(held) => on_card(held, display),
        Picture::Copy(held, form) => copied(&held, form),
    }
}

/// What the numbers of a film say about its colours, or what most films of this height mean
/// when they say nothing.
pub fn colours([primaries, transfer, matrix, full]: [u8; 4], height: u32) -> gdk::ColorState {
    /// Not said, in the tables of ITU-T H.273.
    const SILENT: u8 = 2;
    // Television in high definition uses BT.709, and older films BT.601.
    let usual = if height > 576 { 1 } else { 6 };
    let said = |number, usual| u32::from(if number == SILENT { usual } else { number });
    let numbers = gdk::CicpParams::new();
    numbers.set_color_primaries(said(primaries, usual));
    numbers.set_transfer_function(said(transfer, 1));
    numbers.set_matrix_coefficients(said(matrix, usual));
    numbers.set_range(if full == 1 {
        gdk::CicpRange::Full
    } else {
        gdk::CicpRange::Narrow
    });
    // GTK knows all that the hand-over lets through, and a test asks it.
    let known = numbers.build_color_state();
    known.unwrap_or(gdk::ColorState::srgb())
}

/// Only Linux shares such a buffer. Elsewhere the window asks for copies.
#[cfg(not(target_os = "linux"))]
fn on_card(_: HeldCard, _: &gdk::Display) -> Option<gdk::Texture> {
    None
}

/// Draw from the buffer of the decoder. It gets the buffer back when GTK is done with it.
#[cfg(target_os = "linux")]
fn on_card(held: HeldCard, display: &gdk::Display) -> Option<gdk::Texture> {
    let card = held.card();
    // The hand-over lets no card through whose form has no name, and GTK refuses 0.
    let form = card.fourcc().unwrap_or_default();
    let mut builder = gdk::DmabufTextureBuilder::new()
        .set_display(display)
        .set_width(card.width)
        .set_height(card.height)
        .set_fourcc(form)
        .set_modifier(card.order)
        .set_n_planes(card.count.into())
        .set_color_state(Some(&colours(card.colours, card.height)));
    for (number, plane) in (0..u32::from(card.count)).zip(card.planes) {
        builder = builder
            .set_offset(number, plane.start)
            .set_stride(number, plane.row);
        builder = with_file(builder, number, &held);
    }
    // GTK does not call back for a picture that it refuses, so the buffer is dropped here.
    let kept = Arc::new(Mutex::new(Some(held)));
    let given = Arc::clone(&kept);
    let built = build(builder, move || give_back(&given));
    built.inspect_err(|_| give_back(&kept)).ok()
}

#[cfg(target_os = "linux")]
fn give_back(kept: &Mutex<Option<HeldCard>>) {
    drop(kept.lock().unwrap_or_else(PoisonError::into_inner).take());
}

#[cfg(target_os = "linux")]
#[allow(unsafe_code)]
fn with_file(
    builder: gdk::DmabufTextureBuilder,
    plane: u32,
    held: &HeldCard,
) -> gdk::DmabufTextureBuilder {
    // SAFETY: the file is open for as long as `held` lives, and `on_card` keeps it until GTK
    // has let go of the picture.
    unsafe { builder.set_fd(plane, held.file().as_raw_fd()) }
}

#[cfg(target_os = "linux")]
#[allow(unsafe_code)]
fn build(
    builder: gdk::DmabufTextureBuilder,
    release: impl FnOnce() + Send + 'static,
) -> Result<gdk::Texture, glib::Error> {
    // SAFETY: every plane has an open file, a start and a row, as `on_card` sets them for each
    // of the planes that it counts. beonux-common has checked that light and colour lie inside
    // the file, and the driver checks the rest.
    unsafe { builder.build_with_release_func(release) }
}

/// Copy a picture out of the memory, which the decoder may change at any time.
fn copied(held: &Held, picture: words::Picture) -> Option<gdk::Texture> {
    let format = match picture.points {
        Points::Nv12 => Some(gdk::MemoryFormat::G8B8r8420),
        Points::I420 => Some(gdk::MemoryFormat::G8B8R8420),
        Points::P010 => Some(gdk::MemoryFormat::G10x6B10x6r10x6420),
        Points::Bgra => None,
    };
    // A picture with parts is never larger than the hand-over allows, which is far less than GTK.
    let (format, parts) = format.zip(picture.parts())?;
    let mut bytes = vec![0; held.bytes()];
    held.copy(&mut bytes);
    let mut builder = gdk::MemoryTextureBuilder::new()
        .set_bytes(Some(&glib::Bytes::from_owned(bytes)))
        .set_format(format)
        .set_width(picture.width as i32)
        .set_height(picture.height as i32)
        .set_color_state(&colours(picture.colours, picture.height));
    let filled = |(_, part): &(u32, Part)| part.rows > 0;
    for (number, part) in (0..).zip(parts).filter(filled) {
        builder = builder
            .set_offset(number, part.start)
            .set_stride_for_plane(number, part.row);
    }
    Some(builder.build())
}

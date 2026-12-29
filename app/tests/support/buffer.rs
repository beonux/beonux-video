// SPDX-License-Identifier: MIT OR Apache-2.0
//! A buffer like one of a graphics card, made by Linux out of ordinary memory. As in the
//! tests of beonux-common.
#![allow(unsafe_code)]

use std::ffi::{c_char, c_int, c_ulong};
use std::fs::File;
use std::io::{Error, Result};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};

const ALLOW_SEALING: u32 = 2;
const ADD_SEALS: c_int = 1033;
const NOT_SHORTER: c_int = 2;
/// `UDMABUF_CREATE`
const MAKE: c_ulong = 0x4018_7542;

/// `struct udmabuf_create`
#[repr(C)]
struct Wish {
    memory: u32,
    flags: u32,
    start: u64,
    bytes: u64,
}

extern "C" {
    fn memfd_create(name: *const c_char, flags: u32) -> c_int;
    fn fcntl(file: c_int, order: c_int, ...) -> c_int;
    fn ioctl(file: c_int, order: c_ulong, ...) -> c_int;
}

/// The way to such buffers. It fails where Linux has none, or where this person may not use it.
pub fn maker() -> Result<File> {
    File::options().read(true).write(true).open("/dev/udmabuf")
}

/// Make a buffer of `bytes`, a multiple of 4096.
pub fn made(bytes: u64) -> Result<OwnedFd> {
    let maker = maker()?;
    // SAFETY: the name ends with a zero, and the kernel only reads it.
    let number = unsafe { memfd_create(c"beonux-try".as_ptr(), ALLOW_SEALING) };
    assert!(number >= 0, "{}", Error::last_os_error());
    // SAFETY: the kernel has just made this open file, and nobody else has it.
    let memory = unsafe { File::from_raw_fd(number) };
    memory.set_len(bytes)?;
    // SAFETY: only numbers are passed, and the file is open.
    assert_eq!(unsafe { fcntl(number, ADD_SEALS, NOT_SHORTER) }, 0);
    let wish = Wish {
        memory: number as u32,
        flags: 1, // closed when a program starts
        start: 0,
        bytes,
    };
    // SAFETY: the kernel only reads the wish, which has the form it expects.
    let number = unsafe { ioctl(maker.as_raw_fd(), MAKE, &raw const wish) };
    if number < 0 {
        return Err(Error::last_os_error());
    }
    // SAFETY: the kernel has just made this open file, and nobody else has it.
    Ok(unsafe { OwnedFd::from_raw_fd(number) })
}

// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program that the window starts. See the library.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::process::ExitCode;

use beonux_video_decoder::serve::{self, Kind};

fn main() -> ExitCode {
    match serve::run(Kind::Film) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("beonux-video-decoder: {error}");
            ExitCode::FAILURE
        }
    }
}

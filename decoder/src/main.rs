// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program that the window starts. See the library.

use std::process::ExitCode;

use beonux_video_decoder::serve;

fn main() -> ExitCode {
    match serve::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("beonux-video-decoder: {error}");
            ExitCode::FAILURE
        }
    }
}

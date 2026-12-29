// SPDX-License-Identifier: MIT OR Apache-2.0
//! Places in a film, as plain numbers.

use crate::film::Time;

/// Where the film is after `passed` at `percent` of its speed, when it was at `base`. It
/// never goes past `end`.
pub const fn reached(base: Time, passed: Time, percent: u16, end: Time) -> Time {
    let wide = base as u128 + passed as u128 * percent as u128 / 100;
    if wide < end as u128 {
        wide as Time
    } else {
        end
    }
}

/// How long it takes from `base` to `place` at `percent` of the speed, 0 for a place that is
/// over. It is rounded up, so the film is there when the time has passed.
pub const fn wait(base: Time, place: Time, percent: u16) -> Time {
    let wide = (place.saturating_sub(base) as u128 * 100).div_ceil(percent as u128);
    if wide < Time::MAX as u128 {
        wide as Time
    } else {
        Time::MAX
    }
}

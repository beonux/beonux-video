// SPDX-License-Identifier: MIT OR Apache-2.0
//! The one decision that takes a film away from its sound. It needs nothing else, so that
//! Anneal can read this file by itself.

/// Whether the film goes on without its sound. `moves`: more of the sound was heard than
/// before. `was`: the film was alone already. `comes`: some of the sound is there and was not
/// heard yet. `late`: the pictures have waited for as long as they do.
pub(crate) const fn alone(moves: bool, was: bool, comes: bool, late: bool) -> bool {
    !moves & (was | (comes & late))
}

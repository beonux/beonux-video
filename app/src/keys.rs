// SPDX-License-Identifier: GPL-3.0-or-later
//! What each key does.

use gtk::gdk::{Key, ModifierType};

/// What a person asks for with a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deed {
    /// Play, or hold it.
    Toggle,
    /// So many seconds on, or back.
    Jump(i32),
    /// To the start.
    Begin,
    /// Louder by so much, or quieter.
    Louder(i32),
    /// Without sound, or with it again.
    Mute,
    /// One speed faster, or slower.
    Faster(bool),
    /// Full screen, or back.
    Full,
    /// The small player, or back.
    Small,
    /// Back from the full screen and from the small player.
    Leave,
    /// Choose another film.
    Open,
    /// Close the window.
    Close,
    /// Close every window.
    Quit,
    /// Open the user guide.
    Guide,
}

/// The control that has the keys now, as some need a few for themselves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Focus {
    /// None of the two below.
    #[default]
    Film,
    /// A button, which the space bar presses.
    Button,
    /// A line with a knob, which the arrows move.
    Knob,
}

/// What this key does. On Beonux a shortcut has the Super key, as on a Mac, and elsewhere
/// the control key. Both work everywhere.
#[must_use]
pub fn deed(key: Key, held: ModifierType, focus: Focus) -> Option<Deed> {
    let command = ModifierType::CONTROL_MASK | ModifierType::SUPER_MASK | ModifierType::META_MASK;
    if held.contains(ModifierType::ALT_MASK) {
        return None;
    }
    if held.intersects(command) {
        return match key.to_lower() {
            Key::o => Some(Deed::Open),
            Key::w => Some(Deed::Close),
            Key::q => Some(Deed::Quit),
            Key::f => Some(Deed::Full),
            _ => None,
        };
    }
    moves(key)
        .filter(|_| focus != Focus::Knob)
        .or_else(|| presses(key, focus))
}

/// The keys that a line with a knob has for itself.
#[must_use]
pub fn moves(key: Key) -> Option<Deed> {
    match key {
        Key::Left => Some(Deed::Jump(-10)),
        Key::Right => Some(Deed::Jump(10)),
        Key::Up => Some(Deed::Louder(5)),
        Key::Down => Some(Deed::Louder(-5)),
        Key::Home => Some(Deed::Begin),
        _ => None,
    }
}

fn presses(key: Key, focus: Focus) -> Option<Deed> {
    match key.to_lower() {
        Key::space if focus == Focus::Button => None,
        Key::space | Key::k | Key::AudioPlay | Key::AudioPause => Some(Deed::Toggle),
        Key::m => Some(Deed::Mute),
        Key::greater => Some(Deed::Faster(true)),
        Key::less => Some(Deed::Faster(false)),
        other => sizes(other),
    }
}

/// The keys that change the size of the window, and the one for help.
fn sizes(key: Key) -> Option<Deed> {
    match key {
        Key::f | Key::F11 => Some(Deed::Full),
        Key::i => Some(Deed::Small),
        Key::Escape => Some(Deed::Leave),
        Key::F1 => Some(Deed::Guide),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: ModifierType = ModifierType::empty();

    #[test]
    fn every_deed_has_its_key() {
        let keys = [
            (Key::space, Deed::Toggle),
            (Key::K, Deed::Toggle),
            (Key::AudioPlay, Deed::Toggle),
            (Key::Left, Deed::Jump(-10)),
            (Key::Right, Deed::Jump(10)),
            (Key::Up, Deed::Louder(5)),
            (Key::Down, Deed::Louder(-5)),
            (Key::Home, Deed::Begin),
            (Key::m, Deed::Mute),
            (Key::F11, Deed::Full),
            (Key::i, Deed::Small),
            (Key::Escape, Deed::Leave),
            (Key::F1, Deed::Guide),
            (Key::greater, Deed::Faster(true)),
            (Key::less, Deed::Faster(false)),
        ];
        for (key, wanted) in keys {
            assert_eq!(deed(key, NONE, Focus::Film), Some(wanted), "{key:?}");
        }
        assert_eq!(
            deed(Key::Tab, NONE, Focus::Film),
            None,
            "it goes to the next control"
        );
    }

    #[test]
    fn a_shortcut_works_with_either_key() {
        for held in [ModifierType::CONTROL_MASK, ModifierType::SUPER_MASK] {
            for (key, wanted) in [
                (Key::o, Some(Deed::Open)),
                (Key::W, Some(Deed::Close)),
                (Key::q, Some(Deed::Quit)),
                (Key::f, Some(Deed::Full)),
                (Key::space, None),
            ] {
                assert_eq!(deed(key, held, Focus::Film), wanted, "{key:?}");
            }
        }
        let alt = ModifierType::ALT_MASK | ModifierType::SUPER_MASK;
        assert_eq!(
            deed(Key::f, alt, Focus::Film),
            None,
            "this belongs to the desktop"
        );
    }

    #[test]
    fn a_control_keeps_the_keys_it_needs() {
        assert_eq!(deed(Key::space, NONE, Focus::Button), None);
        assert_eq!(deed(Key::Left, NONE, Focus::Button), Some(Deed::Jump(-10)));
        for key in [Key::Left, Key::Right, Key::Up, Key::Down, Key::Home] {
            assert_eq!(deed(key, NONE, Focus::Knob), None, "{key:?}");
        }
        assert_eq!(deed(Key::space, NONE, Focus::Knob), Some(Deed::Toggle));
    }
}

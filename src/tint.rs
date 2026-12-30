// SPDX-License-Identifier: MIT OR Apache-2.0
//! Colours for a whole window. A person chooses a [`Set`], and nothing but the colours changes.
//!
//! [`from_picture`] makes a set from the cover of an album. It takes only the hue from the
//! picture. How light each colour is stands fixed, so text is easy to read with every cover.

/// Red, green and blue.
pub type Colour = [u8; 3];

/// What a person can choose.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Set {
    /// Our colours, dark or light as the desktop is.
    #[default]
    Beonux,
    /// Those of the album that plays, dark or light as the desktop is.
    Cover,
    /// Dark, with a warm yellow.
    Amber,
    /// Light, with a brown.
    Paper,
    /// Dark, with a green.
    Meadow,
}

impl Set {
    /// All of them, as a person sees them in the list.
    pub const ALL: [Self; 5] = [
        Self::Beonux,
        Self::Cover,
        Self::Amber,
        Self::Paper,
        Self::Meadow,
    ];

    /// The name in English.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Beonux => "Beonux",
            Self::Cover => "From the cover",
            Self::Amber => "Amber",
            Self::Paper => "Paper",
            Self::Meadow => "Meadow",
        }
    }

    /// The set with this name, or our own.
    #[must_use]
    pub fn named(name: &str) -> Self {
        let mut all = Self::ALL.into_iter();
        all.find(|set| set.name() == name).unwrap_or_default()
    }

    /// Its colours, when they are always the same.
    #[must_use]
    pub fn tint(self) -> Option<Tint> {
        match self {
            Self::Beonux | Self::Cover => None,
            Self::Amber => Some(AMBER),
            Self::Paper => Some(PAPER),
            Self::Meadow => Some(MEADOW),
        }
    }
}

/// The colours of a window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tint {
    /// Behind everything.
    pub page: Colour,
    /// A bar or a side on the page.
    pub card: Colour,
    /// What lies above a card.
    pub raised: Colour,
    /// Text on any of these three.
    pub text: Colour,
    /// Less important text on any of these three.
    pub quiet: Colour,
    /// What is chosen or on.
    pub accent: Colour,
    /// Text on the accent.
    pub ink: Colour,
    /// The edge of what can be pressed.
    pub edge: Colour,
}

impl Tint {
    /// Light words on a dark page, and not the other way round.
    #[must_use]
    pub fn is_dark(&self) -> bool {
        brightness(self.page) < brightness(self.text)
    }
}

const AMBER: Tint = Tint {
    page: [0x0B, 0x0A, 0x0C],
    card: [0x1A, 0x18, 0x1C],
    raised: [0x2B, 0x27, 0x2D],
    text: [0xFF, 0xFF, 0xFF],
    quiet: [0xC9, 0xC2, 0xBB],
    accent: [0xFF, 0xB0, 0x2E],
    ink: [0x1A, 0x12, 0x06],
    edge: [0x8C, 0x80, 0x76],
};

const PAPER: Tint = Tint {
    page: [0xFA, 0xF6, 0xEE],
    card: [0xF1, 0xEC, 0xE1],
    raised: [0xFF, 0xFF, 0xFF],
    text: [0x1D, 0x1A, 0x16],
    quiet: [0x4D, 0x46, 0x3C],
    accent: [0x7A, 0x3D, 0x00],
    ink: [0xFF, 0xFF, 0xFF],
    edge: [0x8A, 0x7B, 0x66],
};

const MEADOW: Tint = Tint {
    page: [0x05, 0x0B, 0x08],
    card: [0x0F, 0x1A, 0x14],
    raised: [0x1C, 0x2C, 0x23],
    text: [0xFF, 0xFF, 0xFF],
    quiet: [0xB7, 0xC9, 0xBE],
    accent: [0x4B, 0xE0, 0x8A],
    ink: [0x04, 0x14, 0x0B],
    edge: [0x6F, 0x8F, 0x7E],
};

/// How light a colour is and how strong, in the space `OKLCH` of Björn Ottosson.
type Shade = (f64, f64);

/// Page, card, raised, text, quiet, accent, ink and edge.
const DARK: [Shade; 8] = [
    (0.17, 0.02),
    (0.23, 0.03),
    (0.29, 0.04),
    (1.0, 0.0),
    (0.84, 0.03),
    (0.84, 0.11),
    (0.17, 0.03),
    (0.63, 0.05),
];

const LIGHT: [Shade; 8] = [
    (0.95, 0.02),
    (0.98, 0.01),
    (1.0, 0.0),
    (0.22, 0.03),
    (0.38, 0.04),
    (0.41, 0.12),
    (1.0, 0.0),
    (0.57, 0.05),
];

/// So many hues are told apart in a picture.
const HUES: usize = 24;
/// Weaker colours count as grey.
const FAINT: f64 = 0.04;
/// So much of a picture must have a colour, as one part in so many.
const RARE: usize = 34;

/// The two directions of a colour, `a` and `b` in `OKLab`, and how light it is.
fn measured(colour: Colour) -> [f64; 3] {
    let [red, green, blue] = colour.map(linear);
    let long = 0.412_221_470_8 * red + 0.536_332_536_3 * green + 0.051_445_992_9 * blue;
    let middle = 0.211_903_498_2 * red + 0.680_699_545_1 * green + 0.107_396_956_6 * blue;
    let short = 0.088_302_461_9 * red + 0.281_718_837_6 * green + 0.629_978_700_5 * blue;
    let [long, middle, short] = [long, middle, short].map(f64::cbrt);
    [
        1.977_998_495_1 * long - 2.428_592_205_0 * middle + 0.450_593_709_9 * short,
        0.025_904_037_1 * long + 0.782_771_766_2 * middle - 0.808_675_766_0 * short,
        0.210_454_255_3 * long + 0.793_617_785_0 * middle - 0.004_072_046_8 * short,
    ]
}

fn linear(part: u8) -> f64 {
    let part = f64::from(part) / 255.0;
    if part <= 0.040_45 {
        part / 12.92
    } else {
        ((part + 0.055) / 1.055).powf(2.4)
    }
}

fn part(linear: f64) -> u8 {
    let part = if linear <= 0.003_130_8 {
        linear * 12.92
    } else {
        1.055 * linear.powf(1.0 / 2.4) - 0.055
    };
    // What a screen cannot show is cut off, also by this conversion.
    (part * 255.0).round() as u8
}

/// The colour of this shade in the direction of this hue, in radians.
fn shaded(hue: f64, (light, strong): Shade) -> Colour {
    let (a, b) = (strong * hue.cos(), strong * hue.sin());
    let long = (light + 0.396_337_777_4 * a + 0.215_803_757_3 * b).powi(3);
    let middle = (light - 0.105_561_345_8 * a - 0.063_854_172_8 * b).powi(3);
    let short = (light - 0.089_484_177_5 * a - 1.291_485_548_0 * b).powi(3);
    [
        4.076_741_662_1 * long - 3.307_711_591_3 * middle + 0.230_969_929_2 * short,
        -1.268_438_004_6 * long + 2.609_757_401_1 * middle - 0.341_319_396_5 * short,
        -0.004_196_086_3 * long - 0.703_418_614_7 * middle + 1.707_614_701_0 * short,
    ]
    .map(part)
}

/// The colours of a window in this hue, in radians.
#[must_use]
pub fn from_hue(hue: f64, is_dark: bool) -> Tint {
    let shades = if is_dark { DARK } else { LIGHT };
    let [page, card, raised, text, quiet, accent, ink, edge] =
        shades.map(|shade| shaded(hue, shade));
    Tint {
        page,
        card,
        raised,
        text,
        quiet,
        accent,
        ink,
        edge,
    }
}

/// The points of a picture that have nearly the same hue.
#[derive(Clone, Copy, Default)]
struct Bin {
    a: f64,
    b: f64,
    count: usize,
}

impl Bin {
    fn add(&mut self, a: f64, b: f64) {
        self.a += a;
        self.b += b;
        self.count += 1;
    }

    /// Strong colours count for more, as the eye sees them first.
    fn strength(&self) -> f64 {
        self.a.hypot(self.b)
    }
}

/// The bin for this direction. The remainder is for a turn that rounds up to a whole one.
fn place(a: f64, b: f64) -> usize {
    let whole = std::f64::consts::TAU;
    let turn = b.atan2(a).rem_euclid(whole) / whole;
    (turn * HUES as f64) as usize % HUES
}

/// The hue that a person would name when they see the picture, in radians. A picture without
/// colours has none.
#[must_use]
pub fn hue(points: impl Iterator<Item = Colour>) -> Option<f64> {
    let mut bins = [Bin::default(); HUES];
    let mut whole = 0;
    for [a, b, _] in points.map(measured) {
        whole += 1;
        if a.hypot(b) >= FAINT {
            bins[place(a, b)].add(a, b);
        }
    }
    let by_strength = |one: &Bin, other: &Bin| one.strength().total_cmp(&other.strength());
    let most = bins.into_iter().max_by(by_strength);
    let most = most.filter(|bin| bin.count > 0 && bin.count * RARE >= whole);
    most.map(|bin| bin.b.atan2(bin.a))
}

/// The colours of a window for this picture, or none when it has no colour.
#[must_use]
pub fn from_picture(points: impl Iterator<Item = Colour>, is_dark: bool) -> Option<Tint> {
    hue(points).map(|hue| from_hue(hue, is_dark))
}

/// How bright a colour is to the eye, from 0 to 1, as WCAG 2 measures it.
fn brightness(colour: Colour) -> f64 {
    let [red, green, blue] = colour.map(linear);
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}

/// How far apart two colours are, from 1 to 21.
#[must_use]
pub fn contrast(one: Colour, other: Colour) -> f64 {
    let (one, other) = (brightness(one) + 0.05, brightness(other) + 0.05);
    one.max(other) / one.min(other)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The least contrast of text, and that of edges and of what is chosen.
    fn least(tint: &Tint) -> (f64, f64) {
        let grounds = [tint.page, tint.card, tint.raised];
        let on_all = |colour| {
            let each = grounds.map(|ground| contrast(colour, ground));
            each.into_iter().fold(21.0, f64::min)
        };
        let text = on_all(tint.text).min(on_all(tint.quiet));
        let text = text.min(contrast(tint.ink, tint.accent));
        (text, on_all(tint.edge).min(on_all(tint.accent)))
    }

    #[test]
    fn text_of_every_set_reaches_aaa() {
        for tint in Set::ALL.into_iter().filter_map(Set::tint) {
            let (text, edge) = least(&tint);
            assert!(text >= 7.0 && edge >= 3.0, "{text} {edge} {tint:?}");
        }
        let dark = Set::ALL.map(|set| set.tint().map(|tint| tint.is_dark()));
        assert_eq!(dark, [None, None, Some(true), Some(false), Some(true)]);
    }

    #[test]
    fn text_reaches_aaa_with_the_hue_of_any_cover() {
        for step in 0..3_600 {
            let hue = f64::from(step) * std::f64::consts::TAU / 3_600.0;
            for is_dark in [true, false] {
                let (text, edge) = least(&from_hue(hue, is_dark));
                assert!(
                    text >= 7.0 && edge >= 3.0,
                    "{step} {is_dark}: {text} {edge}"
                );
            }
        }
    }

    #[test]
    fn a_window_has_the_hue_of_its_cover() {
        for colour in [[200, 40, 40], [40, 160, 60], [50, 80, 210], [230, 180, 30]] {
            let wanted = hue([colour].into_iter()).unwrap();
            for is_dark in [true, false] {
                let accent = from_picture([colour].into_iter(), is_dark).unwrap().accent;
                let found = hue([accent].into_iter()).unwrap();
                let apart = (found - wanted).cos();
                assert!(apart > 0.97, "{colour:?} became {accent:?}");
            }
        }
    }

    #[test]
    fn a_strong_colour_wins_over_more_grey() {
        let grey = std::iter::repeat_n([120, 120, 120], 90);
        let red = std::iter::repeat_n([210, 30, 30], 10);
        let both = hue(grey.clone().chain(red.clone()));
        assert_eq!(both, hue(red.clone()));
        assert_eq!(hue(grey.clone()), None);
        // One red point in a grey picture is no colour of it.
        assert_eq!(hue(grey.chain(red.take(1))), None);
        assert_eq!(hue(std::iter::empty()), None);
    }

    #[test]
    fn grey_stays_grey_and_black_stays_black() {
        for part in [0, 1, 34, 128, 254, 255] {
            let [a, b, light] = measured([part; 3]);
            assert!(a.abs() < 1e-6 && b.abs() < 1e-6, "{part}");
            assert_eq!(shaded(0.0, (light, 0.0)), [part; 3]);
        }
    }

    #[test]
    fn a_name_that_nobody_knows_is_our_own_set() {
        for set in Set::ALL {
            assert_eq!(Set::named(set.name()), set);
        }
        assert_eq!(Set::named("Winter"), Set::Beonux);
        assert_eq!(Set::Beonux.tint(), None);
        assert_eq!(Set::Cover.tint(), None);
    }

    #[test]
    fn black_and_white_are_as_far_apart_as_wcag_says() {
        assert!((contrast([0; 3], [255; 3]) - 21.0).abs() < 1e-9);
        assert!((contrast([9; 3], [9; 3]) - 1.0).abs() < 1e-9);
    }
}

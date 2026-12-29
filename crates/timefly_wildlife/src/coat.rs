//! What an animal part's coat is painted with: its markings ([`Pattern`]), the skin under the
//! colour ([`Skin`]) and the pale belly's height. The shell's `wildlife::coat` turns these into
//! the `coat.wesl` material.

/// The markings painted over a part's colour.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Pattern {
    #[default]
    Plain,
    /// Black stripes across the body, rings round the legs.
    Zebra,
    /// The same, closer together, as on a zebra's face and shins.
    FineZebra,
    /// Narrower, broken stripes over a white belly.
    Tiger,
    /// Rosettes on the body, solid spots on the legs.
    Leopard,
    /// Dark, black-edged blotches along a python's back and flanks.
    Python,
    /// Dark saddles round pale ovals along a boa's back, red toward the tail.
    Boa,
    /// Brown patches parted by pale lines, fading down the legs.
    Giraffe,
    /// A pinto's big white patches.
    Pied,
    /// Black bands and blotches, bead by bead (with [`Skin::Beads`]).
    Gila,
    /// Rows of pale spots in dark rings across a perentie's back, a black net over its head and
    /// neck, bands round its tail and pale spots on dark legs.
    Perentie,
    /// A tegu's black bands, those between them broken up into pale spots.
    Tegu,
}

impl Pattern {
    /// The shader's code for it (`coat.wesl`'s `mark.w`).
    pub fn code(self) -> f32 {
        match self {
            Pattern::Plain => 0.,
            Pattern::Zebra | Pattern::FineZebra => 1.,
            Pattern::Tiger => 2.,
            Pattern::Leopard => 3.,
            Pattern::Python => 9.,
            Pattern::Boa => 10.,
            Pattern::Giraffe => 4.,
            Pattern::Pied => 5.,
            Pattern::Gila => 6.,
            Pattern::Perentie => 7.,
            Pattern::Tegu => 8.,
        }
    }
    /// The markings' colour (sRGB).
    pub fn mark(self) -> [u8; 3] {
        match self {
            Pattern::Giraffe => [128, 66, 30],
            Pattern::Pied => [232, 224, 210],
            Pattern::Python => [98, 66, 38],
            Pattern::Boa => [84, 52, 38],
            Pattern::Perentie => [70, 47, 31],
            _ => [32, 26, 24],
        }
    }
    /// Stripes or bands per metre, or cells per metre for spots and patches.
    pub fn frequency(self) -> f32 {
        match self {
            Pattern::Plain => 0.,
            Pattern::Zebra => 6.,
            Pattern::FineZebra => 13.,
            Pattern::Tiger => 5.4,
            Pattern::Leopard => 10.,
            Pattern::Python => 6.2,
            Pattern::Boa => 7.2,
            Pattern::Giraffe => 3.4,
            Pattern::Pied => 1.7,
            Pattern::Gila => 19.,
            Pattern::Perentie => 16.5,
            Pattern::Tegu => 17.,
        }
    }
    /// The belly's colour (sRGB) and how far it replaces the coat there, `None` for a coat
    /// lightened toward cream.
    pub fn belly(self) -> Option<([u8; 3], f32)> {
        match self {
            Pattern::Tiger => Some(([240, 233, 214], 0.9)),
            Pattern::Leopard => Some(([236, 222, 190], 0.75)),
            Pattern::Python => Some(([232, 214, 172], 0.9)),
            Pattern::Boa => Some(([226, 208, 180], 0.85)),
            Pattern::Giraffe => Some(([226, 204, 160], 0.55)),
            Pattern::Gila => Some(([214, 150, 118], 0.4)),
            Pattern::Perentie => Some(([238, 226, 192], 0.8)),
            Pattern::Tegu => Some(([226, 218, 190], 0.6)),
            _ => None,
        }
    }
}

/// The skin a part's colour and markings lie on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Skin {
    /// Plain colour: eyes, horns, hooves, feathers, shells, plants.
    #[default]
    Smooth,
    /// Short fur: fine streaks running back along the body and down the legs.
    Fur,
    /// Long, shaggy fur in wavy locks (bears, apes, llamas, mammoths, bison).
    Shag,
    /// Rounded scales parted by dark seams, larger along the back.
    Scales,
    /// Small, even scales, as fine as a monitor's or a tegu's are for its size.
    FineScales,
    /// Round beads side by side, each of one colour (Gila monsters).
    Beads,
    /// Thick hide: mottled blotches and fine wrinkles (elephants, rhinos, tapirs, walruses).
    Hide,
}

impl Skin {
    /// The shader's code for it (`coat.wesl`'s `skin.x`).
    pub fn code(self) -> f32 {
        match self {
            Skin::Smooth => 0.,
            Skin::Fur => 1.,
            Skin::Shag => 2.,
            Skin::Scales => 3.,
            Skin::Hide => 4.,
            Skin::Beads => 5.,
            Skin::FineScales => 6.,
        }
    }
    /// How strongly its grain lightens and darkens the colour.
    pub fn strength(self) -> f32 {
        match self {
            Skin::Smooth => 0.,
            Skin::Fur => 0.24,
            Skin::Shag => 0.34,
            Skin::Scales => 0.32,
            Skin::FineScales => 0.22,
            Skin::Hide => 0.24,
            Skin::Beads => 0.55,
        }
    }
}

/// A part's coat: its pattern, the height (model metres) below which the legs start, where
/// stripes turn to rings, rosettes to spots and giraffe patches fade (for a snake, the height of
/// the middle of its body; for a perentie or a tegu, whose legs are at the height of their bodies,
/// more than any height for the legs and 0 for the rest), and its skin.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Coat {
    pub pattern: Pattern,
    pub belly_m: f32,
    pub skin: Skin,
}

impl Coat {
    pub fn new(pattern: Pattern, belly_m: f32) -> Self {
        Coat {
            pattern,
            belly_m,
            skin: Skin::Smooth,
        }
    }
    pub fn with_skin(self, skin: Skin) -> Self {
        Coat { skin, ..self }
    }
}

/// Below this luminance a part (eyes, noses, hooves) keeps its colour: no pale belly.
pub const DARK_PART: f32 = 0.06;

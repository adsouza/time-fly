//! Who is at the pool, and what they wear there.
use std::f32::consts::TAU;

use bevy_math::prelude::*;
use bevy_mesh::Mesh;
use timefly_core::deep_time::CalendarYear;

use crate::figure::BONES;
use crate::shape::{Torso, ball};
use crate::swimwear::{Cut, Swimsuit, bare_foot};
use crate::{
    Build, Folk, Glasses, Hat, Head, Headgear, Layers, Length, Look, Rgb, Skins, Surface, roll,
};

/// From the hips up to the foot of the neck (m).
pub(super) const TRUNK_M: f32 = 0.51;

/// How swimsuits are cut in a year.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Fashion {
    /// Dark wool with short legs, on men and women.
    Twenties,
    /// Skirted suits, bathing caps and high trunks.
    Fifties,
    /// Bikinis and briefs.
    Seventies,
    /// Loud one-pieces.
    Nineties,
    /// Board shorts.
    Now,
}

impl Fashion {
    pub fn of(year: CalendarYear) -> Self {
        if year < CalendarYear(1940) {
            Fashion::Twenties
        } else if year < CalendarYear(1965) {
            Fashion::Fifties
        } else if year < CalendarYear(1985) {
            Fashion::Seventies
        } else if year < CalendarYear(2005) {
            Fashion::Nineties
        } else {
            Fashion::Now
        }
    }

    /// A year in the midst of it.
    fn year(self) -> CalendarYear {
        match self {
            Fashion::Twenties => CalendarYear(1929),
            Fashion::Fifties => CalendarYear(1950),
            Fashion::Seventies => CalendarYear(1974),
            Fashion::Nineties => CalendarYear(1991),
            Fashion::Now => CalendarYear::PRESENT,
        }
    }
}

/// Those who come to a water, at a place and in a year.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Crowd {
    pub fashion: Fashion,
    pub skins: Skins,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// One who swims laps.
    Swimmer,
    Adult,
    Child,
    /// An adult in the sun.
    Basker,
    Guard,
}

impl Kind {
    /// How many designs there are of it.
    pub fn count(self) -> u8 {
        match self {
            Kind::Swimmer => 8,
            Kind::Adult => 14,
            Kind::Child => 12,
            Kind::Basker => 8,
            Kind::Guard => 4,
        }
    }
}

/// One of those who are drawn at pools.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Design {
    pub kind: Kind,
    pub crowd: Crowd,
    pub k: u8,
}

/// What someone at a pool is drawn as, in parts that move: [`super::Posed`] puts them in place.
#[derive(Clone, Debug)]
pub struct Shape<M = Mesh> {
    /// About the hips.
    pub trunk: M,
    /// Half an arm and half a leg each, as [`BONES`] has them.
    pub arms: [M; 2],
    pub legs: [M; 2],
    /// About the ankle.
    pub foot: M,
    pub head: Head,
}

impl<M> Shape<M> {
    /// The same with its meshes put through `each`.
    pub fn map<N>(self, mut each: impl FnMut(M) -> N) -> Shape<N> {
        Shape {
            trunk: each(self.trunk),
            arms: self.arms.map(&mut each),
            legs: self.legs.map(&mut each),
            foot: each(self.foot),
            head: self.head,
        }
    }
}

const WHITE: Rgb = [238, 238, 232];
const NAVY: Rgb = [30, 42, 82];
const BLACK: Rgb = [34, 34, 40];
const RED: Rgb = [204, 44, 46];
/// The lifeguards' orange.
const ORANGE: Rgb = [238, 84, 36];

/// Wool.
const TWENTIES: [Rgb; 7] = [
    BLACK,
    NAVY,
    [112, 32, 40],
    [44, 78, 62],
    BLACK,
    [78, 62, 54],
    [52, 74, 112],
];
const FIFTIES: [Rgb; 7] = [
    NAVY,
    RED,
    [32, 112, 108],
    BLACK,
    [226, 190, 84],
    [122, 34, 52],
    [92, 142, 196],
];
const SEVENTIES: [Rgb; 7] = [
    [238, 128, 34],
    [126, 72, 38],
    [246, 206, 62],
    [122, 168, 54],
    RED,
    [72, 92, 168],
    [196, 74, 122],
];
const NINETIES: [Rgb; 7] = [
    [255, 62, 158],
    [40, 206, 214],
    [142, 62, 198],
    [196, 236, 52],
    [255, 108, 44],
    [44, 88, 226],
    BLACK,
];
const NOW: [Rgb; 7] = [
    NAVY,
    [232, 88, 78],
    [36, 154, 160],
    [246, 196, 66],
    BLACK,
    [104, 82, 168],
    [98, 178, 118],
];
const CAPS: [Rgb; 6] = [
    WHITE,
    [246, 210, 78],
    [136, 196, 226],
    [240, 158, 178],
    RED,
    [70, 100, 190],
];

impl Design {
    /// The one that `seed` picks.
    pub fn new(kind: Kind, crowd: Crowd, seed: u64) -> Self {
        let k = roll(seed, 201) * f32::from(kind.count());
        Design {
            kind,
            crowd,
            k: k as u8,
        }
    }

    fn seed(self) -> u64 {
        0xba_7e00 + 64 * self.kind as u64 + u64::from(self.k)
    }

    fn roll(self, salt: u64) -> f32 {
        roll(self.seed(), salt)
    }

    fn pick(self, of: &[Rgb], salt: u64) -> Rgb {
        of[(self.roll(salt) * of.len() as f32) as usize % of.len()]
    }

    /// Whether it is a woman or a girl. They take turns, so that a few are of both.
    fn is_female(self) -> bool {
        self.k % 2 == 1
    }

    pub fn look(self) -> Look {
        let female = self.is_female();
        let folk = Folk {
            skin: self.crowd.skins,
            year: self.crowd.fashion.year(),
            women: f32::from(u8::from(female)),
            kind: crate::Hominin::Sapiens,
        };
        let look = match self.kind {
            Kind::Child => Look::child(self.seed(), folk),
            _ => Look::new(self.seed(), folk),
        };
        let shades = match self.kind {
            Kind::Basker => 0.6,
            Kind::Guard => 0.75,
            _ => 0.0,
        };
        let length = if self.worn().hat == Hat::Bathing {
            Length::Cropped
        } else if self.kind == Kind::Swimmer || !female {
            look.length.min(Length::Short)
        } else {
            look.length.clamp(Length::Bob, Length::Long)
        };
        Look {
            // From the palest to the darkest there among each kind, whatever its seeds say.
            tone: {
                let share = |by: f32| ((f32::from(self.k) + 0.5) * by).fract();
                folk.skin.tone(share(0.618_034), share(0.754_878))
            },
            length,
            glasses: if self.roll(202) < shades {
                Glasses::Sunglasses
            } else {
                Glasses::None
            },
            ..look
        }
    }

    /// How large they are, of the usual.
    pub fn size(self) -> f32 {
        match self.kind {
            Kind::Child => 0.6 + 0.18 * self.roll(203),
            _ => self.look().tall(),
        }
    }

    fn worn(self) -> Headgear {
        let capped = match (self.kind, self.crowd.fashion) {
            (Kind::Swimmer, _) => 0.75,
            // The rule for women at the city's pools of the time.
            (Kind::Adult, Fashion::Twenties | Fashion::Fifties) if self.is_female() => 0.75,
            _ => 0.0,
        };
        let shaded = match (self.kind, self.crowd.fashion) {
            (Kind::Guard, Fashion::Nineties | Fashion::Now) => 0.5,
            _ => 0.0,
        };
        if self.roll(204) < capped {
            Headgear::new(Hat::Bathing, self.pick(&CAPS, 205))
        } else if self.roll(206) < shaded {
            Headgear::new(Hat::Peak, ORANGE)
        } else {
            Headgear::BARE
        }
    }

    pub fn suit(self) -> Swimsuit {
        if self.kind == Kind::Guard {
            let cut = match (self.is_female(), self.crowd.fashion) {
                (_, Fashion::Twenties) => Cut::Skirted,
                (true, _) => Cut::OnePiece,
                (false, Fashion::Fifties) => Cut::HighTrunks,
                (false, _) => Cut::Trunks,
            };
            return Swimsuit {
                trim: WHITE,
                ..Swimsuit::new(cut, ORANGE)
            };
        }
        let colours = match self.crowd.fashion {
            Fashion::Twenties => TWENTIES,
            Fashion::Fifties => FIFTIES,
            Fashion::Seventies => SEVENTIES,
            Fashion::Nineties => NINETIES,
            Fashion::Now => NOW,
        };
        let suit = Swimsuit::new(self.cut(), self.pick(&colours, 207));
        let bright = Swimsuit {
            trim: self.pick(&colours, 208),
            ..suit
        };
        match self.crowd.fashion {
            Fashion::Twenties if self.roll(209) < 0.4 => Swimsuit {
                stripes: Some(WHITE),
                ..suit
            },
            Fashion::Fifties | Fashion::Now if self.is_female() && self.roll(209) < 0.35 => {
                Swimsuit {
                    stripes: Some(WHITE),
                    ..suit
                }
            }
            Fashion::Twenties | Fashion::Fifties => Swimsuit {
                trim: WHITE,
                ..suit
            },
            Fashion::Seventies | Fashion::Nineties => bright,
            Fashion::Now => suit,
        }
    }

    fn cut(self) -> Cut {
        let r = self.roll(210);
        let two_piece = match (self.kind, self.crowd.fashion) {
            (Kind::Child | Kind::Swimmer, _) | (_, Fashion::Twenties | Fashion::Fifties) => 0.0,
            (_, Fashion::Seventies) => 0.7,
            (_, Fashion::Nineties) => 0.35,
            (_, Fashion::Now) => 0.5,
        };
        match (self.is_female(), self.crowd.fashion, self.kind) {
            (_, Fashion::Twenties, _) => Cut::Skirted,
            (true, ..) if r < two_piece => Cut::Bikini,
            (true, Fashion::Fifties, Kind::Adult | Kind::Basker) => Cut::Skirted,
            (true, ..) => Cut::OnePiece,
            (false, Fashion::Fifties, _) => Cut::HighTrunks,
            (false, _, Kind::Swimmer) => Cut::Briefs,
            (false, Fashion::Seventies, Kind::Adult | Kind::Basker) if r < 0.6 => Cut::Briefs,
            (false, Fashion::Now, _) if r < 0.75 => Cut::BoardShorts,
            (false, ..) => Cut::Trunks,
        }
    }

    /// The trunk, from hips at the origin.
    pub(super) fn torso(self) -> Torso {
        let (size, build) = (self.size(), self.look().build);
        Torso::new(Vec3::ZERO, Vec3::Y * TRUNK_M * size, size, build)
    }

    /// The foot of the neck, from the hips.
    pub fn neck(self) -> Vec3 {
        self.torso().neck
    }

    /// Its measures for [`crate::motion`].
    pub fn build(self) -> crate::motion::Build {
        let torso = self.torso();
        crate::motion::Build {
            size: self.size(),
            shoulders: [-1.0, 1.0].map(|side| torso.shoulder(side)),
            neck: torso.neck,
        }
    }

    pub fn shape(self) -> Shape {
        let (size, suit, look) = (self.size(), self.suit(), self.look());
        let skin = look.skin();
        let drawn = |draw: &dyn Fn(&mut Layers)| {
            let mut l = Layers::default();
            draw(&mut l);
            l.mesh()
        };
        let small = if look.build == Build::Child {
            0.84
        } else {
            0.0
        };
        let mut head = Head::new(look, self.worn(), self.neck(), self.seed());
        head.size = size.max(small);
        Shape {
            trunk: drawn(&|l| suit.trunk(l, &self.torso(), skin)),
            arms: BONES.map(|which| drawn(&|l| suit.arm(l, which, size, skin))),
            legs: BONES.map(|which| drawn(&|l| suit.leg(l, which, size, skin))),
            foot: drawn(&|l| bare_foot(l, size, skin)),
            head,
        }
    }
}

/// A burst of drops of water, about a third of a metre across.
pub fn drops() -> Mesh {
    burst(22, 0.009, |r| {
        Vec3::new(2.0 * r(1) - 1.0, 1.6 * r(2) - 0.8, 2.6 * r(3) - 1.3) * 0.2
    })
}

/// The finer, denser water that a dive throws up, about as large before it grows: a crown, wider
/// toward its top, round a jet.
pub fn spray() -> Mesh {
    burst(240, 0.0058, |r| {
        let up = r(1).powf(1.4);
        let jet = r(2) < 0.35;
        let out = if jet {
            0.05 * r(3)
        } else {
            0.07 + 0.13 * up + 0.05 * r(3)
        };
        let (s, c) = (TAU * r(5)).sin_cos();
        let high = if jet { 0.42 * up } else { 0.26 * up };
        Vec3::new(out * c, high - 0.05, out * s)
    })
}

/// `n` drops at least this large (m), each where `at` puts it by its own numbers from 0 to 1.
fn burst(n: u64, least: f32, at: impl Fn(&dyn Fn(u64) -> f32) -> Vec3) -> Mesh {
    let mut l = Layers::default();
    let water = l.on(Surface::Plain, [226, 240, 246]);
    for k in 0..n {
        let size = least * (1.0 + 1.35 * roll(k, 4));
        ball(water, at(&|salt| roll(k, salt)), Vec3::splat(size), [3, 5]);
    }
    l.mesh()
}

//! Submarines at periscope depth: what stands out of the water ([`above`]: the periscope, slowly
//! looking round, and the masts beside it; the turret of a boat too early to have one), the hull
//! under it ([`below`]), and what the water's surface shows of them from the air ([`surface_mesh`]:
//! the periscope's feather of foam and the hull's shape, dim under the water).
//!
//! A submarine floats like any other vessel of the table, but its `draft_m` is the depth of its
//! keel with the periscope up, so its lanes keep to water deep enough to hide it.
//!
//! The axes are the ships': `+x` toward the bow, `+y` up, the waterline at 0.

use std::f32::consts::{PI, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::math::DVec3;
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::maritime::Hull;
use timefly_landmarks::geometry::Builder;

use super::below::{BRONZE, Below, mottle, painted, screw};
use super::wake::KELVIN_HALF_ANGLE;
use super::{BoatPose, KitHeights};

/// What carries the forward planes.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Planes {
    None,
    Bow,
    Fin,
}

/// How the planes and rudders stand at the stern.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Tail {
    /// Upright and level.
    Cross,
    /// Both turned by an eighth.
    X,
    /// A cross with the pod of a towed sonar on the upper rudder.
    Pod,
    /// Only a rudder.
    Rudder,
}

/// What stands on the hull.
#[derive(Copy, Clone, Debug, PartialEq)]
enum Top {
    /// A streamlined fin, `at` its middle as a share of the half-length forward of amidships,
    /// `size` its length, height and width (m).
    Fin { at: f32, size: Vec3 },
    /// A round turret of brass or iron, awash: a boat without a periscope.
    Turret { at: f32, radius: f32, height: f32 },
}

/// A deck raised over the round hull: a casing to walk on or the housing of missile tubes, `from`
/// and `to` as shares of the half-length, `height` and `width` in metres.
#[derive(Copy, Clone, Debug, PartialEq)]
struct Deck {
    from: f32,
    to: f32,
    height: f32,
    width: f32,
}

/// One type of submarine. Its length, beam and keel depth are the vessel table's.
#[derive(Copy, Clone, Debug, PartialEq)]
struct Design {
    id: &'static str,
    /// Its hull from the keel to the round hull's top (m).
    height: f32,
    /// The bow's rounding and the stern's taper, as shares of the length.
    nose: f32,
    tail: f32,
    top: Top,
    deck: Option<Deck>,
    /// Pairs of missile hatches along the deck.
    hatches: u32,
    planes: Planes,
    stern: Tail,
    /// Its propellers, and the blades of each. A negative count turns at the bow.
    screws: i32,
    blades: u32,
    /// Masts beside the periscope.
    masts: u32,
    /// The hull's colour above and below its middle (linear).
    upper: Vec3,
    lower: Vec3,
}

const BLACK: Vec3 = Vec3::new(0.020, 0.022, 0.025);
const GREY: Vec3 = Vec3::new(0.085, 0.095, 0.105);
const RED: Vec3 = Vec3::new(0.150, 0.034, 0.026);
const GREEN_BRONZE: Vec3 = Vec3::new(0.120, 0.130, 0.080);
const OAK: Vec3 = Vec3::new(0.130, 0.078, 0.040);
const WINDOW: Vec3 = Vec3::new(0.05, 0.10, 0.14);

const fn fin(at: f32, length: f32, height: f32, width: f32) -> Top {
    let size = Vec3::new(length, height, width);
    Top::Fin { at, size }
}

const fn deck(from: f32, to: f32, height: f32, width: f32) -> Option<Deck> {
    Some(Deck {
        from,
        to,
        height,
        width,
    })
}

/// A nuclear boat: a long round hull with one propeller.
const NUCLEAR: Design = Design {
    id: "",
    height: 10.0,
    nose: 0.09,
    tail: 0.26,
    top: fin(0.48, 7.0, 4.6, 2.0),
    deck: None,
    hatches: 0,
    planes: Planes::Fin,
    stern: Tail::Cross,
    screws: 1,
    blades: 7,
    masts: 1,
    upper: BLACK,
    lower: RED,
};

/// A diesel boat with a casing over its pressure hull.
const DIESEL: Design = Design {
    height: 6.2,
    nose: 0.10,
    tail: 0.24,
    top: fin(0.12, 9.0, 4.6, 1.9),
    deck: deck(-0.80, 0.93, 1.0, 3.2),
    planes: Planes::Bow,
    blades: 5,
    masts: 2,
    lower: BLACK,
    ..NUCLEAR
};

const DESIGNS: &[Design] = &[
    Design {
        id: "turtle",
        height: 1.65,
        nose: 0.5,
        tail: 0.5,
        top: Top::Turret {
            at: 0.0,
            radius: 0.27,
            height: 0.24,
        },
        deck: None,
        planes: Planes::None,
        stern: Tail::Rudder,
        screws: -1,
        blades: 2,
        masts: 0,
        upper: OAK,
        lower: OAK,
        ..NUCLEAR
    },
    Design {
        id: "holland-submarine",
        height: 3.15,
        nose: 0.30,
        tail: 0.45,
        top: Top::Turret {
            at: 0.12,
            radius: 0.33,
            height: 0.55,
        },
        deck: deck(-0.45, 0.55, 0.2, 0.9),
        planes: Planes::None,
        blades: 3,
        masts: 0,
        upper: GREY,
        lower: GREY,
        ..NUCLEAR
    },
    Design {
        id: "gustave-zede-submarine",
        height: 3.2,
        nose: 0.30,
        tail: 0.36,
        top: fin(0.05, 1.8, 1.3, 1.0),
        deck: deck(-0.55, 0.60, 0.25, 1.1),
        planes: Planes::Bow,
        blades: 4,
        masts: 0,
        upper: GREEN_BRONZE,
        lower: GREEN_BRONZE,
        ..NUCLEAR
    },
    Design {
        id: "fleet-submarine",
        top: fin(0.10, 9.5, 5.0, 2.2),
        deck: deck(-0.92, 0.96, 1.1, 4.4),
        screws: 2,
        blades: 4,
        ..DIESEL
    },
    Design {
        id: "t-class-submarine",
        height: 5.4,
        top: fin(0.10, 8.0, 4.4, 1.9),
        deck: deck(-0.88, 0.95, 1.0, 3.4),
        screws: 2,
        blades: 3,
        ..DIESEL
    },
    Design {
        id: "oberon-submarine",
        height: 6.4,
        top: fin(0.14, 11.5, 5.0, 2.0),
        deck: deck(-0.85, 0.95, 1.1, 3.0),
        screws: 2,
        ..DIESEL
    },
    Design {
        id: "foxtrot-submarine",
        height: 6.0,
        top: fin(0.11, 12.0, 4.9, 2.0),
        deck: deck(-0.88, 0.95, 1.0, 3.2),
        screws: 3,
        blades: 5,
        lower: RED,
        ..DIESEL
    },
    Design {
        id: "type-209-submarine",
        height: 5.8,
        top: fin(0.14, 8.0, 4.2, 1.7),
        deck: deck(-0.55, 0.88, 0.8, 2.6),
        ..DIESEL
    },
    Design {
        id: "kilo-submarine",
        height: 9.4,
        nose: 0.12,
        tail: 0.34,
        top: fin(0.16, 13.0, 4.2, 2.4),
        deck: deck(-0.50, 0.86, 0.8, 4.4),
        blades: 6,
        lower: RED,
        ..DIESEL
    },
    Design {
        id: "type-212-submarine",
        height: 6.6,
        nose: 0.13,
        tail: 0.34,
        top: fin(0.24, 9.5, 4.2, 1.8),
        deck: deck(-0.50, 0.70, 0.7, 2.6),
        planes: Planes::Fin,
        stern: Tail::X,
        blades: 7,
        ..DIESEL
    },
    Design {
        id: "soryu-submarine",
        height: 8.6,
        top: fin(0.30, 12.5, 4.8, 2.2),
        deck: deck(-0.55, 0.88, 0.6, 3.6),
        planes: Planes::Fin,
        stern: Tail::X,
        blades: 7,
        ..DIESEL
    },
    Design {
        id: "collins-submarine",
        height: 7.6,
        top: fin(0.22, 11.0, 4.7, 2.0),
        deck: deck(-0.55, 0.90, 0.6, 3.2),
        planes: Planes::Fin,
        stern: Tail::X,
        blades: 7,
        ..DIESEL
    },
    Design {
        id: "sturgeon-submarine",
        height: 9.65,
        top: fin(0.42, 8.0, 5.6, 2.1),
        ..NUCLEAR
    },
    Design {
        id: "los-angeles-submarine",
        planes: Planes::Bow,
        ..NUCLEAR
    },
    Design {
        id: "rubis-submarine",
        height: 7.6,
        nose: 0.12,
        top: fin(0.38, 8.5, 4.5, 1.9),
        lower: BLACK,
        ..NUCLEAR
    },
    Design {
        id: "victor-iii-submarine",
        top: fin(0.32, 13.0, 3.9, 2.8),
        planes: Planes::Bow,
        stern: Tail::Pod,
        ..NUCLEAR
    },
    Design {
        id: "lafayette-submarine",
        top: fin(0.44, 8.5, 5.8, 2.1),
        deck: deck(-0.45, 0.32, 0.7, 5.2),
        hatches: 8,
        ..NUCLEAR
    },
    Design {
        id: "ohio-submarine",
        height: 12.8,
        top: fin(0.56, 9.5, 6.0, 2.3),
        deck: deck(-0.42, 0.44, 0.6, 5.6),
        hatches: 12,
        ..NUCLEAR
    },
    Design {
        id: "vanguard-submarine",
        height: 12.6,
        top: fin(0.44, 9.0, 6.2, 2.2),
        deck: deck(-0.48, 0.34, 1.4, 6.0),
        hatches: 8,
        planes: Planes::Bow,
        lower: BLACK,
        ..NUCLEAR
    },
    Design {
        id: "delta-submarine",
        height: 11.0,
        top: fin(0.50, 14.0, 5.8, 2.8),
        deck: deck(-0.42, 0.42, 3.6, 7.4),
        hatches: 8,
        screws: 2,
        blades: 5,
        ..NUCLEAR
    },
    Design {
        id: "typhoon-submarine",
        height: 14.5,
        nose: 0.12,
        top: fin(-0.14, 26.0, 8.5, 4.6),
        deck: deck(-0.10, 0.66, 1.2, 11.0),
        hatches: 10,
        planes: Planes::Bow,
        screws: 2,
        ..NUCLEAR
    },
];

/// The design of vessel type `type_id`, if it is a submarine.
fn design(type_id: &str) -> Option<&'static Design> {
    DESIGNS.iter().find(|d| d.id == type_id)
}

/// Whether vessel type `type_id` is a submarine.
pub fn is_submarine(type_id: &str) -> bool {
    design(type_id).is_some()
}

/// How much of a boat's heave, roll and pitch reaches a hull lying under the waves.
pub const SWAY_SHARE: f64 = 0.2;
/// The tally takes a submarine for seen by what stands over it, as large as this (m).
pub const SEEN_BY_M: f32 = 9.0;
/// How far (m) a periscope stands out of the water, and the radii of its tube and its head.
const SCOPE_M: f32 = 2.2;
const TUBE_M: f32 = 0.15;
const HEAD_M: f32 = 0.10;
/// How far apart (m) the periscope and the masts stand along the fin.
const MAST_GAP_M: f32 = 1.3;

/// A submarine's measures: its design with its vessel's hull.
#[derive(Copy, Clone)]
struct Boat {
    d: &'static Design,
    half_l: f32,
    half_b: f32,
    keel: f32,
}

impl Boat {
    fn new(type_id: &str, h: &Hull) -> Option<Boat> {
        Some(Boat {
            d: design(type_id)?,
            half_l: h.length_m as f32 / 2.0,
            half_b: h.beam_m as f32 / 2.0,
            keel: -h.draft_m as f32,
        })
    }

    /// The hull's axis (m).
    fn axis(&self) -> f32 {
        self.keel + self.d.height / 2.0
    }

    /// How full the hull is `x` along it, as a share of its widest.
    fn fullness(&self, x: f32) -> f32 {
        let (nose, tail) = (
            2.0 * self.half_l * self.d.nose,
            2.0 * self.half_l * self.d.tail,
        );
        let ahead = ((x - self.half_l + nose) / nose).clamp(0.0, 1.0);
        let astern = ((-x - self.half_l + tail) / tail).clamp(0.0, 1.0);
        let point = if self.d.nose < 0.5 { 1.8 } else { 2.0 };
        (1.0 - ahead * ahead).sqrt() * (1.0 - astern.powf(point)).max(0.0).powf(0.8)
    }

    /// The top of the round hull `x` along it (m).
    fn back(&self, x: f32) -> f32 {
        self.axis() + self.d.height / 2.0 * self.fullness(x)
    }

    /// The top of the hull or of the deck raised over it (m).
    fn deck_top(&self, x: f32) -> f32 {
        let raised = self
            .d
            .deck
            .filter(|k| (k.from * self.half_l..=k.to * self.half_l).contains(&x))
            .map_or(0.0, |k| k.height);
        self.back(x) + raised
    }

    /// Where the fin or turret stands along the hull (m), and its top.
    fn top(&self) -> (f32, f32) {
        let (at, height) = match self.d.top {
            Top::Fin { at, size } => (at, size.y),
            Top::Turret { at, height, .. } => (at, height),
        };
        let x = at * self.half_l;
        (x, self.deck_top(x) + height)
    }

    fn has_scope(&self) -> bool {
        matches!(self.d.top, Top::Fin { .. })
    }

    /// The periscope's foot, inside the top of the fin.
    fn scope_foot(&self) -> Vec3 {
        let (x, top) = self.top();
        Vec3::new(x + 0.12 * MAST_GAP_M, top - 0.3, 0.0)
    }

    /// Where along the hull the foam starts (m), the radius of what draws it and its length.
    fn feather(&self) -> [f32; 3] {
        match self.d.top {
            Top::Fin { .. } => [self.scope_foot().x, TUBE_M, FEATHER_M],
            Top::Turret { radius, .. } => [self.top().0, radius, 3.0 + 9.0 * radius],
        }
    }
}

/// The outline of a streamlined section at `turn` (0..1 about it), 1 long and 1 wide: round
/// ahead, drawn out astern.
fn foil(turn: f32) -> Vec2 {
    let (s, c) = (TAU * turn).sin_cos();
    Vec2::new(0.5 * c, 0.5 * s * (0.78 + 0.30 * c - 0.08 * c * c))
}

/// A fin, plane or rudder from `root` to `tip`, streamlined along `x`: its length and thickness
/// at either end, closed at the tip.
fn wing(b: &mut Builder, [root, tip]: [Vec3; 2], chord: [f32; 2], thick: [f32; 2]) {
    let across = (tip - root).cross(Vec3::X).normalize_or(Vec3::Z);
    // How far along the span and how full each row is; the last closes the tip.
    let rows = [
        (0.0, 1.0),
        (0.5, 1.0),
        (0.94, 1.0),
        (0.99, 0.9),
        (1.0, 0.72),
        (1.0, 0.0),
    ];
    let last = rows.len() - 1;
    b.sheet(last, 14, |s, t| {
        let (span, full) = rows[(s * last as f32).round() as usize];
        let at = |ends: [f32; 2]| ends[0] + (ends[1] - ends[0]) * span;
        let p = foil(t % 1.0) * full;
        root.lerp(tip, span) + Vec3::X * (p.x * at(chord)) + across * (p.y * at(thick))
    });
}

/// A round post from `foot` up, through `rings` of (height over the foot, radius), closed on top.
fn post(b: &mut Builder, foot: Vec3, rings: &[(f32, f32)]) {
    b.sheet(rings.len(), 10, |s, t| {
        let k = (s * rings.len() as f32).round() as usize;
        let (y, r) = rings
            .get(k)
            .copied()
            .unwrap_or_else(|| (rings[k - 1].0, 0.0));
        let (sin, cos) = (TAU * (t % 1.0)).sin_cos();
        foot + Vec3::new(r * cos, y, r * sin)
    });
}

/// The round hull.
fn round_hull(b: &mut Builder, boat: &Boat) {
    b.sheet(44, 24, |s, t| {
        // Stations crowd toward the ends, where the hull rounds.
        let x = -boat.half_l * (PI * s).cos();
        let full = if s <= 0.0 || s >= 1.0 {
            0.0
        } else {
            boat.fullness(x)
        };
        let (sin, cos) = (TAU * (t % 1.0)).sin_cos();
        Vec3::new(
            x,
            boat.axis() + boat.d.height / 2.0 * full * sin,
            boat.half_b * full * cos,
        )
    });
}

/// The deck raised over the hull: flat on top with rounded shoulders, running out at both ends.
fn raised_deck(b: &mut Builder, boat: &Boat, k: Deck) {
    let (from, to) = (k.from * boat.half_l, k.to * boat.half_l);
    // Half its section, from the hull's side to the middle of its top.
    let section = [
        (1.12, -0.9),
        (1.0, 0.55),
        (0.86, 0.9),
        (0.6, 1.0),
        (0.0, 1.0),
    ];
    let cols = 2 * (section.len() - 1);
    b.sheet(30, cols, |s, t| {
        let x = from + (to - from) * s;
        let c = (t * cols as f32).round() as usize;
        let (side, i) = if c < section.len() {
            (-1.0, c)
        } else {
            (1.0, cols - c)
        };
        let (out, up) = section[i];
        let ends = (s.min(1.0 - s) / 0.07).clamp(0.0, 1.0);
        let run = ends * (2.0 - ends);
        let full = boat.fullness(x);
        let half = (0.5 * k.width * run.max(0.25)).min(0.9 * boat.half_b * full);
        // The deck's sides reach down into the round hull.
        let sink = 0.25 * boat.d.height * full;
        let y = if up > 0.0 {
            k.height * up * run - 0.05 * (1.0 - run)
        } else {
            up * sink
        };
        Vec3::new(x, boat.back(x) + y, side * out * half)
    });
}

/// The hatches over the missile tubes, two and two along the raised deck.
fn hatches(boat: &Boat) -> Builder {
    let mut b = Builder::default();
    let Some(k) = boat.d.deck else {
        return b;
    };
    let length = (k.to - k.from) * boat.half_l;
    for i in 0..boat.d.hatches {
        let share = 0.12 + 0.76 * (i as f32 + 0.5) / boat.d.hatches as f32;
        let x = k.from * boat.half_l + share * length;
        let radius = (0.30 * length / boat.d.hatches as f32).min(0.19 * k.width);
        for side in [-0.24, 0.24] {
            let at = Vec3::new(x, boat.deck_top(x), side * k.width);
            b.prism(at - Vec3::Y * 0.2, at + Vec3::Y * 0.06, radius);
        }
    }
    b
}

/// The iron hoops round a wooden hull.
fn hoops(boat: &Boat) -> Builder {
    let mut b = Builder::default();
    for share in [-0.6, -0.3, 0.0, 0.3, 0.6] {
        let x = share * boat.half_l;
        b.sheet(1, 24, |s, t| {
            let (sin, cos) = (TAU * (t % 1.0)).sin_cos();
            let full = boat.fullness(x) + 0.02;
            Vec3::new(
                x + 0.06 * (s - 0.5),
                boat.axis() + boat.d.height / 2.0 * full * sin,
                boat.half_b * full * cos,
            )
        });
    }
    b
}

/// The fin with its planes, the bow planes and the stern's planes and rudders.
fn fins(b: &mut Builder, boat: &Boat) {
    let d = boat.d;
    if let Top::Fin { size, .. } = d.top {
        let (x, top) = boat.top();
        let foot = boat.back(x) - 0.3;
        wing(
            b,
            [Vec3::new(x, foot, 0.0), Vec3::new(x, top, 0.0)],
            [size.x * 1.04, size.x * 0.96],
            [size.z * 1.1, size.z],
        );
        if d.planes == Planes::Fin {
            let at = Vec3::new(x + 0.10 * size.x, top - 0.42 * size.y, 0.0);
            planes(b, at, 0.36 * d.height, 0.19 * d.height);
        }
    }
    if d.planes == Planes::Bow {
        let x = 0.80 * boat.half_l;
        let at = Vec3::new(x, boat.axis() + 0.18 * d.height * boat.fullness(x), 0.0);
        planes(
            b,
            at,
            boat.half_b * boat.fullness(x) + 0.17 * d.height,
            0.17 * d.height,
        );
    }
    let x = -boat.half_l * (1.0 - 0.55 * d.tail.min(0.3));
    let at = Vec3::new(x, boat.axis(), 0.0);
    let turn = if d.stern == Tail::X { 0.125 } else { 0.0 };
    let (step, tall) = if d.stern == Tail::Rudder {
        (2, 0.40)
    } else {
        (1, 0.62)
    };
    for k in (0..4).rev().step_by(step) {
        let (up, out) = (TAU * (k as f32 / 4.0 + turn)).sin_cos();
        // Level planes reach out to the beam, the rudders not far over the hull.
        let reach = Vec3::new(
            0.0,
            // None reaches below the keel.
            (tall * up).max(-0.5) * d.height,
            out * (boat.half_b + 0.06 * d.height),
        );
        let chord = (0.42 * d.height).min(0.10 * boat.half_l);
        wing(
            b,
            [at, at + reach],
            [1.25 * chord, 0.8 * chord],
            [0.14 * chord, 0.10 * chord],
        );
    }
    if d.stern == Tail::Pod {
        let pod = at + Vec3::Y * (0.64 * d.height);
        b.sheet(12, 12, |s, t| {
            let (sin, cos) = (TAU * (t % 1.0)).sin_cos();
            let r = 1.1 * (PI * s).sin().max(0.0).sqrt();
            pod + Vec3::new(3.9 * (2.0 * s - 1.0), r * sin, r * cos)
        });
    }
}

/// A pair of level planes reaching `half` m out either side of `at`, `chord` long.
fn planes(b: &mut Builder, at: Vec3, half: f32, chord: f32) {
    for side in [-1.0, 1.0] {
        wing(
            b,
            [at, at + Vec3::Z * (side * half)],
            [chord, 0.75 * chord],
            [0.16 * chord, 0.12 * chord],
        );
    }
}

/// The propellers: one, and where each turns.
fn screws(boat: &Boat) -> (Builder, Vec<Vec3>) {
    let d = boat.d;
    let count = d.screws.unsigned_abs();
    let radius = d.height * if count == 1 { 0.27 } else { 0.17 };
    let hub = 0.4 * radius;
    let places = if d.screws < 0 {
        vec![Vec3::new(boat.half_l - hub, boat.axis(), 0.0)]
    } else {
        (0..count)
            .map(|k| {
                let side = k as f32 - (count as f32 - 1.0) / 2.0;
                let ahead = 0.05 * boat.half_l * side.abs();
                let x = -boat.half_l + hub + ahead;
                Vec3::new(x, boat.axis(), side * 0.62 * boat.half_b)
            })
            .collect()
    };
    (screw(radius, d.blades), places)
}

/// What is under the water of a submarine of `type_id` with this hull.
pub fn below(type_id: &str, h: &Hull) -> Option<Below> {
    let boat = Boat::new(type_id, h)?;
    let d = boat.d;
    let mut b = Builder::default();
    round_hull(&mut b, &boat);
    if let Some(k) = d.deck {
        raised_deck(&mut b, &boat, k);
    }
    fins(&mut b, &boat);
    let (one, places) = screws(&boat);
    // The shafts of propellers off the middle line.
    for at in places.iter().filter(|p| p.z != 0.0) {
        let run = 0.9 * boat.half_l * d.tail;
        b.prism(*at, *at + Vec3::new(run, 0.0, -0.1 * at.z), 0.02 * d.height);
    }
    let middle = boat.axis() - 0.06 * d.height;
    let mut hull = painted(&b, |p| {
        let plate = mottle((p.x / 4.0).floor() as i32, (p.y / 1.5).floor() as i32);
        let paint = if p.y > middle { d.upper } else { d.lower };
        paint * (0.85 + 0.3 * plate)
    });
    if d.upper == OAK {
        hull.merge(&painted(&hoops(&boat), |_| BLACK))
            .expect("the parts share their attributes");
    }
    let lids = hatches(&boat);
    if !lids.is_empty() {
        hull.merge(&painted(&lids, |_| d.upper.lerp(GREY, 0.5)))
            .expect("the parts share their attributes");
    }
    Some(Below {
        hull,
        timber: None,
        screw: Some((painted(&one, |_| BRONZE), places)),
    })
}

/// What stands out of the water.
pub struct Above {
    /// Masts, or a turret: they stand still.
    pub fixed: Mesh,
    /// The periscope about its own foot, and where that is.
    pub scope: Option<(Mesh, Vec3)>,
}

/// What of a submarine of `type_id` stands out of the water, painted by its vertices.
pub fn above(type_id: &str, h: &Hull) -> Option<Above> {
    let boat = Boat::new(type_id, h)?;
    let (x, top) = boat.top();
    let mut fixed = Builder::default();
    if let Top::Turret { radius, height, .. } = boat.d.top {
        let foot = Vec3::new(x, top - height - 0.3, 0.0);
        let rings = [
            (0.0, 1.05 * radius),
            (height + 0.12, radius),
            (height + 0.22, 0.85 * radius),
            (height + 0.3, 0.45 * radius),
        ];
        post(&mut fixed, foot, &rings);
        let metal = if boat.d.upper == OAK { BRONZE } else { GREY };
        // Small thick panes look out all round under the lid.
        let panes = foot.y + height + 0.06..foot.y + height + 0.15;
        return Some(Above {
            fixed: painted(
                &fixed,
                |p| {
                    if panes.contains(&p.y) { WINDOW } else { metal }
                },
            ),
            scope: None,
        });
    }
    let foot = boat.scope_foot();
    let rise = -foot.y;
    for k in 0..boat.d.masts {
        let at = foot - Vec3::X * (MAST_GAP_M * (k + 1) as f32);
        // The first a stout one for air or radio, the next a thin aerial.
        let (up, tube, head) = [(0.62, 0.13, 0.19), (0.85, 0.05, 0.05)][k as usize % 2];
        let high = rise + up * SCOPE_M;
        let rings = [
            (0.0, tube),
            (high - 0.45, tube),
            (high - 0.38, head),
            (high - 0.05, head),
            (high, 0.6 * head),
        ];
        post(&mut fixed, at, &rings);
    }
    if fixed.is_empty() {
        // A collar about the only periscope.
        post(
            &mut fixed,
            foot,
            &[(0.0, 1.5 * TUBE_M), (0.4, 1.5 * TUBE_M)],
        );
    }
    let high = rise + SCOPE_M;
    let mut scope = Builder::default();
    let rings = [
        (0.0, TUBE_M),
        (high - 0.75, TUBE_M),
        (high - 0.62, HEAD_M),
        (high - 0.04, HEAD_M),
        (high, 0.6 * HEAD_M),
    ];
    post(&mut scope, Vec3::ZERO, &rings);
    // The head's window looks out ahead of it.
    let mut window = Builder::default();
    window.cuboid(
        Vec3::new(0.07, high - 0.2, 0.0),
        Vec3::new(0.10, 0.24, 0.15),
        Quat::IDENTITY,
    );
    let mut mesh = painted(&scope, |_| GREY);
    mesh.merge(&painted(&window, |_| WINDOW))
        .expect("the parts share their attributes");
    Some(Above {
        fixed: painted(&fixed, |_| GREY * 0.8),
        scope: Some((mesh, foot)),
    })
}

/// A submarine's heights for its colliders: its deck, lying under the water, and the top of its
/// periscope or turret.
pub fn heights(type_id: &str, h: &Hull) -> Option<KitHeights> {
    let boat = Boat::new(type_id, h)?;
    let (x, top) = boat.top();
    let (top_m, top_x_m) = if boat.has_scope() {
        (SCOPE_M, boat.scope_foot().x)
    } else {
        (top, x)
    };
    Some(KitHeights {
        deck_m: boat.deck_top(0.0),
        top_m,
        top_x_m,
    })
}

/// The fin's box, for a submarine of `type_id` at `pose`.
pub fn fin_obstacle(type_id: &str, h: &Hull, pose: &BoatPose) -> Option<Obstacle> {
    let boat = Boat::new(type_id, h)?;
    let Top::Fin { size, .. } = boat.d.top else {
        return None;
    };
    let (x, top) = boat.top();
    let ahead = pose.heading * f64::from(x);
    Some(Obstacle::OrientedBox {
        centre_m: pose.at_m + DVec3::new(ahead.x, f64::from(top - size.y / 2.0), ahead.y),
        half_m: size / 2.0,
        yaw: pose.yaw(),
    })
}

/// How dark (opacity) the hull shows through the surface, over the middle of its back.
const SHADE: f32 = 0.34;
/// The feather's length (m) behind a periscope, and its foam's opacity at the tube.
pub const FEATHER_M: f32 = 26.0;
const FEATHER_ALPHA: f32 = 0.75;

/// Triangles lying on the water, each corner with its colour and opacity.
#[derive(Default)]
struct Film {
    at: Vec<[f32; 3]>,
    colour: Vec<[f32; 4]>,
    corners: Vec<u32>,
}

impl Film {
    /// A strip along `rows` of points across it, each `(x, z, opacity)`.
    fn strip<const N: usize>(&mut self, tint: Vec3, rows: impl Iterator<Item = [Vec3; N]>) {
        let base = self.at.len() as u32;
        let mut count = 0;
        for row in rows {
            count += 1;
            for p in row {
                self.at.push([p.x, 0.0, p.y]);
                self.colour.push(tint.extend(p.z).to_array());
            }
        }
        let n = N as u32;
        for r in 1..count {
            let (a, b) = (base + (r - 1) * n, base + r * n);
            for k in 0..n - 1 {
                self.corners
                    .extend([a + k, b + k, b + k + 1, a + k, b + k + 1, a + k + 1]);
            }
        }
    }

    fn mesh(self) -> Mesh {
        let n = self.at.len();
        Mesh::new(
            PrimitiveTopology::TriangleList,
            // It is laid on the swell as that passes ([`lay_on`]).
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.at)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; n])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 0.0]; n])
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colour)
        .with_inserted_indices(Indices::U32(self.corners))
    }
}

/// What the surface shows of a submarine of `type_id` with this hull, lying in the plane `y = 0`
/// about its middle: its shape, darker than the water and soft at its edges, and over that the
/// foam its periscope draws.
pub fn surface_mesh(type_id: &str, h: &Hull) -> Option<Mesh> {
    let boat = Boat::new(type_id, h)?;
    let mut film = Film::default();
    // The deeper its back, the fainter.
    let shade = SHADE * (-0.05 * (-boat.deck_top(0.0)).max(0.0)).exp();
    film.strip(
        Vec3::new(0.004, 0.020, 0.028),
        (0..=32).map(|i| {
            let x = -boat.half_l * 1.03 * (PI * i as f32 / 32.0).cos();
            let half = boat.half_b * boat.fullness(x.clamp(-boat.half_l, boat.half_l));
            let ends = (half / boat.half_b).min(1.0);
            [-1.25, -0.7, 0.0, 0.7, 1.25].map(|across: f32| {
                let alpha = if across.abs() > 1.0 {
                    0.0
                } else {
                    shade * ends
                };
                Vec3::new(x, across * half.max(0.05), alpha)
            })
        }),
    );
    let [x, radius, length] = boat.feather();
    let foam = Vec3::splat(0.92);
    let fade = |t: f32| FEATHER_ALPHA * (1.0 - t) * (1.0 - t);
    // The two arms, spreading from the tube.
    for side in [-1.0f32, 1.0] {
        film.strip(
            foam,
            (0..=10).map(|i| {
                let t = i as f32 / 10.0;
                let back = t * length;
                let mid = side * (0.7 * radius + back * KELVIN_HALF_ANGLE.tan());
                let half = 0.12 + 0.55 * t;
                [
                    Vec3::new(x + radius - back, mid - half, 0.0),
                    Vec3::new(x + radius - back, mid, fade(t)),
                    Vec3::new(x + radius - back, mid + half, 0.0),
                ]
            }),
        );
    }
    // The broken water between them, straight astern.
    film.strip(
        foam,
        (0..=10).map(|i| {
            let t = i as f32 / 10.0;
            let half = 1.6 * radius + 0.35 + 0.9 * t;
            let at = x + 1.5 * radius - 0.8 * t * length;
            [-half, 0.0, half]
                .map(|z| Vec3::new(at, z, if z == 0.0 { fade(t) } else { 0.15 * fade(t) }))
        }),
    );
    Some(film.mesh())
}

/// Lays a [`surface_mesh`] on the water: every point as high as `height_m` says the sea stands
/// there, by its place in the boat's axes.
pub fn lay_on(mesh: &mut Mesh, height_m: impl Fn(Vec2) -> f32) {
    if let Some(VertexAttributeValues::Float32x3(points)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    {
        for p in points {
            p[1] = height_m(Vec2::new(p[0], p[2]));
        }
    }
}

/// Whether a submarine of `type_id` lies awash and so rises and falls with the swell; a deeper
/// one keeps its depth.
pub fn is_awash(type_id: &str) -> bool {
    design(type_id).is_some_and(|d| matches!(d.top, Top::Turret { .. }))
}

/// The farthest any of [`surface_mesh`] lies from the boat's middle (m).
pub fn surface_reach_m(type_id: &str, h: &Hull) -> Option<f32> {
    let boat = Boat::new(type_id, h)?;
    let [x, _, length] = boat.feather();
    Some((1.03 * boat.half_l + boat.half_b).max(1.1 * length - x))
}

#[cfg(test)]
mod tests {
    use timefly_core::maritime::{VesselType, shipped_table, shipped_vessels};

    use super::super::kits::kit;
    use super::*;

    fn types() -> impl Iterator<Item = (&'static VesselType, Boat)> {
        let types = &shipped_table().types;
        types
            .iter()
            .filter_map(|t| Some((t, Boat::new(&t.id, &t.hull)?)))
    }

    fn points(mesh: &Mesh) -> Vec<Vec3> {
        let p = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        let p = p.as_float3().unwrap();
        p.iter().map(|p| Vec3::from_array(*p)).collect()
    }

    #[test]
    fn every_design_is_a_type_of_the_table_that_sails_and_has_no_kit() {
        assert_eq!(types().count(), DESIGNS.len());
        for d in DESIGNS {
            assert!(kit(d.id).is_none(), "{}", d.id);
            assert!(
                shipped_vessels().iter().any(|v| v.type_id == d.id),
                "{}",
                d.id
            );
        }
        assert!(!is_submarine("cargo-ship"));
    }

    /// Only the periscope and masts, or the lid of a turret, stand out of the water.
    #[test]
    fn a_submarine_keeps_under_the_water_but_for_its_periscope() {
        for (t, boat) in types() {
            let id = &t.id;
            let (l, b, d) = (boat.half_l, boat.half_b, -boat.keel);
            let below = below(id, &t.hull).unwrap();
            for p in points(&below.hull) {
                assert!(p.is_finite(), "{id}");
                assert!(p.y < 0.0, "{id} breaks the surface: {p}");
                assert!(p.y > -d - 0.05, "{id}: {p}");
                assert!(p.x.abs() < 1.02 * l, "{id}: {p}");
                assert!(p.z.abs() < 1.45 * b + 0.1, "{id}: {p}");
            }
            let (screw, places) = below.screw.unwrap();
            let reach = points(&screw)
                .iter()
                .map(|p| p.yz().length())
                .fold(0.0, f32::max);
            assert_eq!(places.len(), boat.d.screws.unsigned_abs() as usize, "{id}");
            for at in places {
                assert!(at.y + reach < -0.1 && at.y - reach > -d, "{id}: {at}");
            }
            let above = above(id, &t.hull).unwrap();
            let high = |mesh: &Mesh| points(mesh).iter().map(|p| p.y).fold(f32::MIN, f32::max);
            let heights = heights(id, &t.hull).unwrap();
            assert!(heights.deck_m < 0.0, "{id}");
            match above.scope {
                Some((mesh, foot)) => {
                    let top = foot.y + high(&mesh);
                    assert!((top - SCOPE_M).abs() < 0.01, "{id}: {top}");
                    assert!((top - heights.top_m).abs() < 0.01, "{id}");
                    assert!(high(&above.fixed) < top, "{id}");
                    // The fin lies well down, but not so deep that the periscope is a pole.
                    let fin = boat.top().1;
                    assert!((-4.5..-1.5).contains(&fin), "{id}: {fin}");
                }
                None => {
                    let top = high(&above.fixed);
                    assert!((0.1..0.6).contains(&top), "{id}: {top}");
                    assert!((top - heights.top_m).abs() < 0.05, "{id}");
                }
            }
        }
    }

    #[test]
    fn the_surface_shows_foam_at_the_periscope_and_the_hull_under_it() {
        for (t, boat) in types() {
            let mesh = surface_mesh(&t.id, &t.hull).unwrap();
            let reach = surface_reach_m(&t.id, &t.hull).unwrap();
            let at = points(&mesh);
            assert!(at.iter().all(|p| p.y == 0.0 && p.is_finite()), "{}", t.id);
            let far = at.iter().map(|p| p.length()).fold(0.0, f32::max);
            assert!(far <= reach && far > 0.9 * boat.half_l, "{}: {far}", t.id);
            let colours = mesh.attribute(Mesh::ATTRIBUTE_COLOR).unwrap();
            let VertexAttributeValues::Float32x4(colours) = colours else {
                panic!("vertex colours");
            };
            let pale = colours.iter().filter(|c| c[0] > 0.5 && c[3] > 0.7).count();
            let dark = colours.iter().filter(|c| c[0] < 0.1 && c[3] > 0.1).count();
            assert!(pale > 0 && dark > 10, "{}: {pale} {dark}", t.id);
        }
    }

    #[test]
    fn the_foam_rides_the_swell_and_a_boat_awash_with_it() {
        let hull = types().find(|(t, _)| t.id == "kilo-submarine").unwrap().0;
        let mut mesh = surface_mesh(&hull.id, &hull.hull).unwrap();
        lay_on(&mut mesh, |at| 0.1 * at.x - 0.2 * at.y);
        for p in points(&mesh) {
            assert!((p.y - (0.1 * p.x - 0.2 * p.z)).abs() < 1e-4, "{p}");
        }
        assert!(is_awash("turtle") && is_awash("holland-submarine"));
        assert!(!is_awash("kilo-submarine") && !is_awash("cargo-ship"));
    }

    #[test]
    fn a_fin_is_in_the_nymphs_way() {
        let pose = BoatPose {
            at_m: DVec3::new(100.0, 5.0, 200.0),
            level_m: 5.0,
            heading: bevy::math::DVec2::Y,
            roll: 0.0,
            pitch: 0.0,
            sail: 0.0,
        };
        for (t, boat) in types() {
            let Some(Obstacle::OrientedBox {
                centre_m, half_m, ..
            }) = fin_obstacle(&t.id, &t.hull, &pose)
            else {
                assert!(!boat.has_scope(), "{}", t.id);
                continue;
            };
            assert!((centre_m.x - 100.0).abs() < 1e-6, "{}", t.id);
            let (x, top) = boat.top();
            assert!((centre_m.z - 200.0 - f64::from(x)).abs() < 1e-4, "{}", t.id);
            let high = centre_m.y + f64::from(half_m.y);
            assert!((high - 5.0 - f64::from(top)).abs() < 1e-4, "{}", t.id);
        }
    }
}

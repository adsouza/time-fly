//! Ferries with a bow at each end ([`super::craft`]): the Staten Island Ferry through its years,
//! New York's steam ferries from Fulton's twin hulls to the railroads' screw boats, and the boats of
//! other harbours that sail either end first, from Hong Kong's Star Ferry to Puget Sound's.
//!
//! All but the twin hulls are one build ([`Look`]): a hull with a wide rounded deck over it, tiers of
//! cabins ([`Tier`]) and a pilothouse at each end. Side-wheelers add paddle boxes and a walking beam.

use std::f32::consts::{PI, TAU};

use crate::prelude::*;
use timefly_core::maritime::Hull;
use timefly_geom::{Builder, oval, taper};

use super::craft::{Craft, Layers, Lines};
use super::ferry::{CREAM, MAROON, MUNICIPAL_ORANGE as ORANGE, WHITE, finished, plan, rail, slab};

const GLASS: [u8; 3] = [30, 40, 48];
const SHADE: [u8; 3] = [38, 36, 34];
const PLANK: [u8; 3] = [150, 134, 110];
const STEEL_DECK: [u8; 3] = [104, 108, 110];
const TAR: [u8; 3] = [116, 112, 104];
const BLACK: [u8; 3] = [26, 26, 28];
const IRON: [u8; 3] = [92, 92, 94];
const OAK: [u8; 3] = [112, 82, 54];
const GOLD: [u8; 3] = [196, 158, 72];
const CANVAS: [u8; 3] = [226, 218, 196];
const DARK_GREEN: [u8; 3] = [34, 66, 52];
const BUFF: [u8; 3] = [206, 172, 116];
const NAVY: [u8; 3] = [28, 40, 78];
const STAR_GREEN: [u8; 3] = [32, 96, 70];
const STRAIT_BLUE: [u8; 3] = [32, 84, 150];

/// A deck of cabins, one over another.
struct Tier {
    /// Half its length and width as shares of the deck's.
    half: Vec2,
    high_m: f32,
    paint: [u8; 3],
    /// How far up its walls its windows begin and end (shares), and how wide each is (m).
    windows: [f32; 2],
    pane_m: f32,
    /// How far (m) its roof reaches past its ends, on posts over an open deck.
    porch_m: f32,
}

/// A double-ender's looks.
struct Look {
    hull: [u8; 3],
    /// The edge of its main deck and of its roofs.
    trim: [u8; 3],
    /// The width of its hull at the water as a share of its beam.
    slim: f32,
    /// The main deck over the water (m), and how thick its edge is.
    deck_m: f32,
    edge_m: f32,
    /// How square its decks' ends are (the power of an oval's equation).
    square: f32,
    tiers: &'static [Tier],
    pilothouse: [u8; 3],
    /// Its stacks' colour, their radius and height over the roof (m), and how far to each side they
    /// stand; 0 for a single one.
    stack: ([u8; 3], [f32; 3]),
    steam: bool,
    side_wheels: bool,
    boats: usize,
}

const fn tier(half: [f32; 2], high_m: f32, paint: [u8; 3]) -> Tier {
    Tier {
        half: Vec2::from_array(half),
        high_m,
        paint,
        windows: [0.36, 0.82],
        pane_m: 1.5,
        porch_m: 3.0,
    }
}

static SIDE_WHEELER: Look = Look {
    hull: WHITE,
    trim: [120, 52, 40],
    slim: 0.55,
    deck_m: 1.9,
    edge_m: 0.4,
    square: 3.0,
    tiers: &[
        Tier {
            porch_m: 4.5,
            ..tier([0.72, 0.93], 3.3, WHITE)
        },
        Tier {
            windows: [0.3, 0.8],
            pane_m: 1.1,
            porch_m: 0.5,
            ..tier([0.42, 0.34], 1.2, WHITE)
        },
    ],
    pilothouse: WHITE,
    stack: (BLACK, [0.62, 8.5, 0.0]),
    steam: true,
    side_wheels: true,
    boats: 1,
};

static LONG_SIDE_WHEELER: Look = Look {
    tiers: &[
        Tier {
            porch_m: 5.0,
            ..tier([0.76, 0.93], 3.5, WHITE)
        },
        Tier {
            porch_m: 6.0,
            ..tier([0.62, 0.8], 2.7, WHITE)
        },
    ],
    trim: [70, 74, 78],
    deck_m: 2.1,
    stack: (BLACK, [0.8, 7.5, 0.0]),
    boats: 2,
    ..SIDE_WHEELER
};

static SCREW_STEAMER: Look = Look {
    hull: BLACK,
    trim: WHITE,
    slim: 0.7,
    deck_m: 2.2,
    edge_m: 0.5,
    square: 3.2,
    tiers: &[
        Tier {
            porch_m: 5.0,
            ..tier([0.78, 0.94], 3.7, DARK_GREEN)
        },
        Tier {
            porch_m: 6.5,
            ..tier([0.64, 0.82], 2.8, WHITE)
        },
    ],
    pilothouse: WHITE,
    stack: (BUFF, [0.95, 9.0, 0.0]),
    steam: true,
    side_wheels: false,
    boats: 2,
};

static MAROON_STEAMER: Look = Look {
    hull: BLACK,
    trim: [92, 28, 30],
    tiers: &[
        Tier {
            porch_m: 4.5,
            ..tier([0.82, 0.95], 4.1, MAROON)
        },
        Tier {
            porch_m: 6.0,
            ..tier([0.7, 0.86], 2.8, MAROON)
        },
        Tier {
            porch_m: 1.0,
            ..tier([0.3, 0.42], 2.5, MAROON)
        },
    ],
    pilothouse: MAROON,
    stack: (BLACK, [1.15, 8.0, 0.0]),
    boats: 3,
    ..SCREW_STEAMER
};

static KENNEDY: Look = Look {
    hull: ORANGE,
    trim: IRON,
    slim: 0.82,
    deck_m: 2.6,
    edge_m: 0.5,
    square: 3.0,
    tiers: &[
        Tier {
            windows: [0.5, 0.78],
            pane_m: 1.8,
            porch_m: 5.0,
            ..tier([0.84, 0.97], 4.7, ORANGE)
        },
        Tier {
            pane_m: 1.8,
            porch_m: 7.5,
            ..tier([0.7, 0.9], 2.9, ORANGE)
        },
        Tier {
            pane_m: 1.8,
            porch_m: 6.0,
            ..tier([0.5, 0.74], 2.8, ORANGE)
        },
    ],
    pilothouse: ORANGE,
    stack: (NAVY, [1.7, 6.0, 0.0]),
    steam: false,
    side_wheels: false,
    boats: 3,
};

static OLLIS: Look = Look {
    trim: NAVY,
    square: 2.5,
    edge_m: 0.7,
    tiers: &[
        Tier {
            windows: [0.46, 0.74],
            pane_m: 2.2,
            porch_m: 6.0,
            ..tier([0.8, 0.98], 5.0, ORANGE)
        },
        Tier {
            windows: [0.3, 0.8],
            pane_m: 2.2,
            porch_m: 7.0,
            ..tier([0.7, 0.92], 3.1, ORANGE)
        },
        Tier {
            windows: [0.3, 0.8],
            pane_m: 2.2,
            porch_m: 8.0,
            ..tier([0.56, 0.8], 3.0, ORANGE)
        },
    ],
    stack: (IRON, [0.8, 6.5, 3.6]),
    ..KENNEDY
};

static STAR: Look = Look {
    hull: STAR_GREEN,
    trim: WHITE,
    slim: 0.86,
    deck_m: 1.5,
    edge_m: 0.35,
    square: 2.6,
    tiers: &[
        Tier {
            windows: [0.42, 0.86],
            porch_m: 2.6,
            ..tier([0.76, 0.94], 2.3, STAR_GREEN)
        },
        Tier {
            windows: [0.38, 0.88],
            porch_m: 3.0,
            ..tier([0.66, 0.9], 2.2, WHITE)
        },
    ],
    pilothouse: WHITE,
    stack: (STAR_GREEN, [0.55, 2.6, 0.0]),
    steam: false,
    side_wheels: false,
    boats: 1,
};

static LADY: Look = Look {
    hull: [30, 62, 46],
    trim: [120, 78, 44],
    tiers: &[
        Tier {
            windows: [0.42, 0.86],
            porch_m: 2.4,
            ..tier([0.78, 0.92], 2.3, [138, 92, 54])
        },
        Tier {
            windows: [0.4, 0.88],
            porch_m: 3.2,
            ..tier([0.6, 0.86], 2.2, CREAM)
        },
    ],
    pilothouse: [138, 92, 54],
    stack: (BLACK, [0.5, 5.2, 0.0]),
    steam: true,
    ..STAR
};

static FLEETER: Look = Look {
    hull: [24, 88, 62],
    trim: [24, 88, 62],
    slim: 0.94,
    deck_m: 1.6,
    edge_m: 0.3,
    square: 4.0,
    tiers: &[
        Tier {
            windows: [0.34, 0.86],
            pane_m: 1.3,
            porch_m: 1.2,
            ..tier([0.8, 0.92], 2.4, CREAM)
        },
        Tier {
            windows: [0.34, 0.88],
            pane_m: 1.3,
            porch_m: 1.6,
            ..tier([0.56, 0.7], 2.2, CREAM)
        },
    ],
    pilothouse: CREAM,
    stack: ([24, 88, 62], [0.35, 1.8, 1.5]),
    ..STAR
};

static MANLY: Look = Look {
    hull: [24, 88, 62],
    trim: [24, 88, 62],
    slim: 0.9,
    deck_m: 2.4,
    edge_m: 0.5,
    square: 2.6,
    tiers: &[
        Tier {
            windows: [0.4, 0.8],
            pane_m: 1.8,
            porch_m: 4.0,
            ..tier([0.8, 0.96], 3.0, CREAM)
        },
        Tier {
            windows: [0.36, 0.82],
            pane_m: 1.8,
            porch_m: 6.0,
            ..tier([0.7, 0.9], 2.8, CREAM)
        },
    ],
    pilothouse: CREAM,
    stack: ([24, 88, 62], [1.5, 4.6, 0.0]),
    steam: false,
    side_wheels: false,
    boats: 2,
};

static EVERGREEN: Look = Look {
    hull: WHITE,
    trim: [20, 92, 72],
    slim: 0.8,
    deck_m: 3.0,
    edge_m: 0.7,
    square: 2.6,
    tiers: &[
        Tier {
            windows: [0.5, 0.76],
            pane_m: 3.0,
            porch_m: 6.0,
            ..tier([0.86, 0.98], 5.2, WHITE)
        },
        Tier {
            windows: [0.32, 0.8],
            pane_m: 2.4,
            porch_m: 9.0,
            ..tier([0.7, 0.92], 3.2, WHITE)
        },
        Tier {
            windows: [0.36, 0.8],
            pane_m: 2.4,
            porch_m: 8.0,
            ..tier([0.42, 0.6], 2.8, WHITE)
        },
    ],
    pilothouse: WHITE,
    stack: ([20, 92, 72], [1.25, 6.0, 3.4]),
    steam: false,
    side_wheels: false,
    boats: 2,
};

static STRAIT: Look = Look {
    trim: STRAIT_BLUE,
    deck_m: 2.6,
    edge_m: 0.6,
    square: 3.4,
    tiers: &[
        Tier {
            windows: [0.58, 0.78],
            pane_m: 3.0,
            porch_m: 4.0,
            ..tier([0.86, 0.98], 4.8, WHITE)
        },
        Tier {
            windows: [0.34, 0.8],
            pane_m: 2.2,
            porch_m: 6.0,
            ..tier([0.68, 0.92], 2.9, WHITE)
        },
    ],
    stack: (STRAIT_BLUE, [1.0, 4.4, 2.6]),
    ..EVERGREEN
};

static SHUTTLE: Look = Look {
    hull: WHITE,
    trim: STRAIT_BLUE,
    slim: 0.86,
    deck_m: 1.7,
    edge_m: 0.4,
    square: 5.0,
    tiers: &[
        Tier {
            windows: [0.4, 0.82],
            pane_m: 1.7,
            porch_m: 3.0,
            ..tier([0.7, 0.95], 3.2, WHITE)
        },
        Tier {
            windows: [0.34, 0.84],
            porch_m: 3.4,
            ..tier([0.5, 0.78], 2.4, WHITE)
        },
    ],
    pilothouse: WHITE,
    stack: (STRAIT_BLUE, [0.5, 2.8, 2.2]),
    steam: false,
    side_wheels: false,
    boats: 1,
};

static ISLAND: Look = Look {
    hull: BLACK,
    trim: BLACK,
    square: 3.4,
    tiers: &[
        Tier {
            windows: [0.4, 0.86],
            pane_m: 1.6,
            porch_m: 3.4,
            ..tier([0.74, 0.94], 2.6, WHITE)
        },
        Tier {
            windows: [0.42, 0.9],
            pane_m: 1.6,
            porch_m: 4.0,
            ..tier([0.52, 0.86], 2.3, WHITE)
        },
    ],
    stack: (BLACK, [0.6, 2.4, 0.0]),
    boats: 2,
    ..SHUTTLE
};

static SEABUS: Look = Look {
    hull: NAVY,
    trim: NAVY,
    slim: 0.96,
    deck_m: 1.5,
    edge_m: 0.3,
    square: 7.0,
    tiers: &[Tier {
        windows: [0.26, 0.84],
        pane_m: 1.6,
        porch_m: 1.4,
        ..tier([0.86, 0.95], 3.0, WHITE)
    }],
    stack: (NAVY, [0.4, 1.6, 2.6]),
    boats: 0,
    ..SHUTTLE
};

/// The one build's look for `type_id`; `None` for another type.
fn look(type_id: &str) -> Option<&'static Look> {
    Some(match type_id {
        "sidewheel-ferry" => &SIDE_WHEELER,
        "beam-ferry" => &LONG_SIDE_WHEELER,
        "steam-ferry" => &SCREW_STEAMER,
        "staten-island-steamer" => &MAROON_STEAMER,
        "kennedy-ferry" => &KENNEDY,
        "ollis-ferry" => &OLLIS,
        "star-ferry" => &STAR,
        "lady-ferry" => &LADY,
        "first-fleeter" => &FLEETER,
        "manly-ferry" => &MANLY,
        "evergreen-ferry" => &EVERGREEN,
        "strait-ferry" => &STRAIT,
        "shuttle-ferry" => &SHUTTLE,
        "island-ferry" => &ISLAND,
        "seabus" => &SEABUS,
        _ => return None,
    })
}

/// Whether `type_id` is a ferry that sails either end first.
pub fn is_double_ended(type_id: &str) -> bool {
    type_id == "twin-ferry" || look(type_id).is_some()
}

/// A level outline with rounded ends: half its length and width, and the power of its equation.
#[derive(Clone, Copy)]
struct Oval {
    half: Vec2,
    square: f32,
}

/// Segments round an outline.
const ROUND: usize = 56;

impl Oval {
    /// The point `t` of the way round, from the end ahead by starboard, `out` metres out.
    fn at(&self, t: f32, out: f32) -> Vec2 {
        let (s, c) = (t * TAU).sin_cos();
        let power = |v: f32| v.signum() * v.abs().powf(2.0 / self.square);
        (self.half + out) * Vec2::new(power(c), power(s))
    }

    fn half_at(&self, x: f32) -> f32 {
        let u = (x / self.half.x).abs().min(1.0);
        self.half.y * (1.0 - u.powf(self.square)).powf(1.0 / self.square)
    }

    fn wall(&self, b: &mut Builder, [low, high]: [f32; 2], out: f32) {
        loft(b, (self, low), (self, high), out);
    }

    /// A level face at `y`, seen from above or from below.
    fn face(&self, b: &mut Builder, y: f32, above: bool) {
        b.sheet(1, 24, |s, t| {
            let x = -self.half.x * (PI * s).cos();
            let side = if above { 2.0 * t - 1.0 } else { 1.0 - 2.0 * t };
            Vec3::new(x, y, side * self.half_at(x))
        });
    }

    /// A deck or a roof, `edge` round a floor of `floor`, its top at `y`.
    fn deck(
        &self,
        gloss: &mut Layers,
        matte: &mut Layers,
        [edge, floor]: [[u8; 3]; 2],
        y: f32,
        thick: f32,
    ) {
        self.wall(gloss.of(edge), [y - thick, y], 0.0);
        self.face(gloss.of(edge), y - thick, false);
        self.face(matte.of(floor), y, true);
    }

    /// Its outline as points at `y`, `inset` metres in.
    fn line(&self, y: f32, inset: f32) -> Vec<Vec3> {
        let at = |k: usize| self.at(k as f32 / ROUND as f32, -inset);
        (0..=ROUND).map(|k| at(k).extend(y).xzy()).collect()
    }
}

/// The skin between an outline at one height and an outline above it.
fn loft(b: &mut Builder, (low, foot): (&Oval, f32), (high, top): (&Oval, f32), out: f32) {
    b.sheet(ROUND, 1, |s, t| {
        let (a, z) = (high.at(t, out).extend(top), low.at(t, out).extend(foot));
        a.lerp(z, s).xzy()
    });
}

/// A rail with posts along `points`, of flat bars: a deck's edge is long.
fn railing(b: &mut Builder, points: &[Vec3], high: f32) {
    let up = |y: f32| Vec3::Y * y;
    for w in points.windows(2) {
        for y in [high, high * 0.66, high * 0.33] {
            b.sheet(1, 1, |s, t| w[0].lerp(w[1], s) + up(y - 0.06 * t));
        }
        let n = (w[0].distance(w[1]) / 2.0).ceil() as usize;
        let along = (w[1] - w[0]).normalize_or(Vec3::X) * 0.07;
        for k in 0..n {
            let foot = w[0].lerp(w[1], k as f32 / n as f32);
            b.sheet(1, 1, |s, t| foot + along * s + up(high * t));
        }
    }
}

/// Windows round `oval` between two heights, each `pane` metres wide with a post between, but for
/// those within `mouth` metres of the middle of an end.
fn windows(b: &mut Builder, oval: &Oval, [sill, head]: [f32; 2], pane: f32, mouth: f32) {
    const FINE: usize = 720;
    let at = |k: usize| oval.at(k as f32 / FINE as f32, 0.04);
    let mut far = vec![0.0];
    for k in 0..FINE {
        far.push(far[k] + at(k).distance(at(k + 1)));
    }
    let n = (far[FINE] / pane).round().max(8.0);
    let on = |s: f32| {
        let k = far.partition_point(|f| *f < s * far[FINE]).clamp(1, FINE);
        let share = (s * far[FINE] - far[k - 1]) / (far[k] - far[k - 1]).max(1e-6);
        at(k - 1).lerp(at(k), share)
    };
    for k in 0..n as usize {
        let (a, z) = (on((k as f32 + 0.1) / n), on((k as f32 + 0.9) / n));
        if ((a + z) / 2.0).y.abs() < mouth {
            continue;
        }
        b.sheet(1, 1, |s, t| {
            a.lerp(z, t).extend(head + (sill - head) * s).xzy()
        });
    }
}

/// A round pilothouse with windows all about, its foot at `at`, a modern one no larger than `most`
/// (half its length and width, m); returns its top's height.
fn pilothouse(
    gloss: &mut Layers,
    matte: &mut Layers,
    look: &Look,
    at: Vec3,
    most: Option<Vec2>,
) -> f32 {
    let (half, square, high) = if let Some(most) = most {
        (Vec2::new(2.3, 3.4).min(most), 4.0, 2.7)
    } else {
        (Vec2::splat(1.45), 2.2, 2.5)
    };
    let shape = Oval { half, square };
    let mut one = [Layers::default(), Layers::default()];
    let [skin, roof] = &mut one;
    shape.wall(skin.of(look.pilothouse), [0.0, high], 0.0);
    windows(
        skin.of(GLASS),
        &shape,
        [high * 0.42, high * 0.84],
        0.95,
        0.0,
    );
    let eaves = Oval {
        half: half + 0.3,
        square,
    };
    eaves.deck(skin, roof, [look.trim, TAR], high + 0.14, 0.14);
    skin.of(GOLD)
        .prism(Vec3::Y * high, Vec3::Y * (high + 1.5), 0.06);
    let [skin, roof] = one;
    gloss.place(&skin, |p| p + at);
    matte.place(&roof, |p| p + at);
    at.y + high + 0.14
}

/// The walking beam on its frame through the roof at `y`, `at` metres ahead of the middle.
fn walking_beam(gloss: &mut Layers, metal: &mut Layers, at: f32, y: f32) {
    let (axle, half) = (y + 3.4, 3.9);
    let frame = gloss.of(WHITE);
    for side in [-0.75, 0.75] {
        for foot in [-2.1, 2.1] {
            frame.prism(
                Vec3::new(at + foot, y - 0.2, side * 1.3),
                Vec3::new(at, axle, side),
                0.16,
            );
        }
        frame.prism(
            Vec3::new(at - 1.0, y + 1.6, side * 1.1),
            Vec3::new(at + 1.0, y + 1.6, side * 1.1),
            0.1,
        );
    }
    let iron = metal.of(BLACK);
    let tilt = Quat::from_rotation_z(0.16);
    let on = |x: f32, up: f32| Vec3::new(at, axle, 0.0) + tilt * Vec3::new(x, up, 0.0);
    let ring = [on(-half, 0.0), on(0.0, 1.05), on(half, 0.0), on(0.0, -1.05)];
    for k in 0..4 {
        iron.prism(ring[k], ring[(k + 1) % 4], 0.17);
    }
    iron.prism(ring[0], ring[2], 0.14);
    iron.prism(ring[1], ring[3], 0.14);
    iron.prism(on(0.0, 0.0) - Vec3::Z, on(0.0, 0.0) + Vec3::Z, 0.18);
    // The rods down to the cylinder and to the crank.
    for end in [ring[0], ring[2]] {
        iron.prism(end, end.with_y(y - 0.2), 0.09);
    }
}

/// The boxes over the paddle wheels, from `inner` to `outer` metres out, their middles at `y`.
fn paddle_boxes(gloss: &mut Layers, look: &Look, y: f32, radius: f32, [inner, outer]: [f32; 2]) {
    for side in [-1.0f32, 1.0] {
        let skin = gloss.of(WHITE);
        let (low, high) = (inner.min(outer), inner.max(outer));
        let across = if side > 0.0 {
            [low, high]
        } else {
            [-high, -low]
        };
        skin.sheet(1, 20, |s, t| {
            let (up, x) = (PI * (1.0 - s)).sin_cos();
            let z = across[0] + (across[1] - across[0]) * t;
            Vec3::new(radius * x, y + radius * up, z)
        });
        skin.sheet(6, 12, |s, t| {
            let up = (PI / 2.0 * (1.0 - s)).sin();
            let wide = (1.0 - up * up).max(0.0).sqrt();
            let x = side * (1.0 - 2.0 * t) * wide;
            Vec3::new(radius * x, y + radius * up, side * outer)
        });
        // A gilded fan, and louvres under it.
        let on = |angle: f32, r: f32| {
            let (up, x) = angle.sin_cos();
            Vec3::new(r * x, y + r * up, side * (outer + 0.03))
        };
        let fan = gloss.of(look.trim);
        for k in 1..12 {
            let angle = PI * k as f32 / 12.0;
            fan.prism(on(angle, radius * 0.3), on(angle, radius * 0.88), 0.06);
        }
        let gilt = gloss.of(GOLD);
        for r in [0.28, 0.92] {
            for k in 0..16 {
                let angle = |k: usize| PI * k as f32 / 16.0;
                gilt.prism(on(angle(k), radius * r), on(angle(k + 1), radius * r), 0.07);
            }
        }
    }
}

fn double_ender(hull: &Hull, look: &Look) -> Craft {
    let (mut gloss, mut matte, mut metal) =
        (Layers::default(), Layers::default(), Layers::default());
    let half = Vec2::new(hull.length_m as f32, hull.beam_m as f32) / 2.0;
    let draft = hull.draft_m as f32;
    let modern = !look.steam;
    let l = Lines {
        half_length_m: half.x - 0.8,
        half_beam_m: half.y * look.slim,
        draft_m: draft,
        side_m: look.deck_m - look.edge_m - 0.5,
        rise_m: [0.0; 2],
        rise_power: 2.0,
        rocker_m: [draft * 0.5; 2],
        fullness: 2.6,
        floor: 0.6,
        lopsided_m: 0.0,
        square: [0.0; 2],
    };
    l.skin(gloss.of(look.hull));
    // The main deck reaches out over the hull on a flare.
    let main = Oval {
        half,
        square: look.square,
    };
    let wale = Oval {
        half: Vec2::new(l.half_length_m - 1.2, l.half_beam_m - 0.3),
        square: 2.2,
    };
    let under = look.deck_m - look.edge_m;
    loft(
        gloss.of(look.hull),
        (&wale, l.side_m - 0.6),
        (&main, under),
        0.0,
    );
    let floor = if modern { STEEL_DECK } else { PLANK };
    main.deck(
        &mut gloss,
        &mut matte,
        [look.trim, floor],
        look.deck_m,
        look.edge_m,
    );
    let mut y = look.deck_m;
    let mut ends_m = 0.0;
    for (k, tier) in look.tiers.iter().enumerate() {
        let house = Oval {
            half: half * tier.half,
            square: look.square + 2.0,
        };
        let top = y + tier.high_m;
        house.wall(gloss.of(tier.paint), [y, top], 0.0);
        let [sill, head] = tier.windows.map(|share| y + tier.high_m * share);
        // Teams drove in at one end and out at the other.
        let mouth = if k == 0 { house.half.y * 0.42 } else { 0.0 };
        windows(gloss.of(GLASS), &house, [sill, head], tier.pane_m, mouth);
        if k == 0 {
            for end in [-1.0, 1.0] {
                let at = Vec3::new(end * (house.half.x - 0.32), y + tier.high_m * 0.43, 0.0);
                let size = Vec3::new(0.9, tier.high_m * 0.86, 2.0 * mouth);
                matte.of(SHADE).cuboid(at, size, Quat::IDENTITY);
            }
        }
        let roof = Oval {
            half: (house.half + Vec2::new(tier.porch_m, 0.45)).min(half - 0.3),
            square: look.square,
        };
        let above = if k + 1 < look.tiers.len() { floor } else { TAR };
        roof.deck(&mut gloss, &mut matte, [look.trim, above], top + 0.12, 0.22);
        // What holds the roof up over the open ends.
        let posts = gloss.of(tier.paint);
        if tier.porch_m > 2.0 {
            for t in [0.03, 0.07, 0.11, 0.15] {
                let p = roof.at(t, -0.5);
                if p.x > house.half.x {
                    for (x, z) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                        let foot = Vec3::new(x * p.x, y, z * p.y);
                        posts.prism(foot, foot.with_y(top), if modern { 0.13 } else { 0.09 });
                    }
                }
            }
            if k > 0 {
                let below = Oval {
                    half: roof.half.min(half * look.tiers[k - 1].half + 0.2),
                    square: look.square,
                };
                railing(metal.of(IRON), &below.line(y, 0.35), 1.05);
            }
        }
        y = top + 0.12;
        ends_m = roof.half.x;
    }
    let roof_m = y;
    // The gates across the main deck's ends.
    for end in [-1.0, 1.0] {
        let x = half.x * 0.9;
        let z = main.half_at(x) - 0.3;
        let across = [-z, -z * 0.4, z * 0.4, z].map(|z| Vec3::new(end * x, look.deck_m, z));
        railing(metal.of(IRON), &across, 1.15);
    }
    let out = if look.side_wheels {
        ends_m - 2.4
    } else {
        ends_m.max(half.x * 0.62) - 4.0f32.min(half.x * 0.14)
    };
    // One on the upper of two roofs stands farther in than the lower deck's ends.
    for end in [-1.0, 1.0] {
        let first = &look.tiers[0];
        let low = look.side_wheels && look.tiers[1].high_m < 2.0;
        let (x, foot) = if low {
            let x = half.x * first.half.x + first.porch_m - 2.6;
            (x, look.deck_m + first.high_m + 0.12)
        } else {
            (out, roof_m)
        };
        pilothouse(
            &mut gloss,
            &mut matte,
            look,
            Vec3::new(end * x, foot, 0.0),
            modern.then_some(half * Vec2::new(0.12, 0.62)),
        );
    }
    let (paint, [radius, high, apart]) = look.stack;
    let stack_x = if look.side_wheels { half.x * 0.13 } else { 0.0 };
    let sides: &[f32] = if apart > 0.0 { &[-1.0, 1.0] } else { &[0.0] };
    for side in sides {
        let foot = Vec3::new(stack_x, roof_m - 0.2, side * apart);
        let mouth = foot + Vec3::Y * high;
        taper(gloss.of(paint), foot, mouth, radius, radius * 0.94);
        let band = foot + Vec3::Y * (high * 0.8);
        taper(
            gloss.of(BLACK),
            band,
            mouth + Vec3::Y * 0.1,
            radius * 1.03,
            radius * 1.0,
        );
        metal.of(IRON).prism(
            foot + Vec3::X * (radius + 0.25),
            mouth + Vec3::X * (radius + 0.25),
            0.09,
        );
    }
    if apart > 0.0 {
        slab(
            gloss.of(STEEL_DECK),
            plan(-radius * 6.25, radius * 6.25, apart + radius + 0.5),
            roof_m + high * 0.34,
            high * 0.34,
        );
    }
    let mut top_m = roof_m - 0.2 + high;
    if look.side_wheels {
        walking_beam(&mut gloss, &mut metal, -half.x * 0.12, roof_m);
        let cabin = half.y * look.tiers[0].half.y;
        let radius = (look.tiers[0].high_m + 0.9).min(half.x * 0.16);
        paddle_boxes(
            &mut gloss,
            look,
            look.deck_m,
            radius,
            [cabin - 0.4, half.y - 0.12],
        );
        top_m = top_m.max(roof_m + 4.6);
    }
    for k in 0..look.boats {
        let x = (k as f32 - (look.boats - 1) as f32 / 2.0) * half.x * 0.24;
        let tier = &look.tiers[look.tiers.len() - 1];
        let z = (half.y * tier.half.y - 0.6).max(half.y * 0.3);
        for side in [-1.0, 1.0] {
            let at = Vec3::new(x + side * half.x * 0.03, roof_m + 0.75, side * z);
            oval(gloss.of(WHITE), at, Vec3::new(3.1, 0.62, 0.95));
            slab_at(
                gloss.of(CANVAS),
                at + Vec3::Y * 0.4,
                Vec3::new(4.4, 0.16, 1.2),
            );
        }
    }
    let mut below = Builder::default();
    l.skin(&mut below);
    let heights = [roof_m, top_m, stack_x];
    let mut craft = finished([gloss, matte, metal], &below, heights);
    craft.exhaust = look
        .steam
        .then(|| Vec3::new(stack_x, roof_m - 0.1 + high, 0.0))
        .into_iter()
        .collect();
    craft
}

fn slab_at(b: &mut Builder, at: Vec3, size: Vec3) {
    b.cuboid(at, size, Quat::IDENTITY);
}

/// Fulton's ferry: a broad deck over two hulls, its wheel between them.
fn twin(hull: &Hull) -> Craft {
    let (mut gloss, mut matte, mut metal) =
        (Layers::default(), Layers::default(), Layers::default());
    let half = Vec2::new(hull.length_m as f32, hull.beam_m as f32) / 2.0;
    let l = Lines {
        half_length_m: half.x - 0.3,
        half_beam_m: 1.5,
        draft_m: hull.draft_m as f32,
        side_m: 1.0,
        rise_m: [0.0; 2],
        rise_power: 2.0,
        rocker_m: [hull.draft_m as f32 * 0.6; 2],
        fullness: 3.0,
        floor: 0.7,
        lopsided_m: 0.0,
        square: [0.0; 2],
    };
    let mut below = Builder::default();
    let mut one = Builder::default();
    l.skin(&mut one);
    for side in [-1.0, 1.0] {
        let out = Vec3::Z * side * (half.y - 1.75);
        gloss.of(BLACK).append_shifted(&one, out);
        below.append_shifted(&one, out);
    }
    let main = 1.35;
    slab(
        matte.of(OAK),
        plan(-half.x, half.x, half.y),
        main - 0.02,
        0.35,
    );
    slab(
        matte.of(PLANK),
        plan(-half.x + 0.15, half.x - 0.15, half.y - 0.15),
        main,
        0.06,
    );
    // The wheel's box between the hulls, the engine and the boiler ahead and astern of it.
    let boxed = gloss.of(WHITE);
    let radius = 2.1;
    for side in [-1.0f32, 1.0] {
        boxed.sheet(6, 10, |s, t| {
            let up = (PI / 2.0 * (1.0 - s)).sin();
            let wide = (1.0 - up * up).max(0.0).sqrt();
            Vec3::new(
                radius * side * (1.0 - 2.0 * t) * wide,
                main + radius * up,
                side * 1.1,
            )
        });
    }
    boxed.sheet(1, 16, |s, t| {
        let (up, x) = (PI * (1.0 - s)).sin_cos();
        Vec3::new(radius * x, main + radius * up, 1.1 * (2.0 * t - 1.0))
    });
    let iron = metal.of(BLACK);
    iron.cuboid(
        Vec3::new(3.3, main + 0.7, 0.0),
        Vec3::new(1.6, 1.4, 1.5),
        Quat::IDENTITY,
    );
    iron.prism(
        Vec3::new(3.3, main, 0.0),
        Vec3::new(3.3, main + 3.0, 0.0),
        0.2,
    );
    iron.prism(
        Vec3::new(1.7, main + 2.4, 0.9),
        Vec3::new(4.3, main + 2.9, 0.9),
        0.12,
    );
    let brick = matte.of([142, 72, 54]);
    brick.cuboid(
        Vec3::new(-4.2, main + 0.75, 0.0),
        Vec3::new(3.2, 1.5, 1.9),
        Quat::IDENTITY,
    );
    let foot = Vec3::new(-4.6, main + 1.4, 0.0);
    let mouth = foot + Vec3::Y * 6.2;
    taper(gloss.of(BLACK), foot, mouth, 0.3, 0.27);
    // Awnings over the passengers' side and the wagons'.
    let eaves = main + 2.5;
    for side in [-1.0f32, 1.0] {
        let (inner, outer) = (side * 1.3, side * (half.y - 0.3));
        let posts = matte.of(OAK);
        for k in 0..5 {
            let x = (k as f32 / 4.0 - 0.5) * half.x * 1.3;
            for z in [inner, outer] {
                posts.prism(Vec3::new(x, main, z), Vec3::new(x, eaves, z), 0.07);
            }
        }
        let long = half.x * 1.36;
        let at = Vec3::new(0.0, eaves + 0.05, (inner + outer) / 2.0);
        slab_at(
            matte.of(CANVAS),
            at,
            Vec3::new(long, 0.1, (outer - inner).abs() + 0.5),
        );
        let ends = [-half.x + 0.3, half.x - 0.3].map(|x| Vec3::new(x, main, side * (half.y - 0.2)));
        rail(matte.of(OAK), &ends, 1.0);
    }
    // A rudder's tiller at each end.
    for end in [-1.0, 1.0] {
        let foot = Vec3::new(end * (half.x - 0.8), main, 0.0);
        let post = matte.of(OAK);
        post.prism(foot, foot + Vec3::Y * 0.9, 0.09);
        post.prism(
            foot + Vec3::Y * 0.9,
            foot + Vec3::new(-end * 2.2, 1.0, 0.0),
            0.06,
        );
    }
    let mut craft = finished([gloss, matte, metal], &below, [eaves, mouth.y, foot.x]);
    craft.exhaust = vec![mouth];
    craft
}

/// The double-ender of `type_id` with this hull; `None` for another type.
pub fn craft(type_id: &str, hull: &Hull) -> Option<Craft> {
    if type_id == "twin-ferry" {
        return Some(twin(hull));
    }
    Some(double_ender(hull, look(type_id)?))
}

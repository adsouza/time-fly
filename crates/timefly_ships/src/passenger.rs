//! Passenger ships with one bow that ply the world's harbours ([`super::craft`]), from Dubai's abra
//! to the cruise ferries of the Baltic. A [`Look`] says what stands on the hull, deck by deck.

use std::f32::consts::PI;

use crate::prelude::*;
use timefly_core::maritime::Hull;
use timefly_geom::{Builder, taper};

use super::company::{Berth, Company};
use super::craft::{Craft, Layers, Lines};
use super::ferry::{
    CREAM, DECK, GLASS, House, MAROON, MUNICIPAL_ORANGE, ORANGE, STEEL, WHITE, benches, finished,
    mast, plan, rail, slab,
};

const BLACK: [u8; 3] = [34, 35, 38];
const BLUE: [u8; 3] = [28, 82, 150];
const DEEP_BLUE: [u8; 3] = [24, 48, 104];
const YELLOW: [u8; 3] = [236, 186, 48];
const WOOD: [u8; 3] = [138, 92, 54];
const TEAL: [u8; 3] = [44, 128, 132];
const SEAT: [u8; 3] = [52, 86, 132];

/// What floats.
enum Form {
    /// One hull: its side amidships and how much higher its stern and bow are (m), how wide the
    /// stern is as a share of the beam, and how full its ends are.
    Single {
        side_m: f32,
        rise_m: [f32; 2],
        stern: f32,
        fullness: f32,
    },
    /// Two hulls, each this wide (m), and how high the deck over them is.
    Twin { hull_m: f32, side_m: f32 },
}

/// One deck's house, or the canopy over an open deck.
struct Deck {
    /// Where it starts and ends, as shares of the half length, and how wide it is of the beam.
    ends: [f32; 2],
    wide: f32,
    high_m: f32,
    paint: [u8; 3],
    /// How far its front leans back (m).
    rake_m: f32,
    /// The windows' band in shares of its height, and the posts' distance (m).
    windows: [f32; 2],
    pane_m: f32,
    /// A roof on posts over benches, with no walls.
    open: bool,
}

const fn deck(ends: [f32; 2], wide: f32, high_m: f32, paint: [u8; 3]) -> Deck {
    Deck {
        ends,
        wide,
        high_m,
        paint,
        rake_m: 0.8,
        windows: [0.36, 0.84],
        pane_m: 1.8,
        open: false,
    }
}

/// A canopy on posts.
const fn canopy(ends: [f32; 2], wide: f32, high_m: f32, paint: [u8; 3]) -> Deck {
    Deck {
        open: true,
        rake_m: 0.0,
        ..deck(ends, wide, high_m, paint)
    }
}

struct Funnel {
    paint: [u8; 3],
    top: [u8; 3],
    /// Its place along the half length, and its length, width and height (m).
    at: f32,
    size_m: [f32; 3],
    /// How far from the middle a pair of them stands (m); 0 for one.
    apart_m: f32,
    round: bool,
}

/// A type's looks.
pub struct Look {
    form: Form,
    hull: [u8; 3],
    /// A stripe along the hull, between two shares of the way up its side.
    stripe: ([u8; 3], [f32; 2]),
    /// The edges of the decks.
    trim: [u8; 3],
    decks: &'static [Deck],
    /// The wheelhouse, on the roof of so many of the decks.
    bridge: (Deck, usize),
    funnel: Option<Funnel>,
    /// Where benches and a rail stand on the topmost full deck.
    sun: Option<[f32; 2]>,
    /// Lifeboats on each side, and the deck they hang by.
    boats: (usize, usize),
    mast_m: f32,
}

static WATER_TAXI: Look = Look {
    form: Form::Single {
        side_m: 0.8,
        rise_m: [0.0, 0.5],
        stern: 0.85,
        fullness: 4.0,
    },
    hull: BLUE,
    stripe: (WHITE, [0.72, 0.98]),
    trim: BLUE,
    decks: &[canopy([-0.92, 0.3], 0.88, 2.15, WHITE)],
    bridge: (
        Deck {
            windows: [0.42, 0.9],
            pane_m: 0.8,
            rake_m: 0.4,
            ..deck([0.3, 0.52], 0.5, 2.2, WHITE)
        },
        0,
    ),
    funnel: None,
    sun: None,
    boats: (0, 0),
    mast_m: 1.0,
};

static ABRA: Look = Look {
    form: Form::Single {
        side_m: 0.55,
        rise_m: [0.35, 0.75],
        stern: 0.3,
        fullness: 2.6,
    },
    hull: WOOD,
    stripe: (CREAM, [0.84, 0.98]),
    trim: WOOD,
    decks: &[canopy([-0.6, 0.55], 0.8, 2.0, CREAM)],
    bridge: (
        Deck {
            windows: [0.3, 0.5],
            pane_m: 0.6,
            rake_m: 0.0,
            ..deck([-0.12, 0.06], 0.24, 0.95, WOOD)
        },
        0,
    ),
    funnel: None,
    sun: None,
    boats: (0, 0),
    mast_m: 0.0,
};

static LAUNCH: Look = Look {
    form: Form::Single {
        side_m: 1.1,
        rise_m: [0.25, 0.9],
        stern: 0.62,
        fullness: 3.0,
    },
    hull: TEAL,
    stripe: (CREAM, [0.8, 0.97]),
    trim: TEAL,
    decks: &[canopy([-0.9, 0.42], 0.88, 2.2, CREAM)],
    bridge: (
        Deck {
            windows: [0.4, 0.88],
            pane_m: 0.8,
            rake_m: 0.3,
            ..deck([0.42, 0.6], 0.5, 2.6, CREAM)
        },
        0,
    ),
    funnel: None,
    sun: Some([-0.86, 0.34]),
    boats: (0, 0),
    mast_m: 1.4,
};

static EXPRESS: Look = Look {
    form: Form::Single {
        side_m: 0.9,
        rise_m: [0.1, 0.7],
        stern: 0.7,
        fullness: 5.0,
    },
    hull: WHITE,
    stripe: (ORANGE, [0.5, 0.88]),
    trim: WOOD,
    decks: &[canopy([-0.8, 0.66], 0.9, 2.1, WHITE)],
    bridge: (
        Deck {
            windows: [0.42, 0.9],
            pane_m: 0.8,
            rake_m: 0.4,
            ..deck([0.66, 0.76], 0.62, 2.3, WHITE)
        },
        0,
    ),
    funnel: None,
    sun: None,
    boats: (0, 0),
    mast_m: 1.0,
};

static CACILHEIRO: Look = Look {
    form: Form::Single {
        side_m: 1.7,
        rise_m: [0.2, 1.0],
        stern: 0.7,
        fullness: 7.0,
    },
    hull: MUNICIPAL_ORANGE,
    stripe: (WHITE, [0.86, 0.98]),
    trim: MUNICIPAL_ORANGE,
    decks: &[
        deck([-0.86, 0.62], 0.86, 2.4, WHITE),
        deck([-0.62, 0.5], 0.8, 2.3, WHITE),
    ],
    bridge: (deck([0.26, 0.48], 0.62, 2.3, WHITE), 2),
    funnel: Some(Funnel {
        paint: MUNICIPAL_ORANGE,
        top: BLACK,
        at: -0.2,
        size_m: [2.0, 1.4, 2.4],
        apart_m: 0.0,
        round: false,
    }),
    sun: None,
    boats: (0, 0),
    mast_m: 2.4,
};

static MERSEY: Look = Look {
    form: Form::Single {
        side_m: 2.1,
        rise_m: [0.5, 1.2],
        stern: 0.3,
        fullness: 6.0,
    },
    hull: BLACK,
    stripe: (WHITE, [0.9, 0.98]),
    trim: WHITE,
    decks: &[
        Deck {
            rake_m: 0.3,
            ..deck([-0.72, 0.62], 0.8, 2.5, WHITE)
        },
        Deck {
            rake_m: 0.3,
            ..deck([-0.42, 0.44], 0.66, 2.4, WHITE)
        },
    ],
    // The bridge goes from side to side.
    bridge: (
        Deck {
            rake_m: 0.2,
            pane_m: 1.4,
            ..deck([0.24, 0.4], 0.94, 2.3, WHITE)
        },
        2,
    ),
    funnel: Some(Funnel {
        paint: MAROON,
        top: BLACK,
        at: -0.06,
        size_m: [2.6, 2.2, 4.6],
        apart_m: 0.0,
        round: true,
    }),
    sun: Some([-0.4, -0.16]),
    boats: (0, 0),
    mast_m: 4.0,
};

static VAPUR: Look = Look {
    form: Form::Single {
        side_m: 1.9,
        rise_m: [0.4, 1.3],
        stern: 0.25,
        fullness: 6.0,
    },
    hull: WHITE,
    stripe: (BLACK, [0.52, 0.66]),
    trim: WOOD,
    decks: &[
        Deck {
            rake_m: 0.3,
            pane_m: 1.6,
            ..deck([-0.76, 0.68], 0.8, 2.4, WHITE)
        },
        Deck {
            rake_m: 0.3,
            pane_m: 1.6,
            ..deck([-0.64, 0.58], 0.7, 2.3, WHITE)
        },
    ],
    bridge: (
        Deck {
            rake_m: 0.2,
            pane_m: 1.1,
            ..deck([0.34, 0.46], 0.56, 2.3, WHITE)
        },
        2,
    ),
    funnel: Some(Funnel {
        paint: YELLOW,
        top: BLACK,
        at: 0.02,
        size_m: [2.4, 2.0, 6.2],
        apart_m: 0.0,
        round: true,
    }),
    sun: Some([-0.6, -0.12]),
    boats: (1, 2),
    mast_m: 4.5,
};

static BAY_FERRY: Look = Look {
    form: Form::Single {
        side_m: 2.0,
        rise_m: [0.0, 1.3],
        stern: 0.8,
        fullness: 6.0,
    },
    hull: WHITE,
    stripe: (BLUE, [0.62, 0.82]),
    trim: BLUE,
    decks: &[
        Deck {
            rake_m: 2.4,
            ..deck([-0.86, 0.62], 0.88, 2.5, WHITE)
        },
        Deck {
            rake_m: 2.0,
            ..deck([-0.7, 0.42], 0.82, 2.4, WHITE)
        },
    ],
    bridge: (
        Deck {
            rake_m: 1.2,
            pane_m: 1.2,
            ..deck([0.1, 0.3], 0.62, 2.3, WHITE)
        },
        2,
    ),
    funnel: Some(Funnel {
        paint: BLUE,
        top: BLACK,
        at: -0.56,
        size_m: [2.8, 1.5, 2.6],
        apart_m: 0.0,
        round: false,
    }),
    sun: Some([-0.44, 0.06]),
    boats: (0, 0),
    mast_m: 2.8,
};

static ROPAX: Look = Look {
    form: Form::Single {
        side_m: 9.5,
        rise_m: [0.0, 4.0],
        stern: 0.96,
        fullness: 7.0,
    },
    hull: WHITE,
    stripe: (DEEP_BLUE, [0.42, 0.6]),
    trim: BLUE,
    decks: &[
        Deck {
            rake_m: 6.0,
            windows: [0.52, 0.72],
            pane_m: 7.0,
            ..deck([-0.98, 0.7], 0.9, 5.0, WHITE)
        },
        Deck {
            rake_m: 3.0,
            windows: [0.34, 0.72],
            pane_m: 4.0,
            ..deck([-0.9, 0.64], 0.8, 3.6, WHITE)
        },
        Deck {
            rake_m: 3.0,
            windows: [0.34, 0.76],
            pane_m: 4.0,
            ..deck([-0.86, 0.62], 0.94, 3.0, WHITE)
        },
        Deck {
            rake_m: 3.0,
            windows: [0.34, 0.76],
            pane_m: 4.0,
            ..deck([-0.7, 0.6], 0.92, 3.0, WHITE)
        },
    ],
    bridge: (
        Deck {
            rake_m: 1.6,
            windows: [0.42, 0.86],
            pane_m: 2.4,
            ..deck([0.44, 0.55], 0.99, 3.0, WHITE)
        },
        4,
    ),
    funnel: Some(Funnel {
        paint: BLUE,
        top: DEEP_BLUE,
        at: -0.46,
        size_m: [15.0, 9.0, 11.0],
        apart_m: 0.0,
        round: false,
    }),
    sun: Some([-0.3, 0.36]),
    boats: (4, 1),
    mast_m: 9.0,
};

static BAY_CATAMARAN: Look = Look {
    form: Form::Twin {
        hull_m: 3.2,
        side_m: 2.3,
    },
    hull: WHITE,
    stripe: (BLUE, [0.62, 0.8]),
    trim: BLUE,
    decks: &[
        Deck {
            rake_m: 3.0,
            ..deck([-0.84, 0.72], 0.94, 2.4, WHITE)
        },
        Deck {
            rake_m: 2.4,
            ..deck([-0.34, 0.46], 0.86, 2.3, WHITE)
        },
    ],
    bridge: (
        Deck {
            rake_m: 1.4,
            pane_m: 1.2,
            ..deck([0.08, 0.32], 0.46, 2.2, WHITE)
        },
        2,
    ),
    funnel: None,
    sun: None,
    boats: (0, 0),
    mast_m: 2.6,
};

static RIVER_BUS: Look = Look {
    form: Form::Twin {
        hull_m: 2.2,
        side_m: 1.5,
    },
    hull: WHITE,
    stripe: (BLUE, [0.45, 0.85]),
    trim: BLUE,
    decks: &[Deck {
        rake_m: 2.2,
        windows: [0.26, 0.88],
        pane_m: 2.4,
        ..deck([-0.66, 0.78], 0.94, 2.4, WHITE)
    }],
    bridge: (
        Deck {
            rake_m: 1.2,
            windows: [0.3, 0.88],
            pane_m: 1.2,
            ..deck([0.3, 0.52], 0.46, 1.7, BLUE)
        },
        1,
    ),
    funnel: None,
    sun: None,
    boats: (0, 0),
    mast_m: 1.8,
};

static FAST: Look = Look {
    form: Form::Twin {
        hull_m: 7.0,
        side_m: 6.8,
    },
    hull: WHITE,
    stripe: (DEEP_BLUE, [0.42, 0.72]),
    trim: BLUE,
    decks: &[
        Deck {
            rake_m: 7.0,
            windows: [0.66, 0.76],
            pane_m: 8.0,
            ..deck([-0.97, 0.8], 0.98, 5.2, WHITE)
        },
        Deck {
            rake_m: 6.0,
            windows: [0.24, 0.78],
            pane_m: 3.6,
            ..deck([-0.72, 0.64], 0.86, 3.4, WHITE)
        },
    ],
    bridge: (
        Deck {
            rake_m: 2.4,
            pane_m: 2.0,
            ..deck([0.04, 0.2], 0.5, 3.0, WHITE)
        },
        2,
    ),
    funnel: Some(Funnel {
        paint: BLUE,
        top: BLACK,
        at: -0.6,
        size_m: [6.0, 2.6, 3.6],
        apart_m: 9.6,
        round: false,
    }),
    sun: None,
    boats: (0, 0),
    mast_m: 6.0,
};

/// The look of `type_id`; `None` for another type.
pub fn look(type_id: &str) -> Option<&'static Look> {
    Some(match type_id {
        "water-taxi" => &WATER_TAXI,
        "abra" => &ABRA,
        "harbor-launch" => &LAUNCH,
        "express-boat" => &EXPRESS,
        "cacilheiro" => &CACILHEIRO,
        "mersey-ferry" => &MERSEY,
        "vapur" => &VAPUR,
        "bay-ferry" => &BAY_FERRY,
        "ropax-ferry" => &ROPAX,
        "bay-catamaran" => &BAY_CATAMARAN,
        "river-bus" => &RIVER_BUS,
        "fast-ferry" => &FAST,
        _ => return None,
    })
}

/// The hull while it is built on: what the decks need to know of it.
struct Afloat {
    /// Half the length and half the beam (m).
    half: Vec2,
    main_m: f32,
    below: Builder,
}

fn single(look: &Look, hull: &Hull, parts: &mut Parts) -> Afloat {
    let half = Vec2::new(hull.length_m as f32, hull.beam_m as f32) / 2.0;
    let Form::Single {
        side_m,
        rise_m,
        stern,
        fullness,
    } = look.form
    else {
        unreachable!("a hull of one");
    };
    let draft = hull.draft_m as f32;
    let l = Lines {
        half_length_m: half.x,
        half_beam_m: half.y - 0.04,
        draft_m: draft,
        side_m,
        rise_m,
        rise_power: 3.0,
        rocker_m: [draft * 0.4, draft * 0.75],
        fullness,
        floor: 0.7,
        lopsided_m: 0.0,
        square: [stern, 0.0],
    };
    l.skin(parts.gloss.of(look.hull));
    l.band(parts.gloss.of(look.stripe.0), look.stripe.1, 0.025);
    l.deck(parts.matte.of(DECK), -1.0, 1.0, 0.02);
    l.rail(
        parts.gloss.of(look.hull),
        -1.0,
        1.0,
        0.1,
        (side_m * 0.25).min(0.8),
    );
    let mut below = Builder::default();
    l.skin(&mut below);
    Afloat {
        half,
        main_m: side_m + 0.02,
        below,
    }
}

/// A point of one of two hulls' skins: along it and across it (−1 to 1), and up from the keel (0
/// to 1).
fn twin_at(hull: &Hull, wide_m: f32, side_m: f32, u: f32, side: f32, up: f32) -> Vec3 {
    let (long, draft) = (hull.length_m as f32 / 2.0, hull.draft_m as f32);
    let fine = ((u - 0.35) / 0.65).max(0.0);
    let half = wide_m / 2.0 * (0.4 + 0.6 * up.sqrt()) * (1.0 - fine.powf(2.2)).max(0.03);
    let keel = -draft + draft * 0.5 * fine * fine;
    let rake = long * 0.09 * (1.0 - up) * fine;
    Vec3::new(u * long - rake, keel + (side_m - keel) * up, side * half)
}

fn twin(look: &Look, hull: &Hull, parts: &mut Parts) -> Afloat {
    const ROWS: usize = 14;
    let half = Vec2::new(hull.length_m as f32, hull.beam_m as f32) / 2.0;
    let Form::Twin { hull_m, side_m } = look.form else {
        unreachable!("two hulls");
    };
    let u = |s: f32| (s * PI / 2.0).sin() * 2.0 - 1.0;
    let out = half.y - hull_m / 2.0;
    let skin = |b: &mut Builder| {
        for z in [-out, out] {
            let at = |s: f32, side: f32, up: f32| {
                twin_at(hull, hull_m, side_m, u(s), side, up) + Vec3::Z * z
            };
            b.sheet(3, ROWS, |s, t| at(s, 1.0, 1.0 - t));
            b.sheet(3, ROWS, |s, t| at(s, -1.0, t));
            b.sheet(1, ROWS, |s, t| at(s, 1.0 - 2.0 * t, 0.0));
            b.sheet(1, ROWS, |s, t| at(s, 2.0 * t - 1.0, 1.0));
            b.sheet(1, 3, |s, t| at(0.0, 2.0 * t - 1.0, s));
        }
    };
    skin(parts.gloss.of(look.hull));
    // The stripe along the hulls' outer sides.
    let (paint, [low, high]) = look.stripe;
    for z in [-1.0f32, 1.0] {
        parts.gloss.of(paint).sheet(1, ROWS, |s, t| {
            let s = if z > 0.0 { s } else { 1.0 - s };
            let p = twin_at(hull, hull_m, side_m, u(s), z, high + (low - high) * t);
            p + Vec3::Z * z * (out + 0.03)
        });
    }
    // The bridge between them.
    House {
        foot: (
            side_m * 0.52,
            plan(-half.x * 0.97, half.x * 0.7, out + hull_m * 0.1),
        ),
        top: (
            side_m,
            plan(-half.x * 0.98, half.x * 0.86, half.y - hull_m * 0.1),
        ),
    }
    .walls(parts.gloss.of(look.hull), [0.0, 1.0], 0.0);
    slab(
        parts.matte.of(DECK),
        plan(-half.x * 0.97, half.x * 0.85, half.y - hull_m * 0.12),
        side_m + 0.04,
        0.06,
    );
    let mut below = Builder::default();
    skin(&mut below);
    Afloat {
        half,
        main_m: side_m + 0.04,
        below,
    }
}

struct Parts {
    gloss: Layers,
    matte: Layers,
    metal: Layers,
    seats: Vec<Berth>,
}

impl Deck {
    /// Where it starts and ends (m), and half its width.
    fn measures(&self, half: Vec2) -> ([f32; 2], f32) {
        (self.ends.map(|e| e * half.x), self.wide * half.y)
    }

    /// Stands on the deck at `foot`; returns the height of its roof.
    fn build(&self, parts: &mut Parts, half: Vec2, foot: f32, trim: [u8; 3]) -> f32 {
        let ([aft, fore], wide) = self.measures(half);
        let top = foot + self.high_m;
        let thick = (self.high_m * 0.05).clamp(0.09, 0.3);
        if self.open {
            let posts = parts.gloss.of(self.paint);
            let n = ((fore - aft) / 2.4).ceil() as usize;
            for k in 0..=n {
                let x = aft + 0.1 + (fore - aft - 0.2) * k as f32 / n as f32;
                for side in [-1.0, 1.0] {
                    let at = Vec3::new(x, foot, side * (wide - 0.1));
                    posts.prism(at, at.with_y(top - 0.05), 0.04);
                }
            }
            let seats = benches(
                parts.matte.of(SEAT),
                aft + 0.4,
                fore - 0.2,
                wide - 0.15,
                foot,
            );
            parts.seats.extend(seats);
        } else {
            House {
                foot: (foot, plan(aft, fore, wide)),
                top: (
                    top,
                    plan(aft, fore - self.rake_m, wide - 0.02 * self.high_m),
                ),
            }
            .build(&mut parts.gloss, self.paint, self.windows, self.pane_m);
        }
        let over = if self.open { 0.12 } else { 0.0 };
        let roof = |out: f32| {
            plan(
                aft - out - over,
                fore - self.rake_m + out + over,
                wide + out,
            )
        };
        slab(parts.gloss.of(WHITE), roof(0.02), top + thick, thick);
        slab(
            parts.gloss.of(trim),
            roof(0.05),
            top + thick * 0.8,
            thick * 0.6,
        );
        top + thick
    }
}

fn funnel(f: &Funnel, parts: &mut Parts, half: Vec2, foot: f32) -> Vec3 {
    let x = f.at * half.x;
    let [long, wide, high] = f.size_m;
    let sides: &[f32] = if f.apart_m > 0.0 {
        &[-1.0, 1.0]
    } else {
        &[0.0]
    };
    for side in sides {
        let at = Vec3::new(x, foot, side * f.apart_m);
        if f.round {
            let r = wide / 2.0;
            let lean = Vec3::new(-0.08, 1.0, 0.0) * high;
            taper(parts.gloss.of(f.paint), at, at + lean * 0.8, r, r * 0.96);
            taper(
                parts.gloss.of(f.top),
                at + lean * 0.8,
                at + lean,
                r * 1.02,
                r,
            );
            continue;
        }
        let mut casing = Layers::default();
        let house = House {
            foot: (0.0, plan(-long / 2.0, long / 2.0, wide / 2.0)),
            top: (high, plan(-long * 0.55, long * 0.2, wide * 0.42)),
        };
        house.walls(casing.of(f.paint), [0.0, 0.78], 0.0);
        house.walls(casing.of(f.top), [0.78, 1.0], 0.0);
        house.walls(casing.of(WHITE), [0.5, 0.62], 0.03);
        parts.gloss.place(&casing, |p| p + at);
    }
    Vec3::new(x, foot + high, sides[0] * f.apart_m)
}

/// Lifeboats along both sides at height `y`, their middles `out` from the ship's.
fn lifeboats(parts: &mut Parts, count: usize, half: Vec2, y: f32, out: f32) {
    // As long as a ship of this size has.
    let long = (half.x * 0.09).clamp(4.4, 9.4);
    for k in 0..count {
        let x = half.x * (0.42 - 0.24 * k as f32) - if count == 1 { half.x * 0.9 } else { 0.0 };
        for side in [-1.0, 1.0] {
            let at = Vec3::new(x, y, side * out);
            let r = long * 0.17;
            let b = parts.gloss.of(MUNICIPAL_ORANGE);
            taper(
                b,
                at - Vec3::X * long * 0.32,
                at + Vec3::X * long * 0.32,
                r,
                r,
            );
            taper(
                b,
                at + Vec3::X * long * 0.32,
                at + Vec3::X * long * 0.5,
                r,
                r * 0.3,
            );
            taper(
                b,
                at - Vec3::X * long * 0.32,
                at - Vec3::X * long * 0.5,
                r,
                r * 0.3,
            );
            for end in [-0.3, 0.3] {
                let foot = at + Vec3::new(end * long, -r * 1.1, -side * r);
                let head = at + Vec3::new(end * long, r * 1.5, 0.0);
                parts.metal.of(STEEL).prism(foot, head, 0.09);
            }
        }
    }
}

/// The ship of `type_id` with this hull; `None` for another type.
pub fn craft(type_id: &str, hull: &Hull) -> Option<Craft> {
    let look = look(type_id)?;
    let mut parts = Parts {
        gloss: Layers::default(),
        matte: Layers::default(),
        metal: Layers::default(),
        seats: Vec::new(),
    };
    let float = match look.form {
        Form::Single { .. } => single(look, hull, &mut parts),
        Form::Twin { .. } => twin(look, hull, &mut parts),
    };
    let half = float.half;
    // The height of the foot of each deck, and of the last one's roof.
    let mut feet = vec![float.main_m];
    for d in look.decks {
        let foot = *feet.last().expect("the main deck");
        feet.push(d.build(&mut parts, half, foot, look.trim));
    }
    let roof = *feet.last().expect("a roof");
    let (bridge, on) = &look.bridge;
    let top = bridge.build(&mut parts, half, feet[*on], look.trim);
    railed(look, &mut parts, half, &feet);
    let (count, by) = look.boats;
    if count > 0 {
        // Beside a deck's house, or along the edge of the topmost roof.
        let (up, wide) = match look.decks.get(by) {
            Some(d) => (d.high_m * 0.42, 0.9),
            None => (1.1, look.decks[by - 1].wide - 0.08),
        };
        lifeboats(&mut parts, count, half, feet[by] + up, half.y * wide - 0.2);
    }
    let mouth = look
        .funnel
        .as_ref()
        .map(|f| funnel(f, &mut parts, half, roof));
    let ([aft, fore], _) = bridge.measures(half);
    let at = (aft + fore - bridge.rake_m) / 2.0;
    let mut heights = [roof, top, at];
    if look.mast_m > 0.0 {
        let foot = Vec3::new(at, top, 0.0);
        heights[1] = mast(&mut parts.metal, &mut parts.gloss, foot, look.mast_m);
    }
    if let Some(m) = mouth.filter(|m| m.y > heights[1]) {
        heights = [roof, m.y, m.x];
    }
    let Parts {
        gloss,
        matte,
        metal,
        seats,
    } = parts;
    let mut craft = finished([gloss, matte, metal], &float.below, heights);
    craft.exhaust = mouth.into_iter().collect();
    craft.company = Company::on_benches(seats);
    Some(craft)
}

/// The rails of every deck that is wider or longer than what stands on it, and the sun deck.
fn railed(look: &Look, parts: &mut Parts, half: Vec2, feet: &[f32]) {
    let last = look.decks.len() - 1;
    for (k, d) in look.decks.iter().enumerate() {
        if d.open && look.sun.is_none() {
            continue;
        }
        let ([aft, fore], wide) = d.measures(half);
        let fore = fore - d.rake_m;
        let y = feet[k + 1];
        let ends = match look.sun {
            Some(sun) if k == last => sun.map(|e| e * half.x),
            // Behind the next deck's house, where there is room.
            _ => {
                let next = look
                    .decks
                    .get(k + 1)
                    .map_or(look.bridge.0.ends[0], |n| n.ends[0]);
                [aft, next * half.x]
            }
        };
        let (aft, fore) = (ends[0].max(aft), ends[1].min(fore));
        if fore - aft < 2.0 {
            continue;
        }
        slab(
            parts.matte.of(DECK),
            plan(aft + 0.05, fore, wide - 0.12),
            y + 0.03,
            0.05,
        );
        let edge = wide - 0.1;
        rail(
            parts.metal.of(STEEL),
            &[
                Vec3::new(fore, y, edge),
                Vec3::new(aft + 0.1, y, edge),
                Vec3::new(aft + 0.1, y, -edge),
                Vec3::new(fore, y, -edge),
            ],
            1.05,
        );
        // Seats on the sun deck of a boat, not all over a ship's.
        if fore - aft < 40.0 {
            let seats = benches(parts.matte.of(SEAT), aft + 0.6, fore - 0.6, wide - 0.5, y);
            parts.seats.extend(seats);
        }
    }
    // Rings to throw, by the wheelhouse.
    let ([aft, _], wide) = look.bridge.0.measures(half);
    let y = feet[look.bridge.1] + look.bridge.0.high_m * 0.3;
    if look.bridge.1 > 0 {
        for side in [-1.0, 1.0] {
            parts.matte.of(ORANGE).cuboid(
                Vec3::new(aft + 0.5, y, side * (wide + 0.04)),
                Vec3::new(0.6, 0.6, 0.1),
                Quat::IDENTITY,
            );
        }
    }
    // A door aft in the lowest house.
    if let Some(d) = look.decks.first().filter(|d| !d.open) {
        let ([aft, _], _) = d.measures(half);
        parts.gloss.of(GLASS).cuboid(
            Vec3::new(aft - 0.02, feet[0] + 1.05, 0.0),
            Vec3::new(0.06, 2.0, 1.5),
            Quat::IDENTITY,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lowest house stands on its hull's deck, inside the rail.
    #[test]
    fn houses_stand_inside_the_rail() {
        for look in [&CACILHEIRO, &MERSEY, &VAPUR, &BAY_FERRY, &ROPAX] {
            let Form::Single {
                stern, fullness, ..
            } = look.form
            else {
                unreachable!("ships of one hull");
            };
            let house = &look.decks[0];
            for (end, least) in house.ends.into_iter().zip([stern, 0.0]) {
                let hull = least + (1.0 - least) * (1.0 - end.abs().powf(fullness));
                assert!(house.wide < hull, "{end}: {} in {hull}", house.wide);
            }
        }
    }
}

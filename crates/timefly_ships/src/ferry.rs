//! New York's small ferries ([`super::craft`]): the catamarans of NYC Ferry, and the bow-loading
//! boats that NY Waterway's routes across the Hudson use.

use std::f32::consts::{PI, TAU};

use crate::prelude::*;
use timefly_core::maritime::Hull;
use timefly_geom::{Builder, taper};

use super::below::painted;
use super::company::{Berth, Company};
use super::craft::{Craft, Finish, Layers, Lines, linear};
use super::pose::KitHeights;

/// Which ferry a type is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ferry {
    Catamaran,
    Commuter,
}

pub(super) const WHITE: [u8; 3] = [240, 242, 243];
/// The Staten Island Ferry's paints, each with a finish of its own.
pub(super) const MUNICIPAL_ORANGE: [u8; 3] = [240, 122, 28];
pub(super) const MAROON: [u8; 3] = [112, 34, 36];
/// Cream paint, with one too.
pub(super) const CREAM: [u8; 3] = [226, 214, 182];
pub(super) const GLASS: [u8; 3] = [30, 40, 48];
pub(super) const DECK: [u8; 3] = [132, 140, 146];
const RUBBER: [u8; 3] = [28, 29, 31];
pub(super) const STEEL: [u8; 3] = [176, 182, 186];
const NAVY: [u8; 3] = [22, 52, 104];
const SKY: [u8; 3] = [72, 156, 208];
const SEAT: [u8; 3] = [44, 84, 138];
pub(super) const ORANGE: [u8; 3] = [232, 104, 36];
const ANTIFOULING: [u8; 3] = [36, 48, 72];

/// The ferry of `type_id`; `None` for another type.
pub fn look(type_id: &str) -> Option<Ferry> {
    match type_id {
        "harbour-catamaran" => Some(Ferry::Catamaran),
        "commuter-ferry" => Some(Ferry::Commuter),
        _ => None,
    }
}

/// A level rectangle: from `aft` to `fore` along the boat and `half` its width.
#[derive(Clone, Copy)]
pub(super) struct Plan {
    aft: f32,
    fore: f32,
    half: f32,
}

pub(super) fn plan(aft: f32, fore: f32, half: f32) -> Plan {
    Plan { aft, fore, half }
}

/// A house whose walls lean between its plans at `foot` and at `top` (m).
#[derive(Clone, Copy)]
pub(super) struct House {
    pub foot: (f32, Plan),
    pub top: (f32, Plan),
}

impl House {
    /// The corner `up` of the way to the top, `out` metres proud of the walls.
    fn corner(&self, up: f32, fore: bool, side: f32, out: f32) -> Vec3 {
        let (a, b) = (self.foot.1, self.top.1);
        let mix = |p: f32, q: f32| p + (q - p) * up;
        let x = if fore {
            mix(a.fore, b.fore) + out
        } else {
            mix(a.aft, b.aft) - out
        };
        let z = side * (mix(a.half, b.half) + out);
        Vec3::new(x, mix(self.foot.0, self.top.0), z)
    }

    /// Its walls between two shares of the way up, and its roof if they reach it.
    pub(super) fn walls(&self, b: &mut Builder, [low, high]: [f32; 2], out: f32) {
        let ring = [(true, -1.0), (true, 1.0), (false, 1.0), (false, -1.0)];
        for (k, from) in ring.iter().enumerate() {
            let to = ring[(k + 1) % 4];
            b.sheet(1, 1, |s, t| {
                let up = high + (low - high) * s;
                let a = self.corner(up, from.0, from.1, out);
                a.lerp(self.corner(up, to.0, to.1, out), t)
            });
        }
        if high >= 1.0 {
            b.sheet(1, 1, |s, t| {
                let side = 2.0 * t - 1.0;
                let a = self.corner(1.0, false, side, out);
                a.lerp(self.corner(1.0, true, side, out), s)
            });
        }
    }

    /// The house in `paint` with a band of windows between two shares of the way up, parted by
    /// posts about `pane` metres apart.
    pub(super) fn build(
        &self,
        gloss: &mut Layers,
        paint: [u8; 3],
        [sill, head]: [f32; 2],
        pane: f32,
    ) {
        self.walls(gloss.of(paint), [0.0, 1.0], 0.0);
        self.walls(gloss.of(GLASS), [sill, head], 0.03);
        let posts = gloss.of(paint);
        let long = self.foot.1.fore - self.foot.1.aft;
        let n = (long / pane).round().max(1.0) as usize;
        for side in [-1.0, 1.0] {
            for k in 0..=n {
                let s = k as f32 / n as f32;
                let at = |up: f32| {
                    let aft = self.corner(up, false, side, 0.03);
                    aft.lerp(self.corner(up, true, side, 0.03), s)
                };
                if pane < 2.0 {
                    posts.prism(at(sill), at(head), 0.05);
                    continue;
                }
                // Between a ship's wide windows, a strip of its wall.
                let (broad, out) = (Vec3::X * pane * 0.09, Vec3::Z * side * 0.03);
                posts.sheet(1, 1, |s, t| {
                    at(head).lerp(at(sill), t) + broad * (2.0 * s - 1.0) * side + out
                });
            }
        }
    }
}

/// A rail with posts along `points`, its top `high` metres over them.
pub(super) fn rail(b: &mut Builder, points: &[Vec3], high: f32) {
    for w in points.windows(2) {
        for y in [high, high * 0.5] {
            b.prism(w[0] + Vec3::Y * y, w[1] + Vec3::Y * y, 0.022);
        }
        // A long ship's posts stand farther apart, so that they stay few.
        let n = ((w[0].distance(w[1]) / 2.0).ceil() as usize).min(40);
        for k in 0..n {
            let foot = w[0].lerp(w[1], k as f32 / n as f32);
            b.prism(foot, foot + Vec3::Y * high, 0.025);
        }
    }
}

/// Rows of benches from `aft` to `fore`, in two blocks either side of an aisle, and the seats on
/// them.
pub(super) fn benches(b: &mut Builder, aft: f32, fore: f32, half: f32, deck: f32) -> Vec<Berth> {
    const APART_M: f32 = 1.25;
    /// How wide a seat is (m).
    const SEAT_M: f32 = 0.56;
    let mut seats = Vec::new();
    let rows = ((fore - aft) / APART_M) as usize;
    let wide = half - 0.75;
    for k in 0..rows {
        let x = aft + (k as f32 + 0.5) * APART_M;
        for side in [-1.0, 1.0] {
            let z = side * (0.45 + wide / 2.0);
            b.cuboid(
                Vec3::new(x, deck + 0.36, z),
                Vec3::new(0.5, 0.16, wide),
                Quat::IDENTITY,
            );
            b.cuboid(
                Vec3::new(x - 0.27, deck + 0.66, z),
                Vec3::new(0.08, 0.62, wide),
                Quat::from_rotation_z(0.14),
            );
            let abreast = (wide / SEAT_M) as usize;
            seats.extend((0..abreast).map(|n| {
                let along = (n as f32 - (abreast as f32 - 1.0) / 2.0) * SEAT_M;
                Berth {
                    at: Vec3::new(x - 0.02, deck + 0.44, z + along),
                    yaw: 0.0,
                    drop_m: -0.34,
                }
            }));
        }
    }
    seats
}

/// A slab of deck `thick` metres deep whose top is at `y`.
pub(super) fn slab(b: &mut Builder, p: Plan, y: f32, thick: f32) {
    b.cuboid(
        Vec3::new((p.aft + p.fore) / 2.0, y - thick / 2.0, 0.0),
        Vec3::new(p.fore - p.aft, thick, 2.0 * p.half),
        Quat::IDENTITY,
    );
}

/// A mast with its lights' yard and a radar, its foot at `at`; returns its top's height.
pub(super) fn mast(metal: &mut Layers, gloss: &mut Layers, at: Vec3, high: f32) -> f32 {
    let b = metal.of(STEEL);
    for side in [-1.0, 1.0] {
        b.prism(at + Vec3::Z * side * 0.45, at + Vec3::Y * high * 0.7, 0.045);
    }
    b.prism(at, at + Vec3::Y * high, 0.05);
    b.prism(
        at + Vec3::new(0.0, high * 0.72, -0.8),
        at + Vec3::new(0.0, high * 0.72, 0.8),
        0.03,
    );
    gloss.of(WHITE).cuboid(
        at + Vec3::new(0.35, high * 0.45, 0.0),
        Vec3::new(0.16, 0.12, 1.5),
        Quat::IDENTITY,
    );
    at.y + high
}

/// One of the catamaran's hulls: its middle this far (m) from the boat's.
const DEMIHULL_OUT_M: f32 = 2.85;
const DEMIHULL_HALF_M: f32 = 1.15;

/// A point of a demihull's skin: along it (−1 to 1), across it and up from the keel (0 to 1).
fn demihull(hull: &Hull, u: f32, side: f32, up: f32) -> Vec3 {
    let (long, draft) = (hull.length_m as f32 / 2.0, hull.draft_m as f32);
    let fine = ((u - 0.3) / 0.7).max(0.0);
    let half = DEMIHULL_HALF_M * (0.3 + 0.7 * up.sqrt()) * (1.0 - fine.powf(2.3)).max(0.03);
    let keel = -draft + 0.8 * fine * fine;
    let deck = 1.6 + 0.35 * fine;
    let rake = 1.5 * (1.0 - up) * fine;
    Vec3::new(u * long - rake, keel + (deck - keel) * up, side * half)
}

fn skin(b: &mut Builder, hull: &Hull) {
    const ROWS: usize = 14;
    // Closer together toward the bow.
    let u = |s: f32| (s * PI / 2.0).sin() * 2.0 - 1.0;
    for z in [-DEMIHULL_OUT_M, DEMIHULL_OUT_M] {
        let at = |u: f32, side: f32, up: f32| demihull(hull, u, side, up) + Vec3::Z * z;
        b.sheet(3, ROWS, |s, t| at(u(s), 1.0, 1.0 - t));
        b.sheet(3, ROWS, |s, t| at(u(s), -1.0, t));
        b.sheet(1, ROWS, |s, t| at(u(s), 1.0 - 2.0 * t, 0.0));
        b.sheet(1, ROWS, |s, t| at(u(s), 2.0 * t - 1.0, 1.0));
        b.sheet(1, 3, |s, t| at(-1.0, 2.0 * t - 1.0, s));
    }
}

/// The painted waves along a hull's outer sides: from the stern to `fore`, `crests` of them, up to
/// `high` at the stern and lower ahead, on a wall whose point at `x` and height `y` is `wall`.
fn waves(
    b: &mut Builder,
    [aft, fore]: [f32; 2],
    crests: f32,
    high: f32,
    wall: impl Fn(f32, f32) -> f32,
) {
    const LOW_M: f32 = 0.25;
    for side in [1.0f32, -1.0] {
        b.sheet(1, 36, |s, t| {
            let along = if side > 0.0 { s } else { 1.0 - s };
            let x = aft + (fore - aft) * along;
            let swell = 0.5 + 0.5 * (along * crests * TAU).sin();
            let top = LOW_M + high * (1.0 - along).powf(0.7) * (0.45 + 0.55 * swell);
            let y = top + (LOW_M - top) * t;
            Vec3::new(x, y, side * wall(x, y))
        });
    }
}

fn catamaran(hull: &Hull) -> Craft {
    let (mut gloss, mut matte, mut metal) =
        (Layers::default(), Layers::default(), Layers::default());
    let half = hull.beam_m as f32 / 2.0;
    let long = hull.length_m as f32 / 2.0;
    skin(gloss.of(WHITE), hull);
    // The bridge between the hulls, its fore edge raked.
    let bridge = House {
        foot: (0.85, plan(-long + 0.5, long - 3.4, DEMIHULL_OUT_M)),
        top: (1.62, plan(-long + 0.3, long - 1.7, half - 0.1)),
    };
    bridge.walls(gloss.of(WHITE), [0.0, 1.0], 0.0);
    bridge.walls(gloss.of(NAVY), [0.0, 0.45], 0.02);
    let outer = |x: f32, y: f32| {
        let u = (x / long).clamp(-1.0, 1.0);
        let (keel, deck) = (demihull(hull, u, 0.0, 0.0).y, demihull(hull, u, 0.0, 1.0).y);
        let up = ((y - keel) / (deck - keel)).clamp(0.0, 1.0);
        DEMIHULL_OUT_M + demihull(hull, u, 1.0, up).z
    };
    let ends = [-long + 0.05, long * 0.6];
    waves(gloss.of(SKY), ends, 3.0, 1.3, |x, y| outer(x, y) + 0.02);
    waves(gloss.of(NAVY), ends, 3.6, 0.85, |x, y| outer(x, y) + 0.035);
    // The rubbing strake.
    let strake = matte.of(RUBBER);
    for side in [-1.0, 1.0] {
        strake.cuboid(
            Vec3::new(-1.8, 1.55, side * (half - 0.02)),
            Vec3::new(2.0 * long - 5.0, 0.16, 0.12),
            Quat::IDENTITY,
        );
    }
    let main = 1.66;
    slab(
        matte.of(DECK),
        plan(-long + 0.4, long - 1.9, half - 0.2),
        main,
        0.06,
    );
    // The long cabin.
    let upper = 4.05;
    House {
        foot: (main, plan(-8.2, 9.2, half - 0.35)),
        top: (upper - 0.1, plan(-8.2, 8.0, half - 0.5)),
    }
    .build(&mut gloss, WHITE, [0.36, 0.86], 1.7);
    slab(gloss.of(WHITE), plan(-11.9, 8.3, half - 0.3), upper, 0.16);
    slab(
        matte.of(DECK),
        plan(-11.8, 2.2, half - 0.42),
        upper + 0.03,
        0.05,
    );
    // What holds the upper deck up over the after deck, and the stairs to it.
    let posts = gloss.of(WHITE);
    for x in [-11.6, -10.0] {
        for side in [-1.0, 1.0] {
            let foot = Vec3::new(x, main, side * (half - 0.5));
            posts.prism(foot, foot.with_y(upper - 0.1), 0.07);
        }
    }
    for k in 0..8 {
        let t = k as f32 / 8.0;
        metal.of(STEEL).cuboid(
            Vec3::new(-11.4 + 2.6 * t, main + (upper - main) * (t + 0.06), 1.9),
            Vec3::new(0.34, 0.05, 1.1),
            Quat::IDENTITY,
        );
    }
    // The wheelhouse, its windows leaning back.
    let house = House {
        foot: (upper, plan(2.3, 7.2, 2.75)),
        top: (upper + 2.25, plan(2.5, 5.9, 2.4)),
    };
    house.build(&mut gloss, WHITE, [0.4, 0.84], 1.2);
    let roof = upper + 2.33;
    slab(gloss.of(WHITE), plan(2.2, 6.3, 2.55), roof, 0.1);
    slab(gloss.of(NAVY), plan(2.15, 6.35, 2.6), roof - 0.1, 0.1);
    for side in [-1.0, 1.0] {
        // A life raft in its canister either side.
        let at = Vec3::new(1.5, upper + 0.45, side * (half - 0.9));
        taper(
            gloss.of(WHITE),
            at - Vec3::X * 0.6,
            at + Vec3::X * 0.6,
            0.33,
            0.33,
        );
        matte.of(ORANGE).cuboid(
            Vec3::new(2.35, upper + 1.1, side * 2.66),
            Vec3::new(0.12, 0.62, 0.12),
            Quat::IDENTITY,
        );
    }
    let seats = benches(matte.of(SEAT), -11.2, 0.9, half - 0.6, upper + 0.03);
    let edge = half - 0.42;
    let y = upper + 0.02;
    let rails = metal.of(STEEL);
    rail(
        rails,
        &[
            Vec3::new(2.2, y, edge),
            Vec3::new(-11.8, y, edge),
            Vec3::new(-11.8, y, -edge),
            Vec3::new(2.2, y, -edge),
        ],
        1.05,
    );
    // The bow's bulwark and its gates, where people board.
    let bow = long - 1.8;
    for side in [-1.0, 1.0] {
        rail(
            rails,
            &[
                Vec3::new(9.3, main, side * (half - 0.35)),
                Vec3::new(bow, main, side * (half - 0.6)),
                Vec3::new(bow, main, side * 1.3),
            ],
            1.1,
        );
        rail(
            rails,
            &[
                Vec3::new(-8.2, main, side * (half - 0.4)),
                Vec3::new(-long + 0.5, main, side * (half - 0.4)),
            ],
            1.05,
        );
    }
    let top_m = mast(&mut metal, &mut gloss, Vec3::new(3.1, roof, 0.0), 2.3);
    let mut below = Builder::default();
    skin(&mut below, hull);
    Craft {
        company: Company::on_benches(seats),
        ..finished([gloss, matte, metal], &below, [upper, top_m, 3.1])
    }
}

fn commuter(hull: &Hull) -> Craft {
    let (mut gloss, mut matte, mut metal) =
        (Layers::default(), Layers::default(), Layers::default());
    let half = hull.beam_m as f32 / 2.0;
    let long = hull.length_m as f32 / 2.0;
    let draft = hull.draft_m as f32;
    let l = Lines {
        half_length_m: long,
        half_beam_m: half - 0.05,
        draft_m: draft,
        side_m: 1.35,
        rise_m: [0.0, 0.55],
        rise_power: 3.0,
        rocker_m: [draft * 0.35, draft * 0.8],
        fullness: 5.5,
        floor: 0.62,
        lopsided_m: 0.0,
        square: [0.0; 2],
    };
    l.skin(gloss.of(NAVY));
    l.band(gloss.of(WHITE), [0.86, 0.99], 0.02);
    l.deck(matte.of(DECK), -1.0, 1.0, 0.02);
    l.rail(matte.of(RUBBER), -1.0, 1.0, 0.12, 0.08);
    let main = l.side_m;
    let upper = 3.85;
    House {
        foot: (main, plan(-10.2, 8.4, half - 0.3)),
        top: (upper - 0.1, plan(-10.2, 7.5, half - 0.4)),
    }
    .build(&mut gloss, WHITE, [0.34, 0.86], 1.55);
    slab(gloss.of(WHITE), plan(-10.6, 7.8, half - 0.2), upper, 0.14);
    slab(
        matte.of(DECK),
        plan(-10.5, 3.2, half - 0.32),
        upper + 0.03,
        0.05,
    );
    // A blue line under the upper deck's edge.
    slab(
        gloss.of(NAVY),
        plan(-10.62, 7.82, half - 0.18),
        upper - 0.14,
        0.12,
    );
    House {
        foot: (upper, plan(3.6, 7.0, 1.75)),
        top: (upper + 2.15, plan(3.7, 6.3, 1.6)),
    }
    .build(&mut gloss, WHITE, [0.42, 0.86], 1.0);
    let roof = upper + 2.23;
    slab(gloss.of(WHITE), plan(3.4, 6.7, 1.85), roof, 0.1);
    let seats = benches(matte.of(STEEL), -10.2, 2.9, half - 0.5, upper + 0.03);
    let edge = half - 0.34;
    let y = upper + 0.02;
    let rails = metal.of(STEEL);
    rail(
        rails,
        &[
            Vec3::new(7.6, y, edge),
            Vec3::new(-10.5, y, edge),
            Vec3::new(-10.5, y, -edge),
            Vec3::new(7.6, y, -edge),
        ],
        1.05,
    );
    // The ramp folded up at the bow, and the gates beside it.
    for side in [-1.0, 1.0] {
        let foot = Vec3::new(long - 1.6, main + 0.3, side * 1.15);
        rail(
            rails,
            &[foot.with_x(8.6).with_z(side * (half - 0.7)), foot],
            1.1,
        );
        matte.of(ORANGE).cuboid(
            Vec3::new(3.62, upper + 1.0, side * 1.8),
            Vec3::new(0.62, 0.62, 0.12),
            Quat::IDENTITY,
        );
        let at = Vec3::new(2.6, upper + 0.4, side * (half - 1.1));
        taper(
            gloss.of(WHITE),
            at - Vec3::X * 0.55,
            at + Vec3::X * 0.55,
            0.3,
            0.3,
        );
    }
    let top_m = mast(&mut metal, &mut gloss, Vec3::new(4.4, roof, 0.0), 2.0);
    let mut below = Builder::default();
    l.skin(&mut below);
    Craft {
        company: Company::on_benches(seats),
        ..finished([gloss, matte, metal], &below, [upper, top_m, 4.4])
    }
}

/// The craft of its gloss, matte and metal parts, whose collider's deck, top and the place of that
/// top are `heights`.
pub(super) fn finished(
    [mut gloss, matte, metal]: [Layers; 3],
    below: &Builder,
    heights: [f32; 3],
) -> Craft {
    let [deck_m, top_m, top_x_m] = heights;
    let white = gloss.split_off(WHITE);
    let orange = gloss.split_off(MUNICIPAL_ORANGE);
    let maroon = gloss.split_off(MAROON);
    let cream = gloss.split_off(CREAM);
    let parts = [
        (Finish::Gloss, gloss),
        (Finish::Matte, matte),
        (Finish::Metal, metal),
        (Finish::White, white),
        (Finish::Orange, orange),
        (Finish::Maroon, maroon),
        (Finish::Cream, cream),
    ];
    let parts = parts.into_iter();
    Craft {
        body: parts.filter_map(|(f, l)| Some((f, l.mesh()?))).collect(),
        below: painted(below, |_| linear(ANTIFOULING)),
        crew: Vec::new(),
        company: Company::default(),
        heights: KitHeights {
            deck_m,
            top_m,
            top_x_m,
        },
        exhaust: Vec::new(),
        wheels: None,
    }
}

/// The ferry of `type_id` with this hull; `None` for another type.
pub fn craft(type_id: &str, hull: &Hull) -> Option<Craft> {
    Some(match look(type_id)? {
        Ferry::Catamaran => catamaran(hull),
        Ferry::Commuter => commuter(hull),
    })
}

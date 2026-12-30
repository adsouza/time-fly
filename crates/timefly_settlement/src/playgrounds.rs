//! The playgrounds' equipment ([`timefly_core::settlement::city::playgrounds`]): the core lays each
//! park, the paint its lawn and play area, and this stands the swings, slides, climbing frames,
//! seesaws and the rest on the play area, by its era:
//!
//! - **Timber** (1929): A-frame swings of posts and a beam, plank seats on ropes; a slide of
//!   planks off a platform with a ladder; a jungle gym of poles; a seesaw on a trestle; a sand
//!   pit boxed in boards; a picket fence; benches.
//! - **Painted** (1991, the Present): swings of steel tube painted in a primary colour, rubber
//!   seats on chains; a play tower with a deck, a peaked plastic roof, railing panels, a moulded
//!   slide and a ladder; a roundabout; spring riders; a climbing dome of bars; a seesaw; a
//!   painted railing; benches.
//!
//! The pieces stand in the play area's cells (its quarters at the generated sizes; a mapped play
//! area holds one to eight, by its size), which the seed deals out and turns, each on the ground
//! under it (sampled when the tile is placed, [`PlacedPlayground`]); their posts reach [`SINK_M`]
//! under it. The swings' seats move ([`seats`]), most with a child on them. Benches stand on the lawn and trees in its corners where it is wide enough. New York
//! City's have animals to climb on too ([`animals()`]), and some a sprinkler in one of the cells
//! ([`sprinklers`]).
//!
//! A playground's parts are built only while the camera is within [`SPAWN_M`] of it, one
//! mesh per colour under one entity, and dropped past [`KEEP_M`]: a city of today holds
//! thousands of them, and they are a few metres tall.

use std::collections::HashMap;

use crate::prelude::*;
use bevy_math::DVec2;
use timefly_core::settlement::city::play_statues::Animal;
use timefly_core::settlement::city::playgrounds::{Era, Playground};
use timefly_core::settlement::layout::OrientedRect;
use timefly_core::settlement::sites::seed_unit_at;

use timefly_geom::Builder;
use timefly_geom::people::Skins;
use timefly_geom::swings::{Seat, Swing, Wardrobe};

mod animals;
pub use animals::{Standing, animal_mesh, animals};
pub mod sprinklers;
use timefly_core::settlement::city::spray_showers::Sprinkler;

/// A playground's parts are built within this distance (m) of the camera, and dropped past
/// [`KEEP_M`]; they fade out over [`FADE_M`] before it.
pub const SPAWN_M: f64 = 800.0;
pub const KEEP_M: f64 = 900.0;
pub const FADE_M: std::ops::Range<f32> = 650.0..780.0;
/// The most playgrounds built in one frame (the nearest first).
pub const BUILT_PER_FRAME: usize = 2;
/// How far (m) the posts and the parts' undersides reach under the ground, for the terrain's
/// relief between the sampled points.
pub const SINK_M: f32 = 0.6;

/// A playground placed in a tile: its park (region-local) and the drawn ground under it, at its
/// park's corners, edges' middles and centre (park axes: `[−x, 0, +x]` along, `[−z, 0, +z]`
/// across, row-major from `−z`).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct PlacedPlayground {
    pub play: Playground,
    pub ground: [f32; 9],
    pub corner_trees_clear: [bool; 4],
    /// Its animals to climb on ([`animals()`]).
    pub statues: Vec<Animal>,
    /// Its sprinkler ([`sprinklers`]).
    pub sprinkler: Option<Sprinkler>,
}

impl PlacedPlayground {
    /// `play` (region-local) on the ground `ground_at(x, z)` gives.
    pub fn new(play: Playground, ground_at: impl Fn(f64, f64) -> f32) -> PlacedPlayground {
        let r = &play.park;
        let mut ground = [0.0; 9];
        for (k, g) in ground.iter_mut().enumerate() {
            let (i, j) = ((k % 3) as f64 - 1.0, (k / 3) as f64 - 1.0);
            let [x, z] = at(r, [i * r.half[0], j * r.half[1]]);
            *g = ground_at(x, z);
        }
        PlacedPlayground {
            play,
            ground,
            corner_trees_clear: [true; 4],
            statues: Vec::new(),
            sprinkler: None,
        }
    }

    /// The same playground with these animals and this sprinkler in it.
    pub fn with(self, statues: Vec<Animal>, sprinkler: Option<Sprinkler>) -> Self {
        Self {
            statues,
            sprinkler,
            ..self
        }
    }

    /// Marks which of the four corner lawn trees are clear of mapped buildings.
    pub fn with_tree_clearance(mut self, clear: impl Fn(f64, f64) -> bool) -> Self {
        let lawn = self.play.lawn_m;
        let [pa, pb] = self.play.park.half;
        for (k, (sx, sz)) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .into_iter()
            .enumerate()
        {
            let [x, z] = at(
                &self.play.park,
                [sx * (pa - lawn * 0.45), sz * (pb - lawn * 0.45)],
            );
            self.corner_trees_clear[k] = clear(x, z);
        }
        self
    }

    /// The ground (m) at park-local `p`, bilinear between the samples.
    pub fn ground_at(&self, p: [f64; 2]) -> f32 {
        let h = self.play.park.half;
        let u = ((p[0] / h[0]).clamp(-1.0, 1.0) + 1.0) as f32;
        let v = ((p[1] / h[1]).clamp(-1.0, 1.0) + 1.0) as f32;
        let (i, j) = ((u.floor() as usize).min(1), (v.floor() as usize).min(1));
        let (fu, fv) = (u - i as f32, v - j as f32);
        let g = |a: usize, b: usize| self.ground[b * 3 + a];
        let top = g(i, j) + (g(i + 1, j) - g(i, j)) * fu;
        let bottom = g(i, j + 1) + (g(i + 1, j + 1) - g(i, j + 1)) * fu;
        top + (bottom - top) * fv
    }

    /// Its parts' transform in its tile anchored at `anchor`: at its park's centre on the ground
    /// there, turned to the park.
    pub fn transform(&self, anchor: DVec2) -> Transform {
        let r = &self.play.park;
        Transform {
            translation: Vec3::new(
                (r.centre[0] - anchor.x) as f32,
                self.ground[4],
                (r.centre[1] - anchor.y) as f32,
            ),
            rotation: Quat::from_rotation_y(r.yaw as f32),
            scale: Vec3::ONE,
        }
    }
}

/// Park-local `p` in `r`'s frame (`OrientedRect::corners`' axes).
pub(crate) fn at(r: &OrientedRect, p: [f64; 2]) -> [f64; 2] {
    let (s, c) = r.yaw.sin_cos();
    [
        r.centre[0] + p[0] * c + p[1] * s,
        r.centre[1] - p[0] * s + p[1] * c,
    ]
}

pub type Colour = [u8; 3];

// Timber, weathered; its planks a shade darker; hemp rope; iron chain; a sand pit's sand.
const TIMBER: Colour = [128, 96, 64];
const PLANK: Colour = [104, 78, 52];
const IRON: Colour = [66, 66, 70];
const SAND: Colour = [212, 194, 150];
// Galvanised chain, black rubber seats, a bench's slats.
const SLATS: Colour = [150, 104, 62];
// A railing's and a bench's frame: park green.
const PARK_GREEN: Colour = [42, 96, 64];
// The play equipment's paint and plastic, dealt out playground by playground.
const PAINT: [Colour; 6] = [
    [204, 42, 36],
    [32, 92, 184],
    [244, 190, 30],
    [44, 150, 72],
    [238, 120, 30],
    [126, 60, 160],
];
const TRUNK: Colour = [72, 58, 46];
const CROWNS: [Colour; 3] = [[58, 92, 46], [70, 104, 50], [50, 82, 44]];

/// The parts being built, one builder per colour, in park-local metres over the park's centre.
#[derive(Default)]
struct Parts {
    by_colour: HashMap<Colour, Builder>,
}

impl Parts {
    fn of(&mut self, c: Colour) -> &mut Builder {
        self.by_colour.entry(c).or_default()
    }

    /// A bar from `a` to `b`.
    fn bar(&mut self, c: Colour, a: Vec3, b: Vec3, r: f32) {
        self.of(c).prism(a, b, r);
    }

    /// A box of `size` centred at `centre`, turned by `rotation`.
    fn cuboid(&mut self, c: Colour, centre: Vec3, size: Vec3, rotation: Quat) {
        self.of(c).cuboid(centre, size, rotation);
    }

    /// A low-poly ball of radius `r` (a crown).
    fn ball(&mut self, c: Colour, centre: Vec3, r: Vec3) {
        const SEGMENTS: usize = 8;
        const RINGS: usize = 5;
        let mut p = vec![centre + Vec3::Y * r.y];
        for i in 1..RINGS {
            let t = std::f32::consts::PI * i as f32 / RINGS as f32;
            for k in 0..SEGMENTS {
                let a = std::f32::consts::TAU * (k as f32 + 0.5 * (i % 2) as f32) / SEGMENTS as f32;
                p.push(
                    centre
                        + Vec3::new(
                            t.sin() * a.cos() * r.x,
                            t.cos() * r.y,
                            t.sin() * a.sin() * r.z,
                        ),
                );
            }
        }
        p.push(centre - Vec3::Y * r.y);
        let ring = |i: usize, k: usize| 1 + (i - 1) * SEGMENTS + k % SEGMENTS;
        let mut tris = Vec::new();
        let last = p.len() - 1;
        for k in 0..SEGMENTS {
            tris.push([0, ring(1, k + 1), ring(1, k)]);
            tris.push([last, ring(RINGS - 1, k), ring(RINGS - 1, k + 1)]);
            for i in 1..RINGS - 1 {
                let (a, b) = (ring(i, k), ring(i, k + 1));
                let (c, d) = (ring(i + 1, k), ring(i + 1, k + 1));
                tris.push([a, b, d]);
                tris.push([a, d, c]);
            }
        }
        self.of(c).add(&p, &tris);
    }

    /// A flat disc (a prism of `sides`), radius `r`, from `y0` up to `y1`.
    fn disc(&mut self, c: Colour, centre: Vec2, r: f32, y0: f32, y1: f32, sides: usize) {
        let mut p = Vec::new();
        for k in 0..sides {
            let a = std::f32::consts::TAU * k as f32 / sides as f32;
            let (s, cs) = a.sin_cos();
            p.push(Vec3::new(centre.x + r * cs, y0, centre.y + r * s));
            p.push(Vec3::new(centre.x + r * cs, y1, centre.y + r * s));
        }
        p.push(Vec3::new(centre.x, y0, centre.y));
        p.push(Vec3::new(centre.x, y1, centre.y));
        let (bottom, top) = (2 * sides, 2 * sides + 1);
        let mut tris = Vec::new();
        for k in 0..sides {
            let (i, j) = (2 * k, 2 * ((k + 1) % sides));
            tris.push([i, i + 1, j + 1]);
            tris.push([i, j + 1, j]);
            tris.push([bottom, i, j]);
            tris.push([top, j + 1, i + 1]);
        }
        self.of(c).add(&p, &tris);
    }

    /// A four-sided peaked roof over `half` (x, z) at height `y`, `rise` high.
    fn peak(&mut self, c: Colour, centre: Vec3, half: Vec2, rise: f32) {
        let p = [
            centre + Vec3::new(-half.x, 0.0, -half.y),
            centre + Vec3::new(half.x, 0.0, -half.y),
            centre + Vec3::new(half.x, 0.0, half.y),
            centre + Vec3::new(-half.x, 0.0, half.y),
            centre + Vec3::Y * rise,
        ];
        self.of(c).add(
            &p,
            &[
                [0, 4, 1],
                [1, 4, 2],
                [2, 4, 3],
                [3, 4, 0],
                [0, 1, 2],
                [0, 2, 3],
            ],
        );
    }
}

/// One piece of equipment, built in its own frame (x along its length) at the origin on level
/// ground; [`model`] moves it to its place.
type Piece = fn(&mut Parts, &Look);

/// A playground's colours.
struct Look {
    era: Era,
    /// Posts and frames, decks and panels, roofs, slides.
    frame: Colour,
    deck: Colour,
    roof: Colour,
    slide: Colour,
    seed: u32,
}

impl Look {
    fn new(era: Era, seed: u32) -> Look {
        let pick =
            |k: u64| PAINT[(seed_unit_at(seed, 60, k) * PAINT.len() as f64) as usize % PAINT.len()];
        let frame = pick(0);
        // Each of the others differs from the frame.
        let other = |k: u64| {
            let c = pick(k);
            if c == frame {
                PAINT[(PAINT.iter().position(|p| *p == c).unwrap() + 2) % PAINT.len()]
            } else {
                c
            }
        };
        Look {
            era,
            frame,
            deck: other(1),
            roof: other(2),
            slide: other(3),
            seed,
        }
    }

    fn timber(&self) -> bool {
        self.era == Era::Timber
    }
}

/// The swings' two A-frames and beam. The seats hung under it are [`swing_seats`].
fn swings(p: &mut Parts, l: &Look) {
    let (frame, r) = if l.timber() {
        (TIMBER, 0.09)
    } else {
        (l.frame, 0.05)
    };
    let (half, top) = (2.6, swing_beam_m(l));
    for x in [-half, half] {
        for z in [-1.3, 1.3] {
            p.bar(
                frame,
                Vec3::new(x, -SINK_M, z * (1.0 + SINK_M / top)),
                Vec3::new(x, top, 0.0),
                r,
            );
        }
    }
    p.bar(
        frame,
        Vec3::new(-half - 0.2, top, 0.0),
        Vec3::new(half + 0.2, top, 0.0),
        r * 1.1,
    );
}

/// The seats under the beam of [`swings`], in its own frame: they move, so they are drawn apart
/// ([`seats`]).
fn swing_seats(l: &Look, skins: Skins) -> Vec<Swing> {
    // A bucket seat for the little ones in the middle of three.
    let (along, wardrobe): (&[(f32, Seat)], _) = if l.timber() {
        (&[(-1.2, Seat::Plank), (1.2, Seat::Plank)], Wardrobe::Old)
    } else {
        let seats = &[(-1.6, Seat::Belt), (0.0, Seat::Bucket), (1.6, Seat::Belt)];
        (seats, Wardrobe::New)
    };
    let top = swing_beam_m(l);
    let hung = |(k, &(x, seat)): (usize, &(f32, Seat))| Swing {
        pivot: Vec3::new(x, top, 0.0),
        yaw: 0.0,
        drop_m: top - SEAT_M,
        seat,
        wardrobe,
        skins,
        seed: u64::from(l.seed) << 8 | k as u64,
    };
    along.iter().enumerate().map(hung).collect()
}

/// How high (m) the swings' beam is.
fn swing_beam_m(l: &Look) -> f32 {
    if l.timber() { 2.9 } else { 2.5 }
}

/// A slide: a timber platform with a ladder and a chute of planks; or a play tower with a deck,
/// a roof, railing panels, a ladder and a moulded slide.
fn slide(p: &mut Parts, l: &Look) {
    let (deck_y, half) = if l.timber() { (1.8, 0.6) } else { (1.5, 0.8) };
    let post = if l.timber() { TIMBER } else { l.frame };
    let post_top = if l.timber() { deck_y + 0.9 } else { 3.0 };
    let r = if l.timber() { 0.07 } else { 0.06 };
    for (x, z) in [(-half, -half), (half, -half), (half, half), (-half, half)] {
        p.bar(post, Vec3::new(x, -SINK_M, z), Vec3::new(x, post_top, z), r);
    }
    let deck = if l.timber() { PLANK } else { l.deck };
    p.cuboid(
        deck,
        Vec3::new(0.0, deck_y, 0.0),
        Vec3::new(2.0 * half + 0.1, 0.08, 2.0 * half + 0.1),
        Quat::IDENTITY,
    );
    // The chute runs out along +x from the deck's edge to the ground.
    let run = if l.timber() { 3.6 } else { 3.4 };
    let drop = deck_y - 0.35;
    let angle = (drop / run).atan();
    let length = run.hypot(drop);
    let width = if l.timber() { 0.55 } else { 0.7 };
    let chute = if l.timber() { PLANK } else { l.slide };
    let mid = Vec3::new(half + run / 2.0, 0.35 + drop / 2.0, 0.0);
    let tilt = Quat::from_rotation_z(-angle);
    p.cuboid(chute, mid, Vec3::new(length, 0.06, width), tilt);
    for side in [-1.0, 1.0] {
        p.cuboid(
            chute,
            mid + tilt * Vec3::new(0.0, 0.12, side * (width / 2.0)),
            Vec3::new(length, 0.26, 0.05),
            tilt,
        );
    }
    // The run-out at its foot.
    p.cuboid(
        chute,
        Vec3::new(half + run + 0.35, 0.33, 0.0),
        Vec3::new(0.7, 0.06, width),
        Quat::IDENTITY,
    );
    // The ladder up the far side, leaning out along −x.
    let rail = if l.timber() { TIMBER } else { l.frame };
    let foot = -half - 0.9;
    for z in [-0.3, 0.3] {
        p.bar(
            rail,
            Vec3::new(foot, -0.1, z),
            Vec3::new(-half, deck_y + 0.6, z),
            0.04,
        );
    }
    let rungs = (deck_y / 0.3).round() as usize;
    for k in 1..=rungs {
        let t = k as f32 / (rungs as f32 + 0.6);
        let x = foot + (-half - foot) * t;
        let y = -0.1 + (deck_y + 0.6 + 0.1) * t;
        p.bar(rail, Vec3::new(x, y, -0.3), Vec3::new(x, y, 0.3), 0.025);
    }
    if l.timber() {
        // Handrails round the platform.
        for z in [-half, half] {
            p.bar(
                TIMBER,
                Vec3::new(-half, deck_y + 0.8, z),
                Vec3::new(half, deck_y + 0.8, z),
                0.04,
            );
        }
    } else {
        // Railing panels on the two sides, and a peaked roof.
        for z in [-half, half] {
            p.cuboid(
                l.deck,
                Vec3::new(0.0, deck_y + 0.45, z),
                Vec3::new(2.0 * half, 0.7, 0.05),
                Quat::IDENTITY,
            );
        }
        p.peak(
            l.roof,
            Vec3::new(0.0, post_top, 0.0),
            Vec2::splat(half + 0.25),
            0.9,
        );
        // A climbing wall up the open back corner, with its holds.
        p.cuboid(
            l.slide,
            Vec3::new(0.0, deck_y / 2.0, half + 0.35),
            Vec3::new(1.2, deck_y, 0.06),
            Quat::from_rotation_x(-0.35),
        );
    }
}

/// A jungle gym of timber poles: a 3 × 3 × 2 lattice; or a climbing dome of painted bars.
fn climber(p: &mut Parts, l: &Look) {
    if l.timber() {
        let s = 1.1;
        for i in 0..4 {
            for k in 0..4 {
                let (x, z) = ((i as f32 - 1.5) * s, (k as f32 - 1.5) * s);
                p.bar(TIMBER, Vec3::new(x, -SINK_M, z), Vec3::new(x, 2.2, z), 0.05);
            }
        }
        for y in [1.1, 2.2] {
            for i in 0..4 {
                let a = (i as f32 - 1.5) * s;
                p.bar(
                    TIMBER,
                    Vec3::new(-1.5 * s, y, a),
                    Vec3::new(1.5 * s, y, a),
                    0.04,
                );
                p.bar(
                    TIMBER,
                    Vec3::new(a, y, -1.5 * s),
                    Vec3::new(a, y, 1.5 * s),
                    0.04,
                );
            }
        }
        return;
    }
    let r = 1.8;
    let point = |ring: usize, k: usize| {
        let t = std::f32::consts::FRAC_PI_2 * ring as f32 / 3.0;
        let a = std::f32::consts::TAU * (k as f32 + 0.5 * (ring % 2) as f32) / 10.0;
        Vec3::new(r * t.cos() * a.cos(), r * t.sin(), r * t.cos() * a.sin())
    };
    for ring in 0..3 {
        for k in 0..10 {
            p.bar(l.frame, point(ring, k), point(ring, k + 1), 0.035);
            if ring < 2 {
                p.bar(l.frame, point(ring, k), point(ring + 1, k), 0.035);
                p.bar(l.frame, point(ring, k + 1), point(ring + 1, k), 0.035);
            } else {
                p.bar(l.frame, point(ring, k), Vec3::Y * r, 0.035);
            }
        }
        if ring == 0 {
            for k in 0..10 {
                let q = point(0, k);
                p.bar(l.frame, q - Vec3::Y * SINK_M, q, 0.035);
            }
        }
    }
}

/// A seesaw on its trestle, and beside it a sand pit (timber) or a roundabout and spring riders
/// (painted).
fn seesaw(p: &mut Parts, l: &Look) {
    let (stand, plank) = if l.timber() {
        (TIMBER, PLANK)
    } else {
        (l.frame, l.deck)
    };
    p.cuboid(
        stand,
        Vec3::new(0.0, 0.2 - SINK_M / 2.0, -1.5),
        Vec3::new(0.3, 0.4 + SINK_M, 0.5),
        Quat::IDENTITY,
    );
    let tilt = Quat::from_rotation_z(0.16 * (2.0 * seed_unit_at(l.seed, 61, 0) as f32 - 1.0));
    let pivot = Vec3::new(0.0, 0.45, -1.5);
    p.cuboid(plank, pivot, Vec3::new(3.6, 0.06, 0.28), tilt);
    for x in [-1.4, 1.4] {
        p.bar(
            stand,
            pivot + tilt * Vec3::new(x, 0.0, 0.0),
            pivot + tilt * Vec3::new(x, 0.35, 0.0),
            0.025,
        );
    }
    if l.timber() {
        // The sand pit: four boards round a bed of sand.
        let (cx, cz, h) = (0.0, 1.6, 1.7);
        p.cuboid(
            SAND,
            Vec3::new(cx, 0.08 - SINK_M / 2.0, cz),
            Vec3::new(2.0 * h, 0.16 + SINK_M, 2.0 * h),
            Quat::IDENTITY,
        );
        for (dx, dz, sx, sz) in [
            (0.0, -h, 2.0 * h + 0.1, 0.08),
            (0.0, h, 2.0 * h + 0.1, 0.08),
            (-h, 0.0, 0.08, 2.0 * h),
            (h, 0.0, 0.08, 2.0 * h),
        ] {
            p.cuboid(
                PLANK,
                Vec3::new(cx + dx, 0.15 - SINK_M / 2.0, cz + dz),
                Vec3::new(sx, 0.3 + SINK_M, sz),
                Quat::IDENTITY,
            );
        }
        return;
    }
    // The roundabout: a disc on a hub, four bent handles.
    let c = Vec2::new(-1.6, 1.6);
    p.disc(l.slide, c, 1.0, 0.2, 0.3, 16);
    p.disc(IRON, c, 0.12, -SINK_M, 0.3, 8);
    for k in 0..4 {
        let a = std::f32::consts::FRAC_PI_2 * k as f32;
        let (s, cs) = a.sin_cos();
        let o = Vec3::new(c.x, 0.3, c.y);
        let out = Vec3::new(cs, 0.0, s) * 0.9;
        p.bar(l.frame, o + out, o + out * 0.25 + Vec3::Y * 0.7, 0.025);
    }
    // Two spring riders.
    for (k, x) in [1.0f32, 2.3].into_iter().enumerate() {
        let body = if k == 0 { l.roof } else { l.deck };
        p.bar(IRON, Vec3::new(x, -0.2, 1.6), Vec3::new(x, 0.4, 1.6), 0.07);
        p.cuboid(
            body,
            Vec3::new(x, 0.55, 1.6),
            Vec3::new(0.7, 0.32, 0.26),
            Quat::IDENTITY,
        );
        p.cuboid(
            body,
            Vec3::new(x + 0.3, 0.85, 1.6),
            Vec3::new(0.22, 0.3, 0.22),
            Quat::IDENTITY,
        );
    }
}

/// A bench, x along its seat, its back on −z.
fn bench(p: &mut Parts, l: &Look) {
    let (frame, seat) = if l.timber() {
        (PLANK, TIMBER)
    } else {
        (PARK_GREEN, SLATS)
    };
    for x in [-0.8, 0.8] {
        p.cuboid(
            frame,
            Vec3::new(x, 0.2 - SINK_M / 2.0, 0.0),
            Vec3::new(0.06, 0.4 + SINK_M, 0.45),
            Quat::IDENTITY,
        );
    }
    p.cuboid(
        seat,
        Vec3::new(0.0, 0.43, 0.0),
        Vec3::new(1.9, 0.05, 0.42),
        Quat::IDENTITY,
    );
    p.cuboid(
        seat,
        Vec3::new(0.0, 0.75, -0.22),
        Vec3::new(1.9, 0.3, 0.04),
        Quat::from_rotation_x(-0.15),
    );
}

/// A piece's room (m, along and across the play area): the generated playgrounds' play areas
/// hold two by two.
const CELL_M: [f32; 2] = [12.0, 8.0];
/// The most a piece takes along the play area (m), but for the slide.
const PIECE_M: f32 = 5.8;
/// The narrowest lawn (m) with benches on it.
const MIN_BENCH_LAWN_M: f32 = 1.5;

/// How high (m) a swing's seat hangs over the ground.
const SEAT_M: f32 = 0.5;

/// The pieces dealt out to the play area's cells.
const PIECES: [Piece; 4] = [swings, slide, climber, seesaw];
const SWINGS: usize = 0;
const SLIDE: usize = 1;
const CLIMBER: usize = 2;

/// The play area's cells (its quarters at the generated playgrounds' sizes), the longer way along
/// its length: as many pieces as it holds room for, up to two rows of four.
struct Cells {
    /// The play area's half extents (m).
    half: [f32; 2],
    long_x: bool,
    cols: usize,
    rows: usize,
    /// Whether one cell was halved to give a piece and a sprinkler their places.
    shared: bool,
}

impl Cells {
    fn of(p: &PlacedPlayground) -> Cells {
        let pad = p.play.pad();
        let long_x = pad.half[0] >= pad.half[1];
        let half = pad.half.map(|h| h as f32);
        let [a, b] = half;
        let (along, across) = if long_x { (a, b) } else { (b, a) };
        let cols = ((2.0 * along / CELL_M[0]).round() as usize).clamp(1, 4);
        let rows = ((2.0 * across / CELL_M[1]).round() as usize).clamp(1, 2);
        // A small one keeps its piece beside the sprinkler where both fit.
        let shared = p.sprinkler.is_some() && cols * rows == 1 && along >= PIECE_M;
        Cells {
            half,
            long_x,
            cols: if shared { 2 } else { cols },
            rows,
            shared,
        }
    }

    fn count(&self) -> usize {
        self.cols * self.rows
    }

    /// The turn that lays a piece along the play area.
    fn turn(&self) -> f32 {
        if self.long_x {
            0.0
        } else {
            std::f32::consts::FRAC_PI_2
        }
    }

    /// The middle of cell `q`.
    fn middle(&self, q: usize) -> Vec2 {
        let [a, b] = self.half;
        let (i, j) = ((q % self.cols) as f32, (q / self.cols) as f32);
        let u = (2.0 * i + 1.0) / self.cols as f32 - 1.0;
        let v = (2.0 * j + 1.0) / self.rows as f32 - 1.0;
        if self.long_x {
            Vec2::new(u * a, v * b)
        } else {
            Vec2::new(v * a, u * b)
        }
    }
}

/// A piece of equipment and where it stands, park-local.
struct Laid {
    /// Its index in [`PIECES`].
    piece: usize,
    rotation: Quat,
    lift: Vec3,
}

/// The pieces dealt out to the cells of `p`'s play area, all four before any repeats, each turned
/// a half turn now and then and on its own ground.
fn dealt(p: &PlacedPlayground) -> Vec<Laid> {
    let unit = |stream: u32, k: u64| seed_unit_at(p.play.seed, stream, k);
    let cells = Cells::of(p);
    let wet = sprinklers::cell(p);
    let mut order = [0usize, 1, 2, 3];
    for k in (1..4).rev() {
        let j = (unit(70, k as u64) * (k + 1) as f64) as usize % (k + 1);
        order.swap(k, j);
    }
    let lay = |q: usize| {
        let piece = match order[q % 4] {
            SLIDE if cells.shared => CLIMBER,
            piece => piece,
        };
        let centre = cells.middle(q);
        let flip = if unit(71, q as u64) < 0.5 {
            0.0
        } else {
            std::f32::consts::PI
        };
        let ground = p.ground_at([f64::from(centre.x), f64::from(centre.y)]) - p.ground[4];
        Laid {
            piece,
            rotation: Quat::from_rotation_y(cells.turn() + flip),
            lift: Vec3::new(centre.x, ground, centre.y),
        }
    };
    (0..cells.count())
        .filter(|q| Some(*q) != wet)
        .map(lay)
        .collect()
}

/// The seats of `p`'s swings, park-local over the ground at its centre: they move, and most have
/// a child on them, of the peoples that live there.
pub fn seats(p: &PlacedPlayground, skins: Skins) -> Vec<Swing> {
    if p.play.era == Era::Plaza {
        return Vec::new();
    }
    let look = Look::new(p.play.era, p.play.seed);
    let sets = dealt(p).into_iter().filter(|laid| laid.piece == SWINGS);
    sets.enumerate()
        .flat_map(|(set, laid)| {
            swing_seats(&look, skins).into_iter().map(move |one| Swing {
                pivot: laid.rotation * one.pivot + laid.lift,
                yaw: laid.rotation.to_euler(EulerRot::YXZ).0,
                seed: one.seed ^ (set as u64) << 48,
                ..one
            })
        })
        .collect()
}

/// The playground's parts (module docs), one builder per colour, in park-local metres over
/// the ground at its centre.
pub fn model(p: &PlacedPlayground) -> Vec<(Colour, Builder)> {
    let play = &p.play;
    let look = Look::new(play.era, play.seed);
    let mut parts = Parts::default();
    if play.era == Era::Plaza {
        plaza(&mut parts, &look, p);
        return by_colour(parts);
    }
    let unit = |stream: u32, k: u64| seed_unit_at(play.seed, stream, k);
    let [a, b] = Cells::of(p).half;
    let ground = |x: f32, z: f32| p.ground_at([f64::from(x), f64::from(z)]) - p.ground[4];
    for laid in dealt(p) {
        let mut one = Parts::default();
        PIECES[laid.piece](&mut one, &look);
        for (c, b) in one.by_colour {
            parts
                .of(c)
                .append_with(&b, |v| laid.rotation * v + laid.lift);
        }
    }
    sprinklers::fittings(&mut parts, &look, p);
    // The fence round the play area, with a gate in the middle of each long side.
    fence(&mut parts, &look, [a, b], &ground);
    // Benches on the lawn, facing the play area, and trees in its corners.
    let lawn = play.lawn_m as f32;
    let [pa, pb] = play.park.half.map(|h| h as f32);
    let benches = if lawn >= MIN_BENCH_LAWN_M { 2 } else { 0 };
    for (k, side) in [-1.0f32, 1.0].into_iter().enumerate().take(benches) {
        let x = (unit(72, k as u64) as f32 - 0.5) * a;
        let z = side * (b + lawn.min(3.0) * 0.5 + 0.4);
        let mut one = Parts::default();
        bench(&mut one, &look);
        // The bench's back on −z: face the play area.
        let rotation = Quat::from_rotation_y(if side > 0.0 {
            std::f32::consts::PI
        } else {
            0.0
        });
        let lift = Vec3::new(x, ground(x, z), z);
        for (c, b) in one.by_colour {
            parts.of(c).append_with(&b, |v| rotation * v + lift);
        }
    }
    if lawn >= 6.0 {
        for (k, (sx, sz)) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .into_iter()
            .enumerate()
        {
            if !p.corner_trees_clear[k] || unit(73, k as u64) < 0.25 {
                continue;
            }
            let (x, z) = (sx * (pa - lawn * 0.45), sz * (pb - lawn * 0.45));
            let y = ground(x, z);
            let h = 6.0 + 3.0 * unit(74, k as u64) as f32;
            let r = (lawn * 0.42).min(3.2);
            parts.bar(
                TRUNK,
                Vec3::new(x, y - SINK_M, z),
                Vec3::new(x, y + h * 0.55, z),
                0.16,
            );
            parts.ball(
                CROWNS[k % 3],
                Vec3::new(x, y + h * 0.62, z),
                Vec3::new(r, h * 0.38, r),
            );
        }
    }
    by_colour(parts)
}

/// The parts' builders that hold anything, in a fixed order.
fn by_colour(parts: Parts) -> Vec<(Colour, Builder)> {
    let mut out: Vec<_> = parts
        .by_colour
        .into_iter()
        .filter(|(_, b)| !b.is_empty())
        .collect();
    out.sort_by_key(|(c, _)| *c);
    out
}

/// A plaza's trees stand this far apart (m) at least, and this far (m) in from its edge.
const PLAZA_TREE_M: f32 = 11.0;
const PLAZA_EDGE_M: f32 = 4.0;
/// The most trees on one plaza: a large one spaces them wider.
const PLAZA_MAX_TREES: f32 = 36.0;
/// The share of a plaza's tree spots left open, and of its trees with a bench beside them.
const PLAZA_OPEN: f64 = 0.15;
const PLAZA_BENCHES: f64 = 0.6;
/// A planter's stone kerb: radius and height (m).
const PLANTER_M: [f32; 2] = [1.3, 0.45];
const PLANTER: Colour = [150, 146, 138];
/// A plaza at least this wide (m, inside its edge margin) has a fountain in its middle: a round
/// stone basin, its water, a pedestal bowl and the jet (Tony, 2026-12-18: "Maybe even
/// fountains?"). Trees keep [`FOUNTAIN_CLEAR_M`] off its centre.
const FOUNTAIN_PLAZA_M: f32 = 24.0;
const FOUNTAIN_M: f32 = 3.6;
const FOUNTAIN_CLEAR_M: f32 = 6.5;
const FOUNTAIN_WATER: Colour = [84, 120, 140];
const FOUNTAIN_JET: Colour = [214, 228, 236];

/// Whether `play` is a plaza with a fountain in its middle (at its park-local origin, its bowl's
/// water [`FOUNTAIN_BOWL_Y`] over the ground there).
pub fn has_fountain(play: &Playground) -> bool {
    play.era == Era::Plaza
        && 2.0 * (play.park.half[0].min(play.park.half[1]) as f32 - PLAZA_EDGE_M)
            >= FOUNTAIN_PLAZA_M
}

/// The fountain's upper bowl's water and the jet's top over the ground (m).
pub const FOUNTAIN_BOWL_Y: f32 = 1.52;
pub const FOUNTAIN_JET_Y: f32 = 3.4;
/// The spray's drops: the central jet's, and each of the basin rim's jets'.
const JET_DROPS: usize = 120;
const RIM_JETS: usize = 8;
const RIM_DROPS: usize = 14;
const GRAVITY: f32 = 9.81;

/// A fountain's spray at time `t` (s), close up (Tony, 2026-12-18: "At close range we can have
/// the fountains spray water"): each drop's park-local position, size (m) and colour (linear
/// RGBA). The central jet rises from the bowl to [`FOUNTAIN_JET_Y`] and falls back into the
/// bowl as an umbrella; the basin's rim jets arc inward to land short of the pedestal. Every
/// drop is in flight on a loop of its own phase, so the spray runs steadily.
pub fn spray(t: f32) -> Vec<(Vec3, f32, [f32; 4])> {
    let mut out = Vec::with_capacity(JET_DROPS + RIM_JETS * RIM_DROPS);
    // The central jet: up the jet's height, out to land inside the bowl.
    let rise = FOUNTAIN_JET_Y - FOUNTAIN_BOWL_Y;
    let v = (2.0 * GRAVITY * rise).sqrt();
    let flight = 2.0 * v / GRAVITY;
    let out_speed = 0.85 / flight;
    for i in 0..JET_DROPS {
        let phase = (t / flight + i as f32 / JET_DROPS as f32 * 7.0).fract();
        let age = phase * flight;
        let a = i as f32 * 2.399_963;
        let r = out_speed * age;
        let y = FOUNTAIN_BOWL_Y + v * age - 0.5 * GRAVITY * age * age;
        let rising = age < 0.5 * flight;
        out.push((
            Vec3::new(a.cos() * r, y, a.sin() * r),
            if rising { 0.07 } else { 0.05 },
            [0.86, 0.94, 1.0, if rising { 0.75 } else { 0.55 }],
        ));
    }
    // The rim jets: from the basin's rim, inward, landing a metre and a half out.
    let rim = FOUNTAIN_M - 0.45;
    let lands = 1.6;
    let up = (2.0 * GRAVITY * 1.1).sqrt();
    let rim_flight = 2.0 * up / GRAVITY;
    for j in 0..RIM_JETS {
        let a = std::f32::consts::TAU * j as f32 / RIM_JETS as f32;
        let dir = Vec3::new(a.cos(), 0.0, a.sin());
        for i in 0..RIM_DROPS {
            let phase = (t / rim_flight + i as f32 / RIM_DROPS as f32 + 0.37 * j as f32).fract();
            let age = phase * rim_flight;
            let r = rim - (rim - lands) * phase;
            let y = 0.55 + up * age - 0.5 * GRAVITY * age * age;
            out.push((dir * r + Vec3::Y * y, 0.05, [0.86, 0.94, 1.0, 0.6]));
        }
    }
    out
}

/// A plaza ([`Era::Plaza`]): trees in round stone planters in rows across it, some spots left
/// open, a bench beside most trees, its back to the planter, and a fountain in the middle of a
/// large one.
fn plaza(parts: &mut Parts, look: &Look, p: &PlacedPlayground) {
    let play = &p.play;
    let unit = |stream: u32, k: u64| seed_unit_at(play.seed, stream, k);
    let ground = |x: f32, z: f32| p.ground_at([f64::from(x), f64::from(z)]) - p.ground[4];
    let [a, b] = play.park.half.map(|h| h as f32 - PLAZA_EDGE_M);
    if a <= 0.0 || b <= 0.0 {
        return;
    }
    let fountain = has_fountain(play);
    if fountain {
        let y = ground(0.0, 0.0);
        parts.disc(PLANTER, Vec2::ZERO, FOUNTAIN_M, y - SINK_M, y + 0.5, 20);
        parts.disc(
            FOUNTAIN_WATER,
            Vec2::ZERO,
            FOUNTAIN_M - 0.3,
            y + 0.5,
            y + 0.52,
            20,
        );
        parts.disc(PLANTER, Vec2::ZERO, 0.35, y + 0.5, y + 1.3, 8);
        parts.disc(PLANTER, Vec2::ZERO, 1.2, y + 1.3, y + 1.5, 12);
        parts.disc(FOUNTAIN_WATER, Vec2::ZERO, 1.05, y + 1.5, y + 1.52, 12);
        parts.disc(FOUNTAIN_JET, Vec2::ZERO, 0.12, y + 1.5, y + 3.4, 6);
    }
    let step = PLAZA_TREE_M.max((4.0 * a * b / PLAZA_MAX_TREES).sqrt());
    let cols = ((2.0 * a / step).floor() as usize).max(1);
    let rows = ((2.0 * b / step).floor() as usize).max(1);
    for q in 0..cols * rows {
        let (i, j) = ((q % cols) as f32, (q / cols) as f32);
        let x = ((2.0 * i + 1.0) / cols as f32 - 1.0) * a;
        let z = ((2.0 * j + 1.0) / rows as f32 - 1.0) * b;
        if unit(80, q as u64) < PLAZA_OPEN || (fountain && x.hypot(z) < FOUNTAIN_CLEAR_M) {
            continue;
        }
        let y = ground(x, z);
        parts.disc(
            PLANTER,
            Vec2::new(x, z),
            PLANTER_M[0],
            y - SINK_M,
            y + PLANTER_M[1],
            10,
        );
        let h = 6.5 + 3.0 * unit(81, q as u64) as f32;
        let r = 2.4 + 0.8 * unit(82, q as u64) as f32;
        parts.bar(
            TRUNK,
            Vec3::new(x, y, z),
            Vec3::new(x, y + h * 0.55, z),
            0.16,
        );
        parts.ball(
            CROWNS[q % 3],
            Vec3::new(x, y + h * 0.62, z),
            Vec3::new(r, h * 0.38, r),
        );
        if unit(83, q as u64) < PLAZA_BENCHES {
            // On the planter's −z or +z side, facing away from it.
            let side = if unit(84, q as u64) < 0.5 { -1.0 } else { 1.0 };
            let bz = z + side * (PLANTER_M[0] + 0.6);
            let mut one = Parts::default();
            bench(&mut one, look);
            let rotation = Quat::from_rotation_y(if side > 0.0 {
                0.0
            } else {
                std::f32::consts::PI
            });
            let lift = Vec3::new(x, ground(x, bz), bz);
            for (c, b) in one.by_colour {
                parts.of(c).append_with(&b, |v| rotation * v + lift);
            }
        }
    }
}

/// The play area's fence: timber pickets on two rails, or a painted railing, a gate in the
/// middle of each long side.
fn fence(parts: &mut Parts, look: &Look, [a, b]: [f32; 2], ground: &impl Fn(f32, f32) -> f32) {
    let (colour, h, step, r) = if look.timber() {
        (TIMBER, 0.9, 0.5, 0.03)
    } else {
        (PARK_GREEN, 1.0, 2.0, 0.03)
    };
    let edges = [
        (Vec2::new(-a, -b), Vec2::new(a, -b)),
        (Vec2::new(a, -b), Vec2::new(a, b)),
        (Vec2::new(a, b), Vec2::new(-a, b)),
        (Vec2::new(-a, b), Vec2::new(-a, -b)),
    ];
    const GATE_M: f32 = 1.6;
    for (e, (p0, p1)) in edges.into_iter().enumerate() {
        let length = p0.distance(p1);
        let long = e % 2 == if a >= b { 0 } else { 1 };
        // Runs of fence: the whole edge, or its two halves either side of the gate.
        let runs: Vec<(f32, f32)> = if long {
            vec![
                (0.0, length / 2.0 - GATE_M / 2.0),
                (length / 2.0 + GATE_M / 2.0, length),
            ]
        } else {
            vec![(0.0, length)]
        };
        let dir = (p1 - p0) / length;
        for (t0, t1) in runs {
            let at = |t: f32| {
                let q = p0 + dir * t;
                Vec3::new(q.x, ground(q.x, q.y), q.y)
            };
            let n = ((t1 - t0) / step).ceil().max(1.0) as usize;
            for k in 0..=n {
                let q = at(t0 + (t1 - t0) * k as f32 / n as f32);
                parts.bar(
                    colour,
                    q - Vec3::Y * SINK_M,
                    q + Vec3::Y * h,
                    if look.timber() { 0.04 } else { r },
                );
            }
            for y in if look.timber() {
                [0.3, 0.75]
            } else {
                [h, 0.15]
            } {
                parts.bar(colour, at(t0) + Vec3::Y * y, at(t1) + Vec3::Y * y, r);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placed(era: Era, lawn_m: f64, tilt: f32) -> PlacedPlayground {
        let pad = era.pad_m();
        let play = Playground {
            park: OrientedRect {
                centre: [300.0, -120.0],
                half: [pad[0] / 2.0 + lawn_m, pad[1] / 2.0 + lawn_m],
                yaw: 0.4,
            },
            lawn_m,
            era,
            seed: 12345,
        };
        PlacedPlayground::new(play, |x, _| 40.0 + tilt * (x - 300.0) as f32)
    }

    /// A painted play area with no lawn, on level ground.
    pub(super) fn play_area(half: [f64; 2], seed: u32) -> PlacedPlayground {
        let play = Playground {
            park: OrientedRect {
                centre: [0.0, 0.0],
                half,
                yaw: 0.7,
            },
            lawn_m: 0.0,
            era: Era::Painted,
            seed,
        };
        PlacedPlayground::new(play, |_, _| 3.0)
    }

    #[test]
    fn the_ground_is_sampled_over_the_park_and_interpolated_between() {
        let p = placed(Era::Painted, 9.0, 0.05);
        assert!((p.ground[4] - 40.0).abs() < 1e-4);
        // Along the park's own x the ground rises by the tilt times the turned distance.
        let h = p.play.park.half;
        let c = p.play.park.yaw.cos();
        let east = 40.0 + 0.05 * (h[0] * c) as f32;
        assert!((p.ground_at([h[0], 0.0]) - east).abs() < 1e-3);
        assert!((p.ground_at([h[0] / 2.0, 0.0]) - (40.0 + east) / 2.0).abs() < 1e-3);
        // Its transform stands it on the centre's ground, relative to its tile's corner.
        let t = p.transform(DVec2::new(0.0, -400.0));
        assert_eq!(t.translation, Vec3::new(300.0, 40.0, 280.0));
    }

    #[test]
    fn each_era_has_its_own_materials_and_stays_in_its_park() {
        for era in [Era::Timber, Era::Painted] {
            let p = placed(era, 9.0, 0.0);
            let parts = model(&p);
            let colours: Vec<Colour> = parts.iter().map(|(c, _)| *c).collect();
            assert!(colours.contains(&TRUNK), "{era:?}: trees on a wide lawn");
            match era {
                Era::Timber => {
                    assert!(colours.contains(&TIMBER) && colours.contains(&SAND));
                    assert!(
                        !colours.iter().any(|c| PAINT.contains(c)),
                        "{era:?} is unpainted"
                    );
                }
                Era::Painted => {
                    assert!(!colours.contains(&TIMBER));
                    assert!(colours.iter().filter(|c| PAINT.contains(c)).count() >= 2);
                }
                Era::Plaza => unreachable!("a_plaza_has_trees_and_benches_and_no_equipment"),
            }
            let [a, b] = p.play.park.half.map(|h| h as f32);
            let mut top = 0.0f32;
            for (_, builder) in &parts {
                for v in builder.positions() {
                    assert!(
                        v.x.abs() <= a + 0.01 && v.z.abs() <= b + 0.01,
                        "{era:?}: {v}"
                    );
                    assert!(v.y >= -SINK_M - 0.1, "{era:?}: {v}");
                    top = top.max(v.y);
                }
            }
            // Trees are the tallest things in it.
            assert!((5.0..10.0).contains(&top), "{era:?}: {top}");
            // Its equipment within the play area, a little higher than a child.
            let pad = p.play.pad();
            for (c, builder) in &parts {
                if *c == TRUNK || CROWNS.contains(c) || *c == PARK_GREEN || *c == SLATS {
                    continue;
                }
                for v in builder.positions() {
                    assert!(v.y < 4.5, "{era:?} {c:?}: {v}");
                    if *c != PLANK && *c != TIMBER {
                        assert!(
                            v.x.abs() <= pad.half[0] as f32 + 0.6
                                && v.z.abs() <= pad.half[1] as f32 + 0.6,
                            "{era:?} {c:?}: {v}"
                        );
                    }
                }
            }
        }
    }

    /// No piece but the slide is longer than [`PIECE_M`], and a small playground with a sprinkler
    /// keeps one.
    #[test]
    fn a_small_playground_keeps_a_piece_beside_its_sprinkler() {
        for seed in 0..8 {
            let look = Look::new(Era::Painted, seed);
            for piece in (0..PIECES.len()).filter(|&k| k != SLIDE) {
                let mut one = Parts::default();
                PIECES[piece](&mut one, &look);
                let points = one.by_colour.values().flat_map(|b| b.faces()).flatten();
                let long = points.map(|p| p.x.abs()).fold(0.0, f32::max) * 2.0;
                assert!(long <= PIECE_M, "{long}");
            }
            let towards = [5.0, 0.0];
            let spray = timefly_core::settlement::city::spray_showers::Spray::Post;
            let p =
                play_area([8.2, 4.4], seed).with(Vec::new(), Some(Sprinkler { spray, towards }));
            let wet = sprinklers::cell(&p);
            assert_eq!((Cells::of(&p).count(), wet), (2, Some(1)));
        }
    }

    /// A mapped play area (no lawn) holds as many pieces as it has room for, all within it, and
    /// no benches outside it.
    #[test]
    fn a_mapped_play_area_is_filled_by_its_size() {
        let mut last = 0;
        for half in [[4.5, 3.0], [6.0, 4.0], [10.0, 6.0], [24.0, 9.0]] {
            let play = Playground {
                park: OrientedRect {
                    centre: [0.0, 0.0],
                    half,
                    yaw: 1.1,
                },
                lawn_m: 0.0,
                era: Era::Painted,
                seed: 777,
            };
            let parts = model(&PlacedPlayground::new(play, |_, _| 3.0));
            let mut vertices = 0;
            for (c, builder) in &parts {
                assert!(*c != TRUNK, "no trees without a lawn");
                for v in builder.positions() {
                    vertices += 1;
                    // Pieces at the smallest sizes may lean a little over the edge.
                    assert!(
                        v.x.abs() <= half[0] as f32 + 1.5 && v.z.abs() <= half[1] as f32 + 1.5,
                        "{half:?} {c:?}: {v}"
                    );
                }
            }
            assert!(vertices > last, "{half:?}: {vertices} after {last}");
            last = vertices;
        }
    }

    /// A plaza holds trees in planters and benches, no play equipment, all within it; a large one
    /// spaces its trees wider rather than holding hundreds.
    #[test]
    fn a_plaza_has_trees_and_benches_and_no_equipment() {
        for half in [[18.0, 16.0], [60.0, 25.0], [150.0, 150.0]] {
            let play = Playground {
                park: OrientedRect {
                    centre: [0.0, 0.0],
                    half,
                    yaw: 0.4,
                },
                lawn_m: 0.0,
                era: Era::Plaza,
                seed: 4242,
            };
            let parts = model(&PlacedPlayground::new(play, |_, _| 3.0));
            let colours: Vec<Colour> = parts.iter().map(|(c, _)| *c).collect();
            for c in [TRUNK, PLANTER, SLATS, PARK_GREEN] {
                assert!(colours.contains(&c), "{half:?}: {c:?}");
            }
            assert!(
                !colours
                    .iter()
                    .any(|c| PAINT.contains(c) || [TIMBER, SAND].contains(c)),
                "{half:?}: {colours:?}"
            );
            // A crown is a ball of 34 vertices.
            let trees: usize = parts
                .iter()
                .filter(|(c, _)| CROWNS.contains(c))
                .map(|(_, b)| b.positions().len() / 34)
                .sum();
            assert!((1..=36).contains(&trees), "{half:?}: {trees} trees");
            assert_eq!(
                colours.contains(&FOUNTAIN_JET),
                half[1] >= 16.0,
                "{half:?}: a fountain in a large plaza"
            );
            for (c, builder) in &parts {
                for v in builder.positions() {
                    assert!(
                        v.x.abs() <= half[0] as f32 && v.z.abs() <= half[1] as f32,
                        "{half:?} {c:?}: {v}"
                    );
                }
            }
        }
    }

    /// The spray stays over the fountain's water: the jet's drops fall back inside the bowl, the
    /// rim jets' inside the basin, none below its water or above the jet.
    #[test]
    fn the_spray_stays_over_the_fountain() {
        for k in 0..40 {
            let drops = spray(k as f32 * 0.137);
            assert_eq!(drops.len(), JET_DROPS + RIM_JETS * RIM_DROPS);
            for (p, size, _) in drops {
                let r = p.x.hypot(p.z);
                assert!(r <= FOUNTAIN_M - 0.3, "{p}");
                assert!(p.y >= 0.5 - 0.01 && p.y <= FOUNTAIN_JET_Y + 0.01, "{p}");
                assert!(size > 0.0 && size < 0.1);
                if r < 1.05 {
                    continue;
                }
                assert!(p.y < FOUNTAIN_JET_Y, "{p}");
            }
        }
    }

    /// Each set of swings has its seats under its beam, none in a plaza.
    #[test]
    fn the_seats_hang_from_the_beams() {
        for (era, each) in [(Era::Timber, 2), (Era::Painted, 3)] {
            let p = placed(era, 4.5, 0.05);
            let sets: Vec<Laid> = dealt(&p)
                .into_iter()
                .filter(|l| l.piece == SWINGS)
                .collect();
            let seats = seats(&p, Skins::EVERYONE);
            assert_eq!(seats.len(), each * sets.len(), "{era:?}");
            assert!(!sets.is_empty(), "{era:?}: four cells hold all four pieces");
            for (k, seat) in seats.iter().enumerate() {
                let own = &sets[k / each];
                let hung = own.rotation.inverse() * (seat.pivot - own.lift);
                assert!(hung.x.abs() < 2.0 && hung.z.abs() < 1e-3, "{hung}");
                assert!((hung.y - seat.drop_m - SEAT_M).abs() < 1e-3);
                let ahead = Quat::from_rotation_y(seat.yaw) * Vec3::Z;
                assert!(ahead.distance(own.rotation * Vec3::Z) < 1e-3);
            }
        }
        let plaza = placed(Era::Plaza, 0.0, 0.0);
        assert!(super::seats(&plaza, Skins::EVERYONE).is_empty());
    }

    #[test]
    fn a_narrow_lawn_has_no_trees() {
        let parts = model(&placed(Era::Timber, 4.5, 0.0));
        assert!(!parts.iter().any(|(c, _)| *c == TRUNK));
    }
}

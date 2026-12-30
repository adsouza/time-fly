//! The steamboats of the American rivers ([`super::craft`]): side-wheel and stern-wheel packets, a
//! showboat with the towboat that pushes it, and today's Natchez of New Orleans.
//!
//! All stand on one build: a shallow hull under a wide main deck, a gallery with posts round every
//! deck over it, the officers' cabin (the texas) on the roof with the pilothouse on top, and a pair of
//! tall stacks with crowns. The wheels turn on their own ([`Craft::wheels`]).

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use timefly_core::maritime::Hull;
use timefly_geom::{Builder, lettering, taper};

use super::craft::{Craft, Layers, Lines};
use super::ferry::{GLASS, House, MAROON, WHITE, finished, plan};

const BLACK: [u8; 3] = [26, 26, 28];
const IRON: [u8; 3] = [78, 78, 80];
const PLANK: [u8; 3] = [158, 138, 108];
const TAR: [u8; 3] = [122, 116, 106];
const GOLD: [u8; 3] = [206, 164, 66];
const DOOR: [u8; 3] = [92, 60, 40];
const COTTON: [u8; 3] = [214, 204, 180];
const BARN_RED: [u8; 3] = [158, 44, 36];
const WHEEL_RED: [u8; 3] = [182, 36, 30];
const NAVY: [u8; 3] = [32, 46, 92];
const BOTTLE: [u8; 3] = [40, 78, 60];
const COPPER: [u8; 3] = [184, 112, 64];

/// Where a boat's wheels are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Wheels {
    /// One across the stern.
    Stern,
    /// One in a box on each side.
    Sides,
}

/// A packet's looks.
#[derive(Clone, Copy, Debug)]
struct Look {
    wheels: Wheels,
    wheel: [u8; 3],
    wheel_radius_m: f32,
    /// The edges of its decks.
    trim: [u8; 3],
    /// The main deck over the water, and how high the main deck, the cabin deck and the texas are.
    deck_m: f32,
    high_m: [f32; 3],
    /// A stack's radius and its height over the roof (m), and how far ahead they stand (a share of
    /// half the length).
    stack_m: [f32; 2],
    stack_at: f32,
    /// Cotton on the guards.
    cargo: bool,
    /// How many landing stages hang at the bow.
    stages: usize,
    /// Its name, on boards at the rail, and a steam organ on the roof.
    name: Option<&'static str>,
    calliope: bool,
}

const SIDE_WHEELER: Look = Look {
    wheels: Wheels::Sides,
    wheel: BARN_RED,
    wheel_radius_m: 5.0,
    trim: WHITE,
    deck_m: 1.5,
    high_m: [4.0, 3.5, 2.5],
    stack_m: [0.95, 15.0],
    stack_at: 0.36,
    cargo: true,
    stages: 1,
    name: None,
    calliope: false,
};

const STERN_WHEELER: Look = Look {
    wheels: Wheels::Stern,
    wheel_radius_m: 3.0,
    deck_m: 1.2,
    high_m: [3.4, 3.0, 2.3],
    stack_m: [0.62, 9.5],
    stack_at: 0.44,
    ..SIDE_WHEELER
};

const NATCHEZ: Look = Look {
    wheels: Wheels::Stern,
    wheel: WHEEL_RED,
    wheel_radius_m: 3.8,
    trim: BARN_RED,
    deck_m: 1.6,
    high_m: [3.7, 3.4, 3.0],
    stack_m: [0.8, 11.0],
    stack_at: 0.4,
    cargo: false,
    stages: 2,
    name: Some("NATCHEZ"),
    calliope: true,
};

/// Which steamboat a type is.
#[derive(Clone, Copy, Debug)]
enum Kind {
    Packet(&'static Look),
    Showboat,
}

fn kind(type_id: &str) -> Option<Kind> {
    Some(match type_id {
        "sidewheel-packet" => Kind::Packet(&SIDE_WHEELER),
        "sternwheel-packet" => Kind::Packet(&STERN_WHEELER),
        "steamboat-natchez" => Kind::Packet(&NATCHEZ),
        "showboat" => Kind::Showboat,
        _ => return None,
    })
}

/// Whether `type_id` is one of these.
pub fn is_steamboat(type_id: &str) -> bool {
    kind(type_id).is_some()
}

/// A paddle wheel, turning about its axle.
pub struct Wheel {
    pub mesh: Mesh,
    /// The middle of its axle.
    pub axles: Vec<Vec3>,
}

/// A level deck's outline: a square stern and a rounded bow.
#[derive(Clone, Copy)]
struct Deck {
    aft: f32,
    fore: f32,
    half: f32,
    /// How long the bow is.
    bow: f32,
}

/// How many steps a deck's outline has along it: half of them round its bow.
const STEPS: usize = 20;

impl Deck {
    fn half_at(&self, x: f32) -> f32 {
        let past = ((x - (self.fore - self.bow)) / self.bow).clamp(0.0, 1.0);
        self.half * (1.0 - past.powf(2.2)).sqrt().max(0.04)
    }

    /// The outline at `t` of the way from the stern to the bow.
    fn x(&self, t: f32) -> f32 {
        let shoulder = self.fore - self.bow;
        if t < 0.5 {
            self.aft + (shoulder - self.aft) * 2.0 * t
        } else {
            shoulder + self.bow * (PI * (t - 0.5)).sin()
        }
    }

    fn face(&self, b: &mut Builder, y: f32) {
        b.sheet(1, STEPS, |s, t| {
            let x = self.x(s);
            Vec3::new(x, y, self.half_at(x) * (2.0 * t - 1.0))
        });
    }

    /// Its edge between two heights.
    fn edge(&self, b: &mut Builder, [low, high]: [f32; 2]) {
        for side in [-1.0, 1.0] {
            b.sheet(1, STEPS, |s, t| {
                let x = self.x(s);
                Vec3::new(x, high + (low - high) * t, side * self.half_at(x))
            });
        }
        b.sheet(1, 1, |s, t| {
            let z = self.half * (2.0 * s - 1.0);
            Vec3::new(self.aft, high + (low - high) * t, z)
        });
    }

    /// A floor `thick` metres deep with its top at `y`, seen from above and from below.
    fn build(&self, yard: &mut Yard, [edge, floor]: [[u8; 3]; 2], y: f32, thick: f32) {
        self.edge(yard.gloss.of(edge), [y - thick, y]);
        self.face(yard.gloss.of(WHITE), y - thick);
        self.face(yard.matte.of(floor), y);
    }

    /// Points along one side of it, about `apart` metres from each other, `inset` metres in.
    fn along(&self, side: f32, apart: f32, inset: f32) -> Vec<Vec2> {
        let end = self.fore - inset;
        let mut points = Vec::new();
        let n = ((end - self.aft) / apart).round().max(2.0) as usize;
        for k in 0..=n {
            let x = self.aft + inset + (end - self.aft - inset) * k as f32 / n as f32;
            points.push(Vec2::new(x, side * (self.half_at(x) - inset).max(0.0)));
        }
        points
    }
}

/// The parts so far.
#[derive(Default)]
struct Yard {
    gloss: Layers,
    matte: Layers,
    metal: Layers,
}

impl Yard {
    /// The finished boat, with its hull alone and the heights that [`finished`] asks for.
    fn launched(self, below: &Builder, tops: [f32; 3], mouths: [Vec3; 2], wheels: Wheel) -> Craft {
        let mut craft = finished([self.gloss, self.matte, self.metal], below, tops);
        craft.exhaust = mouths.to_vec();
        craft.wheels = Some(wheels);
        craft
    }
}

/// An upright square post, without its ends.
fn post(b: &mut Builder, foot: Vec3, high: f32, wide: f32) {
    let h = wide / 2.0;
    let ring = [
        Vec3::new(h, 0.0, h),
        Vec3::new(h, 0.0, -h),
        Vec3::new(-h, 0.0, -h),
        Vec3::new(-h, 0.0, h),
    ];
    for k in 0..4 {
        b.sheet(1, 1, |s, t| {
            foot + ring[k].lerp(ring[(k + 1) % 4], s) + Vec3::Y * high * t
        });
    }
}

fn slab(b: &mut Builder, at: Vec3, size: Vec3) {
    b.cuboid(at, size, Quat::IDENTITY);
}

/// The way round a gallery: its posts, the scalloped boards between their heads, and its rail.
struct Gallery {
    /// The floor it stands on and the roof it carries (m).
    from: f32,
    to: f32,
    apart: f32,
    rail: bool,
    /// Where along the boat it is left open, and half how long (m).
    gap: [f32; 2],
}

impl Gallery {
    fn build(&self, b: &mut Builder, deck: &Deck) {
        let high = self.to - self.from;
        for side in [-1.0, 1.0] {
            let points = deck.along(side, self.apart, 0.18);
            let open = |p: &Vec2| (p.x - self.gap[0]).abs() < self.gap[1];
            let at = |p: Vec2, y: f32| Vec3::new(p.x, y, p.y);
            for p in points.iter().filter(|p| !open(p)) {
                post(b, at(*p, self.from), high, 0.16);
            }
            for w in points.windows(2) {
                if open(&w[0]) || open(&w[1]) {
                    continue;
                }
                b.sheet(1, 6, |s, t| {
                    let droop = 0.14 + 0.5 * (2.0 * s - 1.0).powi(2);
                    at(w[0].lerp(w[1], s), self.to - droop * t)
                });
                if self.rail {
                    for (y, wide) in [(1.0, 0.09), (0.7, 0.05), (0.45, 0.05), (0.2, 0.05)] {
                        b.sheet(1, 1, |s, t| {
                            at(w[0].lerp(w[1], s), self.from + y - wide * t)
                        });
                    }
                }
            }
        }
    }
}

/// A cabin between two heights, with a door or a window every `pane` metres along its sides.
fn cabin(yard: &mut Yard, [aft, fore, half]: [f32; 3], [from, to]: [f32; 2], pane: f32) {
    let walls = House {
        foot: (from, plan(aft, fore, half)),
        top: (to, plan(aft, fore, half)),
    };
    // Open above: a deck covers it.
    walls.walls(yard.gloss.of(WHITE), [0.0, 0.99], 0.0);
    let high = to - from;
    let n = ((fore - aft) / pane).round() as usize;
    for side in [-1.0f32, 1.0] {
        for k in 0..n {
            let x = aft + (k as f32 + 0.5) * (fore - aft) / n as f32;
            let door = k % 3 == 1;
            let paint = if door { DOOR } else { GLASS };
            let [low, top] = if door { [0.02, 0.74] } else { [0.32, 0.76] };
            let wide = if door { 0.5 } else { 0.42 };
            yard.gloss.of(paint).sheet(1, 1, |s, t| {
                let y = from + high * (top + (low - top) * t);
                Vec3::new(x + wide * (2.0 * s - 1.0), y, side * (half + 0.04))
            });
        }
    }
    // The windows across its front.
    let n = (half * 2.0 / 1.6).round().max(2.0) as usize;
    for k in 0..n {
        let z = half * (2.0 * (k as f32 + 0.5) / n as f32 - 1.0);
        yard.gloss.of(GLASS).sheet(1, 1, |s, t| {
            let y = from + high * (0.76 - 0.5 * t);
            Vec3::new(fore + 0.04, y, z + 0.5 * (2.0 * s - 1.0))
        });
    }
}

/// A stack with its crown, its foot at `foot`.
fn stack(yard: &mut Yard, foot: Vec3, high: f32, radius: f32) -> Vec3 {
    let mouth = foot + Vec3::Y * high;
    let black = yard.gloss.of(BLACK);
    taper(black, foot, mouth - Vec3::Y * 1.2, radius, radius);
    // The crown flares, and ends in points like feathers.
    let crown = mouth - Vec3::Y * (1.2 + radius * 0.4);
    taper(black, crown, mouth, radius * 1.02, radius * 1.55);
    const FEATHERS: usize = 12;
    for k in 0..FEATHERS {
        let way = |t: f32| {
            let (s, c) = (TAU * (k as f32 + t) / FEATHERS as f32).sin_cos();
            Vec3::new(c, 0.0, s)
        };
        let [a, b, tip] = [
            mouth + way(0.0) * radius * 1.5,
            mouth + way(1.0) * radius * 1.5,
            mouth + way(0.5) * radius * 2.0 + Vec3::Y * 0.9,
        ];
        black.add(&[a, b, tip], &[[0, 1, 2]]);
    }
    let band = foot + Vec3::Y * high * 0.72;
    taper(
        yard.metal.of(GOLD),
        band,
        band + Vec3::Y * 0.35,
        radius * 1.06,
        radius * 1.06,
    );
    mouth
}

/// The Stars and Stripes on a staff.
fn flag(yard: &mut Yard, foot: Vec3, high: f32, long: f32) {
    yard.gloss
        .of(WHITE)
        .prism(foot, foot + Vec3::Y * high, 0.07);
    let tall = long * 0.53;
    let on = |s: f32, t: f32| {
        let wave = 0.12 * long * (s * 5.0).sin() * s;
        foot + Vec3::new(-long * s, high - 0.1 - tall * t, wave)
    };
    for k in 0..13 {
        let paint = if k % 2 == 0 { WHEEL_RED } else { WHITE };
        let from = k as f32 / 13.0;
        yard.gloss
            .of(paint)
            .sheet(1, 4, |s, t| on(s, from + t / 13.0));
    }
    for side in [-0.03, 0.03] {
        yard.gloss
            .of(NAVY)
            .sheet(1, 2, |s, t| on(s * 0.4, t * 7.0 / 13.0) + Vec3::Z * side);
    }
}

/// `word` in letters `high` metres tall on both sides, its middle at `at` with `z` out.
fn name(b: &mut Builder, word: &str, at: Vec3, high: f32) {
    let long = lettering::length(word) * high;
    for side in [-1.0f32, 1.0] {
        for piece in lettering::pieces(word) {
            let corner = |p: Vec2| {
                let along = p.x * high - long / 2.0;
                Vec3::new(at.x + side * along, at.y + p.y * high, side * at.z)
            };
            b.add(&piece.map(corner), &[[0, 1, 2], [0, 2, 3]]);
        }
    }
}

/// A paddle wheel about an axle through the origin.
fn wheel(paint: [u8; 3], radius: f32, width: f32) -> Mesh {
    const ARMS: usize = 14;
    let mut layers = Layers::default();
    let half = width / 2.0;
    let on = |k: f32, r: f32, z: f32| {
        let (s, c) = (TAU * k / ARMS as f32).sin_cos();
        Vec3::new(r * c, r * s, z)
    };
    let red = layers.of(paint);
    for k in 0..ARMS {
        let k = k as f32;
        // The bucket: a board across the wheel's rim, seen from both faces.
        let depth = radius * 0.24;
        let turn = Quat::from_rotation_z(TAU * k / ARMS as f32);
        red.cuboid(
            on(k, radius - depth / 2.0, 0.0),
            Vec3::new(depth, 0.09, width),
            turn,
        );
        for z in frames(half) {
            let wide = 0.02;
            red.sheet(1, 1, |s, t| {
                on(k + (s - 0.5) * wide * 2.0, 0.3 + (radius - 0.35) * t, z)
            });
            for r in [0.62, 0.92] {
                red.sheet(1, 1, |s, t| on(k + s, radius * r - 0.16 * t, z));
            }
        }
    }
    let iron = layers.of(BLACK);
    iron.prism(Vec3::Z * -half, Vec3::Z * half, 0.2);
    for z in frames(half) {
        iron.prism(
            Vec3::Z * (z - 0.12).max(-half),
            Vec3::Z * (z + 0.12).min(half),
            0.45,
        );
    }
    layers.mesh().expect("a wheel has parts")
}

/// Where along its axle a wheel's frames of arms stand: closer together than 4.5 m.
fn frames(half: f32) -> impl Iterator<Item = f32> {
    let n = (2.0 * half / 4.5).ceil().max(1.0) as usize;
    (0..=n).map(move |k| (half - 0.1) * (2.0 * k as f32 / n as f32 - 1.0))
}

/// The boxes over a side-wheeler's wheels, their middles at `at`, from `inner` to `outer` m out:
/// slatted, with a rising sun on each.
fn paddle_boxes(yard: &mut Yard, trim: [u8; 3], at: Vec2, radius: f32, [inner, outer]: [f32; 2]) {
    for side in [-1.0f32, 1.0] {
        let on = |angle: f32, r: f32, z: f32| {
            let (up, x) = angle.sin_cos();
            Vec3::new(at.x + r * x, at.y + r * up, side * z)
        };
        let skin = yard.gloss.of(WHITE);
        skin.sheet(1, 18, |s, t| {
            on(PI * s, radius, inner + (outer - inner) * t)
        });
        skin.sheet(1, 18, |s, t| on(PI * s, radius * t, outer));
        // Down to the guard.
        skin.sheet(1, 1, |s, t| {
            let x = at.x + radius * (2.0 * s - 1.0);
            Vec3::new(x, at.y * (1.0 - t) + 1.4 * t, side * outer)
        });
        let sun = yard.gloss.of(BARN_RED);
        for k in 0..13 {
            let middle = PI * (k as f32 + 0.5) / 13.0;
            sun.sheet(1, 1, |s, t| {
                let r = radius * (0.3 + 0.52 * t);
                on(middle + (s - 0.5) * 0.13, r, outer + 0.04)
            });
        }
        let gilt = yard.metal.of(GOLD);
        gilt.sheet(1, 10, |s, t| on(PI * s, radius * 0.24 * t, outer + 0.05));
        let rim = yard.gloss.of(if trim == WHITE { BOTTLE } else { trim });
        rim.sheet(1, 18, |s, t| {
            on(PI * s, radius * (0.88 + 0.08 * t), outer + 0.04)
        });
    }
}

/// Bales of cotton on the guards, stacked between `from` and `to` along the boat.
fn bales(yard: &mut Yard, deck: &Deck, [from, to]: [f32; 2], y: f32) {
    let cotton = yard.matte.of(COTTON);
    let n = ((to - from) / 1.7) as usize;
    for side in [-1.0, 1.0] {
        for k in 0..n {
            let x = from + 1.7 * (k as f32 + 0.5);
            for tier in 0..=usize::from(k % 5 != 4) {
                let z = side * (deck.half_at(x) - 1.3 - 0.2 * tier as f32);
                let up = y + 0.5 + 1.0 * tier as f32;
                slab(cotton, Vec3::new(x, up, z), Vec3::new(1.5, 0.96, 1.1));
            }
        }
    }
}

/// A landing stage hung over the bow from its boom.
fn landing_stage(yard: &mut Yard, deck: &Deck, y: f32, z: f32) {
    let foot = Vec3::new(deck.fore - deck.bow * 0.95, y, z * 0.7);
    let head = foot + Vec3::Y * 7.5;
    yard.gloss.of(WHITE).prism(foot, head, 0.16);
    let (near, far) = (foot.x + 1.0, deck.fore - 1.4);
    let long = far - near;
    let rise = |x: f32| y + 2.6 + (x - near) * 0.1;
    let middle = Vec3::new((near + far) / 2.0, rise((near + far) / 2.0), z);
    let tilt = Quat::from_rotation_z(0.1);
    yard.matte
        .of(PLANK)
        .cuboid(middle, Vec3::new(long, 0.14, 1.3), tilt);
    let white = yard.gloss.of(WHITE);
    for side in [-0.62, 0.62] {
        white.cuboid(
            middle + Vec3::new(0.0, 0.42, side),
            Vec3::new(long, 0.09, 0.07),
            tilt,
        );
        for k in 0..6 {
            let x = near + long * (k as f32 + 0.5) / 6.0;
            post(white, Vec3::new(x, rise(x), z + side), 0.42, 0.06);
        }
    }
    let boom = Vec3::new(near + long * 0.62, y + 8.4, z);
    white.prism(foot + Vec3::Y * 2.4, boom, 0.13);
    let iron = yard.metal.of(IRON);
    for x in [near + 0.8, far - 0.8] {
        iron.prism(boom, Vec3::new(x, rise(x), z), 0.035);
    }
    iron.prism(head, boom, 0.035);
}

/// The pilothouse, glazed all round, with a dome; returns its top.
fn pilothouse(yard: &mut Yard, foot: Vec3, half: f32) -> f32 {
    let [y, high] = [foot.y, 3.1];
    let walls = House {
        foot: (y, plan(foot.x - half, foot.x + half, half)),
        top: (y + high, plan(foot.x - half, foot.x + half, half)),
    };
    walls.build(&mut yard.gloss, WHITE, [0.36, 0.86], 1.1);
    let eaves = half + 0.45;
    slab(
        yard.gloss.of(WHITE),
        Vec3::new(foot.x, y + high + 0.1, 0.0),
        Vec3::new(2.0 * eaves, 0.2, 2.0 * eaves),
    );
    let dome = yard.gloss.of(BARN_RED);
    dome.sheet(4, 12, |s, t| {
        let (z, x) = (TAU * s).sin_cos();
        let (up, out) = (t * PI / 2.0).sin_cos();
        let r = half * 0.95 * out;
        Vec3::new(foot.x + r * x, y + high + 0.2 + 0.9 * up, r * z)
    });
    let top = y + high + 1.1;
    let gilt = yard.metal.of(GOLD);
    taper(
        gilt,
        Vec3::new(foot.x, top - 0.1, 0.0),
        Vec3::new(foot.x, top + 1.6, 0.0),
        0.16,
        0.02,
    );
    // The boards under its windows are carved and gilded.
    for side in [-1.0f32, 1.0] {
        gilt.sheet(1, 1, |s, t| {
            let x = foot.x + (half - 0.3) * (2.0 * s - 1.0);
            Vec3::new(x, y + 0.75 - 0.3 * t, side * (half + 0.04))
        });
    }
    top + 1.6
}

/// The wide stair from the foredeck up to the cabins, from `foot` aft to `head`.
fn stair(yard: &mut Yard, foot: Vec3, head: Vec3, half: f32) {
    const TREADS: usize = 12;
    let step = (head - foot) / TREADS as f32;
    let tread = yard.matte.of(PLANK);
    for k in 0..TREADS {
        let at = foot + step * k as f32;
        tread.sheet(1, 1, |s, t| {
            at + Vec3::new(step.x * t, step.y, half * (2.0 * s - 1.0))
        });
        tread.sheet(1, 1, |s, t| {
            at + Vec3::new(0.0, step.y * t, half * (2.0 * s - 1.0))
        });
    }
    let white = yard.gloss.of(WHITE);
    for side in [-half, half] {
        let out = Vec3::Z * side;
        white.prism(foot + out + Vec3::Y, head + out + Vec3::Y, 0.07);
        for k in 0..=4 {
            post(white, foot.lerp(head, k as f32 / 4.0) + out, 1.0, 0.09);
        }
    }
}

/// A steam organ on the roof: a row of copper whistles.
fn calliope(yard: &mut Yard, at: Vec3) {
    slab(
        yard.gloss.of(BARN_RED),
        at + Vec3::Y * 0.5,
        Vec3::new(1.0, 1.0, 3.6),
    );
    for k in 0..12 {
        let z = (k as f32 - 5.5) * 0.28;
        let high = 0.7 + 0.08 * (5.5 - (k as f32 - 5.5).abs());
        let foot = at + Vec3::new(0.0, 1.0, z);
        post(yard.metal.of(COPPER), foot, high, 0.15);
    }
}

/// A boat's hull from `aft` to `fore`, `half` wide each way at its deck, whose lowest edge is `side_m`
/// over the water.
fn hull_lines([aft, fore, half]: [f32; 3], draft_m: f32, side_m: f32, bow: f32) -> Builder {
    let lines = Lines {
        half_length_m: (fore - aft) / 2.0,
        half_beam_m: half,
        draft_m,
        side_m,
        rise_m: [0.0; 2],
        rise_power: 2.0,
        rocker_m: [draft_m * 0.7, draft_m * 0.55],
        fullness: bow,
        floor: 0.86,
        lopsided_m: 0.0,
        square: [0.86, 0.0],
    };
    let mut plain = Builder::default();
    lines.skin(&mut plain);
    let mut placed = Builder::default();
    placed.append_shifted(&plain, Vec3::X * (aft + fore) / 2.0);
    placed
}

/// Where a packet's parts are (m).
struct Packet {
    look: &'static Look,
    half: Vec2,
    draft_m: f32,
    /// Where the hull ends, ahead of a stern wheel.
    aft: f32,
    /// The main deck, the cabin deck, and the roof over that.
    y: f32,
    boiler: f32,
    roof_m: f32,
    main: Deck,
    first: Deck,
    /// Half the breadth of the engine room and of the saloon over it.
    house: f32,
    saloon: f32,
    texas: [f32; 3],
    /// Where along the boat its wheel boxes are, and half how long.
    boxes: [f32; 2],
}

impl Packet {
    fn new(hull: &Hull, look: &'static Look) -> Self {
        let half = Vec2::new(hull.length_m as f32, hull.beam_m as f32) / 2.0;
        let (stern, radius) = (look.wheels == Wheels::Stern, look.wheel_radius_m);
        let aft = if stern { 2.0 * radius + 0.4 } else { 0.0 } - half.x;
        let boiler = look.deck_m + look.high_m[0];
        let first = Deck {
            aft: aft + 0.2,
            fore: half.x * 0.6,
            half: half.y - if stern { 0.25 } else { 0.7 },
            bow: half.x * 0.16,
        };
        let saloon = first.half * if stern { 0.72 } else { 0.55 };
        Self {
            look,
            half,
            draft_m: hull.draft_m as f32,
            aft,
            y: look.deck_m,
            boiler,
            roof_m: boiler + look.high_m[1],
            main: Deck {
                aft,
                fore: half.x,
                half: half.y,
                bow: half.x * 0.5,
            },
            first,
            house: half.y * if stern { 0.7 } else { 0.5 },
            saloon,
            texas: [-half.x * 0.36, half.x * 0.26, saloon * 0.62],
            boxes: if stern {
                [0.0, -1.0]
            } else {
                [-half.x * 0.12, radius + 1.0]
            },
        }
    }

    fn stern(&self) -> bool {
        self.look.wheels == Wheels::Stern
    }

    /// The hull, and on its deck the engine room, the boilers ahead of it, and the stair between
    /// their doors. Returns the hull alone.
    fn hull(&self, yard: &mut Yard) -> Builder {
        let Self { half, y, house, .. } = *self;
        let slim = if self.stern() { 0.9 } else { 0.68 };
        let reach = [self.aft + 0.3, half.x - 0.7, half.y * slim];
        let below = hull_lines(reach, self.draft_m, y - 0.3, 4.0);
        yard.gloss.of(WHITE).append_shifted(&below, Vec3::ZERO);
        self.main.build(yard, [self.look.trim, PLANK], y, 0.35);
        let furnace = half.x * 0.28;
        let engines = [self.aft + 0.6, furnace - 7.0, house];
        cabin(yard, engines, [y, self.boiler], 2.9);
        for k in 0..4 {
            let z = (k as f32 - 1.5) * house * 0.42;
            let end = |x: f32| Vec3::new(furnace + x, y + 1.5, z);
            taper(yard.metal.of(BLACK), end(-6.8), end(1.5), 0.6, 0.6);
        }
        slab(
            yard.matte.of([120, 66, 50]),
            Vec3::new(furnace - 2.6, y + 0.5, 0.0),
            Vec3::new(8.0, 1.0, house * 1.75),
        );
        let first = &self.first;
        let top = Vec3::new(first.fore - 0.6, self.boiler, 0.0);
        let foot = Vec3::new(first.fore + self.look.high_m[0] * 1.15, y, 0.0);
        stair(yard, foot, top, 1.5);
        below
    }

    /// The galleries, the saloon, and the texas with the pilothouse on it. Returns its top.
    fn cabins(&self, yard: &mut Yard) -> f32 {
        let Self {
            boiler,
            roof_m,
            first,
            texas,
            ..
        } = *self;
        let trim = self.look.trim;
        let under = Gallery {
            from: self.y,
            to: boiler - 0.22,
            apart: 3.4,
            rail: false,
            gap: self.boxes,
        };
        under.build(yard.gloss.of(WHITE), &first);
        first.build(yard, [trim, PLANK], boiler, 0.24);
        let saloon = [self.aft + 3.0, first.fore - 5.0, self.saloon];
        cabin(yard, saloon, [boiler, roof_m], 2.3);
        let over = Gallery {
            from: boiler,
            to: roof_m - 0.22,
            rail: true,
            ..under
        };
        over.build(yard.gloss.of(WHITE), &first);
        let roof = Deck {
            fore: first.fore - 0.4,
            ..first
        };
        roof.build(yard, [trim, TAR], roof_m, 0.24);
        if self.look.name.is_some() {
            // Its passengers have the roof too.
            let rail = Gallery {
                from: roof_m,
                to: roof_m + 1.02,
                apart: 2.4,
                rail: true,
                gap: [0.0, -1.0],
            };
            rail.build(yard.gloss.of(WHITE), &roof);
        }
        let texas_m = roof_m + self.look.high_m[2];
        cabin(yard, texas, [roof_m, texas_m], 2.2);
        let lid = Deck {
            aft: texas[0] - 0.8,
            fore: texas[1] + 1.4,
            half: texas[2] + 0.9,
            bow: 2.6,
        };
        lid.build(yard, [trim, TAR], texas_m, 0.2);
        pilothouse(yard, Vec3::new(texas[1] - 3.4, texas_m, 0.0), 2.0)
    }

    /// The stacks, stayed to each other, a gilded ornament between them. Returns their mouths.
    fn stacks(&self, yard: &mut Yard) -> [Vec3; 2] {
        let [thick, high] = self.look.stack_m;
        let apart = self.saloon * 0.86;
        let x = self.half.x * self.look.stack_at;
        let mouths = [-apart, apart].map(|z| {
            let foot = Vec3::new(x, self.boiler, z);
            stack(yard, foot, high + self.look.high_m[1], thick)
        });
        let brace = Vec3::new(x, mouths[0].y - 4.0, 0.0);
        let out = Vec3::Z * apart;
        let iron = yard.metal.of(IRON);
        iron.prism(brace - out, brace + out, 0.09);
        for side in [-1.0, 1.0] {
            let low = brace - Vec3::Y * 2.2;
            iron.prism(brace + out * side, low - out * side, 0.05);
        }
        let (foot, tip) = (brace - Vec3::Y * 0.6, brace + Vec3::Y * 0.8);
        taper(yard.metal.of(GOLD), foot, tip, 0.5, 0.06);
        mouths
    }

    /// The jackstaff, the stages, and what else is aboard.
    fn gear(&self, yard: &mut Yard) {
        let Self { half, y, first, .. } = *self;
        let jack = Vec3::new(half.x - 1.0, y, 0.0);
        let white = yard.gloss.of(WHITE);
        white.prism(jack, jack + Vec3::Y * 11.0, 0.09);
        slab(yard.metal.of(GOLD), jack + Vec3::Y * 11.1, Vec3::splat(0.4));
        for side in [-1.0, 1.0].iter().take(self.look.stages) {
            landing_stage(yard, &self.main, y, side * half.y * 0.3);
        }
        let staff = Vec3::new(first.aft + 4.0, self.roof_m, 0.0);
        flag(yard, staff, 6.0, 3.4);
        if self.look.cargo {
            let rows = if self.stern() {
                [first.fore - 1.0, half.x * 0.8]
            } else {
                [self.boxes[0] + self.boxes[1] + 0.6, half.x * 0.78]
            };
            bales(yard, &self.main, rows, y);
        }
        if self.look.calliope {
            let at = Vec3::new(self.texas[0] - 5.0, self.roof_m, 0.0);
            calliope(yard, at);
        }
        if let Some(word) = self.look.name {
            let at = Vec3::new(-half.x * 0.1, self.boiler + 0.12, first.half + 0.06);
            let tall = 1.25;
            let long = lettering::length(word) * tall + 1.2;
            for side in [-1.0f32, 1.0] {
                slab(
                    yard.gloss.of(WHITE),
                    Vec3::new(at.x, at.y + tall / 2.0, side * (first.half - 0.02)),
                    Vec3::new(long, tall + 0.3, 0.1),
                );
            }
            name(yard.gloss.of(BARN_RED), word, at, tall);
        }
    }

    /// The timbers that carry a stern wheel, their arms outside it, and the wheel.
    fn stern_wheel(&self, yard: &mut Yard) -> Wheel {
        let radius = self.look.wheel_radius_m;
        let axle = Vec3::new(radius - self.half.x, radius * 0.74, 0.0);
        let out = self.half.y * 0.86;
        for side in [-1.0f32, 1.0] {
            let long = self.aft + 1.5 - (axle.x - 0.6);
            slab(
                yard.gloss.of(WHITE),
                Vec3::new(axle.x - 0.6 + long / 2.0, axle.y, side * out),
                Vec3::new(long, 0.8, 0.45),
            );
            // An iron chain over the deck keeps the stern from sinking under it.
            let chain = yard.metal.of(IRON);
            let peak = Vec3::new(self.aft + 5.0, self.roof_m + 1.6, side * out);
            chain.prism(axle.with_z(side * out) + Vec3::Y * 0.4, peak, 0.07);
            let foot = Vec3::new(self.aft + 17.0, self.boiler, side * out);
            chain.prism(peak, foot, 0.07);
        }
        Wheel {
            mesh: wheel(self.look.wheel, radius, 2.0 * out - 0.7),
            axles: vec![axle],
        }
    }

    /// The boxes at its sides, and the wheels in them.
    fn side_wheels(&self, yard: &mut Yard) -> Wheel {
        let radius = self.look.wheel_radius_m;
        let (inner, outer) = (self.house + 0.15, self.half.y - 0.1);
        let middle = Vec2::new(self.boxes[0], radius * 0.62);
        paddle_boxes(yard, self.look.trim, middle, radius + 0.5, [inner, outer]);
        let axle = |side: f32| middle.extend(side * (inner + outer) / 2.0);
        Wheel {
            mesh: wheel(self.look.wheel, radius, outer - inner - 0.5),
            axles: vec![axle(-1.0), axle(1.0)],
        }
    }

    fn craft(&self) -> Craft {
        let mut yard = Yard::default();
        let below = self.hull(&mut yard);
        let finial_m = self.cabins(&mut yard);
        let mouths = self.stacks(&mut yard);
        self.gear(&mut yard);
        let wheels = if self.stern() {
            self.stern_wheel(&mut yard)
        } else {
            self.side_wheels(&mut yard)
        };
        let tops = [self.roof_m, finial_m.max(mouths[0].y), mouths[0].x];
        yard.launched(&below, tops, mouths, wheels)
    }
}

/// How long the towboat is, with its wheel.
const TOWBOAT_M: f32 = 27.0;

/// A theatre on a barge, and the small stern-wheeler that pushes it.
fn showboat(hull: &Hull) -> Craft {
    let mut yard = Yard::default();
    let half = Vec2::new(hull.length_m as f32, hull.beam_m as f32) / 2.0;
    let draft = hull.draft_m as f32;
    let parted = -half.x + TOWBOAT_M;

    // The barge, square at both ends, and two floors of galleries round the hall.
    let y = 1.3;
    let barge = [parted + 0.4, half.x, half.y];
    let deck = Deck {
        aft: barge[0],
        fore: barge[1],
        half: half.y,
        bow: 3.0,
    };
    let mut below = hull_lines(
        [barge[0] + 0.2, barge[1] - 0.5, half.y - 0.5],
        draft,
        y - 0.3,
        9.0,
    );
    yard.gloss.of(BARN_RED).append_shifted(&below, Vec3::ZERO);
    deck.build(&mut yard, [WHITE, PLANK], y, 0.4);
    let hall = [barge[0] + 1.6, barge[1] - 6.0, half.y - 1.9];
    let [upper, eaves] = [y + 3.5, y + 7.2];
    cabin(&mut yard, hall, [y, upper], 2.4);
    cabin(&mut yard, hall, [upper, eaves], 2.4);
    let balcony = Deck {
        aft: barge[0] + 0.3,
        fore: barge[1] - 2.6,
        half: half.y - 0.2,
        bow: 2.0,
    };
    let mut storey = Gallery {
        from: y,
        to: upper - 0.2,
        apart: 3.4,
        rail: false,
        gap: [0.0, -1.0],
    };
    storey.build(yard.gloss.of(WHITE), &balcony);
    balcony.build(&mut yard, [BARN_RED, PLANK], upper, 0.22);
    storey = Gallery {
        from: upper,
        to: eaves - 0.2,
        rail: true,
        ..storey
    };
    storey.build(yard.gloss.of(WHITE), &balcony);
    balcony.build(&mut yard, [BARN_RED, TAR], eaves, 0.24);
    theatre_roof(&mut yard, hall, eaves);
    // A stair to the balcony, and the ticket window.
    let landing = Vec3::new(balcony.fore - 0.4, upper, 0.0);
    stair(&mut yard, Vec3::new(barge[1] - 0.6, y, 0.0), landing, 1.2);
    let ticket = Vec3::new(barge[1] - 4.8, y + 1.2, half.y * 0.5);
    slab(yard.gloss.of(WHEEL_RED), ticket, Vec3::new(1.4, 2.4, 1.4));

    let (tow, tops, mouths, wheels) = towboat(&mut yard, half, draft);
    below.append_shifted(&tow, Vec3::ZERO);
    yard.launched(&below, [eaves, tops, mouths[0].x], mouths, wheels)
}

/// The roof of the theatre's hall stands up in the middle, its name along both sides.
fn theatre_roof(yard: &mut Yard, hall: [f32; 3], eaves: f32) {
    let loft = House {
        foot: (eaves, plan(hall[0] + 1.0, hall[1] - 1.0, hall[2] * 0.66)),
        top: (
            eaves + 2.3,
            plan(hall[0] + 1.0, hall[1] - 1.0, hall[2] * 0.66),
        ),
    };
    loft.walls(yard.gloss.of(WHITE), [0.0, 0.99], 0.0);
    let ridge = eaves + 3.7;
    let shingle = yard.matte.of([104, 60, 52]);
    let (a, b, wide) = (hall[0] + 0.6, hall[1] - 0.6, hall[2] * 0.66 + 0.5);
    for side in [-1.0, 1.0] {
        shingle.sheet(1, 1, |s, t| {
            let x = a + (b - a) * s;
            Vec3::new(x, ridge + (eaves + 2.25 - ridge) * t, side * wide * t)
        });
    }
    for x in [a + 0.4, b - 0.4] {
        yard.gloss.of(WHITE).add(
            &[
                Vec3::new(x, eaves + 2.2, -wide + 0.4),
                Vec3::new(x, eaves + 2.2, wide - 0.4),
                Vec3::new(x, ridge - 0.05, 0.0),
            ],
            &[[0, 1, 2]],
        );
    }
    let middle = (hall[0] + hall[1]) / 2.0;
    let at = Vec3::new(middle, eaves + 0.55, hall[2] * 0.66 + 0.05);
    name(yard.gloss.of(BARN_RED), "FLOATING THEATRE", at, 1.4);
    // Pennants along the ridge.
    for k in 0..6 {
        let x = a + 1.5 + (b - a - 3.0) * k as f32 / 5.0;
        let foot = Vec3::new(x, ridge, 0.0);
        yard.gloss.of(WHITE).prism(foot, foot + Vec3::Y * 4.2, 0.06);
        let paint = [WHEEL_RED, NAVY, GOLD][k % 3];
        let tip = foot + Vec3::new(-2.4, 3.6, 0.3);
        let head = [foot + Vec3::Y * 4.1, foot + Vec3::Y * 3.1, tip];
        yard.gloss.of(paint).add(&head, &[[0, 1, 2]]);
    }
}

/// The towboat, its knees against the barge: its hull, its top (m), its stacks' mouths and its
/// wheel.
fn towboat(yard: &mut Yard, half: Vec2, draft_m: f32) -> (Builder, f32, [Vec3; 2], Wheel) {
    let parted = TOWBOAT_M - half.x;
    let radius = 2.0;
    let aft = 2.0 * radius + 0.3 - half.x;
    let side = half.y * 0.55;
    let push = Deck {
        aft,
        fore: parted,
        half: side,
        bow: 2.2,
    };
    let low = 1.0;
    let tow = hull_lines(
        [aft + 0.2, parted - 0.3, side - 0.3],
        draft_m * 0.8,
        low - 0.25,
        7.0,
    );
    yard.gloss.of(WHITE).append_shifted(&tow, Vec3::ZERO);
    push.build(yard, [WHITE, PLANK], low, 0.3);
    let [first, roof] = [low + 2.8, low + 5.4];
    let engine = [aft + 0.5, parted - 6.0, side * 0.76];
    cabin(yard, engine, [low, first], 2.2);
    let upper_deck = Deck {
        fore: parted - 2.0,
        half: side - 0.2,
        ..push
    };
    let posts = Gallery {
        from: low,
        to: first - 0.16,
        apart: 3.0,
        rail: false,
        gap: [0.0, -1.0],
    };
    posts.build(yard.gloss.of(WHITE), &upper_deck);
    upper_deck.build(yard, [WHITE, TAR], first, 0.2);
    let bunks = [aft + 2.0, parted - 8.0, side * 0.6];
    cabin(yard, bunks, [first, roof], 2.2);
    let lid = Deck {
        aft: bunks[0] - 0.4,
        fore: bunks[1] + 0.8,
        half: bunks[2] + 0.4,
        bow: 1.2,
    };
    lid.build(yard, [WHITE, TAR], roof, 0.16);
    // The pilot looks out over the theatre's roof.
    let stand = Vec3::new(bunks[1] - 2.4, roof, 0.0);
    slab(
        yard.gloss.of(WHITE),
        stand + Vec3::Y * 1.4,
        Vec3::new(3.6, 2.8, 3.6),
    );
    let finial_m = pilothouse(yard, stand + Vec3::Y * 2.8, 1.7);
    let mouths = [-1.0, 1.0].map(|z| {
        let foot = Vec3::new(parted - 5.4, first - 0.1, z * side * 0.52);
        stack(yard, foot, 13.0, 0.42)
    });
    let axle = Vec3::new(radius - half.x, radius * 0.72, 0.0);
    for z in [-1.0f32, 1.0] {
        let long = aft + 1.2 - (axle.x - 0.5);
        slab(
            yard.gloss.of(WHITE),
            Vec3::new(axle.x - 0.5 + long / 2.0, axle.y, z * side * 0.88),
            Vec3::new(long, 0.5, 0.3),
        );
    }
    let wheels = Wheel {
        mesh: wheel(MAROON, radius, 2.0 * side * 0.88 - 0.5),
        axles: vec![axle],
    };
    (tow, finial_m.max(mouths[0].y), mouths, wheels)
}

/// The steamboat of `type_id` with this hull; `None` for another type.
pub fn craft(type_id: &str, hull: &Hull) -> Option<Craft> {
    Some(match kind(type_id)? {
        Kind::Packet(look) => Packet::new(hull, look).craft(),
        Kind::Showboat => showboat(hull),
    })
}

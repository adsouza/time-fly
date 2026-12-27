//! The yachts, sailboats and motor boats of a marina, moored along the present-day pier survey's
//! docks inside settlement tiles.
//!
//! [`timefly_core::settlement::marinas`] says where boats lie along a dock; here each berth is held
//! against the drawn water, the mapped marinas' outlines and what else stands there
//! ([`Moorings`]), and the boats are modelled ([`model`]), one mesh per colour for a survey chunk's
//! boats together: a marina holds hundreds. They lie still, with their sails stowed.

use std::collections::HashMap;
use std::sync::Arc;

use timefly_core::flight::obstacles::Obstacle;
use timefly_core::geo::{geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo};
use timefly_core::maritime::drawn::DrawnWater;
use timefly_core::maritime::harbours::drawn_water_depth;
use timefly_core::settlement::marinas::{self, Berth, Craft, unit};
use timefly_core::terrain::blended_water;
use timefly_geom::Builder;

use crate::prelude::*;
use crate::survey::{CHUNK_M, Inputs, Survey};
use crate::tiles::{SettlementSource, SettlementTileKey};

/// Boats are drawn in full within this distance (m) of a chunk's middle, and plainly out to the
/// survey's own range.
pub const FULL_M: f32 = 650.0;
/// Chunks whose boats are built per frame.
pub const BUILT_PER_FRAME: usize = 2;

/// Dock sides worked through per step.
const SIDES_PER_STEP: usize = 6;
/// Water under a boat's middle (m), at least. The drawn bed is coarse, so this is less than a
/// yacht's draught.
const LEAST_DEPTH_M: f64 = 0.5;
/// How far outside its tile a boat can lie and still be in the way of one within (m).
const SEAM_M: f64 = 40.0;

pub type Colour = [u8; 3];

const WHITE: Colour = [236, 237, 234];
const CREAM: Colour = [214, 208, 192];
const NAVY: Colour = [34, 50, 84];
const GREEN: Colour = [36, 74, 62];
const RED: Colour = [132, 38, 36];
const GREY: Colour = [142, 150, 156];
const BLUE: Colour = [38, 78, 138];
const TAN: Colour = [176, 156, 122];
const TEAK: Colour = [150, 112, 74];
const ALUMINIUM: Colour = [190, 194, 198];
const GLASS: Colour = [40, 50, 58];

/// A boat moored in region-local metres, on the still water at `at.y`.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Moored {
    pub at: Vec3,
    /// The bow's bearing about the vertical, from `+x`.
    pub yaw: f32,
    pub length_m: f32,
    pub beam_m: f32,
    pub craft: Craft,
    pub seed: u32,
}

/// A tile's berths being worked out, a few dock sides a step.
#[derive(Clone, Default)]
pub struct Moorings {
    outlines: Option<Vec<Vec<DVec2>>>,
    next: usize,
    found: Vec<Berth>,
    done: bool,
}

impl Moorings {
    /// One step of mooring the boats of tile `key` along the docks in `inputs`, once all else in
    /// the tile stands; `true` when they lie in `survey`.
    pub fn step(
        &mut self,
        source: &SettlementSource,
        key: SettlementTileKey,
        inputs: &Inputs,
        survey: &mut Survey,
    ) -> bool {
        let basin = &inputs.docks;
        if self.done || basin.sides() == 0 {
            return true;
        }
        let outlines = self
            .outlines
            .get_or_insert_with(|| outlines_near(source, key));
        let rect = key.rect();
        let lo = DVec2::from(rect.min_m);
        let hi = lo + rect.size_m;
        let end = (self.next + SIDES_PER_STEP).min(basin.sides());
        for side in self.next..end {
            let berths = basin.berths(side).into_iter().filter(|b| {
                b.at.cmpge(lo - SEAM_M).all()
                    && b.at.cmple(hi + SEAM_M).all()
                    && in_marina(source, outlines.iter().chain(&inputs.marinas), b)
                    && afloat(source, survey, b)
            });
            self.found.extend(berths);
        }
        self.next = end;
        if end < basin.sides() {
            return false;
        }
        self.done = true;
        for berth in marinas::settle(&std::mem::take(&mut self.found)) {
            let owned = berth.at.cmpge(lo).all() && berth.at.cmplt(hi).all();
            if owned && !berth.empty() {
                moor(source, survey, &berth);
            }
        }
        true
    }
}

/// The mapped marinas' outlines round a tile, in region-local metres.
fn outlines_near(source: &SettlementSource, key: SettlementTileKey) -> Vec<Vec<DVec2>> {
    let basis = source.grid.spec.frame().basis();
    let rect = key.rect();
    let centre = DVec2::from(rect.min_m) + rect.size_m / 2.0;
    let (lat, lon) = geo_to_latlon(render_to_geo(basis.local_to_dir(centre.x, centre.y)));
    marinas::outlines_near(lat, lon, (rect.size_m / 2.0 + SEAM_M) / 110_000.0)
        .filter_map(|ring| {
            ring.iter()
                .map(|&[lon, lat]| basis.dir_to_local(geo_to_render(latlon_to_geo(lat, lon))))
                .map(|p| p.map(DVec2::from))
                .collect()
        })
        .collect()
}

/// Whether a berth is a marina's: a mapped one's, or on a comb of finger piers. In a city of
/// canals such combs are the stages of water buses and gondolas.
fn in_marina<'a>(
    source: &SettlementSource,
    mut outlines: impl Iterator<Item = &'a Vec<DVec2>>,
    berth: &Berth,
) -> bool {
    outlines.any(|ring| marinas::inside(ring, berth.at))
        || berth.comb && !crate::survey::in_canal_city(source, berth.at)
}

/// Whether a boat at `berth` floats clear of docks, buildings and land.
fn afloat(source: &SettlementSource, survey: &Survey, berth: &Berth) -> bool {
    let bow = DVec2::from_angle(-berth.yaw) * (berth.length_m / 2.0);
    let wet = |p: DVec2, least_m: f64| match drawn_water_depth(&source.grid, p) {
        (DrawnWater::Dry, _) => false,
        (_, depth_m) => depth_m >= least_m,
    };
    wet(berth.at, LEAST_DEPTH_M)
        && wet(berth.at + bow, 0.1)
        && wet(berth.at - bow, 0.1)
        && !survey.ground.overlaps(&berth.rect(0.1))
        && !source.works.reserved(berth.at.x, berth.at.y)
}

/// Lays a boat in its survey chunk and keeps larger ships' moorings off it.
fn moor(source: &SettlementSource, survey: &mut Survey, berth: &Berth) {
    let level = blended_water(&source.grid, berth.at.x, berth.at.y).level_m;
    let [a, b, c, d] = berth.rect(1.0).corners().map(DVec2::from);
    let decks = Arc::make_mut(&mut survey.decks);
    decks.insert([a, b, c]);
    decks.insert([a, c, d]);
    let cell = (berth.at / CHUNK_M).floor().as_ivec2();
    Arc::make_mut(&mut survey.chunks)
        .entry((cell.x, cell.y))
        .or_default()
        .boats
        .push(Moored {
            at: Vec3::new(berth.at.x as f32, level, berth.at.y as f32),
            yaw: berth.yaw as f32,
            length_m: berth.length_m as f32,
            beam_m: berth.beam_m as f32,
            craft: berth.craft,
            seed: berth.seed,
        });
}

type Parts = HashMap<Colour, Builder>;

/// The boats' meshes about `centre` (region-local), one per colour; plainer without `full`.
pub fn model(boats: &[Moored], centre: DVec2, full: bool) -> Parts {
    let mut parts = Parts::new();
    for boat in boats {
        let mut own = Parts::new();
        let paint = Paint::of(boat.seed);
        let size = Vec2::new(boat.length_m, boat.beam_m);
        match boat.craft {
            Craft::Sloop => sloop(&mut own, size, &paint, full),
            Craft::Cruiser => cruiser(&mut own, size, &paint, full),
            Craft::Runabout => runabout(&mut own, size, &paint, full),
        }
        let turn = Quat::from_rotation_y(boat.yaw);
        let at = Vec3::new(
            (f64::from(boat.at.x) - centre.x) as f32,
            boat.at.y,
            (f64::from(boat.at.z) - centre.y) as f32,
        );
        for (colour, builder) in own {
            let shared = parts.entry(colour).or_default();
            shared.append_with(&builder, |p| at + turn * p);
        }
    }
    parts
}

/// What the fly bumps into: each boat's hull and cabin as a box, and a sloop's mast.
pub fn obstacles(boats: &[Moored]) -> Vec<Obstacle> {
    let mut out = Vec::with_capacity(boats.len() * 2);
    for boat in boats {
        let (l, b) = (boat.length_m, boat.beam_m);
        let turn = Quat::from_rotation_y(boat.yaw);
        let mut solid = |centre: Vec3, half_m: Vec3| {
            out.push(Obstacle::OrientedBox {
                centre_m: (boat.at + turn * centre).as_dvec3(),
                half_m,
                yaw: boat.yaw,
            });
        };
        let deck = freeboard(boat.craft, l)[0];
        solid(
            Vec3::new(-0.06 * l, deck / 2.0, 0.0),
            Vec3::new(0.42 * l, deck / 2.0, 0.46 * b),
        );
        match boat.craft {
            Craft::Sloop => {
                let top = mast_m(l);
                solid(
                    Vec3::new(MAST_AT * l, deck + top / 2.0, 0.0),
                    Vec3::new(0.12, top / 2.0, 0.12),
                );
                solid(
                    Vec3::new(0.06 * l, deck + 0.3, 0.0),
                    Vec3::new(0.16 * l, 0.3, 0.27 * b),
                );
            }
            Craft::Cruiser => solid(
                Vec3::new(0.0, deck + 0.7, 0.0),
                Vec3::new(0.18 * l, 0.7, 0.36 * b),
            ),
            Craft::Runabout => {}
        }
    }
    out
}

/// A boat's colours.
struct Paint {
    hull: Colour,
    deck: Colour,
    canvas: Colour,
    seed: u32,
}

impl Paint {
    fn of(seed: u32) -> Self {
        let of = |roll: f32, shares: &[(f32, Colour)]| {
            let hit = shares.iter().find(|(share, _)| roll < *share);
            hit.map_or(WHITE, |&(_, colour)| colour)
        };
        Self {
            hull: of(
                unit(seed, 20),
                &[
                    (0.72, WHITE),
                    (0.84, NAVY),
                    (0.88, GREEN),
                    (0.92, RED),
                    (0.96, GREY),
                    (1.0, CREAM),
                ],
            ),
            deck: if unit(seed, 21) < 0.65 { CREAM } else { WHITE },
            canvas: of(
                unit(seed, 22),
                &[
                    (0.42, BLUE),
                    (0.58, NAVY),
                    (0.72, TAN),
                    (0.82, GREEN),
                    (0.92, GREY),
                    (1.0, RED),
                ],
            ),
            seed,
        }
    }
}

/// Where a sloop's mast stands, as a share of its length forward of its middle.
const MAST_AT: f32 = 0.08;

/// A mast's height over the deck (m).
fn mast_m(length_m: f32) -> f32 {
    1.3 * length_m
}

/// The deck's height over the water at the stern and at the bow (m).
fn freeboard(craft: Craft, length_m: f32) -> [f32; 2] {
    let scale = (length_m / 10.0).sqrt();
    match craft {
        Craft::Sloop => [0.95, 1.25],
        Craft::Cruiser => [1.1, 1.6],
        Craft::Runabout => [0.75, 0.95],
    }
    .map(|m| m * scale)
}

/// A hull from its stations, each `[along, half its width]` as shares of the length and beam,
/// stern first, and the deck over it.
fn hull(parts: &mut Parts, size: Vec2, [stern, bow]: [f32; 2], stations: &[[f32; 2]], p: &Paint) {
    const UNDER_M: f32 = 0.5;
    let top = |[x, w]: [f32; 2], side: f32| {
        let rise = (bow - stern) * (x + 0.5) * (x + 0.5);
        Vec3::new(x * size.x, stern + rise, side * w * size.y)
    };
    let foot = |[x, w]: [f32; 2], side: f32| {
        Vec3::new(x * size.x * 0.92, -UNDER_M, side * w * size.y * 0.78)
    };
    let sides = parts.entry(p.hull).or_default();
    for pair in stations.windows(2) {
        let [a, b] = [pair[0], pair[1]];
        quad(sides, [foot(a, 1.), foot(b, 1.), top(b, 1.), top(a, 1.)]);
        quad(
            sides,
            [foot(b, -1.), foot(a, -1.), top(a, -1.), top(b, -1.)],
        );
    }
    let end = stations[0];
    quad(
        sides,
        [foot(end, -1.), foot(end, 1.), top(end, 1.), top(end, -1.)],
    );
    let deck = parts.entry(p.deck).or_default();
    for pair in stations.windows(2) {
        let [a, b] = [pair[0], pair[1]];
        quad(deck, [top(a, 1.), top(b, 1.), top(b, -1.), top(a, -1.)]);
    }
}

/// A quad seen counter-clockwise from outside.
fn quad(b: &mut Builder, corners: [Vec3; 4]) {
    b.add(&corners, &[[0, 1, 2], [0, 2, 3]]);
}

/// A cabin: a box from `aft` to `fore` along the boat, `half` its width, on `foot` and `tall`,
/// its front leaning back by `rake` at the top.
#[derive(Clone, Copy)]
struct House {
    aft: f32,
    fore: f32,
    half: f32,
    foot: f32,
    tall: f32,
    rake: f32,
}

impl House {
    /// The part of it between two shares of its height, `grow` metres proud all round.
    fn slice(&self, b: &mut Builder, [low, high]: [f32; 2], grow: f32) {
        let ring = |t: f32| {
            let y = self.foot + self.tall * t;
            let (x0, x1) = (self.aft - grow, self.fore - self.rake * t + grow);
            let z = self.half * (1.0 - 0.08 * t) + grow;
            [
                Vec3::new(x0, y, z),
                Vec3::new(x1, y, z),
                Vec3::new(x1, y, -z),
                Vec3::new(x0, y, -z),
            ]
        };
        let (lo, hi) = (ring(low), ring(high));
        for i in 0..4 {
            let j = (i + 1) % 4;
            quad(b, [lo[i], lo[j], hi[j], hi[i]]);
        }
        quad(b, hi);
    }

    fn draw(&self, parts: &mut Parts, wall: Colour, windows: [f32; 2]) {
        self.slice(parts.entry(wall).or_default(), [0.0, 1.0], 0.0);
        self.slice(parts.entry(GLASS).or_default(), windows, 0.02);
    }
}

/// A square post between two points, `width` across.
fn post(b: &mut Builder, from: Vec3, to: Vec3, width: f32) {
    let turn = Quat::from_rotation_arc(Vec3::Y, (to - from).normalize());
    let size = Vec3::new(width, from.distance(to), width);
    b.cuboid((from + to) / 2.0, size, turn);
}

fn sloop(parts: &mut Parts, size: Vec2, p: &Paint, full: bool) {
    let (l, b) = (size.x, size.y);
    let free = freeboard(Craft::Sloop, l);
    let fine = [
        [-0.5, 0.36],
        [-0.2, 0.49],
        [0.1, 0.46],
        [0.33, 0.27],
        [0.5, 0.01],
    ];
    let plain = [[-0.5, 0.36], [0.05, 0.49], [0.5, 0.01]];
    hull(parts, size, free, if full { &fine } else { &plain }, p);
    let cabin = House {
        aft: -0.12 * l,
        fore: 0.24 * l,
        half: 0.27 * b,
        foot: free[0],
        tall: 0.55,
        rake: 0.08 * l,
    };
    let deck = free[0];
    let mast = Vec3::new(MAST_AT * l, deck, 0.0);
    let top = mast + Vec3::Y * mast_m(l);
    let boom = [mast + Vec3::Y * 1.6, Vec3::new(-0.32 * l, deck + 1.55, 0.0)];
    if !full {
        cabin.slice(parts.entry(WHITE).or_default(), [0.0, 1.0], 0.0);
        post(parts.entry(ALUMINIUM).or_default(), mast, top, 0.24);
        post(parts.entry(p.canvas).or_default(), boom[0], boom[1], 0.4);
        return;
    }
    cabin.draw(parts, WHITE, [0.4, 0.8]);
    let cockpit = House {
        aft: -0.44 * l,
        fore: -0.13 * l,
        half: 0.24 * b,
        foot: deck,
        tall: 0.05,
        rake: 0.0,
    };
    cockpit.slice(parts.entry(TEAK).or_default(), [0.0, 1.0], 0.0);
    let spars = parts.entry(ALUMINIUM).or_default();
    spars.prism(mast, top, 0.085);
    let spreader = mast + Vec3::Y * (0.55 * mast_m(l));
    spars.cuboid(spreader, Vec3::new(0.06, 0.05, 0.56 * b), Quat::IDENTITY);
    spars.prism(boom[0] - Vec3::Y * 0.14, boom[1] - Vec3::Y * 0.14, 0.06);
    let canvas = parts.entry(p.canvas).or_default();
    canvas.prism(boom[0], boom[1], 0.17);
    if unit(p.seed, 23) < 0.6 {
        // The spray hood over the companionway.
        let hood = House {
            aft: -0.15 * l,
            fore: -0.02 * l,
            half: 0.26 * b,
            foot: deck + 0.5,
            tall: 0.6,
            rake: 0.07 * l,
        };
        hood.slice(canvas, [0.0, 1.0], 0.0);
    }
    // The jib, furled round its stay.
    let stay = [Vec3::new(0.47 * l, free[1], 0.0), mast.lerp(top, 0.94)];
    parts
        .entry(WHITE)
        .or_default()
        .prism(stay[0], stay[1], 0.06);
}

fn cruiser(parts: &mut Parts, size: Vec2, p: &Paint, full: bool) {
    let (l, b) = (size.x, size.y);
    let free = freeboard(Craft::Cruiser, l);
    let fine = [
        [-0.5, 0.45],
        [-0.1, 0.5],
        [0.18, 0.45],
        [0.37, 0.27],
        [0.5, 0.01],
    ];
    let plain = [[-0.5, 0.45], [0.1, 0.5], [0.5, 0.01]];
    hull(parts, size, free, if full { &fine } else { &plain }, p);
    let deck = free[0];
    let cabin = House {
        aft: -0.2 * l,
        fore: 0.24 * l,
        half: 0.37 * b,
        foot: deck,
        tall: 1.45,
        rake: 0.13 * l,
    };
    cabin.draw(parts, WHITE, [0.45, 0.82]);
    if !full {
        return;
    }
    let trunk = House {
        aft: 0.1 * l,
        fore: 0.36 * l,
        half: 0.25 * b,
        foot: deck + 0.1,
        tall: 0.45,
        rake: 0.08 * l,
    };
    trunk.slice(parts.entry(WHITE).or_default(), [0.0, 1.0], 0.0);
    let cockpit = House {
        aft: -0.47 * l,
        fore: -0.2 * l,
        half: 0.36 * b,
        foot: deck,
        tall: 0.05,
        rake: 0.0,
    };
    cockpit.slice(parts.entry(TEAK).or_default(), [0.0, 1.0], 0.0);
    let roof = deck + cabin.tall;
    if l < 9.0 {
        return;
    }
    let bridge = House {
        aft: -0.17 * l,
        fore: 0.07 * l,
        half: 0.29 * b,
        foot: roof,
        tall: 0.5,
        rake: 0.03 * l,
    };
    bridge.slice(parts.entry(WHITE).or_default(), [0.0, 1.0], 0.0);
    if unit(p.seed, 23) < 0.6 {
        // A canvas top over the flying bridge, on its frame.
        let (aft, fore, z) = (-0.16 * l, 0.02 * l, 0.27 * b);
        let up = roof + 1.9;
        for (x, z) in [(aft, z), (aft, -z), (fore, z), (fore, -z)] {
            let foot = Vec3::new(x, roof + 0.4, z);
            let frame = parts.entry(ALUMINIUM).or_default();
            post(frame, foot, Vec3::new(x, up, z), 0.06);
        }
        let top = Vec3::new(fore - aft + 0.3, 0.1, 2.0 * z + 0.2);
        let middle = Vec3::new((aft + fore) / 2.0, up, 0.0);
        let canvas = parts.entry(p.canvas).or_default();
        canvas.cuboid(middle, top, Quat::IDENTITY);
    }
}

fn runabout(parts: &mut Parts, size: Vec2, p: &Paint, full: bool) {
    let (l, b) = (size.x, size.y);
    let free = freeboard(Craft::Runabout, l);
    let fine = [[-0.5, 0.45], [0.0, 0.5], [0.3, 0.34], [0.5, 0.01]];
    let plain = [[-0.5, 0.45], [0.1, 0.5], [0.5, 0.01]];
    hull(parts, size, free, if full { &fine } else { &plain }, p);
    let deck = free[0];
    let inside = House {
        aft: -0.42 * l,
        fore: 0.16 * l,
        half: 0.38 * b,
        foot: deck,
        tall: 0.3,
        rake: 0.0,
    };
    if unit(p.seed, 23) < 0.5 {
        // Under its cover.
        let cover = House {
            tall: 0.5,
            fore: 0.3 * l,
            rake: 0.2 * l,
            ..inside
        };
        cover.slice(parts.entry(p.canvas).or_default(), [0.0, 1.0], 0.0);
    } else {
        let sole = House {
            tall: 0.05,
            ..inside
        };
        sole.slice(parts.entry(GREY).or_default(), [0.0, 1.0], 0.0);
        let screen = House {
            aft: 0.1 * l,
            fore: 0.2 * l,
            half: 0.38 * b,
            foot: deck,
            tall: 0.5,
            rake: 0.09 * l,
        };
        screen.slice(parts.entry(GLASS).or_default(), [0.0, 1.0], 0.0);
        if full {
            let seats = parts.entry(WHITE).or_default();
            for (x, z) in [(-0.02, 0.18), (-0.02, -0.18), (-0.3, 0.0)] {
                let wide = if z == 0.0 { 0.66 * b } else { 0.22 * b };
                let at = Vec3::new(x * l, deck + 0.25, z * b);
                seats.cuboid(at, Vec3::new(0.5, 0.45, wide), Quat::IDENTITY);
            }
        }
    }
    if full {
        let motor = Vec3::new(-0.5 * l - 0.15, deck + 0.1, 0.0);
        let size = Vec3::new(0.42, 0.75, 0.36);
        parts
            .entry(GLASS)
            .or_default()
            .cuboid(motor, size, Quat::IDENTITY);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn moored(craft: Craft, seed: u32) -> Moored {
        Moored {
            at: Vec3::new(40.0, 2.0, -30.0),
            yaw: 0.7,
            length_m: 10.5,
            beam_m: 10.5 / craft.fineness() as f32,
            craft,
            seed,
        }
    }

    const CRAFT: [Craft; 3] = [Craft::Sloop, Craft::Cruiser, Craft::Runabout];

    #[test]
    fn a_boat_stays_in_its_berth_and_floats() {
        for craft in CRAFT {
            for seed in 0..12 {
                for full in [true, false] {
                    let boat = moored(craft, seed);
                    let parts = model(&[boat], DVec2::new(30.0, -20.0), full);
                    let turn = Quat::from_rotation_y(-boat.yaw);
                    let at = Vec3::new(10.0, 2.0, -10.0);
                    let points = || parts.values().flat_map(|b| b.positions());
                    for p in points() {
                        let q = turn * (*p - at);
                        assert!(q.x.abs() <= boat.length_m / 2.0 + 0.45, "{craft:?} {q}");
                        assert!(q.z.abs() <= boat.beam_m / 2.0 + 0.05, "{craft:?} {q}");
                    }
                    let low = points().map(|p| p.y).fold(f32::MAX, f32::min);
                    let high = points().map(|p| p.y).fold(f32::MIN, f32::max);
                    assert!(low < 2.0 - 0.3, "its hull goes under");
                    assert_eq!(high > 12.0, craft == Craft::Sloop, "{craft:?} {high}");
                }
            }
        }
    }

    #[test]
    fn hulls_and_cabins_face_outwards() {
        let mut parts = Parts::new();
        let paint = Paint {
            hull: NAVY,
            deck: CREAM,
            canvas: RED,
            seed: 1,
        };
        cruiser(&mut parts, Vec2::new(10.0, 3.4), &paint, false);
        for (colour, inside) in [
            (NAVY, Vec3::new(0.0, 0.3, 0.0)),
            (CREAM, Vec3::ZERO),
            (WHITE, Vec3::new(-0.5, 1.7, 0.0)),
            (GLASS, Vec3::new(-0.5, 1.9, 0.0)),
        ] {
            for [a, b, c] in parts[&colour].faces() {
                let normal = (b - a).cross(c - a);
                if normal.length() < 1e-4 {
                    continue;
                }
                assert!(normal.dot(a - inside) > 0.0, "{colour:?} {a} {b} {c}");
            }
        }
    }

    #[test]
    fn far_boats_are_much_lighter() {
        let boats: Vec<_> = (0..60).map(|i| moored(CRAFT[i % 3], i as u32)).collect();
        let faces = |full| -> usize {
            let parts = model(&boats, DVec2::ZERO, full);
            parts.values().map(|b| b.faces().count()).sum()
        };
        let (full, plain) = (faces(true) / 60, faces(false) / 60);
        assert!(full < 200 && plain * 2 < full, "{full} {plain}");
    }

    #[test]
    fn the_fly_bumps_into_hulls_and_masts() {
        let solids = obstacles(&[moored(Craft::Sloop, 1), moored(Craft::Runabout, 2)]);
        assert_eq!(solids.len(), 4);
        assert!(solids.iter().any(|o| o.top_m() > 14.0));
    }
}

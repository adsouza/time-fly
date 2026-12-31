//! The deck and what is sunk in it: the pools, full, drained, or put to another use, with their
//! kerbs, lanes and diving boards, and the stands round them.
use super::*;
use crate::geometry::bathers::dive;
use timefly_landmarks_kit::parts::{triangulate, within};

const CONCRETE: Colour = [196, 190, 178];
pub(super) const KERB: Colour = [226, 224, 216];
/// The kerbs' paint of recent years.
pub(super) const YELLOW: Colour = [238, 206, 88];
const POOL: Colour = [40, 184, 202];
const DEEP: Colour = [22, 128, 172];
const SHALLOW: Colour = [122, 208, 220];
const LANE: Colour = [24, 62, 118];
/// The painted floors under the water, and the water over them: together they are the colour of
/// the pool as it is drawn from afar.
const POOL_FLOOR: Colour = [120, 214, 222];
const DEEP_FLOOR: Colour = [48, 146, 184];
const SHALLOW_FLOOR: Colour = [176, 226, 230];
const CLEAR: Colour = [16, 150, 184];
const CLEAR_DEEP: Colour = [8, 110, 160];
const BASIN: Colour = [164, 198, 206];
const BASIN_WALL: Colour = [128, 172, 188];
const WEEDS: Colour = [98, 118, 66];
const LAWN: Colour = [74, 134, 70];
const SAND: Colour = [220, 203, 158];
const STAND: Colour = [184, 178, 166];

/// How far the water lies under the deck (m), and the floor of an empty basin.
const WATER_M: f32 = 0.25;
const FLOOR_M: f32 = 1.05;
/// How far under the deck the floors of a diving pool and of a wading pool are (m).
const DEEP_M: f32 = 1.75;
const WADING_M: f32 = 0.55;
/// A kerb's width (m).
const KERB_M: f32 = 0.6;

/// The outline of a basin.
#[derive(Clone, Copy)]
pub(super) enum Shape {
    /// `[x0, x1, z0, z1]`.
    Box([f32; 4]),
    /// The same with its corners cut off, this far along each side.
    Cut([f32; 4], f32),
    /// Half of a circle: the middle of its straight side, its radius, and the way it bulges.
    Half([f32; 2], f32, [f32; 2]),
    /// A half circle less deep than its radius: as `Half`, with its depth.
    Bow([f32; 2], [f32; 2], [f32; 2]),
    /// Any ring of corners.
    Ring(&'static [[f32; 2]]),
}

impl Shape {
    pub(super) fn outline(self, lod: Lod) -> Vec<Vec2> {
        let n = match lod {
            Lod::Full => 24,
            Lod::Mid => 12,
            Lod::Far => 6,
        };
        let bow = |c: [f32; 2], [half, deep]: [f32; 2], out: [f32; 2]| {
            let (c, out) = (Vec2::from(c), Vec2::from(out));
            (0..=n)
                .map(|k| {
                    let a = PI * k as f32 / n as f32;
                    c + out.perp() * half * a.cos() + out * deep * a.sin()
                })
                .collect()
        };
        match self {
            Shape::Box([x0, x1, z0, z1]) => [[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
                .map(Vec2::from)
                .into(),
            Shape::Cut([x0, x1, z0, z1], c) => [
                [x0 + c, z0],
                [x1 - c, z0],
                [x1, z0 + c],
                [x1, z1 - c],
                [x1 - c, z1],
                [x0 + c, z1],
                [x0, z1 - c],
                [x0, z0 + c],
            ]
            .map(Vec2::from)
            .into(),
            Shape::Half(c, r, out) => bow(c, [r, r], out),
            Shape::Bow(c, size, out) => bow(c, size, out),
            Shape::Ring(ring) => ring.iter().map(|p| Vec2::from(*p)).collect(),
        }
    }
}

/// What a basin holds.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Fill {
    Water,
    /// A diving pool's darker water.
    Deep,
    Wading,
    /// Drained for repairs.
    Dry,
    /// Left empty for years: weeds have come up through the floor.
    Derelict,
    Turf,
    /// A beach volleyball court.
    Sand,
    /// Filled in, or dry, with a floor of this colour.
    Paved(Colour),
    /// A floor painted in rings of two colours, with jets of water.
    Spray([Colour; 2]),
    /// A children's water playground: bright discs, and sprinklers like umbrellas.
    Play,
}

/// One basin: its outline, its fill, and the floor's middle where a pattern is painted.
#[derive(Clone, Copy)]
pub(super) struct Basin(pub Shape, pub Fill);

/// The ground inside `rings[0]` and outside the rest, in bands along `x` between the levels of
/// their corners: each a trapezium.
pub(in crate::world) fn bands(rings: &[Vec<Vec2>]) -> Vec<[Vec2; 4]> {
    let mut levels: Vec<f32> = rings.iter().flatten().map(|p| p.y).collect();
    levels.sort_by(f32::total_cmp);
    levels.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
    let mut out = Vec::new();
    for z in levels.windows(2) {
        let mid = 0.5 * (z[0] + z[1]);
        let mut cuts: Vec<[f32; 3]> = Vec::new();
        for ring in rings {
            for (a, b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
                if (a.y > mid) != (b.y > mid) {
                    let x = |z: f32| a.x + (b.x - a.x) * (z - a.y) / (b.y - a.y);
                    cuts.push([x(mid), x(z[0]), x(z[1])]);
                }
            }
        }
        cuts.sort_by(|a, b| a[0].total_cmp(&b[0]));
        for pair in cuts.as_chunks::<2>().0 {
            let [[_, a, d], [_, b, c]] = *pair;
            out.push([(a, z[0]), (b, z[0]), (c, z[1]), (d, z[1])].map(Vec2::from));
        }
    }
    out
}

/// A level sheet over a ring.
fn sheet(s: &mut Site, c: Colour, ring: &[Vec2], y: f32) {
    let part = s.m.part(c);
    for t in triangulate(ring) {
        face(part, &t.map(|i| point(ring[i], y)), Vec3::Y);
    }
}

/// Upright faces round a ring, looking in toward its middle or away from it.
fn sides(s: &mut Site, c: Colour, ring: &[Vec2], [lo, hi]: [f32; 2], inward: bool) {
    let next = ring.iter().cycle().skip(1);
    let way = if inward == (area(ring) > 0.) { 1. } else { -1. };
    let part = s.m.part(c);
    for (&a, &b) in ring.iter().zip(next) {
        let quad = [point(a, lo), point(b, lo), point(b, hi), point(a, hi)];
        face(part, &quad, point((b - a).perp() * way, 0.));
    }
}

/// The deck `[x0, x1, z0, z1]` with its basins.
pub(super) fn deck(s: &mut Site, [x0, x1, z0, z1]: [f32; 4], rim: Colour, basins: &[Basin]) {
    let outer = Shape::Box([x0, x1, z0, z1]).outline(s.lod);
    sides(s, CONCRETE, &outer, [0., DECK_M], false);
    let mut rings = vec![outer];
    rings.extend(basins.iter().map(|b| b.0.outline(s.lod)));
    let part = s.m.part(CONCRETE);
    for quad in bands(&rings) {
        face(part, &quad.map(|p| point(p, DECK_M)), Vec3::Y);
    }
    let size = Vec3::new(x1 - x0, DECK_M, z1 - z0);
    let mid = Vec3::new(0.5 * (x0 + x1), 0.5 * DECK_M, 0.5 * (z0 + z1));
    s.m.collide(mid, size);
    for (basin, ring) in basins.iter().zip(&rings[1..]) {
        fill(s, basin.1, ring);
        if s.near() {
            kerb(s, rim, ring);
        }
    }
    if s.full() {
        crowd::gather(s, [x0, x1, z0, z1], basins, &rings[1..]);
    }
}

/// A hotel's pool in an oval deck `[x, z, width, depth]`, with people in it and round it.
pub(in crate::world) fn oval(s: &mut Site, [x, z, w, d]: [f32; 4]) {
    let n = s.steps(40, 20, 12);
    let ring = |share: f32| -> Vec<Vec2> {
        let half = 0.5 * share * Vec2::new(w, d);
        (0..n)
            .map(|i| Vec2::new(x, z) + radial(i, n) * half)
            .collect()
    };
    let rings = [ring(1.), ring(0.66)];
    sides(s, CONCRETE, &rings[0], [0., DECK_M], false);
    let part = s.m.part(CONCRETE);
    for quad in bands(&rings) {
        face(part, &quad.map(|p| point(p, DECK_M)), Vec3::Y);
    }
    prism_colliders(&mut s.m, &rings[0], 0., DECK_M);
    let pool = &rings[1..];
    fill(s, Fill::Water, &pool[0]);
    if s.near() {
        kerb(s, BASIN_WALL, &pool[0]);
    }
    if s.full() {
        crowd::bathe(s, Fill::Water, &pool[0]);
        let on_deck = |p: Vec2| (0..8).all(|k| within(&rings[0], p + 1.3 * radial(k, 8)));
        crowd::lounge(s, on_deck, &pool[0], pool);
        crowd::settle(s);
    }
}

fn fill(s: &mut Site, what: Fill, ring: &[Vec2]) {
    let level = level(what);
    let wall = match what {
        Fill::Paved(_) | Fill::Turf | Fill::Spray(_) | Fill::Play => CONCRETE,
        _ => BASIN_WALL,
    };
    let water = |s: &mut Site, far: Colour, floor: Colour, clear: Colour| {
        if s.full() {
            sheet(s, floor, ring, bed(what));
            s.with_finish(Finish::Pool, |s| sheet(s, clear, ring, level));
        } else {
            s.with_finish(Finish::Pond, |s| sheet(s, far, ring, level));
        }
    };
    let foot = if s.full() { bed(what) } else { level };
    sides(s, wall, ring, [foot, DECK_M], true);
    match what {
        Fill::Water => water(s, POOL, POOL_FLOOR, CLEAR),
        Fill::Deep => water(s, DEEP, DEEP_FLOOR, CLEAR_DEEP),
        Fill::Wading => water(s, SHALLOW, SHALLOW_FLOOR, CLEAR),
        Fill::Dry => sheet(s, BASIN, ring, level),
        Fill::Derelict => {
            sheet(s, [146, 162, 158], ring, level);
            weeds(s, ring, level);
        }
        Fill::Turf => sheet(s, LAWN, ring, level),
        Fill::Sand => {
            sheet(s, SAND, ring, level);
            net(s, ring, level);
        }
        Fill::Paved(tone) => sheet(s, tone, ring, level),
        Fill::Spray(tones) => spray(s, tones, ring, level),
        Fill::Play => play(s, ring, level),
    }
}

/// How high what a basin holds comes.
pub(super) fn level(what: Fill) -> f32 {
    DECK_M
        - match what {
            Fill::Water | Fill::Deep => WATER_M,
            Fill::Dry | Fill::Derelict => FLOOR_M,
            Fill::Wading => 0.15,
            Fill::Turf | Fill::Sand | Fill::Paved(_) | Fill::Spray(_) | Fill::Play => 0.05,
        }
}

/// How high its floor is: under the water, if it holds any.
pub(super) fn bed(what: Fill) -> f32 {
    match what {
        Fill::Water => DECK_M - FLOOR_M,
        Fill::Deep => DECK_M - DEEP_M,
        Fill::Wading => DECK_M - WADING_M,
        _ => level(what),
    }
}

/// A pale rim on the deck round a basin.
fn kerb(s: &mut Site, c: Colour, ring: &[Vec2]) {
    let n = ring.len();
    let side = area(ring).signum();
    let out = |i: usize| -(ring[(i + 1) % n] - ring[i % n]).normalize_or_zero().perp() * side;
    let rim = |i: usize| {
        let (a, b) = (out(i + n - 1), out(i));
        ring[i % n] + (a + b) * KERB_M / (1. + a.dot(b)).max(0.3)
    };
    let part = s.m.part(c);
    for i in 0..n {
        let quad = [ring[i], ring[(i + 1) % n], rim(i + 1), rim(i)];
        face(part, &quad.map(|p| point(p, DECK_M + 0.08)), Vec3::Y);
    }
}

fn area(ring: &[Vec2]) -> f32 {
    let next = ring.iter().cycle().skip(1);
    ring.iter().zip(next).map(|(a, b)| a.perp_dot(*b)).sum()
}

fn middle(ring: &[Vec2]) -> Vec2 {
    let (lo, hi) = ring.iter().fold((Vec2::MAX, Vec2::MIN), |(lo, hi), p| {
        (lo.min(*p), hi.max(*p))
    });
    0.5 * (lo + hi)
}

/// Clumps of weeds over an empty basin's floor, in no order.
fn weeds(s: &mut Site, ring: &[Vec2], y: f32) {
    if !s.near() {
        return;
    }
    let (lo, hi) = ring.iter().fold((Vec2::MAX, Vec2::MIN), |(lo, hi), p| {
        (lo.min(*p), hi.max(*p))
    });
    for i in 1..70_u32 {
        let part = |step: f32| (i as f32 * step).fract();
        let p = lo + (hi - lo) * Vec2::new(part(0.754_877_7), part(0.569_840_3));
        let r = 0.5 + 1.6 * part(0.618_034) * part(0.414_214);
        if (0..4).all(|k| within(ring, p + 2.2 * radial(k, 4))) {
            let clump: Vec<Vec2> = (0..5)
                .map(|k| p + radial(k, 5) * r * (0.7 + 0.3 * part(k as f32 * 0.37 + 0.2)))
                .collect();
            sheet(s, WEEDS, &clump, y + 0.05 + 0.12 * part(0.3));
        }
    }
}

/// A volleyball net across the sand.
fn net(s: &mut Site, ring: &[Vec2], y: f32) {
    if !s.near() {
        return;
    }
    let mid = middle(ring);
    let posts = [-4.5, 4.5].map(|z| mid + Vec2::new(0., z));
    for p in posts {
        s.rod(METAL, point(p, y), point(p, y + 2.5), 0.08);
    }
    s.strip(WHITE, posts, [y + 1.5, y + 2.45], 0.05);
}

/// Painted rings that shrink toward the middle of the floor, and jets round it.
fn spray(s: &mut Site, tones: [Colour; 2], ring: &[Vec2], y: f32) {
    sheet(s, tones[0], ring, y);
    if !s.near() {
        return;
    }
    let mid = ring.iter().copied().sum::<Vec2>() / ring.len() as f32;
    for (i, part) in [0.8, 0.6, 0.4, 0.2].into_iter().enumerate() {
        let inner: Vec<Vec2> = ring.iter().map(|p| mid.lerp(*p, part)).collect();
        sheet(s, tones[(i + 1) % 2], &inner, y + 0.03 * (i + 1) as f32);
    }
    let reach = ring
        .iter()
        .map(|p| p.distance(mid))
        .fold(f32::MAX, f32::min);
    for k in 0..s.steps(8, 4, 0) {
        let foot = mid + radial(k, 8) * 0.55 * reach;
        let tip = mid + radial(k, 8) * 0.3 * reach;
        s.rod(METAL, point(foot, y), point(foot, y + 1.6), 0.08);
        let crest = point(foot.lerp(tip, 0.4), y + 2.3);
        s.rod(WHITE, point(foot, y + 1.6), crest, 0.05);
        s.rod(WHITE, crest, point(tip, y + 0.15), 0.05);
    }
}

/// Discs of colour strewn over the floor, a sprinkler on every third.
fn play(s: &mut Site, ring: &[Vec2], y: f32) {
    sheet(s, [212, 206, 188], ring, y);
    if !s.near() {
        return;
    }
    let tones: [Colour; 4] = [
        [122, 178, 84],
        [240, 200, 72],
        [226, 122, 62],
        [70, 158, 196],
    ];
    let mid = middle(ring);
    for i in 0..10_usize {
        // A sunflower's spiral keeps them apart.
        let p = mid + Vec2::from_angle(2.4 * i as f32) * 3.4 * (i as f32).sqrt();
        let r = 1.3 + 0.9 * ((i * 7) % 5) as f32 / 4.;
        if !(0..6).all(|k| within(ring, p + radial(k, 6) * (r + 0.4))) {
            continue;
        }
        let disc: Vec<Vec2> = (0..12).map(|k| p + radial(k, 12) * r).collect();
        sheet(s, tones[i % 4], &disc, y + 0.04);
        if i % 3 == 0 {
            s.rod(METAL, point(p, y), point(p, y + 3.), 0.1);
            let hood = [(1.6, y + 2.8), (1.1, y + 3.2), (0., y + 3.4)];
            s.turn(tones[(i + 1) % 4], p.into(), &hood);
        }
    }
}

/// Dark lines on the floor along `x`, `n` of them, for the swimmers to follow.
pub(super) fn lanes(s: &mut Site, [x0, x1, z0, z1]: [f32; 4], n: usize) {
    if !s.full() {
        return;
    }
    let y = bed(Fill::Water) + 0.02;
    for i in 0..n {
        let z = z0 + (z1 - z0) * (i as f32 + 0.5) / n as f32;
        let line = Shape::Box([x0 + 2., x1 - 2., z - 0.16, z + 0.16]);
        sheet(s, LANE, &line.outline(Lod::Full), y);
    }
    crowd::laps(s, [x0, x1, z0, z1], n, false);
}

/// The same across the pool, along `z`.
pub(super) fn cross_lanes(s: &mut Site, [x0, x1, z0, z1]: [f32; 4], n: usize) {
    if !s.full() {
        return;
    }
    let y = bed(Fill::Water) + 0.02;
    for i in 0..n {
        let x = x0 + (x1 - x0) * (i as f32 + 0.5) / n as f32;
        let line = Shape::Box([x - 0.16, x + 0.16, z0 + 2., z1 - 2.]);
        sheet(s, LANE, &line.outline(Lod::Full), y);
    }
    crowd::laps(s, [x0, x1, z0, z1], n, true);
}

/// Lifeguards' chairs down both long sides of a pool, with someone on every other one.
pub(super) fn guards(s: &mut Site, [x0, x1, z0, z1]: [f32; 4]) {
    if !s.full() {
        return;
    }
    let n = ((x1 - x0) / 25.).round().max(1.) as usize;
    for (i, x) in bays(x1 - x0, n).enumerate() {
        let x = x + 0.5 * (x0 + x1);
        for (k, (z, back)) in [(z0 - 1.6, -1.), (z1 + 1.6, 1.)].into_iter().enumerate() {
            for (dx, dz) in [(-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)] {
                let foot = Vec3::new(x + dx, DECK_M, z + dz);
                s.rod(WHITE, foot, foot + 1.9 * Vec3::Y, 0.06);
            }
            s.block(WHITE, [x, z, 1.1, 1.1], DECK_M + 1.8, DECK_M + 1.95);
            let rest = [x, z + 0.5 * back, 1.1, 0.12];
            s.block([214, 92, 40], rest, DECK_M + 1.95, DECK_M + 2.9);
            crowd::chair(s, [x, z], back, (i + k) % 2 == 0);
        }
    }
}

/// Springboards over a diving pool, on a stand each: a place on the way of each, the way they
/// point, and their height over the deck. In summer people dive off them.
pub(super) fn boards(s: &mut Site, pool: Shape, on: &[[f32; 2]], way: [f32; 2], high: f32) {
    if !s.near() {
        return;
    }
    let way = Vec2::from(way);
    let y = DECK_M + high;
    let ring = pool.outline(Lod::Full);
    for p in on.iter().map(|p| Vec2::from(*p)) {
        let Some(edge) = reached(&ring, p, way) else {
            continue;
        };
        let tip = edge + way * dive::EDGE_M;
        let at = |x: f32, z: f32| tip + way * x + way.perp() * z;
        s.strip(WHITE, [at(-dive::BACK_M, 0.), tip], [y - 0.12, y], 0.6);
        for x in [0.2 - dive::BACK_M, -0.7 - dive::EDGE_M] {
            for z in [-0.5, 0.5] {
                let q = at(x, z);
                s.rod(METAL, point(q, DECK_M), point(q, y + 0.9), 0.07);
            }
        }
        // The ladder leans on the back of the stand.
        let top = high + dive::RAIL_M;
        let rail = |up: f32, side: f32| {
            let x = -dive::LADDER_M + (dive::LADDER_M - dive::BACK_M) * up / top;
            point(at(x, side * 0.5 * dive::RAILS_M), DECK_M + up)
        };
        for side in [-1., 1.] {
            s.rod(METAL, rail(0., side), rail(top, side), 0.06);
        }
        if !s.full() {
            continue;
        }
        for k in 1..=(high / dive::RUNG_M).round() as usize {
            let up = dive::RUNG_M * k as f32;
            s.rod(METAL, rail(up, -1.), rail(up, 1.), 0.04);
        }
        // Nobody may dive at the city's pools any more.
        if s.phase != Some("today") {
            crowd::divers(s, tip, way, high);
        }
    }
}

/// Where someone who goes from `p` along `way` first crosses `ring`.
fn reached(ring: &[Vec2], p: Vec2, way: Vec2) -> Option<Vec2> {
    let sides = ring.iter().zip(ring.iter().cycle().skip(1));
    let far = sides.filter_map(|(&a, &b)| {
        let (u, v) = (way.perp_dot(a - p), way.perp_dot(b - p));
        let far = way.dot(a.lerp(b, u / (u - v)) - p);
        ((u > 0.) != (v > 0.) && far > 0.).then_some(far)
    });
    far.min_by(f32::total_cmp).map(|far| p + way * far)
}

/// Straight tiers of seats over `[x0, x1, z0, z1]`, rising toward `back`, `top` high.
pub(super) fn stand(s: &mut Site, c: Colour, at: [f32; 4], back: [f32; 2], top: f32) {
    let [x0, x1, z0, z1] = at;
    let n = s.steps((top / 0.4).round() as usize, (top / 0.8).ceil() as usize, 1);
    for i in 0..n {
        // Each tier runs on under those behind it.
        let part = i as f32 / n as f32;
        let [a, b] = back;
        let run = [
            x0 + (x1 - x0) * part * a.max(0.),
            x1 - (x1 - x0) * part * (-a).max(0.),
            z0 + (z1 - z0) * part * b.max(0.),
            z1 - (z1 - z0) * part * (-b).max(0.),
        ];
        let y = |k: usize| DECK_M + top * k as f32 / n as f32;
        s.block(c, halls::centred(run), y(i), y(i + 1));
    }
}

/// Tiers that bend round `c` from bearing `a` to `b`, between the radii, highest outside.
pub(super) fn bend(s: &mut Site, c: [f32; 2], [r0, r1]: [f32; 2], [a, b]: [f32; 2], top: f32) {
    let n = s.steps((top / 0.4).round() as usize, (top / 0.8).ceil() as usize, 1);
    let turns = s.steps(20, 10, 5);
    for i in 0..n {
        let r = r0 + (r1 - r0) * i as f32 / n as f32;
        let y = [i, i + 1].map(|k| DECK_M + top * k as f32 / n as f32);
        s.arc(STAND, c.into(), [r, r1 - r], [a, b], turns, y);
    }
}

pub(super) const STANDS: Colour = STAND;

/// A wire fence on posts from corner to corner.
pub(super) fn fence(s: &mut Site, line: &[[f32; 2]]) {
    if !s.full() {
        return;
    }
    let steel = [92, 100, 102];
    let top = DECK_M + 2.4;
    for ends in line.windows(2) {
        let [a, b] = [ends[0], ends[1]].map(Vec2::from);
        for y in [DECK_M + 0.2, DECK_M + 1.3, top] {
            s.rod(steel, point(a, y), point(b, y), 0.05);
        }
        let n = (a.distance(b) / 4.).ceil() as usize;
        for i in 0..=n {
            let p = a.lerp(b, i as f32 / n as f32);
            s.rod(steel, point(p, DECK_M), point(p, top), 0.06);
        }
    }
}

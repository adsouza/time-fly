//! Kuryong, the falls of the nine dragons, in the Diamond Mountains: 74 metres down a groove in
//! bare granite, and an open pavilion to look at it from. `+z` is east, the way the falls look.
use super::super::falls::Fall;
use super::*;
use crate::sculpt::carve;

const HALF: Vec2 = Vec2::new(66., 88.);
/// The top of the falls, over the pool.
const RIM: f32 = 75.6;
const POOL: f32 = 1.6;
/// How far back the lip is, and where the falls land.
const LIP: f32 = -38.;
const PAVILION: Vec2 = Vec2::new(-2., 45.);
/// The top of the rock that the pavilion stands on.
const SHELF: f32 = 15.;
const WET: Colour = [138, 132, 122];
const SLABS: Colour = [186, 178, 162];
const WATER: Colour = [62, 126, 120];
const NEEDLES: Colour = [92, 104, 60];

/// Slow waves with no straight lines in them, between -1 and 1.
fn waves(p: Vec2) -> f32 {
    0.6 * (0.9 * p.x + 1.3 * (0.6 * p.y).sin()).sin() + 0.4 * (1.7 * p.y - 0.8 * p.x + 0.7).sin()
}

/// Where the gorge runs: from the foot of the falls, then round to the north-east.
const WAY: [Vec2; 3] = [Vec2::new(0., -6.), Vec2::new(12., 40.), Vec2::new(40., 92.)];

fn from_way(q: Vec2) -> f32 {
    WAY.windows(2)
        .map(|w| {
            let t = (q - w[0]).dot(w[1] - w[0]) / (w[1] - w[0]).length_squared();
            q.distance(w[0].lerp(w[1], t.clamp(0., 1.)))
        })
        .fold(f32::MAX, f32::min)
}

/// The height of the mountain round the gorge.
fn brow(q: Vec2) -> f32 {
    let rough = 1. - eased(0.75, 0.95, (q.abs() / HALF).max_element());
    RIM + 0.6 - 30. * eased(-24., 84., q.y) + 2.4 * rough * waves(q * 0.1)
}

/// The granite: slabs with few joints, a groove for the water, and a shelf for the pavilion.
fn gorge(p: Vec3) -> f32 {
    let q = p.xz();
    let joints = 0.7 * (0.32 * p.y + 1.7 * waves(q * 0.05)).sin();
    let land = (p.y - brow(q)) * 0.85;
    let wide = 22. + 0.13 * p.y + joints + 2.6 * waves(Vec2::new(q.to_angle() * 3., 0.02 * p.y));
    let pit = from_way(q) - wide;
    // The groove, from the pool to back beyond the lip.
    let groove = (q.x.abs() - 3.4).max(LIP - 14. - q.y).max(q.y + 20.);
    let groove = groove.max(RIM - 2.4 - p.y);
    let spout = (q - Vec2::new(0., LIP + 1.5)).length() - 4.2;
    let nook = (q.distance(PAVILION) - 13.).max(SHELF - p.y);
    let dry = q.distance(BASIN) - 10.;
    let floor = 0.4 + (2.6 + 0.7 * waves(q * 0.15)) * eased(-1., 6., dry);
    let shelf = (q.distance(PAVILION) - 8.5 - 0.35 * (SHELF - p.y).max(0.)).max(p.y - SHELF);
    let hole = carve(carve(land, pit, 2.), groove.min(spout.max(POOL - p.y)), 1.);
    carve(hole, nook, 1.)
        .min(0.9 * (p.y - floor))
        .min(0.9 * shelf)
}

/// The pool under the falls.
const BASIN: Vec2 = Vec2::new(0., -20.);

pub(super) fn falls(s: &mut Site) {
    let cell = [2.6, 4.4, 8.][s.steps(0, 1, 2)];
    s.block(WET, [0., 0., 2. * HALF.x, 2. * HALF.y], 0., LOW);
    s.rock_skin(
        gorge,
        [point(-HALF, -3.), point(HALF, RIM + 6.)],
        cell,
        [WET, [166, 158, 144], SLABS],
        Some((RIM - 40., NEEDLES)),
    );
    s.solid_rock(HALF, RIM + 4., 4., gorge);
    let n = s.steps(28, 18, 10);
    s.post(WATER, BASIN, &[(12.5, 0.4), (12.5, POOL), (0., POOL)], n);
    // The stream above, and the one that leaves the pool.
    let stream = [0., 0.5 * (LIP - HALF.y) - 6., 6., HALF.y + LIP - 12.];
    s.block(WATER, stream, RIM - 3., RIM - 0.9);
    s.block(WATER, [0., LIP - 5., 6., 14.], RIM - 3., RIM - 1.);
    s.waterfall(Fall {
        lip: Vec3::new(0., RIM - 1., LIP + 1.5),
        out: Vec2::Y,
        wide: 4.2,
        drop: RIM - 1. - POOL,
        throw: 12.,
    });
    for i in 0..s.steps(54, 30, 14) {
        let t = spread(i * 3 + 1);
        let along = WAY[0].lerp(WAY[1], t) + Vec2::new(28. * t * t, 44. * t * t);
        let p = along + Vec2::X * 34. * (spread(i * 7 + 2) - 0.5);
        let far = p.distance(BASIN) > 14. && p.distance(PAVILION) > 15.;
        if far && gorge(point(p, 6.)) > 2. && (p.abs() - HALF).max_element() < -5. {
            s.boulder([176, 168, 152], p, 1.4, 1. + 2.8 * spread(i * 5 + 1));
        }
    }
    s.pines(HALF - 5., 170, [8., 13.], |p| {
        let y = brow(p);
        let clear = p.x.abs() > 8. || p.y > LIP;
        let back = p.distance(PAVILION) > 17.;
        (clear && back && gorge(point(p, y - 6.)) < -2.).then_some(y - 0.5)
    });
    if s.phase == Some("now") {
        lookout(s);
    }
}

/// An open house with one roof, for people who have climbed a long way.
fn lookout(s: &mut Site) {
    s.placed(PAVILION, PI, |s| {
        let lo = SHELF + 0.6;
        s.block(GRANITE, [0., 0., 11., 7.], SHELF - 1.5, lo);
        for x in [-4.2, -1.4, 1.4, 4.2] {
            for z in [-2.3, 2.3] {
                let line = [(0.24, lo - 0.1), (0.2, lo + 3.)];
                s.post(PAINTED.post, Vec2::new(x, z), &line, s.steps(7, 5, 4));
            }
        }
        for z in [-3.2, 3.2] {
            s.block(PAINTED.post, [0., z, 10.4, 0.12], lo + 0.8, lo + 0.95);
        }
        s.block(PAINTED.wall, [0., 0., 8.8, 5.], lo + 2.8, lo + 3.5);
        s.swept_roof(TILE, Vec2::ZERO, Vec2::new(6.1, 4.3), 2.4, [lo + 3.5, 2.6]);
        s.ridge(TILE, Vec2::ZERO, 2.4, lo + 6.1, 0.4);
    });
}

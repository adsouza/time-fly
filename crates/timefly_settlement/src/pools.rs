//! The real public swimming pools of the mapped cities ([`Layout::Pool`]): a deck round water that
//! lies over a painted floor, with lanes, starting blocks, ladders and a lifeguard's chair, and
//! who is there on a warm day. In the frame of its block ([`crate::courts`]): the deck's top is
//! [`STEP_M`] over the ground.

use timefly_core::settlement::city::courts::{DECK_M, FREEBOARD_M, Layout};
use timefly_geom::Builder;
use timefly_geom::bathers::{Act, Bather, Fashion, Kind};
use timefly_geom::bathing::{Bath, Water, laps, round_the_edge, seed, someone, towel};
use timefly_geom::people::roll;

use crate::courts::{Parts, PlacedCourts};
use crate::playgrounds::Colour;
use crate::prelude::*;

/// How high (m) the deck stands over the ground, and how far it reaches under it.
const STEP_M: f32 = 0.1;
const FOOT_M: f32 = 0.5;
/// How wide (m) the pale tiles on the water's edge are.
const EDGE_M: f32 = 0.35;
/// The least length and breadth (m) of a pool with lanes, about how wide a lane is, and the most.
const LAPS_M: Vec2 = Vec2::new(20.0, 8.0);
const LANE_M: f32 = 2.3;
const MOST_LANES: usize = 12;
/// How high (m) a lifeguard sits over the deck.
const SEAT_M: f32 = 1.95;
/// The most people who sit on the edge, and who lie on the deck.
const PERCHED: usize = 6;
const LYING: usize = 8;

const PAVING: Colour = [204, 198, 186];
const TILES: Colour = [232, 236, 234];
const WALL: Colour = [128, 188, 204];
const FLOOR: Colour = [120, 214, 222];
const PALE_FLOOR: Colour = [176, 226, 230];
const LANE: Colour = [24, 62, 118];
const STEEL: Colour = [186, 192, 194];
const WHITE: Colour = [238, 238, 234];
const RED: Colour = [206, 58, 48];
const ORANGE: Colour = [214, 92, 40];
/// The water's own colour, over the floor's: together they are what the ground is painted from
/// afar (`POOL_WATER` in terrain.wesl).
pub const WATER: Colour = [16, 150, 184];

/// A pool's measures (m): half its water's length and breadth, how deep it is, and how high its
/// surface lies.
struct Pool {
    half: Vec2,
    deep: f32,
    level: f32,
}

impl Pool {
    fn of(p: &PlacedCourts) -> Option<Pool> {
        let deep = p.courts.layout.water_m()? as f32;
        Some(Pool {
            half: DVec2::from(p.rect.half.map(|h| h - DECK_M)).as_vec2(),
            deep,
            level: STEP_M - FREEBOARD_M as f32,
        })
    }

    /// How many lanes it has.
    fn lanes(&self) -> Option<usize> {
        let whole = 2.0 * self.half;
        let long = whole.cmpge(LAPS_M).all() && self.deep > 1.0;
        long.then(|| ((whole.y / LANE_M).round() as usize).clamp(3, MOST_LANES))
    }

    fn lane_m(&self, n: usize) -> f32 {
        2.0 * self.half.y / n as f32
    }

    /// The corners of the water.
    fn ring(&self) -> [Vec2; 4] {
        let Vec2 { x, y } = self.half;
        [[-x, -y], [x, -y], [x, y], [-x, y]].map(Vec2::from)
    }

    /// Where a lifeguard's chair stands on the deck.
    fn chair(&self) -> Option<Vec2> {
        let deck = self.half.y + 0.65 * DECK_M as f32;
        self.lanes().map(|_| Vec2::new(0.2 * self.half.x, deck))
    }
}

/// A box from `lo` to `hi`.
fn block(b: &mut Builder, lo: Vec3, hi: Vec3) {
    b.cuboid((lo + hi) / 2.0, hi - lo, Quat::IDENTITY);
}

/// A band `wide` m broad round the rectangle of `half` extents, from `y[0]` to `y[1]`.
fn band(b: &mut Builder, half: Vec2, wide: f32, y: [f32; 2]) {
    let (Vec2 { x, y: z }, out) = (half, half + wide);
    for side in [-1.0, 1.0] {
        let across = [side * z, side * out.y];
        let (z0, z1) = (across[0].min(across[1]), across[0].max(across[1]));
        block(b, Vec3::new(-out.x, y[0], z0), Vec3::new(out.x, y[1], z1));
        let along = [side * x, side * out.x];
        let (x0, x1) = (along[0].min(along[1]), along[0].max(along[1]));
        block(b, Vec3::new(x0, y[0], -z), Vec3::new(x1, y[1], z));
    }
}

/// Adds the pool's own parts, if `p` is one: all but its water ([`water`]).
pub(crate) fn build(parts: &mut Parts, p: &PlacedCourts) {
    let Some(pool) = Pool::of(p) else {
        return;
    };
    let (half, bed) = (pool.half, pool.level - pool.deep);
    band(
        &mut parts.of(PAVING).solid,
        half + EDGE_M,
        DECK_M as f32 - EDGE_M,
        [-FOOT_M, STEP_M],
    );
    band(
        &mut parts.of(TILES).solid,
        half,
        EDGE_M,
        [pool.level - 0.3, STEP_M + 0.04],
    );
    band(
        &mut parts.of(WALL).solid,
        half,
        0.2,
        [bed - 0.1, pool.level - 0.3],
    );
    let floor = if p.courts.layout == Layout::Pool {
        FLOOR
    } else {
        PALE_FLOOR
    };
    let corner = Vec3::new(half.x + 0.2, 0.0, half.y + 0.2);
    let floor = &mut parts.of(floor).solid;
    block(
        floor,
        Vec3::Y * (bed - 0.1) - corner,
        Vec3::Y * bed + corner,
    );
    if let Some(n) = pool.lanes() {
        lanes(parts, &pool, n);
    }
    if pool.deep > 1.0 {
        for x in [-1.0, 1.0] {
            ladder(parts, &pool, Vec2::new(0.8 * x * half.x, half.y), 1.0);
            ladder(parts, &pool, Vec2::new(0.8 * x * half.x, -half.y), -1.0);
        }
    }
    if let Some(at) = pool.chair() {
        chair(parts, at);
    }
    let mut people = Vec::new();
    lie_down(&mut people, &pool);
    for one in &people {
        for (tone, quad) in towel(one) {
            parts.of(tone).solid.add(&quad, &[[0, 2, 1], [0, 3, 2]]);
        }
    }
}

/// The `n` lanes' lines on the floor, the ropes between those that are swum in, and a block to
/// start from at the end of each.
fn lanes(parts: &mut Parts, pool: &Pool, n: usize) {
    let (half, bed, wide) = (pool.half, pool.level - pool.deep, pool.lane_m(n));
    for i in 0..n {
        let z = -half.y + (i as f32 + 0.5) * wide;
        let reach = half.x - 2.0;
        let lines = &mut parts.of(LANE).solid;
        block(
            lines,
            Vec3::new(-reach, bed, z - 0.12),
            Vec3::new(reach, bed + 0.02, z + 0.12),
        );
        for x in [-reach, reach] {
            block(
                lines,
                Vec3::new(x - 0.12, bed, z - 0.5),
                Vec3::new(x + 0.12, bed + 0.02, z + 0.5),
            );
        }
        let from = half.x + EDGE_M;
        let starts = &mut parts.of(WHITE).solid;
        block(
            starts,
            Vec3::new(-from - 0.6, STEP_M, z - 0.3),
            Vec3::new(-from, STEP_M + 0.6, z + 0.3),
        );
    }
    const FLOATS_M: f32 = 2.5;
    for i in 1..=swum_in(n) {
        let z = -half.y + i as f32 * wide;
        let count = (2.0 * half.x / FLOATS_M).round().max(2.0) as usize;
        for k in 0..count {
            let x = |k: usize| half.x * (2.0 * k as f32 / count as f32 - 1.0);
            let tone = if k % 2 == 0 { WHITE } else { RED };
            let y = pool.level + 0.02;
            let (a, b) = (Vec3::new(x(k), y, z), Vec3::new(x(k + 1), y, z));
            parts.of(tone).solid.prism(a, b, 0.05);
        }
    }
}

/// How many of `n` lanes people swim in: as [`laps`] fills them.
fn swum_in(n: usize) -> usize {
    (n / 3).max(2)
}

/// A steel ladder into the water at `at` on its edge, the deck toward `out` along z.
fn ladder(parts: &mut Parts, pool: &Pool, at: Vec2, out: f32) {
    let steel = &mut parts.of(STEEL).solid;
    let point = |x: f32, y: f32, z: f32| Vec3::new(at.x + x, y, at.y + out * z);
    for x in [-0.28, 0.28] {
        let top = STEP_M + 0.75;
        steel.prism(point(x, STEP_M, 0.55), point(x, top, 0.3), 0.025);
        steel.prism(point(x, top, 0.3), point(x, top, -0.05), 0.025);
        steel.prism(
            point(x, top, -0.05),
            point(x, pool.level - 0.9, -0.12),
            0.025,
        );
    }
    for k in 0..3 {
        let y = pool.level - 0.2 - 0.3 * k as f32;
        steel.prism(point(-0.28, y, -0.1), point(0.28, y, -0.1), 0.03);
    }
}

/// A lifeguard's chair whose middle is `at`: it looks at the water along `-z`.
fn chair(parts: &mut Parts, at: Vec2) {
    let point = |x: f32, y: f32, z: f32| Vec3::new(at.x + x, STEP_M + y, at.y + z);
    let white = &mut parts.of(WHITE).solid;
    for (x, z) in [(-0.45, -0.45), (0.45, -0.45), (-0.45, 0.45), (0.45, 0.45)] {
        white.prism(
            point(x, 0.0, z),
            point(0.9 * x, SEAT_M - 0.1, 0.9 * z),
            0.05,
        );
    }
    for y in [0.5, 1.0, 1.45] {
        white.prism(point(-0.45, y, -0.45), point(0.45, y, -0.45), 0.03);
    }
    block(
        white,
        point(-0.5, SEAT_M - 0.15, -0.5),
        point(0.5, SEAT_M, 0.5),
    );
    let rest = &mut parts.of(ORANGE).solid;
    block(
        rest,
        point(-0.5, SEAT_M, 0.42),
        point(0.5, SEAT_M + 0.9, 0.5),
    );
}

/// The surface of the water, and its [`WATER`]'s colour is its material's; `None` of courts.
pub fn water(p: &PlacedCourts) -> Option<Builder> {
    let pool = Pool::of(p)?;
    let quad = pool.ring().map(|c| Vec3::new(c.x, pool.level, c.y));
    let mut out = Builder::default();
    out.add(&quad, &[[0, 2, 1], [0, 3, 2]]);
    Some(out)
}

/// Who is at the pool, in its block's frame: nobody at courts.
pub fn bathers(p: &PlacedCourts) -> Vec<Bather> {
    let mut all = Vec::new();
    let Some(pool) = Pool::of(p) else {
        return all;
    };
    let paddling = p.courts.layout == Layout::PaddlingPool;
    let bath = Bath {
        water: if paddling { Water::Wade } else { Water::Swim },
        level: pool.level,
        deep: pool.deep,
        since: Fashion::Now,
    };
    let ring = pool.ring();
    let area = 4.0 * pool.half.x * pool.half.y;
    let groups = if paddling {
        (area / 25.0).clamp(1.0, 6.0)
    } else {
        (area / 70.0).clamp(2.0, 19.0)
    };
    bath.mill_in(&mut all, &ring, groups);
    bath.perch(&mut all, &ring, STEP_M + 0.04 - pool.level, PERCHED);
    if let Some(n) = pool.lanes() {
        let Vec2 { x, y } = pool.half;
        laps(
            &mut all,
            [-x, x, -y, y],
            (n, false),
            pool.level,
            Fashion::Now,
        );
        // Nobody sits where the lanes end, or on the way to their blocks.
        let last = -y + swum_in(n) as f32 * pool.lane_m(n);
        all.retain(|one| !matches!(one.act, Act::Sit { .. }) || one.at.z > last);
    }
    lie_down(&mut all, &pool);
    if let Some(at) = pool.chair() {
        let watch = (Act::Watch, Kind::Guard);
        let up = STEP_M + SEAT_M;
        all.push(someone(at, up, Vec2::NEG_Y, watch, Fashion::Now));
    }
    // Two pools of a size, or one seen again elsewhere, have their own people.
    let own = seed(DVec2::from(p.rect.centre).as_vec2());
    for one in &mut all {
        one.seed ^= own.rotate_left(17);
    }
    all
}

/// People on their towels on the long sides of the deck of a pool to swim in, along its edge,
/// clear of the ladders and the chair.
fn lie_down(out: &mut Vec<Bather>, pool: &Pool) {
    if pool.deep < 1.0 {
        return;
    }
    let mut left = LYING;
    for spot in round_the_edge(&pool.ring(), 3.4) {
        let end = spot.along.x.abs() < 0.5;
        let ladder = (spot.p.x.abs() - 0.8 * pool.half.x).abs() < 1.6;
        let p = spot.p - 1.55 * spot.inward;
        let chair = pool.chair().is_some_and(|c| c.distance(p) < 2.2);
        if end || ladder || chair || left == 0 || roll(seed(p), 351) > 0.4 {
            continue;
        }
        left -= 1;
        let way = spot.along * if roll(seed(p), 352) < 0.5 { 1.0 } else { -1.0 };
        let lies = (Act::Bask, Kind::Basker);
        out.push(someone(p, STEP_M + 0.02, way, lies, Fashion::Now));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::settlement::city::courts::{Courts, Look};
    use timefly_core::settlement::layout::OrientedRect;

    fn pool(layout: Layout, [long, wide]: [f64; 2]) -> PlacedCourts {
        let rect = OrientedRect {
            centre: [500.0, -300.0],
            half: [long / 2.0 + DECK_M, wide / 2.0 + DECK_M],
            yaw: 0.5,
        };
        let courts = Courts {
            layout,
            look: Look::Concrete,
            count: [1, 1],
            fenced: false,
        };
        PlacedCourts::new(rect, courts, |_, _| 12.0, |_, _| false)
    }

    /// The water fills its walls, a hand under the deck, and nothing but them and what floats or
    /// lies on the floor is in it.
    #[test]
    fn the_water_lies_in_its_walls() {
        let p = pool(Layout::Pool, [50.0, 21.0]);
        let sheet = water(&p).unwrap();
        let far = sheet.positions().iter().fold(Vec3::MIN, |m, &q| m.max(q));
        assert!((far - Vec3::new(25.0, -0.1, 10.5)).length() < 1e-4, "{far}");
        let up = sheet.faces().all(|[a, b, c]| (b - a).cross(c - a).y > 0.0);
        assert!(up, "the water is seen from over it");
        for part in crate::courts::model(&p) {
            for [a, b, c] in part.solid.faces() {
                let mid = (a + b + c) / 3.0;
                assert!(mid.y >= -1.75 && mid.y < 3.2, "{mid}");
                assert!(mid.x.abs() < 27.6 && mid.z.abs() < 13.1, "{mid}");
            }
        }
        assert!(water(&pool(Layout::Tennis, [30.0, 15.0])).is_none());
    }

    /// People swim, stand, sit and lie where they can: in the water, on its edge, on the deck.
    #[test]
    fn everybody_is_where_they_should_be() {
        for size in [[50.0, 21.0], [25.0, 12.5], [33.0, 15.0], [18.0, 9.0]] {
            let p = pool(Layout::Pool, size);
            let half = DVec2::from(size).as_vec2() / 2.0;
            let all = bathers(&p);
            assert!((5..90).contains(&all.len()), "{size:?}: {}", all.len());
            for one in &all {
                let inside = one.at.xz().abs().cmple(half + 1e-3).all();
                assert_eq!(
                    inside,
                    one.act.swims() || matches!(one.act, Act::Sit { .. })
                );
                let on_deck = one.at.xz().abs().cmple(half + DECK_M as f32 - 0.5).all();
                assert!(on_deck, "{one:?}");
            }
            let swum = (all.iter()).filter(|b| matches!(b.act, Act::Laps { .. }));
            assert_eq!(swum.count() > 0, size[0] >= 20.0, "{size:?}");
        }
    }

    /// Small children have a shallow pool, and no lanes or lifeguard's chair.
    #[test]
    fn a_paddling_pool_is_for_children() {
        let p = pool(Layout::PaddlingPool, [16.0, 12.0]);
        let all = bathers(&p);
        assert!(all.iter().any(|b| b.kind == Kind::Child));
        assert!(
            !all.iter()
                .any(|b| matches!(b.act, Act::Laps { .. } | Act::Watch))
        );
        let parts = crate::courts::model(&p);
        assert!(!parts.iter().any(|p| p.colour == LANE || p.colour == ORANGE));
    }

    /// No two pools have the same people.
    #[test]
    fn pools_have_their_own_people() {
        let [a, mut b] = [(); 2].map(|()| pool(Layout::Pool, [25.0, 12.5]));
        b.rect.centre = [900.0, 40.0];
        let seeds = |p: &PlacedCourts| bathers(p).iter().map(|b| b.seed).collect::<Vec<_>>();
        assert_ne!(seeds(&a), seeds(&b));
    }
}

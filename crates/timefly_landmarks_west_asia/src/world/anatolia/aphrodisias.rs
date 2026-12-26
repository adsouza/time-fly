//! Aphrodisias: the goddess's temple, which became a church by being turned inside out, and one of
//! the best kept stadiums anywhere.
use super::*;

const TEMPLE: Temple = Temple {
    floor: [33.2, 20.],
    columns: [13, 8],
    radius: 0.55,
    height: 9.7,
    order: Order::Ionic,
    steps: (3, 0.36),
    walls: ([-13., 13.], 4.2, 0.9),
    porches: [0., 5.2],
    entablature: 2.1,
    rise: 3.4,
    tile: CLAY_TILE,
};

/// The church's nave: half its width between the rows of columns, and where the rows run.
const NAVE: f32 = 9.3;
const ROW: [f32; 2] = [-21.6, 25.2];
const COLUMNS: usize = 19;
/// The outer walls: the west and east ends, half the width.
const HULL: [f32; 3] = [-29., 27., 14.];

pub(super) fn temple(s: &mut Site) {
    match s.phase {
        Some("temple") => TEMPLE.whole(s, &PLAIN),
        Some("church") => church(s),
        _ => ruin(s),
    }
}

fn row(s: &mut Site, share: impl Fn(usize, usize) -> f32) {
    for (k, z) in [-NAVE, NAVE].into_iter().enumerate() {
        for i in 0..COLUMNS {
            let share = share(k, i);
            if share > 0. {
                let x = ROW[0] + (ROW[1] - ROW[0]) * i as f32 / (COLUMNS - 1) as f32;
                let c = if s.phase == Some("church") {
                    MARBLE
                } else {
                    WORN
                };
                s.order_column(c, Order::Ionic, Vec2::new(x, z), 0.9, [0.55, 9.7], share);
            }
        }
    }
}

fn church(s: &mut Site) {
    let [west, east, half] = HULL;
    let long = east - west;
    let mid = 0.5 * (east + west);
    s.block(ASHLAR, [mid, 0., long, 2. * half], 0., 0.9);
    s.with_finish(Finish::Stone, |s| {
        for z in [-1., 1.] {
            s.block(ASHLAR, [mid, z * (half - 0.5), long, 1.], 0.9, 8.);
            s.block(
                ASHLAR,
                [0.5 * (ROW[0] + ROW[1]), z * NAVE, 48., 1.],
                10.6,
                16.2,
            );
        }
        for side in [-1., 1.] {
            s.block(ASHLAR, [west + 0.5, side * 7.75, 1., 10.5], 0.9, 8.);
            s.block(ASHLAR, [-22.6, side * 5.65, 1., 7.4], 0.9, 16.2);
            s.block(ASHLAR, [east - 0.5, side * 9.6, 1., 6.8], 0.9, 11.);
            s.block(ASHLAR, [east - 0.9, side * 7.8, 1., 3.8], 0.9, 16.2);
        }
        s.block(ASHLAR, [-22.6, 0., 1., 4.], 6., 16.2);
        s.block(ASHLAR, [west + 0.5, 0., 1., 5.], 5.4, 8.);
        // The apse.
        let n = s.steps(14, 10, 6);
        for i in 0..n {
            let at = |i: usize| {
                let a = PI * (i as f32 / n as f32 - 0.5);
                Vec2::new(east - 1., 0.) + Vec2::from_angle(a) * 6.
            };
            segment(&mut s.m, ASHLAR, at(i), at(i + 1), 0., 11., 1.);
        }
    });
    row(s, |_, _| 1.);
    // Windows, light walls above and roofs of tile.
    for z in [-1., 1.] {
        for i in 0..COLUMNS - 1 {
            let x = ROW[0] + 1.3 + 2.6 * i as f32;
            s.block(DARK, [x, z * (NAVE + 0.5), 1.1, 0.12], 13., 15.2);
            if i % 2 == 0 {
                s.block(DARK, [x, z * half, 1.2, 0.12], 4., 6.4);
            }
        }
    }
    s.with_finish(Finish::RoofTile, |s| {
        s.gable(CLAY_TILE, [1.9, 0., 49.8, 20.6], 16.2, 4.6);
        for z in [-1., 1.] {
            let part = s.m.part(CLAY_TILE);
            let (x0, x1) = (west - 0.3, east + 0.3);
            let quad = [
                (x0, 14.4, 8.),
                (x1, 14.4, 8.),
                (x1, 9.8, 11.2),
                (x0, 9.8, 11.2),
            ];
            let top = quad.map(|(x, w, y)| Vec3::new(x, y, z * w));
            let under = quad.map(|(x, w, y)| Vec3::new(x, y - 0.4, z * w));
            face(part, &top, Vec3::new(0., 1., 0.3 * z));
            face(part, &under, Vec3::new(0., -1., -0.3 * z));
            face(part, &[top[0], top[1], under[1], under[0]], Vec3::Z * z);
            for i in 0..4 {
                let w = 14.4 - 1.15 * (i as f32 + 0.5);
                let at = Vec3::new(0.5 * (x0 + x1), 8.2 + 0.8 * i as f32, z * w);
                s.m.collide(at, Vec3::new(x1 - x0, 0.9, 1.15));
            }
        }
        s.block(CLAY_TILE, [-25.8, 0., 6.4, 20.4], 8., 8.5);
        let half_cone = [(6.8, 11.), (4., 13.), (0., 15.)];
        s.turn(CLAY_TILE, [east - 1.4, 0.], &half_cone);
    });
}

/// Fourteen columns of the temple stand, two runs of them still carrying their beam.
fn ruin(s: &mut Site) {
    let [west, east, half] = HULL;
    s.block(EARTH, [-1., 0., 56., 26.], 0., 0.62);
    s.with_finish(Finish::Stone, |s| {
        s.block(WORN, [1.8, 0., 48.6, 20.4], 0., 0.9);
        for z in [-1., 1.] {
            let at = [0.5 * (west + east), z * (half - 0.5), east - west, 1.];
            s.broken(RUBBLE, at, 0., 1.6);
            s.broken(RUBBLE, [west + 0.5, z * 8., 1., 11.], 0., 1.8);
        }
        for i in 0..8 {
            let at = |i: usize| {
                let a = PI * (i as f32 / 8. - 0.5);
                Vec2::new(east - 1., 0.) + Vec2::from_angle(a) * 6.
            };
            segment(
                &mut s.m,
                RUBBLE,
                at(i),
                at(i + 1),
                0.,
                2. + 3. * spread(i),
                1.,
            );
        }
    });
    let stands = |k: usize, i: usize| {
        (k == 0 && (4..12).contains(&i)) || (k == 1 && [5, 6, 7, 8, 14, 15].contains(&i))
    };
    row(s, |k, i| if stands(k, i) { 1. } else { 0.08 });
    let x = |i: f32| ROW[0] + 2.6 * i;
    for (z, a, b) in [(-NAVE, 4., 8.), (NAVE, 5., 8.), (NAVE, 14., 15.)] {
        let at = [0.5 * (x(a) + x(b)), z, x(b) - x(a) + 1., 1.];
        s.block(WORN, at, 10.6, 11.5);
    }
    if s.phase == Some("burnt") {
        for i in 0..6 {
            let p = Vec2::new(-18. + 7. * i as f32, 4. * (spread(i) - 0.5));
            s.fallen(WORN, p, Vec2::from_angle(spread(i + 3) * 2.), 0.9, 0.5, 6);
        }
    }
}

/// The stadium: straight sides `2 * STRAIGHT` long between two half circles.
const STRAIGHT: f32 = 100.5;
const TRACK: f32 = 15.;
const ROWS: usize = 30;
const SEAT: [f32; 2] = [0.62, 0.38];

/// The loop at `r` from the axis: `ends` pieces round each end and `side` along each side.
fn track(r: f32, side: usize, ends: usize) -> Vec<Vec2> {
    let mut line = Vec::new();
    for end in [1., -1.] {
        for i in 0..ends {
            let a = PI * (i as f32 / ends as f32 - 0.5);
            line.push((Vec2::new(STRAIGHT, 0.) + Vec2::from_angle(a) * r) * end);
        }
        for i in 0..side {
            let x = STRAIGHT * (1. - 2. * i as f32 / side as f32);
            line.push(Vec2::new(x, r) * end);
        }
    }
    line
}

pub(super) fn stadium(s: &mut Site) {
    let whole = matches!(s.phase, Some("games" | "arena"));
    let (side, ends) = (s.steps(20, 10, 3), s.steps(18, 12, 6));
    let lump = s.steps(1, 3, 10);
    let n = ROWS / lump;
    let [deep, rise] = SEAT.map(|v| v * lump as f32);
    s.block(EARTH, [0., 0., 2. * STRAIGHT, 2. * TRACK + 1.], 0., 0.62);
    for x in [-STRAIGHT, STRAIGHT] {
        s.turn(EARTH, [x, 0.], &[(TRACK + 0.5, 0.), (TRACK + 0.5, 0.63)]);
    }
    let base = 1.7;
    let stone = if whole { ASHLAR } else { WORN };
    s.with_finish(Finish::Stone, |s| {
        let lap = |r: f32| track(r, side, ends);
        let mut from = 0.;
        for i in 0..n {
            let r = TRACK + deep * i as f32;
            let top = base + rise * (i + 1) as f32;
            let (inner, outer) = (lap(r), lap(r + deep));
            let count = inner.len();
            for k in 0..count {
                let j = (k + 1) % count;
                // Rows here and there have slipped, and grass grows in them.
                let slip = if !whole && s.full() && spread(i * 61 + k * 7) > 0.88 {
                    0.6 * rise
                } else {
                    0.
                };
                let c = if slip > 0. { SCRUB } else { stone };
                let y = top - slip;
                let part = s.m.part(c);
                let quad = [
                    point(inner[k], y),
                    point(inner[j], y),
                    point(outer[j], y),
                    point(outer[k], y),
                ];
                face(part, &quad, Vec3::Y);
                let riser = [
                    point(inner[k], from),
                    point(inner[j], from),
                    point(inner[j], y),
                    point(inner[k], y),
                ];
                let mid = (inner[k] + inner[j] - outer[k] - outer[j]) * 0.5;
                face(part, &riser, point(mid, 0.));
            }
            from = top - rise;
        }
        // The outer wall, and the bank it holds.
        let r = TRACK + deep * n as f32;
        let top = base + rise * n as f32;
        let (inner, outer) = (lap(r), lap(r + 1.3));
        for k in 0..inner.len() {
            let j = (k + 1) % inner.len();
            let h = if whole {
                top + 1.
            } else {
                top + 0.6 * spread(k)
            };
            let c = if whole { ASHLAR } else { RUBBLE };
            let out = point(outer[k] + outer[j] - inner[k] - inner[j], 0.);
            let lay = |p: Vec2, y: f32| point(p, y);
            let part = s.m.part(c);
            let skin = [
                lay(outer[k], 0.),
                lay(outer[j], 0.),
                lay(outer[j], h),
                lay(outer[k], h),
            ];
            face(part, &skin, out);
            let cap = [
                lay(inner[k], h),
                lay(inner[j], h),
                lay(outer[j], h),
                lay(outer[k], h),
            ];
            face(part, &cap, Vec3::Y);
            let back = [
                lay(inner[k], top - rise),
                lay(inner[j], top - rise),
                lay(inner[j], h),
                lay(inner[k], h),
            ];
            face(part, &back, -out);
        }
    });
    // Solid ground under the seats, five rows to a box.
    let groups = 6;
    let r_step = SEAT[0] * ROWS as f32 / groups as f32;
    for g in 0..groups {
        let r = TRACK + r_step * g as f32;
        let last = g + 1 == groups;
        let wide = r_step + if last { 1.3 } else { 0. };
        let ring = track(r + 0.5 * wide, 8, 14);
        let y = base + SEAT[1] * ROWS as f32 * (g as f32 + 0.6) / groups as f32;
        for k in 0..ring.len() {
            let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
            s.m.colliders.push(crate::models::Collider {
                shell: None,
                centre: point((a + b) * 0.5, 0.5 * y),
                yaw: -(b - a).to_angle(),
                half: Vec3::new(0.5 * (b - a).length() + 0.4, 0.5 * y, 0.5 * wide),
            });
        }
    }
    if s.phase == Some("arena") || s.phase == Some("dug") {
        // The east end walled off as an arena for beasts and fighters.
        let h = if whole { 3.2 } else { 1.8 };
        s.with_finish(Finish::Stone, |s| {
            for i in 0..12 {
                let at = |i: usize| {
                    let a = PI * (0.5 + i as f32 / 12.);
                    Vec2::new(STRAIGHT - 6., 0.) + Vec2::from_angle(a) * (TRACK - 0.3)
                };
                if whole || spread(i) > 0.25 {
                    segment(&mut s.m, RUBBLE, at(i), at(i + 1), 0., h, 1.2);
                }
            }
        });
    }
}

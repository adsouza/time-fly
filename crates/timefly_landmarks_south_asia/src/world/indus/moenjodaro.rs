//! Moenjodaro's citadel mound: the Great Bath in its court of brick piers, the hall called the
//! granary, and the stupa raised on the ruins two thousand years later. `+x` runs east.
use super::*;

/// The mound's half length and width, and the height of its brick platform.
const HALF: [f32; 2] = [88., 112.];
const TOP: f32 = 6.;
/// The tank: its middle, its size across and along, and its depth.
const TANK: [f32; 4] = [-16., 4., 7., 12.];
const DEEP: f32 = 2.4;
const BATH: [f32; 4] = [-16., 4., 33., 49.];
const GRANARY: [f32; 4] = [-60., 14., 27., 50.];
const COLLEGE: [f32; 4] = [24., -32., 26., 62.];
const HALL: [f32; 4] = [-4., 76., 28., 28.];
const STUPA: Vec2 = Vec2::new(54., 30.);
const PITCH: Colour = [54, 48, 46];
const SILT: Colour = [184, 156, 122];

pub(super) fn citadel(s: &mut Site) {
    match s.phase.unwrap_or("dug") {
        "city" => {
            base(s, BAKED, true);
            tank(s, true);
            bath(s);
            granary(s);
            halls(s);
            for at in [
                [-60., -72., 48., 64.],
                [56., 78., 56., 58.],
                [58., -78., 48., 56.],
                [-58., 80., 48., 48.],
                [58., 8., 46., 60.],
                [-4., -76., 52., 60.],
            ] {
                s.dwellings(at, TOP, 15., 5., [BAKED, OLD_BRICK]);
            }
        }
        "dug" => {
            base(s, SILT, false);
            tank(s, false);
            walls_left(s, 1.7);
            shrine(s, false);
            for (i, at) in [[58., -70., 50., 60.], [56., 84., 50., 44.]]
                .into_iter()
                .enumerate()
            {
                s.rooms_left(OLD_BRICK, at, [6 + i, 7], 0.9, [TOP, 1.3]);
            }
        }
        phase => {
            base(s, SILT, false);
            s.block(SILT, TANK, TOP - DEEP, TOP);
            let shrub = s.steps(40, 20, 8);
            for i in 0..shrub {
                let p = Vec2::new(
                    150. * (spread(i * 3 + 2) - 0.5),
                    190. * (spread(i * 5 + 7) - 0.5),
                );
                if p.distance(STUPA) > 34. {
                    s.taper(
                        OLD_BRICK,
                        [p.x, p.y, 9., 5.],
                        TOP - 0.1,
                        TOP + 1. + spread(i),
                        [5., 2.],
                    );
                }
            }
            if phase != "mound" {
                shrine(s, phase == "stupa");
            }
        }
    }
}

/// The platform of brick, or the worn mound it became, with the tank's hole through its top.
fn base(s: &mut Site, c: Colour, fresh: bool) {
    let at = [0., 0., 2. * HALF[0], 2. * HALF[1]];
    if fresh {
        s.slab_round(c, at, &[TANK], 0., TOP);
        s.block(c, [TANK[0], TANK[1], TANK[2], TANK[3]], 0., TOP - DEEP);
        for x in [-1., 1.] {
            for z in [-0.96, -0.32, 0.32, 0.96] {
                let p = [x * (HALF[0] - 2.), z * (HALF[1] - 4.)];
                s.taper(c, [p[0], p[1], 9., 9.], 0., TOP + 2.4, [7.6, 7.6]);
            }
        }
        s.climb(
            OLD_BRICK,
            Vec3::new(8., 0., HALF[1] + 9.),
            Vec3::new(8., TOP, HALF[1]),
            7.,
            0.,
        );
        return;
    }
    // Long slopes of fallen brick round a flat middle.
    let slope = 22.;
    let inner = [at[2] - 2. * slope, at[3] - 2. * slope];
    let core = [0., 0., inner[0], inner[1]];
    s.slab_round(c, core, &[TANK], 0., TOP);
    s.block(c, TANK, 0., TOP - DEEP);
    let n = s.steps(8, 4, 2);
    for i in 0..n {
        let t = i as f32 / n as f32;
        let grow = slope * (1. - t);
        let (lo, hi) = (TOP * t, TOP * (t + 1. / n as f32));
        let ring = [0., 0., inner[0] + 2. * grow, inner[1] + 2. * grow];
        s.slab_round(c, ring, &[core], lo * 0.98, hi - 0.05);
    }
}

fn tank(s: &mut Site, fresh: bool) {
    let [x, z, l, w] = TANK;
    let floor = TOP - DEEP;
    for side in [-1., 1.] {
        // Wide steps down at each end to a ledge.
        let from = Vec3::new(x, floor + 0.4, z + side * (0.5 * w - 2.6));
        let to = Vec3::new(x, TOP, z + side * 0.5 * w);
        s.climb(BAKED, from, to, 0.6 * l, floor);
        let lip = [x + side * (0.5 * l + 0.35), z, 0.7, w + 1.4];
        s.block(if fresh { PITCH } else { BAKED }, lip, TOP, TOP + 0.12);
    }
    if fresh {
        s.block(POOL, TANK, floor + 1.4, floor + 1.6);
    } else {
        s.block(BAKED, TANK, floor, floor + 0.1);
    }
}

/// Brick piers and rooms under flat roofs, round a court open over the tank.
fn bath(s: &mut Site) {
    let [x, z, l, w] = BATH;
    let (eaves, wide) = (TOP + 4.2, 16.);
    let court = [x, z, wide, 24.];
    let doors = [[0., 0.], [1.6, 2.4], [1.6, 2.4], [3., 2.6]];
    s.room(BAKED, BATH, 1.4, [TOP, eaves], doors);
    let n = 7;
    for i in 0..n {
        let v = z + (court[3] + 1.4) * (i as f32 / (n - 1) as f32 - 0.5);
        for side in [-1., 1.] {
            let u = x + side * 0.5 * (wide + 1.4);
            s.block(BAKED, [u, v, 1.4, 1.5], TOP, eaves);
        }
    }
    for side in [-1., 1.] {
        for i in 0..3 {
            let u = x + 5. * (i as f32 - 1.);
            s.block(
                BAKED,
                [u, z + side * 0.5 * (court[3] + 1.4), 1.4, 1.4],
                TOP,
                eaves,
            );
        }
    }
    s.slab_round(TIMBER, BATH, &[court], eaves, eaves + 0.4);
    // The roof opens to a second storey over the eastern rooms.
    let upper = [x + 0.5 * l - 3.8, z, 7.2, w - 4.];
    s.block(OLD_BRICK, upper, eaves + 0.4, eaves + 3.4);
}

fn granary(s: &mut Site) {
    let [x, z, l, w] = GRANARY;
    for i in 0..3 {
        for j in 0..9 {
            let p = [x + 8.8 * (i as f32 - 1.), z + 5.5 * (j as f32 - 4.)];
            s.block(BAKED, [p[0], p[1], 7.4, 4.5], TOP, TOP + 1.6);
        }
    }
    let lo = TOP + 1.6;
    s.block(TIMBER, [x, z, l - 1., w - 1.], lo, lo + 0.4);
    s.block(TIMBER, [x, z, l - 3., w - 3.], lo + 0.4, lo + 5.);
    s.block(MUD, [x, z, l, w], lo + 5., lo + 5.5);
}

fn halls(s: &mut Site) {
    let doors = [[1.4, 2.2], [1.4, 2.2], [0., 0.], [1.4, 2.2]];
    s.room(BAKED, COLLEGE, 1.6, [TOP, TOP + 6.4], doors);
    let court = [COLLEGE[0], COLLEGE[1] + 6., 10., 11.];
    s.slab_round(OLD_BRICK, COLLEGE, &[court], TOP + 6.4, TOP + 6.9);
    let [x, z, l, w] = HALL;
    for i in 0..5 {
        for j in 0..4 {
            let p = [x + 5.6 * (i as f32 - 2.), z + 6.6 * (j as f32 - 1.5)];
            s.block(BAKED, [p[0], p[1], 1.5, 0.9], TOP, TOP + 4.);
        }
    }
    s.block(TIMBER, [x, z, l, w], TOP + 4., TOP + 4.5);
}

/// The rooms as they were dug, down to a metre or two of wall.
fn walls_left(s: &mut Site, mean: f32) {
    let [x, z, l, w] = BATH;
    let ring = |s: &mut Site, l: f32, w: f32, t: f32, high: f32| {
        for side in [-1., 1.] {
            s.broken(BAKED, [x + side * 0.5 * (l - t), z, t, w], TOP, high);
            s.broken(BAKED, [x, z + side * 0.5 * (w - t), l, t], TOP, high);
        }
    };
    ring(s, l, w, 1.6, mean);
    for i in 0..7 {
        let v = z + 25.4 * (i as f32 / 6. - 0.5);
        for side in [-1., 1.] {
            let high = TOP + 1.2 + 0.7 * spread(i * 3 + side as usize);
            s.block(BAKED, [x + side * 8.7, v, 1.4, 1.5], TOP, high);
        }
    }
    s.rooms_left(BAKED, [x + 13., z, 6., w - 6.], [1, 7], 0.8, [TOP, mean]);
    let [x, z, ..] = GRANARY;
    for i in 0..27 {
        let p = [
            x + 8.8 * ((i / 9) as f32 - 1.),
            z + 5.5 * ((i % 9) as f32 - 4.),
        ];
        let high = TOP + 0.9 + 0.7 * spread(i);
        s.block(OLD_BRICK, [p[0], p[1], 7.4, 4.5], TOP, high);
    }
    s.rooms_left(BAKED, COLLEGE, [4, 9], 1.1, [TOP, mean]);
    s.rooms_left(OLD_BRICK, HALL, [2, 2], 1., [TOP, 1.3]);
}

/// The stupa on its terrace over the highest ruins, whole or worn to a stump of mud brick.
fn shrine(s: &mut Site, whole: bool) {
    let Vec2 { x, y: z } = STUPA;
    let high = TOP + 5.;
    let court = if whole { EARTH } else { SILT };
    s.taper(court, [x, z, 62., 62.], TOP - 0.1, high, [40., 40.]);
    let n = s.steps(20, 12, 8);
    if whole {
        s.block(BAKED, [x, z, 22., 18.], high, high + 2.);
        s.climb(
            BAKED,
            Vec3::new(x + 15., high, z),
            Vec3::new(x + 11., high + 2., z),
            4.,
            high,
        );
        let lo = high + 2.;
        let dome = [
            (7.6, lo),
            (7.6, lo + 2.6),
            (7., lo + 5.2),
            (4.6, lo + 7.6),
            (1.6, lo + 8.6),
        ];
        s.post(LIME, STUPA, &dome, n);
        s.block(LIME, [x, z, 2.4, 2.4], lo + 8.5, lo + 9.8);
        for i in 0..3 {
            let y = lo + 10.3 + i as f32;
            s.post(
                GOLD,
                STUPA,
                &[(1.7 - 0.4 * i as f32, y), (0.2, y + 0.45)],
                8,
            );
        }
        s.beam(
            GOLD,
            Vec3::new(x, lo + 9.8, z),
            Vec3::new(x, lo + 13.2, z),
            0.12,
        );
        for side in [-1., 1.] {
            for i in 0..6 {
                let u = 5.8 * (i as f32 - 2.5);
                s.block(
                    OLD_BRICK,
                    [x + u, z + side * 17.4, 4.9, 4.4],
                    high,
                    high + 3.2,
                );
                s.block(
                    OLD_BRICK,
                    [x - 17.4, z + u * side, 4.4, 4.9],
                    high,
                    high + 3.2,
                );
            }
        }
        return;
    }
    let lo = high;
    s.taper(SILT, [x, z, 26., 24.], lo, lo + 2.2, [16., 15.]);
    let worn = [
        (6.6, lo + 2.2),
        (6.4, lo + 5.4),
        (6.9, lo + 5.8),
        (6.2, lo + 6.6),
        (0., lo + 6.8),
    ];
    s.post(OLD_BRICK, STUPA, &worn, n);
    s.rooms_left(OLD_BRICK, [x, z + 17., 34., 5.], [6, 1], 0.8, [lo, 1.4]);
    s.rooms_left(OLD_BRICK, [x - 17., z, 5., 28.], [1, 5], 0.8, [lo, 1.4]);
}

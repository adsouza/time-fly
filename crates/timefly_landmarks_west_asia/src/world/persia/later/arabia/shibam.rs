//! Shibam in the Wadi Hadhramaut: some 450 towers of mud brick, five to eight floors high, packed
//! behind a wall on a low mound so that they stood above the floods. Most were built after the
//! flood of 1532. The upper floors are washed white against the rain.
//!
//! `+x` is east, `+z` south, where the gate looks over the valley.
use super::shibam_houses::{HOUSES, WALL};
use super::*;

/// The mound the town stands on.
const MOUND: f32 = 3.2;
const MUDS: [Colour; 3] = [[176, 138, 98], [184, 148, 106], [168, 132, 94]];

pub(super) fn town(s: &mut Site) {
    let wall: Vec<Vec2> = WALL.iter().map(|&p| Vec2::from(p)).collect();
    s.polygon(DUST, &wall, 0., MOUND);
    for (i, &a) in wall.iter().enumerate() {
        let b = wall[(i + 1) % wall.len()];
        if a.x * b.x < 0. && a.y > 0. {
            gate(s, a, b);
            continue;
        }
        rampart(s, a, b);
    }
    for (i, &[x, z, l, w, turn]) in HOUSES.iter().enumerate() {
        let [x, z, l, w] = [x, z, l, w].map(|v| 0.1 * f32::from(v));
        s.placed(Vec2::new(x, z), f32::from(turn).to_radians(), |s| {
            tower(s, [l, w], i);
        });
    }
    mosque(s);
    for i in 0..s.steps(16, 8, 0) {
        let x = -150. + 20. * i as f32;
        if x.abs() > 14. {
            palm(
                s,
                Vec2::new(x, 128. + 6. * spread(i)),
                0.3,
                7. + 3. * spread(i * 3),
            );
        }
    }
}

fn rampart(s: &mut Site, a: Vec2, b: Vec2) {
    let way = b - a;
    s.placed(0.5 * (a + b), way.y.atan2(way.x), |s| {
        let l = way.length() + 0.8;
        s.taper(CLAY, [0., 0., l, 1.6], 0., MOUND + 3.6, [l, 0.8]);
    });
}

/// Two white towers and an arch between them.
fn gate(s: &mut Site, a: Vec2, b: Vec2) {
    let mid = Vec2::new(0., a.lerp(b, a.x / (a.x - b.x)).y);
    rampart(s, a, Vec2::new(7. * a.x.signum(), mid.y));
    rampart(s, Vec2::new(7. * b.x.signum(), mid.y), b);
    s.with_finish(Finish::Plaster, |s| {
        for side in [-1., 1.] {
            let at = [mid.x + side * 5.4, mid.y, 4.6, 5.];
            s.taper(GYPSUM, at, 0., MOUND + 8.4, [4., 4.4]);
        }
        s.bay(GYPSUM, mid, 0., [4.6, 6.4, MOUND + 6.4], [2., 3.], true);
    });
    let (a, b) = (point(mid + Vec2::Y * 9., 0.), point(mid, MOUND + 0.2));
    s.climb(DUST, a, b, 4.2, 0.);
}

/// One house, a tower that leans in a little on every side.
fn tower(s: &mut Site, [l, w]: [f32; 2], seed: usize) {
    let r = spread(seed * 7);
    let small = (l * w).min(140.) / 140.;
    let floors = 3 + (4.4 * small.sqrt() + 1.4 * r) as usize;
    let h = 3.4 * floors as f32;
    let lean = 0.12;
    let white = spread(seed * 11);
    // How much of the top is washed white.
    let from = if white > 0.72 {
        h - 6.4
    } else if white > 0.3 {
        h - 3.2
    } else {
        h - 0.9
    };
    let at = |y: f32| [l * (1. - lean * y / h), w * (1. - lean * y / h)];
    let mud = MUDS[seed % 3];
    let mid = at(from);
    s.taper(mud, [0., 0., l, w], MOUND - 0.2, MOUND + from, mid);
    s.taper(
        GYPSUM,
        [0., 0., mid[0], mid[1]],
        MOUND + from,
        MOUND + h,
        at(h),
    );
    if !s.near() {
        return;
    }
    let shown = s.steps(4, 1, 0);
    sides([l, w], h, lean, |i, out, long, far| {
        // Neighbours hide the sides of the smallest houses.
        if long < 4.6 {
            return;
        }
        let n = if long > 8. { 3 } else { 2 };
        for f in 0..shown.min(floors - 1) {
            let y = h - 2.6 - 3.4 * f as f32;
            for k in 0..n {
                let u = long * 0.86 * ((k as f32 + 0.5) / n as f32 - 0.5);
                if s.full() {
                    let p = point(out * far(y) + out.perp() * u, MOUND + y);
                    pane(s, NIGHT, p, out, [0.8, 1.3]);
                }
            }
            if !s.full() && i < 2 {
                pane(
                    s,
                    [120, 96, 72],
                    point(out * far(y), MOUND + y),
                    out,
                    [0.6 * long, 1.2],
                );
            }
        }
    });
}

/// The Friday mosque, low and white, in the open middle of the town.
fn mosque(s: &mut Site) {
    let [x, z] = [-44., 23.];
    s.with_finish(Finish::Plaster, |s| {
        let court = [x, z + 3., 15., 14.];
        ring(
            s,
            GYPSUM,
            [x, z, 36., 35.],
            court,
            [MOUND - 0.2, MOUND + 5.6],
        );
        s.teeth(GYPSUM, [x, z, 36., 35.], MOUND + 5.6, 1.6);
        for side in [-1., 1.] {
            let ends = [-6.6, 6.6].map(|u| Vec2::new(x + u, z + 3. + side * 7.));
            s.blind(
                NIGHT,
                ends,
                Vec2::new(0., -side),
                4,
                [MOUND + 0.2, 2.2, 3.6],
            );
        }
        let p = Vec2::new(x + 12., z - 12.);
        s.post(
            GYPSUM,
            p,
            &[
                (2.3, MOUND),
                (1.7, MOUND + 17.),
                (2.1, MOUND + 17.6),
                (2.1, MOUND + 18.4),
            ],
            s.steps(12, 8, 5),
        );
        s.onion(GYPSUM, p, MOUND + 18.4, [1.5, 2.6], 0.1);
    });
}

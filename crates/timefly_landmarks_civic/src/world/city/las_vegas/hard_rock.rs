//! The Hard Rock (2026), whose guitar tower stands where The Mirage (1989) had its volcano; The
//! Mirage's own tower, of three wings, stays (<https://en.wikipedia.org/wiki/Hard_Rock_Las_Vegas>,
//! <https://en.wikipedia.org/wiki/The_Mirage>).
use super::plans::{Plan, Windows};
use super::*;
use timefly_landmarks_kit::parts::outline_colliders;

const STUCCO: Colour = [232, 228, 218];
/// The Mirage's windows were gilt.
const GILT: Colour = [176, 134, 62];
const AZURE: Colour = [58, 96, 132];
const FLOOR: Colour = [150, 170, 186];
const STRING: Colour = [236, 238, 240];
const SHEATHING: Colour = [158, 146, 112];
const LAVA_ROCK: Colour = [98, 80, 68];
const PALM: Colour = [58, 92, 50];
/// 660 feet.
const TOP: f32 = 201.;
const FLOORS: usize = 42;
/// The guitar's middle, and half its depth.
const GUITAR: [f32; 2] = [134., 9.];
const HALF_DEEP: f32 = 11.;

/// The guitar's half width at `t` of its height: a broad lower bout, a waist, a narrower upper
/// bout and the shoulders.
fn half_width(t: f32) -> f32 {
    const BODY: [(f32, f32); 10] = [
        (0., 36.),
        (0.1, 44.),
        (0.24, 47.5),
        (0.38, 44.5),
        (0.52, 36.5),
        (0.62, 33.5),
        (0.74, 36.),
        (0.85, 38.),
        (0.94, 34.),
        (1., 25.),
    ];
    let i = BODY.iter().rposition(|&(at, _)| at <= t).unwrap_or(0);
    let i = i.min(BODY.len() - 2);
    let [(t0, a), (t1, b)] = [BODY[i], BODY[i + 1]];
    let u = (t - t0) / (t1 - t0);
    a + (b - a) * u * u * (3. - 2. * u)
}

/// Two guitars back to back, a string's groove down the middle of each. In 2026 its lowest floors
/// still wait for their glass.
fn guitar(s: &mut Site) {
    let [x, z] = GUITAR;
    let rows = s.steps(FLOORS, FLOORS / 2, 10);
    let step = TOP / rows as f32;
    for i in 0..rows {
        let [lo, hi] = [i, i + 1].map(|k| k as f32 / rows as f32);
        let [a, b] = [half_width(lo), half_width(hi)];
        let [y0, y1] = [TOP * lo, TOP * hi];
        let glazed = y0 > 27.;
        let finish = if glazed { Finish::Glass } else { Finish::Matte };
        s.with_finish(finish, |s| {
            let part = s.m.part(if glazed { AZURE } else { SHEATHING });
            for side in [-1., 1.] {
                let front = z + side * HALF_DEEP;
                let pane =
                    [(-a, y0), (a, y0), (b, y1), (-b, y1)].map(|(u, y)| Vec3::new(x + u, y, front));
                face(part, &pane, Vec3::Z * side);
                let flank = [(a, y0, -1.), (a, y0, 1.), (b, y1, 1.), (b, y1, -1.)]
                    .map(|(u, y, w)| Vec3::new(x + side * u, y, z + w * HALF_DEEP));
                face(part, &flank, Vec3::X * side);
            }
        });
        let wide = a.max(b);
        let floor = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
            .map(|(u, w)| Vec2::new(x + u * wide, z + w * HALF_DEEP));
        outline_colliders(&mut s.m, &floor, y0, y1);
        if s.near() {
            // A floor's edge.
            s.block(
                FLOOR,
                [x, z, 2. * b + 0.5, 2. * HALF_DEEP + 0.5],
                y1 - 0.14 * step,
                y1,
            );
        }
    }
    s.block(
        FLOOR,
        [x, z, 2. * half_width(1.) + 0.4, 2. * HALF_DEEP + 0.4],
        TOP - 1.,
        TOP,
    );
    if !s.near() {
        return;
    }
    for side in [-1., 1.] {
        let front = z + side * (HALF_DEEP + 0.5);
        // The bridge, and the six strings up from it.
        s.block(STRING, [x, front, 17., 1.], 46., 49.);
        for k in 0..6 {
            let u = 2.4 * (k as f32 - 2.5);
            s.block(STRING, [x + u, front, 0.5, 0.7], 49., TOP - 0.2);
        }
    }
}

/// The Mirage's volcano in its lagoon: a waterfall by day, fire by night.
fn volcano(s: &mut Site) {
    let [x, z] = GUITAR;
    let lagoon = (0..28)
        .map(|i| {
            let wave = 1. + 0.1 * (i as f32 * 1.35).sin();
            Vec2::new(x - 2., z + 4.) + radial(i, 28) * Vec2::new(42., 48.) * wave
        })
        .collect::<Vec<_>>();
    s.lake_on(WATER, &lagoon, 0.62);
    s.turn(
        LAVA_ROCK,
        [x - 8., z],
        &[
            (19., 0.),
            (17., 3.5),
            (11., 8.),
            (6.5, 14.),
            (4., 16.5),
            (2.4, 15.),
        ],
    );
    if !s.near() {
        return;
    }
    for i in 0..s.steps(40, 20, 0) {
        let a = i as f32 * 2.399_963;
        let p = Vec2::new(x - 8., z) + Vec2::from_angle(a) * (21. + (i * 7 % 5) as f32);
        let top = 7. + (i * 5 % 6) as f32;
        s.rod(LAVA_ROCK, point(p, 0.), point(p, top), 0.2);
        s.turn(
            PALM,
            [p.x, p.y],
            &[
                (0.2, top - 0.6),
                (2.1, top - 0.2),
                (1.2, top + 0.7),
                (0., top + 1.1),
            ],
        );
    }
}

/// The resort as it is, or The Mirage where the phase says "mirage".
pub(super) fn build(s: &mut Site) {
    let plan = Plan::of("hard-rock");
    let podium = plan.rings("podium").collect::<Vec<_>>();
    for ring in &podium {
        s.raised(STUCCO, ring, [0., 12.]);
    }
    let tower = plan.ring("tower");
    let windows = Windows {
        pane: GILT,
        storey: 3.1,
        bay: 4.2,
        share: [0.86, 0.5],
    };
    // The podium is mapped round the tower's foot.
    s.raised(STUCCO, &tower, [0., 12.]);
    s.tower_on(STUCCO, &tower, [12., 96.], windows);
    s.raised(STUCCO, &tower, [96., 102.]);
    if s.near() {
        s.cornice_on(STUCCO, &podium, [11.2, 12.8], 0.7);
        s.band_on(STUCCO, &tower, [95.4, 96.8], 0.8);
    }
    if s.phase == Some("mirage") {
        volcano(s);
    } else {
        guitar(s);
    }
}

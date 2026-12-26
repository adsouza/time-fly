//! St Paul's in Macao: the biggest church in the east when it was built, and since the fire of
//! 1835 a stone front with the sky in its windows. `+z` looks down the steps, to the south.
use super::super::super::anatolia::arch;
use super::*;

const FACE: Colour = [192, 180, 156];
const DARK_STONE: Colour = [160, 148, 126];
const EARTH: Colour = [176, 150, 116];
/// The top of the hill the church stands on.
const HILL: f32 = LOW + 9.;
/// Where the front stands.
const FRONT: f32 = 5.;

pub(super) fn church(s: &mut Site) {
    s.block(YARD, [0., 0., 64., 116.], 0., LOW);
    s.block(EARTH, [0., -24., 50., 66.], 0., HILL - 0.3);
    s.block(STONE, [0., -24., 49., 65.], HILL - 0.35, HILL);
    // 68 steps in flights, with walls beside them.
    let z = [9., 20., 23., 34., 37., 48.];
    for i in 0..3 {
        let lift = |k: usize| HILL - (HILL - LOW) * k as f32 / 3.;
        let (top, foot) = (z[2 * i], z[2 * i + 1]);
        let (hi, lo) = (lift(i), lift(i + 1));
        if i < 2 {
            s.block(STONE, [0., foot + 1.5, 25., 3.], 0., lo);
        }
        s.climb(
            STONE,
            Vec3::new(0., lo.max(LOW), foot),
            Vec3::new(0., hi, top),
            25.,
            0.,
        );
        for side in [-1., 1.] {
            s.block(
                FACE,
                [side * 13.2, 0.5 * (top + foot) + 1., 1.4, foot - top + 3.],
                0.,
                hi + 0.6,
            );
        }
        s.tree(Vec2::new(18., foot - 4.), LOW - 0.1, 8.);
    }
    front(s);
    if s.phase == Some("church") {
        nave(s);
    } else {
        // Where the walls were; the crypt is under the far end.
        for x in [-11., 11.] {
            s.block(EARTH, [x, -23., 1.4, 52.], HILL - 0.3, HILL + 0.7);
        }
        s.block(EARTH, [0., -50., 23.4, 1.4], HILL - 0.3, HILL + 0.7);
        s.block(DARK_STONE, [0., -46., 20., 6.], HILL - 0.3, HILL + 0.35);
    }
    for (x, z) in [
        (-21., -10.),
        (-22., -32.),
        (21., -24.),
        (22., -46.),
        (-20., -50.),
    ] {
        s.tree(Vec2::new(x, z), HILL - 0.1, 9.);
    }
}

/// The front, a stone sermon in five storeys: every opening in it goes right through.
fn front(s: &mut Site) {
    let deep = 2.6;
    // Width, foot and top of each storey, and its openings: across, width, sill and head.
    type Row = (f32, [f32; 2], &'static [[f32; 4]]);
    let rows: [Row; 3] = [
        (
            23.,
            [0., 7.4],
            &[[-7.2, 2.4, 0., 5.], [0., 3.2, 0., 6.], [7.2, 2.4, 0., 5.]],
        ),
        (
            23.,
            [7.9, 14.2],
            &[
                [-7.2, 2., 1.2, 4.6],
                [0., 2., 1.2, 4.6],
                [7.2, 2., 1.2, 4.6],
            ],
        ),
        (15.4, [14.7, 19.4], &[]),
    ];
    for (i, (w, [lo, hi], holes)) in rows.into_iter().enumerate() {
        let (lo, hi) = (HILL + lo, HILL + hi);
        let mut from = -0.5 * w;
        for &[x, span, sill, head] in holes {
            let (a, b) = (x - 0.5 * span, x + 0.5 * span);
            s.block(FACE, [0.5 * (from + a), FRONT, a - from, deep], lo, hi);
            s.block(FACE, [x, FRONT, span, deep], lo + head, hi);
            if sill > 0. {
                s.block(FACE, [x, FRONT, span, deep], lo, lo + sill);
            }
            from = b;
        }
        s.block(
            FACE,
            [0.5 * (from + 0.5 * w), FRONT, 0.5 * w - from, deep],
            lo,
            hi,
        );
        s.block(DARK_STONE, [0., FRONT, w + 1.4, deep + 1.4], hi, hi + 0.5);
        // Columns in pairs, ten to a row below and fewer above.
        let across: &[f32] = if i < 2 {
            &[-10.6, -9.2, -5.2, -3.4, -2.3, 2.3, 3.4, 5.2, 9.2, 10.6]
        } else {
            &[-6.6, -4.4, -2., 2., 4.4, 6.6]
        };
        for &x in across {
            let p = Vec2::new(x, FRONT + 0.5 * deep + 0.3);
            s.post(DARK_STONE, p, &[(0.34, lo), (0.3, hi)], s.steps(8, 6, 4));
        }
    }
    // The storey with the Virgin, scrolls at its shoulders, then the dove under a gable.
    let base = HILL + 19.9;
    for side in [-1., 1.] {
        for (out, w, h) in [(8.6, 2., 1.6), (10.2, 1.4, 0.9)] {
            s.block(
                FACE,
                [side * out, FRONT, w, 1.6],
                HILL + 14.7,
                HILL + 14.7 + 1.9 * h,
            );
        }
        for (x, h) in [(11.2, 14.7), (7., 19.9)] {
            let p = Vec2::new(side * x, FRONT);
            let y = HILL + h;
            s.post(
                DARK_STONE,
                p,
                &[(0.5, y), (0.2, y + 1.8), (0.4, y + 2.2), (0., y + 2.7)],
                6,
            );
        }
    }
    s.block(FACE, [0., FRONT, 8.6, 2.2], base, base + 2.4);
    let gable = [[-5., 2.4], [5., 2.4], [0., 5.2]].map(Vec2::from);
    for way in [Vec2::Y, Vec2::NEG_Y] {
        s.relief(FACE, Vec3::new(0., base, FRONT), way, &gable, 1.1);
    }
    s.m.collide(Vec3::new(0., base + 3.6, FRONT), Vec3::new(5., 2.4, 2.2));
    s.block(DARK_STONE, [0., FRONT, 0.3, 0.3], base + 5., base + 7.);
    s.block(DARK_STONE, [0., FRONT, 1.3, 0.3], base + 6., base + 6.3);
    if s.near() {
        // Bronze saints in their niches.
        let niche = arch(1.5, 3., false, 4);
        for (x, y) in [(-4.3, 9.), (4.3, 9.), (-9.9, 9.), (9.9, 9.), (0., 15.4)] {
            let at = Vec3::new(x, HILL + y, FRONT + 0.5 * deep);
            s.relief(DARK_STONE, at, Vec2::Y, &niche, 0.08);
            let p = Vec2::new(x, FRONT + 0.5 * deep + 0.3);
            let y = HILL + y;
            s.post(
                [84, 98, 88],
                p,
                &[(0.4, y), (0.3, y + 1.5), (0.18, y + 2.), (0., y + 2.2)],
                6,
            );
        }
    }
}

/// The church behind it, of earth and wood, which is why nothing is left.
fn nave(s: &mut Site) {
    let (z, long) = (-23.5, 54.);
    for x in [-10.6, 10.6] {
        s.block(EARTH, [x, z, 1.4, long], HILL - 0.3, HILL + 12.);
        if s.near() {
            for k in 0..6 {
                let at = Vec3::new(x + 0.7 * x.signum(), HILL + 5., z - 21. + 8.4 * k as f32);
                s.relief(
                    SHADE,
                    at,
                    Vec2::X * x.signum(),
                    &arch(1.8, 4., false, 4),
                    0.08,
                );
            }
        }
    }
    s.block(
        EARTH,
        [0., z - 0.5 * long, 22.6, 1.4],
        HILL - 0.3,
        HILL + 12.,
    );
    s.placed(Vec2::new(0., z), 0.5 * PI, |s| {
        s.with_finish(Finish::RoofTile, |s| {
            s.gable([158, 92, 66], [0., 0., long + 1., 24.6], HILL + 12., 6.);
        });
    });
    // The bell tower at its side.
    s.block(EARTH, [-15., -6., 6.4, 6.4], HILL - 0.3, HILL + 17.);
    s.taper(
        [158, 92, 66],
        [-15., -6., 7.4, 7.4],
        HILL + 17.,
        HILL + 20.,
        [0.3, 0.3],
    );
}

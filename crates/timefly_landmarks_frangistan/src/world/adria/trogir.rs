//! The Cathedral of St Lawrence in Trogir: a broad church of 1213 with a deep porch, Radovan's carved door
//! and one bell tower, each of whose floors is in the taste of another century. `+x` is east.
use super::*;

const HALF: f32 = 11.4;
const AISLE: f32 = 10.;
const NAVE: f32 = 16.;

pub(super) fn cathedral(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(FLAGS, [0., 1., 56., 38.], 0., 0.62);
    s.with_finish(Finish::Stone, |s| {
        s.block(STONE, [2.4, 0., 28., 2. * HALF], 0., AISLE);
        s.block(STONE, [2.4, 0., 28., 9.4], AISLE - 0.1, NAVE);
        for (z, r, high) in [(0., 4.2, 12.6), (-7.6, 2.7, 8.4), (7.6, 2.7, 8.4)] {
            let p = Vec2::new(16.2, z);
            s.post(STONE, p, &[(r, 0.), (r, high)], s.steps(16, 12, 8));
            s.steep(
                TILES,
                p,
                [r + 0.4, high - 0.05, high + 0.4 * r],
                s.steps(16, 12, 8),
            );
            for v in arc([-0.9, 0.9], 2) {
                s.light(
                    PANE,
                    point(p + v * r, 0.4 * high),
                    v,
                    [0.6, 0.3 * high],
                    false,
                );
            }
        }
    });
    // Flat terraces over the aisles, as in Apulia, and a low roof over the nave.
    s.block(SHADE, [2.4, 0., 28.6, 2. * HALF + 0.6], AISLE, AISLE + 0.3);
    s.ridged(TILES, [2.4, 0., 28.8, 10.6], NAVE, 2.8);
    for side in [-1., 1.] {
        let v = Vec2::new(0., side);
        for x in bays(26., 6) {
            let foot = [2.4 + x + 2.1, side * (HALF + 0.12), 0.7, 0.5];
            s.block(PALE, foot, 0., AISLE - 0.6);
            s.light(
                PANE,
                Vec3::new(2.4 + x, 4., side * HALF),
                v,
                [0.8, 2.8],
                false,
            );
            s.light(
                PANE,
                Vec3::new(2.4 + x, AISLE + 1.8, side * 4.7),
                v,
                [0.8, 2.4],
                false,
            );
        }
        // Little arches under the cornice.
        let ends = [-11.4, 16.2].map(|x| Vec2::new(x, side * (HALF + 0.05)));
        s.blind(SHADE, ends, v, s.steps(26, 13, 6), [AISLE - 1.3, 0.8, 0.9]);
    }
    let west = -11.6;
    s.light(
        PANE,
        Vec3::new(west, NAVE - 4.6, 0.),
        Vec2::NEG_X,
        [2.6, 2.6],
        false,
    );
    door(s, west);
    if phase == "first" {
        return;
    }
    porch(s, phase == "now", west);
    tower(s, phase == "now");
    if phase == "now" {
        // The small baptistery at the north end of the porch.
        s.block(PALE, [-15.4, -14.6, 7.6, 6.6], 0., 7.);
        s.ridged(SHADE, [-15.4, -14.6, 8., 7.], 7., 1.8);
        s.light(
            DARK,
            Vec3::new(-15.4, LOW, -11.2),
            Vec2::Y,
            [1.4, 2.6],
            false,
        );
    }
}

/// Radovan's door of 1240: arch within arch, and Adam and Eve on lions at the sides.
fn door(s: &mut Site, west: f32) {
    for (i, c) in [PALE, SHADE, PALE, DARK].into_iter().enumerate() {
        let k = i as f32;
        let at = Vec3::new(west - 0.06 - 0.05 * k, LOW, 0.);
        s.light(c, at, Vec2::NEG_X, [6. - 1.1 * k, 7.4 - 1. * k], false);
    }
    if !s.near() {
        return;
    }
    for side in [-1., 1.] {
        let p = Vec2::new(west - 0.9, side * 3.5);
        s.block(SHADE, [p.x, p.y, 1.8, 0.8], 2.4, 3.3);
        s.block(SHADE, [p.x - 0.8, p.y, 0.7, 0.7], 3., 4.);
        s.block(PALE, [p.x + 0.3, p.y, 1.2, 1.1], 0., 2.4);
        s.figure(PALE, p, 3.3, 1.7);
    }
}

/// The deep porch, with a terrace on it.
fn porch(s: &mut Site, now: bool, west: f32) {
    let top = 9.;
    let (x, w) = (west - 3.6, 7.2);
    for z in [-7.2, 0.] {
        s.placed(
            Vec2::new(x - 0.5 * w + 0.5, z),
            0.5 * std::f32::consts::PI,
            |s| {
                s.bay(
                    STONE,
                    Vec2::ZERO,
                    0.,
                    [5.2, top - 1.2, top],
                    [1.8, 1.],
                    true,
                );
            },
        );
    }
    s.block(STONE, [x, -11., w, 0.8], 0., top);
    s.block(STONE, [x, 0., w + 0.4, 2. * HALF], top - 0.5, top);
    if now {
        for z in bays(2. * HALF - 8., 9) {
            s.block(PALE, [x - 0.5 * w, z - 3.6, 0.25, 0.25], top, top + 0.9);
        }
        s.block(PALE, [x - 0.5 * w, -3.6, 0.35, 15.], top + 0.9, top + 1.1);
    }
}

/// The tower at the south-west corner: two Gothic floors, and a third by Trifun Bokanić.
fn tower(s: &mut Site, whole: bool) {
    let p = Vec2::new(-15.2, 7.6);
    let half = 3.9;
    let floors: &[(f32, f32, f32, bool)] = if whole {
        &[
            (9., 18.4, 1.6, true),
            (18.4, 28.4, 1., true),
            (28.4, 37.4, 1.9, false),
        ]
    } else {
        &[(9., 18.4, 1.6, true)]
    };
    s.with_finish(Finish::Stone, |s| {
        s.block(STONE, [p.x, p.y, 2. * half + 0.4, 2. * half + 0.4], 0., 9.);
    });
    let mut top = 9.;
    for &(lo, hi, wide, pointed) in floors {
        s.block(STONE, [p.x, p.y, 2. * half, 2. * half], lo, hi);
        s.block(
            PALE,
            [p.x, p.y, 2. * half + 0.9, 2. * half + 0.9],
            hi - 0.5,
            hi,
        );
        let n = if wide < 1.2 { 3. } else { 2. };
        s.louvres(
            p,
            half + 0.05,
            [n, wide, lo + 1.6, 0.66 * (hi - lo)],
            pointed,
        );
        for v in SIDES {
            let q = p + v * (half + 0.1);
            let across = v.perp() * 0.2;
            let post = q - across;
            s.block(PALE, [post.x, post.y, 0.3, 0.3], lo + 1.6, hi - 1.4);
        }
        top = hi;
    }
    if whole {
        s.post(TILES, p, &[(half, top - 0.05), (0.1, 46.2)], 8);
        s.block(PALE, [p.x, p.y, 2. * half, 2. * half], top - 0.2, top + 0.5);
        for (a, b) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            let q = p + 3.5 * Vec2::new(a, b);
            s.block(PALE, [q.x, q.y, 0.8, 0.8], top, top + 1.3);
            s.figure(PALE, q, top + 1.3, 2.2);
        }
        cross(s, p, 46., 1.2);
    } else {
        s.steep(TILES, p, [half + 0.6, top, top + 3.], 4);
    }
}

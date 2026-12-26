//! Po-i-Kalyan, the foot of the great one: the minaret of Bukhara, 1127, at which Genghis Khan is
//! said to have looked up and told his men to leave it; the mosque of 1515 that took the place of
//! the one he burned, and the school of Mir-i-Arab across the square.
//!
//! `+x` looks east from the mosque to the school. The three outlines are the mapped ones.
use super::*;

const MOSQUE: f32 = -56.6;
const SCHOOL: f32 = 84.1;
const TOWER: Vec2 = Vec2::new(14.5, 31.5);
/// The mosque's court and the height of its roof.
const COURT: [f32; 4] = [MOSQUE, 0., 77., 39.];
const ROOF: f32 = 10.5;

pub(super) fn square(s: &mut Site) {
    s.block(FLAGS, [0., 0., 243., 83.], 0., LOW);
    s.with_finish(Finish::Brick, |s| {
        tower(s);
        match s.phase {
            Some("minaret") => old_mosque(s, false),
            Some("burned") => old_mosque(s, true),
            Some("mosque") => mosque(s),
            _ => {
                mosque(s);
                school(s);
            }
        }
    });
}

fn tower(s: &mut Site) {
    let n = s.steps(28, 16, 8);
    s.post(FIRED, TOWER, &[(5.2, 0.), (5., 2.2)], n);
    banded(s, [BUFF, FIRED], TOWER, [(4.6, 2.2), (3.1, 36.4)], 13, n);
    s.post(TURQUOISE, TOWER, &[(3.24, 36.), (3.22, 36.9)], n);
    // The lantern: a ring of arches on a stepped collar.
    s.post(
        BUFF,
        TOWER,
        &[(3.1, 36.9), (3.5, 37.8), (4.1, 39.2), (4.1, 39.8)],
        n,
    );
    s.post(NIGHT, TOWER, &[(3., 39.8), (3., 43.2)], n);
    let posts = s.steps(16, 8, 0);
    for i in 0..posts {
        let p = TOWER + radial(i, posts) * 3.55;
        s.post(BUFF, p, &[(0.42, 39.8), (0.42, 43.2)], 5);
    }
    let cap = [
        (4.1, 43.2),
        (4.3, 44.1),
        (3., 44.5),
        (0.9, 45.),
        (0.6, 46.2),
        (0., 46.8),
    ];
    s.post(BUFF, TOWER, &cap, n);
}

fn old_mosque(s: &mut Site, burned: bool) {
    let (at, open) = ([MOSQUE + 6., 0., 106., 72.], [MOSQUE + 6., 0., 62., 36.]);
    if burned {
        s.block(SOOT, at, 0., LOW + 0.06);
        worn_room(s, SOOT, at, 2.4, [1.2, 6.], 3);
        worn_room(s, WORN, open, 1.6, [0.9, 3.], 11);
        return;
    }
    s.with_finish(Finish::Plaster, |s| {
        s.slab_round(ADOBE, at, &[open], 0., 6.4)
    });
    let [a, b] = [-29., 29.].map(|x| MOSQUE + 6. + x);
    for side in [-1., 1.] {
        let z = side * 18.;
        let ends = [Vec2::new(a, z), Vec2::new(b, z)];
        s.blind(NIGHT, ends, Vec2::new(0., -side), 12, [LOW, 3.2, 4.4]);
        let x = MOSQUE + 6. + side * 31.;
        let ends = [Vec2::new(x, -16.), Vec2::new(x, 16.)];
        s.blind(NIGHT, ends, Vec2::new(-side, 0.), 7, [LOW, 3.2, 4.4]);
    }
    s.block(ADOBE, [9., 31.5, 3.4, 1.8], 5., 6.4);
}

/// Two rows of arches along a wall.
fn arcade(s: &mut Site, ends: [Vec2; 2], out: Vec2, n: usize, rows: &[f32], size: [f32; 2]) {
    for &lo in rows {
        s.blind(COBALT, ends, out, n, [lo, size[0], size[1]]);
        let ends = ends.map(|p| p + 0.08 * out);
        s.blind(NIGHT, ends, out, n, [lo, 0.74 * size[0], 0.86 * size[1]]);
    }
}

fn mosque(s: &mut Site) {
    let whole = [MOSQUE, 0., 129., 81.];
    let (l, w) = (0.5 * COURT[2], 0.5 * COURT[3]);
    // Room for the porches is cut out of the halls.
    let open = [
        COURT,
        [MOSQUE + 61.7, 0., 6., 11.6],
        [MOSQUE - l - 2.9, 0., 6., 12.],
        [MOSQUE + l + 2.9, 0., 6., 10.],
        [MOSQUE, -w - 2.9, 8.6, 6.],
        [MOSQUE, w + 2.9, 8.6, 6.],
    ];
    s.slab_round(BUFF, whole, &open, 0., ROOF);
    // A low dome over every bay of the halls: 288 of them, as built.
    s.cupolas(WORN, [MOSQUE, 0., 127., 79.], ROOF - 0.1, 5.1, |p| {
        let q = (p - Vec2::new(MOSQUE, 0.)).abs();
        (q.x < l + 1.6 && q.y < w + 1.6) || (q.y < 9. && q.x > l)
    });
    for side in [-1., 1.] {
        for (a, b) in [(-l, -7.), (7., l)] {
            let ends = [a, b].map(|x| Vec2::new(MOSQUE + x, side * w));
            arcade(s, ends, Vec2::new(0., -side), 6, &[LOW], [4., 6.6]);
        }
        for (a, b) in [(-w, -8.6), (8.6, w)] {
            let ends = [a, b].map(|z| Vec2::new(MOSQUE + side * l, z));
            arcade(s, ends, Vec2::new(-side, 0.), 2, &[LOW], [4., 6.6]);
        }
        // Along the front, on the square.
        let ends = [11., 39.].map(|z| Vec2::new(MOSQUE + 64.5, side * z));
        arcade(s, ends, Vec2::X, 5, &[LOW + 0.6], [3.8, 7.]);
    }
    let porch = |at: Vec2, out: Vec2, wide: f32, top: f32| Iwan {
        at,
        out,
        wide,
        crown: 0.8 * top,
        top,
        pier: 0.46 * wide,
        deep: 7.,
        frame: TURQUOISE,
        back: COBALT,
    };
    let mid = Vec2::new(MOSQUE, 0.);
    s.iwan(BUFF, porch(mid + Vec2::new(65.6, 0.), Vec2::X, 11.6, 19.6));
    s.iwan(BUFF, porch(mid - Vec2::X * (l - 1.), Vec2::X, 12., 20.));
    s.iwan(BUFF, porch(mid + Vec2::X * (l - 1.), Vec2::NEG_X, 10., 16.));
    s.iwan(BUFF, porch(mid + Vec2::Y * (w - 1.), Vec2::NEG_Y, 8.6, 14.));
    s.iwan(BUFF, porch(mid - Vec2::Y * (w - 1.), Vec2::Y, 8.6, 14.));
    // The blue dome over the niche that points to Mecca.
    let p = mid - Vec2::X * 54.;
    s.block(BUFF, [p.x, p.y, 17., 17.], ROOF, 13.4);
    tiled_drum(s, p, 6.9, [13.4, 19.6]);
    s.onion(TURQUOISE, p, 19.6, [7.1, 10.6], 0.08);
    // The way over from the roof to the minaret.
    s.block(BUFF, [9.4, 31.5, 3.8, 1.8], 9.2, ROOF + 0.9);
}

/// A drum with bands of blue and white tiles.
fn tiled_drum(s: &mut Site, p: Vec2, r: f32, [lo, hi]: [f32; 2]) {
    let n = s.steps(28, 16, 8);
    s.post(BUFF, p, &[(r, lo), (r, hi)], n);
    let at = |t: f32| lo + (hi - lo) * t;
    s.post(COBALT, p, &[(r + 0.12, at(0.42)), (r + 0.12, at(0.86))], n);
    if s.near() {
        s.post(CREAM, p, &[(r + 0.18, at(0.56)), (r + 0.18, at(0.72))], n);
    }
}

fn school(s: &mut Site) {
    let yard = [SCHOOL + 5., 0., 37., 33.];
    let open = [
        yard,
        [SCHOOL - 33.7, 0., 5.8, 10.6],
        [yard[0] - 20., 0., 3.2, 5.6],
        [yard[0] + 20., 0., 3.2, 5.6],
        [yard[0], -18., 5.6, 3.2],
        [yard[0], 18., 5.6, 3.2],
    ];
    s.slab_round(BUFF, [SCHOOL, 0., 73., 56.], &open, 0., 11.6);
    let front = SCHOOL - 36.5;
    for side in [-1., 1.] {
        let ends = [9.5, 26.].map(|z| Vec2::new(front, side * z));
        arcade(s, ends, Vec2::NEG_X, 3, &[LOW + 0.5, 6.4], [4., 4.8]);
        s.post(
            TURQUOISE,
            Vec2::new(front, side * 28.),
            &[(2.5, 0.), (2.1, 12.6)],
            12,
        );
        // The two blue domes behind the front: a prayer hall and a tomb.
        let p = Vec2::new(SCHOOL - 25.5, side * 18.);
        s.block(BUFF, [p.x, p.y, 14., 14.], 11.6, 13.4);
        tiled_drum(s, p, 5.9, [13.4, 18.4]);
        s.onion(TURQUOISE, p, 18.4, [6.1, 9.2], 0.08);
        let ends = [-1., 1.].map(|x| Vec2::new(yard[0] + 18. * x, side * 16.5));
        arcade(s, ends, Vec2::new(0., -side), 9, &[LOW, 6.2], [3., 4.6]);
        let ends = [-1., 1.].map(|z| Vec2::new(yard[0] + side * 18.5, 16. * z));
        arcade(s, ends, Vec2::new(-side, 0.), 8, &[LOW, 6.2], [3., 4.6]);
    }
    let porch = Iwan {
        at: Vec2::new(front - 1.4, 0.),
        out: Vec2::NEG_X,
        wide: 10.6,
        crown: 16.6,
        top: 21.,
        pier: 7.4,
        deep: 7.,
        frame: TURQUOISE,
        back: COBALT,
    };
    s.iwan(BUFF, porch);
    for (out, off) in [
        (Vec2::X, 18.5),
        (Vec2::NEG_X, 18.5),
        (Vec2::Y, 16.5),
        (Vec2::NEG_Y, 16.5),
    ] {
        s.iwan(
            BUFF,
            Iwan {
                at: Vec2::new(yard[0], 0.) - out * (off - 0.8),
                out,
                wide: 5.6,
                crown: 9.6,
                top: 13.,
                pier: 3.4,
                deep: 4.,
                ..porch
            },
        );
    }
}

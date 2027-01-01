//! Hosios Loukas: two churches side by side in one yard, the small one of about 950 and the big one of
//! 1011 with a dome nine metres wide. `+x` is east, where the altars are.
use super::*;

pub(super) fn monastery(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(GRASS, [0., 0., 82., 66.], 0., 0.62);
    s.block(FLAGS, [-4., 6., 46., 26.], 0., LOW + 0.02);
    s.with_finish(Finish::Stone, |s| {
        panagia(s);
        if phase == "first" {
            // The cross-shaped house of prayer over Luke's grave.
            banded(s, [4., 5., 12., 5.], [0., 5.], 1.2);
            banded(s, [4., 5., 5., 11.], [0., 5.], 1.2);
        } else {
            katholikon(s);
            around(s);
        }
    });
    if phase == "first" {
        s.ridged(TILES, [4., 5., 12.8, 5.8], 4.9, 2.);
        s.ridged(TILES, [4., 5., 5.8, 11.8], 4.9, 2.);
        for (i, x) in [-14., -22., -30.].iter().enumerate() {
            let z = 14. - 3. * i as f32;
            s.block(STONE, [*x, z, 5.4, 4.2], 0., 3.);
            s.ridged(TILES, [*x, z, 6., 4.8], 2.9, 1.5);
            s.square_pane(OAK, Vec3::new(*x, LOW, z + 2.14), Vec2::Y, [0.9, 1.8]);
        }
    }
    for (i, p) in [(-20., -8.), (34., 16.), (32., -24.), (-10., 14.)]
        .iter()
        .enumerate()
    {
        tree(s, Vec2::from(*p), 6. + (i % 3) as f32, i);
    }
}

/// The church of the Virgin: a cross in a square with a tall drum of marble.
fn panagia(s: &mut Site) {
    let [x, z] = [21., -9.6];
    banded(s, [x, z, 19., 10.4], [0., 6.2], 0.9);
    for (dz, r) in [(-3.4, 1.4), (0., 1.9), (3.4, 1.4)] {
        banded_apse(s, Vec2::new(x + 9.4, z + dz), r, [0., 5.8], 0.9);
        s.steep(TILES, Vec2::new(x + 9.4, z + dz), [r + 0.4, 5.7, 7.], 12);
    }
    let c = Vec2::new(x + 3., z);
    banded(s, [c.x, z, 12., 4.2], [6., 8.6], 0.9);
    banded(s, [c.x, z, 4.2, 10.4], [6., 8.6], 0.9);
    s.taper(TILES, [x, z, 19.8, 11.2], 6.1, 7.4, [16., 4.]);
    s.ridged(TILES, [c.x, z, 12.6, 4.9], 8.5, 1.3);
    s.ridged(TILES, [c.x, z, 4.9, 11.], 8.5, 1.3);
    byzantine_dome(s, [LIME, TILES], c, 2.2, [9., 13.]);
    for side in [-1., 1.] {
        let v = Vec2::new(0., side);
        for u in [-6., -1.5, 3., 7.] {
            s.light(
                PANE,
                Vec3::new(x + u, 2.6, z + side * 5.26),
                v,
                [0.9, 2.2],
                false,
            );
        }
        s.light(
            BRICKS,
            Vec3::new(c.x, 6.6, z + side * 5.24),
            v,
            [1.7, 1.7],
            false,
        );
    }
    // The porch on columns, with a gallery over it.
    s.block(STONE, [x - 12.4, z, 6., 10.4], 4., 7.4);
    s.ridged(TILES, [x - 12.4, z, 6.6, 11.2], 7.3, 1.6);
    for u in bays(9.6, 4) {
        let q = Vec2::new(x - 15., z + 1.25 * u);
        s.post(LIME, q, &[(0.34, 0.), (0.28, 3.3), (0.45, 4.)], 10);
        s.light(
            DARK,
            Vec3::new(x - 15.44, 4.8, z + u),
            Vec2::NEG_X,
            [1.3, 1.8],
            false,
        );
    }
}

/// The big church: galleries on two floors all round an eight-sided hall.
fn katholikon(s: &mut Site) {
    let [x, z] = [9., 4.6];
    let [l, w] = [26., 16.6];
    banded(s, [x, z, l, w], [0., 9.6], 0.9);
    banded_apse(s, Vec2::new(x + 0.5 * l, z), 3., [0., 8.6], 0.9);
    s.steep(TILES, Vec2::new(x + 0.5 * l, z), [3.5, 8.5, 10.4], 12);
    s.taper(TILES, [x, z, l + 0.8, w + 0.8], 9.5, 11.6, [l - 8., 9.]);
    let c = Vec2::new(x + 1., z);
    banded(s, [c.x, z, 19., 6.4], [9.4, 12.4], 0.9);
    banded(s, [c.x, z, 6.4, 16.6], [9.4, 12.4], 0.9);
    s.ridged(TILES, [c.x, z, 19.8, 7.2], 12.3, 1.8);
    s.ridged(TILES, [c.x, z, 7.2, 17.4], 12.3, 1.8);
    s.post(STONE, c, &[(5.3, 11.), (5.3, 14.4)], 16);
    for i in 0..16 {
        let v = Vec2::from_angle(std::f32::consts::TAU * (i as f32 + 0.5) / 16.);
        let at = c + v * 5.24;
        s.light(BRICKS, point(at, 12.6), v, [1.3, 1.6], false);
        s.light(PANE, point(at + v * 0.05, 12.7), v, [0.8, 1.35], false);
    }
    s.post(
        TILES,
        c,
        &[
            (5.8, 14.3),
            (5.2, 15.8),
            (3.6, 17.2),
            (1.6, 17.9),
            (0.1, 18.1),
        ],
        16,
    );
    cross(s, c, 18., 1.4);
    for v in SIDES {
        let half = 0.5 * if v.x == 0. { w } else { l } + 0.06;
        let long = if v.x == 0. { l } else { w };
        if v == Vec2::X {
            continue;
        }
        for u in bays(long - 2., (long / 4.4) as usize) {
            let at = Vec2::new(x, z) + v * half + v.perp() * u;
            for y in [1.4, 5.8] {
                // Three narrow lights under one arch, on both floors.
                s.light(LIME, point(at, y), v, [2.4, 2.9], false);
                for k in [-0.7, 0., 0.7] {
                    let q = at + v * 0.05 + v.perp() * k;
                    s.light(PANE, point(q, y + 0.2), v, [0.5, 2.1], false);
                }
            }
        }
    }
    s.light(
        OAK,
        Vec3::new(x - 0.5 * l - 0.14, LOW, z),
        Vec2::NEG_X,
        [1.9, 3.2],
        false,
    );
}

/// The cells, the dining hall and the bell tower that close the yard.
fn around(s: &mut Site) {
    for ([x, z, l, w], top, n) in [
        ([-6., -24., 60., 9.4], 8.6, 15),
        ([-33.4, 0.9, 10.6, 35.], 7.4, 9),
        ([2.8, 26.5, 28., 10.], 7., 6),
    ] {
        s.block(STONE, [x, z, l, w], 0., top);
        s.ridged(TILES, [x, z, l + 0.9, w + 0.9], top - 0.1, 2.6);
        for v in SIDES {
            let along = if v.x == 0. { l > w } else { w > l };
            if !along {
                continue;
            }
            let [long, half] = if v.x == 0. {
                [l, 0.5 * w]
            } else {
                [w, 0.5 * l]
            };
            let mid = Vec2::new(x, z) + v * (half + 0.05);
            let side = v.perp() * (0.5 * long - 1.);
            panes(
                s,
                [mid - side, mid + side],
                v,
                &[[1.6, 1.4], [4.8, 1.3]],
                n,
                0.9,
            );
        }
    }
    let p = Vec2::new(-23., 24.);
    s.block(STONE, [p.x, p.y, 6.6, 6.6], 0., 12.);
    for v in SIDES {
        for u in [-1.2, 1.2] {
            s.light(
                DARK,
                point(p + v * 3.35 + v.perp() * u, 8.6),
                v,
                [1.4, 2.6],
                false,
            );
        }
        s.light(DARK, point(p + v * 3.35, LOW), v, [2.4, 3.6], false);
    }
    s.taper(TILES, [p.x, p.y, 7.4, 7.4], 11.9, 14.4, [0.3, 0.3]);
}

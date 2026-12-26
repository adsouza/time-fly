//! Mahabalipuram: the Shore Temple, and the five shrines called Rathas, each cut from one rock.
use super::*;

/// `+x` runs down the temple's axis to the sea, a little south of east.
pub(super) fn shore(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c = if phase == "new" { STUCCO } else { WORN };
    s.block(c, [0., 0., 50., 20.6], 0., 0.93);
    // The big tower looks out to sea. The small one looks to the land.
    s.block(c, [11., 0., 11., 11.], 0.93, 5.2);
    s.storeyed_tower(c, Vec2::new(11., 0.), [10.6, 10.6], [5.2, 18.6], 5);
    s.block(c, [0.6, 0., 8., 5.2], 0.93, 3.8);
    s.block(c, [-7.8, 0., 7., 7.], 0.93, 3.6);
    s.storeyed_tower(c, Vec2::new(-7.8, 0.), [6.6, 6.6], [3.6, 11.4], 3);
    // The passage round the big shrine.
    let ring = [12., 0., 19., 17.];
    let doors = [[0., 0.], [3., 3.], [0., 0.], [0., 0.]];
    s.room(c, ring, 0.9, [0.93, 3.7], doors);
    let hi = if phase == "new" { 3.2 } else { 1.9 };
    for (x, z, l, w) in [
        (-11., 9.8, 27., 0.9),
        (-11., -9.8, 27., 0.9),
        (-24.4, 5.8, 0.9, 7.2),
        (-24.4, -5.8, 0.9, 7.2),
    ] {
        s.block(c, [x, z, l, w], 0.93, 0.93 + hi);
        let n = (l.max(w) / 3.2) as usize;
        for i in 0..n {
            // Bulls lie along the top of the wall.
            let u = (l.max(w) - 2.) * (i as f32 / n.max(2) as f32 - 0.45);
            let p = if l > w {
                Vec2::new(x + u, z)
            } else {
                Vec2::new(x, z + u)
            };
            if s.near() && (phase == "new" || spread(i * 5 + w as usize) > 0.25) {
                s.bull(c, p, Vec2::X, 0.93 + hi, 0.9);
            }
        }
    }
    if phase == "now" {
        // The stepped court and little round shrine that were dug out on its north side.
        for (k, y) in [(0., 0.62), (1.3, 1.1)] {
            for side in [-1., 1.] {
                s.block(c, [-6., -13.4 - 0.6 * k, 26. - k, 1.], 0., y);
                s.block(c, [-6. + side * (12.6 - 0.5 * k), -16., 1., 6.], 0., y);
            }
        }
        s.post(
            c,
            Vec2::new(-2., -17.),
            &[(1.1, 0.), (1.1, 1.5), (0.3, 2.6)],
            8,
        );
        // A lion stands on the lawn.
        s.block(c, [-17., -15., 2.4, 1.], 0., 1.4);
        s.block(c, [-16., -15., 0.9, 0.9], 1.4, 2.4);
    }
}

const WORN: Colour = [158, 134, 104];

const HALF_BURIED: f32 = 2.6;

/// `+x` runs along the row from the largest to the smallest. They open toward `-z`.
pub(super) fn rathas(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c = if phase == "new" { SANDSTONE } else { WORN };
    // Dharmaraja: a pyramid of three storeys.
    let p = Vec2::new(-22.4, 1.6);
    open_foot(s, c, [p.x, p.y, 9.6, 9.6], 4.4);
    s.storeyed_tower(c, p, [9.6, 9.6], [4.4, 11.6], 3);
    // Bhima: a long hall under a barrel roof.
    let p = Vec2::new(-4.2, 1.);
    open_foot(s, c, [p.x, p.y, 13.2, 7.8], 3.8);
    s.block(c, [p.x, p.y, 13., 7.2], 3.8, 5.);
    s.little_shrines(c, p, [13.4, 7.6], [4.4, 1.]);
    wagon_roof(s, c, [p.x, p.y, 12., 4.8], [5., 7.8]);
    // Arjuna: the big one again, small.
    let p = Vec2::new(12.4, 0.6);
    open_foot(s, c, [p.x, p.y, 5.6, 6.], 3.);
    s.storeyed_tower(c, p, [5.6, 5.6], [3., 7.2], 2);
    // Draupadi: a hut of leaves, in stone.
    let p = Vec2::new(18.4, 0.2);
    s.block(c, [p.x, p.y, 4.8, 4.4], 0., 0.7);
    s.block(c, [p.x, p.y, 3.4, 3.4], 0.7, 3.);
    s.block(SHADE, [p.x, p.y - 1.72, 0.9, 0.1], 0.7, 2.6);
    let n = s.steps(5, 3, 2);
    for i in 0..n {
        let at = |t: f32| 4.3 * (1. - t * t).max(0.).powf(0.6) + 0.1;
        let [a, b] = [i, i + 1].map(|k| k as f32 / n as f32);
        s.taper(
            c,
            [p.x, p.y, at(a), at(a)],
            3. + 2.4 * a,
            3. + 2.4 * b,
            [at(b), at(b)],
        );
    }
    // Nakula and Sahadeva: round at the back like an elephant's rump, beside a real stone one.
    let p = Vec2::new(8.4, -15.);
    open_foot(s, c, [p.x, p.y, 6.4, 3.8], 2.8);
    wagon_roof(s, c, [p.x, p.y, 5.8, 3.2], [2.8, 5.]);
    s.elephant(c, Vec2::new(8.4, -8.6), Vec2::NEG_X, 0., 2.9);
    s.bull(c, Vec2::new(14.6, 6.4), Vec2::X, 0., 1.5);
    // The lion.
    let p = Vec2::new(18.4, -6.);
    s.block(c, [p.x, p.y, 1.8, 0.8], 0., 1.2);
    s.block(c, [p.x - 0.7, p.y, 0.8, 0.8], 0.9, 2.1);
    if phase == "sand" {
        // The dunes came halfway up the walls.
        for (x, z, r) in [
            (-22., 2., 14.),
            (-4., 1., 12.),
            (9., -11., 12.),
            (15., 2., 12.),
        ] {
            let line = [
                (r, 0.),
                (0.72 * r, 0.7 * HALF_BURIED),
                (0.4 * r, HALF_BURIED),
                (0., 1.05 * HALF_BURIED),
            ];
            s.placed(Vec2::new(x, z), 0., |s| s.mound(DUNE, &line, 3.));
        }
    }
}

const DUNE: Colour = [216, 196, 152];

/// The lowest storey of a ratha: a solid core behind a porch of pillars.
fn open_foot(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], hi: f32) {
    s.block(c, [x, z, l + 0.8, w + 0.8], 0., 0.7);
    s.block(c, [x, z + 0.12 * w, l, 0.76 * w], 0.7, hi);
    s.block(c, [x, z, l, w], hi - 0.6, hi);
    let n = (l / 2.6) as usize + 1;
    for i in 0..n {
        let u = (l - 0.7) * (i as f32 / (n - 1) as f32 - 0.5);
        let p = Vec2::new(x + u, z - 0.5 * w + 0.35);
        s.stone_pillar(c, p, [0.7, hi - 0.6], 0.62);
        // Lions sit at the pillars' feet.
        s.block(c, [p.x, p.y - 0.3, 0.6, 0.8], 0.7, 1.5);
    }
    s.block(SHADE, [x, z - 0.26 * w - 0.02, 1., 0.1], 0.7, 2.6);
}

/// A roof like a covered wagon's, along `x`.
fn wagon_roof(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], [lo, hi]: [f32; 2]) {
    let n = s.steps(8, 5, 3);
    let line: Vec<_> = (0..=n)
        .map(|i| {
            let (sin, cos) = (PI * i as f32 / n as f32).sin_cos();
            Vec2::new(0.5 * w * cos, (hi - lo) * sin.max(0.).powf(0.8))
        })
        .collect();
    s.relief(c, Vec3::new(x - 0.5 * l, lo, z), Vec2::X, &line, l);
    s.m.collide(
        Vec3::new(x, 0.5 * (lo + hi), z),
        Vec3::new(l, 0.8 * (hi - lo), 0.7 * w),
    );
    for i in 0..s.steps(5, 3, 0) {
        let u = 0.8 * l * (i as f32 / 4. - 0.5);
        let pot = [(0.12, hi - 0.1), (0.2, hi + 0.2), (0., hi + 0.6)];
        s.post(c, Vec2::new(x + u, z), &pot, 5);
    }
}

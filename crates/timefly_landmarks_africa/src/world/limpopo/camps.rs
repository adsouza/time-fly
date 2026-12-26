//! Two camps: the Nama's round houses of mats in the Richtersveld, which can be folded up and
//! carried, and the ǂKhomani San's shelters of grass between the red dunes of the Kalahari.
//!
//! `+z` is the side from which each camp is entered.
use super::*;

const MAT: Colour = [186, 160, 112];
const OLD_MAT: Colour = [150, 128, 92];
const HIDE: Colour = [118, 84, 60];
const BRUSH: Colour = [134, 116, 84];
const BARK: Colour = [214, 184, 128];
const SAND: Colour = [204, 112, 66];
const RED_SAND: Colour = [184, 94, 54];
const DUNE: Colour = [160, 80, 48];
const GRASS: Colour = [196, 176, 112];

pub(super) fn mat_houses(s: &mut Site) {
    let now = s.phase == Some("now");
    for (i, [x, z, r]) in [
        [-9., -5., 2.6],
        [1., -9., 2.3],
        [10., -3., 2.5],
        [-15., 6., 2.1],
    ]
    .into_iter()
    .enumerate()
    {
        dome(s, Vec2::new(x, z), r, i, now && i % 2 == 1);
    }
    hearth(s, Vec2::new(-1., 2.), 0.);
    // A screen of reeds round the fire where food is cooked.
    ring(s, BRUSH, Vec2::new(-1., 2.6), 3., [0.5, 3.6], 1.5);
    // The pen of thorn branches for the goats at night.
    ring(s, BRUSH, Vec2::new(17., 13.), 7.5, [1.9, 7.5], 1.2);
    for i in 0..s.steps(13, 9, 5) {
        let p = Vec2::new(17., 13.) + Vec2::from_angle(2.4 * i as f32) * 5.4 * spread(i).sqrt();
        goat(s, p, i);
    }
    for (i, [x, z]) in [[-24., -16.], [24., -17.], [-25., 14.]]
        .into_iter()
        .enumerate()
    {
        quiver_tree(s, Vec2::new(x, z), 4.4 + 1.4 * spread(i * 3));
    }
    for i in 0..12 {
        let p = Vec2::from_angle(0.52 * i as f32) * Vec2::new(28., 22.);
        s.boulder(
            [146, 116, 96],
            p * (0.86 + 0.14 * spread(i)),
            0.,
            0.5 + 0.8 * spread(i * 5),
        );
    }
}

/// A round house of mats sewn from reeds over bent branches, with a low door toward the fire.
fn dome(s: &mut Site, p: Vec2, r: f32, i: usize, patched: bool) {
    let n = s.steps(18, 12, 7);
    let line = [
        (r, 0.),
        (1.02 * r, 0.3 * r),
        (0.9 * r, 0.56 * r),
        (0.6 * r, 0.8 * r),
        (0., 0.9 * r),
    ];
    s.post(MAT, p, &line, n);
    if s.near() {
        // The edge of each mat, over the one below it.
        for (k, (a, y)) in [(1.04, 0.3), (0.925, 0.55), (0.63, 0.79)]
            .into_iter()
            .enumerate()
        {
            let ring = |j: usize| point(p + radial(j, n) * a * r, y * r + 0.02 * k as f32);
            for j in 0..n {
                s.rod(OLD_MAT, ring(j), ring(j + 1), 0.05);
            }
        }
        // Cords over the top hold them down.
        for k in 0..3 {
            let u = radial(2 * k + i, 12);
            for side in [-1., 1.] {
                let at = |a: f32, y: f32| point(p + u * side * a * r, y * r);
                s.rod(HIDE, at(1.05, 0.05), at(0.94, 0.58), 0.03);
                s.rod(HIDE, at(0.94, 0.58), at(0., 0.93), 0.03);
            }
        }
    }
    let way = (Vec2::new(-1., 2.) - p).normalize();
    let door = p + way * (1.02 * r);
    s.panel(DUSK, door, way, [1.1, 1.3], 0.);
    if patched {
        s.panel(
            [104, 128, 146],
            p - way.perp() * (1.03 * r),
            -way.perp(),
            [1.5, 0.9],
            0.1,
        );
    }
}

/// A fence of piled branches along an arc.
fn ring(s: &mut Site, c: Colour, p: Vec2, r: f32, [from, to]: [f32; 2], high: f32) {
    let n = s.steps((4. * r) as usize, (2. * r) as usize, 6);
    for k in 0..n {
        let on = |k: usize| p + Vec2::from_angle(from + (to - from) * k as f32 / n as f32) * r;
        let up = high * (0.72 + 0.28 * spread(k * 3));
        segment(&mut s.m, c, on(k), on(k + 1), 0., up, 0.5);
    }
}

fn goat(s: &mut Site, p: Vec2, i: usize) {
    let c = [[232, 226, 214], [122, 88, 62], [70, 60, 54]][i % 3];
    s.placed(p, 2.4 * i as f32, |s| {
        s.block(c, [0., 0., 0.95, 0.36], 0.4, 0.82);
        s.block(c, [0.58, 0., 0.3, 0.24], 0.78, 1.08);
        if s.near() {
            for x in [-0.36, 0.36] {
                for z in [-0.11, 0.11] {
                    s.block(c, [x, z, 0.09, 0.09], 0., 0.42);
                }
            }
        }
    });
}

/// A quiver tree: a smooth yellow trunk that forks again and again to heads of blue-green leaves.
fn quiver_tree(s: &mut Site, p: Vec2, h: f32) {
    let n = s.steps(8, 6, 4);
    s.post(BARK, p, &[(0.5, 0.), (0.3, 0.25 * h), (0.26, 0.52 * h)], n);
    for i in 0..6 {
        let u = radial(i, 6);
        let from = point(p, 0.5 * h);
        let fork = point(p + u * 0.16 * h, 0.68 * h);
        let tip = point(p + u * 0.27 * h, (0.84 + 0.04 * (i % 2) as f32) * h);
        s.rod(BARK, from, fork, 0.14);
        s.rod(BARK, fork, tip, 0.1);
        let y = tip.y;
        s.post(
            [126, 150, 128],
            tip.xz(),
            &[(0.1, y - 0.1), (0.42, y + 0.2), (0., y + 0.5)],
            n,
        );
    }
    s.post(
        [126, 150, 128],
        p,
        &[(0.2, 0.52 * h), (0.6, 0.86 * h), (0., h)],
        n,
    );
}

/// Two dunes with the camp in the street between them.
fn dunes(p: Vec3) -> f32 {
    let q = p.xz();
    let sway = 2.4 * (0.06 * q.x).sin();
    let dune = |mid: f32, high: f32, lee: f32| {
        let off = q.y - mid - sway;
        let run = if off * lee > 0. { 9. } else { 17. };
        high * (1. - (off / run).powi(2)).max(0.).powf(1.3)
    };
    let ends = (1. - (q.x / 45.).powi(4)).max(0.);
    let ground = (dune(-24., 7.5, 1.) + dune(26., 5., -1.)) * ends;
    0.8 * (p.y - ground - 0.12 * (1.1 * q.y + 0.4 * q.x).sin() * (ground / 3.).min(1.)) + 0.1
}

pub(super) fn grass_shelters(s: &mut Site) {
    let cell = [1.3, 2.2, 4.4][s.steps(0, 1, 2)];
    let half = Vec2::new(47., 44.);
    s.rock_skin(
        dunes,
        [point(-half, -1.), point(half, 9.)],
        cell,
        [DUNE, RED_SAND, SAND],
        None,
    );
    s.solid_rock(half, 8., 3., dunes);
    let fire = Vec2::new(0., 3.);
    hearth(s, fire, 0.);
    for (i, [x, z]) in [[-8., -2.], [-2.5, -5.], [5., -4.], [9.5, 1.5], [-9.5, 6.5]]
        .into_iter()
        .enumerate()
    {
        skerm(s, Vec2::new(x, z), fire, 1.5 + 0.3 * spread(i));
    }
    camel_thorn(s, Vec2::new(22., 2.), 9.);
    camel_thorn(s, Vec2::new(-27., -3.), 7.);
    for i in 0..s.steps(60, 30, 10) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(42., 38.) * spread(i * 3).sqrt();
        if p.length() < 13. {
            continue;
        }
        let mut y = 8.;
        while dunes(point(p, y)) > 0. && y > 0. {
            y -= 0.2;
        }
        s.post(GRASS, p, &[(0.12, y), (0.42, y + 0.55), (0., y + 0.6)], 5);
    }
    if s.phase == Some("now") {
        // Logs to sit on, where the old people teach the young ones.
        for i in 0..6 {
            let u = Vec2::from_angle(0.5 + 0.5 * i as f32);
            let (p, w) = (fire + u * 3.4, u.perp() * 0.7);
            s.rod(POLE, point(p - w, 0.3), point(p + w, 0.3), 0.18);
        }
        for x in [15., 18.4] {
            for z in [6., 9.] {
                s.rod(POLE, Vec3::new(x, 0., z), Vec3::new(x, 2.5, z), 0.09);
            }
        }
        s.block(GRASS, [16.7, 7.5, 4.6, 4.2], 2.5, 2.75);
    }
}

/// Half a beehive of branches and grass, open toward the fire.
fn skerm(s: &mut Site, p: Vec2, fire: Vec2, r: f32) {
    let way = (p - fire).to_angle();
    let n = s.steps(11, 7, 4);
    let rows = [(1., 0.), (0.92, 0.55), (0.66, 0.95), (0.2, 1.16)];
    let at = |k: usize, (a, y): (f32, f32)| {
        let turn = way + 2.1 * (2. * k as f32 / n as f32 - 1.);
        point(p + Vec2::from_angle(turn) * a * r, y * r)
    };
    for w in rows.windows(2) {
        for k in 0..n {
            let quad = [at(k, w[0]), at(k + 1, w[0]), at(k + 1, w[1]), at(k, w[1])];
            let out = 0.5 * (quad[0] + quad[2]) - point(p, 0.);
            face(s.m.part(GRASS), &quad, out);
            let inner = quad.map(|q| q - out.normalize() * 0.06);
            face(s.m.part(BRUSH), &inner, -out);
        }
    }
    if s.near() {
        for k in 0..=n / 2 {
            let k = 2 * k;
            for w in rows.windows(2) {
                s.rod(POLE, at(k, w[0]), at(k, w[1]), 0.03);
            }
        }
    }
    let back = p + Vec2::from_angle(way) * 0.75 * r;
    s.m.collide(point(back, 0.45 * r), Vec3::new(0.7 * r, 0.9 * r, 0.7 * r));
}

/// A camel thorn, with the straw town of the weaver birds hung in its boughs.
fn camel_thorn(s: &mut Site, p: Vec2, h: f32) {
    let n = s.steps(8, 6, 4);
    s.post(
        [92, 74, 60],
        p,
        &[(0.05 * h, -0.2), (0.035 * h, 0.5 * h)],
        n,
    );
    for i in 0..5 {
        let q = p + radial(i, 5) * 0.27 * h;
        s.rod([92, 74, 60], point(p, 0.42 * h), point(q, 0.7 * h), 0.12);
        let (w, y) = (0.24 * h, (0.66 + 0.03 * (i % 2) as f32) * h);
        s.post(
            [112, 124, 74],
            q,
            &[(0.6 * w, y), (w, y + 0.09 * h), (0., y + 0.2 * h)],
            n,
        );
    }
    let y = 0.52 * h;
    s.post(
        [190, 164, 104],
        p + Vec2::new(0.13 * h, 0.05 * h),
        &[(0.8, y), (1.3, y + 0.4), (0.9, y + 1.), (0., y + 1.3)],
        n,
    );
    s.post(
        [112, 124, 74],
        p,
        &[(0.12 * h, 0.72 * h), (0.24 * h, 0.82 * h), (0., h)],
        n,
    );
}

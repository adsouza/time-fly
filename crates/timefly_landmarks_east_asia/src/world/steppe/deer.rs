//! The deer stones of Uushigiin Övör: fourteen stone men with belts and earrings, and deer that
//! fly up them, beside the burial mounds of the people who made them. `+x` is east.
use super::*;

const TAN: Colour = [168, 150, 124];
const PINK: Colour = [164, 132, 112];
const PALE_ROCK: Colour = [208, 202, 188];
const CUT: Colour = [214, 204, 184];
/// Each stone: east, south, how high, how wide. The last is the one with a face.
const STONES: [[f32; 4]; 14] = [
    [9., -22., 2.6, 0.62],
    [9.6, -10., 3.1, 0.7],
    [9.2, 3., 2.2, 0.6],
    [-8., -34., 1.6, 0.5],
    [-8.4, -28., 2.4, 0.6],
    [-7.8, -21., 3., 0.72],
    [-8.2, -14., 1.9, 0.5],
    [-8., -7., 4.8, 0.8],
    [-8.6, 0., 2.7, 0.6],
    [-8.1, 7., 2.2, 0.56],
    [-7.7, 14., 3.4, 0.7],
    [-8.3, 21., 1.8, 0.5],
    [-8., 27., 2.5, 0.6],
    [-8.2, 34., 2.6, 0.56],
];

pub(super) fn stones(s: &mut Site) {
    s.block(STEPPE, [0., 0., 104., 96.], 0., LOW);
    for (i, &[x, z, h, w]) in STONES.iter().enumerate() {
        let p = Vec2::new(x, z);
        s.placed(p, 0.12 * (spread(i * 7) - 0.5), |s| stone(s, i, h, w));
        if i % 2 == 0 {
            ring_of_stones(s, p + Vec2::new(3.6, 1.), 1.3, 7);
        }
    }
    grave(s, Vec2::new(31., 24.));
    for (i, z) in [-34., -22., -8.].into_iter().enumerate() {
        ring_of_stones(s, Vec2::new(28. + 6. * spread(i), z), 2.6, 12);
    }
    for i in 0..s.steps(50, 25, 10) {
        let p = Vec2::new(96., 88.) * (Vec2::new(spread(i * 17), spread(i * 11 + 5)) - 0.5);
        if p.x.abs() > 14. {
            s.boulder(GREY, p, LOW - 0.1, 0.2 + 0.3 * spread(i * 3));
        }
    }
}

fn ring_of_stones(s: &mut Site, p: Vec2, r: f32, n: usize) {
    for k in 0..n {
        s.boulder(
            GREY,
            p + radial(k, n) * r,
            LOW - 0.05,
            0.22 + 0.12 * spread(k * 5),
        );
    }
}

/// A mound of stones in a square of stones, with a small round grave at each corner.
fn grave(s: &mut Site, p: Vec2) {
    let mound = [
        (6.5, 0.3),
        (5.6, LOW + 0.7),
        (3., LOW + 1.35),
        (0., LOW + 1.5),
    ];
    s.post(GREY, p, &mound, s.steps(20, 14, 8));
    for i in 0..s.steps(90, 40, 0) {
        let r = 6.3 * spread(i * 7 + 1).sqrt();
        let y = LOW + 1.5 * (1. - (r / 6.5).powi(2));
        s.boulder(
            GREY,
            p + Vec2::from_angle(2.4 * i as f32) * r,
            y - 0.05,
            0.4,
        );
    }
    let half = Vec2::new(15., 13.);
    for side in 0..4 {
        let way = radial(side, 4);
        for k in 0..s.steps(20, 14, 8) {
            let u = 2. * k as f32 / s.steps(20, 14, 8) as f32 - 1.;
            let q = p + (way + way.perp() * u) * half;
            s.boulder(GREY, q, LOW - 0.05, 0.34);
        }
        let corner = p + (way + way.perp()) * half;
        ring_of_stones(s, corner, 1.4, 7);
    }
}

fn stone(s: &mut Site, i: usize, h: f32, w: f32) {
    let last = i + 1 == STONES.len();
    let c = if last {
        PALE_ROCK
    } else {
        [TAN, PINK, GREY][i % 3]
    };
    let deep = 0.52 * w;
    let top = LOW + h;
    // The head is cut on a slant.
    let ring = |y: f32, k: f32| {
        [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
            .map(|(a, b)| Vec3::new(0.5 * a * w * k, y, 0.5 * b * deep * k))
    };
    let (foot, neck) = (ring(0., 1.06), ring(top - 0.16 * w, 0.94));
    let mut head = ring(top, 0.8);
    head[0].y -= 0.3 * w;
    head[3].y -= 0.3 * w;
    for (a, b) in [(foot, neck), (neck, head)] {
        for k in 0..4 {
            let j = (k + 1) % 4;
            let out = a[k] + a[j];
            face(
                s.m.part(c),
                &[a[k], a[j], b[j], b[k]],
                Vec3::new(out.x, 0., out.z),
            );
        }
    }
    face(s.m.part(c), &head, Vec3::Y);
    s.m.collide(Vec3::Y * 0.5 * top, Vec3::new(w, top, deep));
    if !s.near() {
        return;
    }
    let z = 0.5 * deep + 0.012;
    // Earrings, beads, a belt with a dagger, and deer in between.
    for side in [-1., 1.] {
        hoop(s, Vec3::new(0., top - 0.55 * w, side * z), 0.17 * w);
        for y in [LOW + 0.2 * h, LOW + 0.2 * h + 0.1] {
            let [a, b] = [-0.5, 0.5].map(|u| Vec3::new(u * w, y, side * z));
            s.rod(CUT, a, b, 0.012);
        }
        for k in 0..6 {
            let u = w * (k as f32 / 5. - 0.5) * 0.9;
            let y = top - 0.95 * w + 0.3 * (u / w).powi(2) * w;
            s.block(CUT, [u, side * z, 0.05, 0.03], y - 0.025, y + 0.025);
        }
        let dagger = Vec3::new(0.2 * w, LOW + 0.2 * h, side * z);
        s.rod(CUT, dagger, dagger - Vec3::new(0.05, 0.3, 0.), 0.02);
        let room = 0.8 * h - 1.05 * w - 0.2;
        let n = (room / (0.62 * w)).floor().max(1.) as usize;
        for k in 0..n {
            let y = LOW + 0.2 * h + 0.2 + room * (k as f32 + 0.4) / n as f32;
            deer(s, Vec3::new(0., y, side * z), w, side);
        }
    }
    if last {
        man(s, Vec3::new(0.5 * w + 0.01, top - 0.6 * w, 0.), deep);
    }
}

fn hoop(s: &mut Site, at: Vec3, r: f32) {
    let n = s.steps(12, 8, 6);
    for k in 0..n {
        let [a, b] = [k, k + 1].map(|k| at + (radial(k, n) * r).extend(0.));
        s.rod(CUT, a, b, 0.012);
    }
}

/// A deer with a bird's beak, legs tucked up, antlers rolling back over it like a wave.
fn deer(s: &mut Site, at: Vec3, w: f32, side: f32) {
    let p = |u: f32, v: f32| at + Vec3::new(side * u * w, v * w, 0.);
    let body = [
        (-0.34, -0.14),
        (-0.1, -0.02),
        (0.12, 0.12),
        (0.26, 0.26),
        (0.42, 0.34),
    ];
    for (pair, r) in body.windows(2).zip([0.05, 0.06, 0.035, 0.015]) {
        s.rod(CUT, p(pair[0].0, pair[0].1), p(pair[1].0, pair[1].1), r * w);
    }
    for (a, b) in [
        ((-0.3, -0.12), (-0.12, -0.2)),
        ((0.06, 0.06), (0.2, -0.04)),
        ((-0.4, 0.2), (0.22, 0.28)),
        ((-0.3, 0.2), (-0.36, 0.32)),
        ((-0.16, 0.22), (-0.22, 0.35)),
        ((-0.02, 0.24), (-0.08, 0.37)),
        ((0.1, 0.26), (0.05, 0.39)),
    ] {
        s.rod(CUT, p(a.0, a.1), p(b.0, b.1), 0.014 * w.max(0.6));
    }
}

/// The only one of them with a face. He looks surprised.
fn man(s: &mut Site, at: Vec3, deep: f32) {
    let dark = [120, 112, 100];
    for side in [-1., 1.] {
        let z = side * 0.24 * deep;
        s.block(dark, [at.x, z, 0.04, 0.07], at.y + 0.06, at.y + 0.1);
        s.rod(
            dark,
            at + Vec3::new(0., 0.17, 0.3 * z),
            at + Vec3::new(0., 0.15, 1.5 * z),
            0.014,
        );
    }
    s.rod(dark, at + Vec3::Y * 0.12, at - Vec3::Y * 0.05, 0.016);
    s.block(dark, [at.x, 0., 0.04, 0.1], at.y - 0.17, at.y - 0.12);
}

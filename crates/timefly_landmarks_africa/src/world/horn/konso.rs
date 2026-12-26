//! Gamole, a walled town of the Konso on a hill of terraces. Three rings of stone wall hold it, each
//! put up when the town outgrew the last. In the open places stand the poles and stones that count the
//! generations.
//!
//! `+x` is east, `+z` south. The town stands on the hill as the region draws it.
use super::konso_plan::{HOUSES, LIE};
use super::*;

const STAKES: Colour = [124, 98, 70];
const TIN: Colour = [164, 160, 156];

/// The open places, with their big house on legs.
const MORAS: [[f32; 2]; 8] = [
    [-18., 22.],
    [44., -46.],
    [-70., -62.],
    [88., 62.],
    [-96., 74.],
    [16., 128.],
    [118., -150.],
    [-30., -128.],
];

pub(super) fn village(s: &mut Site) {
    let early = s.phase == Some("early");
    s.with_finish(Finish::Stone, |s| {
        ring(s, [66., 78.], [3.6, 2.4], 2);
        ring(s, [124., 146.], [3., 1.9], 5);
        if !early {
            ring(s, [203., 254.], [2.6, 1.7], 8);
        }
        terraces(s, early);
        for (i, &m) in MORAS.iter().enumerate() {
            let m = Vec2::from(m);
            if early && m.length() > 110. {
                continue;
            }
            mora(s, m, i);
        }
    });
    s.with_finish(Finish::Plaster, |s| {
        for (i, row) in HOUSES.iter().enumerate() {
            let [x, z, r] = [row[0], row[1], row[2]].map(|v| 0.1 * f32::from(v));
            let p = Vec2::new(x, z);
            let far = (p / Vec2::new(124., 146.)).length();
            if early && far > 0.93 || on_wall(p) || MORAS.iter().any(|&m| p.distance(m.into()) < 9.)
            {
                continue;
            }
            home(s, p, r.max(1.7), i, row[3] == 1 && !early);
        }
    });
}

/// Whether `p` lies on a ring of wall.
fn on_wall(p: Vec2) -> bool {
    [[66., 78.], [124., 146.]]
        .iter()
        .any(|&r: &[f32; 2]| ((p / Vec2::from(r)).length() - 1.).abs() * r[0] < 4.)
}

/// A wall of basalt with gaps for its gates: `[high, thick]`.
fn ring(s: &mut Site, half: [f32; 2], [h, t]: [f32; 2], seed: usize) {
    let n = s.steps(72, 44, 26);
    let on = |i: usize| {
        let a = std::f32::consts::TAU * (i % n) as f32 / n as f32;
        Vec2::from_angle(a) * Vec2::from(half) * (1. + 0.035 * (3. * a + seed as f32).sin())
    };
    for i in 0..n {
        let (a, b) = (on(i), on(i + 1));
        // Four ways in, each a slot as wide as a person with a load.
        let gate = (i + seed).is_multiple_of(n / 4);
        let b = if gate { a.lerp(b, 0.6) } else { b };
        let lo = LIE.at(a).min(LIE.at(b));
        let hi = LIE.at(a).max(LIE.at(b));
        segment(
            &mut s.m,
            if i % 3 == 0 { GREY } else { BASALT },
            a,
            b,
            lo - 1.5,
            hi + h,
            t,
        );
    }
}

/// Walls that hold the fields on the hill outside.
fn terraces(s: &mut Site, early: bool) {
    if !s.near() {
        return;
    }
    let from = if early { 1. } else { 1.62 };
    for k in 0..3 {
        let n = s.steps(60, 36, 20);
        let r = Vec2::new(136., 160.) * (from + 0.06 * k as f32);
        if r.x > 236. || r.y > 296. {
            continue;
        }
        for i in 0..n {
            let (a, b) = (radial(i, n) * r, radial(i + 1, n) * r);
            if (i + 7 * k) % 9 > 6 {
                continue;
            }
            let lo = LIE.at(a).min(LIE.at(b));
            segment(
                &mut s.m,
                GREY,
                a,
                b,
                lo - 1.,
                LIE.at(a).max(LIE.at(b)) + 0.8,
                0.8,
            );
        }
    }
}

/// An open place: a house on legs where the unmarried men sleep, a pole of old trunks, standing stones
/// and carved men of wood.
fn mora(s: &mut Site, m: Vec2, i: usize) {
    let lo = LIE.at(m);
    let n = s.steps(12, 8, 5);
    s.post(
        PALE,
        m,
        &[(7.4, lo - 1.4), (7.2, lo + 0.3)],
        s.steps(18, 12, 8),
    );
    for k in 0..s.steps(8, 5, 4) {
        let p = m + radial(k, s.steps(8, 5, 4)) * 2.9;
        s.rod(WOOD, point(p, lo), point(p, lo + 2.3), 0.16);
    }
    s.post(
        THATCH_OLD,
        m,
        &[
            (4.6, lo + 1.9),
            (2.9, lo + 3.9),
            (3.3, lo + 3.8),
            (0., lo + 7.4),
        ],
        n,
    );
    // One trunk for every eighteen years, tied together.
    let pole = m + Vec2::new(-5.2, 3.6);
    for k in 0..s.steps(6, 3, 1) {
        let p = pole + radial(k, 6) * 0.24;
        s.rod(
            WOOD,
            point(p, lo),
            point(p + radial(k, 6) * 0.2, lo + 9. - 0.7 * k as f32),
            0.12,
        );
    }
    for k in 0..3 + i % 3 {
        let p = m + Vec2::new(4.8, -3. + 1.5 * k as f32);
        s.taper(
            BASALT,
            [p.x, p.y, 0.45, 0.35],
            lo,
            lo + 2.2 + 0.8 * spread(i + k),
            [0.3, 0.24],
        );
    }
    if s.near() {
        for k in 0..3 {
            let p = m + Vec2::new(-1.6 + 1.6 * k as f32, 6.2);
            let h = if k == 1 { 1.7 } else { 1.3 };
            let line = [
                (0.13, lo),
                (0.12, lo + 0.62 * h),
                (0.05, lo + 0.68 * h),
                (0.14, lo + 0.76 * h),
                (0.12, lo + 0.95 * h),
                (0., lo + 1.1 * h),
            ];
            s.post(WOOD, p, &line, s.steps(7, 5, 4));
        }
    }
}

/// A round house of stakes and mud, or a newer one with corners under tin.
fn home(s: &mut Site, p: Vec2, r: f32, seed: usize, tin: bool) {
    let lo = LIE.at(p);
    if tin && seed % 4 == 1 {
        s.placed(p, 0.8 * spread(seed), |s| {
            s.block(EARTH, [0., 0., 1.9 * r, 1.5 * r], lo - 1.2, lo + 2.3);
            s.taper(
                TIN,
                [0., 0., 2. * r, 1.7 * r],
                lo + 2.3,
                lo + 3.2,
                [2. * r, 0.1],
            );
        });
        return;
    }
    let n = s.steps(8, 6, 4);
    s.post(STAKES, p, &[(0.7 * r, lo - 1.2), (0.72 * r, lo + 1.7)], n);
    let c = if seed.is_multiple_of(3) {
        THATCH_OLD
    } else {
        THATCH
    };
    if s.near() {
        let brim = [
            (r, lo + 1.35),
            (0.62 * r, lo + 1.5 + 0.55 * r),
            (0.7 * r, lo + 1.4 + 0.55 * r),
            (0., lo + 1.7 + 1.35 * r),
        ];
        s.post(c, p, &brim, n);
        // A pot on top keeps the rain out.
        if s.full() {
            s.post(
                [172, 92, 62],
                p,
                &[(0.18, lo + 1.5 + 1.35 * r), (0.14, lo + 2. + 1.35 * r)],
                5,
            );
        }
    } else {
        s.post(c, p, &[(r, lo + 1.35), (0., lo + 1.7 + 1.35 * r)], n);
    }
}

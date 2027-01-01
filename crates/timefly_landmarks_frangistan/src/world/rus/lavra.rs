//! The Trinity Lavra of Saint Sergius: a small white church over a saint, a big blue one with gold stars that
//! a tsar gave, and a bell tower taller than both. `+x` is east by a little north.
use super::*;

const BLUE: Colour = [62, 106, 160];
const SKY: Colour = [150, 190, 214];

pub(super) fn monastery(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let paved = phase == "now";
    s.block(
        if paved { FLAGS } else { GRASS },
        [0., -2., 124., 124.],
        0.,
        0.62,
    );
    s.placed(Vec2::new(-39.6, 44.), 0.35, |s| trinity(s, paved));
    if phase == "first" {
        yard(s);
        return;
    }
    s.placed(Vec2::new(5.8, 21.), 0., spirit);
    s.placed(Vec2::new(36., -25.), 0., dormition);
    if paved {
        s.placed(Vec2::new(-30., -44.), 0., bells);
        for (i, p) in [
            (-52., 4.),
            (-20., 12.),
            (30., 14.),
            (50., 14.),
            (52., 44.),
            (-14., 50.),
        ]
        .iter()
        .enumerate()
        {
            tree(s, Vec2::from(*p), 8., i);
        }
    }
}

/// The church of 1422, white, with one gold dome.
fn trinity(s: &mut Site, gold: bool) {
    let two = [WHITE, if gold { GOLD } else { LEAD }];
    white_box(s, two, [0., 0., 15., 14.], 12., [3, 3]);
    for (z, r, top) in [(-4.4, 2.2, 9.6), (0., 2.6, 10.2), (4.4, 2.2, 9.6)] {
        apses(s, two, 7.2, &[(z, r, top)]);
    }
    s.block(WHITE, [1., 0., 7., 7.], 12., 15.4);
    drum(
        s,
        two,
        Vec2::new(1., 0.),
        2.6,
        [15.2, 22.],
        if gold { Cap::Onion } else { Cap::Helmet },
    );
}

/// Huts of the first monks and a fence of logs.
fn yard(s: &mut Site) {
    for (i, p) in [
        (0., 30.),
        (12., 18.),
        (18., 0.),
        (10., -20.),
        (-10., -30.),
        (-34., -26.),
        (-46., -4.),
    ]
    .iter()
    .enumerate()
    {
        s.placed(Vec2::from(*p), 0.5 * i as f32, |s| {
            log_box(s, [0., 0., 7., 6.], [0., 3.4]);
            s.gabled(SHAKES, [0., 0., 8.6, 7.6], [3.3, 6.]);
            s.square_pane(DARK, Vec3::new(3.7, 1.5, 0.), Vec2::X, [0.8, 0.6]);
        });
    }
    let n = s.steps(150, 80, 40);
    for i in 0..n {
        let v = Vec2::from_angle(std::f32::consts::TAU * i as f32 / n as f32);
        if v.x < -0.98 {
            continue;
        }
        let p = Vec2::new(-8. + 50. * v.x, 48. * v.y);
        s.post(LOG, p, &[(0.7, 0.4), (0.7, 3.4), (0., 4.4)], 5);
    }
    for i in 0..5 {
        s.figure(
            [54, 52, 56],
            Vec2::new(-20. + 5. * i as f32, 14. - 2. * i as f32),
            LOW,
            1.7,
        );
    }
}

/// The church of the Holy Spirit, whose bells hang under its dome.
fn spirit(s: &mut Site) {
    let two = [WHITE, BLUE];
    white_box(s, two, [0., 0., 12., 11.], 11., [3, 3]);
    apses(
        s,
        two,
        5.8,
        &[(-3.4, 1.7, 8.4), (0., 2.1, 8.8), (3.4, 1.7, 8.4)],
    );
    let n = s.steps(12, 10, 8);
    s.post(WHITE, Vec2::ZERO, &[(3., 11.), (3., 15.6)], n);
    for i in 0..6 {
        let v = Vec2::from_angle(std::f32::consts::FRAC_PI_3 * i as f32);
        s.post(WHITE, 2.6 * v, &[(0.5, 15.5), (0.5, 18.6)], 6);
        s.post(GOLD, 1.3 * v, &[(0.7, 17.), (0.3, 18.)], 6);
    }
    s.post(
        WHITE,
        Vec2::ZERO,
        &[(3.1, 18.5), (3.1, 19.2), (0., 19.2)],
        n,
    );
    drum(s, two, Vec2::ZERO, 1.9, [19.1, 23.4], Cap::Onion);
}

/// The Dormition: five domes, four of them the colour of the evening.
fn dormition(s: &mut Site) {
    white_box(s, [WHITE, IRON], [-3., 0., 36., 28.], 25., [4, 3]);
    apses(
        s,
        [WHITE, IRON],
        14.6,
        &[
            (-10.6, 2.6, 19.),
            (-5.2, 2.6, 19.4),
            (0., 2.8, 19.8),
            (5.2, 2.6, 19.4),
            (10.6, 2.6, 19.),
        ],
    );
    let mid = Vec2::new(1., 0.);
    s.block(WHITE, [1., 0., 22., 21.], 24.9, 27.);
    drum(s, [WHITE, GOLD], mid, 4., [26.9, 39.], Cap::Onion);
    for (x, z) in [(-7.4, -7.), (-7.4, 7.), (9.4, -7.), (9.4, 7.)] {
        let p = mid + Vec2::new(x - 1., z);
        drum(s, [WHITE, BLUE], p, 3.1, [26.9, 35.6], Cap::Onion);
        if s.near() {
            // Stars.
            for i in 0..24 {
                let v = Vec2::from_angle(2.4 * i as f32);
                let y = 36.8 + 0.09 * i as f32;
                let r = 4.15 - 0.035 * (i as f32 - 8.).abs();
                s.square_pane(GOLD, point(p + r * v, y), v, [0.5, 0.5]);
            }
        }
    }
    s.block(WHITE, [-22.5, 0., 4., 7.], 0., 8.);
    s.gabled(IRON, [-22.5, 0., 4.6, 7.6], [7.9, 10.]);
    s.light(
        OAK,
        Vec3::new(-24.52, LOW, 0.),
        Vec2::NEG_X,
        [2.6, 5.],
        false,
    );
}

/// The bell tower: a house of two floors with four light floors on it, each a bit smaller, and a gold bowl.
fn bells(s: &mut Site) {
    s.block(SKY, [0., 0., 27., 27.], 0., 14.);
    s.block(WHITE, [0., 0., 28., 28.], 13.8, 14.8);
    for v in SIDES {
        for t in bays(27., 5) {
            let p = 13.5 * v + t * v.perp();
            s.light(PANE, point(p, 2.), v, [1.9, 3.6], false);
            s.light(PANE, point(p, 8.), v, [1.7, 3.2], false);
            let q = 13.7 * v + (t + 2.6) * v.perp();
            s.post(WHITE, q, &[(0.5, 0.), (0.5, 13.9)], 6);
        }
    }
    let mut lo = 14.8;
    for (half, high) in [(7.6, 16.), (6.8, 14.4), (6., 13.), (5.2, 11.)] {
        let hi = lo + high;
        s.block(SKY, [0., 0., 1.5 * half, 1.5 * half], lo, hi);
        for a in SIDES {
            let p = half * 0.78 * (a + a.perp());
            for t in [-0.9, 0.9] {
                s.post(WHITE, p + t * a, &[(0.55, lo), (0.5, hi - 1.)], 8);
            }
            s.light(
                DARK,
                point(0.76 * half * a, lo + 1.),
                a,
                [0.9 * half, high - 3.],
                false,
            );
            s.post(
                GOLD,
                0.82 * half * a,
                &[(0.24 * half, hi - 6.), (0.1 * half, hi - 4.)],
                8,
            );
        }
        s.block(WHITE, [0., 0., 2. * half, 2. * half], hi - 1.1, hi);
        lo = hi;
    }
    s.post(SKY, Vec2::ZERO, &[(3.8, lo), (3.4, lo + 5.)], 12);
    s.post(
        GOLD,
        Vec2::ZERO,
        &[
            (3.6, lo + 4.9),
            (4.4, lo + 6.6),
            (3.8, lo + 8.),
            (1.2, lo + 9.2),
            (1.2, lo + 10.6),
            (0., lo + 12.2),
        ],
        12,
    );
    cross(s, Vec2::ZERO, lo + 12., 3.2);
}

//! The Novodevichy Convent: a white cathedral with five domes, and east of it a red and white bell tower like
//! a stack of eight-sided boxes. `+x` is where the apses look, south-east.
use super::*;

pub(super) fn convent(s: &mut Site) {
    let first = s.phase == Some("first");
    s.block(
        if first { GRASS } else { FLAGS },
        [14., 0., 112., 66.],
        0.,
        0.62,
    );
    cathedral(s, first);
    if !first {
        s.placed(Vec2::new(56., 0.), 0., bells);
        for (i, p) in [
            (34., -24.),
            (36., 24.),
            (62., 26.),
            (-32., 26.),
            (-32., -26.),
            (64., -26.),
        ]
        .iter()
        .enumerate()
        {
            tree(s, Vec2::from(*p), 9., i);
        }
    }
}

fn cathedral(s: &mut Site, first: bool) {
    let two = [WHITE, if first { LEAD } else { IRON }];
    // The porch round three sides, up a floor.
    s.block(WHITE, [-6., 2., 36., 34.], 0., 4.);
    for v in [Vec2::Y, Vec2::NEG_Y, Vec2::NEG_X] {
        let (half, long) = if v.x != 0. { (18., 34.) } else { (17., 36.) };
        let c = Vec2::new(-6., 2.) + half * v;
        for t in bays(long, 7) {
            let p = c + t * v.perp();
            s.light(DARK, point(p, LOW), v, [2.6, 3.], false);
            if !first {
                s.light(PANE, point(p, 5.4), v, [2.2, 2.6], false);
            }
        }
    }
    if first {
        s.block(OAK, [-6., 2., 36.6, 34.6], 3.9, 4.2);
        for v in [Vec2::Y, Vec2::NEG_Y, Vec2::NEG_X] {
            let (half, long) = if v.x != 0. { (17.6, 34.) } else { (16.6, 36.) };
            for t in bays(long, 12) {
                let p = Vec2::new(-6., 2.) + half * v + t * v.perp();
                s.block(OAK, [p.x, p.y, 0.3, 0.3], 4., 7.4);
            }
        }
        s.taper(SHAKES, [-6., 2., 37., 35.], 7.3, 9.2, [26., 22.]);
    } else {
        s.block(WHITE, [-6., 2., 36., 34.], 3.9, 9.);
        s.taper(IRON, [-6., 2., 37., 35.], 8.9, 10.8, [26., 22.]);
    }
    s.climb(
        WHITE,
        Vec3::new(-37., 0.6, 5.),
        Vec3::new(-24., 4., 5.),
        6.,
        0.,
    );
    white_box(s, two, [-6., 0., 26., 21.], 21., [4, 3]);
    apses(
        s,
        two,
        6.8,
        &[
            (-8.6, 2.4, 13.),
            (-4., 3., 16.4),
            (0., 3.4, 17.),
            (4., 3., 16.4),
            (8.6, 2.4, 13.),
        ],
    );
    let mid = Vec2::new(-3.5, 0.);
    s.block(WHITE, [mid.x, 0., 17., 16.], 20.9, 23.);
    let (gold, cap) = if first {
        (LEAD, Cap::Helmet)
    } else {
        (GOLD, Cap::Onion)
    };
    drum(s, [WHITE, gold], mid, 3.2, [22.9, 32.6], cap);
    for (x, z) in [(-6., -5.6), (-6., 5.6), (6., -5.6), (6., 5.6)] {
        drum(
            s,
            [WHITE, if first { LEAD } else { DARK }],
            mid + Vec2::new(x, z),
            2.3,
            [22.9, 29.6],
            cap,
        );
    }
}

/// Six floors, each with eight sides, red with white lace, and a gold onion at seventy-two metres.
fn bells(s: &mut Site) {
    let floors = [
        (8.6, 11.),
        (8., 11.),
        (6.6, 12.),
        (6., 9.),
        (4.8, 9.),
        (3.6, 6.),
    ];
    let mut lo = 0.;
    for (i, (r, high)) in floors.into_iter().enumerate() {
        let hi = lo + high;
        s.post(BRICK, Vec2::ZERO, &[(r, lo), (r, hi)], 8);
        s.post(
            WHITE,
            Vec2::ZERO,
            &[
                (1.04 * r, hi - 1.2),
                (1.13 * r, hi - 0.6),
                (1.13 * r, hi),
                (0., hi),
            ],
            8,
        );
        for k in 0..8 {
            let v = Vec2::from_angle(std::f32::consts::FRAC_PI_4 * (k as f32 + 0.5));
            let w = Vec2::from_angle(std::f32::consts::FRAC_PI_4 * k as f32);
            s.post(
                WHITE,
                1. * r * w,
                &[(0.07 * r + 0.12, lo), (0.07 * r + 0.12, hi - 0.4)],
                6,
            );
            let at = 0.925 * r * v;
            let bell = i % 2 == 1;
            let [wide, tall] = if bell {
                [0.5 * r, 0.7 * high]
            } else {
                [0.26 * r, 0.44 * high]
            };
            s.light(
                WHITE,
                point(at, lo + 0.1 * high),
                v,
                [wide + 0.7, tall + 0.6],
                false,
            );
            s.light(
                DARK,
                point(at + 0.05 * v, lo + 0.1 * high + 0.1),
                v,
                [wide, tall],
                false,
            );
            // Little white points on every roof.
            if s.near() {
                s.post(
                    WHITE,
                    1.08 * r * w,
                    &[(0.3, hi), (0.3, hi + 0.8), (0., hi + 1.8)],
                    5,
                );
            }
        }
        lo = hi;
    }
    s.post(WHITE, Vec2::ZERO, &[(2., lo - 0.1), (1.7, lo + 2.6)], 8);
    s.onion(GOLD, Vec2::ZERO, lo + 2.5, [2.1, 7.4], 0.42);
    cross(s, Vec2::ZERO, lo + 9.6, 2.8);
}

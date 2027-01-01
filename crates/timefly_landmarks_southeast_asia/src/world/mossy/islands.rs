//! Three lots of islands. Each one's got its own rabbit, or snail, or tree, and won't swap.
use super::*;

/// Yakushima: one tree, high up. It's got so many years on it that it's stopped being tree-shaped.
pub(super) fn sugi(s: &mut Site) {
    let phase = s.phase.unwrap_or("deck");
    let half = [150., 130.];
    let gully = [
        (-150., 34., 1.6),
        (-40., 46., 2.),
        (30., 40., 2.),
        (150., 74., 2.4),
    ];
    let high = |p: Vec2| {
        2. + 46. * ease(40., -120., p.y)
            + 2.2 * ease(0., 7., along(p, &gully))
            + 1.6 * wobble(p, 0.09, 0.1)
    };
    ground(s, half, [116, 100], high, |p, _, _| {
        if along(p, &gully) < 0. {
            [186, 208, 200]
        } else {
            mix(
                [92, 124, 58],
                [122, 104, 78],
                0.4 + 0.7 * wobble(p, 0.13, 0.11),
            )
        }
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    let old = Vec2::new(0., 0.);
    let deck = Vec2::new(0., 17.);
    firs(s, half, 420, 24., lo, |p| {
        p.distance(old) > 14.
            && p.distance(deck) > 12.
            && along(p, &gully) > 2.
            && !(p.x.abs() < 14. && p.y > 0.)
    });
    // Sixteen metres round. The lumps are where it's thought about things.
    let y = lo(old);
    let c = [146, 122, 98];
    s.post(
        c,
        old,
        &[
            (4.6, y - 1.),
            (3.1, y + 1.4),
            (2.6, y + 5.),
            (2.7, y + 8.),
            (1.7, y + 12.),
            (0.7, y + 19.),
        ],
        s.steps(14, 10, 8),
    );
    for i in 0..s.steps(13, 13, 8) {
        let v = Vec2::from_angle(2.4 * i as f32);
        s.boulder(
            tone(c, (i % 4) as i32 * 6 - 10),
            old + 2.3 * v,
            y + 1. + 0.72 * i as f32,
            0.9 + 0.5 * odd(i + 7),
        );
    }
    for (i, (a, up, l)) in [
        (0.4, 10., 7.),
        (2.3, 11.4, 6.4),
        (3.9, 9.4, 7.4),
        (5.2, 12.8, 5.6),
        (1.4, 14.6, 4.6),
        (4.6, 16., 4.),
    ]
    .into_iter()
    .enumerate()
    {
        let v = Vec2::from_angle(a);
        s.beam(
            c,
            point(old + v, y + up),
            point(old + l * v, y + up + 2.8),
            0.46,
        );
        s.boulder(
            tone([72, 106, 62], (i % 3) as i32 * 8 - 8),
            old + l * v,
            y + up + 3.6,
            2.5,
        );
    }
    s.boulder([78, 112, 66], old, y + 20.4, 2.9);
    if s.near() {
        for (x, z, t) in [(9., 6., 2.), (12., 8., 2.4), (-12., 9., 0.4)] {
            let p = Vec2::new(x, z);
            beast(s, [146, 108, 74], p, t, lo(p), [0.9, 0.36, 0.42], 0.5);
        }
        // There's a monkey on that deer. They've got an arrangement.
        let p = Vec2::new(12., 8.);
        s.boulder([142, 132, 118], p, lo(p) + 1.2, 0.26);
    }
    match phase {
        "cut" => {
            for (x, z) in [(-22., 14.), (24., 8.), (-30., -8.), (34., -14.), (18., 30.)] {
                let p = Vec2::new(x, z);
                s.post(
                    [164, 132, 98],
                    p,
                    &[(2., lo(p) - 0.5), (1.5, lo(p) + 2.6), (0., lo(p) + 2.62)],
                    9,
                );
            }
            for i in 0..5 {
                let p = Vec2::new(22. + 0.7 * i as f32, 20.);
                s.block(
                    [186, 152, 108],
                    [p.x, p.y, 0.6, 1.6],
                    lo(p) - 0.2,
                    lo(p) + 0.9,
                );
            }
            folk(
                s,
                &[(20., 9.), (26., 11.), (19., 22.)],
                lo(Vec2::new(21., 14.)),
            );
        }
        "found" => folk(s, &[(4., 9.)], lo(Vec2::new(4., 9.))),
        "deck" => {
            let y = lo(deck) + 3.;
            s.block(OAK, [deck.x, deck.y, 14., 5.], y - 0.3, y);
            for a in [-6.6, 0., 6.6] {
                for b in [-2.2, 2.2] {
                    s.block(OAK, [deck.x + a, deck.y + b, 0.3, 0.3], y - 6., y + 1.1);
                }
            }
            for b in [-2.4, 2.4] {
                s.block(OAK, [deck.x, deck.y + b, 14., 0.12], y + 0.95, y + 1.1);
            }
            for i in 0..12 {
                let q = deck + Vec2::new(0., 3. + 0.7 * i as f32);
                s.block(OAK, [q.x, q.y, 2.2, 0.7], lo(q) - 1., y - 0.26 * i as f32);
            }
            folk(s, &[(-4., 16.), (-2., 16.4), (1., 15.8), (4., 16.6)], y);
        }
        _ => {}
    }
}

/// Kinsakubaru, on Amami. Black rabbits, and ferns the size of umbrellas for a horse.
pub(super) fn rabbits(s: &mut Site) {
    let phase = s.phase.unwrap_or("mended");
    let half = [140., 120.];
    let path = [
        (-140., 12., 1.3),
        (-50., 26., 1.3),
        (10., 10., 1.3),
        (44., 16., 1.3),
    ];
    let high = |p: Vec2| {
        1.6 + 30. * ease(-6., -110., p.y)
            + 9. * ease(50., 110., p.y)
            + 1.5 * wobble(p, 0.08, 0.1) * ease(1., 8., along(p, &path))
    };
    let trail = phase != "quiet";
    ground(s, half, [112, 96], high, |p, _, _| {
        if trail && along(p, &path) < 0. {
            [168, 148, 118]
        } else {
            mix(
                [72, 102, 50],
                [102, 118, 58],
                0.5 + 0.6 * wobble(p, 0.12, 0.13),
            )
        }
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    let oak = Vec2::new(48., -6.);
    jungle(s, half, 420, [12., 0.], lo, |p| {
        p.distance(oak) > 15. && along(p, &path) > 9. && p.distance(Vec2::new(0., 18.)) > 22.
    });
    for i in 0..s.steps(130, 90, 44) {
        let u = Vec2::new(2. * odd(i + 71) - 1., 2. * odd(i + 871) - 1.);
        let p = u * Vec2::new(116., 74.) + Vec2::new(0., 4.);
        if along(p, &path) > 3. && p.distance(oak) > 8. {
            tree_fern(s, p, lo(p), 5. + 4.4 * odd(i + 1471));
        }
    }
    // The oak. It's got walls instead of roots.
    let y = lo(oak);
    s.post(
        [152, 136, 114],
        oak,
        &[(1.4, y - 0.5), (0.9, y + 5.), (0.7, y + 13.)],
        9,
    );
    for k in 0..7 {
        let v = Vec2::from_angle(0.9 * k as f32);
        s.placed(oak, 0.9 * k as f32, |s| {
            s.taper(
                [152, 136, 114],
                [2.2, 0., 3.6, 0.26],
                y - 1.,
                y + 2.6,
                [0.6, 0.16],
            );
        });
        s.boulder(
            tone([62, 102, 50], k * 4 - 12),
            oak + 4. * v,
            y + 14. + (k % 2) as f32,
            3.6,
        );
    }
    s.boulder([72, 112, 56], oak, y + 17., 4.6);
    let n = match phase {
        "mongoose" => 1,
        _ => 7,
    };
    for i in 0..n {
        let p = Vec2::new(-14. + 5. * i as f32, 20. + 3. * (i % 3) as f32);
        rabbit(s, p, 1.7 * i as f32, lo(p));
    }
    if phase == "mongoose" {
        for i in 0..5 {
            let p = Vec2::new(-4. + 4. * i as f32, 22. - 2. * (i % 2) as f32);
            beast(
                s,
                [152, 124, 88],
                p,
                0.6 * i as f32,
                lo(p),
                [0.8, 0.26, 0.24],
                0.16,
            );
        }
    }
    if phase == "mended" {
        folk(
            s,
            &[(-24., 22.), (-22., 21.), (-19., 20.)],
            lo(Vec2::new(-22., 21.)),
        );
    }
}

/// A very old sort of rabbit, from before ears were in. Drawn big, or you'd miss it, and it would let you.
fn rabbit(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    if !s.near() {
        return;
    }
    let c = [62, 50, 46];
    s.placed(p, turn, |s| {
        s.boulder(c, Vec2::ZERO, lo + 0.4, 0.46);
        s.boulder(c, Vec2::new(0.46, 0.), lo + 0.66, 0.28);
        for z in [-0.12, 0.12] {
            s.rod(
                c,
                Vec3::new(0.4, lo + 0.86, z),
                Vec3::new(0.3, lo + 1.16, z),
                0.07,
            );
        }
        s.boulder([232, 226, 216], Vec2::new(0.68, 0.14), lo + 0.72, 0.05);
    });
}

/// Minamijima, in the Ogasawara Islands. There's a pond in the middle, and the sea comes to it through a hole.
pub(super) fn pond(s: &mut Site) {
    let phase = s.phase.unwrap_or("visit");
    let half = [560., 250.];
    // Out from the middle: less than nothing is dry.
    let coast = |p: Vec2| {
        let q = p / Vec2::new(3.2, 1.);
        let a = q.y.atan2(q.x);
        q.length() - 128. - 13. * (3. * a + 0.6).sin() - 7. * (8. * a).sin() - 4. * (17. * a).sin()
    };
    let hole = |p: Vec2| ((p - Vec2::new(0., 40.)) / Vec2::new(46., 34.)).length() * 34. - 34.;
    let gate = |p: Vec2| (p.x - 6.).abs() - 11.;
    let high = |p: Vec2| {
        let c = coast(p);
        if c > 0. {
            return (-0.5 * c).max(-34.);
        }
        let rim = 26. * ease(-2., -13., c)
            + 12. * ease(-10., -44., c)
            + 3. * wobble(p, 0.21, 0.19)
            + 4. * wobble(p, 0.05, 0.06);
        let bowl = ease(0., 30., hole(p));
        let dry = 0.8 + rim * bowl;
        let sunk = if hole(p) < 0. { -1.4 } else { dry };
        // The way in, under the arch.
        if gate(p) < 0. && p.y > 60. { -2. } else { sunk }
    };
    isle(s, half, [236, 136], high, |p, y, steep| {
        if y < 0.1 {
            return mix([132, 214, 204], [28, 92, 142], -y / 12.);
        }
        if hole(p) < 24. && y < 9. {
            return [240, 232, 208];
        }
        let c = mix(
            [112, 142, 78],
            [142, 152, 92],
            0.5 + 0.5 * wobble(p, 0.1, 0.12),
        );
        mix(c, [176, 172, 160], 1.3 * steep - 0.5)
    });
    // Water, over all the wet bits.
    s.block([72, 162, 172], [2., 62., 92., 118.], -1.3, -0.1);
    s.beam(
        [176, 172, 160],
        Vec3::new(-11., 15., 126.),
        Vec3::new(24., 15., 126.),
        8.,
    );
    s.beam(
        [168, 164, 152],
        Vec3::new(-11., 13., 114.),
        Vec3::new(24., 13., 114.),
        8.,
    );
    for i in 0..s.steps(130, 80, 24) {
        let u = Vec2::new(2. * odd(i + 3) - 1., 2. * odd(i + 603) - 1.);
        let p = Vec2::new(360., 118.) * u;
        if coast(p) < -18. && hole(p) > 34. && gate(p) > 6. {
            s.boulder([168, 164, 152], p, high(p) + 0.4, 1.4 + 1.6 * odd(i + 903));
        }
    }
    for i in 0..9 {
        let p = Vec2::new(-30. + 7. * i as f32, 9. - 0.8 * (i % 4) as f32);
        if s.near() {
            let y = high(p).max(0.4);
            s.placed(p, 0.7 * i as f32, |s| {
                s.boulder([104, 112, 76], Vec2::ZERO, y + 0.2, 0.66);
                s.boulder([122, 126, 92], Vec2::new(0.76, 0.), y + 0.24, 0.2);
            });
        }
    }
    for i in 0..60 {
        // Snail shells. They've been empty for a thousand years, and they're all still lying where they stopped.
        let p = Vec2::new(-34. + 68. * odd(i + 31), 4. + 10. * odd(i + 331));
        if s.full() && hole(p) > 1. {
            s.boulder(LIME, p, high(p) + 0.1, 0.16);
        }
    }
    for i in 0..6 {
        let at = Vec3::new(
            -70. + 27. * i as f32,
            48. + 5. * (i % 3) as f32,
            -30. + 16. * (i % 4) as f32,
        );
        glider(s, [112, 96, 82], at, 0.8 * i as f32, 1.8);
    }
    match phase {
        "whalers" => {
            s.placed(Vec2::new(40., 206.), 0.3, |s| {
                let hull = [
                    [-17., 0.],
                    [-14., -4.2],
                    [12., -4.2],
                    [18., 0.],
                    [12., 4.2],
                    [-14., 4.2],
                ]
                .map(Vec2::from);
                s.polygon([92, 72, 58], &hull, -1., 4.);
                for (x, h) in [(-10., 21.), (0., 25.), (10., 22.)] {
                    s.rod(OAK, Vec3::new(x, 3., 0.), Vec3::new(x, h, 0.), 0.24);
                    for k in 0..2 {
                        let lo = 8. + 7. * k as f32;
                        s.block(
                            [232, 224, 202],
                            [x + 0.6, 0., 0.24, 9.4 - 2. * k as f32],
                            lo,
                            lo + 5.6,
                        );
                    }
                }
            });
            launch(
                s,
                [152, 122, 92],
                Vec2::new(8., 82.),
                1.5,
                -0.1,
                &[(0., 0.), (1.2, 0.)],
            );
            folk(s, &[(-8., 6.), (-5., 5.4)], 1.2);
        }
        "goats" => {
            for i in 0..9 {
                let p = Vec2::new(-70. + 15. * i as f32, -40. + 8. * (i % 3) as f32);
                beast(
                    s,
                    [[226, 220, 206], [92, 80, 72]][i % 2],
                    p,
                    0.9 * i as f32,
                    high(p),
                    [1., 0.4, 0.5],
                    0.5,
                );
            }
        }
        "visit" => {
            launch(
                s,
                LIME,
                Vec2::new(8., 84.),
                1.5,
                -0.1,
                &[(0., 0.), (1.2, 0.)],
            );
            folk(s, &[(-18., 4.), (-16., 4.6), (-13., 4.2), (12., 4.)], 1.6);
        }
        _ => {}
    }
}

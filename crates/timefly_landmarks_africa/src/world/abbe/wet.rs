//! Places that come with water already in.
use super::*;
use crate::world::falls::Fall;

/// River Number Two. There's a hill with trees all over it, and then there's the whitest beach you ever saw, and the river
/// can't make its mind up which way round to go.
pub(super) fn number_two(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [260., 220.];
    let coast = |p: Vec2| p.y - 84. + 7. * (0.018 * p.x).sin();
    // The river comes down the middle, has a wander along behind the sand, and then goes in.
    let river = |p: Vec2| {
        let bend = 64. * ease(0., 70., p.y) - 22. * ease(-80., 0., p.y);
        (p.x - bend).abs() - 11. - 10. * ease(60., 110., p.y)
    };
    let high = move |p: Vec2| {
        let side = ease(254., 200., p.x.abs()) * ease(-214., -150., p.y);
        let hill = 62. * ease(-46., -130., p.y + 20. * slow(p, 0.02)) * ease(20., 90., river(p));
        let sand = ease(0., -16., coast(p)) * ease(0., 8., river(p));
        LOW + side * sand * (1.7 + 1.3 * ease(-22., -50., coast(p)) + hill)
    };
    ground(s, half, [132, 112], high, |p, y, _| {
        let d = coast(p).max(-river(p));
        if y < LOW + 0.2 {
            return if p.y < 20. {
                [92, 116, 96]
            } else {
                mix([136, 206, 196], [36, 102, 142], ease(4., 110., d))
            };
        }
        let green = mix([82, 122, 66], [106, 132, 72], 0.5 + 0.8 * slow(p, 0.04));
        mix([246, 238, 216], green, ease(-34., -52., coast(p)))
    });
    // And the sand it's left lying about in the middle.
    for (x, z, l, w) in [
        (40., 64., 34., 8.),
        (66., 78., 26., 7.),
        (88., 60., 18., 6.),
    ] {
        s.placed(Vec2::new(x, z), 0.5, |s| {
            s.taper(
                [246, 238, 216],
                [0., 0., l, w],
                LOW - 0.5,
                LOW + 0.6,
                [0.7 * l, 0.5 * w],
            );
        });
    }
    forest(s, half, if now { 210 } else { 270 }, high, |p| {
        river(p) < 6. || coast(p) > -64. || (now && p.x < -40. && p.y > -46.)
    });
    for i in 0..s.steps(14, 10, 6) {
        let p = Vec2::new(-190. + 24. * i as f32, 34. + 9. * odd(i));
        if river(p) > 6. {
            super::super::oases::palm(s, p, high(p), 8. + 3. * odd(i));
        }
    }
    for i in 0..5 {
        let p = Vec2::new(-90. + 17. * i as f32, 66. + 6. * odd(i));
        super::super::ylang::shores::turtle(s, p, 1.57, high(p));
    }
    if now {
        for i in 0..6 {
            let p = Vec2::new(-170. + 19. * i as f32, 22.);
            let y = high(p);
            s.block([226, 206, 166], [p.x, p.y, 7., 5.], y - 1., y + 2.6);
            s.taper(THATCH, [p.x, p.y, 9., 7.], y + 2.5, y + 5., [3., 0.5]);
            s.block(DARK, [p.x, p.y + 2.53, 1., 0.1], y, y + 2.);
        }
        let all: Vec<_> = (0..12)
            .map(|i| (-170. + 11. * i as f32, 50. + 14. * odd(i)))
            .collect();
        for q in all {
            folk(s, &[q], high(q.into()));
        }
    } else {
        for i in 0..4 {
            let p = Vec2::new(-150. + 13. * i as f32, 16. + 6. * odd(i));
            hut(s, p, high(p), 2.7);
        }
        folk(
            s,
            &[(-120., 50.), (-118., 50.6)],
            high(Vec2::new(-119., 50.)),
        );
    }
    canoe(s, Vec2::new(-60., 112.), 0.4, LOW);
    canoe(s, Vec2::new(30., 100.), 2.4, LOW);
}

/// A dodo. He's as big as a turkey and he isn't worried about anything. He should've been.
fn dodo(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    if !s.near() {
        return;
    }
    let c: Colour = [142, 136, 132];
    s.placed(p, turn, |s| {
        s.boulder(c, Vec2::ZERO, lo + 0.26, 0.4);
        s.beam(
            tone(c, 10),
            Vec3::new(0.24, lo + 0.6, 0.),
            Vec3::new(0.36, lo + 0.98, 0.),
            0.12,
        );
        s.block([206, 190, 166], [0.5, 0., 0.34, 0.12], lo + 0.88, lo + 1.02);
        s.block(WHITE, [-0.4, 0., 0.2, 0.22], lo + 0.6, lo + 0.8);
        for z in [-0.14, 0.14] {
            s.rod(
                [216, 186, 96],
                Vec3::new(0., lo + 0.34, z),
                Vec3::new(0.04, lo - 0.05, z),
                0.05,
            );
        }
    });
}

/// The gorges. It rains on the top every day, and then it all has to get down again, and there's four ways.
pub(super) fn gorges(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [250., 210.];
    // It's a horseshoe: you're up on the left of it, and the rain's at the back.
    let gap = |p: Vec2| {
        let mid = 16. * (0.02 * p.y).sin();
        let w = 46. + 0.16 * (p.y + 120.).max(0.);
        (p.x - mid).abs().max(-70. - p.y + 0.) - w + 9. * slow(p, 0.045)
    };
    let high = move |p: Vec2| {
        let side = ease(244., 196., p.x.abs()) * ease(204., 150., p.y.abs());
        let wall = 84. * ease(-4., 34., gap(p));
        LOW + side * (3. + 9. * ease(-40., -6., gap(p)) + wall + 2. * slow(p, 0.05)).max(0.)
    };
    let stream = |p: Vec2| (p.x - 16. * (0.02 * p.y).sin()).abs();
    ground(s, half, [124, 104], high, |p, y, steep| {
        if y < LOW + 30. && stream(p) < 4. {
            return [92, 132, 126];
        }
        let green = mix([72, 116, 62], [102, 136, 72], 0.5 + 0.8 * slow(p, 0.04));
        mix(green, [92, 84, 78], 0.8 * ease(1.6, 3., steep))
    });
    for (x, wide) in [(-34., 3.4), (-6., 5.), (22., 3.), (46., 4.)] {
        // Look for the edge from the bottom up, and put the water on it.
        let mut z = -80.;
        while high(Vec2::new(x, z)) < LOW + 82. && z > -150. {
            z -= 1.;
        }
        let y = high(Vec2::new(x, z));
        s.block([136, 166, 166], [x, z - 7., wide, 18.], y - 2., y + 0.4);
        let foot = LOW + 14.;
        s.waterfall(Fall {
            lip: Vec3::new(x, y + 0.3, z + 2.),
            out: Vec2::Y,
            wide,
            drop: y - foot,
            throw: 24.,
        });
    }
    wood(s, half, if now { 300 } else { 380 }, 11., high, |p| {
        stream(p) < 12. || (p.y < -60. && p.x > -50. && p.x < 62.) || {
            p.distance(Vec2::new(-112., 30.)) < 26.
        }
    });
    let p = Vec2::new(-150., -30.);
    bush(s, p, high(p), 17., 1);
    let look = Vec2::new(-110., 30.);
    let y = high(look);
    if now {
        s.block([172, 166, 156], [look.x, look.y, 16., 11.], y - 6., y + 1.);
        for (x, z, l, w) in [
            (0., 5.3, 16., 0.2),
            (0., -5.3, 16., 0.2),
            (7.9, 0., 0.2, 10.8),
        ] {
            s.block(
                [112, 96, 82],
                [look.x + x, look.y + z, l, w],
                y + 1.9,
                y + 2.1,
            );
            s.block(
                [122, 116, 106],
                [look.x + x, look.y + z, l, w],
                y + 1.,
                y + 1.4,
            );
        }
        folk(
            s,
            &[(-106., 27.), (-105., 30.), (-106.5, 33.), (-113., 31.)],
            y + 1.,
        );
    } else {
        for i in 0..7 {
            let p = look + Vec2::new(-9. + 3.4 * i as f32, 9. * (odd(i) - 0.5));
            dodo(s, p, 6. * odd(i), high(p));
        }
    }
    // Pink pigeons. They're pigeons, and they're pink.
    for i in 0..if now { 5 } else { 9 } {
        let p = look + Vec2::new(-12. + 3. * i as f32, -14. + 5. * odd(i));
        bird(s, [226, 172, 172], p, 6. * odd(i), high(p), 0.1);
    }
}

/// One of the Rusizi's palms. It starts as one tree, and then it has an argument and it's two.
fn forked(s: &mut Site, p: Vec2, lo: f32, h: f32, i: usize) {
    let bark: Colour = [142, 126, 106];
    let mid = Vec3::new(p.x, lo + 0.45 * h, p.y);
    s.beam(bark, Vec3::new(p.x, lo - 0.5, p.y), mid, 0.5);
    for k in [-1., 1.] {
        let v = Vec2::from_angle(i as f32) * k * 0.17 * h;
        let top = Vec3::new(p.x + v.x, lo + 0.86 * h, p.y + v.y);
        s.beam(bark, mid, top, 0.38);
        let q = Vec2::new(top.x, top.z);
        let c = tone([112, 136, 92], (i % 4) as i32 * 7 - 10);
        let rows = [
            (0.03 * h, top.y - 0.08 * h),
            (0.15 * h, top.y),
            (0.1 * h, top.y + 0.09 * h),
            (0., top.y + 0.14 * h),
        ];
        s.post(c, q, &rows, s.steps(8, 6, 5));
    }
}

/// The Rusizi. It's brown, and the lake's blue, and where they meet they won't mix, like two people at a wedding.
pub(super) fn rusizi(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [280., 240.];
    let river = |p: Vec2| {
        let fork = 0.44 * (p.y - 30.).max(0.);
        let mid = 26. * (0.014 * p.y).sin();
        ((p.x - mid).abs() - fork).abs() - 19.
    };
    let lake = |p: Vec2| p.y - 128. + 0.0011 * p.x * p.x + 8. * slow(p, 0.03);
    let high = move |p: Vec2| {
        let side = ease(274., 220., p.x.abs()) * ease(-234., -180., p.y);
        let d = ease(0., 9., river(p)) * ease(0., -14., lake(p));
        LOW + side * d * (1.5 + 0.8 * ease(20., 70., river(p)) + 0.3 * slow(p, 0.05))
    };
    ground(s, half, [136, 116], high, |p, y, _| {
        if y < LOW + 0.15 {
            let blue = mix([82, 142, 156], [36, 86, 122], ease(20., 110., lake(p)));
            let brown = ease(30., -20., river(p)) * ease(76., 10., lake(p));
            return mix(blue, [172, 126, 86], brown);
        }
        let grass = mix([132, 152, 76], [166, 160, 92], 0.5 + 0.8 * slow(p, 0.03));
        mix(
            [196, 172, 126],
            grass,
            ease(3., 14., river(p).min(-lake(p))),
        )
    });
    for i in 0..s.steps(64, 46, 20) {
        let p = Vec2::new(-210. + 420. * odd(i + 2), -180. + 200. * odd(i + 102));
        if river(p) > 14. {
            forked(s, p, high(p), 8. + 4. * odd(i), i);
        }
    }
    let p = Vec2::new(-80., -90.);
    forked(s, p, high(p), 14., 1);
    for i in 0..if now { 9 } else { 16 } {
        let p = Vec2::new(
            -12. + 9. * (i % 4) as f32 + 4. * odd(i),
            -96. + 15. * (i / 4) as f32,
        );
        hippo(s, p, 6. * odd(i), LOW);
    }
    for i in 0..4 {
        let p = Vec2::new(-46. - 6. * i as f32, -50. + 11. * i as f32);
        croc(s, p, 0.6, high(p));
    }
    for i in 0..18 {
        let p = Vec2::new(
            90. + 9. * (i % 6) as f32,
            62. + 8. * (i / 6) as f32 + 4. * odd(i),
        );
        bird(s, [136, 96, 72], p, 6. * odd(i), high(p).max(LOW), 0.2);
    }
    for i in 0..if now { 5 } else { 12 } {
        let p = Vec2::new(-170. + 8. * i as f32, -20. + 24. * odd(i));
        beast(s, KOB, p, 6. * odd(i), high(p));
    }
    if now {
        canoe(s, Vec2::new(18., 10.), 1.6, LOW);
        canoe(s, Vec2::new(150., 180.), 0.4, LOW);
        folk(s, &[(-64., 20.), (-62.5, 20.6)], high(Vec2::new(-63., 20.)));
    } else {
        for i in 0..6 {
            let p = Vec2::new(110. + 12. * i as f32, -70. + 20. * odd(i));
            elephant(s, p, 0.5 * odd(i), high(p), if i == 4 { 0.5 } else { 1. });
        }
    }
}

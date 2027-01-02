//! The wet ones. I did them in the order I got wet.
use super::*;

/// Lealui. The king lives on a lump. Every year the whole floor turns into a lake, and the lump stays up, and the king gets in a boat.
pub(super) fn lealui(s: &mut Site) {
    let wet = s.phase == Some("flood");
    let half = [300., 250.];
    let lump = |p: Vec2| {
        (p / Vec2::new(150., 118.)).length() * (1. + 0.07 * (3. * p.to_angle() + 1.).sin())
    };
    let canal = |p: Vec2| (p.y - 172. - 9. * (0.02 * p.x).sin()).abs();
    let high = |p: Vec2| {
        let up = 3.6 * ease(1.12, 0.94, lump(p));
        if wet {
            return LOW + up;
        }
        LOW + 1.2 * ease(7., 13., canal(p)) + 0.24 * slow(p, 0.04) * ease(13., 20., canal(p)) + up
    };
    ground(s, half, [140, 118], high, |p, y, _| {
        if y < LOW + 0.1 {
            return mix([72, 116, 132], [96, 142, 146], 0.5 + 0.8 * slow(p, 0.03));
        }
        mix([212, 196, 166], [122, 152, 82], ease(0.86, 1.02, lump(p)))
    });
    let y = LOW + 3.7;
    // The fence round the king. It's reeds, and the ends stick up. Nobody else is allowed a pointy one.
    let reed: Colour = [192, 166, 112];
    for (x, z, l, w) in [
        (0., -62., 104., 0.5),
        (-52., -28., 0.5, 68.),
        (52., -28., 0.5, 68.),
        (-31., 6., 42., 0.5),
        (31., 6., 42., 0.5),
    ] {
        s.block(reed, [x, z, l, w], y - 0.8, y + 2.6);
        let n = s.steps((l.max(w) / 3.4) as usize, (l.max(w) / 9.) as usize, 2);
        for i in 0..=n {
            let t = i as f32 / n as f32 - 0.5;
            let p = Vec2::new(x + t * (l - 0.5), z + t * (w - 0.5));
            s.post(reed, p, &[(0.34, y), (0.26, y + 2.9), (0., y + 3.9)], 5);
        }
    }
    // His house. It's a boat's roof, and it's enormous.
    let wall: Colour = [222, 202, 168];
    s.block(wall, [0., -40., 30., 12.], y - 0.6, y + 4.2);
    s.taper(THATCH, [0., -40., 35., 17.], y + 3.6, y + 12., [24., 1.]);
    s.block([72, 58, 48], [0., -33.9, 2.6, 0.3], y, y + 3.);
    for x in [-10., -5., 5., 10.] {
        s.block([92, 76, 62], [x, -33.9, 1.3, 0.3], y + 1.2, y + 2.8);
    }
    for (x, z, l, w, h) in [
        (-34., -44., 15., 9., 6.),
        (35., -42., 17., 9., 6.4),
        (-34., -14., 12., 8., 5.),
    ] {
        s.block(wall, [x, z, l, w], y - 0.6, y + 2.8);
        s.taper(
            THATCH,
            [x, z, l + 3.4, w + 3.4],
            y + 2.5,
            y + 2.5 + h,
            [0.6 * l, 0.6],
        );
        s.block([72, 58, 48], [x, z + 0.5 * w + 0.1, 1.4, 0.3], y, y + 2.1);
    }
    // Where the drums go.
    for x in [20., 27., 34.] {
        s.post(
            [142, 82, 56],
            Vec2::new(x, -16.),
            &[(0.8, y - 0.1), (1.1, y + 1.6)],
            9,
        );
        s.post(
            [232, 220, 196],
            Vec2::new(x, -16.),
            &[(1.1, y + 1.6), (1.1, y + 1.7)],
            9,
        );
    }
    for i in 0..44 {
        let a = 2.4 * i as f32;
        let p = Vec2::from_angle(a) * Vec2::new(128., 100.) * (0.34 + 0.62 * odd(i).sqrt());
        if p.x.abs() < 60. && (-72. ..16.).contains(&p.y) {
            continue;
        }
        if wet && i % 3 == 0 {
            s.block(wall, [p.x, p.y, 6.4, 4.8], y - 0.8, y + 2.5);
            s.ridged(TIN, [p.x, p.y, 7.4, 5.8], y + 2.4, 1.5);
        } else {
            hut(s, p, high(p) - 0.1, 2.3 + 0.8 * odd(i + 9));
        }
    }
    for i in 0..9 {
        let a = 0.3 + 0.7 * i as f32;
        let p = Vec2::from_angle(a) * Vec2::new(116., 90.);
        bush(s, p, high(p), 8. + 3. * odd(i), i);
    }
    let crowd = if wet { 60 } else { 18 };
    for i in 0..crowd {
        let p = Vec2::new(-46. + 92. * odd(i), 84. + 16. * odd(i + 70));
        folk(s, &[(p.x, p.y)], high(p));
    }
    if wet {
        barge(s, Vec2::new(14., 172.), 0.06);
        for i in 0..16 {
            let p = Vec2::new(
                -140. + 18. * i as f32,
                148. + 52. * (i % 2) as f32 + 9. * odd(i),
            );
            canoe(s, p, 0.1 * odd(i), LOW);
            folk(s, &[(p.x - 1., p.y), (p.x + 1., p.y)], LOW + 0.3);
        }
    } else {
        for i in 0..5 {
            canoe(
                s,
                Vec2::new(
                    -80. + 34. * i as f32,
                    172. + 9. * (0.02 * (-80. + 34. * i as f32)).sin(),
                ),
                0.1,
                LOW,
            );
        }
        for i in 0..18 {
            let p = Vec2::new(-190. + 380. * odd(i), 192. + 22. * odd(i + 20)) * 0.9;
            if canal(p) > 14. {
                cow(s, p, TAU * odd(i), high(p), i);
            }
        }
    }
}

/// The king's boat. It's stripy and it's got an elephant on top, and the elephant's ears go. A hundred people do the paddling, and you get a red hat.
fn barge(s: &mut Site, p: Vec2, turn: f32) {
    s.placed(p, turn, |s| {
        let y = LOW;
        let n = s.steps(20, 20, 6);
        let l = 40. / n as f32;
        for i in 0..n {
            let x = -20. + l * (i as f32 + 0.5);
            let w = 5.4 - 3.4 * (x / 20.).abs().powi(4);
            s.block([DARK, WHITE][i % 2], [x, 0., l, w], y - 0.5, y + 1.5);
        }
        let roof: Colour = [236, 232, 220];
        for x in [-6., -2., 2., 6.] {
            for z in [-1.9, 1.9] {
                s.block(OAK, [x, z, 0.24, 0.24], y + 1.4, y + 4.5);
            }
        }
        s.taper(roof, [0., 0., 15., 5.4], y + 4.4, y + 6., [11., 2.4]);
        let c: Colour = [66, 64, 68];
        s.block(c, [0., 0., 3.4, 1.7], y + 6.9, y + 8.7);
        for (x, z) in [(-1.2, -0.5), (-1.2, 0.5), (1.2, -0.5), (1.2, 0.5)] {
            s.block(c, [x, z, 0.5, 0.5], y + 5.9, y + 7.);
        }
        s.block(c, [2.2, 0., 1.2, 1.3], y + 7.5, y + 9.1);
        s.block(c, [2.9, 0., 0.4, 0.4], y + 6.3, y + 7.8);
        for z in [-1., 1.] {
            s.block(tone(c, 14), [1.9, z, 0.3, 0.9], y + 7.6, y + 9.);
        }
        if s.near() {
            for i in 0..26 {
                let (x, z) = (
                    -17. + 2.72 * (i / 2) as f32,
                    if i % 2 == 0 { -1.9 } else { 1.9 },
                );
                if x.abs() < 7.6 {
                    continue;
                }
                s.block([86, 62, 48], [x, z, 0.5, 0.5], y + 1.4, y + 2.9);
                s.block([206, 42, 38], [x, z, 0.5, 0.5], y + 2.9, y + 3.2);
                s.rod(
                    OAK,
                    Vec3::new(x, y + 3.2, z),
                    Vec3::new(x + 0.5, y - 0.1, 1.9 * z),
                    0.06,
                );
            }
        }
    });
}

/// Where the Zambezi comes out. It's a puddle. It's got three and a half thousand kilometres to go and nobody's told it.
pub(super) fn source(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [96., 84.];
    let pool = |p: Vec2| (p - Vec2::new(0., 6.)).length() / 4.6;
    let line =
        |p: Vec2| (p.y - 6. - 4. * (0.11 * p.x).sin()).abs() + if p.x > 0. { 0. } else { 90. };
    let high = |p: Vec2| {
        let near = ((pool(p) - 1.) * 4.6).min(line(p) - 1.3);
        LOW + 1.2 * ease(0., 2.6, near)
            + 1.6 * ease(3., 30., near)
            + 0.3 * slow(p, 0.06) * ease(3., 9., near)
    };
    ground(s, half, [120, 104], high, |p, y, _| {
        if y < LOW + 0.1 {
            return [86, 122, 112];
        }
        mix(
            [72, 82, 48],
            mix([112, 132, 66], [92, 96, 58], 0.5 + 0.8 * slow(p, 0.06)),
            ease(0.2, 1.6, y - LOW),
        )
    });
    for i in 0..9 {
        let p = Vec2::new(0., 6.) + Vec2::from_angle(2.2 + 0.46 * i as f32) * (5.4 + 0.8 * odd(i));
        s.boulder([122, 116, 106], p, high(p) - 0.2, 0.6 + 0.6 * odd(i + 3));
    }
    // The roots of everybody, having a drink.
    for i in 0..s.steps(40, 16, 0) {
        let p = Vec2::new(-50. + 110. * odd(i), -26. + 62. * odd(i + 40));
        if line(p) > 4. && pool(p) > 1.7 && !(p.y > 8. && p.x.abs() < 9.) {
            let y = high(p);
            s.post(
                [96, 146, 72],
                p,
                &[(0.1, y - 0.1), (1.1, y + 0.7), (0., y + 0.9)],
                6,
            );
        }
    }
    if now {
        let p = Vec2::new(-10., 17.);
        let y = high(p);
        s.taper(
            [152, 142, 132],
            [p.x, p.y, 2.2, 2.2],
            y - 0.4,
            y + 2.4,
            [1.2, 1.2],
        );
        s.block(
            [206, 176, 92],
            [p.x, p.y + 0.96, 0.9, 0.16],
            y + 0.9,
            y + 1.7,
        );
        for i in 0..9 {
            let z = 12.5 + 3. * i as f32;
            s.block(
                [156, 122, 86],
                [0., z, 2., 2.9],
                high(Vec2::new(0., z)) + 0.1,
                high(Vec2::new(0., z)) + 0.34,
            );
        }
        folk(
            s,
            &[(0., 13.), (1., 15.), (-4., 15.)],
            high(Vec2::new(0., 14.)) + 0.1,
        );
    } else {
        for i in 0..4 {
            let p = Vec2::new(10. + 5. * i as f32, 15. + 3. * odd(i));
            ape(s, p, TAU * odd(i), high(p), 0.5, [92, 82, 70]);
        }
    }
    forest(s, half, 150, high, |p| {
        pool(p) < 2.4 || line(p) < 5. || p.x.abs() < 7. && p.y > 6.
    });
}

/// Bangweulu. It means the water goes up to the sky. I went to look for the join and I couldn't find it.
pub(super) fn bangweulu(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [150., 134.];
    let bed = |p: Vec2| {
        let q = Vec2::from_angle(0.6).rotate(p)
            + 11. * Vec2::new((0.05 * p.y).sin(), (0.06 * p.x).sin());
        slow(q + Vec2::new(12., 50.), 0.045)
    };
    let home = |p: Vec2| ((p - Vec2::new(-34., 30.)) / Vec2::new(36., 25.)).length();
    let high = |p: Vec2| LOW + (0.55 * ease(0., 0.2, bed(p))).max(1.7 * ease(1.1, 0.8, home(p)));
    ground(s, half, [122, 110], high, |p, y, _| {
        if y < LOW + 0.1 {
            return [102, 146, 166];
        }
        mix([116, 158, 76], [202, 182, 132], ease(0.95, 0.7, home(p)))
    });
    for i in 0..s.steps(260, 120, 40) {
        let p = Vec2::from_angle(TAU * odd(i)) * Vec2::from(half) * (0.78 * odd(i + 300).sqrt());
        if bed(p) > 0.02 && home(p) > 1.1 {
            let (y, h) = (high(p), 1.6 + 1.5 * odd(i + 60));
            s.post(
                [126, 150, 80],
                p,
                &[(0.3, y - 0.4), (0.14, y + 0.72 * h), (0.8, y + h)],
                5,
            );
        }
    }
    for (i, (x, z)) in [(22., 26.), (34., 8.), (-6., -12.), (52., 40.), (8., 62.)]
        .into_iter()
        .enumerate()
    {
        shoebill(s, Vec2::new(x, z), 2.3 * i as f32, high(Vec2::new(x, z)));
    }
    for i in 0..if now { 40 } else { 64 } {
        let p = Vec2::new(-20. + 104. * odd(i), -74. + 56. * odd(i + 90));
        let b = lechwe(if i % 3 == 0 {
            [66, 50, 44]
        } else {
            [156, 102, 66]
        });
        beast(s, b, p, 0.6 + 0.9 * odd(i), high(p));
    }
    for i in 0..if now { 7 } else { 5 } {
        let p = Vec2::new(-34., 30.) + Vec2::from_angle(0.9 * i as f32) * Vec2::new(21., 13.);
        hut(s, p, high(p) - 0.1, 2.);
    }
    let rack = Vec2::new(-34., 30.);
    let y = high(rack);
    for x in [-3., 0., 3.] {
        for z in [-0.8, 0.8] {
            s.block(OAK, [rack.x + x, rack.y + z, 0.16, 0.16], y - 0.3, y + 1.2);
        }
    }
    s.block([176, 146, 102], [rack.x, rack.y, 6.8, 2.], y + 1.1, y + 1.3);
    s.block(
        [206, 206, 200],
        [rack.x, rack.y, 6., 1.4],
        y + 1.3,
        y + 1.42,
    );
    for i in 0..8 {
        let p = Vec2::new(-74. + 21. * i as f32, 62. + 8. * odd(i));
        if bed(p) > 0. || home(p) < 1.2 {
            continue;
        }
        canoe(s, p, 0.5 * odd(i), LOW);
        folk(s, &[(p.x, p.y)], LOW + 0.3);
    }
    folk(s, &[(-38., 34.), (-30., 33.), (-28., 27.), (-42., 26.)], y);
    let p = Vec2::new(-52., 22.);
    bush(s, p, high(p), 8., 1);
    if now {
        for i in 0..3 {
            let p = Vec2::new(-44. + 8. * i as f32, 44.);
            tent(s, [172, 168, 132], p, high(p));
        }
    }
}

/// A shoebill. He doesn't move. I thought he was a statue and I sat on him and he looked at me.
fn shoebill(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    if !s.near() {
        return;
    }
    let c: Colour = [122, 132, 146];
    s.placed(p, turn, |s| {
        for z in [-0.12, 0.12] {
            s.block([86, 84, 80], [0., z, 0.07, 0.07], lo - 0.2, lo + 0.62);
        }
        s.taper(c, [-0.1, 0., 0.86, 0.5], lo + 0.56, lo + 1.06, [0.6, 0.4]);
        s.block(c, [0.2, 0., 0.2, 0.2], lo + 0.96, lo + 1.3);
        s.block(c, [0.26, 0., 0.34, 0.32], lo + 1.24, lo + 1.5);
        s.taper(
            [206, 176, 126],
            [0.56, 0., 0.42, 0.28],
            lo + 1.16,
            lo + 1.44,
            [0.3, 0.2],
        );
    });
}

/// The Kafue Flats. It's so flat that if you put a pea down you could watch it all day.
pub(super) fn kafue(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [190., 166.];
    let edge = |p: Vec2| p.y + 10. + 9. * (0.022 * p.x).sin() + 4. * (0.06 * p.x + 1.).sin();
    let high = |p: Vec2| {
        LOW + 0.7 * ease(-3., 24., edge(p)) + 0.2 * slow(p, 0.04) * ease(24., 50., edge(p))
    };
    ground(s, half, [136, 118], high, |p, y, _| {
        if y < LOW + 0.05 {
            return mix([112, 152, 162], [92, 132, 148], ease(-4., -60., edge(p)));
        }
        mix([132, 158, 86], straw(p), ease(10., 50., edge(p)))
    });
    let n = if now { 130 } else { 260 };
    for i in 0..n {
        let x = -140. + 280. * odd(i);
        let p = Vec2::new(x, 2. + 62. * odd(i + 400));
        let b = lechwe(tone([192, 122, 72], (i % 3) as i32 * 9 - 9));
        beast(s, b, p, 0.4 + 0.8 * odd(i + 9), high(p));
    }
    for i in 0..s.steps(190, 110, 0) {
        let p = Vec2::new(-120. + 190. * odd(i), -78. + 46. * odd(i + 300));
        bird(s, [240, 156, 160], p, TAU * odd(i), LOW, 0.7);
    }
    for i in 0..10 {
        let p = Vec2::new(-60. + 9. * i as f32, 74. + 9. * odd(i));
        bird(s, [176, 178, 184], p, TAU * odd(i), high(p), 1.);
    }
    for i in 0..5 {
        let p = Vec2::new(62. + 11. * i as f32, -34. - 9. * odd(i));
        hippo(s, p, TAU * odd(i), LOW);
    }
    if now {
        for i in 0..26 {
            let p = Vec2::new(18. + 78. * odd(i), 72. + 34. * odd(i + 30));
            cow(s, p, TAU * odd(i), high(p), i);
        }
        folk(s, &[(52., 70.), (70., 110.)], high(Vec2::new(60., 90.)));
    }
    let top = Vec2::new(-84., 112.);
    thorn(s, top, high(top), 10.);
    for i in 0..s.steps(14, 14, 7) {
        let p = Vec2::new(-130. + 19. * i as f32, 106. + 16. * odd(i));
        if p.distance(top) > 9. && (p / Vec2::from(half)).length() < 0.84 {
            thorn(s, p, high(p), 5. + 3. * odd(i + 5));
        }
    }
}

/// The Lower Zambezi. It can't decide which way round the islands to go, so it's gone every way. `+z` is the river.
pub(super) fn lower(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [190., 166.];
    let bank = |p: Vec2| -p.y + 8. * (0.025 * p.x).sin() + 4.;
    let bar = |p: Vec2| {
        let one =
            |x: f32, z: f32, a: f32, b: f32| ((p - Vec2::new(x, z)) / Vec2::new(a, b)).length();
        one(-52., 62., 54., 12.)
            .min(one(58., 48., 46., 9.))
            .min(one(26., 98., 66., 11.))
            + 0.1 * (0.09 * p.x).sin()
    };
    let high = |p: Vec2| {
        let sand = 0.8 * ease(1.05, 0.7, bar(p));
        LOW + sand.max(2.8 * ease(-3., 9., bank(p)) + 0.3 * slow(p, 0.05) * ease(9., 26., bank(p)))
    };
    ground(s, half, [140, 122], high, |p, y, _| {
        if y < LOW + 0.08 {
            return mix([82, 128, 138], [106, 152, 152], 0.5 + 0.8 * slow(p, 0.03));
        }
        if bank(p) < -4. {
            return mix([226, 208, 166], [132, 162, 86], ease(0.5, 0.2, bar(p)));
        }
        mix([196, 162, 116], straw(p), ease(4., 30., bank(p)))
    });
    for i in 0..if now { 11 } else { 17 } {
        let p = Vec2::new(-100. + 12. * i as f32, -14. - 20. * odd(i));
        elephant(
            s,
            p,
            1.5 + 0.8 * (odd(i) - 0.5),
            high(p),
            [1., 0.95, 0.5, 0.9, 0.4][i % 5],
        );
    }
    for i in 0..14 {
        let p = Vec2::new(-20. + 34. * odd(i), 24. + 9. * odd(i + 20));
        hippo(s, p, TAU * odd(i), LOW);
    }
    for i in 0..6 {
        let p = Vec2::new(-74. + 8. * i as f32, 58. + 4. * odd(i));
        croc(s, p, 0.4 + odd(i), high(p));
    }
    for i in 0..s.steps(40, 16, 0) {
        let p = Vec2::new(34. + 48. * odd(i), 45. + 6. * odd(i + 8));
        bird(
            s,
            if i % 2 == 0 { WHITE } else { DARK },
            p,
            TAU * odd(i),
            high(p),
            0.4,
        );
    }
    if now {
        canoe(s, Vec2::new(66., 76.), 0.1, LOW);
        folk(s, &[(65., 76.), (67., 76.1)], LOW + 0.3);
        for i in 0..4 {
            let p = Vec2::new(72. + 11. * i as f32, -38.);
            let y = high(p);
            s.block([166, 132, 92], [p.x, p.y, 7., 6.], y - 0.5, y + 0.6);
            tent(s, [206, 196, 166], p, y + 0.6);
        }
    }
    // Winter thorns. They've got leaves on in the dry and nothing on in the wet. They've got it backwards and it works.
    wood(s, half, 90, 20., high, |p| {
        bank(p) < 34. || p.x > 62. && p.y > -56.
    });
}

//! A hole in a forest, and a park with the biggest antelope there is, and a beach with somebody's eggs in it.
use super::*;

/// A bai. It's a gap in the trees that the elephants keep open by standing in it.
pub(super) fn nki(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [106., 94.];
    let gap = |p: Vec2| (p / Vec2::new(58., 44.)).length() + 0.1 * (3. * p.y.atan2(p.x)).sin();
    let brook = |p: Vec2| (p.y - 6. - 7. * (0.05 * p.x).sin()).abs();
    let high = |p: Vec2| LOW + 0.7 * ease(3.4, 5., brook(p)) + 1.6 * ease(0.9, 1.3, gap(p));
    ground(s, half, [104, 92], high, |p, y, _| {
        if y < LOW + 0.3 {
            return [132, 126, 102];
        }
        let grass = mix([142, 176, 84], [172, 172, 102], 0.5 + 0.8 * slow(p, 0.07));
        mix(grass, [72, 92, 52], ease(0.9, 1.2, gap(p)))
    });
    super::super::congo::forest(s, half, 150, high, |p| {
        gap(p) < 1.1 || (now && (p.x - 10.).abs() < 7. && p.y > 0.)
    });
    for (x, z, t, k) in [
        (-14., -4., 0.4, 0.8),
        (-8., -8., 2., 0.7),
        (-18., -9., 1.2, 0.45),
        (6., -12., 3.6, 0.85),
        (22., -6., 5., 0.75),
        (26., -10., 4.4, 0.4),
    ] {
        let p = Vec2::new(x, z);
        elephant(s, p, t, high(p), k);
    }
    for (x, z, k, back) in [
        (-32., 17., 1.1, [172, 168, 162]),
        (-29., 20., 0.8, [62, 54, 52]),
        (-35., 21., 0.8, [62, 54, 52]),
        (-31., 22.5, 0.5, [62, 54, 52]),
    ] {
        let p = Vec2::new(x, z);
        ape(s, p, 0.6 * x, high(p), k, back);
    }
    for i in 0..9 {
        // Little red buffalo. They sit down in the wet bit on purpose.
        let p = Vec2::new(24. + 20. * odd(i), 12. + 14. * odd(i + 30));
        let b = Beast {
            coat: [[166, 92, 58], [112, 66, 48]][i % 2],
            size: [2., 1.2, 0.8],
            horns: 0.3,
        };
        if gap(p) < 0.92 && !(now && (p.x - 10.).abs() < 9.) {
            beast(s, b, p, TAU * odd(i + 9), high(p));
        }
    }
    for i in 0..s.steps(44, 22, 0) {
        // Parrots. They're grey, with a red bottom. They come down for the mud because it's good for them.
        let p = Vec2::from_angle(2.4 * i as f32) * (7. * odd(i).sqrt()) + Vec2::new(-4., -20.);
        bird(
            s,
            [[142, 146, 150], [186, 62, 52]][usize::from(i % 4 == 0)],
            p,
            6. * odd(i),
            high(p),
            0.1,
        );
    }
    if now {
        let p = Vec2::new(10., 37.);
        let y = high(p);
        for (a, b) in [(-2., -1.6), (2., -1.6), (-2., 1.6), (2., 1.6)] {
            s.block(OAK, [p.x + a, p.y + b, 0.3, 0.3], y - 0.6, y + 8.);
        }
        s.block([146, 112, 78], [p.x, p.y, 5., 4.2], y + 5., y + 5.24);
        s.ridged(THATCH, [p.x, p.y, 6., 5.], y + 7.8, 1.6);
        for d in [-0.4, 0.4] {
            s.rod(
                OAK,
                Vec3::new(p.x + d, y - 0.2, p.y + 4.),
                Vec3::new(p.x + d, y + 5.4, p.y + 2.2),
                0.07,
            );
        }
        folk(s, &[(p.x - 1., p.y - 1.), (p.x + 1., p.y - 1.)], y + 5.24);
    }
}

/// Bouba Njida. That's a Lord Derby's eland, and it's the biggest antelope there is, and it can still jump over you.
pub(super) fn bouba(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [108., 96.];
    let river = |p: Vec2| (p.y + 22. - 9. * (0.04 * p.x).sin()).abs();
    let high = |p: Vec2| {
        LOW + 1.4 * ease(7., 13., river(p))
            + 0.35 * slow(p, 0.06) * ease(13., 20., river(p))
            + 6. * ease(-50., -84., p.y)
    };
    ground(s, half, [90, 80], high, |p, _, _| {
        if river(p) < 3.2 + 1.4 * (0.09 * p.x).sin() {
            return [112, 142, 126];
        }
        if river(p) < 9. {
            return [226, 202, 156];
        }
        mix([196, 172, 92], [162, 156, 82], 0.5 + 0.9 * slow(p, 0.05))
    });
    wood(s, half, 90, 11., high, |p| {
        river(p) < 13. || (p.y > -10. && p.x.abs() < 52. && p.y < 62.)
    });
    let n = if now { 9 } else { 17 };
    for i in 0..n {
        let p = Vec2::new(-34. + 62. * odd(i), 4. + 24. * odd(i + 40));
        eland(s, p, 0.5 * odd(i + 4) + PI * (i % 3 / 2) as f32, high(p));
    }
    for (x, z, t) in [(-58., 30., 0.3), (-64., 26., 0.5), (-52., 36., 0.1)] {
        let p = Vec2::new(x, z);
        if !now {
            elephant(s, p, t, high(p), 1.);
        }
    }
    for (i, (x, z)) in [(44., 22.), (48., 26.), (52., 21.)].into_iter().enumerate() {
        let p = Vec2::new(x, z);
        beast(s, LION, p, 2.8 + 0.3 * i as f32, high(p));
    }
    for i in 0..6 {
        let p = Vec2::new(-30. + 12. * i as f32, -36. + 5. * odd(i));
        let kob = Beast {
            coat: [196, 126, 72],
            size: [1.5, 1., 0.5],
            horns: 0.6,
        };
        if river(p) > 11. {
            beast(s, kob, p, TAU * odd(i), high(p));
        }
    }
    if now {
        for i in 0..5 {
            let p = Vec2::new(-46. + 7. * i as f32, 46. + 2. * odd(i));
            hut(s, p, high(p) - 0.1, 2.5);
        }
        folk(
            s,
            &[(-26., 40.), (-24., 40.6), (-22., 40.2), (-20., 41.)],
            high(Vec2::new(-23., 40.)),
        );
    }
}

/// An eland with a white stripy jumper on, and a beard, and horns like two corkscrews.
fn eland(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    let b = Beast {
        coat: [186, 122, 76],
        size: [2.8, 1.75, 0.95],
        horns: 0.,
    };
    beast(s, b, p, turn, lo);
    if !s.near() {
        return;
    }
    s.placed(p, turn, |s| {
        for z in [-0.18, 0.18] {
            s.rod(
                [62, 50, 44],
                Vec3::new(1.5, lo + 2.1, z),
                Vec3::new(0.8, lo + 3.1, 2.4 * z),
                0.06,
            );
        }
        for k in 0..5 {
            s.block(
                [238, 226, 206],
                [-0.9 + 0.42 * k as f32, 0., 0.08, 0.99],
                lo + 1.1,
                lo + 1.7,
            );
        }
    });
}

/// Campo. She comes up in the dark and digs a hole with her feet, and she cries the whole time, but it's only salt.
pub(super) fn campo(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [104., 92.];
    let edge = |p: Vec2| p.y - 30. - 4. * (0.05 * p.x).sin();
    let high = |p: Vec2| LOW + 0.9 * ease(2., -7., edge(p)) + 1.4 * ease(-34., -48., edge(p));
    ground(s, half, [90, 80], high, |p, y, _| {
        if y < LOW + 0.1 {
            return mix([226, 232, 226], [72, 126, 136], ease(2., 7., edge(p)));
        }
        mix([222, 196, 152], [92, 122, 66], ease(-32., -40., edge(p)))
    });
    super::super::congo::forest(s, half, 90, high, |p| edge(p) > -44.);
    let n = if now { 4 } else { 11 };
    for i in 0..n {
        let p = Vec2::new(-52. + 104. * odd(i + 2), 2. + 22. * odd(i + 60));
        leatherback(s, p, -FRAC_PI_2 + 0.5 * (odd(i) - 0.5), high(p));
    }
    for i in 0..7 {
        let p = Vec2::new(-64. + 19. * i as f32, -11. + 5. * odd(i));
        palm(s, p, high(p), 8. + 3. * odd(i));
    }
    if now {
        // It's got a fence, so the dog doesn't have an omelette.
        let (x, z) = (20., 0.);
        let y = high(Vec2::new(x, z));
        for i in 0..11 {
            let u = x - 7. + 1.4 * i as f32;
            for d in [-5., 5.] {
                s.rod(
                    OAK,
                    Vec3::new(u, y - 0.3, z + d),
                    Vec3::new(u, y + 1.3, z + d),
                    0.06,
                );
            }
        }
        for d in [-5., 5.] {
            s.beam(
                OAK,
                Vec3::new(x - 7., y + 1., z + d),
                Vec3::new(x + 7., y + 1., z + d),
                0.07,
            );
        }
        for i in 0..15 {
            let p = Vec2::new(
                x - 5.6 + 2.8 * (i % 5) as f32,
                z - 2.8 + 2.8 * (i / 5) as f32,
            );
            s.boulder([236, 214, 170], p, y - 0.25, 0.6);
        }
        folk(s, &[(8., 8.), (9.6, 8.4), (11., 7.6), (30., 2.)], y);
        for i in 0..6 {
            let p = Vec2::new(-52. + 11. * i as f32, -20. + 4. * odd(i));
            s.block(
                [172, 136, 94],
                [p.x, p.y, 6.4, 4.6],
                high(p) - 0.5,
                high(p) + 2.5,
            );
            s.ridged(tone(THATCH, -8), [p.x, p.y, 7.6, 5.8], high(p) + 2.4, 1.9);
        }
        for i in 0..4 {
            let p = Vec2::new(-40. + 6. * i as f32, 17. + odd(i));
            canoe(s, p, FRAC_PI_2, high(p) + 0.1);
        }
    }
    for i in 0..s.steps(36, 18, 0) {
        // The little ones have hatched. They all go the same way. Nobody's told them which way it is.
        let p = Vec2::new(-20. + 5. * odd(i), 6. + 24. * odd(i + 20));
        if s.near() {
            s.boulder([62, 66, 66], p, high(p) - 0.06, 0.16);
        }
    }
}

/// A leatherback. She's as big as a rowing boat and she hasn't got a shell, she's got a coat.
fn leatherback(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    if !s.near() {
        return;
    }
    let c: Colour = [56, 62, 68];
    s.placed(p, turn, |s| {
        s.taper(c, [0., 0., 2., 1.3], lo - 0.1, lo + 0.62, [1.2, 0.5]);
        for z in [-0.3, 0., 0.3] {
            s.rod(
                tone(c, 26),
                Vec3::new(-0.8, lo + 0.5, z),
                Vec3::new(0.7, lo + 0.6, z),
                0.05,
            );
        }
        s.boulder(c, Vec2::new(1.2, 0.), lo + 0.1, 0.3);
        for z in [-1., 1.] {
            s.beam(
                c,
                Vec3::new(0.6, lo + 0.2, 0.5 * z),
                Vec3::new(-0.1, lo + 0.05, 1.5 * z),
                0.12,
            );
        }
        // That's where she's been. It looks like a tractor.
        s.block([202, 172, 126], [-5., 0., 7., 1.5], lo - 0.3, lo + 0.03);
    });
}

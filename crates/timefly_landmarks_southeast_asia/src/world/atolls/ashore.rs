//! Things that have been standing in one place for a very long time, and are nearly all of them trees.
use super::*;

const MAT: Colour = [86, 80, 72];
const BAY: Colour = [118, 176, 176];
const BLOOD: Colour = [152, 44, 40];

/// Hamelin Pool: stones that somebody's still in the middle of making. The bay's at `-z`.
pub(super) fn hamelin(s: &mut Site) {
    let phase = s.phase.unwrap_or("walk");
    let shore = |x: f32| -6. + 7. * (0.045 * x).sin() + 3. * (0.13 * x + 1.).sin();
    let half = [130., 110.];
    let high = |p: Vec2| {
        let up = p.y - shore(p.x);
        0.5 * ease(0., 6., up) + 1.4 * ease(20., 60., up) + 0.05 * ease(0., -14., up)
    };
    ground(s, half, [92, 80], high, |p, y, _| {
        let up = p.y - shore(p.x);
        if up < 0. {
            // The tracks go down into the water, where the carts went out to the boats. They're still there.
            let rut = (p.x + 46.).abs();
            if up > -70. && (rut - 2.).abs() < 1. {
                [178, 202, 188]
            } else {
                tone(
                    BAY,
                    (8. * (0.08 * p.x + 0.05 * p.y).sin() + 0.12 * up) as i32,
                )
            }
        } else if up < 46. {
            // It isn't sand, it's shells. They're all the same shell.
            tone([240, 236, 224], (6. * (0.5 * p.y).sin()) as i32)
        } else {
            tone(
                [178, 140, 104],
                (10. * (0.1 * p.x + 0.07 * p.y).sin() - y) as i32,
            )
        }
    });
    for i in 0..s.steps(520, 300, 110) {
        let x = -112. + 224. * odd(i + 1);
        let up = 5. - 44. * odd(i + 1001).powf(1.4);
        let p = Vec2::new(x, shore(x) + up);
        if (x + 46.).abs() < 6. || (p / Vec2::from(half)).length() > 0.76 {
            continue;
        }
        let r = 0.4 + 0.7 * odd(i + 2001);
        let h = LOW + 0.24 + 0.5 * odd(i + 3001);
        let c = tone(MAT, (22. * odd(i + 4001)) as i32 - 8);
        s.post(c, p, &[(0.7 * r, 0.), (r, h - 0.16), (0.8 * r, h)], 7);
    }
    for i in 0..s.steps(90, 50, 0) {
        let p = Vec2::new(-104. + 208. * odd(i + 7), 46. + 40. * odd(i + 107));
        if (p / Vec2::from(half)).length() < 0.76 {
            s.boulder([128, 136, 92], p, high(p) + 1., 0.6 + 0.7 * odd(i + 207));
        }
    }
    if phase != "quiet" {
        // The wire, on its way from Perth. It doesn't stop. It only says hello.
        let mut last: Option<Vec3> = None;
        for i in 0..5 {
            let p = Vec2::new(-84. + 42. * i as f32, 62.);
            let y = high(p) + 7.;
            s.block(OAK, [p.x, p.y, 0.24, 0.24], y - 7.4, y + 0.3);
            s.block(OAK, [p.x, p.y, 0.16, 1.4], y - 0.4, y - 0.2);
            let at = point(p, y);
            if let Some(from) = last {
                s.rod(SOOT, from, at, 0.04);
            }
            last = Some(at);
        }
        let g = high(Vec2::new(40., 50.)) + LOW;
        s.block([226, 220, 204], [40., 50., 15., 9.], g - 1., g + 3.4);
        cottage(
            s,
            [[226, 220, 204], [156, 158, 152]],
            [40., 50., 14., 8.],
            g,
            3.2,
        );
    }
    let g = high(Vec2::new(0., 12.)) + LOW - 0.1;
    match phase {
        "wire" => {
            // Wool, going to England.
            s.placed(Vec2::new(-46., -20.), PI / 2., |s| {
                s.block(OAK, [0., 0., 5.4, 2.2], 1.3, 1.6);
                for i in 0..3 {
                    s.block(
                        [226, 216, 192],
                        [-1.7 + 1.7 * i as f32, 0., 1.5, 1.7],
                        1.6,
                        2.9,
                    );
                }
                for x in [-1.7, 1.7] {
                    for z in [-1.2, 1.2] {
                        s.block(SOOT, [x, z, 1.3, 0.14], 0.7, 2.);
                    }
                }
            });
            folk(s, &[(-46., -13.), (-43., -15.)], LOW);
            folk(s, &[(30., 40.), (-30., 14.)], g);
        }
        "found" => {
            folk(s, &[(6., -6.), (9., -8.), (7., 10.)], g - 0.3);
            // A hammer. It's all right, it's only going to be a small bit.
            s.block([186, 152, 92], [4., 10., 1.6, 1.], g, g + 0.7);
        }
        "walk" | "storm" => {
            let whole = phase == "walk";
            for i in 0..34 {
                // Out, and along, and back again.
                let (p, along) = match i {
                    0..=12 => (Vec2::new(8., 20. - 4. * i as f32), false),
                    13..=22 => (Vec2::new(12. + 4. * (i - 13) as f32, -28.), true),
                    _ => (Vec2::new(48., -28. + 4. * (i - 23) as f32), false),
                };
                if !whole && [4, 7, 8, 14, 17, 18, 21, 26, 27].contains(&i) {
                    s.block(
                        [132, 122, 108],
                        [p.x + 2.6, p.y + 1., 3., 1.2],
                        LOW,
                        LOW + 0.3,
                    );
                    continue;
                }
                let size = if along { [4., 1.8] } else { [1.8, 4.] };
                let y = 1.9;
                s.block([172, 160, 138], [p.x, p.y, size[0], size[1]], y, y + 0.18);
                for k in [-0.8, 0.8] {
                    let q = p + k * if along { Vec2::Y } else { Vec2::X };
                    s.block([142, 132, 116], [q.x, q.y, 0.16, 0.16], 0., y + 1.1);
                }
            }
            if whole {
                folk(s, &[(8., -10.), (8., -13.), (24., -28.), (40., -28.)], 2.08);
            } else {
                s.block([226, 122, 62], [8., 25., 5., 0.2], g, g + 1.1);
                folk(s, &[(7., 28.), (9., 28.)], g);
            }
        }
        _ => {}
    }
}

/// A coco de mer, `h` high: leaves you could keep the rain off a bus with.
fn coco(s: &mut Site, p: Vec2, lo: f32, h: f32, nuts: bool, i: usize) {
    let trunk = if s.full() { 7 } else { 5 };
    s.post(
        [146, 134, 116],
        p,
        &[(0.34, lo - 0.6), (0.24, lo + h)],
        trunk,
    );
    let top = point(p, lo + h);
    for k in 0..s.steps(11, 8, 5) {
        let a = Vec2::from_angle(2.4 * k as f32 + i as f32);
        let up = 1.7 - 0.36 * k as f32;
        let hub = top + point(2.6 * a, up);
        s.rod([112, 132, 72], top, hub, 0.09);
        // One big fan, folded in the middle like a letter.
        let side = point(a.perp(), 0.);
        let [out, drop] = [point(a, 0.), Vec3::Y];
        let c = if k > 8 {
            [158, 134, 86]
        } else {
            tone([78, 122, 62], 4 * (k % 4) as i32)
        };
        let ring = [
            hub,
            hub + 1.5 * out - 1.9 * side - 0.4 * drop,
            hub + 3.2 * out - 1.4 * side - 1.1 * drop,
            hub + 3.9 * out - 1.2 * drop,
            hub + 3.2 * out + 1.4 * side - 1.1 * drop,
            hub + 1.5 * out + 1.9 * side - 0.4 * drop,
        ];
        let part = s.m.part(c);
        face(part, &ring, Vec3::Y);
        let mut under = ring;
        under.reverse();
        face(part, &under, Vec3::NEG_Y);
    }
    if nuts && s.near() {
        for k in 0..4 {
            let a = Vec2::from_angle(1.6 * k as f32 + i as f32) * 0.55;
            s.boulder(
                [112, 142, 62],
                p + a,
                lo + h - 0.7 - 0.5 * (k % 2) as f32,
                0.34,
            );
        }
    }
}

/// The Vallée de Mai, where the biggest seed there is falls off.
pub(super) fn palms(s: &mut Site) {
    let phase = s.phase.unwrap_or("path");
    let half = [96., 84.];
    let brook = |x: f32| 6. * (0.05 * x).sin() - 4.;
    let high = |p: Vec2| {
        let d = (p.y - brook(p.x)).abs();
        0.2 + 15. * ease(6., 62., d) - 0.5 * ease(2.6, 0.8, d)
    };
    let path = |x: f32| brook(x) + 11. + 5. * (0.09 * x + 0.6).sin();
    ground(s, half, [82, 72], high, |p, y, _| {
        if (p.y - brook(p.x)).abs() < 1.6 {
            [112, 142, 132]
        } else if phase == "path" && (p.y - path(p.x)).abs() < 1.5 {
            [206, 172, 132]
        } else {
            tone(
                mix([116, 98, 62], [104, 116, 66], 0.12 * y - 0.3),
                (16. * (0.3 * p.x).sin() * (0.24 * p.y).cos()) as i32,
            )
        }
    });
    for i in 0..s.steps(250, 170, 80) {
        let p = Vec2::new(-80. + 160. * odd(i + 3), -70. + 140. * odd(i + 403));
        let near =
            (p.y - brook(p.x)).abs() < 3. || (p.y - path(p.x)).abs() < 3.4 || p.length() < 9.;
        if near || (p / Vec2::from(half)).length() > 0.76 {
            continue;
        }
        let h = if i % 3 == 1 {
            0.6 + 1.6 * odd(i)
        } else if i % 4 == 0 {
            4. + 5. * odd(i)
        } else {
            15. + 14. * odd(i + 803)
        };
        coco(s, p, high(p) + 0.3, h, i % 3 == 0, i);
    }
    // The one that's in the middle, so you can see it.
    let at = Vec2::new(-1., 9.);
    let g = high(at) + LOW;
    coco(s, at, g, 24., true, 5);
    // It fell off. It weighs more than somebody of about seven.
    for (x, z) in [(3., 12.), (-5., 13.), (8., 9.)] {
        for q in [-0.17, 0.17] {
            let p = Vec2::new(x + q, z);
            s.boulder([92, 68, 48], p, high(p) + LOW + 0.1, 0.26);
        }
    }
    // A dead one with a black parrot in. It only wants the hole.
    let p = Vec2::new(12., 14.);
    let y = high(p) + LOW;
    s.post([122, 112, 98], p, &[(0.34, y - 0.6), (0.3, y + 6.4)], 7);
    if s.near() {
        s.block(SOOT, [p.x, p.y + 0.1, 0.24, 0.24], y + 6.3, y + 6.9);
        s.block(SOOT, [p.x, p.y - 0.12, 0.14, 0.4], y + 6.2, y + 6.5);
    }
    match phase {
        "eden" => {
            // General Gordon, who's certain. He's brought a map of Paradise and he's looking for the tree.
            let q = Vec2::new(2., 16.);
            let y = high(q) + LOW;
            folk(s, &[(2., 16.), (4., 16.6)], y);
            s.block([236, 228, 204], [2.6, 17.2, 0.9, 0.7], y + 0.9, y + 1.);
            s.block(OAK, [2.6, 17.2, 0.12, 0.12], y - 0.3, y + 0.9);
        }
        "path" => {
            for i in 0..5 {
                let x = -34. + 9. * i as f32;
                let q = Vec2::new(x, path(x));
                folk(
                    s,
                    &[(q.x, q.y), (q.x + 1.2, q.y + 0.6)],
                    high(q) + LOW - 0.1,
                );
            }
            let q = Vec2::new(20., path(20.) + 5.);
            let y = high(q) + LOW;
            for z in [-1.5, 1.5] {
                s.block(OAK, [q.x + z, q.y, 0.2, 0.2], y - 0.6, y + 2.2);
            }
            s.ridged([148, 122, 88], [q.x, q.y, 4.2, 1.8], y + 2.1, 0.9);
            s.block([72, 104, 72], [q.x, q.y, 2.8, 0.12], y + 0.8, y + 1.8);
        }
        _ => {}
    }
}

/// A dragon's blood tree: an umbrella that's come up out of the ground.
fn dragon(s: &mut Site, p: Vec2, lo: f32, h: f32, i: usize) {
    let bark = tone([164, 152, 136], (14. * odd(i)) as i32 - 7);
    let fork = lo + 0.52 * h;
    let r = 0.6 * h;
    s.post(bark, p, &[(0.09 * h, lo - 0.8), (0.065 * h, fork)], 7);
    let from = point(p, fork - 0.1);
    if s.near() {
        let n = s.steps(11, 8, 0);
        for k in 0..n {
            let a = Vec2::from_angle(TAU * k as f32 / n as f32 + i as f32);
            let far = if k % 2 == 0 { 0.74 } else { 0.42 };
            let mid = from + point(0.4 * far * r * a, 0.17 * h);
            let end = from + point(far * r * a, 0.31 * h);
            s.rod(bark, from, mid, 0.034 * h);
            s.rod(bark, mid, end, 0.022 * h);
            if s.full() && k % 2 == 0 {
                for q in [-0.5, 0.5] {
                    let b = Vec2::from_angle(q).rotate(a);
                    s.rod(bark, mid, from + point(0.7 * r * b, 0.31 * h), 0.016 * h);
                }
            }
        }
    }
    // Flat underneath and round on top, as if it'd been cut with a bread knife.
    s.post(
        tone([82, 112, 72], (18. * odd(i + 50)) as i32 - 9),
        p,
        &[
            (0.9 * r, lo + 0.8 * h),
            (r, lo + 0.86 * h),
            (0.84 * r, lo + 0.94 * h),
            (0.46 * r, lo + 0.99 * h),
            (0., lo + h),
        ],
        if s.full() { 14 } else { 9 },
    );
}

/// Firmihin, on Socotra, where the dragon's blood trees are.
pub(super) fn dragons(s: &mut Site) {
    let phase = s.phase.unwrap_or("fence");
    let half = [150., 130.];
    let high = |p: Vec2| {
        let rim = p.y + 56. + 12. * (0.04 * p.x).sin();
        // There's a very big hole on that side. The trees go right up to it and look in.
        let roll = 1.6 * (0.05 * p.x).sin() * (0.06 * p.y + 1.).cos() + 1.7;
        8. + roll - 9. * ease(0., -14., rim) - 0.6 * ease(-14., -40., rim)
    };
    ground(s, half, [104, 90], high, |p, y, steep| {
        if steep > 0.5 {
            tone([172, 158, 138], (12. * (0.9 * y).sin()) as i32)
        } else {
            let k = (0.16 * p.x + 0.6 * (0.07 * p.y).sin()).sin() * (0.13 * p.y + 0.05 * p.x).cos();
            mix([190, 166, 138], [158, 150, 106], 1.4 * k)
        }
    });
    let ok = |p: Vec2| {
        (p / Vec2::from(half)).length() < 0.76 && p.y > -48. + 12. * (0.04 * p.x).sin().abs()
    };
    for i in 0..s.steps(180, 120, 0) {
        let p = Vec2::new(-115. + 230. * odd(i + 9), -50. + 150. * odd(i + 509));
        if ok(p) {
            s.boulder([176, 166, 150], p, high(p) + LOW, 0.3 + 0.4 * odd(i + 709));
        }
    }
    let n = if phase == "quiet" { 148 } else { 130 };
    for i in 0..s.steps(n, n, n / 2) {
        let p = Vec2::new(-112. + 224. * odd(i + 5), -46. + 144. * odd(i + 305));
        if ok(p) && p.length() > 12. && (p - Vec2::new(18., 26.)).length() > 13. {
            dragon(s, p, high(p) + 0.4, 5. + 3.4 * odd(i + 605), i);
        }
    }
    let g = high(Vec2::ZERO) + LOW - 0.2;
    dragon(s, Vec2::ZERO, g, 9., 3);
    match phase {
        "resin" => {
            // You ask it nicely with a knife, and then you come back in a year.
            let y = high(Vec2::new(2., 3.)) + LOW;
            folk(s, &[(1.6, 1.4), (3.4, 2.6)], y);
            for (k, a) in [0.4f32, 1.2, 2.].into_iter().enumerate() {
                let q = 0.78 * Vec2::from_angle(a);
                s.boulder(BLOOD, q, g + 1.2 + 0.4 * k as f32, 0.16);
            }
            s.post(
                [186, 146, 92],
                Vec2::new(3., 4.),
                &[(0.3, y - 0.3), (0.42, y + 0.4)],
                8,
            );
            s.post(
                BLOOD,
                Vec2::new(3., 4.),
                &[(0.36, y + 0.3), (0.2, y + 0.55)],
                8,
            );
        }
        "fence" => {
            for i in 0..9 {
                let p = Vec2::new(-30. + 9. * i as f32, 18. + 16. * odd(i + 3));
                let c = [[232, 226, 214], [92, 72, 58], [58, 54, 52]][i % 3];
                goat(s, c, p, TAU * odd(i + 30), high(p) + LOW - 0.1);
            }
            {
                let c = Vec2::new(18., 26.);
                for i in 0..20 {
                    let k = (i % 5) as f32 * 4.;
                    let q = [
                        Vec2::new(-10. + k, -8.),
                        Vec2::new(10., -8. + 0.8 * k),
                        Vec2::new(10. - k, 8.),
                        Vec2::new(-10., 8. - 0.8 * k),
                    ][i / 5];
                    let to = [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y][i / 5];
                    let step = if (i / 5) % 2 == 0 { 4. } else { 3.2 };
                    let y = high(c + q) + LOW;
                    let end = c + q + step * to;
                    s.block(OAK, [c.x + q.x, c.y + q.y, 0.14, 0.14], y - 0.6, y + 1.5);
                    for h in [0.6, 1.2] {
                        let on = point(end, high(end) + LOW + h);
                        s.rod([152, 156, 158], point(c + q, y + h), on, 0.03);
                    }
                }
                // They're about ten. You couldn't get a hat on them.
                for i in 0..24 {
                    let q = c + Vec2::new(-7.5 + 3. * (i % 6) as f32, -5. + 3.4 * (i / 6) as f32);
                    let y = high(q) + LOW - 0.1;
                    s.post([152, 142, 122], q, &[(0.08, y - 0.3), (0.06, y + 0.4)], 5);
                    s.boulder([92, 132, 76], q, y + 0.6, 0.32);
                }
                let y = high(c + Vec2::new(-3., 1.)) + LOW;
                folk(s, &[(c.x - 3., c.y + 1.), (c.x + 4., c.y - 1.8)], y);
            }
        }
        _ => {}
    }
}

/// A goat. It's looking at your tree.
fn goat(s: &mut Site, c: Colour, p: Vec2, turn: f32, lo: f32) {
    if !s.near() {
        return;
    }
    s.placed(p, turn, |s| {
        s.block(c, [0., 0., 0.9, 0.36], lo + 0.4, lo + 0.84);
        s.block(c, [0.56, 0., 0.34, 0.22], lo + 0.72, lo + 1.12);
        for x in [-0.34, 0.34] {
            for z in [-0.12, 0.12] {
                s.block(c, [x, z, 0.1, 0.1], lo, lo + 0.42);
            }
        }
        if s.full() {
            for z in [-0.07, 0.07] {
                let from = Vec3::new(0.5, lo + 1.1, z);
                s.rod(SOOT, from, from + Vec3::new(-0.2, 0.22, 0.4 * z), 0.03);
            }
        }
    });
}

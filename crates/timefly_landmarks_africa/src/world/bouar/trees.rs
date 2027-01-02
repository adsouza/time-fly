//! Trees, and who's in them.
use super::*;

/// Where the Mbaere and the Bodingue meet. They've both come a very long way through the trees and neither of them's
/// seen anything.
pub(super) fn mbaere(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [210., 180.];
    let river = |p: Vec2| {
        let fork = 0.5 * (20. - p.y).max(0.);
        let mid = 12. * (0.02 * p.y).sin();
        let wide = if p.y > 20. { 15. } else { 10. };
        ((p.x - mid).abs() - fork).abs() - wide
    };
    let high = move |p: Vec2| {
        let side = ease(206., 150., p.x.abs()) * ease(176., 120., p.y.abs());
        LOW + side * ease(0., 8., river(p)) * (3. + 0.8 * slow(p, 0.04))
    };
    let open = |p: Vec2| p.distance(Vec2::new(62., 44.)) < 27.;
    ground(s, half, [116, 100], high, |p, _, _| {
        if river(p) < 1. {
            return mix([86, 82, 62], [62, 66, 56], 0.5 + 0.7 * slow(p, 0.03));
        }
        if open(p) {
            return [122, 156, 82];
        }
        mix([62, 102, 52], [92, 122, 62], 0.5 + 0.8 * slow(p, 0.04))
    });
    forest(s, half, 300, high, |p| river(p) < 7. || open(p));
    for i in 0..if now { 6 } else { 8 } {
        let p = Vec2::new(52. + 6. * (i % 4) as f32, 34. + 7. * (i / 4) as f32);
        let back = if i == 1 {
            [152, 150, 148]
        } else {
            [52, 48, 48]
        };
        ape(s, p, 6. * odd(i), high(p), 0.6 + 0.5 * odd(i), back);
    }
    let bongo = Beast {
        coat: [172, 92, 52],
        size: [1.9, 1.2, 0.6],
        horns: 0.7,
    };
    for i in 0..4 {
        let p = Vec2::new(64. + 6. * i as f32, 54. + 5. * odd(i));
        beast(s, bongo, p, 5. * odd(i), high(p));
    }
    for i in 0..if now { 2 } else { 6 } {
        let p = Vec2::new(40. + 7. * i as f32, 62. + 3. * odd(i));
        elephant(s, p, 0.5, high(p), 0.8);
    }
    for i in 0..4 {
        let z = 50. + 9. * i as f32;
        let p = Vec2::new(12. * (0.02 * z).sin() - 6. + 9. * odd(i), z);
        hippo(s, p, 6. * odd(i), LOW);
    }
    let p = Vec2::new(-18., 62.);
    croc(s, p, 1.5, high(p));
    if now {
        canoe(s, Vec2::new(10., 104.), 1.5, LOW);
    }
}

/// An Aka house. It's a basket, upside down, with leaves on. It takes an afternoon.
fn basket(s: &mut Site, p: Vec2, turn: f32, lo: f32, c: Colour) {
    s.placed(p, turn, |s| {
        let rows = [
            (1.5, lo - 0.2),
            (1.45, lo + 0.6),
            (1.05, lo + 1.2),
            (0., lo + 1.5),
        ];
        s.post(c, Vec2::ZERO, &rows, 9);
        s.block(DARK, [0., 1.3, 0.7, 0.4], lo, lo + 0.95);
        if s.full() {
            for i in 0..9 {
                let a = 0.9 + 0.55 * i as f32;
                let q = Vec2::from_angle(a + 1.2) * 1.3;
                s.boulder(
                    tone(c, (i % 3) * 9 - 9),
                    q,
                    lo + 0.3 + 0.1 * (i % 4) as f32,
                    0.34,
                );
            }
        }
    });
}

/// An Aka camp. All the doors look at the middle, so everybody knows what everybody's having.
pub(super) fn aka(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [96., 84.];
    let high = |p: Vec2| LOW + ease(92., 66., p.length()) * (1.8 + 0.3 * slow(p, 0.06));
    ground(s, half, [80, 70], high, |p, _, _| {
        let wood = mix([66, 102, 52], [96, 122, 62], 0.5 + 0.8 * slow(p, 0.06));
        mix(
            [156, 112, 76],
            wood,
            ease(13., 19., p.length() + slow(p, 0.3)),
        )
    });
    let y = LOW + 1.8;
    for i in 0..16 {
        let a = TAU * i as f32 / 16.;
        let p = Vec2::from_angle(a) * (12. + odd(i));
        if now && i % 8 == 3 {
            // Somebody's having a go at corners.
            s.placed(p, a + 0.5 * PI, |s| {
                s.block([166, 122, 82], [0., 0., 4., 3.], y - 0.3, y + 1.8);
                s.ridged(THATCH, [0., 0., 4.8, 3.9], y + 1.7, 1.2);
                s.block(DARK, [0., 1.5, 0.8, 0.1], y, y + 1.5);
            });
            continue;
        }
        let c = mix([96, 126, 62], [142, 122, 76], odd(i + 9));
        basket(s, p, a + 0.5 * PI, y, c);
    }
    for (x, z) in [(-3., 2.), (4., -3.), (2., 5.)] {
        let p = Vec2::new(x, z);
        s.post(
            [246, 146, 62],
            p,
            &[(0.26, y), (0.16, y + 0.3), (0., y + 0.8)],
            5,
        );
        for i in 0..3 {
            let v = Vec2::from_angle(2.1 * i as f32);
            let a = Vec3::new(x + 0.9 * v.x, y + 0.1, z + 0.9 * v.y);
            s.rod(
                OAK,
                a,
                Vec3::new(x + 0.2 * v.x, y + 0.14, z + 0.2 * v.y),
                0.1,
            );
        }
    }
    // The net. It's ever so long, and you have to fold it up after.
    let net: Colour = [196, 172, 122];
    for i in 0..5 {
        let a = Vec3::new(-7. + 1.6 * i as f32, y + 1.5, 7.6);
        s.rod(OAK, a - Vec3::Y * 1.6, a + Vec3::Y * 0.1, 0.08);
        if i < 4 {
            for k in 0..3 {
                let drop = Vec3::Y * 0.45 * k as f32;
                s.rod(net, a - drop, a + Vec3::X * 1.6 - drop, 0.05);
            }
        }
    }
    let all: Vec<_> = (0..20)
        .map(|i| {
            let v = Vec2::from_angle(2.4 * i as f32) * (2. + 6.6 * odd(i));
            (v.x, v.y)
        })
        .collect();
    folk(s, &all, y);
    forest(s, half, 110, high, |p| p.length() < 19.);
    let p = Vec2::new(-24., -12.);
    giant(s, p, high(p), 31., 1);
}

/// A pygmy hippo. It's a hippo that's been told there isn't much room.
fn small(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    if !s.near() {
        return;
    }
    let c: Colour = [82, 74, 76];
    s.placed(p, turn, |s| {
        s.boulder(c, Vec2::new(-0.2, 0.), lo + 0.24, 0.42);
        s.boulder(c, Vec2::new(0.3, 0.), lo + 0.22, 0.4);
        s.boulder(tone(c, 14), Vec2::new(0.82, 0.), lo + 0.3, 0.27);
        for (x, z) in [(-0.4, -0.2), (-0.4, 0.2), (0.4, -0.2), (0.4, 0.2)] {
            s.block(c, [x, z, 0.16, 0.16], lo - 0.1, lo + 0.34);
        }
    });
}

/// The Gola. There's small hippos in it, and there's a bird that builds its house out of mud under a rock, and it won't
/// say where.
pub(super) fn gola(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [190., 170.];
    let brook = |p: Vec2| (p.x - 20. - 26. * (0.024 * p.y).sin()).abs() - 5.;
    let high = move |p: Vec2| {
        let side = ease(186., 130., p.x.abs()) * ease(166., 110., p.y.abs());
        let hill = 16. * ease(-20., -110., p.x) * ease(120., 40., p.y.abs());
        LOW + side * ease(0., 7., brook(p)) * (2.6 + hill + 0.9 * slow(p, 0.04))
    };
    let glade = |p: Vec2| p.distance(Vec2::new(48., 46.)) < 18.;
    ground(s, half, [110, 98], high, |p, _, _| {
        if brook(p) < 0.6 {
            return [96, 92, 66];
        }
        if glade(p) {
            return [112, 146, 72];
        }
        mix([52, 96, 50], [82, 116, 58], 0.5 + 0.8 * slow(p, 0.05))
    });
    forest(s, half, 320, high, |p| {
        brook(p) < 5. || glade(p) || p.distance(Vec2::new(-52., 16.)) < 15.
    });
    for (x, z, turn) in [(36., 42., 0.4), (39., 46., 2.), (44., 38., 5.)] {
        let p = Vec2::new(x, z);
        small(s, p, turn, high(p));
    }
    // Zebra duikers. They've got the stripes but they're not allowed the rest.
    let duiker = Beast {
        coat: [196, 142, 86],
        size: [0.9, 0.5, 0.3],
        horns: 0.,
    };
    for i in 0..4 {
        let p = Vec2::new(48. + 3. * i as f32, 50. + 4. * odd(i));
        beast(s, duiker, p, 6. * odd(i), high(p));
    }
    let rock = Vec2::new(-52., 14.);
    let y = high(rock);
    let c: Colour = [122, 116, 106];
    s.taper(c, [rock.x, rock.y, 9., 6.], y - 1.4, y + 2.2, [11., 7.6]);
    s.taper(
        tone(c, 8),
        [rock.x, rock.y, 11., 7.6],
        y + 2.2,
        y + 5.,
        [5., 3.],
    );
    if s.near() {
        for i in 0..4 {
            let at = Vec2::new(rock.x - 3. + 2. * i as f32, rock.y + 3.3);
            s.boulder([146, 102, 72], at, y + 1.2, 0.3);
        }
        for i in 0..3 {
            let p = Vec2::new(rock.x - 2. + 2.4 * i as f32, rock.y + 6.);
            bird(s, WHITE, p, 2. * i as f32, high(p), 0.3);
        }
    }
    for i in 0..if now { 4 } else { 9 } {
        let p = Vec2::new(-46. + 3. * (i % 3) as f32, 22. + 3. * (i / 3) as f32);
        ape(s, p, 5. * odd(i), high(p), 0.7 + 0.2 * odd(i), [52, 48, 48]);
    }
    if now {
        let p = Vec2::new(54., 38.);
        folk(s, &[(54., 38.), (55., 39.)], high(p));
    } else {
        for i in 0..4 {
            let p = Vec2::new(44. + 6. * i as f32, 54. + 2. * odd(i));
            elephant(s, p, 0.2, high(p), 0.75);
        }
    }
}

//! Three places where somebody was cracking stones open and stopped talking.
use super::*;

const IRON: Colour = [156, 152, 148];

/// Riversleigh: a lump of grey limestone in a lot of flat, with a marsupial lion in it. `+z` is the path.
pub(super) fn bluff(s: &mut Site) {
    const GREY: Colour = [156, 146, 132];
    let phase = s.phase.unwrap_or("path");
    let high = |p: Vec2| {
        let a = p.to_angle();
        let r = p.length() / (1. + 0.12 * (3. * a).sin() + 0.06 * (7. * a + 1.).sin());
        let steps = 8. * ease(58., 52., r) + 6. * ease(42., 38., r) + 4. * ease(26., 22., r);
        steps + 0.9 * (0.5 * p.x).sin() * (0.43 * p.y).sin() * ease(60., 50., r)
    };
    ground(s, [130., 105.], [92, 80], high, |_, y, _| {
        if y < 0.8 {
            [186, 134, 92]
        } else {
            layer(&[GREY, tone(GREY, -16), tone(GREY, 10)], y, 2.7)
        }
    });
    let p = Vec2::new(4., -8.);
    s.tree(p, high(p) + 0.4, 7.2);
    for i in 0..s.steps(70, 36, 14) {
        let a = Vec2::from_angle(TAU * odd(i));
        let p = a * Vec2::new(104., 84.) * (0.2 + 0.78 * odd(i + 80));
        if p.x.abs() < 9. {
            continue;
        }
        if i.is_multiple_of(4) {
            s.tree(p, high(p) + 0.3, 4. + 3. * odd(i + 160));
        } else {
            // Spinifex. It's like sitting on a brush.
            s.boulder([176, 168, 98], p, high(p) + 0.3, 0.6 + 0.4 * odd(i + 240));
        }
    }
    match phase {
        "sacks" => {
            // The rock goes in a sack and the sack goes in a bath of vinegar. Then there's a jaw.
            for i in 0..14 {
                let p = Vec2::new(-14. + 5. * odd(i), 62. + 4. * odd(i + 20));
                s.block(
                    [206, 186, 146],
                    [p.x, p.y, 0.8, 0.6],
                    LOW - 0.1,
                    LOW + 0.5 + 0.3 * odd(i),
                );
            }
            for (x, z) in [(-22., 66.), (-16., 72.)] {
                s.ridged([92, 128, 108], [x, z, 4., 5.], LOW - 0.1, 2.4);
            }
            folk(s, &[(-6., 60.), (-3., 58.), (5., 60.)], LOW);
            folk(s, &[(-2., 30.), (2., 31.)], high(Vec2::new(0., 30.)) + 0.8);
        }
        "path" => {
            s.strip(
                [206, 176, 136],
                [Vec2::new(-6., 84.), Vec2::new(0., 58.)],
                [0.2, LOW + 0.14],
                2.,
            );
            let n = s.steps(22, 12, 6);
            for i in 0..n {
                let z = 60. - 40. * (i as f32 + 0.5) / n as f32;
                let y = high(Vec2::new(0., z)) + LOW;
                s.block(
                    [176, 156, 126],
                    [0., z, 2.2, 42. / n as f32],
                    y - 1.6,
                    y + 0.25,
                );
            }
            s.block(IRON, [-8., 66., 3., 0.2], LOW + 0.9, LOW + 2.3);
            for x in [-9.2, -6.8] {
                s.block(OAK, [x, 66., 0.2, 0.2], 0.3, LOW + 1.8);
            }
            folk(s, &[(-6., 68.), (-9., 69.), (-3., 71.)], LOW);
            folk(s, &[(0., 20.), (3., 17.)], high(Vec2::new(0., 18.)) + 0.9);
        }
        _ => {}
    }
}

/// Mungo woolshed, beside a lake that went out for the afternoon, twenty thousand years ago. `+x` is along
/// the shed and `-z` is the lunette.
pub(super) fn woolshed(s: &mut Site) {
    let phase = s.phase.unwrap_or("quiet");
    let wall = |p: Vec2| {
        let crest = -72. + 9. * (0.03 * p.x).sin();
        let gully = 1. - 0.42 * (0.22 * p.x + 0.7 * (0.09 * p.x).sin()).sin().max(0.);
        let d = (p.y - crest).abs();
        17. * (1. - d / 26.).max(0.).powf(0.7) * if p.y > crest { gully } else { 1. }
    };
    ground(s, [170., 118.], [110, 84], wall, |p, y, _| {
        if y > 1.2 {
            layer(&[[232, 216, 184], [222, 186, 146], [238, 228, 204]], y, 4.2)
        } else if (0.09 * p.x).sin() * (0.11 * p.y).sin() > 0.2 {
            [176, 158, 118]
        } else {
            [186, 150, 112]
        }
    });
    for i in 0..s.steps(80, 40, 14) {
        let p = Vec2::new(-130. + 260. * odd(i), -34. + 110. * odd(i + 90));
        if (p / Vec2::new(150., 100.)).length() < 0.9 && (p.y.abs() > 14. || p.x.abs() > 40.) {
            s.boulder([142, 152, 122], p, LOW - 0.1, 0.5 + 0.5 * odd(i + 180));
        }
    }
    if phase == "wind" {
        return;
    }
    shed(s);
    if phase == "shears" {
        for i in 0..s.steps(70, 40, 0) {
            let p = Vec2::new(-44. + 20. * odd(i + 5), -9. + 20. * odd(i + 75));
            s.boulder([222, 210, 186], p, LOW + 0.2, 0.42);
        }
        fence(s, [-34., 1., 24., 24.]);
        folk(s, &[(-19., 6.), (-21., -8.), (0., 8.), (6., 7.)], LOW);
        for i in 0..5 {
            s.block(
                [196, 178, 146],
                [20. + 1.6 * i as f32, 8., 1.4, 1.4],
                LOW - 0.1,
                LOW + 1.2,
            );
        }
    } else {
        fence(s, [-28., 1., 12., 14.]);
        // The emus have a look round when there's nobody there.
        for (x, z, t) in [(26., 14., 0.4), (31., 17., 1.), (29., 11., 3.)] {
            emu(s, Vec2::new(x, z), t);
        }
        folk(s, &[(4., 9.), (7., 10.)], LOW);
    }
}

/// The shed: logs dropped one on another between posts, and a tin roof that's louder than the sheep.
fn shed(s: &mut Site) {
    let log = [146, 120, 96];
    s.block(log, [0., 0., 35., 9.], 0.4, 4.2);
    if s.near() {
        for k in 0..7 {
            let y = 0.8 + 0.5 * k as f32;
            for z in [-4.56, 4.56] {
                s.rod(
                    tone(log, 10 * (k % 2) - 14),
                    Vec3::new(-17.5, y, z),
                    Vec3::new(17.5, y, z),
                    0.2,
                );
            }
        }
    }
    for i in 0..8 {
        let x = -17.2 + 4.914 * i as f32;
        for z in [-4.8, 4.8] {
            s.block(tone(log, -26), [x, z, 0.36, 0.36], 0.3, 4.4);
        }
    }
    s.ridged(IRON, [0., 0., 36.6, 11.], 4.1, 3.);
    s.block(tone(IRON, -18), [0., 7.2, 30., 4.4], 3.3, 3.5);
    for i in 0..6 {
        s.block(log, [-14. + 5.6 * i as f32, 9., 0.3, 0.3], 0.3, 3.4);
    }
    for x in [-9., 2., 11.] {
        pane(s, [52, 44, 40], Vec3::new(x, 1., 4.78), Vec2::Y, [2., 2.4]);
    }
}

fn fence(s: &mut Site, [x, z, l, w]: [f32; 4]) {
    let c = [142, 122, 102];
    for (a, b) in [
        ((-0.5, -0.5), (0.5, -0.5)),
        ((0.5, -0.5), (0.5, 0.5)),
        ((0.5, 0.5), (-0.5, 0.5)),
        ((-0.5, 0.5), (-0.5, -0.5)),
    ] {
        let [a, b] = [a, b].map(|(u, v)| Vec2::new(x + l * u, z + w * v));
        for y in [0.6, 1.1] {
            s.rod(c, point(a, LOW + y), point(b, LOW + y), 0.06);
        }
        for i in 0..s.steps(6, 4, 2) {
            let p = a.lerp(b, i as f32 / s.steps(6, 4, 2) as f32);
            s.block(c, [p.x, p.y, 0.16, 0.16], 0.4, LOW + 1.3);
        }
    }
}

fn emu(s: &mut Site, p: Vec2, turn: f32) {
    if !s.near() {
        return;
    }
    let c = [104, 88, 72];
    s.placed(p, turn, |s| {
        s.boulder(c, Vec2::ZERO, LOW + 0.7, 0.55);
        for z in [-0.16, 0.16] {
            s.block([92, 86, 80], [0., z, 0.09, 0.09], LOW - 0.1, LOW + 0.9);
        }
        s.rod(
            c,
            Vec3::new(0.4, LOW + 1.1, 0.),
            Vec3::new(0.62, LOW + 1.9, 0.),
            0.07,
        );
        s.block([82, 74, 70], [0.72, 0., 0.3, 0.14], LOW + 1.84, LOW + 2.);
    });
}

/// Maotianshan, where the hill comes apart in sheets, and in between two of them is Sunday lunch from half
/// a billion years ago. `+z` is the front.
pub(super) fn maotian(s: &mut Site) {
    const SHALE: Colour = [206, 172, 112];
    let phase = s.phase.unwrap_or("hall");
    let cut = |p: Vec2| (p / Vec2::new(26., 20.)).length() < 1.;
    let high = |p: Vec2| {
        let hill = 34. * ease(20., -56., p.y) * ease(120., 50., p.x.abs()) * ease(-112., -70., p.y);
        let bank = ease(18., 24., (p * Vec2::new(0.76, 1.)).length());
        hill * if p.y > -22. { bank } else { 1. }
    };
    ground(s, [140., 118.], [92, 80], high, |p, y, steep| {
        if y < 0.8 && cut(p) || steep > 0.9 {
            layer(&[SHALE, tone(SHALE, -18), tone(SHALE, 12)], y, 1.4)
        } else {
            [112, 142, 84]
        }
    });
    for i in 0..s.steps(90, 46, 16) {
        let p = Vec2::new(-105. + 210. * odd(i), -86. + 150. * odd(i + 100));
        if (p / Vec2::new(116., 96.)).length() < 0.92
            && p.length() > 34.
            && !(p.y > 0. && p.x.abs() < 14.)
        {
            s.tree(p, high(p) + 0.3, 5. + 4. * odd(i + 200));
        }
    }
    match phase {
        "dig" => {
            for i in 0..s.steps(24, 14, 6) {
                let p = Vec2::new(-14. + 28. * odd(i), -12. + 20. * odd(i + 40));
                s.block(
                    tone(SHALE, 10 * (i as i32 % 3) - 8),
                    [p.x, p.y, 1. + odd(i + 80), 0.8 + odd(i + 90)],
                    LOW - 0.1,
                    LOW + 0.1 + 0.3 * odd(i + 60),
                );
            }
            folk(s, &[(0., 2.), (7., -4.)], LOW);
            s.block([92, 112, 92], [3., 3., 0.6, 0.4], LOW - 0.1, LOW + 0.5);
        }
        "hall" => {
            // It's got a house now, that rock. It's got its own guard.
            s.block([232, 228, 218], [0., -11., 30., 1.], 0.3, 7.6);
            for x in [-15., 15.] {
                s.block([232, 228, 218], [x, -3., 1., 17.], 0.3, 7.);
            }
            for i in 0..6 {
                s.block(LIME, [-12.5 + 5. * i as f32, 5., 0.6, 0.6], 0.3, 6.6);
            }
            s.block(PANE, [0., 4.6, 29., 0.12], 0.5, 3.4);
            s.hipped([92, 96, 100], [0., -3., 35., 21.], [6.6, 12.]);
            for i in 0..s.steps(9, 6, 0) {
                let x = -11. + 2.8 * i as f32;
                s.block(
                    tone(SHALE, 8 * (i as i32 % 3)),
                    [x, -4., 2., 5.],
                    LOW - 0.1,
                    LOW + 0.6,
                );
            }
            s.strip(
                [196, 190, 178],
                [Vec2::new(0., 74.), Vec2::new(0., 8.)],
                [0.3, LOW + 0.12],
                4.,
            );
            // Somebody small with a lot of legs, done large.
            s.placed(Vec2::new(16., 30.), 0.4, |s| naraoia(s));
            folk(
                s,
                &[(1., 22.), (-2., 34.), (12., 33.), (14., 36.), (0., 9.)],
                LOW + 0.12,
            );
        }
        _ => {}
    }
}

/// Naraoia, on a block: a jacket button with feet.
fn naraoia(s: &mut Site) {
    let c = [146, 92, 66];
    s.block([196, 190, 178], [0., 0., 5., 3.4], 0.3, 1.9);
    for (x, l) in [(-0.8, 1.2), (0.9, 1.7)] {
        s.placed(Vec2::new(x, 0.), 0., |s| {
            let v: Vec<Vec2> = (0..14)
                .map(|i| Vec2::from_angle(TAU * (i as f32 + 0.5) / 14.) * Vec2::new(0.62 * l, 1.05))
                .collect();
            s.polygon(c, &v, 1.8, 2.5);
        });
    }
    if s.near() {
        for i in 0..8 {
            for z in [-1., 1.] {
                let x = -1.2 + 0.4 * i as f32;
                s.rod(
                    c,
                    Vec3::new(x, 2., 0.9 * z),
                    Vec3::new(x - 0.2, 1.95, 1.5 * z),
                    0.05,
                );
            }
        }
    }
}

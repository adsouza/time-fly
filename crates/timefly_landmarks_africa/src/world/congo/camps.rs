//! Places where people came to stay, and had to ask the trees to budge up.
use super::*;
use std::f32::consts::FRAC_PI_2;

/// Epulu, where the okapis are. `+z` is south, where the river is.
pub(super) fn okapis(s: &mut Site) {
    let phase = s.phase.unwrap_or("back");
    let river = |p: Vec2| p.y - 62. - 6. * (0.04 * p.x).sin();
    ground(
        s,
        [140., 116.],
        [72, 60],
        |p| 1.75 * ease(3., -5., river(p)) - 0.05,
        |p, _, _| {
            if river(p) > 0. { [122, 104, 72] } else { FLOOR }
        },
    );
    let g = LOW + 1.6;
    let yard = phase != "quiet";
    forest(
        s,
        [140., 116.],
        130,
        |_| LOW + 1.6,
        |p| river(p) > -10. || p.length() < 12. || yard && p.x.abs() < 52. && p.y.abs() < 34.,
    );
    if !yard {
        okapi(s, Vec2::new(-3., 2.), 0.4, g);
        okapi(s, Vec2::new(5., -3.), 2.6, g);
        return;
    }
    // Pens with a bit of forest in each, and a shed for when it's all a bit much.
    for i in 0..8 {
        let [x, z] = [-36. + 24. * (i % 4) as f32, -16. + 32. * (i / 4) as f32];
        pen(s, [x, z, 22., 28.], g);
        s.block([166, 132, 96], [x + 6., z - 9., 6., 5.], g - 0.4, g + 2.4);
        s.ridged(THATCH, [x + 6., z - 9., 8., 7.], g + 2.3, 1.7);
        giant(s, Vec2::new(x - 6., z - 6.), g, 15. + 5. * odd(i), i);
        s.boulder(LEAF, Vec2::new(x - 4., z + 8.), g + 0.7, 1.5);
    }
    let lived = if phase == "pens" { 8 } else { 3 };
    for i in 0..lived {
        let [x, z] = [-36. + 24. * (i % 4) as f32, -16. + 32. * (i / 4) as f32];
        okapi(s, Vec2::new(x + 1., z + 2.), TAU * odd(i + 3), g);
    }
    // Leaves, twenty-five kinds, tied up in bunches by people who know which is which.
    for (x, z) in [(-46., 0.), (-22., 0.), (2., 0.), (26., 0.)] {
        s.boulder(tone(LEAF, 20), Vec2::new(x, z), g + 0.3, 0.6);
    }
    folk(s, &[(-45., 1.), (-20., 0.6), (4., 0.4), (27.4, 0.3)], g);
}

fn pen(s: &mut Site, [x, z, l, w]: [f32; 4], g: f32) {
    for (a, b) in [
        ((-0.5, -0.5), (0.5, -0.5)),
        ((0.5, -0.5), (0.5, 0.5)),
        ((0.5, 0.5), (-0.5, 0.5)),
        ((-0.5, 0.5), (-0.5, -0.5)),
    ] {
        let [a, b] = [a, b].map(|(u, v)| Vec2::new(x + l * u, z + w * v));
        for y in [0.7, 1.4, 2.] {
            s.rod(
                OAK,
                Vec3::new(a.x, g + y, a.y),
                Vec3::new(b.x, g + y, b.y),
                0.05,
            );
        }
        let n = s.steps(5, 3, 2);
        for i in 0..n {
            let p = a.lerp(b, i as f32 / n as f32);
            s.block(OAK, [p.x, p.y, 0.18, 0.18], g - 0.6, g + 2.2);
        }
    }
}

/// An okapi: chocolate in front, a deckchair behind.
fn okapi(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    if !s.near() {
        return;
    }
    let c = [92, 52, 44];
    s.placed(p, turn, |s| {
        s.taper(c, [0., 0., 1.7, 0.6], lo + 0.9, lo + 1.6, [1.6, 0.5]);
        for (x, z) in [(-0.7, -0.2), (0.7, -0.2), (0.7, 0.2), (-0.7, 0.2)] {
            for k in 0..5 {
                let c = if k % 2 == 0 { LIME } else { [62, 46, 44] };
                let y = lo - 0.1 + 0.21 * k as f32;
                s.block(c, [x, z, 0.17, 0.17], y, y + 0.215);
            }
        }
        for k in 0..3 {
            let y = lo + 1. + 0.17 * k as f32;
            s.block(LIME, [-0.72, 0., 0.3, 0.66], y, y + 0.07);
        }
        s.beam(
            c,
            Vec3::new(0.7, lo + 1.4, 0.),
            Vec3::new(1.2, lo + 2.1, 0.),
            0.16,
        );
        s.block([152, 132, 122], [1.42, 0., 0.56, 0.22], lo + 2., lo + 2.24);
        for z in [-0.2, 0.2] {
            s.block(c, [1.14, z, 0.1, 0.22], lo + 2.2, lo + 2.5);
        }
    });
}

/// Gangala-na-Bodio, the school for elephants. `+z` is south.
pub(super) fn school(s: &mut Site) {
    let phase = s.phase.unwrap_or("after");
    ground(
        s,
        [140., 110.],
        [64, 52],
        |_| 0.,
        |p, _, _| {
            if phase != "quiet" && (p / Vec2::new(62., 34.)).length() < 1. {
                [186, 142, 98]
            } else {
                [156, 152, 88]
            }
        },
    );
    for i in 0..s.steps(70, 40, 14) {
        let a = Vec2::from_angle(TAU * odd(i + 8)) * Vec2::new(112., 88.);
        let p = a * odd(i + 108).sqrt();
        if (p / Vec2::new(70., 42.)).length() > 1. {
            s.tree(p, LOW, 5. + 5. * odd(i + 208));
        }
    }
    let brick = [172, 96, 70];
    match phase {
        "school" => {
            // Two gateposts, and the hall with the harnesses.
            s.block(brick, [0., -30., 34., 9.], 0.3, 4.4);
            s.hipped(THATCH, [0., -30., 38., 13.], [4.2, 8.6]);
            for i in 0..9 {
                hut(
                    s,
                    Vec2::new(-52. + 13. * i as f32, 44. + 4. * odd(i)),
                    LOW,
                    2.6,
                );
            }
            // The register's called every morning, and they all come.
            for i in 0..s.steps(24, 24, 0) {
                let [x, z] = [-44. + 8. * (i % 12) as f32, -6. + 13. * (i / 12) as f32];
                let k = 0.62 + 0.24 * odd(i + 2);
                elephant(s, Vec2::new(x, z), FRAC_PI_2, LOW, k);
                if i % 3 == 0 {
                    folk(s, &[(x, z - 0.2)], LOW + 3.1 * k);
                }
            }
            // One's doing woodwork.
            elephant(s, Vec2::new(54., 22.), 0.3, LOW, 0.9);
            s.beam(
                OAK,
                Vec3::new(44., LOW + 0.3, 18.),
                Vec3::new(50., LOW + 0.3, 20.4),
                0.4,
            );
            folk(s, &[(4., 26.), (6., 27.), (-3., 27.)], LOW);
        }
        "after" => {
            s.block(brick, [0., -30., 34., 9.], 0.3, 4.4);
            s.hipped([142, 136, 128], [0., -30., 37., 12.], [4.2, 7.8]);
            for x in [-9., 9.] {
                s.block(brick, [x, 26., 1.6, 1.6], 0.3, 4.6);
                s.block(LIME, [x, 26., 2., 2.], 4.5, 4.9);
            }
            folk(s, &[(-2., -22.), (3., -23.)], LOW);
            for (x, z, k) in [(-96., 20., 1.), (-103., 26., 0.6)] {
                elephant(s, Vec2::new(0.9 * x, z), 0.2, LOW, k);
            }
        }
        _ => {
            for i in 0..9 {
                let p = Vec2::new(-40. + 9. * i as f32, -8. + 16. * odd(i));
                elephant(s, p, 0.3 * odd(i + 9), LOW, 0.5 + 0.5 * odd(i + 19));
            }
        }
    }
}

/// Bouamir, in the Dja: a camp on legs next to a very big flat rock. `-x` is the rock.
pub(super) fn bouamir(s: &mut Site) {
    let phase = s.phase.unwrap_or("camp");
    let rock = |p: Vec2| {
        let q = p + Vec2::new(66., -10.);
        let a = q.to_angle();
        q.length() / (44. + 8. * (2. * a + 0.6).sin() + 4. * (5. * a).sin())
    };
    let high = |p: Vec2| 5. * (1. - ease(0.2, 1.05, rock(p)));
    ground(s, [150., 120.], [84, 68], high, |p, _, _| match rock(p) {
        d if d > 1. => FLOOR,
        d if d > 0.86 => [152, 152, 92],
        _ if (0.13 * p.x).sin() * (0.17 * p.y).sin() > 0.62 => [128, 142, 82],
        _ => [132, 126, 120],
    });
    let camp = phase == "camp";
    forest(
        s,
        [150., 120.],
        170,
        |p| high(p) + 0.4,
        |p| rock(p) < 1.06 || camp && (p - Vec2::new(44., 0.)).length() < 29.,
    );
    // A hornbill's going over with its luggage in front.
    for (x, z, y) in [(-50., 0., 24.), (-58., 5., 26.)] {
        if s.near() {
            s.beam(
                [52, 52, 56],
                Vec3::new(x - 0.7, y, z),
                Vec3::new(x + 0.6, y + 0.1, z),
                0.2,
            );
            s.block([52, 52, 56], [x, z, 0.5, 2.2], y, y + 0.08);
            s.block([226, 188, 92], [x + 0.9, z, 0.6, 0.12], y, y + 0.2);
        }
    }
    if camp {
        for (x, z, l, w) in [
            (36., -10., 9., 7.),
            (52., -12., 12., 7.),
            (34., 8., 8., 7.),
            (52., 9., 10., 8.),
        ] {
            for (u, v) in [(-0.44, -0.44), (0.44, -0.44), (0.44, 0.44), (-0.44, 0.44)] {
                s.block(OAK, [x + u * l, z + v * w, 0.24, 0.24], 0.2, 4.3);
            }
            s.block([158, 124, 84], [x, z, l, w], LOW + 0.5, LOW + 0.7);
            s.ridged([92, 122, 132], [x, z, l + 2., w + 2.], 4.2, 1.8);
        }
        folk(s, &[(36., -9.), (50., -11.), (54., -12.)], LOW + 0.7);
        folk(s, &[(43., 0.), (45., 1.)], LOW);
        let y = high(Vec2::new(-60., 12.)) + LOW - 0.1;
        folk(s, &[(-60., 12.), (-62., 14.)], y);
    }
}

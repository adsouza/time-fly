//! The Tree of Ténéré: for a long time the only one for 200 km in any direction, and then a lorry hit it.
use super::*;

const SAND: Colour = [226, 190, 134];
const LEE: Colour = [204, 164, 110];
const BARK: Colour = [116, 90, 66];
const STEEL: Colour = [168, 168, 164];

pub(super) fn tree(s: &mut Site) {
    let phase = s.phase.unwrap_or("metal");
    sand(s, [70., 58.], [44, 40], [SAND, LEE], |p| {
        let away = ease(16., 40., p.length());
        away * (0.9 + 0.9 * (0.13 * p.x + 0.6 * (0.11 * p.y).sin()).sin())
    });
    if phase == "metal" {
        metal(s);
    } else {
        acacia(s);
    }
    if phase != "alone" {
        well(s, Vec2::new(9., 7.));
    }
    match phase {
        "alone" => {
            // It's on every map. It's one tree, and it's on every map.
            for i in 0..7 {
                let load = [LIME, [176, 74, 58], [92, 108, 138]][i % 3];
                camel(
                    s,
                    Vec2::new(-26. + 5.2 * i as f32, 15. + (0.9 * i as f32).sin()),
                    0.1,
                    LOW,
                    Some(load),
                );
            }
            folk(s, &[(-2., 4.), (1.6, 4.6), (12., 14.)], LOW);
        }
        "well" => {
            camel(s, Vec2::new(14., 11.), 3.6, LOW, None);
            camel(s, Vec2::new(17., 6.), 2.9, LOW, Some(LIME));
            folk(s, &[(7., 9.6), (11.4, 9.)], LOW);
        }
        _ => folk(s, &[(3., 5.), (4.6, 4.4)], LOW),
    }
}

/// An acacia with two trunks, which leaned on nobody, since there was nobody.
fn acacia(s: &mut Site) {
    let fork = Vec3::new(0.15, LOW + 0.7, 0.);
    s.beam(BARK, Vec3::new(0., 0.2, 0.), fork, 0.24);
    let tips = [
        Vec3::new(1.3, 3.1, 0.4),
        Vec3::new(-0.9, 3.4, -0.3),
        Vec3::new(0.2, 3.7, 0.9),
        Vec3::new(0.4, 3.5, -1.1),
    ];
    for (i, t) in tips.into_iter().enumerate() {
        let t = t + LOW * Vec3::Y;
        s.beam(BARK, fork, t, 0.13);
        let p = Vec2::new(t.x, t.z);
        let c = tone([126, 146, 88], 7 * i as i32 - 10);
        s.post(
            c,
            p * 1.15,
            &[
                (0.5, t.y - 0.5),
                (1.5, t.y - 0.1),
                (1.1, t.y + 0.4),
                (0., t.y + 0.7),
            ],
            s.steps(11, 8, 5),
        );
        if s.near() {
            for k in 0..4 {
                let q = p * 1.15 + 1.2 * Vec2::from_angle(1.6 * k as f32 + i as f32);
                s.boulder(tone(c, 8), q, t.y - 0.3, 0.55);
            }
        }
    }
}

/// What's there now: pipes, welded together by somebody who missed it.
fn metal(s: &mut Site) {
    s.block([176, 168, 154], [0., 0., 3., 3.], 0.2, LOW + 0.35);
    s.rod(STEEL, Vec3::new(0., 0.4, 0.), Vec3::new(0., 7., 0.), 0.13);
    for (i, y) in [3., 3.9, 4.8, 5.6, 6.3].into_iter().enumerate() {
        for k in 0..2 {
            let v = Vec2::from_angle(1.3 * i as f32 + PI * k as f32);
            let r = 1.7 - 0.22 * i as f32;
            s.rod(
                STEEL,
                Vec3::new(0., y - 0.6, 0.),
                point(r * v, y + 0.5),
                0.07,
            );
        }
    }
}

fn well(s: &mut Site, p: Vec2) {
    s.ring([176, 164, 142], p, [0.75, 1.1], 0.2, LOW + 0.8);
    s.block([46, 52, 58], [p.x, p.y, 1.1, 1.1], 0.1, LOW + 0.1);
    for x in [-1.2, 1.2] {
        s.rod(
            OAK,
            Vec3::new(p.x + x, 0.4, p.y),
            Vec3::new(p.x, LOW + 2.6, p.y),
            0.08,
        );
    }
    s.block([176, 164, 142], [p.x + 3., p.y, 3., 1.], 0.2, LOW + 0.5);
}

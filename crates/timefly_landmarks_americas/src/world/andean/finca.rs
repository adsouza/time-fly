//! A coffee farm at Salento. The roof slides off when it's sunny, like a drawer, so that the coffee dries,
//! and back on when it rains, which is about an hour later. `+z` is downhill.
use super::*;

const WHITE: Colour = [244, 242, 232];
const CHERRY: Colour = [196, 58, 48];
const BEAN: Colour = [214, 192, 146];

pub(super) fn farm(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let first = phase == "axes";
    hillside(s, first);
    if first {
        hut(s, [0., 0., 9., 6.], 0., 2.4);
        for i in 0..14 {
            let v = Vec2::from_angle(2.4 * i as f32) * (11. + 1.6 * i as f32);
            s.post([150, 116, 84], v, &[(0.8, 0.), (0.7, 0.9), (0., 0.92)], 7);
        }
        for i in 0..5 {
            s.beam(
                OAK,
                Vec3::new(-20. + 5. * i as f32, 0.6, 14.),
                Vec3::new(-12. + 5. * i as f32, 0.6, 18.),
                0.5,
            );
        }
        folk(s, &[(6., 7.), (-8., 10.), (14., 12.), (-3., 5.)], 0.);
        return;
    }
    house(s, phase == "now");
    dryer(s);
    if phase == "now" {
        folk(
            s,
            &[(-4., 10.), (-3., 11.), (10., 12.), (28., 12.), (-30., 20.)],
            0.,
        );
    } else {
        // Two mules with sacks. Everything here goes up and down by mule.
        for i in 0..3 {
            super::super::antillas::mule(
                s,
                Vec2::new(-14. - 3.4 * i as f32, 13. + 0.6 * i as f32),
                0.,
                Vec2::X,
                Some([206, 188, 148]),
            );
        }
        folk(
            s,
            &[(-11., 12.), (4., 10.), (20., 14.), (-30., 22.), (30., 24.)],
            0.,
        );
    }
}

/// Coffee in rows, plantains for shade, and bamboo.
fn hillside(s: &mut Site, wild: bool) {
    let n = s.steps(16, 11, 6);
    for j in 0..6 {
        for i in 0..n {
            let p = Vec2::new(-46. + 92. * i as f32 / (n - 1) as f32, 22. + 4.6 * j as f32);
            if !wild {
                s.boulder([52, 104, 58], p, 0., 1.1);
                if s.near() && (i + j) % 3 == 0 {
                    s.boulder(CHERRY, p + Vec2::new(0.6, 0.8), 0.8, 0.24);
                }
            }
        }
    }
    for (x, z) in [
        (-34., 28.),
        (-10., 36.),
        (18., 30.),
        (40., 40.),
        (-44., 42.),
    ] {
        if !wild {
            plantain(s, Vec2::new(x, z));
        }
    }
    for i in 0..if wild { 14 } else { 5 } {
        let p = Vec2::new(-48. + 21. * (i % 5) as f32, -20. - 7. * (i / 5) as f32);
        s.tree(p, 0., 9. + (i % 3) as f32);
    }
    // Guadua, which is bamboo as thick as a leg. The houses are made of it, inside.
    for i in 0..s.steps(18, 10, 5) {
        let v = Vec2::from_angle(2.4 * i as f32) * (0.9 * (i as f32).sqrt());
        let p = Vec2::new(42., -4.) + v;
        let top = point(p + 1.1 * v, 12. + (i % 4) as f32);
        s.beam([142, 164, 86], point(p, 0.), top, 0.13);
        s.boulder([124, 160, 82], p + 1.1 * v, top.y - 1.2, 1.3);
    }
}

fn plantain(s: &mut Site, p: Vec2) {
    s.post([150, 164, 98], p, &[(0.3, 0.), (0.2, 3.)], 6);
    for k in 0..6 {
        let v = Vec2::from_angle(TAU * k as f32 / 6. + p.x);
        let w = 0.45 * point(v.perp(), 0.);
        let [a, b, c] = [
            point(p, 2.9),
            point(p + 1.3 * v, 4.4),
            point(p + 2.7 * v, 3.5),
        ];
        let part = s.m.part([98, 156, 74]);
        face(part, &[a, b - w, c, b + w], Vec3::Y);
        face(part, &[a, b + w, c, b - w], Vec3::NEG_Y);
    }
}

/// White walls, red wood, and a porch all round with flowers and hammocks on it.
fn house(s: &mut Site, now: bool) {
    s.block([172, 158, 138], [0., 0., 27., 14.], 0., 0.9);
    s.block(WHITE, [0., -0.4, 21., 8.6], 0.8, 4.4);
    s.block(CHERRY, [0., -0.4, 21.2, 8.8], 0.8, 1.7);
    s.hipped(TILES, [0., 0., 28.6, 15.8], [4.2, 8.4]);
    for i in 0..8 {
        for side in [-1., 1.] {
            let x = -12.6 + 3.6 * i as f32;
            s.block(CHERRY, [x, 6.4 * side, 0.26, 0.26], 0.8, 4.3);
            if i < 7 && !(i == 3 && side > 0.) {
                s.beam(
                    [238, 190, 72],
                    Vec3::new(x, 1.8, 6.4 * side),
                    Vec3::new(x + 3.6, 1.8, 6.4 * side),
                    0.09,
                );
                if side > 0. && s.near() {
                    s.boulder([226, 110, 128], Vec2::new(x + 1.8, 6.5), 1.9, 0.34);
                }
            }
        }
    }
    for i in 0..5 {
        let x = -8. + 4. * i as f32;
        let door = i % 2 == 0;
        pane(
            s,
            CHERRY,
            Vec3::new(x, if door { 0.9 } else { 1.8 }, 3.94),
            Vec2::Y,
            [1.4, if door { 2.6 } else { 1.7 }],
        );
        pane(
            s,
            if now { [70, 142, 120] } else { [238, 190, 72] },
            Vec3::new(x, if door { 1. } else { 1.95 }, 4.),
            Vec2::Y,
            [1., if door { 2.3 } else { 1.4 }],
        );
    }
    if now {
        s.rod(
            LIME,
            Vec3::new(5.4, 2.9, 5.2),
            Vec3::new(9., 2.9, 5.2),
            0.03,
        );
        s.block([214, 96, 74], [7.2, 5.2, 2.2, 0.8], 1.9, 2.1);
    }
}

/// The drying house, with its roof run out along rails and coffee on the floor under the sun.
fn dryer(s: &mut Site) {
    let [x, z] = [26., 6.];
    s.block(WHITE, [x, z, 9., 7.], 0., 3.2);
    s.block(OAK, [x, z, 10., 8.], 3.1, 3.5);
    s.block(BEAN, [x, z, 9., 7.], 3.5, 3.66);
    pane(s, CHERRY, Vec3::new(x, 0.2, z + 3.53), Vec2::Y, [1.6, 2.4]);
    for side in [-1., 1.] {
        s.beam(
            OAK,
            Vec3::new(x - 5., 3.8, z + 4. * side),
            Vec3::new(x + 15., 3.8, z + 4. * side),
            0.14,
        );
        for q in [9., 14.6] {
            s.block(OAK, [x + q, z + 4. * side, 0.3, 0.3], 0., 3.8);
        }
    }
    s.ridged([168, 172, 172], [x + 10.2, z, 10., 9.], 4., 2.);
    s.figure([84, 112, 150], Vec2::new(x - 2., z), 3.66, 1.6);
    s.beam(
        OAK,
        Vec3::new(x - 1.6, 4.8, z),
        Vec3::new(x + 0.4, 3.7, z + 0.6),
        0.04,
    );
}

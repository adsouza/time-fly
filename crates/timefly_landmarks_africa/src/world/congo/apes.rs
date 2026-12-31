//! Three lots of cousins.
use super::*;
use std::f32::consts::FRAC_PI_2;

const BLACK: Colour = [52, 48, 48];
const SILVER: Colour = [168, 168, 170];

/// Bonobos in Salonga, and their beds. `+x` is east.
pub(super) fn bonobos(s: &mut Site) {
    let phase = s.phase.unwrap_or("count");
    ground(s, [110., 96.], [40, 36], |_| 0., |_, _, _| FLOOR);
    forest(s, [110., 96.], 110, |_| LOW, |p| p.length() < 13.);
    // They make a new bed every night, up a tree, and never have to make it in the morning.
    for i in 0..s.steps(12, 9, 5) {
        let p = Vec2::from_angle(0.55 * i as f32) * (14. + 5. * odd(i + 60));
        let h = 8. + 5. * odd(i + 80);
        s.post([132, 118, 100], p, &[(0.34, 0.2), (0.2, LOW + h)], 6);
        s.boulder(tone(LEAF, 12), p, LOW + h + 1.6, 2.);
        s.post(
            [104, 112, 62],
            p + Vec2::new(0.9, 0.3),
            &[
                (0.3, LOW + h - 0.6),
                (0.9, LOW + h - 0.3),
                (0.95, LOW + h + 0.05),
                (0.5, LOW + h),
            ],
            8,
        );
    }
    for i in 0..8 {
        let p = Vec2::from_angle(0.8 * i as f32) * (3. + 5. * odd(i));
        ape(s, p, TAU * odd(i + 8), LOW, 0.62 + 0.1 * odd(i + 16), BLACK);
    }
    if phase == "count" {
        for i in 0..4 {
            let p = Vec2::new(-34. + 5. * i as f32, 9. + 2. * odd(i));
            tent(s, [92, 122, 112], p, LOW);
        }
        folk(s, &[(-14., 4.), (-15.5, 2.5), (-22., 6.)], LOW);
    }
}

/// Casimir, of Kahuzi, who was asked very politely. `+x` is east.
pub(super) fn casimir(s: &mut Site) {
    let phase = s.phase.unwrap_or("visit");
    let high =
        |p: Vec2| 0.1 * (p.x + 90.) * ease(100., 70., p.length()) + 1.4 * (0.07 * p.y).sin() + 1.4;
    ground(s, [110., 96.], [56, 48], high, |_, _, _| [92, 116, 66]);
    forest(s, [110., 96.], 46, |p| high(p) + 0.4, |p| p.length() < 26.);
    // Bamboo.
    for i in 0..s.steps(110, 54, 18) {
        let a = Vec2::from_angle(TAU * odd(i + 4)) * (17. + 34. * odd(i + 204));
        if a.y > 8. && a.x.abs() < 14. {
            continue;
        }
        let y = high(a) + 0.3;
        let lean = Vec2::from_angle(TAU * odd(i + 404)) * 1.4;
        s.beam(
            [142, 162, 82],
            Vec3::new(a.x, y - 0.3, a.y),
            Vec3::new(a.x + lean.x, y + 7. + 3. * odd(i), a.y + lean.y),
            0.13,
        );
        s.boulder([122, 156, 76], a + lean, y + 7.4 + 3. * odd(i), 1.1);
    }
    let y = high(Vec2::ZERO) + LOW - 0.1;
    ape(s, Vec2::ZERO, FRAC_PI_2, y, 1., SILVER);
    for i in 0..9 {
        let p = Vec2::from_angle(3.3 + 0.36 * i as f32) * (4. + 6. * odd(i + 1));
        let k = if i % 3 == 0 { 0.34 } else { 0.72 };
        ape(s, p, TAU * odd(i + 21), high(p) + LOW - 0.1, k, BLACK);
    }
    let to = |z: f32| high(Vec2::new(0., z)) + LOW - 0.1;
    match phase {
        // One person, standing up, with a leaf in their mouth.
        "asked" => folk(s, &[(0., 6.)], to(6.)),
        "visit" => folk(
            s,
            &[
                (-3., 9.),
                (-1.6, 9.4),
                (0., 9.2),
                (1.5, 9.5),
                (3., 9.1),
                (0.6, 7.6),
            ],
            to(9.),
        ),
        _ => {}
    }
}

/// The nut crackers of Taï. `+x` is east.
pub(super) fn nuts(s: &mut Site) {
    let phase = s.phase.unwrap_or("dig");
    ground(
        s,
        [110., 96.],
        [48, 42],
        |p| -0.3 * ease(5., 2., (p.y + 22. + 5. * (0.06 * p.x).sin()).abs()),
        |p, _, _| {
            if (p.y + 22. + 5. * (0.06 * p.x).sin()).abs() < 3.4 {
                [122, 112, 82]
            } else {
                FLOOR
            }
        },
    );
    forest(
        s,
        [110., 96.],
        100,
        |_| LOW - 0.1,
        |p| p.length() < 15. || (p.y + 22.).abs() < 9.,
    );
    for i in 0..5 {
        let p = Vec2::from_angle(1.2 * i as f32 + 0.3) * 6.;
        // An anvil out of a root, a nut, and a hammer that weighs as much as a cat.
        s.beam(
            OAK,
            Vec3::new(p.x - 0.9, LOW - 0.1, p.y),
            Vec3::new(p.x + 0.9, LOW, p.y + 0.4),
            0.24,
        );
        s.boulder([152, 146, 138], p + Vec2::new(0.1, 0.1), LOW + 0.42, 0.24);
        for k in 0..s.steps(7, 4, 0) {
            let a = Vec2::from_angle(TAU * odd(k + 9 * i)) * (0.6 + 0.6 * odd(k + 70));
            s.boulder([186, 158, 112], p + a, LOW - 0.02, 0.09);
        }
        let k = if i == 3 { 0.4 } else { 0.72 };
        ape(
            s,
            p * 1.17,
            1.2 * i as f32 + 0.3 + std::f32::consts::PI,
            LOW,
            k,
            BLACK,
        );
    }
    if phase == "dig" {
        // Somebody's digging up their kitchen, with string round it.
        let y = LOW + 0.5;
        for (a, b) in [
            ((-20., 3.), (-14., 3.)),
            ((-14., 3.), (-14., 9.)),
            ((-14., 9.), (-20., 9.)),
            ((-20., 9.), (-20., 3.)),
            ((-17., 3.), (-17., 9.)),
            ((-20., 6.), (-14., 6.)),
        ] {
            let [a, b] = [a, b].map(|(x, z)| Vec3::new(x, y, z));
            s.rod(LIME, a, b, 0.03);
            s.block(OAK, [a.x, a.z, 0.1, 0.1], 0.4, y + 0.1);
        }
        s.block([84, 66, 48], [-18.5, 4.5, 2.6, 2.6], 0.3, LOW + 0.06);
        folk(s, &[(-16., 7.), (-12.6, 5.), (-21., 8.)], LOW);
    }
}

//! The town gate at Colonia. Portugal had this place and then Spain had it and then Portugal had it, about
//! ten times. `+z` is outside. `-z` is the town.
use super::*;

const WALL: Colour = [156, 146, 132];
/// Where the gate is, along the wall.
const GATE: f32 = 34.;

pub(super) fn gate(s: &mut Site) {
    let phase = s.phase.unwrap_or("back");
    let grass = [112, 148, 82];
    if phase == "flat" {
        // Spain got it and knocked the wall down, so that nobody could want it any more.
        for i in 0..s.steps(40, 22, 11) {
            let x = -56. + 112. * i as f32 / 40.;
            s.block(
                tone(WALL, 8 * (i % 3) as i32 - 8),
                [x, 1.6 * ((i * 7 % 5) as f32 - 2.), 2.4, 1.6],
                0.,
                0.7 + 0.25 * (i % 4) as f32,
            );
        }
        for i in 0..5 {
            s.tree(
                Vec2::new(-46. + 22. * i as f32, -6. + 3. * (i % 2) as f32),
                0.,
                5.,
            );
        }
        folk(s, &[(20., -8.), (21., -9.)], 0.);
        return;
    }
    let high = 5.6;
    s.block([98, 104, 84], [0., 10., 114., 8.], 0., 0.63);
    s.block(grass, [0., 17., 114., 6.], 0., 1.2);
    for (a, b) in [(-57., GATE - 5.), (GATE + 5., 57.)] {
        let [m, l] = [0.5 * (a + b), b - a];
        s.block(WALL, [m, 2., l, 4.4], 0., high);
        s.block(tone(WALL, 18), [m, 4., l, 0.9], high, high + 1.3);
        s.block(grass, [m, -3., l, 6.], 0., 0.6 * high);
        s.block(tone(WALL, 18), [m, 2., l + 0.2, 4.8], high - 0.5, high);
    }
    // The gate.
    s.block(WALL, [GATE, 2., 10.4, 5.4], 0., 7.4);
    s.block(tone(WALL, 18), [GATE, 2., 11., 6.], 7., 7.7);
    s.taper(WALL, [GATE, 2., 8., 3.], 7.7, 10., [2.4, 1.4]);
    for side in [-1., 1.] {
        let v = Vec2::new(0., side);
        let z = 2. + 2.74 * side;
        arch(s, tone(WALL, 26), Vec3::new(GATE, 0.64, z), v, [3.2, 4.4]);
        s.block(tone(WALL, 26), [GATE + 3.4, z, 0.8, 0.5], 0., 7.);
        s.block(tone(WALL, 26), [GATE - 3.4, z, 0.8, 0.5], 0., 7.);
    }
    s.medal(tone(WALL, 40), Vec3::new(GATE, 8.6, 3.2), Vec2::Y, 0.8);
    // A bridge that goes up.
    s.block(OAK, [GATE, 9.6, 3.6, 9.8], 1.2, 1.5);
    s.block(PAVING, [GATE, 17.4, 5., 7.], 0., 1.5);
    for side in [-1., 1.] {
        s.rod(
            DARK,
            Vec3::new(GATE + 1.7 * side, 5.8, 4.8),
            Vec3::new(GATE + 1.7 * side, 1.5, 13.6),
            0.06,
        );
    }
    if phase == "wall" {
        for x in [-48., -32., -16., 0., 16., 50.] {
            super::super::antillas::gun(s, Vec2::new(x, 1.4), high, Vec2::Y);
        }
        flag(s, [240, 240, 236], [184, 46, 50]);
        folk(s, &[(GATE, 16.), (GATE + 1., 17.)], 1.5);
        folk(s, &[(-24., 1.), (8., 1.), (-40., 1.)], high);
    } else {
        for x in [-44., -20., 4.] {
            super::super::antillas::gun(s, Vec2::new(x, 1.4), high, Vec2::Y);
        }
        folk(s, &[(GATE, 16.), (GATE + 1., 15.)], 1.5);
        folk(
            s,
            &[(GATE - 6., -9.), (GATE - 7., -10.), (GATE + 4., -12.)],
            0.,
        );
        for i in 0..4 {
            s.tree(Vec2::new(-46. + 20. * i as f32, -12.), 0., 8.);
        }
    }
}

fn flag(s: &mut Site, a: Colour, b: Colour) {
    let p = Vec2::new(GATE - 8., 1.);
    s.beam(OAK, point(p, 5.), point(p, 14.), 0.11);
    s.m.flags.push(timefly_landmarks_kit::flags::Flag::new(
        point(p, 13.8),
        2.8,
        2.0,
        0.12,
        timefly_landmarks_kit::flags::Pattern::Emblem {
            field: a,
            emblem: b,
            kind: timefly_landmarks_kit::flags::EmblemKind::Square,
        },
    ));
}

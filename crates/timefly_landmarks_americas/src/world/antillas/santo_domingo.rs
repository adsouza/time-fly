//! The cathedral of Santo Domingo, the first one in the Americas. It hasn't got a tower, because the one
//! they started would've been taller than the fort's, and the guards complained. `-x` is west.
use super::*;

const GOLD: Colour = [214, 190, 142];
const BRICK_OLD: Colour = [180, 138, 108];
const FRONT: f32 = -37.;

pub(super) fn cathedral(s: &mut Site) {
    let phase = s.phase.unwrap_or("basilica");
    // One long roof over three aisles, and chapels stuck along both sides.
    s.block(BRICK_OLD, [2., 7., 62., 24.], 0., 15.);
    for i in 0..6 {
        let x = -24. + 9.6 * i as f32;
        s.dome_on([196, 186, 166], [x, 7.], 14.8, 4.2, 1.8);
        for side in [-1., 1.] {
            s.dome_on([196, 186, 166], [x, 7. + 8. * side], 14.8, 3.4, 1.4);
        }
    }
    s.merlons(
        BRICK_OLD,
        [Vec2::new(-28., -5.), Vec2::new(33., -5.)],
        15.,
        2.6,
        [1.5, 1., 0.8],
    );
    s.merlons(
        BRICK_OLD,
        [Vec2::new(-28., 19.), Vec2::new(33., 19.)],
        15.,
        2.6,
        [1.5, 1., 0.8],
    );
    for side in [-1., 1.] {
        let v = Vec2::new(0., side);
        let z = 7. + 12. * side;
        for i in 0..6 {
            let x = -23.6 + 9.6 * i as f32;
            if side < 0. || i < 5 {
                s.block(GOLD, [x, z + 3.4 * side, 8.4, 7.], 0., 8.);
                cornice(s, GOLD, [x, z + 3.4 * side, 8.4, 7.], 8.);
                s.light(
                    PANE,
                    Vec3::new(x, 2.6, z + 6.95 * side),
                    v,
                    [1.2, 3.4],
                    true,
                );
            }
            s.light(
                GOLD,
                Vec3::new(x, 9.4, z + 0.02 * side),
                v,
                [2.2, 4.4],
                true,
            );
            s.light(
                PANE,
                Vec3::new(x, 9.8, z + 0.07 * side),
                v,
                [1.3, 3.6],
                true,
            );
        }
    }
    // The end with the altar has five sides.
    let apse: Vec<Vec2> = [(32., -1.), (37., 2.), (37., 12.), (32., 15.)]
        .map(Vec2::from)
        .to_vec();
    s.polygon(BRICK_OLD, &apse, 0., 14.);
    front(s);
    stump(s);
    square(s, phase);
}

/// The gold-coloured front: two round arches side by side with one leg in the middle, and carving all round.
fn front(s: &mut Site) {
    s.block(GOLD, [FRONT + 3.6, 7., 7.2, 24.], 0., 12.);
    s.block(GOLD, [FRONT + 5., 7., 4.4, 13.], 12., 15.4);
    cornice(s, GOLD, [FRONT + 3.6, 7., 7.2, 24.], 12.);
    let out = Vec2::NEG_X;
    for side in [-1., 1.] {
        let z = 7. + 3.1 * side;
        for (k, [w, h]) in [[5.4, 9.6], [4.4, 8.6], [3.4, 7.6]].into_iter().enumerate() {
            s.light(
                if k % 2 == 0 {
                    tone(GOLD, 16)
                } else {
                    tone(GOLD, -26)
                },
                Vec3::new(FRONT - 0.04 - 0.05 * k as f32, 0.6, z),
                out,
                [w, h],
                false,
            );
        }
        s.light(OAK, Vec3::new(FRONT - 0.2, 0.6, z), out, [2.6, 4.6], false);
        s.light(PANE, Vec3::new(FRONT - 0.2, 5.4, z), out, [2.2, 2.4], false);
        // Round windows over the side doors, and buttresses.
        s.medal(
            tone(GOLD, -26),
            Vec3::new(FRONT - 0.05, 8.6, 7. + 9. * side),
            out,
            1.3,
        );
        s.medal(PANE, Vec3::new(FRONT - 0.1, 8.6, 7. + 9. * side), out, 0.9);
        for t in [6.4, 12.4] {
            s.block(GOLD, [FRONT + 0.2, 7. + t * side, 1.6, 1.2], 0., 12.);
        }
        s.light(
            OAK,
            Vec3::new(FRONT - 0.1, 0.6, 7. + 9. * side),
            out,
            [2.4, 4.8],
            true,
        );
    }
    if s.near() {
        for i in 0..12 {
            s.block(
                tone(GOLD, 16),
                [FRONT - 0.12, 1.5 + i as f32, 0.3, 0.5],
                10.4,
                11.2,
            );
        }
        s.post(
            tone(GOLD, 16),
            Vec2::new(FRONT - 0.3, 7.),
            &[(0.34, 0.6), (0.26, 1.), (0.24, 5.6), (0.36, 6.)],
            8,
        );
    }
}

/// The tower that wasn't allowed: it stops just over the roof, with a few bells hung in what there is.
fn stump(s: &mut Site) {
    s.block(BRICK_OLD, [-31., -10.5, 9., 9.], 0., 13.);
    s.block(BRICK_OLD, [-31., -13.8, 8., 1.6], 13., 18.);
    for i in 0..3 {
        let x = -33.6 + 2.6 * i as f32;
        s.light(
            DARK,
            Vec3::new(x, 13.8, -14.62),
            Vec2::NEG_Y,
            [1.5, 2.9],
            false,
        );
        s.light(DARK, Vec3::new(x, 13.8, -12.98), Vec2::Y, [1.5, 2.9], false);
        s.post(
            [150, 116, 66],
            Vec2::new(x, -14.7),
            &[(0.42, 14.6), (0.24, 15.6), (0., 15.7)],
            6,
        );
    }
}

fn square(s: &mut Site, phase: &str) {
    s.block(PAVING, [2., -36., 90., 40.], 0., 0.63);
    s.block(PAVING, [FRONT - 7., 0., 14., 34.], 0., 0.63);
    match phase {
        "drake" => {
            // Drake's sailors slept in it and took what they could carry.
            for i in 0..5 {
                let p = Vec2::new(-28. + 12. * i as f32, -26. - 5. * (i % 2) as f32);
                s.ridged([222, 214, 190], [p.x, p.y, 5., 4.], 0.7, 2.4);
            }
            for i in 0..4 {
                s.block(
                    OAK,
                    [
                        -44. + 1.7 * (i % 2) as f32,
                        1. + 2.6 * (i / 2) as f32,
                        1.3,
                        0.9,
                    ],
                    0.6,
                    1.4,
                );
                s.block(
                    [206, 164, 70],
                    [
                        -44. + 1.7 * (i % 2) as f32,
                        1. + 2.6 * (i / 2) as f32,
                        1.,
                        0.6,
                    ],
                    1.4,
                    1.54,
                );
            }
            s.beam(
                OAK,
                Vec3::new(-6., 0.6, -34.),
                Vec3::new(-6., 9., -34.),
                0.12,
            );
            s.block(LIME, [-4., -34., 4., 0.08], 6.6, 9.);
            s.block([190, 48, 44], [-4., -34., 4., 0.12], 7.5, 8.1);
            s.block([190, 48, 44], [-4., -34., 0.7, 0.12], 6.6, 9.);
        }
        "basilica" => {
            let p = Vec2::new(2., -36.);
            s.block(LIME, [p.x, p.y, 5., 5.], 0.6, 2.);
            s.taper(LIME, [p.x, p.y, 3., 3.], 2., 5.4, [2., 2.]);
            s.figure([74, 92, 84], p, 5.4, 3.);
            s.beam(
                [74, 92, 84],
                point(p, 7.6),
                point(p + Vec2::new(-1.4, -0.6), 8.2),
                0.12,
            );
            for i in 0..10 {
                let v = Vec2::from_angle(TAU * i as f32 / 10.);
                s.tree(
                    p + Vec2::new(34. * v.x, 14. * v.y),
                    0.6,
                    7. + (i % 3) as f32,
                );
            }
        }
        _ => {}
    }
    folk(
        s,
        &[
            (-46., 6.),
            (-47., 7.),
            (-20., -24.),
            (4., -22.),
            (12., -28.),
            (-42., -8.),
            (24., -30.),
        ],
        0.63,
    );
}

//! Jodensavanne, up the river in Suriname. Jewish people had been thrown out of nearly everywhere, and here
//! they could have a town. They kept slaves in it. `-x` is down to the river.
use super::*;

const GABLE: Colour = [178, 112, 84];
const BLUE_STONE: Colour = [134, 142, 150];

pub(super) fn synagogue(s: &mut Site) {
    let phase = s.phase.unwrap_or("ruin");
    let ruin = matches!(phase, "burnt" | "ruin");
    s.block([206, 190, 156], [0., 0., 58., 44.], 0., 0.63);
    if ruin {
        left(s, phase == "ruin");
    } else {
        whole(s);
        fence(s);
        for (i, (x, z)) in [
            (-44., -34.),
            (-18., -38.),
            (10., -38.),
            (40., -34.),
            (-44., 34.),
            (-16., 38.),
            (12., 38.),
            (42., 34.),
        ]
        .into_iter()
        .enumerate()
        {
            home(s, Vec2::new(x, z), i);
        }
    }
    graves(s);
    let high = if ruin { 15. } else { 11. };
    for i in 0..s.steps(16, 12, 8) {
        let t = TAU * (i as f32 + 0.3) / 16.;
        let p = Vec2::new(70. * t.cos(), 58. * t.sin());
        if ruin || p.x > -20. {
            s.tree(p, 0., high + 1.7 * (i % 4) as f32);
        }
    }
    match phase {
        "party" => {
            // A hundred years old, and a thousand coloured lights.
            for side in [-1., 1.] {
                for i in 0..14 {
                    let x = -26. + 4. * i as f32;
                    s.rod(
                        OAK,
                        Vec3::new(x, 0.6, 17. * side),
                        Vec3::new(x, 3.2, 17. * side),
                        0.06,
                    );
                    let c: Colour = [
                        [240, 96, 80],
                        [250, 208, 88],
                        [104, 176, 220],
                        [130, 196, 120],
                    ][i % 4];
                    s.boulder(c, Vec2::new(x, 17. * side), 3., 0.34);
                }
                s.block(OAK, [2., 13. * side, 34., 1.5], 1.4, 1.6);
                s.block(LIME, [2., 13. * side, 34., 1.7], 1.56, 1.68);
            }
            let all: Vec<(f32, f32)> = (0..26)
                .map(|i| {
                    (
                        -14. + 2.6 * (i / 2) as f32,
                        if i % 2 == 0 { 11.4 } else { -14.6 },
                    )
                })
                .collect();
            folk(s, &all, 0.63);
        }
        "ruin" => folk(s, &[(-20., 4.), (-19., 5.), (6., 14.)], 0.63),
        "burnt" => {}
        _ => folk(
            s,
            &[
                (-22., 2.),
                (-21., 3.),
                (-20., -6.),
                (8., 14.),
                (18., -14.),
                (-34., 20.),
            ],
            0.63,
        ),
    }
}

/// The synagogue, as tall as a barn, with a gable at each end like a house in Amsterdam.
fn whole(s: &mut Site) {
    s.block(GABLE, [0., 0., 28., 13.], 0., 6.6);
    s.ridged(SHINGLE, [0., 0., 27., 14.4], 6.5, 6.4);
    for side in [-1., 1.] {
        let x = 13.9 * side;
        for (k, (w, hi)) in [(13.4, 8.4), (10., 10.2), (6.6, 12.), (3.2, 13.8)]
            .into_iter()
            .enumerate()
        {
            s.block(
                GABLE,
                [x, 0., 0.9, w],
                if k == 0 { 6.4 } else { hi - 1.9 },
                hi,
            );
            s.block(LIME, [x, 0., 1.1, w + 0.2], hi - 0.05, hi + 0.2);
        }
        let v = Vec2::new(side, 0.);
        for z in [-3.6, 3.6] {
            s.light(LIME, Vec3::new(14.38 * side, 1.6, z), v, [2., 3.8], false);
            s.light(PANE, Vec3::new(14.44 * side, 1.8, z), v, [1.5, 3.3], false);
        }
        s.light(OAK, Vec3::new(14.4 * side, 0.6, 0.), v, [2.4, 4.], false);
        let v = Vec2::new(0., side);
        for i in 0..5 {
            let x = -10. + 5. * i as f32;
            s.light(LIME, Vec3::new(x, 1.6, 6.53 * side), v, [2.1, 4.2], false);
            s.light(PANE, Vec3::new(x, 1.8, 6.6 * side), v, [1.6, 3.7], false);
        }
    }
}

fn fence(s: &mut Site) {
    for (a, b) in [
        ((-28., -21.), (28., -21.)),
        ((-28., 21.), (28., 21.)),
        ((-28., -21.), (-28., -3.)),
        ((-28., 3.), (-28., 21.)),
        ((28., -21.), (28., -3.)),
        ((28., 3.), (28., 21.)),
    ] {
        let [a, b]: [Vec2; 2] = [a.into(), b.into()];
        for y in [1.2, 1.9] {
            s.beam([150, 126, 98], point(a, y), point(b, y), 0.07);
        }
        let n = (a.distance(b) / 3.) as usize;
        for i in 0..=n {
            s.block(
                [150, 126, 98],
                [
                    a.lerp(b, i as f32 / n as f32).x,
                    a.lerp(b, i as f32 / n as f32).y,
                    0.22,
                    0.22,
                ],
                0.,
                2.2,
            );
        }
    }
}

/// A plank house on a brick foot, with a porch.
fn home(s: &mut Site, p: Vec2, i: usize) {
    let c: Colour = [[206, 198, 178], [178, 160, 132], [214, 206, 190]][i % 3];
    s.block(BRICK, [p.x, p.y, 13., 8.], 0., 0.7);
    s.block(c, [p.x, p.y, 13., 8.], 0.6, 4.2);
    s.ridged(SHINGLE, [p.x, p.y, 14.4, 9.6], 4.1, 4.2);
    let side = -p.y.signum();
    for (k, x) in [-4., 0., 4.].into_iter().enumerate() {
        pane(
            s,
            if k == 1 { OAK } else { [84, 112, 90] },
            Vec3::new(p.x + x, 0.9, p.y + 4.03 * side),
            Vec2::new(0., side),
            [1.4, 2.3],
        );
    }
}

/// What's left: the bottoms of the walls and one bit of a gable.
fn left(s: &mut Site, old: bool) {
    let c = if old { [150, 110, 90] } else { [120, 88, 74] };
    let tall = if old { 1.5 } else { 3.4 };
    for w in [
        [0., -6.2, 28., 0.8],
        [0., 6.2, 28., 0.8],
        [13.6, 0., 0.8, 13.],
    ] {
        s.broken(c, w, 0., tall);
    }
    s.broken(c, [-13.6, 0., 0.9, 13.], 0., tall + 2.);
    for i in 0..3 {
        for z in [-3., 3.] {
            s.block(c, [-7. + 7. * i as f32, z, 1., 1.], 0., 1.1);
        }
    }
    if !old {
        for i in 0..6 {
            s.beam(
                DARK,
                Vec3::new(-10. + 4. * i as f32, 0.8, -4.),
                Vec3::new(-8. + 4. * i as f32, 1.4, 3.),
                0.22,
            );
        }
        for (x, z) in [(-44., -34.), (10., -38.), (42., 34.), (-16., 38.)] {
            s.block([84, 74, 66], [x, z, 13., 8.], 0., 0.7);
            s.block(BRICK, [x + 5., z, 1.4, 1.6], 0., 5.);
        }
    }
}

/// Flat graves with writing in Hebrew and Portuguese. The stones came from Europe, by boat.
fn graves(s: &mut Site) {
    for i in 0..7 {
        for j in 0..4 {
            if (3 * i + j) % 5 != 0 {
                slab(
                    s,
                    if (i + j) % 3 == 0 {
                        [214, 210, 200]
                    } else {
                        BLUE_STONE
                    },
                    Vec2::new(34. + 4. * i as f32, -14. + 4.2 * j as f32),
                    2.4,
                );
            }
        }
    }
}

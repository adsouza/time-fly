//! Roberto Burle Marx's garden. Other people paint with paint. `+z` is downhill, and the pond.
use super::*;

const LEAF: [Colour; 5] = [
    [62, 118, 66],
    [98, 150, 74],
    [150, 178, 84],
    [140, 74, 96],
    [206, 170, 84],
];
const WALLS: Colour = [240, 236, 226];

pub(super) fn garden(s: &mut Site) {
    let phase = s.phase.unwrap_or("full");
    chapel(s);
    if phase == "chapel" {
        for i in 0..5 {
            for j in 0..4 {
                s.boulder(
                    LEAF[0],
                    Vec2::new(-4. + 7. * i as f32, 4. + 6. * j as f32),
                    0.,
                    1.5,
                );
            }
        }
        folk(s, &[(-16., 2.), (-17., 3.), (8., 8.)], 0.);
        return;
    }
    house(s);
    pond(s, phase == "full");
    beds(s, phase == "full");
    folk(s, &[(4., 4.), (-12., 6.), (20., 8.)], 0.63);
    if phase == "full" {
        folk(s, &[(-13., 7.), (-20., 14.), (28., 10.)], 0.63);
    }
}

/// Santo Antônio da Bica, which was here a very long time before him.
fn chapel(s: &mut Site) {
    s.placed(Vec2::new(-20., -8.), 0.5 * PI, |s| {
        s.placed(Vec2::ZERO, PI, |s| {
            s.block(WALLS, [0., 0., 18., 8.], 0., 5.4);
            s.ridged(TILES, [0.7, 0., 18.6, 9.4], 5.3, 2.6);
            s.block(WALLS, [-9., 0., 1., 8.4], 0., 6.4);
            s.taper(WALLS, [-9., 0., 1., 8.4], 6.4, 9.6, [0.8, 1.]);
            s.light(
                [84, 124, 148],
                Vec3::new(-9.54, 0.4, 0.),
                Vec2::NEG_X,
                [1.8, 3.4],
                false,
            );
            s.medal(PANE, Vec3::new(-9.54, 6.4, 0.), Vec2::NEG_X, 0.6);
            for z in [-2.6, 2.6] {
                sash(
                    s,
                    [84, 124, 148],
                    Vec3::new(-9.54, 3.6, z),
                    Vec2::NEG_X,
                    [0.8, 1.2],
                );
            }
            s.block(WALLS, [-8.6, -5.6, 2., 2.6], 0., 7.6);
            s.light(
                DARK,
                Vec3::new(-9.64, 5.4, -5.6),
                Vec2::NEG_X,
                [1.1, 1.7],
                false,
            );
            s.ridged(TILES, [-8.6, -5.6, 2.8, 3.2], 7.5, 0.9);
            cross(s, Vec2::new(-9., 0.), 9.4, 1.3);
        });
    });
}

/// His house, low, with a deep porch. The big stones came off buildings that people were pulling down.
fn house(s: &mut Site) {
    s.block([178, 168, 154], [12., -8., 36., 18.], 0., 0.7);
    s.block(WALLS, [12., -11., 32., 11.], 0.6, 4.3);
    s.hipped(TILES, [12., -8., 37., 19.4], [4.1, 7.6]);
    for i in 0..9 {
        let x = -4.6 + 4.15 * i as f32;
        s.block([172, 150, 124], [x, 0.2, 0.7, 0.7], 0.6, 4.2);
        if i < 8 {
            sash(
                s,
                [84, 124, 148],
                Vec3::new(x + 2.1, if i % 3 == 1 { 0.7 } else { 1.5 }, -5.46),
                Vec2::Y,
                [1.5, if i % 3 == 1 { 2.8 } else { 1.8 }],
            );
        }
    }
}

fn pond(s: &mut Site, full: bool) {
    let p = Vec2::new(8., 19.);
    let ring: Vec<Vec2> = (0..18)
        .map(|i| TAU * i as f32 / 18.)
        .map(|t| {
            p + Vec2::from_angle(t)
                * Vec2::new(17. + 3. * (2. * t).sin(), 7. + 1.6 * (3. * t).cos())
        })
        .collect();
    s.polygon(WATER, &ring, 0., 0.62);
    for i in 0..s.steps(26, 14, 7) {
        let v =
            Vec2::from_angle(2.4 * i as f32) * Vec2::new(11., 4.4) * ((i as f32 + 1.) / 26.).sqrt();
        s.post(LEAF[1], p + v, &[(0.8, 0.6), (0.9, 0.72), (0., 0.73)], 8);
        if full && i % 4 == 0 {
            s.post(
                [232, 142, 170],
                p + v,
                &[(0.1, 0.7), (0.34, 1.), (0., 1.05)],
                6,
            );
        }
    }
    // Stones out of old houses, stood up in the water like it was a town for frogs.
    if full {
        for (x, h) in [(-7., 3.6), (-4.6, 4.6), (-2., 2.8), (3., 4.), (5.4, 3.)] {
            s.block([186, 178, 164], [p.x + x, p.y - 4.8, 1.2, 1.], 0., h);
        }
    }
}

/// Beds in big wavy shapes, each one all the same plant.
fn beds(s: &mut Site, full: bool) {
    for (i, (x, z, a, b)) in [
        (-26., 12., 9., 5.),
        (-22., 24., 11., 4.6),
        (-38., 2., 6., 9.),
        (34., 6., 7., 6.),
        (36., 22., 8., 6.),
        (-40., 22., 6., 7.),
    ]
    .into_iter()
    .enumerate()
    {
        let p = Vec2::new(x, z);
        let ring: Vec<Vec2> = (0..16)
            .map(|k| TAU * k as f32 / 16.)
            .map(|t| {
                p + Vec2::from_angle(t) * Vec2::new(a, b) * (1. + 0.2 * (3. * t + i as f32).sin())
            })
            .collect();
        let c = LEAF[(i + 1) % 5];
        s.polygon(c, &ring, 0., 0.7);
        for k in 0..s.steps(if full { 26 } else { 10 }, 10, 4) {
            let v = Vec2::from_angle(2.4 * k as f32)
                * Vec2::new(0.8 * a, 0.8 * b)
                * ((k as f32 + 0.5) / 26.).sqrt();
            s.boulder(tone(c, 8 * (k % 3) as i32), p + v, 0.5, 0.7);
        }
    }
    let all = [
        (-30., -6., 12.),
        (-46., 12., 14.),
        (42., 14., 13.),
        (30., 28., 15.),
        (-14., 30., 11.),
        (46., -4., 12.),
        (38., -16., 14.),
    ];
    for &(x, z, h) in all.iter().take(if full { 7 } else { 3 }) {
        palm(s, Vec2::new(x, z), 0., if full { h } else { 0.5 * h });
    }
    if full {
        for i in 0..7 {
            // Bromeliads. They keep a cup of water in the middle, and there's a frog in it.
            let p = Vec2::new(-10. + 6. * i as f32, 31.);
            for k in 0..7 {
                let v = Vec2::from_angle(TAU * k as f32 / 7.);
                s.beam([188, 72, 82], point(p, 0.3), point(p + 1.1 * v, 1.3), 0.11);
            }
        }
    }
}

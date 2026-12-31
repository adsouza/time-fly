//! The square at Humberstone, in the driest desert there is. It rains about never, so everything's still
//! there. The theatre's on the `-z` side.
use super::*;

const PINE: Colour = [206, 168, 116];
const CREAM: Colour = [232, 214, 176];
const TURQUOISE: Colour = [112, 164, 158];
const DUST: Colour = [204, 182, 146];
const RUST: Colour = [158, 98, 66];

pub(super) fn plaza(s: &mut Site) {
    let phase = s.phase.unwrap_or("kept");
    s.block(DUST, [-6., 4., 104., 74.], 0., 0.63);
    if phase == "camp" {
        // Before it was Humberstone it was La Palma. Huts out of tin and sacks, and white stuff in heaps.
        for i in 0..5 {
            for j in 0..2 {
                let p = Vec2::new(-40. + 18. * i as f32, -18. + 16. * j as f32);
                s.block(tone(RUST, 8 * ((i + j) % 3)), [p.x, p.y, 13., 5.], 0., 2.7);
                s.ridged([150, 138, 124], [p.x, p.y, 13.8, 6.], 2.6, 1.2);
                pane(s, OAK, Vec3::new(p.x, 0.7, p.y + 2.53), Vec2::Y, [1.1, 1.8]);
            }
        }
        for (x, z, r) in [(-30., 26., 5.), (-14., 29., 4.), (4., 26., 6.)] {
            s.post(
                [238, 234, 224],
                Vec2::new(x, z),
                &[(r, 0.6), (0.5 * r, 0.6 + 0.4 * r), (0., 0.6 + 0.62 * r)],
                10,
            );
        }
        for i in 0..4 {
            super::super::antillas::mule(
                s,
                Vec2::new(20. + 4. * i as f32, 25.),
                0.63,
                Vec2::X,
                Some([226, 220, 206]),
            );
        }
        folk(
            s,
            &[
                (-22., 24.),
                (-8., 24.),
                (14., 24.),
                (-20., 6.),
                (8., 8.),
                (30., 8.),
            ],
            0.63,
        );
        return;
    }
    let wreck = phase == "empty";
    theatre(s, wreck, phase == "new");
    school(s, wreck);
    square(s, phase == "new", wreck);
    match phase {
        "new" => {
            let all: Vec<(f32, f32)> = (0..18)
                .map(|i| (-9. + 1.3 * i as f32, -17. + 1.8 * ((i * 5) % 3) as f32))
                .collect();
            folk(s, &all, 0.63);
            folk(
                s,
                &[
                    (-30., -4.),
                    (-32., -2.),
                    (-29., 2.),
                    (10., 14.),
                    (20., 30.),
                    (-6., 26.),
                ],
                0.63,
            );
        }
        "kept" => folk(s, &[(4., -12.), (6., -12.), (-12., 8.), (-30., 0.)], 0.63),
        _ => {}
    }
}

fn theatre(s: &mut Site, wreck: bool, new: bool) {
    let [x, z] = [2., -31.];
    let c = if new { CREAM } else { tone(CREAM, -18) };
    s.block(c, [x, z, 32., 19.], 0., 9.6);
    s.block(c, [x + 10., z - 1., 10., 17.], 9.5, 13.);
    if wreck {
        // The wind takes the roof off a sheet at a time.
        for i in 0..8 {
            if i % 3 != 1 {
                s.ridged(RUST, [x - 10. + 3. * i as f32 - 1., z, 2.8, 19.8], 9.5, 2.4);
            }
        }
        for i in 0..6 {
            s.beam(
                OAK,
                Vec3::new(x - 14. + 4. * i as f32, 9.6, z - 9.),
                Vec3::new(x - 14. + 4. * i as f32, 9.6, z + 9.),
                0.2,
            );
        }
    } else {
        s.ridged(tone(RUST, 20), [x - 5.4, z, 21., 20.], 9.5, 2.4);
    }
    s.ridged(tone(RUST, 10), [x + 10., z - 1., 11., 18.], 12.9, 1.4);
    // A straight-up modern front, with a roof out over the door.
    let f = z + 9.5;
    let out = Vec2::Y;
    s.block(c, [x, f + 0.3, 33., 1.4], 0., 10.6);
    s.block(c, [x, f + 0.5, 13., 1.6], 0., 12.8);
    for q in [-4.4, 0., 4.4] {
        s.block(TURQUOISE, [x + q, f + 1.4, 0.8, 0.5], 5.4, 12.4);
        pane(s, OAK, Vec3::new(x + q, 0.7, f + 1.34), out, [2.8, 3.]);
    }
    s.block(TURQUOISE, [x, f + 2.8, 15., 4.], 4.2, 4.7);
    for q in [-7., 7.] {
        s.block(TURQUOISE, [x + q, f + 4.4, 0.3, 0.3], 0.6, 4.3);
    }
    for side in [-1., 1.] {
        for i in 0..3 {
            let q = x + side * (8.8 + 3.2 * i as f32);
            for y in [1.8, 6.4] {
                pane(
                    s,
                    TURQUOISE,
                    Vec3::new(q, y - 0.15, f + 1.03),
                    out,
                    [1.8, 2.5],
                );
                pane(
                    s,
                    if wreck && (i + y as usize).is_multiple_of(2) {
                        DARK
                    } else {
                        PANE
                    },
                    Vec3::new(q, y, f + 1.09),
                    out,
                    [1.4, 2.1],
                );
            }
        }
    }
}

fn school(s: &mut Site, wreck: bool) {
    let [x, z] = [-45., -31.];
    let c = if wreck { tone(PINE, -30) } else { PINE };
    s.block(c, [x, z, 23., 21.], 0., 5.4);
    s.hipped(RUST, [x, z, 25., 23.], [5.3, 8.4]);
    for i in 0..6 {
        let q = x - 9.6 + 3.84 * i as f32;
        sash(
            s,
            TURQUOISE,
            Vec3::new(q, 1.7, z + 10.53),
            Vec2::Y,
            [1.5, 2.2],
        );
    }
    pane(
        s,
        OAK,
        Vec3::new(x + 0.1, 0.7, z + 10.6),
        Vec2::Y,
        [1.9, 3.],
    );
}

/// The square, with a bandstand, benches and the only trees for a very long way.
fn square(s: &mut Site, new: bool, wreck: bool) {
    s.block([188, 170, 142], [0., 18., 46., 44.], 0.6, 0.75);
    for i in 0..14 {
        let v = Vec2::from_angle(TAU * i as f32 / 14.);
        let p = Vec2::new(20. * v.x, 18. + 18. * v.y);
        if wreck {
            s.beam([128, 108, 84], point(p, 0.6), point(p + 0.8 * v, 4.2), 0.2);
            s.beam(
                [128, 108, 84],
                point(p + 0.4 * v, 2.6),
                point(p + 1.5 * v.perp(), 4.4),
                0.12,
            );
        } else {
            s.tree(p, 0.6, if new { 4.4 } else { 7. });
        }
    }
    let p = Vec2::new(0., 18.);
    let eight = |r: f32| -> Vec<Vec2> {
        (0..8)
            .map(|i| p + r * Vec2::from_angle(i as f32 * PI / 4.))
            .collect()
    };
    s.polygon(CREAM, &eight(4.4), 0.6, 1.9);
    for q in eight(4.) {
        s.block(TURQUOISE, [q.x, q.y, 0.26, 0.26], 1.8, 5.);
    }
    s.post(
        if new { TURQUOISE } else { RUST },
        p,
        &[(5., 4.9), (2.4, 6.2), (0., 7.)],
        8,
    );
    for i in 0..8 {
        let v = Vec2::from_angle((i as f32 + 0.5) * PI / 4.);
        let q = p + 11. * v;
        s.beam(
            PINE,
            point(q - 1.3 * v.perp(), 1.2),
            point(q + 1.3 * v.perp(), 1.2),
            0.22,
        );
        s.beam(
            PINE,
            point(q + 0.3 * v - 1.3 * v.perp(), 1.7),
            point(q + 0.3 * v + 1.3 * v.perp(), 1.7),
            0.12,
        );
    }
}

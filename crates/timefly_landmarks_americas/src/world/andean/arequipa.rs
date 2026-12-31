//! The cathedral of Arequipa: one whole side of the square, made of white stone out of a volcano, and
//! knocked over by another one's relations every so often. `+z` is the front.
use super::*;

const SILLAR: Colour = [240, 236, 226];
const SHADE: Colour = [214, 208, 196];

pub(super) fn cathedral(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(PAVING, [0., 30., 112., 12.], 0., 0.8);
    let quake = phase == "quake";
    if phase == "small" {
        // The first one that stood up for long, end on to the square.
        s.placed(Vec2::new(-20., 0.), 1.5 * PI, |s| {
            body(s, [SILLAR, SHADE], [-24., 24.], [0., 12.], 11.);
            for side in [-1., 1.] {
                Tower {
                    at: Vec2::new(-22., 11. * side),
                    half: 3.2,
                    foot: 13.,
                    wall: SILLAR,
                    trim: SHADE,
                    tiers: &[Tier(2.7, 5., 1)],
                    bells: true,
                    cap: (SILLAR, 3.),
                }
                .build(s);
            }
            s.light(
                OAK,
                Vec3::new(-24.7, 0.6, 0.),
                Vec2::NEG_X,
                [3.4, 6.],
                false,
            );
        });
        folk(s, &[(0., 28.), (2., 29.), (-14., 30.), (30., 32.)], 0.8);
        return;
    }
    s.block(SILLAR, [0., -4., 108., 44.], 0., 14.);
    s.block(SHADE, [0., -4., 109., 45.], 13.4, 14.4);
    s.block(SILLAR, [0., -8., 100., 15.], 14., 19.);
    for i in 0..9 {
        s.dome_on(SHADE, [-44. + 11. * i as f32, -8.], 19., 5., 1.8);
    }
    face_of(s, quake);
    for side in [-1., 1.] {
        let p = Vec2::new(24. * side, 17.6);
        if quake {
            s.block(SILLAR, [p.x, p.y, 8., 8.], 0., 17.);
            s.broken(SILLAR, [p.x, p.y, 8., 8.], 17., 1.6);
            rubble(s, SILLAR, Vec2::new(p.x + 2., 29.), 7., 0.6);
        } else {
            tower(s, p, phase == "low");
        }
        // The arches at the ends, over the side streets.
        let q = 51. * side;
        if !quake {
            s.arch_bay(SILLAR, [q, 21., 8., 3.], 7., 4., 15.);
            s.taper(SILLAR, [q, 21., 11., 3.], 15., 19., [3., 2.]);
        } else {
            s.broken(SILLAR, [q, 21., 11., 3.], 0., 5.);
        }
    }
    if quake {
        rubble(s, SILLAR, Vec2::new(0., 29.), 9., 0.6);
        rubble(s, SILLAR, Vec2::new(-44., 28.), 6., 0.6);
    }
    let y = 0.8;
    folk(
        s,
        &[
            (-6., 34.),
            (-7., 35.),
            (12., 34.),
            (34., 33.),
            (-30., 34.),
            (-46., 33.),
            (5., 33.),
        ],
        y,
    );
}

/// Seventy columns. I counted them twice and got two answers.
fn face_of(s: &mut Site, quake: bool) {
    let z = 18.;
    let n = 23;
    for i in 0..n {
        let x = -46. + 92. * i as f32 / (n - 1) as f32;
        if x.abs() > 19. && x.abs() < 29. {
            continue;
        }
        s.post(
            SILLAR,
            Vec2::new(x, z + 0.7),
            &[(0.9, 0.6), (0.7, 1.6), (0.6, 11.6), (1., 13.2)],
            8,
        );
        if i + 1 < n && i % 2 == 0 {
            let m = x + 2.1;
            let door = i % 6 == 4 || i == 11;
            s.light(
                SHADE,
                Vec3::new(m, if door { 0.6 } else { 5. }, z + 0.06),
                Vec2::Y,
                [2.4, if door { 7. } else { 4.4 }],
                false,
            );
            s.light(
                if door { OAK } else { PANE },
                Vec3::new(m, if door { 0.6 } else { 5.3 }, z + 0.12),
                Vec2::Y,
                [1.8, if door { 6.2 } else { 3.7 }],
                false,
            );
        }
    }
    s.block(SHADE, [0., z + 0.6, 98., 2.4], 13.2, 14.2);
    for i in 0..s.steps(40, 20, 0) {
        let x = -48. + 96. * i as f32 / (s.steps(40, 20, 1) - 1) as f32;
        if x.abs() > 9. {
            s.post(
                SILLAR,
                Vec2::new(x, z + 1.2),
                &[(0.3, 14.2), (0.16, 15.2), (0.34, 15.5)],
                5,
            );
        }
    }
    // The big middle door with a gable over it.
    s.block(SILLAR, [0., z - 1., 18., 4.6], 0., 15.);
    for x in [-7.6, -4.8, 4.8, 7.6] {
        s.post(
            SILLAR,
            Vec2::new(x, z + 2.1),
            &[(1., 0.6), (0.8, 1.6), (0.7, 12.4), (1.1, 14.)],
            10,
        );
    }
    s.block(SHADE, [0., z + 0.6, 19., 5.], 14., 15.2);
    s.light(
        SHADE,
        Vec3::new(0., 0.8, z + 1.36),
        Vec2::Y,
        [6., 10.6],
        false,
    );
    s.light(
        OAK,
        Vec3::new(0., 0.8, z + 1.44),
        Vec2::Y,
        [4.6, 9.4],
        false,
    );
    if !quake {
        s.taper(SILLAR, [0., z, 18., 4.], 15.1, 20., [1., 3.]);
        cross(s, Vec2::new(0., z), 20., 2.4);
    }
}

fn tower(s: &mut Site, p: Vec2, low: bool) {
    s.block(SILLAR, [p.x, p.y, 8., 8.], 0., 17.);
    cornice(s, SHADE, [p.x, p.y, 8., 8.], 17.);
    let up: &[(f32, f32, f32)] = if low {
        &[(3.4, 17.6, 25.)]
    } else {
        &[(3.4, 17.6, 26.), (2.8, 26.6, 33.6)]
    };
    let mut top = 17.6;
    let mut last = 3.4;
    for &(h, a, b) in up {
        s.block(SILLAR, [p.x, p.y, 2. * h, 2. * h], a - 0.1, b);
        cornice(s, SHADE, [p.x, p.y, 2. * h, 2. * h], b);
        for v in SIDES {
            s.light(
                DARK,
                point(p + (h + 0.03) * v, a + 1.),
                v,
                [0.9 * h, b - a - 2.],
                false,
            );
            for t in [-0.8, 0.8] {
                s.post(
                    SHADE,
                    p + (h + 0.2) * v + t * h * v.perp(),
                    &[(0.36, a), (0.3, b - 0.6), (0.5, b)],
                    6,
                );
            }
        }
        if a > 20. {
            s.medal(LIME, Vec3::new(p.x, a - 2., p.y + 3.5), Vec2::Y, 1.2);
        }
        top = b + 0.6;
        last = h;
    }
    s.post(
        SILLAR,
        p,
        &[
            (0.9 * last, top),
            (0.7 * last, top + 1.6),
            (0.24 * last, top + 6.),
            (0., top + 8.6),
        ],
        8,
    );
    cross(s, p, top + 8., 1.8);
}

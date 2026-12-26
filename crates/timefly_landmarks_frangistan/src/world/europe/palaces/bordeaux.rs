//! Place de la Bourse in Bordeaux, open to the river (`+z`), with the sheet of water across the quay
//! that shows it upside down.
use super::*;

const WALLS: Walls = Walls {
    wall: [226, 208, 170],
    trim: [208, 188, 150],
    roof: [104, 110, 120],
    pane: [62, 68, 78],
};
const SETTS: Colour = [168, 160, 146];
/// The front of the two great houses toward the river.
const FRONT: f32 = -2.;

pub(super) fn square(s: &mut Site) {
    s.block(SETTS, [0., 0., 246., 196.], 0., LOW);
    let house = Range {
        walls: WALLS,
        plan: [0.; 4],
        foot: 0.,
        eaves: 17.,
        ridge: 27.,
        top: Top::Mansard,
        rows: &[[1., 4.8], [7.2, 4.6], [13., 2.4]],
        wide: 1.7,
        bay: 4.,
        arched: true,
        dormers: true,
        chimneys: 5,
    };
    for side in [-1., 1.] {
        // Along the river, down the side of the square, and across its cut corner.
        Range {
            plan: [side * 90., FRONT - 8., 62., 16.],
            ..house
        }
        .build(s);
        Range {
            plan: [side * 66., FRONT - 34., 15., 40.],
            ..house
        }
        .build(s);
        Range {
            plan: [side * 113., FRONT - 34., 15., 40.],
            ..house
        }
        .build(s);
        s.placed(Vec2::new(side * 44., FRONT - 68.), side * 0.62, |s| {
            Range {
                plan: [0., 0., 44., 14.],
                ..house
            }
            .build(s);
        });
        for x in [66., 113.] {
            gable(s, Vec2::new(side * x, FRONT + 0.5), 14.);
        }
    }
    // The small house by itself at the back, with a clock.
    Range {
        plan: [0., FRONT - 76., 21., 17.],
        eaves: 18.,
        ridge: 29.,
        chimneys: 2,
        ..house
    }
    .build(s);
    gable(s, Vec2::new(0., FRONT - 67.), 11.);
    s.post(
        WALLS.roof,
        Vec2::new(0., FRONT - 76.),
        &[(2.6, 28.), (2.6, 30.), (0., 34.)],
        8,
    );
    middle(s);
    if s.phase == Some("mirror") {
        mirror(s);
    } else {
        quay(s);
    }
}

/// Four tall columns and a carved gable on a front that looks at the river.
fn gable(s: &mut Site, p: Vec2, wide: f32) {
    s.block(WALLS.wall, [p.x, p.y, wide, 1.4], 0., 17.6);
    for i in 0..4 {
        let u = p.x + (i as f32 - 1.5) * wide / 3.5;
        s.block(WALLS.trim, [u, p.y + 0.9, 1.1, 0.9], 6.4, 17.);
        if i < 3 {
            let u = u + 0.5 * wide / 3.5;
            s.light(
                WALLS.pane,
                Vec3::new(u, 7.2, p.y + 0.72),
                Vec2::Y,
                [1.8, 5.2],
                false,
            );
            s.light(
                DARK,
                Vec3::new(u, 1., p.y + 0.72),
                Vec2::Y,
                [2., 4.6],
                false,
            );
        }
    }
    let line = [
        Vec2::new(-0.54 * wide, 0.),
        Vec2::new(0.54 * wide, 0.),
        Vec2::new(0., 0.3 * wide),
    ];
    s.pierced(WALLS.trim, Vec3::new(p.x, 17.6, p.y), Vec2::X, &line, 2.6);
    s.m.collide(Vec3::new(p.x, 18.6, p.y), Vec3::new(0.7 * wide, 2., 2.6));
}

/// What stands in the middle: a king on a horse, nothing, a column, or three women over a fountain.
fn middle(s: &mut Site) {
    let p = Vec2::new(0., FRONT - 22.);
    let stone = [222, 214, 198];
    match s.phase {
        Some("king") => {
            s.block(stone, [p.x, p.y, 7., 10.], LOW - 0.1, LOW + 1.);
            s.block(stone, [p.x, p.y, 3.4, 6.], LOW + 1., 6.6);
            horse(s, Vec3::new(p.x, 6.6, p.y));
        }
        Some("bare") => s.tree(p, LOW, 6.),
        Some("column") => {
            s.basin(stone, p, [5., LOW - 0.1, 0.9]);
            s.post(
                stone,
                p,
                &[
                    (1.3, LOW),
                    (1.3, 3.),
                    (0.85, 3.2),
                    (0.72, 13.),
                    (1.2, 13.6),
                    (1.2, 14.4),
                    (0.7, 14.5),
                    (0., 16.),
                ],
                s.steps(14, 10, 6),
            );
        }
        _ => {
            s.basin(stone, p, [7.4, LOW - 0.1, 0.9]);
            s.post(
                stone,
                p,
                &[
                    (2., LOW),
                    (1.4, 3.2),
                    (3., 4.),
                    (3., 4.4),
                    (1., 4.6),
                    (0.9, 6.),
                ],
                s.steps(14, 10, 6),
            );
            for i in 0..3 {
                let q = p + radial(i, 3) * 0.7;
                let y = 6.;
                s.post(
                    BRONZE,
                    q,
                    &[
                        (0.6, y),
                        (0.42, y + 1.4),
                        (0.5, y + 2.2),
                        (0.16, y + 2.6),
                        (0.26, y + 2.9),
                        (0., y + 3.3),
                    ],
                    7,
                );
            }
            for i in 0..s.steps(6, 6, 0) {
                let v = radial(i, 6);
                s.beam(
                    [206, 224, 228],
                    point(p + v * 2.8, 4.3),
                    point(p + v * 5., 1.4),
                    0.09,
                );
            }
        }
    }
}

/// A rider of bronze, their foot at `at`, looking at the river.
fn horse(s: &mut Site, at: Vec3) {
    let c = [86, 92, 78];
    let m = |x: f32, y: f32, z: f32| at + Vec3::new(x, y, z);
    for (x, z) in [(-0.5, -1.3), (0.5, -1.3), (-0.5, 1.3), (0.5, 1.6)] {
        s.beam(c, m(x, 0., z), m(x, 1.9, z * 0.8), 0.17);
    }
    s.block(c, [at.x, at.z, 1.3, 3.4], at.y + 1.7, at.y + 3.);
    s.beam(c, m(0., 2.7, 1.4), m(0., 4.2, 2.3), 0.42);
    s.beam(c, m(0., 4.2, 2.1), m(0., 3.7, 3.1), 0.26);
    s.post(
        c,
        Vec2::new(at.x, at.z),
        &[
            (0.5, at.y + 3.),
            (0.46, at.y + 4.2),
            (0.16, at.y + 4.5),
            (0.27, at.y + 4.8),
            (0., at.y + 5.2),
        ],
        7,
    );
}

/// 130 m of water no deeper than a finger, on black stone.
fn mirror(s: &mut Site) {
    s.block([92, 92, 94], [0., 66., 134., 46.], LOW - 0.1, LOW + 0.08);
    s.with_finish(Finish::Glass, |s| {
        s.block([120, 146, 160], [0., 66., 130., 42.], LOW, LOW + 0.13)
    });
    for side in [-1., 1.] {
        for i in 0..s.steps(9, 9, 5) {
            let x = side * (70. + 5.6 * i as f32);
            for z in [50., 66., 82.] {
                s.tree(Vec2::new(x, z), LOW, 7.);
            }
        }
        s.block(TURF, [side * 94., 66., 50., 44.], LOW - 0.1, LOW + 0.05);
    }
    lamps(s);
}

/// The quay as it worked: casks waiting for a ship.
fn quay(s: &mut Site) {
    let wood = [146, 108, 72];
    for i in 0..s.steps(40, 24, 8) {
        let (row, k) = (i % 4, i / 4);
        let p = Vec2::new(
            -52. + 11. * k as f32 + 1.8 * row as f32,
            70. + 5. * ((i * 7) % 3) as f32,
        );
        s.post(
            wood,
            p,
            &[(0.5, LOW), (0.68, LOW + 0.6), (0.5, LOW + 1.2)],
            8,
        );
    }
    for x in [-96., 0., 92.] {
        s.block([172, 142, 104], [x, 84., 12., 6.], LOW, 4.);
        s.ridged([150, 96, 72], [x, 84., 13., 7.], 4., 2.2);
    }
    lamps(s);
}

fn lamps(s: &mut Site) {
    for i in 0..if s.near() { 12 } else { 0 } {
        let x = -110. + 20. * i as f32;
        s.post(
            [58, 66, 64],
            Vec2::new(x, 38.),
            &[(0.16, LOW), (0.1, 4.8), (0.34, 5.), (0.3, 5.7), (0., 6.1)],
            6,
        );
    }
}

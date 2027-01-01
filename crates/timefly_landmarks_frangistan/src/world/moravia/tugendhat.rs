//! The villa that Mies van der Rohe built for Greta and Fritz Tugendhat at Brno, 1929 to 1930. `+x` runs
//! along the glass front, `+z` looks down the garden. The zero is the garden's level.
use super::*;

const WALL: Colour = [246, 246, 242];
const STEEL: Colour = [120, 124, 128];
const STEP: Colour = [214, 206, 190];
const HALL: f32 = 3.6;
const ROOMS: f32 = 7.4;
const TOP: f32 = 10.6;

pub(super) fn villa(s: &mut Site) {
    bank(s);
    s.with_finish(Finish::Whitewash, |s| {
        s.block(WALL, [0., 0., 24., 16.], 0., HALL);
        s.block(WALL, [0., -5., 24., 7.], HALL, ROOMS);
        s.block(WALL, [0., 0.4, 25., 17.6], ROOMS - 0.5, ROOMS);
        s.block(WALL, [0., 8.8, 25., 0.24], ROOMS, ROOMS + 0.5);
        // Two blocks of bedrooms and the driver's flat, with a view of the city between them.
        for [x, z, l, w] in [
            [-3.4, -5., 13., 9.],
            [6., -2., 6., 10.],
            [-14., -7.6, 6., 10.],
        ] {
            s.block(WALL, [x, z, l, w], ROOMS, TOP);
            s.block(WALL, [x, z, l + 0.3, w + 0.3], TOP, TOP + 0.3);
        }
        s.block(WALL, [-7., -8., 14., 9.], TOP, TOP + 0.34);
        s.block(WALL, [2.4, -4.4, 1.6, 2.4], TOP, TOP + 2.);
    });
    glass(s);
    stairs(s);
    terrace(s);
    for (x, z, h, k) in [
        (-17., 22., 13., 1),
        (18., 26., 11., 0),
        (24., 8., 9., 1),
        (-24., 10., 10., 0),
    ] {
        tree(s, Vec2::new(x, z), h, k);
    }
}

/// The house stands on a slope: the street is two floors above the garden.
fn bank(s: &mut Site) {
    const GRASS: Colour = [124, 158, 88];
    s.block(FLAGS, [0., -15., 44., 8.], 0., ROOMS);
    for side in [-1., 1.] {
        s.taper(
            GRASS,
            [side * 17., -5., 10., 26.],
            0.,
            ROOMS - 0.6,
            [8., 9.],
        );
    }
    s.block(GRASS, [0., 26., 52., 24.], 0., LOW);
    s.block(STEP, [0., 9.8, 26., 3.6], 0., LOW + 0.1);
    let rail = [Vec2::new(-21., -11.2), Vec2::new(-17., -11.2)];
    s.strip(WALL, rail, [ROOMS, ROOMS + 1.], 0.2);
}

/// One wall of glass, from floor to ceiling. Two of the panes sink into the floor like a car's windows.
fn glass(s: &mut Site) {
    s.with_finish(Finish::Glass, |s| {
        s.block([58, 74, 84], [0., 3.4, 23., 9.4], HALL + 0.3, ROOMS - 0.5);
        s.block([70, 92, 84], [11.4, 1., 1.6, 12.], HALL + 0.3, ROOMS - 0.5);
    });
    for u in bays(23., 5) {
        for k in [-2.3, 2.3] {
            s.block(STEEL, [u + k, 8.16, 0.1, 0.14], HALL, ROOMS - 0.4);
        }
    }
    s.block(WALL, [0., 4., 24.4, 9.4], HALL - 0.1, HALL + 0.32);
    // Posts shaped like a cross, all chrome.
    for x in [-9.8, -4.9, 0., 4.9, 9.8] {
        s.block([206, 208, 210], [x, 8.6, 0.26, 0.26], HALL, ROOMS - 0.4);
    }
    // The wall of onyx, and the round one of ebony where they had dinner, can be seen from the garden.
    s.square_pane(
        [206, 146, 78],
        Vec3::new(1.6, HALL + 0.5, 8.2),
        Vec2::Y,
        [4., 2.5],
    );
    for (x, w) in [(-7.8, 2.4), (-2., 2.4), (6., 2.8)] {
        s.square_pane(
            PANE,
            Vec3::new(x, ROOMS + 0.5, if x > 0. { 3.04 } else { -0.46 }),
            Vec2::Y,
            [w, 2.3],
        );
    }
    for u in bays(20., 6) {
        s.square_pane(PANE, Vec3::new(u, 1.7, 8.04), Vec2::Y, [1.6, 1.1]);
    }
    // Milky glass bent round the stairs by the front door.
    let line: Vec<Vec2> = (0..=6)
        .map(|i| Vec2::new(4.6, -8.) + Vec2::from_angle(-PI * i as f32 / 6.) * 2.6)
        .collect();
    s.polygon([222, 230, 226], &line, ROOMS, TOP - 0.1);
}

fn stairs(s: &mut Site) {
    // Down from the terrace to the grass, in two flights.
    let a = Vec3::new(-10., LOW, 11.6);
    let b = Vec3::new(-17., HALL, 11.6);
    s.climb(STEP, a, b, 3., 0.);
    s.block(STEP, [-17.4, 7., 5., 12.], 0., HALL);
    s.strip(
        WALL,
        [Vec2::new(-19.8, 1.), Vec2::new(-19.8, 13.)],
        [0., HALL + 0.9],
        0.2,
    );
}

fn terrace(s: &mut Site) {
    // A round bench under a frame for roses, for the children's sandpit and the sun.
    s.with_finish(Finish::PaintedSteel, |s| {
        for x in [-9., -5., -1., 3.] {
            s.beam(
                STEEL,
                Vec3::new(x, ROOMS, 6.6),
                Vec3::new(x, ROOMS + 2.6, 6.6),
                0.06,
            );
            s.beam(
                STEEL,
                Vec3::new(x, ROOMS + 2.6, 6.6),
                Vec3::new(x, ROOMS + 2.6, 1.6),
                0.05,
            );
        }
        s.beam(
            STEEL,
            Vec3::new(-9., ROOMS + 2.6, 6.6),
            Vec3::new(3., ROOMS + 2.6, 6.6),
            0.05,
        );
        s.beam(
            STEEL,
            Vec3::new(-12., ROOMS + 0.9, 8.8),
            Vec3::new(12., ROOMS + 0.9, 8.8),
            0.05,
        );
    });
    s.block([108, 146, 78], [-3., 1.8, 12., 0.8], ROOMS, ROOMS + 0.6);
}

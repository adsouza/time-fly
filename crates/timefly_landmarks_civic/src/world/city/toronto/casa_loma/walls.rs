//! The castle's wings, porches and bays from outside. Close by, the wings with rooms in them are
//! left for the rooms to build.
use super::*;

/// The west wing, the middle of the east wing over the dining room, the wing to the north-east and
/// the range between them, each as `[x0, x1, z0, z1]`.
const WEST_WING: [f32; 4] = [-31.7, -19.1, -5., 24.2];
const SOUTH_EAST: [f32; 4] = [3.2, 19., -0.3, 18.7];
const NORTH_EAST: [f32; 4] = [3.4, 18.2, -22.1, -3.];
const CROSS: [f32; 4] = [3.4, 18.9, -5.3, 6.3];
/// The flat-roofed block over the forecourt.
const NORTH_BLOCK: [f32; 4] = [-23.6, -7., -7.6, 0.7];
const NORTH_TOP: f32 = 14.5;
/// Where the terrace's open arcades end below the floors they carry.
const ARCADE: f32 = 5.;

pub(super) fn draw(s: &mut Site) {
    if !s.near() {
        far(s);
    }
    range(s);
    west_wing(s);
    east_wing(s);
    north_east(s);
    north_block(s);
    porch(s);
    loggia(s);
    bays(s);
    chimneys(s);
    if s.near() {
        lights(s);
    }
}

/// The wings whose ground floor is hollow close by.
fn far(s: &mut Site) {
    for (at, top) in [
        ([-19.1, 3.6, RANGE_Z[0], RANGE_Z[1]], EAVES),
        ([-31.7, -19.1, 3.6, 15.], EAVES),
        ([3.2, 19., 2.8, 18.7], 5.5),
        ([-12.4, -5.3, -11.7, RANGE_Z[0]], 5.2),
    ] {
        mass(s, SANDSTONE, at, [0., top]);
    }
}

/// A tiled roof over `[x0, x1, z0, z1]` whose ridge runs along `x` or `z`.
fn roof(s: &mut Site, at: [f32; 4], along_x: bool, [eaves, ridge]: [f32; 2]) {
    let [x, z, w, d] = rect(at);
    let cap = if along_x { [w, 0.3] } else { [0.3, d] };
    s.taper(TILES, [x, z, w, d], eaves, ridge, cap);
}

/// The roof of the main range but for the great hall's own, and its battlements.
fn range(s: &mut Site) {
    let [z0, z1] = RANGE_Z;
    let y = [EAVES, RIDGE];
    if s.near() {
        roof(s, [-25.4, HALL_X[0], z0, z1], true, y);
        roof(s, [HALL_X[1], 4.9, z0, z1], true, y);
        // Over the corridor.
        mass(s, SANDSTONE, [-5.3, 3.4, 2.8, 7.], [5.45, EAVES]);
    } else {
        roof(s, [-25.4, 4.9, z0, z1], true, y);
    }
    for [a, b] in [[-19.1, -16.4], [-10.8, -5.1], [0.4, 3.2]] {
        crenel(s, [a, z1 - 0.2], [b, z1 - 0.2], EAVES);
    }
}

fn west_wing(s: &mut Site) {
    let [x0, x1, z0, z1] = WEST_WING;
    mass(s, SANDSTONE, [x0, x1, z0, 3.6], [0., EAVES]);
    mass(s, SANDSTONE, [x0, x1, 15., z1], [ARCADE, EAVES]);
    mass(s, PAVING, [x0, x1, 15., z1], [-1., TERRACE]);
    if s.near() {
        let y = [TERRACE, 4.3, ARCADE];
        let front = south(s, z1);
        for x in [-29.6, -25.4, -21.2] {
            arch(s, SANDSTONE, front, [x, 3.2, 4.2], y, 0.8);
        }
        for side in [west(s, x0), east(s, x1)] {
            for z in [17.1, 21.3] {
                arch(s, SANDSTONE, side, [z, 3.2, 4.2], y, 0.8);
            }
        }
    } else {
        mass(s, SANDSTONE, [x0, x1, 15., z1], [0., ARCADE]);
    }
    roof(s, WEST_WING, false, [EAVES, 18.5]);
    let front = south(s, z1);
    stepped(s, front, [x0, x1], [EAVES, 18.4]);
    let back = north(s, z0);
    stepped(s, back, [x0, x1], [EAVES, 18.4]);
    crenel(s, [x1 - 0.2, 15.4], [x1 - 0.2, z1], EAVES);
    crenel(s, [x0 + 0.2, 14.8], [x0 + 0.2, z1], EAVES);
    // The low block, the walled terrace and the billiard room to the west.
    mass(s, SANDSTONE, [-33.8, x0, z0, 3.1], [0., 14.]);
    crenel_round(s, [-33.6, x0, z0 + 0.2, 2.9], 14.);
    mass(s, SANDSTONE, [-37.3, x0, -4.3, 7.3], [0., 5.]);
    crenel_round(s, [-37.1, x0, -4.1, 7.1], 5.);
    let billiards = [-34.6, -22.8, -15.5, -4.8];
    mass(s, SANDSTONE, billiards, [0., 6.]);
    s.turn(SANDSTONE, [-34., -10.2], &[(2.6, 0.), (2.6, 6.8)]);
    crenel_round(s, [-34.4, -23., -15.3, -5.], 6.);
    flat_top(s, billiards, 6.);
}

/// The wing over the dining room, with its stepped gable over the city, and the range across it.
fn east_wing(s: &mut Site) {
    let [x0, x1, z0, z1] = SOUTH_EAST;
    let eaves = 17.;
    mass(s, SANDSTONE, SOUTH_EAST, [5.5, eaves]);
    // The serving room.
    mass(s, SANDSTONE, [3.4, 18.9, CROSS[2], 2.8], [0., 5.5]);
    mass(s, SANDSTONE, CROSS, [5.5, 14.6]);
    roof(s, SOUTH_EAST, false, [eaves, 24.]);
    let cross = [CROSS[0], CROSS[1], CROSS[2], 6.3];
    roof(s, cross, false, [14.6, 21.]);
    let front = south(s, z1);
    stepped(s, front, [x0, x1], [eaves, 23.9]);
    let back = north(s, z0);
    stepped(s, back, [x0, x1], [eaves, 23.9]);
    crenel(s, [x1 - 0.2, z0], [x1 - 0.2, 14.4], eaves);
    crenel(s, [x0 + 0.2, z0], [x0 + 0.2, 15.6], eaves);
    // The arcade below the balcony.
    let balcony = [3., 18.4, z1, 24.4];
    mass(s, SANDSTONE, balcony, [4.9, 5.5]);
    crenel(s, [3.2, z1], [3.2, 24.2], 5.5);
    crenel(s, [3.2, 24.2], [16.6, 24.2], 5.5);
    s.turn(CAST, [3.6, 23.8], &[(0.4, 3.6), (1.7, 5.2), (1.7, 6.7)]);
    if !s.near() {
        mass(s, SANDSTONE, balcony, [0., 4.9]);
        return;
    }
    let y = [TERRACE, 4.2, 4.9];
    let front = south(s, 24.4);
    for x in [5.1, 9.2, 13.3] {
        arch(s, SANDSTONE, front, [x, 3., 4.1], y, 0.8);
    }
    mass(s, SANDSTONE, [15.35, 18.4, 23.2, 24.4], [0., 4.9]);
    let end = west(s, 3.);
    arch(s, SANDSTONE, end, [21.3, 3.2, 4.6], y, 0.8);
}

fn north_east(s: &mut Site) {
    let [x0, x1, z0, _] = NORTH_EAST;
    mass(s, SANDSTONE, NORTH_EAST, [0., 11.4]);
    roof(s, NORTH_EAST, false, [11.4, RIDGE]);
    let end = north(s, z0);
    stepped(s, end, [x0, x1], [11.4, 17.9]);
    crenel(s, [x0 + 0.2, z0], [x0 + 0.2, -7.6], 11.4);
    crenel(s, [x1 - 0.2, z0], [x1 - 0.2, -5.], 11.4);
    // Its bays, and the porch of the side door.
    for at in [
        [2.5, 3.5, -19.9, -16.6],
        [2.5, 3.5, -11.6, -8.4],
        [x1, 20.9, -21.4, -12.7],
    ] {
        mass(s, SANDSTONE, at, [0., 6.4]);
        mass(s, CAST, at, [6.4, 11.4]);
        crenel_round(s, at, 11.4);
    }
    let side_door = [3.6, 9., -25., z0];
    mass(s, PAVING, side_door, [-1., FLOOR]);
    mass(s, SANDSTONE, side_door, [4.3, 4.8]);
    crenel(s, [3.6, -24.8], [9., -24.8], 4.8);
    crenel(s, [3.8, -24.8], [3.8, z0], 4.8);
    crenel(s, [8.8, -24.8], [8.8, z0], 4.8);
    if s.near() {
        let y = [FLOOR, 3.9, 4.3];
        let front = north(s, -25.);
        for x in [4.95, 7.65] {
            arch(s, SANDSTONE, front, [x, 2.1, 2.7], y, 0.5);
        }
        for side in [west(s, 3.6), east(s, 9.)] {
            arch(s, SANDSTONE, side, [-23.4, 1.9, 2.2], y, 0.5);
        }
    } else {
        mass(s, SANDSTONE, side_door, [0., 4.3]);
    }
}

fn north_block(s: &mut Site) {
    let [x0, x1, z0, z1] = NORTH_BLOCK;
    let wall = RANGE_Z[0];
    mass(s, SANDSTONE, [x0, -12.4, z0, wall], [0., NORTH_TOP]);
    mass(s, SANDSTONE, [-12.4, x1, -5.1, wall], [5.2, NORTH_TOP]);
    // On over the great hall's roof.
    mass(s, SANDSTONE, [x0, -19.1, wall, z1], [EAVES - 1., NORTH_TOP]);
    mass(
        s,
        LEAD,
        [-19.1, x1, wall, z1],
        [NORTH_TOP - 0.25, NORTH_TOP],
    );
    let end = [
        v(x1, EAVES, wall),
        v(x1, NORTH_TOP, z1),
        v(x1, NORTH_TOP, wall),
    ];
    face(s.m.part(SANDSTONE), &end, Vec3::X);
    // Its bay, on a corbel over the basement's windows.
    let bay = [
        v2(-20.9, z0),
        v2(-19.4, z0 - 1.5),
        v2(-15.3, z0 - 1.5),
        v2(-13.8, z0),
    ];
    s.polygon(SANDSTONE, &bay, 1.6, 3.2);
    s.polygon(CAST, &bay, 3.2, NORTH_TOP - 0.6);
    let b = bay.map(|p| [p.x, p.y]);
    crenel(s, [x0, z0 + 0.2], b[0], NORTH_TOP);
    for w in b.windows(2) {
        crenel(s, w[0], w[1], NORTH_TOP - 0.6);
    }
    crenel(s, b[3], [-12.4, z0 + 0.2], NORTH_TOP);
    crenel(s, [x0 + 0.2, z0], [x0 + 0.2, z1], NORTH_TOP);
    crenel(s, [x1 - 0.2, -5.1], [x1 - 0.2, z1], NORTH_TOP);
    crest(s, [-17.35, z0 - 1.5], NORTH_TOP + 0.4, 1.8);
}

/// The carriage porch before the square tower.
fn porch(s: &mut Site) {
    let at = [-12.3, -5.5, -17.9, -11.7];
    let [x0, x1, z0, z1] = at;
    let mid = (x0 + x1) / 2.;
    mass(s, SANDSTONE, at, [4.7, 5.5]);
    crenel_round(s, [x0 + 0.2, x1 - 0.2, z0 + 0.2, z1], 5.5);
    crest(s, [mid, z0 + 0.2], 6., 1.9);
    for x in [x0 + 0.2, x1 - 0.2] {
        let line = [(0.75, 0.), (0.75, 6.2), (0.55, 6.5), (0., 7.4)];
        s.roundel(CAST, [x, z0 + 0.2], &line);
    }
    if !s.near() {
        mass(s, SANDSTONE, at, [0., 4.7]);
        return;
    }
    let y = [GROUND, 4.2, 4.7];
    let front = north(s, z0);
    arch(s, SANDSTONE, front, [mid, 4., 6.8], y, 1.);
    for side in [west(s, x0), east(s, x1)] {
        arch(s, SANDSTONE, side, [-14.4, 3.6, 5.], y, 1.);
    }
    // The steps up to the doors.
    for k in 0..3 {
        let up = GROUND + (FLOOR - GROUND) * (k + 1) as f32 / 3.;
        mass(
            s,
            PAVING,
            [-10.9, -6.9, z1 - 0.9 + 0.3 * k as f32, z1],
            [0., up],
        );
    }
}

/// The two open galleries between the square tower and the north-east wing.
fn loggia(s: &mut Site) {
    let at = [-5.3, 3.4, -7.5, RANGE_Z[0]];
    let decks: [[f32; 2]; 3] = [[-1., FLOOR], [4.8, 5.4], [10.2, 10.9]];
    for y in decks {
        mass(s, SANDSTONE, at, y);
    }
    crenel(s, [at[0], -7.3], [at[1], -7.3], 10.9);
    if !s.near() {
        mass(s, SANDSTONE, at, [FLOOR, 10.2]);
        return;
    }
    let front = north(s, at[2]);
    for y in [[FLOOR, 4.2, 4.8], [5.4, 9.4, 10.2]] {
        for x in [-3.85, -0.95, 1.95] {
            arch(s, SANDSTONE, front, [x, 2.2, 2.9], y, 0.5);
            front.rib(
                s,
                CAST,
                [x - 1.1, x + 1.1],
                [y[0] + 0.75, y[0] + 0.95],
                0.02,
            );
        }
        if s.full() {
            for k in 0..24 {
                let x = at[0] + 0.35 * (k as f32 + 1.);
                let foot = v(x, y[0], at[2] + 0.12);
                wire(s.m.part(CAST), foot, foot + Vec3::Y * 0.8, 0.07);
            }
        }
    }
}

/// The two tall bays over the terrace, of the great hall and the library.
fn bays(s: &mut Site) {
    for (k, [a, b]) in [[-16.4, -10.8], [-5.1, 0.4]].into_iter().enumerate() {
        let z = RANGE_Z[1];
        let ring = bay_ring([a, b], z, 3.3);
        // Close by, each is built with its room.
        let foot = match (s.near(), k) {
            (false, _) => 0.,
            (true, 0) => 10.,
            _ => CEILING,
        };
        s.polygon(CAST, &ring, foot, 11.);
        let p = ring.map(|p| [p.x, p.y]);
        for w in p.windows(2) {
            crenel(s, w[0], w[1], 11.);
        }
        crest(s, [(a + b) / 2., z + 3.2], 11.5, 1.9);
    }
}

/// A bay's outline from its left end round to its right, `deep` before the wall at `z`.
pub(super) fn bay_ring([a, b]: [f32; 2], z: f32, deep: f32) -> [Vec2; 4] {
    let cut = 1.35;
    [
        v2(a, z),
        v2(a + cut, z + deep),
        v2(b - cut, z + deep),
        v2(b, z),
    ]
}

fn chimneys(s: &mut Site) {
    for (at, y, flues) in [
        ([-30.2, 8.6], [21., 32.5], 2),
        ([-17.4, 7.2], [15., 22.5], 1),
        ([4.4, 8.4], [17., 27.5], 2),
        ([10.8, -21.2], [15.5, 24.5], 2),
        ([10.8, -10.6], [16., 23.], 1),
        ([1.4, 2.4], [13.5, 22.], 2),
    ] {
        chimney(s, at, y, flues);
    }
}

fn flat_top(s: &mut Site, [x0, x1, z0, z1]: [f32; 4], y: f32) {
    if s.near() {
        mass(
            s,
            LEAD,
            [x0 + 0.6, x1 - 0.6, z0 + 0.6, z1 - 0.6],
            [y - 0.1, y + 0.06],
        );
    }
}

/// The windows of the plain walls; the bays' and the towers' follow with them.
fn lights(s: &mut Site) {
    let low = [2.2, 4.6];
    let high = [7., 9.2];
    // North.
    let side = north(s, NORTH_EAST[2]);
    windows(s, side, &[11., 13.8, 16.6], 1.7, &[low], TWO);
    windows(
        s,
        side,
        &[5.4, 8.2, 11., 13.8, 16.6],
        1.7,
        &[[7.2, 9.4]],
        TWO,
    );
    windows(s, side, &[9.2, 12.4], 1., &[[12.4, 14.]], ONE);
    let side = north(s, NORTH_BLOCK[2] - 1.5);
    window(
        s,
        side,
        -17.35,
        3.6,
        [3.7, 7.9],
        Glazing {
            lights: [4, 3],
            ..FOUR
        },
    );
    window(s, side, -17.35, 3.6, [9.8, 12.2], FOUR);
    let side = north(s, NORTH_BLOCK[2]);
    windows(s, side, &[-22.3], 1.4, &[low, high, [11., 12.8]], TWO);
    let side = north(s, -15.5);
    windows(s, side, &[-32., -28.6, -25.2], 1.7, &[[2., 4.2]], TWO);
    let side = north(s, RANGE_Z[0]);
    windows(s, side, &[-3.85, 1.95], 1.5, &[[2., 4.], [6.2, 8.8]], TWO);
    // South.
    let side = south(s, WEST_WING[3]);
    windows(
        s,
        side,
        &[-28.4, -25.4, -22.6],
        1.7,
        &[[6.6, 9.], [11.8, 13.6]],
        TWO,
    );
    let side = south(s, SOUTH_EAST[3]);
    windows(
        s,
        side,
        &[8.6, 12.],
        1.8,
        &[[6.7, 9.2], [10.9, 13.1], [14.4, 16.2]],
        TWO,
    );
    windows(s, side, &[11.1], 1.2, &[[18.4, 20.4]], TWO);
    let side = south(s, RANGE_Z[1]);
    window(s, side, 1.9, 1.5, [2.2, 4.8], TWO);
    window(s, side, 1.9, 1.5, [6.6, 8.8], TWO);
    window(s, side, -17.7, 1.2, [6.6, 8.8], ONE);
    // Sir Henry's arms over the terrace door.
    side.rib(s, CAST, [-9.3, -7.9], [6.6, 8.8], 0.16);
    side.patch(s, GILT, [-8.95, -8.25], [7.1, 8.2], 0.2);
    // East.
    let side = east(s, 20.9);
    windows(s, side, &[-19.4, -17., -14.6], 1.7, &[low, [7.4, 9.8]], TWO);
    let side = east(s, NORTH_EAST[1]);
    windows(s, side, &[-10.4, -7.4], 1.7, &[low, high], TWO);
    let side = east(s, SOUTH_EAST[1]);
    windows(
        s,
        side,
        &[2., 6., 10.],
        1.8,
        &[[9., 11.2], [13.2, 15.4]],
        TWO,
    );
    // West.
    let side = west(s, WEST_WING[0]);
    windows(s, side, &[17.4, 21.], 1.7, &[[6.6, 9.]], TWO);
    let side = west(s, -33.8);
    windows(s, side, &[-2.8, 0.8], 1.5, &[[6.4, 8.6], [10., 12.2]], TWO);
    let side = west(s, 2.5);
    windows(s, side, &[-18.2, -10.], 1.8, &[low, [7.2, 9.6]], TWO);
    let side = west(s, NORTH_EAST[0]);
    windows(s, side, &[-14.1], 1.6, &[low, high], TWO);
    let side = east(s, WEST_WING[1]);
    windows(s, side, &[17.4, 20.2], 1.5, &[[6.6, 9.]], TWO);
    let side = west(s, SOUTH_EAST[0]);
    windows(
        s,
        side,
        &[10.6, 13.2],
        1.4,
        &[[11.8, 13.8], [14.6, 16.2]],
        TWO,
    );
    upper_bays(s);
}

/// The upper windows of the two bays over the terrace.
fn upper_bays(s: &mut Site) {
    let ring = bay_ring([-5.1, 0.4], RANGE_Z[1], 3.3).map(|p| [p.x, p.y]);
    for (k, w) in ring.windows(2).enumerate() {
        let side = slant(s, w[0], w[1]);
        let (wide, g) = if k == 1 { (2.3, FOUR) } else { (2.2, TWO) };
        window(s, side, 0., wide, [6.6, 9.6], g);
    }
}

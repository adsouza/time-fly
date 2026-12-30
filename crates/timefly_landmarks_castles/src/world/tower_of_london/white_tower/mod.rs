//! The White Tower: a square keep with an apse at its south-east corner, three square turrets
//! and a round one at the north-east.
//!
//! The fly comes up the timber stair to the door, a storey above the ground. Two halls lie side
//! by side there, and two more on the floor above, where the walls also hold St John's Chapel. A
//! stair in the western hall leads up through a wide opening in the boards. The rooms' sizes are
//! Roland Harris's survey, a little evened out. What stands in them changes: a king's hall, then
//! a store of arms and powder, then the show of the Line of Kings.
mod chapel;
mod rooms;
#[cfg(test)]
mod tests;

use super::*;
use crate::interiors::{deco_box, solid_box, wall};
use crate::world::ireland::Pierced;

const LIMEWASH: Colour = [206, 198, 178];
const BOARDS: Colour = [128, 98, 68];
const FLAGS: Colour = [150, 144, 128];
const BEAMS: Colour = [92, 70, 50];
const DAY: Colour = [218, 224, 226];
const DOOR: Colour = [104, 72, 46];

/// The keep's middle and its outer faces.
const MID: [f32; 2] = [1.4, 8.8];
const X: [f32; 2] = [MID[0] - 15.7, MID[0] + 15.7];
const Z: [f32; 2] = [MID[1] - 18.2, MID[1] + 18.2];
/// The entrance floor, the floor above it, and the ceilings over both.
const ENTRY: f32 = 5.6;
const BOARDED: f32 = 11.4;
const UPPER: f32 = 12.2;
const CEILING: f32 = 24.;
const LEADS: f32 = 25.6;
/// The halls: west and east of the spine wall, as `[x0, x1]`, and where each ends, as `[z0, z1]`.
const WEST: [f32; 2] = [-9.9, 1.3];
const EAST: [f32; 2] = [3.9, 12.7];
const WEST_Z: [f32; 2] = [-5., 22.6];
const EAST_Z: [f32; 2] = [-5., 13.7];
/// The chapel, inside its aisles' walls.
const CHAPEL_Z: [f32; 2] = [15.8, 24.8];
/// The middle of the chapel's round end, and of its outer wall.
const APSE: [f32; 2] = [16.8, 20.3];
/// The door in the south wall, and how high the doorway is.
const DOORWAY: [f32; 2] = [-7.9, -5.3];
const DOOR_TOP: f32 = ENTRY + 3.6;
/// The ways through the spine: between the halls, and on toward the chapel's axis.
const BETWEEN: [f32; 2] = [1.4, 4.6];
const AXIS: [f32; 2] = [18.9, 21.7];
/// The opening in the boards over the stair.
const WELL: [f32; 4] = [-3.4, WEST[1], 5.4, 13.6];
/// The rows of windows, by foot and head.
const ROWS: [[f32; 2]; 3] = [[7.4, 10.2], [13.2, 16.6], [19.4, 22.8]];
/// How deep the windows' recesses are cut into the walls from inside.
const RECESS: f32 = 1.5;

fn v3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// A solid box over `[x0, x1]` and `[z0, z1]`.
fn mass(s: &mut Site, c: Colour, x: [f32; 2], z: [f32; 2], y: [f32; 2]) {
    solid_box(&mut s.m, c, v3(x[0], y[0], z[0]), v3(x[1], y[1], z[1]));
}

pub(super) fn draw(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        s.taper(
            PALE_TRIM,
            [MID[0], MID[1], 33.4, 38.4],
            0.,
            3.4,
            [31.6, 36.6],
        );
        if s.near() {
            mass(s, PALE_TRIM, X, Z, [3.4, ENTRY]);
            walls(s);
            chapel::draw(s);
        } else {
            mass(s, PALE_TRIM, X, Z, [3.4, LEADS]);
            s.turn(PALE_TRIM, APSE, &[(6.4, 0.), (5.7, 3.4), (5.7, LEADS)]);
        }
        towers(s);
        s.battlements(PALE_TRIM, [MID[0], MID[1], 31.4, 36.4], LEADS, 1.5);
    });
    s.gabled(LEAD, [MID[0], MID[1], 29., 34.], [24.6, 27.6]);
    for [x, z] in TURRETS.into_iter().chain([STAIR]) {
        cupola(s, [x, z]);
    }
    if s.near() {
        faces(s);
        stair(s);
        s.m.hang_doors(
            DOOR,
            true,
            &[[DOORWAY[0], DOORWAY[1], DOOR_TOP]],
            [Z[1] - 0.6, -1.],
            ENTRY,
        );
        rooms::draw(s);
    }
}

/// The square turrets, and the round one that holds the stair.
const TURRETS: [[f32; 2]; 3] = [
    [X[0] + 2.4, Z[0] + 2.4],
    [X[0] + 2.4, Z[1] - 2.4],
    [X[1] - 2.4, Z[1] - 2.4],
];
const STAIR: [f32; 2] = [X[1] - 1.6, Z[0] + 1.6];

fn towers(s: &mut Site) {
    s.turn(PALE_TRIM, STAIR, &[(4.6, 0.), (4.2, 3.4), (4.2, 32.6)]);
    for (at, r, faces, rows) in [
        (APSE, 5.7, [-0.7, 0., 0.7], [6., 12.4, 18.8]),
        (STAIR, 4.2, [-1.6, -0.8, 0.], [9., 18., 28.]),
    ] {
        for angle in faces {
            let wall = Wall::round(at.into(), r, angle, s.lod);
            for y in rows {
                let light = Opening::new(0., 1.1, y, y + 2.6, Head::Round);
                s.window([VOID, RAG], wall, light);
            }
        }
        s.roundel(RAG, at, &[(r + 0.15, 25.), (r + 0.15, 25.5)]);
    }
    for (k, [x, z]) in TURRETS.into_iter().enumerate() {
        let turret = [x, z, 5.8, 5.8];
        if k == 2 && s.near() {
            // Only its outer edge comes down past the chapel's aisle.
            let edge = [CHAPEL_Z[1] + 0.1, z + 2.9];
            mass(s, PALE_TRIM, [x - 2.9, x + 2.9], edge, [3.4, chapel::TOP]);
            s.block(PALE_TRIM, turret, chapel::TOP, 31.8);
        } else if s.near() {
            // Its foot keeps to the walls, clear of the hall's corner.
            let (west, south) = ([x - 2.9, WEST[0] - RECESS], z > MID[1]);
            let gable = if south {
                [WEST_Z[1] + RECESS, z + 2.9]
            } else {
                [z - 2.9, WEST_Z[0] - RECESS]
            };
            let foot = [3.4, LEADS];
            mass(s, PALE_TRIM, west, [z - 2.9, z + 2.9], foot);
            mass(s, PALE_TRIM, [x - 2.9, x + 2.9], gable, foot);
            s.block(PALE_TRIM, turret, LEADS - 0.5, 31.8);
        } else {
            s.block(PALE_TRIM, turret, 3.4, 31.8);
        }
        s.course(RAG, turret, [25.4, 25.9], 0.15);
        s.battlements(PALE_TRIM, turret, 31.8, 0.9);
    }
}

/// The walls round the halls and between them, the floors and the roof's timbers.
fn walls(s: &mut Site) {
    let whole = [ENTRY, LEADS];
    let all_z = [WEST_Z[0], CHAPEL_Z[1]];
    // Outside: each wall solid behind its recesses.
    mass(s, PALE_TRIM, [X[0], WEST[0] - RECESS], Z, whole);
    let north = [Z[0], WEST_Z[0] - RECESS];
    mass(s, PALE_TRIM, [WEST[0] - RECESS, X[1]], north, whole);
    let east = [EAST[1] + RECESS, X[1]];
    mass(s, PALE_TRIM, east, [north[1], CHAPEL_Z[0]], whole);
    let far = v3(WEST[0] - RECESS, 0., WEST_Z[1] + RECESS);
    let across = [far.z, Z[1]];
    let door = [[DOORWAY[0], DOORWAY[1], DOOR_TOP]];
    wall(
        &mut s.m,
        PALE_TRIM,
        true,
        [far.x, WEST[1]],
        across,
        whole,
        &door,
    );
    mass(s, PALE_TRIM, [WEST[1], X[1]], [CHAPEL_Z[1], Z[1]], whole);
    // Inside: the last of each wall, cut by the recesses.
    let west_rows = [-2.96, 2.92, 8.8, 14.68, 20.56];
    let (n, se) = ([-7.75, -1.65], [4.95, 10.55]);
    let recessed = |s: &mut Site, on_x, along: [f32; 2], face: [f32; 2], spots: &[f32]| {
        for (k, row) in ROWS.into_iter().enumerate() {
            let y = [[ENTRY, UPPER], [UPPER, 18.], [18., LEADS]][k];
            let near_door = |u: f32| on_x && k == 0 && face[1] > face[0] && u < -5.;
            let spots: Vec<f32> = spots.iter().copied().filter(|&u| !near_door(u)).collect();
            recesses(s, on_x, along, face, y, row, &spots);
        }
    };
    let ends = [WEST_Z[0] - RECESS, WEST_Z[1] + RECESS];
    recessed(s, false, ends, [WEST[0], WEST[0] - RECESS], &west_rows);
    recessed(
        s,
        false,
        [ends[0], CHAPEL_Z[0]],
        [EAST[1], EAST[1] + RECESS],
        &west_rows[..3],
    );
    recessed(s, true, WEST, [WEST_Z[0], ends[0]], &n);
    recessed(s, true, EAST, [EAST_Z[0], ends[0]], &se);
    // The south wall has the door through it, so its lowest row is one opening.
    let last = [WEST_Z[1], ends[1]];
    wall(&mut s.m, LIMEWASH, true, WEST, last, [ENTRY, UPPER], &door);
    for k in [1, 2] {
        recesses(
            s,
            true,
            WEST,
            last,
            [[UPPER, 18.], [18., LEADS]][k - 1],
            ROWS[k],
            &n,
        );
    }
    // The spine and the wall between the eastern hall and the chapel.
    let spine = [WEST[1], EAST[0]];
    let ways = |top: f32| [BETWEEN, AXIS].map(|[a, b]| [a, b, top]);
    wall(
        &mut s.m,
        LIMEWASH,
        false,
        all_z,
        spine,
        [ENTRY, UPPER],
        &ways(ENTRY + 3.2),
    );
    wall(
        &mut s.m,
        LIMEWASH,
        false,
        all_z,
        spine,
        [UPPER, LEADS],
        &ways(UPPER + 3.6),
    );
    let part = [EAST_Z[1], CHAPEL_Z[0]];
    let to_chapel = [[7.6, 10.4, UPPER + 3.6]];
    let along = [EAST[0], EAST[1] + RECESS];
    wall(
        &mut s.m,
        LIMEWASH,
        true,
        along,
        part,
        [UPPER, LEADS],
        &to_chapel,
    );
    mass(s, LIMEWASH, along, part, [ENTRY, UPPER]);
    // The round turret's side comes through the eastern hall's corner and the recess by it.
    for (x, z) in [
        ([EAST[1] - 0.36, EAST[1]], [EAST_Z[0], EAST_Z[0] + 0.36]),
        ([EAST[1] + 0.65, EAST[1] + RECESS], [-3.92, -3.79]),
    ] {
        mass(s, LIMEWASH, x, z, whole);
    }
    floors(s);
}

/// One row of recesses in the inner part of a wall, which runs along `x` when `on_x`, from the
/// room's face to the back of the recess. Each ends in a window with the day in it.
fn recesses(
    s: &mut Site,
    on_x: bool,
    along: [f32; 2],
    [near, back]: [f32; 2],
    [y0, y1]: [f32; 2],
    [foot, head]: [f32; 2],
    spots: &[f32],
) {
    let half = 0.95;
    let across = [near.min(back), near.max(back)];
    let sill = foot - 0.5;
    let holes: Vec<[f32; 3]> = spots
        .iter()
        .map(|u| [u - half, u + half, head + 0.3])
        .collect();
    wall(&mut s.m, LIMEWASH, on_x, along, across, [y0, sill], &[]);
    wall(&mut s.m, LIMEWASH, on_x, along, across, [sill, y1], &holes);
    let out = (near - back).signum();
    for &u in spots {
        let (at, out) = if on_x {
            ([u, back], [0., out])
        } else {
            ([back, u], [out, 0.])
        };
        let light = Opening::new(0., 0.9, foot, head, Head::Round);
        let wall = Wall::new(at, out, s.lod);
        // The outer shell behind it is of another colour.
        let lining = [
            [-half, sill],
            [half, sill],
            [half, head + 0.3],
            [-half, head + 0.3],
        ];
        let lining = lining.map(|[u, y]| wall.point(u, y, 0.02));
        face(s.m.part(LIMEWASH), &lining, point(wall.out, 0.));
        wall.pane(s.m.part(DAY), light, 0.05);
        if s.full() {
            wall.frame(s.m.part(LIMEWASH), light, 0.3, 0.2);
        }
    }
}

fn floors(s: &mut Site) {
    let m = &mut s.m;
    for (x, z) in [(WEST, WEST_Z), (EAST, EAST_Z)] {
        deco_box(
            m,
            FLAGS,
            v3(x[0], ENTRY - 0.1, z[0]),
            v3(x[1], ENTRY + 0.02, z[1]),
        );
    }
    // The ways through the spine and the outer door.
    for (x, z) in [
        ([WEST[1], EAST[0]], BETWEEN),
        ([WEST[1], EAST[0]], AXIS),
        (DOORWAY, [WEST_Z[1], Z[1] - 0.1]),
    ] {
        deco_box(
            m,
            FLAGS,
            v3(x[0], ENTRY - 0.1, z[0]),
            v3(x[1], ENTRY + 0.02, z[1]),
        );
    }
    m.set_finish(Finish::Matte);
    let [a, b, c, d] = WELL;
    for (x, z) in [
        ([WEST[0], a], WEST_Z),
        ([a, b], [WEST_Z[0], c]),
        ([a, b], [d, WEST_Z[1]]),
        (EAST, EAST_Z),
    ] {
        solid_box(
            m,
            BOARDS,
            v3(x[0], BOARDED + 0.3, z[0]),
            v3(x[1], UPPER, z[1]),
        );
    }
    for (x, z) in [(WEST, WEST_Z), (EAST, EAST_Z)] {
        solid_box(
            m,
            BEAMS,
            v3(x[0], CEILING + 0.5, z[0]),
            v3(x[1], LEADS, z[1]),
        );
        let n = ((z[1] - z[0]) / 2.3) as usize;
        for k in 0..n {
            let at = z[0] + (z[1] - z[0]) * (k as f32 + 0.5) / n as f32;
            // Joists under the boards stop at the opening; the roof's go across.
            let end = if x == WEST && (c - 0.2..d + 0.2).contains(&at) {
                a
            } else {
                x[1]
            };
            deco_box(
                m,
                BEAMS,
                v3(x[0], BOARDED - 0.1, at - 0.17),
                v3(end, BOARDED + 0.3, at + 0.17),
            );
            solid_box(
                m,
                BEAMS,
                v3(x[0], CEILING - 0.1, at - 0.22),
                v3(x[1], CEILING + 0.5, at + 0.22),
            );
        }
    }
    m.set_finish(Finish::Stone);
}

/// The outer faces: windows in three rows and flat buttresses between them.
fn faces(s: &mut Site) {
    let body = [MID[0], MID[1], 31.4, 36.4];
    for (i, (wall, len)) in Wall::sides(body, s.lod).into_iter().enumerate() {
        let n = if i < 2 { 4 } else { 5 };
        for (j, u) in bays(len - 7., n).enumerate() {
            for (k, [lo, hi]) in ROWS.into_iter().enumerate() {
                // The door has the place of the lowest western window of the south side.
                if (i, j, k) != (0, 0, 0) {
                    let o = Opening::new(u, 1.9, lo, hi, Head::Round);
                    s.window([VOID, RAG], wall, o);
                }
            }
            if s.full() {
                let edge = u + 0.5 * (len - 7.) / n as f32;
                wall.rib(s.m.part(RAG), [edge - 0.6, edge + 0.6], [3.4, 24.8], 0.3);
            }
        }
    }
}

/// The timber stair to the door, a storey up the south wall.
fn stair(s: &mut Site) {
    let x = MID[0] - 8.;
    s.block(OAK, [x, Z[1] + 2.35, 7., 4.7], 0., ENTRY);
    for k in 0..6 {
        let x = MID[0] - 2.8 + k as f32 * 1.6;
        s.block(OAK, [x, Z[1] + 3., 1.6, 2.4], 0., 5. - 0.8 * k as f32);
    }
}

/// A turret's cap: a plain cone until Henry VIII's lead onions of 1532, with their gilt vanes.
fn cupola(s: &mut Site, c: [f32; 2]) {
    if s.phase.is_none() {
        s.roundel(LEAD, c, &[(2.7, 31.8), (0., 35.4)]);
        return;
    }
    let onion = [
        (2.3, 31.8),
        (2.5, 32.6),
        (2.2, 33.5),
        (1.2, 34.2),
        (0.35, 34.6),
        (0.3, 35.),
    ];
    s.roundel(LEAD, c, &onion);
    s.roundel(GILT, c, &[(0.3, 35.), (0.06, 36.2)]);
}

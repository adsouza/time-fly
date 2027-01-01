//! What stands on the square: Moore's Archer, the skaters' pavilion and the stage.
use super::*;
use timefly_landmarks_kit::world::limbs::{Stand, tube};

pub(super) const GRANITE: Colour = [128, 130, 130];
/// The dark glass band over its doors, which carries its name.
const SLATE: Colour = [84, 92, 92];
const RED_WOOD: Colour = [128, 62, 46];

/// Henry Moore's Three Way Piece No. 2: Archer, 1965. Two uprights, a crooked column and a wedge
/// that tapers to a point, are joined by an arching bridge, and two stumps reach out of its side.
pub(super) fn archer(s: &mut Site, [x, z]: [f32; 2]) {
    s.turn(SHADED, [x, z], &[(2.6, 0.), (2.6, GROUND + 0.12)]);
    let st = Stand::new(Vec3::new(x, GROUND + 0.1, z), 0.5, 1.);
    let sides = s.steps(14, 8, 5);
    let v = Vec3::new;
    let pieces: [&[(Vec3, f32, f32)]; 5] = [
        // The column.
        &[
            (v(-1.05, 0., 0.), 0.55, 0.4),
            (v(-1.2, 0.6, 0.), 0.5, 0.38),
            (v(-1.15, 1.2, 0.05), 0.52, 0.42),
            (v(-0.95, 1.8, 0.05), 0.55, 0.46),
            (v(-0.95, 2.4, 0.), 0.45, 0.36),
            (v(-1.05, 2.95, 0.), 0.4, 0.3),
            (v(-1.08, 3.1, 0.), 0.28, 0.2),
        ],
        // The wedge.
        &[
            (v(1.25, 0.05, 0.), 0.05, 0.05),
            (v(1.2, 0.5, 0.), 0.3, 0.2),
            (v(1.1, 1.2, 0.), 0.62, 0.38),
            (v(1., 1.9, 0.), 0.8, 0.52),
            (v(0.95, 2.6, 0.), 0.72, 0.5),
            (v(0.95, 3.05, 0.), 0.35, 0.26),
            (v(0.95, 3.15, 0.), 0.06, 0.05),
        ],
        // The bridge.
        &[
            (v(-1., 1.45, 0.), 0.4, 0.4),
            (v(-0.5, 1.85, 0.), 0.38, 0.34),
            (v(0., 2.05, 0.), 0.38, 0.32),
            (v(0.5, 2.05, 0.), 0.4, 0.38),
            (v(1., 1.9, 0.), 0.45, 0.45),
        ],
        // The two stumps.
        &[
            (v(-1.1, 1.3, 0.1), 0.45, 0.42),
            (v(-1.05, 1.35, 0.7), 0.4, 0.4),
            (v(-1., 1.4, 1.2), 0.42, 0.42),
        ],
        &[
            (v(0.7, 1.95, 0.1), 0.5, 0.45),
            (v(0.65, 2., 0.7), 0.42, 0.36),
            (v(0.6, 2.05, 1.05), 0.34, 0.3),
            (v(0.6, 2.05, 1.25), 0.15, 0.12),
        ],
    ];
    for path in pieces {
        tube(s.m.round_part(BRONZE), &st, path, sides);
    }
    for (x, r) in [(-1.05, 1.), (1., 1.1)] {
        let mid = st.put(v(x, 1.55, 0.2));
        s.m.collide(mid, v(r, 3.1, r));
    }
    s.m.collide(st.put(v(0., 2., 0.)), v(1.4, 0.8, 1.4));
}

/// The pavilion west of the pool, where skates are hired: a plain box under its terrace at
/// first, then the granite one with an upper room.
pub(super) fn pavilion(s: &mut Site, rebuilt: bool) {
    let [x0, x1, z0, z1] = [-39.9, -21.8, 43.8, 69.];
    let roof = WALK - 0.7;
    if !rebuilt {
        s.block(SHADED, plan([x0 + 1., x1 - 1., z0 + 1., z1 - 1.]), 0., 4.2);
        s.block(CONCRETE, plan([x0, x1, z0, z1]), 4.2, WALK);
        front(s, [x1 - 1., z1 - 1.], [x1 - 1., z0 + 1.], &[[2., 21.]]);
    } else {
        // A way runs through it from west to east.
        for [a, b] in [[z0, 54.], [58.2, z1]] {
            s.block(GRANITE, plan([x0, x1, a, b]), 0., 4.);
        }
        s.block(SLATE, plan([x0, x1, z0, z1]), 4., roof);
        s.block(SHADED, plan([x0 + 0.2, x1 - 0.2, 54., 58.2]), 0., GROUND);
        let east = Front::new([x1, z1], [x1, z0]);
        for run in [[1.4, 4.6], [6.8, 9.6], [16.6, 18.8]] {
            east.quad(s, RED_WOOD, run, [GROUND, 3.6], 0.08);
        }
        s.skin(GLASS, |s, c| {
            for run in [[4.8, 6.6], [19.2, 24.2]] {
                east.quad(s, c, run, [1.5, 3.5], 0.1);
            }
        });
        // Glass round the terrace, and the room over it under its long roof.
        let edge = points(&[[x0, z0], [x1, z0], [x1, z1], [x0, z1], [x0, z0]]);
        s.skin(GLASS, |s, c| {
            for leg in edge.windows(2) {
                s.strip(c, [leg[0], leg[1]], [roof, roof + 1.1], 0.08);
            }
        });
        s.block(RED_WOOD, plan([-37.4, -25.5, 58.8, 63.9]), roof, roof + 3.2);
        s.block(
            SHADOW,
            plan([-38., -23.4, 57.8, 64.9]),
            roof + 3.2,
            roof + 3.6,
        );
        signs(s, x1);
    }
    let bridge = points(&[[-48.6, 46.2], [x0, 46.2]]);
    wall(s, CONCRETE, &bridge, 3., [WALK - 1.3, WALK]);
}

/// The pavilion's two words, on its front to the pool.
fn signs(s: &mut Site, x: f32) {
    if !s.full() {
        return;
    }
    let letters = Lettering {
        colour: WHITE,
        size: [0.62, 0.8],
        pitch: 0.95,
        stroke: 0.06,
    };
    // Spelled facing south, then turned to face the pool.
    for (word, z) in [("SKATES", 64.), ("SNACKS", 48.)] {
        let plain = std::mem::take(&mut s.m);
        letters.paint(s, word, [0., 4.15, 0.]);
        let drawn = std::mem::replace(&mut s.m, plain);
        s.m.extend_placed(drawn, Vec2::new(x + 0.06, z), -PI / 2.);
    }
}

fn front(s: &mut Site, a: [f32; 2], b: [f32; 2], panes: &[[f32; 2]]) {
    let wall = Front::new(a, b);
    s.skin(GLASS, |s, c| {
        for &run in panes {
            wall.quad(s, c, run, [1.2, 3.8], 0.08);
        }
    });
}

/// The stage of 2012: a canopy on leaning legs, and behind it a grand stair up to the walk.
pub(super) fn stage(s: &mut Site) {
    s.block(SHADED, plan([-40.6, -19.2, -7.2, 10.2]), 0., 1.5);
    let steps = s.steps(12, 8, 4);
    for k in 0..steps {
        let [a, b] = [k, k + 1].map(|k| -40.6 - 7.8 * k as f32 / steps as f32);
        let y = 1.5 + (WALK - 1.5) * (k as f32 + 1.) / steps as f32;
        s.block(CONCRETE, plan([b, a, -6.8, 9.8]), 0., y);
    }
    let [under, over] = [10.9, 11.9];
    let roof = [-48.5, -19.1, -7.3, 10.3];
    let [x0, x1, z0, z1] = roof;
    let edge = points(&[[x0, z0], [x1, z0], [x1, z1], [x0, z1], [x0, z0]]);
    wall(s, STEEL, &edge, 0.5, [under, over]);
    s.block(SHADOW, plan(roof), over - 0.35, over - 0.1);
    if s.near() {
        for k in 1..8 {
            let x = x0 + (x1 - x0) * k as f32 / 8.;
            s.rod(
                STEEL,
                Vec3::new(x, under + 0.3, z0),
                Vec3::new(x, under + 0.3, z1),
                0.16,
            );
        }
    }
    for z in [-6.6, 9.6] {
        for [foot, head] in [[-38., -47.6], [-38., -33.6], [-29.2, -33.6], [-29.2, -20.]] {
            let feet = Vec3::new(foot, if foot < -40. { WALK } else { 1.4 }, z);
            s.beam(STEEL, feet, Vec3::new(head, under + 0.1, z), 0.42);
        }
    }
}

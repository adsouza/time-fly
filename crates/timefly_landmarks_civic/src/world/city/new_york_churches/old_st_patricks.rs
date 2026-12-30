//! St. Patrick's Old Cathedral on Mulberry Street, New York's first Catholic cathedral: a plain
//! gabled hall of grey field stone with brown stone dressings, from Mangin's plans of 1809. It
//! burned to its walls in 1866 and was rebuilt inside them by 1868.
//!
//! `+x` runs to the Mott Street end and `+z` south. The plan and the ridge are OpenStreetMap's,
//! and the front follows photographs. Guesses: the Mott Street front copies Mulberry Street's
//! without its door, and the church before the fire is this one without the little belfry.
use super::*;
use crate::stained::PALE_GLASS;

const FIELD_STONE: Colour = [128, 126, 116];
const BROWNSTONE: Colour = [172, 138, 122];
const SLATE: Colour = [122, 128, 128];
/// The roof before the fire.
const SHINGLES: Colour = [104, 92, 80];
const DOOR: Colour = [112, 28, 50];
/// The window frames, painted green.
const FRAMES: Colour = [110, 140, 126];

const HALL: Hall = Hall {
    along: Along::X,
    run: [-23.4, 23.4],
    across: [-12.35, 12.35],
    foot: 0.,
    eaves: 15.6,
    ridge: 24.2,
    eave: 0.35,
};
/// The string course that parts the two rows of niches.
const STRING: f32 = 8.6;

pub(super) fn draw(s: &mut Site) -> Option<()> {
    let rebuilt = match s.phase? {
        "mangin" => false,
        "rebuilt" => true,
        _ => return None,
    };
    HALL.draw(s, FIELD_STONE, if rebuilt { SLATE } else { SHINGLES }, 0.35);
    front(s, Vec2::NEG_X);
    front(s, Vec2::X);
    let glass = Tracery {
        bars: FRAMES,
        trim: BROWNSTONE,
        glass: PALE_GLASS,
        lights: 2,
    };
    for out in [Vec2::Y, Vec2::NEG_Y] {
        let wall = HALL.wall(out, s.lod);
        for u in facade::bays(43., 6) {
            glass.lancet(s, &wall, [u, 4.4], [2.7, 7.6]);
        }
        if s.near() {
            let part = s.m.part(BROWNSTONE);
            wall.rib(part, [-23.4, 23.4], [14.9, 15.6], 0.45);
            wall.rib(part, [-23.4, 23.4], [0., 1.], 0.2);
        }
    }
    // The low rooms beside the church.
    s.with_finish(Finish::Stone, |s| {
        s.block(FIELD_STONE, [-15.7, -13.0, 15.4, 1.4], 0., 5.);
        s.block(FIELD_STONE, [-4.6, 14.6, 5.9, 4.6], 0., 4.);
    });
    s.taper(SLATE, [-4.6, 14.7, 6.3, 5.], 4., 5.2, [0.2, 5.]);
    if rebuilt {
        belfry(s);
    }
    Some(())
}

/// The wooden belfry over the south-west corner.
fn belfry(s: &mut Site) {
    let [x, z] = [-20.9, 9.9];
    s.block(BROWNSTONE, [x, z, 3.2, 3.2], 15.6, 23.6);
    let rect = [x, z, 3.2, 3.2];
    s.course(BROWNSTONE, rect, [20.1, 20.4], 0.2);
    for out in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        let wall = Wall::new([x + 1.6 * out.x, z + 1.6 * out.y], out.into(), s.lod);
        if s.near() {
            for u in [-0.7, 0.7] {
                let louvre = Opening::new(u, 0.8, 21.2, 22.7, Head::Flat);
                wall.pane(s.m.part(DARK), louvre, 0.04);
            }
        }
    }
    s.taper(SLATE, [x, z, 4., 4.], 23.6, 24.8, [0.1, 0.1]);
    cross(s, BROWNSTONE, [x, z], [24.7, 26.6], Along::Z);
}

/// A gable end: pilasters part it in three, with two blind niches one over the other at each
/// side and a great window over the door in the middle, and a small round one in the gable.
fn front(s: &mut Site, out: Vec2) {
    let wall = HALL.wall(out, s.lod);
    let street = out == Vec2::NEG_X;
    let glass = Tracery {
        bars: FRAMES,
        trim: BROWNSTONE,
        glass: PALE_GLASS,
        lights: 4,
    };
    glass.lancet(s, &wall, [0., 6.4], [4.4, 9.4]);
    glass.rose(s, &wall, [0., 19.4], 1.15, 6);
    if !s.near() {
        return;
    }
    let half = 0.5 * (HALL.across[1] - HALL.across[0]);
    let slope = (HALL.ridge - HALL.eaves) / half;
    let part = s.m.part(BROWNSTONE);
    // The pilasters go up to the cornice under the slopes.
    for u in [-half + 0.55, -4.6, 4.6, half - 0.55] {
        let top = HALL.eaves + (half - u.abs() - 0.55) * slope - 0.6;
        wall.rib(part, [u - 0.55, u + 0.55], [0., top], 0.35);
    }
    for side in [-1., 1.] {
        let run = [side * 4.6_f32, side * half];
        let run = [run[0].min(run[1]), run[0].max(run[1])];
        wall.rib(part, run, [STRING - 0.35, STRING], 0.5);
    }
    wall.rib(part, [-half, half], [0., 0.9], 0.45);
    // The cornice: a moulded course up each slope over a row of small brackets.
    raking(
        s,
        BROWNSTONE,
        &wall,
        [half + 0.3, HALL.eaves, HALL.ridge - HALL.eaves],
        [-0.5, 0.5],
        [-0.8, 0.6],
    );
    let part = s.m.part(BROWNSTONE);
    for side in [-1.0_f32, 1.] {
        let n = if wall.lod == Lod::Full { 22 } else { 0 };
        for k in 0..n {
            let t = (k as f32 + 0.5) / n as f32;
            let u = side * half * (1. - t);
            let y = HALL.eaves + half * t * slope - 0.5;
            wall.rib(part, [u - 0.13, u + 0.13], [y - 0.42, y + 0.1], 0.35);
        }
    }
    // The blind niches, plastered smooth.
    for u in [-8.1, 8.1] {
        for (sill, high) in [(2.6, 4.9), (STRING + 0.2, 5.0)] {
            let niche = Opening::new(u, 2.6, sill, sill + high, Head::Pointed);
            wall.pane(part, niche, 0.06);
            wall.frame(part, niche, 0.42, 0.3);
        }
    }
    // The cross over the great window.
    wall.rib(part, [-0.16, 0.16], [16.1, 17.6], 0.35);
    wall.rib(part, [-0.55, 0.55], [16.8, 17.15], 0.35);
    if street {
        // The stone porch frame and its arched door.
        wall.rib(part, [-2.9, -1.5], [0., 6.1], 0.5);
        wall.rib(part, [1.5, 2.9], [0., 6.1], 0.5);
        wall.rib(part, [-3.1, 3.1], [5.7, 6.3], 0.75);
        let door = Opening::new(0., 2.2, 0.9, 5.4, Head::Pointed);
        wall.frame(part, door, 0.4, 0.4);
        wall.pane(s.m.part(DOOR), door, 0.08);
        s.block(BROWNSTONE, [-24.3, 0., 1.8, 3.4], 0., 0.9);
        // The little stone gates to the churchyard on either side.
        for z in [-14.2, 14.2] {
            s.block(BROWNSTONE, [-23.4, z, 1., 2.6], 0., 3.4);
            let line = [
                Vec2::new(z - 1.5, 3.4),
                Vec2::new(z + 1.5, 3.4),
                Vec2::new(z, 5.),
            ];
            extrude(s, BROWNSTONE, Along::X, [-24., -22.8], &line);
            let gate = Wall::new([-23.9, z], [-1., 0.], s.lod);
            let door = Opening::new(0., 1.3, 0., 2.8, Head::Pointed);
            gate.pane(s.m.part(DOOR), door, 0.05);
        }
    }
}

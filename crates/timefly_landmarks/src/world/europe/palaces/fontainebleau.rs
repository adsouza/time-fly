//! The White Horse Court of the palace of Fontainebleau: five pavilions under steep slate roofs, the
//! stair shaped like a horseshoe, and a long wing beside the court. The front looks along `+z`.
use super::*;

const WALLS: Walls = Walls {
    wall: [222, 206, 176],
    trim: [200, 178, 146],
    roof: SLATE,
    pane: [62, 70, 82],
};
/// The brick of the older parts.
const PINK: Colour = [186, 120, 96];
/// How far back the front stands from the middle of the court.
const BACK: f32 = -82.;

pub(super) fn palace(s: &mut Site) {
    s.block(TURF, [0., 0., 150., 192.], 0., LOW);
    ground(s);
    let link = Range {
        walls: Walls {
            wall: [226, 212, 184],
            ..WALLS
        },
        plan: [0., BACK, 126., 11.],
        foot: 0.,
        eaves: 13.,
        ridge: 20.,
        top: Top::Hip,
        rows: &[[1.4, 3.4], [6.8, 4.2]],
        wide: 1.5,
        bay: 4.2,
        arched: false,
        dormers: true,
        chimneys: 8,
    };
    link.build(s);
    // The pavilions: the middle one highest.
    for (x, wide, eaves, ridge) in [
        (0., 17., 16.5, 30.),
        (-31., 13., 15., 25.),
        (31., 13., 15., 25.),
        (-59., 15., 16., 28.),
        (59., 15., 16., 28.),
    ] {
        Range {
            plan: [x, BACK + 1., wide, 16.],
            eaves,
            ridge,
            rows: &[[1.4, 3.4], [6.8, 4.4], [12.4, 2.]],
            bay: 4.,
            chimneys: 2,
            walls: WALLS,
            ..link
        }
        .build(s);
        if s.near() {
            // The bust or the shield over each door, and corners of darker stone.
            for side in [-1., 1.] {
                s.block(
                    WALLS.trim,
                    [x + side * (0.5 * wide - 0.5), BACK + 9.1, 1.2, 0.5],
                    0.,
                    eaves,
                );
            }
        }
    }
    let new = s.phase != Some("stair");
    // The wing on the south side: low and of brick, then higher and all of stone.
    let wing = Range {
        plan: [66., 8., 12., 156.],
        eaves: if new { 15.5 } else { 9. },
        ridge: if new { 21. } else { 15. },
        rows: if new {
            &[[1.4, 3.2], [6.4, 3.8], [11.6, 2.4]]
        } else {
            &[[1.4, 2.6], [5.4, 2.4]]
        },
        walls: if new {
            WALLS
        } else {
            Walls {
                wall: PINK,
                ..WALLS
            }
        },
        chimneys: 10,
        ..link
    };
    wing.build(s);
    if s.phase == Some("now") {
        gates(s);
    } else {
        // A low range shut the court on the fourth side.
        Range {
            plan: [-4., 88., 126., 9.],
            eaves: 7.,
            ridge: 12.,
            rows: &[[1.4, 2.6]],
            walls: Walls {
                wall: PINK,
                ..WALLS
            },
            chimneys: 5,
            ..link
        }
        .build(s);
    }
    horseshoe(s);
    for i in 0..s.steps(11, 11, 6) {
        let z = -58. + 132. * i as f32 / (s.steps(11, 11, 6) - 1) as f32;
        s.tree(Vec2::new(-68., z), LOW, 9.);
    }
}

/// Paths of sand round four lawns.
fn ground(s: &mut Site) {
    let sand = [206, 192, 162];
    s.block(sand, [0., -62., 118., 22.], LOW - 0.1, LOW + 0.06);
    s.block(sand, [0., 78., 118., 10.], LOW - 0.1, LOW + 0.06);
    for (x, l) in [(0., 14.), (-54., 10.), (54., 10.)] {
        s.block(sand, [x, 11., l, 124.], LOW - 0.1, LOW + 0.05);
    }
    s.block(sand, [0., 10., 98., 9.], LOW - 0.1, LOW + 0.07);
}

/// The two curved flights of steps that meet before the door on the first floor.
fn horseshoe(s: &mut Site) {
    let (stone, z0) = ([214, 200, 174], BACK + 9.);
    let high = 6.4;
    s.block(stone, [0., z0 + 1.6, 9., 3.4], 0., high);
    let n = s.steps(20, 12, 7);
    for side in [-1., 1.] {
        // Each flight bows out and comes back toward the court.
        let at = |t: f32| Vec2::new(side * (4. + 6.4 * (PI * t).sin()), z0 + 2. + 15. * t);
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32;
            let (p, q) = (at(t), at(t + 0.5 / n as f32));
            let way = (q - p).normalize_or_zero();
            let top = high * (1. - t * 0.96);
            let long = 18. / n as f32;
            s.placed(p, way.to_angle(), |s| {
                s.block(stone, [0., 0., long, 3.4], 0., top);
                if s.near() {
                    for e in [-1.8, 1.8] {
                        s.block(WALLS.trim, [0., e, long, 0.35], 0., top + 1.1);
                    }
                }
            });
        }
    }
    s.light(
        DARK,
        Vec3::new(0., high + 0.1, BACK + 9.),
        Vec2::Y,
        [2.4, 4.],
        false,
    );
    s.light(DARK, Vec3::new(0., LOW, z0 + 3.3), Vec2::Y, [3., 4.], false);
}

/// The fence of iron with gold points, and its gate with an eagle.
fn gates(s: &mut Site) {
    let iron = [54, 60, 58];
    for side in [-1., 1.] {
        let a = Vec2::new(side * 5., 92.);
        s.block(WALLS.trim, [side * 6., 92., 2., 2.], 0., 6.);
        s.post(
            GOLD,
            Vec2::new(side * 6., 92.),
            &[(0.7, 6.), (0.9, 6.6), (0., 7.6)],
            8,
        );
        for k in 0..4 {
            let x = side * (7. + 13. * k as f32);
            s.block(WALLS.trim, [x + side * 13., 92., 1., 1.], 0., 3.8);
            s.railing(
                iron,
                [Vec2::new(x, 92.), Vec2::new(x + side * 12.5, 92.)],
                [LOW, 3.6],
            );
        }
        s.railing(iron, [a, Vec2::new(side * 0.4, 92.)], [LOW, 5.2]);
    }
}

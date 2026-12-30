//! The Sheepfold of 1870, which has been Tavern on the Green since 1934: a horseshoe of banded brick
//! under slate, with a pyramid over its gate.
//!
//! `+x` is uptown and `-z` toward Central Park West, where its front is.
use super::figures::{clump, limb};
use super::ranges::Range;
use super::*;

const BRICK: (Colour, Finish) = ([152, 82, 62], Finish::Brick);
const BAND: Colour = [196, 176, 140];
/// Plain, because the texture of fired tiles would turn the grey of slate green.
const SLATE: (Colour, Finish) = ([112, 117, 124], Finish::Matte);
const TRIM: Colour = [232, 224, 204];
const PANE: Colour = [62, 80, 88];
const RED: Colour = [176, 36, 52];
const FLAGS: Colour = [150, 142, 132];

/// The three ranges' ridges: across the front, and down the two bent wings.
const FRONT: [[f32; 2]; 2] = [[-16.5, -18.5], [14.5, -18.5]];
const WINGS: [[[f32; 2]; 4]; 2] = [
    [[-9.5, -15.], [-9., -3.5], [-18.2, 11.], [-16.8, 25.5]],
    [[9., -15.], [12., -4.5], [22.5, 3.5], [27.5, 25.]],
];

pub(super) fn sheepfold(s: &mut Site) {
    let y = GROUND;
    let range = |line| Range {
        line,
        half: 3.6,
        foot: 0.,
        eaves: y + 3.9,
        ridge: y + 8.,
        over: 0.7,
    };
    let front = Range {
        half: 4.,
        ridge: y + 8.6,
        ..range(&FRONT)
    };
    let ranges = [front, range(&WINGS[0]), range(&WINGS[1])];
    for r in &ranges {
        r.draw(s, [BRICK, SLATE]);
        r.windows(s, [PANE, TRIM], 3.4, [1.3, y + 1.1, y + 3.1], Head::Pointed);
        // The bands of pale stone and the dark ridge.
        for (lo, hi) in [(0.6, 0.85), (2.3, 2.5), (3.5, 3.75)] {
            Range {
                half: r.half + 0.04,
                foot: y + lo,
                eaves: y + hi,
                ridge: y + hi + 0.01,
                over: 0.,
                ..*r
            }
            .band(s, BAND);
        }
    }
    gate(s);
    let food = s.phase != Some("sheepfold");
    s.with_finish(Finish::Stone, |s| {
        s.block(FLAGS, [3., 9., 30., 22.], 0., y + 0.08)
    });
    match s.phase {
        Some("sheepfold") => flock(s),
        Some("crystal") => crystal(s),
        Some("restored") => glass_room(s),
        _ => {}
    }
    if food {
        tables(s);
        front_walk(s);
        // The awning over the way in.
        let n = s.steps(10, 6, 4);
        for i in 0..n {
            let at = |i: usize, z: f32| {
                let a = PI * i as f32 / n as f32;
                Vec3::new(-1.5 + 2.3 * a.cos(), y + 2.7 + 1.1 * a.sin(), z)
            };
            let quad = [at(i, -30.), at(i + 1, -30.), at(i + 1, -24.6), at(i, -24.6)];
            face(
                s.m.part(RED),
                &quad,
                0.25 * quad.iter().sum::<Vec3>() - Vec3::new(-1.5, y + 2.7, -27.),
            );
            face(
                s.m.part(RED),
                &quad,
                Vec3::new(-1.5, y + 2.7, -27.) - 0.25 * quad.iter().sum::<Vec3>(),
            );
        }
        for x in [-3.7, 0.7] {
            s.rod(
                TRIM,
                Vec3::new(x, y, -29.8),
                Vec3::new(x, y + 2.7, -29.8),
                0.05,
            );
        }
    }
}

/// The pavement along the front, up to the way in, and the bushes under the windows.
fn front_walk(s: &mut Site) {
    let y = GROUND;
    s.with_finish(Finish::Stone, |s| {
        s.block(FLAGS, [-1., -28.7, 46., 4.4], 0., y + 0.1);
        s.block(FLAGS, [-1.5, -25.7, 5.4, 1.8], 0., y + 0.1);
    });
    for side in [-1., 1.] {
        for i in 0..8 {
            let at = Vec2::new(-1.5 + side * (5.4 + 1.9 * i as f32), -25.4);
            let green = [[66, 104, 56], [82, 118, 60]][i % 2];
            clump(s, green, at, y, [1.05, 1.3 + 0.25 * (i % 3) as f32]);
        }
    }
}

/// The gatehouse: a square bay with a pointed doorway under a steep pyramid, and a small gable on
/// each side of it.
fn gate(s: &mut Site) {
    let y = GROUND;
    let bay = [-1.5, -20.4, 8., 9.];
    s.with_finish(BRICK.1, |s| s.block(BRICK.0, bay, 0., y + 5.6));
    for (lo, hi) in [(0.6, 0.85), (2.3, 2.5), (4.9, 5.3)] {
        s.block(
            BAND,
            [bay[0], bay[1], bay[2] + 0.1, bay[3] + 0.1],
            y + lo,
            y + hi,
        );
    }
    s.with_finish(SLATE.1, |s| {
        s.taper(
            SLATE.0,
            [bay[0], bay[1], 9.2, 10.2],
            y + 5.6,
            y + 11.6,
            [0.2, 0.2],
        );
    });
    s.roundel(
        [92, 120, 108],
        [bay[0], bay[1]],
        &[(0.2, y + 11.4), (0.05, y + 12.3), (0., y + 12.8)],
    );
    for out in [-1., 1.] {
        let wall = Wall::new([bay[0], bay[1] + out * 4.55], [0., out], s.lod);
        let door = Opening::new(0., 3., y, y + 3.9, Head::Round);
        wall.pane(s.m.part(PANE), door, 0.05);
        if s.near() {
            wall.frame(s.m.part(BAND), door, 0.4, 0.14);
            for u in [-3., 3.] {
                let slit = Opening::new(u, 0.7, y + 2.6, y + 4.4, Head::Pointed);
                wall.pane(s.m.part(PANE), slit, 0.05);
            }
        }
    }
    for x in [-10., 7.6] {
        let gable = Range {
            line: &[[x, -23.6], [x, -18.]],
            half: 2.2,
            foot: 0.,
            eaves: y + 4.,
            ridge: y + 6.8,
            over: 0.5,
        };
        gable.draw(s, [BRICK, SLATE]);
        if s.near() {
            let wall = Wall::new([x, -23.62], [0., -1.], s.lod);
            let hole = Opening::new(0., 1.7, y + 1.2, y + 5.2, Head::Pointed);
            wall.pane(s.m.part(PANE), hole, 0.04);
            wall.frame(s.m.part(TRIM), hole, 0.22, 0.12);
        }
    }
}

/// The Sheep Meadow's flock at home, with its shepherd.
fn flock(s: &mut Site) {
    if !s.near() {
        return;
    }
    let y = GROUND + 0.08;
    for i in 0..22_usize {
        let at = Vec2::new(
            -7. + 3.1 * (i % 7) as f32 + 0.7 * (i % 3) as f32,
            1. + 4.6 * (i / 7) as f32 + 0.9 * (i % 2) as f32,
        );
        s.placed(at, i as f32 * 2.1, |s| {
            let fleece = [
                (Vec3::new(-0.5, y + 0.62, 0.), 0.2),
                (Vec3::new(-0.3, y + 0.64, 0.), 0.31),
                (Vec3::new(0.25, y + 0.64, 0.), 0.31),
                (Vec3::new(0.45, y + 0.7, 0.), 0.2),
            ];
            limb(s, &fleece, [222, 212, 190]);
            limb(
                s,
                &[
                    (Vec3::new(0.42, y + 0.8, 0.), 0.13),
                    (Vec3::new(0.78, y + 0.76, 0.), 0.07),
                ],
                [66, 58, 52],
            );
            for (x, z) in [(-0.33, -0.15), (-0.33, 0.15), (0.3, -0.15), (0.3, 0.15)] {
                s.rod(
                    [66, 58, 52],
                    Vec3::new(x, y, z),
                    Vec3::new(x, y + 0.45, z),
                    0.045,
                );
            }
        });
    }
    super::figures::person(
        s,
        Vec2::new(8.5, 14.5),
        y,
        3.6,
        [[92, 76, 58], [58, 52, 48]],
    );
}

/// Tables under umbrellas in the yard.
fn tables(s: &mut Site) {
    if !s.near() {
        return;
    }
    let y = GROUND + 0.08;
    for i in 0..15_usize {
        let at = [-6.5 + 4.6 * (i % 5) as f32, 6.5 + 4.6 * (i / 5) as f32];
        if s.phase == Some("crystal") && at[1] < 12. {
            continue;
        }
        s.roundel(
            TRIM,
            at,
            &[
                (0.07, y),
                (0.06, y + 0.7),
                (0.62, y + 0.72),
                (0.62, y + 0.76),
                (0.05, y + 0.78),
                (0.04, y + 2.3),
            ],
        );
        let c = if i % 2 == 0 { RED } else { TRIM };
        s.roundel(c, at, &[(1.5, y + 2.05), (0.7, y + 2.4), (0., y + 2.6)]);
        for k in 0..4 {
            let p = Vec2::from(at) + radial(k, 4) * 1.05;
            s.block([64, 92, 70], [p.x, p.y, 0.42, 0.42], y, y + 0.46);
        }
    }
}

/// Warner LeRoy's Crystal Room: glass walls and a tiled hat of a roof, full of chandeliers.
fn crystal(s: &mut Site) {
    let y = GROUND;
    let hall = [2., 2.5, 24., 13.];
    s.with_finish(Finish::Glass, |s| {
        s.block([118, 142, 146], hall, y + 0.1, y + 4.6)
    });
    for x in bays(24., 9).map(|u| u + 2.) {
        for z in [-4., 9.] {
            s.block(TRIM, [x, z, 0.16, 0.2], y, y + 4.6);
        }
    }
    s.block(TRIM, hall, y + 4.6, y + 5.);
    s.with_finish(Finish::PaintedSteel, |s| {
        s.taper(
            [116, 150, 138],
            [2., 2.5, 24.6, 13.6],
            y + 5.,
            y + 8.,
            [15., 4.],
        );
    });
    for x in [-6., 2., 10.] {
        s.m.light(
            Vec3::new(x, y + 3.6, 2.5),
            9.,
            [Vec3::new(-10., y, -4.), Vec3::new(14., y + 4.6, 9.)],
        );
    }
}

/// The plain glass dining room of 2014.
fn glass_room(s: &mut Site) {
    let y = GROUND;
    let hall = [2., -3.5, 13., 9.];
    s.with_finish(Finish::Glass, |s| {
        s.block([118, 142, 146], hall, y + 0.1, y + 4.2)
    });
    for x in bays(13., 7).map(|u| u + 2.) {
        s.block([72, 78, 80], [x, 1., 0.12, 0.16], y, y + 4.2);
    }
    s.block([96, 100, 102], [2., -3.5, 13.8, 9.8], y + 4.2, y + 4.6);
}

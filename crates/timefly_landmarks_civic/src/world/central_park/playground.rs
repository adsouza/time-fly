//! Heckscher Playground, the park's first and largest, under Umpire Rock: swings and slides of steel
//! on bare ground in 1927, and since the 1970s hills of stone and concrete to climb, with bridges
//! and slides between them.
//!
//! `+x` is uptown and `-z` toward Umpire Rock and Central Park West.
use super::figures::person;
use super::ranges::Range;
use super::*;
use timefly_geom::people::Skins;
use timefly_geom::swings::{Seat, Swing, Wardrobe};

const ASPHALT: Colour = [122, 120, 118];
const EARTH: Colour = [168, 146, 112];
const SAND: Colour = [214, 192, 142];
const STEEL: Colour = [150, 156, 160];
const DARK: Colour = [58, 66, 70];
const CONCRETE: Colour = [176, 168, 154];
const SETTS: Colour = [156, 150, 140];
const RUBBER: Colour = [64, 118, 150];
const RED_RUBBER: Colour = [158, 82, 68];
const SPRAY: Colour = [214, 230, 236];
const STONE: Colour = [172, 152, 122];
const TILES: Colour = [122, 124, 122];
const COATS: [Colour; 6] = [
    [208, 64, 58],
    [62, 108, 176],
    [236, 194, 74],
    [84, 144, 88],
    [228, 128, 62],
    [222, 214, 204],
];

/// The edge of the playground.
const EDGE: [[f32; 2]; 25] = [
    [-52.7, -15.],
    [-51.8, -8.8],
    [-52.7, 3.9],
    [-49.1, 10.],
    [-42., 11.1],
    [-33.4, 9.9],
    [-26.7, 13.],
    [-22., 20.],
    [-21.6, 26.3],
    [-1.4, 34.3],
    [-2.8, 37.1],
    [23., 51.2],
    [34.8, 50.8],
    [42.8, 45.2],
    [46.9, 34.7],
    [45.2, 26.9],
    [41.7, 15.2],
    [40.8, 1.8],
    [43.6, -12.3],
    [44.4, -20.4],
    [39.8, -25.2],
    [23.7, -27.1],
    [15.2, -33.],
    [-20., -36.],
    [-44., -30.],
];

pub(super) fn heckscher(s: &mut Site) {
    let y = GROUND;
    let edge = EDGE.map(Vec2::from);
    let old = s.phase == Some("steel");
    let (ground, finish) = if old {
        (EARTH, Finish::Matte)
    } else {
        (ASPHALT, Finish::Asphalt)
    };
    s.with_finish(finish, |s| s.polygon(ground, &edge, 0., y + 0.06));
    for i in 0..edge.len() {
        let [a, b] = [edge[i], edge[(i + 1) % edge.len()]];
        fence(s, a, b);
    }
    house(s);
    let swings: &[[f32; 2]] = if old {
        &[
            [-32., -20.],
            [-32., -12.],
            [-32., -4.],
            [16., 24.],
            [16., 32.],
        ]
    } else {
        &[[-36., -20.], [-36., -11.]]
    };
    for &at in swings {
        swing(s, Vec2::from(at));
    }
    if old {
        steel(s);
    } else {
        adventure(s);
        if s.phase == Some("water") {
            water(s);
        }
    }
    let kids: &[[f32; 2]] = &[
        [-22., -6.],
        [-20.6, -5.],
        [2., -4.],
        [3.4, -3.],
        [22., 4.],
        [24., 5.6],
        [-8., 6.],
        [30., 20.],
        [31.2, 21.4],
        [28., 38.],
        [10., 14.],
        [-26., -24.],
        [34., -8.],
        [-40., 2.],
        [18., -10.],
    ];
    if s.near() {
        for (i, &p) in kids.iter().enumerate() {
            child(s, Vec2::from(p), y + 0.06, i);
        }
        for (i, p) in [[-44., 6.], [38., 30.], [6., 32.]].into_iter().enumerate() {
            person(
                s,
                Vec2::from(p),
                y + 0.06,
                2.4 * i as f32,
                [COATS[(i + 3) % 6], DARK],
            );
        }
    }
}

/// A child two thirds as tall as the grown-ups.
fn child(s: &mut Site, at: Vec2, foot: f32, i: usize) {
    const SKINS: [Colour; 4] = [
        [232, 190, 158],
        [140, 98, 70],
        [196, 148, 112],
        [98, 68, 50],
    ];
    s.placed(at, 1.3 * i as f32, |s| {
        for z in [-0.07, 0.07] {
            s.rod(
                [64, 78, 110],
                Vec3::new(1.4 * z, foot, z),
                Vec3::new(0., foot + 0.5, z),
                0.055,
            );
        }
        s.roundel(
            COATS[i % 6],
            [0., 0.],
            &[(0.12, foot + 0.44), (0.15, foot + 0.76), (0., foot + 0.94)],
        );
        for z in [-1., 1.] {
            let hand = Vec3::new(0.12, foot + 0.66 + 0.24 * z, 0.34 * z);
            s.rod(
                COATS[i % 6],
                Vec3::new(0., foot + 0.84, 0.12 * z),
                hand,
                0.04,
            );
        }
        s.roundel(
            SKINS[i % 4],
            [0., 0.],
            &[
                (0.05, foot + 0.92),
                (0.11, foot + 1.03),
                (0.1, foot + 1.13),
                (0., foot + 1.17),
            ],
        );
        s.roundel(
            [34, 28, 26],
            [-0.03, 0.],
            &[(0.11, foot + 1.06), (0.12, foot + 1.14), (0., foot + 1.23)],
        );
    });
}

fn fence(s: &mut Site, a: Vec2, b: Vec2) {
    let y = GROUND;
    for up in [0.15, 1.1] {
        s.rod(DARK, point(a, y + up), point(b, y + up), 0.035);
    }
    if s.near() {
        let n = (a.distance(b) / if s.full() { 0.5 } else { 1.6 }).ceil() as usize;
        for i in 0..n {
            let p = point(a.lerp(b, i as f32 / n as f32), y);
            s.rod(DARK, p, p + 1.15 * Vec3::Y, 0.02);
        }
    }
}

/// The Heckscher Building: four low ranges of brick round a court, under steep hipped roofs.
fn house(s: &mut Site) {
    let y = GROUND;
    s.placed(Vec2::new(-17., 38.6), 0.385, |s| {
        for line in [
            [[-9., -6.2], [9., -6.2]],
            [[-9., 6.2], [9., 6.2]],
            [[-6.2, -3.], [-6.2, 3.]],
            [[6.2, -3.], [6.2, 3.]],
        ] {
            let range = Range {
                line: &line,
                half: 2.7,
                foot: 0.,
                eaves: y + 3.6,
                ridge: y + 6.4,
                over: 0.6,
            };
            range.draw(s, [(STONE, Finish::Brick), (TILES, Finish::RoofTile)]);
            range.windows(
                s,
                [[66, 84, 88], [226, 218, 200]],
                3.,
                [1.5, y + 1., y + 2.9],
                Head::Flat,
            );
        }
        for x in bays(17., 6) {
            s.block([226, 218, 200], [x, -9.8, 0.3, 0.3], 0., y + 3.1);
        }
        s.with_finish(Finish::RoofTile, |s| {
            s.block(TILES, [0., -9.3, 18.4, 1.8], y + 3.1, y + 3.35)
        });
    });
}

/// A frame of steel pipe with four swings.
fn swing(s: &mut Site, at: Vec2) {
    let (seat, wardrobe) = if s.phase == Some("steel") {
        (Seat::Plank, Wardrobe::Old)
    } else {
        (Seat::Belt, Wardrobe::New)
    };
    let y = GROUND;
    let top = y + 3.;
    for x in [-3.6, 3.6] {
        for z in [-1.1, 1.1] {
            s.beam(
                STEEL,
                Vec3::new(at.x + x, y, at.y + z),
                Vec3::new(at.x + x, top, at.y),
                0.05,
            );
        }
    }
    s.beam(
        STEEL,
        Vec3::new(at.x - 3.6, top, at.y),
        Vec3::new(at.x + 3.6, top, at.y),
        0.05,
    );
    for (i, x) in [-2.7, -0.9, 0.9, 2.7].into_iter().enumerate() {
        s.m.swings.push(Swing {
            pivot: Vec3::new(at.x + x, top, at.y),
            yaw: 0.,
            drop_m: 2.45,
            seat,
            wardrobe,
            skins: Skins::EVERYONE,
            seed: (at.x.abs() * 40. + at.y.abs()) as u64 + 1_000 * i as u64,
        });
    }
}

/// A chute from `from` (its high end) down to `to`, with a ladder behind.
fn slide(s: &mut Site, from: Vec3, to: Vec3, ladder: bool) {
    let across = (to - from).with_y(0.).normalize().cross(Vec3::Y) * 0.32;
    let quad = [from - across, to - across, to + across, from + across];
    face(s.m.part([198, 204, 208]), &quad, Vec3::Y);
    face(s.m.part(STEEL), &quad, Vec3::NEG_Y);
    for side in [-1., 1.] {
        let lift = across * side + 0.12 * Vec3::Y;
        s.beam(STEEL, from + lift, to + lift, 0.06);
    }
    if ladder {
        let foot = from - (to - from).with_y(0.).normalize() * 0.9;
        for side in [-1., 1.] {
            s.rod(
                STEEL,
                foot.with_y(GROUND) + across * side,
                from + across * side + 0.8 * Vec3::Y,
                0.04,
            );
        }
        let n = (from.y / 0.35) as usize;
        for i in 1..n {
            let p = foot.with_y(GROUND).lerp(from, i as f32 / n as f32);
            s.rod(STEEL, p - across, p + across, 0.025);
        }
    }
}

fn steel(s: &mut Site) {
    let y = GROUND;
    for (i, z) in [-16., -8., 0.].into_iter().enumerate() {
        let high = 2.4 + 0.4 * i as f32;
        slide(
            s,
            Vec3::new(4., y + high, z),
            Vec3::new(4. + 1.9 * high, y + 0.4, z),
            true,
        );
    }
    // The climbing frame.
    for a in 0..5 {
        for b in 0..5 {
            let p = Vec3::new(20. + 1.1 * a as f32, y, -14. + 1.1 * b as f32);
            s.rod(STEEL, p, p + 2.6 * Vec3::Y, 0.03);
            for k in 1..=3 {
                let q = p + 0.85 * k as f32 * Vec3::Y;
                if a < 4 {
                    s.rod(STEEL, q, q + 1.1 * Vec3::X, 0.025);
                }
                if b < 4 {
                    s.rod(STEEL, q, q + 1.1 * Vec3::Z, 0.025);
                }
            }
        }
    }
    s.m.collide(Vec3::new(22.2, y + 1.3, -11.8), Vec3::new(4.4, 2.6, 4.4));
    // Seesaws, the sandpit and the wading pool.
    for x in [-14., -11., -8.] {
        let tilt = if x < -12. { 0.42 } else { -0.42 };
        let [a, b] = [-1., 1.].map(|k| Vec3::new(x, y + 0.55 + k * tilt, -14. + 1.9 * k));
        s.beam([150, 74, 58], a, b, 0.09);
        s.block(STEEL, [x, -14., 0.5, 0.2], 0., y + 0.5);
    }
    s.block([140, 120, 96], [-10., -3., 11., 8.], 0., y + 0.3);
    s.block(SAND, [-10., -3., 10.4, 7.4], y, y + 0.34);
    let at = Vec2::new(26., 10.);
    s.ring([170, 164, 152], at, [7.6, 8.2], 0., y + 0.3);
    let finish = s.m.set_finish(Finish::Pond);
    s.ring([96, 140, 148], at, [0., 7.7], y, y + 0.2);
    s.m.set_finish(finish);
}

/// Hills of setts with their heads cut flat, a tower, and bridges of concrete from one to another.
fn adventure(s: &mut Site) {
    let y = GROUND;
    let hills: [([f32; 2], f32, f32); 4] = [
        ([-12., -23.], 6.6, 2.5),
        ([3.5, -23.5], 7.2, 2.5),
        ([14.5, -15.], 5.6, 2.2),
        ([-20., -12.], 5., 1.9),
    ];
    s.block(SAND, [-3., -14., 20., 10.], 0., y + 0.1);
    for (at, r, high) in hills {
        s.with_finish(Finish::Stone, |s| {
            s.turn(
                SETTS,
                at,
                &[
                    (r, y),
                    (0.72 * r, y + 0.45 * high),
                    (0.42 * r, y + high),
                    (0., y + high + 0.02),
                ],
            );
        });
        let top = y + high;
        s.with_finish(Finish::Stone, |s| {
            s.ring(
                CONCRETE,
                Vec2::from(at),
                [0.36 * r, 0.42 * r],
                top,
                top + 0.25,
            );
        });
        if s.near() {
            // Foothold courses that stand out of the slope.
            for k in 0..4 {
                let share = 0.16 + 0.17 * k as f32;
                let out = r * (1. - 0.58 * share / 0.84) - 0.25;
                let a = 2.2 + at[0];
                s.arc(
                    [112, 106, 98],
                    Vec2::from(at),
                    [out - 0.15, 0.3],
                    [a, a + 0.8],
                    6,
                    [y, y + share * high + 0.25],
                );
            }
        }
    }
    bridge(s, [-9.4, -23.1], [0.7, -23.4], y + 2.5);
    bridge(s, [5.8, -21.7], [12.6, -16.4], y + 2.35);
    bridge(s, [-14., -21.], [-18.5, -13.6], y + 2.2);
    // The round lookout.
    let tower = Vec2::new(6., -30.2);
    s.with_finish(Finish::Stone, |s| {
        s.ring(CONCRETE, tower, [0., 2.6], 0., y + 2.6);
        s.ring(CONCRETE, tower, [2.3, 2.6], y + 2.6, y + 3.5);
    });
    slide(
        s,
        Vec3::new(3.5, y + 2.5, -20.6),
        Vec3::new(3.5, y + 0.4, -15.4),
        false,
    );
    slide(
        s,
        Vec3::new(-12., y + 2.5, -20.4),
        Vec3::new(-12., y + 0.4, -15.2),
        false,
    );
    slide(
        s,
        Vec3::new(16.6, y + 2.2, -13.6),
        Vec3::new(20.6, y + 0.4, -10.8),
        false,
    );
    if s.near() {
        for (i, (at, up)) in [
            ([-11.4, -23.], 2.5),
            ([-5., -23.6], 2.65),
            ([4.2, -24.], 2.5),
            ([6.4, -30.], 2.6),
            ([14.2, -15.4], 2.2),
        ]
        .into_iter()
        .enumerate()
        {
            child(s, Vec2::from(at), y + up, i + 2);
        }
    }
}

fn bridge(s: &mut Site, a: [f32; 2], b: [f32; 2], up: f32) {
    let line = [Vec2::from(a), Vec2::from(b)];
    s.with_finish(Finish::Stone, |s| {
        s.strip(CONCRETE, line, [up - 0.5, up], 2.2)
    });
    let side = (line[1] - line[0]).normalize().perp();
    let mid = 0.5 * (line[0] + line[1]);
    s.block(CONCRETE, [mid.x, mid.y, 0.6, 0.6], 0., up - 0.4);
    for out in [-1., 1.] {
        let [p, q] = line.map(|p| p + side * out);
        s.beam(DARK, point(p, up + 0.95), point(q, up + 0.95), 0.04);
        let n = s.steps(16, 6, 3);
        for i in 0..=n {
            let r = point(p.lerp(q, i as f32 / n as f32), up);
            s.rod(DARK, r, r + 0.95 * Vec3::Y, 0.02);
        }
    }
}

/// The sprays and soft ground of 2006.
fn water(s: &mut Site) {
    let y = GROUND;
    s.ring(RUBBER, Vec2::new(24., 8.), [0., 8.5], 0., y + 0.09);
    s.ring(RED_RUBBER, Vec2::new(24., 28.), [0., 8.], 0., y + 0.09);
    s.block(RUBBER, [-36., -15.5, 11., 16.], 0., y + 0.08);
    for k in 0..7 {
        let at = Vec2::new(24., 8.) + radial(k, 7) * 4.6;
        s.roundel(
            SPRAY,
            at.into(),
            &[
                (0.05, y + 0.1),
                (0.1, y + 1.4),
                (0.2, y + 1.9),
                (0., y + 2.1),
            ],
        );
    }
    // A frame of bright steel with nets and a double slide.
    for (x, z) in [(21., 25.), (21., 30.), (26., 25.), (26., 30.)] {
        s.beam(
            [64, 108, 160],
            Vec3::new(x, y, z),
            Vec3::new(x, y + 4., z),
            0.08,
        );
    }
    s.block([196, 164, 72], [23.5, 27.5, 5., 5.], y + 1.7, y + 1.85);
    s.with_finish(Finish::PaintedSteel, |s| {
        s.taper(
            [190, 72, 58],
            [23.5, 27.5, 5.8, 5.8],
            y + 4.,
            y + 5.4,
            [0.2, 0.2],
        )
    });
    slide(
        s,
        Vec3::new(26., y + 1.85, 26.6),
        Vec3::new(30.4, y + 0.4, 26.6),
        false,
    );
    slide(
        s,
        Vec3::new(26., y + 1.85, 28.6),
        Vec3::new(30.4, y + 0.4, 28.6),
        false,
    );
}

//! Naryn-Kala, the citadel over Derbent, where the Sasanian kings shut the narrow way between the
//! Caucasus and the Caspian. Two long walls ran down from here through the town and into the sea.
//!
//! `+x` is east, `+z` south. The walls stand on the ground as the land draws it.
use super::derbent_lie::LIE;
use super::*;

const SHELL: Colour = [196, 170, 124];
const SHELL_DARK: Colour = [166, 142, 102];
const TILES: Colour = [160, 92, 66];
/// The wall's corners by the map, from the north-east, against the clock.
const WALL: [[f32; 2]; 38] = [
    [62.9, -103.7],
    [57.8, -112.5],
    [42.6, -124.7],
    [35.9, -134.6],
    [30.9, -127.],
    [12.8, -124.4],
    [-24.2, -110.7],
    [-46.2, -104.6],
    [-63.4, -98.1],
    [-71.6, -79.4],
    [-77., -52.6],
    [-83., -19.1],
    [-88.5, 23.7],
    [-91.4, 34.1],
    [-68.6, 29.],
    [-67.1, 38.4],
    [-58.4, 39.8],
    [-65.2, 49.3],
    [-56.6, 48.],
    [-49.9, 86.],
    [-43.4, 127.9],
    [-46.3, 135.5],
    [-41., 133.7],
    [-19., 122.5],
    [-12.6, 128.7],
    [-3., 110.4],
    [10.3, 110.3],
    [19.3, 95.5],
    [37.7, 59.],
    [44.1, 44.],
    [52.3, 33.4],
    [66.1, 24.2],
    [80.2, 21.2],
    [86.7, -32.6],
    [91.5, -33.6],
    [86.1, -51.1],
    [79.1, -57.2],
    [70., -80.],
];

pub(super) fn citadel(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    let high = if stage == "yazdegerd" { 5. } else { 12. };
    let line = WALL.map(Vec2::from);
    let clay = if stage == "yazdegerd" { MUD } else { SHELL };
    s.with_finish(
        if stage == "yazdegerd" {
            Finish::Brick
        } else {
            Finish::Stone
        },
        |s| {
            for i in 0..line.len() {
                stretch(s, clay, line[i], line[(i + 1) % line.len()], high);
            }
            for i in [
                1, 3, 5, 6, 8, 10, 11, 13, 16, 19, 21, 24, 26, 28, 30, 32, 35,
            ] {
                let p = line[i];
                let y = LIE.at(p);
                let top = y + high + 2.4;
                if i % 2 == 0 {
                    s.block(clay, [p.x, p.y, 7.4, 7.4], y - 5., top);
                    s.teeth(clay, [p.x, p.y, 7.4, 7.4], top, 1.7);
                } else {
                    s.post(
                        clay,
                        p,
                        &[(4.2, y - 5.), (3.9, top), (3.9, top + 1.)],
                        s.steps(14, 10, 7),
                    );
                }
            }
            gate(s, clay, high);
            if stage != "yazdegerd" {
                inside(s, stage);
            }
        },
    );
    for i in 0..s.steps(24, 14, 6) {
        let p = Vec2::new(-46. + 90. * spread(i * 3), -80. + 130. * spread(i * 5 + 1));
        s.tree(p, LIE.at(p) - 0.2, 5. + 4. * spread(i));
    }
}

/// A stretch of wall that steps up and down with the ground.
fn stretch(s: &mut Site, c: Colour, a: Vec2, b: Vec2, high: f32) {
    let n = (a.distance(b) / 13.).ceil().max(1.) as usize;
    for i in 0..n {
        let p = a.lerp(b, i as f32 / n as f32);
        let q = a.lerp(b, (i + 1) as f32 / n as f32);
        let (u, v) = (LIE.at(p), LIE.at(q));
        rampart(
            s,
            c,
            [p, q],
            [u.min(v) - 4., 0.5 * (u + v) + high],
            3.4,
            1.3,
        );
    }
}

/// The east gate toward the town, between two towers.
fn gate(s: &mut Site, c: Colour, high: f32) {
    let p = Vec2::new(84., -6.);
    let y = LIE.at(p);
    s.placed(p, -0.5 * PI, |s| {
        s.block(c, [0., 0., 16., 6.], y - 4., y + high + 3.);
        s.teeth(c, [0., 0., 16., 6.], y + high + 3., 1.7);
        s.panel(SHELL_DARK, Vec2::new(0., 3.), Vec2::Y, [6., 7.4], y - 0.6);
        s.panel(NIGHT, Vec2::new(0., 3.1), Vec2::Y, [3.6, 5.2], y - 0.6);
        for x in [-7.4, 7.4] {
            s.post(
                c,
                Vec2::new(x, 3.),
                &[(3., y - 4.), (2.7, y + high + 4.4)],
                s.steps(14, 10, 7),
            );
        }
    });
}

/// The baths with their domes, the buried cross of stone, the khan's palace and a guardhouse.
fn inside(s: &mut Site, stage: &str) {
    let p = Vec2::new(10., 24.);
    let y = LIE.at(p);
    s.block(SHELL_DARK, [p.x, p.y, 22., 14.], y - 3., y + 2.6);
    for i in 0..6 {
        let q = p + Vec2::new(-7. + 7. * (i % 3) as f32, -3.4 + 6.8 * (i / 3) as f32);
        s.cupola(SHELL, q, y + 2.6, 2.7, 2.2);
    }
    // Only the roof of the cross-shaped hall shows, thought to be a church or a water tank.
    let p = Vec2::new(-34., -36.);
    let y = LIE.at(p);
    for turn in [0., 0.5 * PI] {
        s.placed(p, turn, |s| {
            s.block(SHELL_DARK, [0., 0., 16., 5.6], y - 3., y + 1.)
        });
    }
    s.cupola(SHELL, p, y + 1., 2.8, 2.4);
    let p = Vec2::new(-40., 6.);
    let y = LIE.at(p);
    let rooms: [[f32; 4]; 5] = [
        [0., 0., 13., 10.],
        [14., 0., 12., 10.],
        [0., 13., 13., 13.],
        [15., 15., 14., 15.],
        [-12., 4., 9., 16.],
    ];
    let khan = stage == "khan";
    for (i, [x, z, l, w]) in rooms.into_iter().enumerate() {
        let at = [p.x + x, p.y + z, l, w];
        let top = if khan {
            y + 6.
        } else {
            y + 1.4 + 2.8 * spread(i * 3)
        };
        if khan {
            s.block(SHELL, at, y - 3., top);
            hip(s, TILES, at, top, 2.4);
        } else {
            s.room(
                SHELL,
                at,
                1.,
                [y - 3., top],
                [[2., 7.], [2., 7.], [0.; 2], [2., 7.]],
            );
        }
    }
    if stage != "now" {
        return;
    }
    let p = Vec2::new(46., -34.);
    let y = LIE.at(p);
    s.block(SHELL, [p.x, p.y, 20., 11.], y - 3., y + 5.);
    hip(s, TILES, [p.x, p.y, 20., 11.], y + 5., 2.4);
    for i in 0..5 {
        let x = p.x - 8. + 4. * i as f32;
        s.panel(NIGHT, Vec2::new(x, p.y + 5.5), Vec2::Y, [1.2, 2.4], y + 1.4);
    }
}

//! Arslantepe, the lion hill: a temple, one of the first palaces anywhere, a king's gate with
//! lions, and the roof that covers the palace's mud walls today.
use super::*;

const MUD: Colour = [188, 160, 118];
const PLASTER: Colour = [222, 208, 180];

/// Mud-brick rooms: walls between points on a grid, `[x0, z0, x1, z1]`.
const ROOMS: [[f32; 4]; 30] = [
    // The corridor down the middle, with its painted walls.
    [-3., -21., -3., 18.],
    [1.5, -21., 1.5, 18.],
    [-3., -21., 1.5, -21.],
    // Storerooms to the west.
    [-14., -4., -3., -4.],
    [-14., 3., -3., 3.],
    [-14., 10., -3., 10.],
    [-14., -4., -14., 18.],
    [-14., 18., -3., 18.],
    [-8.5, -4., -8.5, 3.],
    // Temple B.
    [-22., -20., -3., -20.],
    [-22., -9., -3., -9.],
    [-22., -20., -22., -9.],
    [-9., -20., -9., -9.],
    [-9., -14.5, -3., -14.5],
    // The court and the hall where the king sat.
    [1.5, -14., 16., -14.],
    [16., -21., 16., 8.],
    [1.5, 8., 16., 8.],
    [16., -8., 25., -8.],
    [25., -8., 25., 4.],
    [16., 4., 25., 4.],
    // Temple A, higher up on the north-east.
    [8., 12., 25., 12.],
    [8., 20., 25., 20.],
    [8., 12., 8., 20.],
    [25., 12., 25., 20.],
    [13.5, 12., 13.5, 20.],
    [1.5, 18., 8., 18.],
    [16., -21., 1.5, -21.],
    [-22., -9., -22., 3.],
    [-22., 3., -14., 3.],
    [-18., -9., -18., 3.],
];

/// The palace's walls standing to about `high`, with the doorways left in.
fn walls(s: &mut Site, high: f32, ragged: f32) {
    s.with_finish(Finish::Plaster, |s| {
        for (i, [x0, z0, x1, z1]) in ROOMS.into_iter().enumerate() {
            let (a, b) = (Vec2::new(x0, z0), Vec2::new(x1, z1));
            let long = (b - a).length();
            let way = (b - a) / long;
            let door = (0.3 + 0.4 * spread(i + 11)) * long;
            let c = if i < 3 { PLASTER } else { MUD };
            let spans = [(0., door - 0.6), (door + 0.6, long)];
            for (k, (from, to)) in spans.into_iter().enumerate() {
                let n = if ragged > 0. { s.steps(3, 2, 1) } else { 1 };
                for j in 0..n {
                    let at = |j: usize| a + way * (from + (to - from) * j as f32 / n as f32);
                    let (p, q) = (at(j), at(j + 1));
                    let mid = (p + q) * 0.5;
                    let size = (q - p).abs() + way.perp().abs() * 1.2 + way.abs() * 0.6;
                    let h = high - ragged * spread(i * 7 + k * 3 + j);
                    s.block(c, [mid.x, mid.y, size.x, size.y], 0., h);
                }
            }
        }
    });
    // Red and black figures painted by the doors, thought to show a ruler.
    for (z, c) in [(-15., PAINT_RED), (-2., PAINT_RED), (9., DARK)] {
        s.block(c, [1.5 - 0.62, z, 0.06, 1.2], 1., 1.9);
    }
}

pub(super) fn palace(s: &mut Site) {
    if s.phase == Some("mound") {
        let n = s.steps(28, 18, 10);
        for (half, top) in [([29., 23.], 0.7), ([24., 18.], 1.5), ([16., 11.], 2.1)] {
            let line: Vec<_> = (0..n).map(|i| radial(i, n) * Vec2::from(half)).collect();
            s.polygon(SCRUB, &line, 0., top);
        }
        return;
    }
    s.block(EARTH, [1.5, 0., 57., 46.], 0., 0.62);
    match s.phase {
        Some("temple") => {
            // A long hall with a platform and rows of small rooms each side.
            s.with_finish(Finish::Plaster, |s| {
                s.block(PLASTER, [0., 0., 27., 22.], 0., 1.1);
                for z in [-1., 1.] {
                    s.block(PLASTER, [0., z * 4.1, 21., 1.2], 1.1, 7.4);
                    s.block(PLASTER, [0., z * 9.4, 21., 1.1], 1.1, 5.2);
                    for x in [-10., -5., 0., 5., 10.] {
                        s.block(PLASTER, [x, z * 6.8, 1., 5.4], 1.1, 5.2);
                    }
                    s.block(ROOF, [0., z * 6.9, 21.8, 6.4], 5.2, 5.8);
                    // Stepped niches along the hall's walls.
                    for x in [-7.5, -2.5, 2.5, 7.5] {
                        s.block(PAINT_RED, [x, z * 4.74, 1.5, 0.1], 6., 7.);
                    }
                }
                s.block(PLASTER, [-10., 0., 1.2, 7.], 1.1, 7.4);
                for z in [-2.6, 2.6] {
                    s.block(PLASTER, [10., z, 1.2, 2.6], 1.1, 7.4);
                }
                s.block(ROOF, [0., 0., 22., 9.8], 7.4, 8.1);
                s.block(PLASTER, [-1., 0., 6., 3.], 1.1, 1.6);
            });
        }
        Some("palace") => {
            walls(s, 4.2, 0.);
            // Flat roofs of beams and mud over the rooms, the court left open.
            for (at, y) in [
                ([-0.75, -1.5, 5.8, 40.], 4.2),
                ([-8.6, 7., 12.2, 23.], 4.6),
                ([-12.6, -14.5, 20., 12.], 5.4),
                ([-18., -3., 9.2, 12.8], 4.21),
                ([20.6, -2., 10., 13.], 5.),
                ([16.6, 16., 18.2, 9.2], 5.8),
                ([8.8, -17.5, 15.8, 8.2], 4.3),
            ] {
                s.with_finish(Finish::Plaster, |s| s.block(ROOF, at, 4.19, y + 0.5));
            }
        }
        Some("gate") => {
            // The gate of a Neo-Hittite town: carved slabs, two lions, and a king in stone.
            s.with_finish(Finish::Plaster, |s| {
                for z in [-1., 1.] {
                    s.block(MUD, [0., z * 6.4, 11., 6.8], 0., 8.6);
                    s.block(MUD, [-1., z * 16., 5., 12.6], 0., 6.4);
                    for i in 0..5 {
                        s.block(MUD, [-4.4 + 2.2 * i as f32, z * 6.4, 1.1, 6.8], 8.6, 9.4);
                    }
                }
                s.block(MUD, [0., 0., 5., 6.2], 5.8, 7.4);
            });
            s.with_finish(Finish::Stone, |s| {
                for z in [-1., 1.] {
                    s.block(RUBBLE, [0.4, z * 3.05, 11.4, 0.4], 0., 1.9);
                    // Lions, half out of their blocks.
                    let at = Vec3::new(5.6, 0.6, z * 3.6);
                    s.block(ASHLAR, [5.2, at.z, 2.6, 1.], 0., 1.7);
                    s.block(ASHLAR, [6.7, at.z, 0.9, 0.95], 1.1, 2.1);
                    for dz in [-0.3, 0.3] {
                        s.block(ASHLAR, [6.5, at.z + dz, 0.35, 0.35], 0., 1.1);
                    }
                    s.block(DARK, [7.16, at.z, 0.04, 0.6], 1.25, 1.45);
                }
                s.block(RUBBLE, [6., 0., 12., 5.6], 0., 0.66);
                // King Tarhunza's statue, a little over 3 m high.
                s.block(ASHLAR, [11., 7., 1.4, 1.4], 0., 0.7);
            });
            s.figure(ASHLAR, Vec2::new(11., 7.), 0.7, 3.2);
        }
        Some("roofed") => {
            walls(s, 2.6, 0.9);
            shelter(s);
        }
        _ => walls(s, 2.6, 1.1),
    }
}

/// A light roof on steel posts, in long slopes of sand-coloured panels.
fn shelter(s: &mut Site) {
    const PANEL: Colour = [206, 188, 152];
    for i in 0..5 {
        for k in 0..4 {
            let p = Vec2::new(-24. + 12.5 * i as f32, -20. + 13.3 * k as f32);
            s.beam(METAL, point(p, 0.), point(p, 6.6), 0.13);
        }
    }
    for k in 0..3 {
        let z = -13.4 + 13.4 * k as f32;
        let y = 6.4 + 0.5 * k as f32;
        s.loft(
            PANEL,
            Vec3::new(1.4, y, z),
            Vec3::new(1.4, y + 0.3, z),
            Vec2::new(56., 14.2),
        );
        s.block(METAL, [1.4, z - 6.8, 56., 0.2], y - 0.5, y);
    }
    for z in [-20.6, 20.6] {
        s.block(PANEL, [1.4, z, 55., 0.12], 3.4, 6.4);
    }
}

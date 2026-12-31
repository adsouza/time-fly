//! Cora Coralina's house at Goiás, by the bridge. She made sweets, and she was 75 when her first book came
//! out. `+z` is the river.
use super::*;

const ADOBE: Colour = [240, 236, 224];
const GREEN: Colour = [76, 124, 96];
const RIVER: f32 = 24.;

pub(super) fn house(s: &mut Site) {
    let phase = s.phase.unwrap_or("mended");
    s.block([170, 156, 136], [0., -13., 62., 7.], 0., 0.63);
    river(s);
    // An L, low, with a big roof.
    s.block(ADOBE, [2., 0., 22., 12.], 0., 4.4);
    s.hipped(TILES, [2., 0., 24.6, 14.6], [4.2, 7.4]);
    s.block(ADOBE, [-4., 10., 10., 9.], 0., 3.8);
    s.hipped(TILES, [-4., 10., 12., 11.], [3.7, 6.2]);
    for i in 0..6 {
        let x = -6.6 + 3.5 * i as f32;
        let door = i == 2;
        sash(
            s,
            GREEN,
            Vec3::new(x, if door { 0.6 } else { 1.4 }, -6.03),
            Vec2::NEG_Y,
            [1.3, if door { 2.7 } else { 1.8 }],
        );
    }
    for i in 0..3 {
        sash(
            s,
            GREEN,
            Vec3::new(-7. + 3. * i as f32, 1.3, 14.53),
            Vec2::Y,
            [1.1, 1.6],
        );
        sash(
            s,
            GREEN,
            Vec3::new(13.03, 1.4, -3.6 + 3.4 * i as f32),
            Vec2::X,
            [1.1, 1.7],
        );
    }
    s.block(tone(GREEN, 10), [2., 0., 22.2, 12.2], 0., 0.8);
    for i in 0..3 {
        s.tree(Vec2::new(6. + 5. * i as f32, 13. + (i % 2) as f32), 0., 5.6);
    }
    let boards = if phase == "gold" {
        [118, 86, 60]
    } else {
        [150, 112, 78]
    };
    bridge(s, boards);
    match phase {
        "gold" => {
            // Somebody's always standing in it with a pan.
            for x in [-20., -12., 22., 26.] {
                s.figure([196, 150, 106], Vec2::new(x, RIVER + 1.), 0.6, 1.3);
                s.post(
                    [112, 96, 80],
                    Vec2::new(x + 0.6, RIVER + 1.4),
                    &[(0.1, 1.), (0.4, 1.15), (0., 1.16)],
                    8,
                );
            }
            folk(
                s,
                &[(-6., -13.), (-5., -12.), (14., -14.), (24., -12.)],
                0.63,
            );
        }
        "sweets" => {
            // Sweets on the windowsill.
            for i in 0..4 {
                s.block(
                    [[214, 132, 70], [160, 84, 60], [226, 188, 94]][i % 3],
                    [-3.4 + 0.7 * i as f32, -6.4, 0.5, 0.4],
                    1.4,
                    1.7,
                );
            }
            s.block(OAK, [-2.4, -6.4, 3.4, 0.6], 1.2, 1.4);
            folk(s, &[(-4., -8.), (-3., -8.), (12., -13.)], 0.63);
        }
        _ => {
            s.block([128, 118, 110], [16., -9., 0.5, 1.8], 0., 2.2);
            pane(
                s,
                [92, 128, 160],
                Vec3::new(16.28, 1.6, -9.),
                Vec2::X,
                [1.6, 0.16],
            );
            folk(
                s,
                &[
                    (-4., -12.),
                    (-3., -13.),
                    (18., -9.),
                    (24., -13.),
                    (-20., -12.),
                ],
                0.63,
            );
        }
    }
}

/// The Rio Vermelho, between stone walls. It's small. It's usually small.
fn river(s: &mut Site) {
    s.block(WATER, [0., RIVER, 62., 10.], 0., 0.62);
    for side in [-1., 1.] {
        s.block([146, 134, 120], [0., RIVER + 5.6 * side, 62., 1.2], 0., 1.8);
    }
    for i in 0..s.steps(22, 12, 5) {
        let x = -29. + 58. * ((i * 13 % 22) as f32 / 22.);
        s.boulder(
            [134, 126, 116],
            Vec2::new(x, RIVER - 3.4 + 1.7 * (i % 5) as f32),
            0.3,
            0.5 + 0.12 * (i % 3) as f32,
        );
    }
}

fn bridge(s: &mut Site, c: Colour) {
    let x = 21.;
    s.block(c, [x, RIVER, 5., 14.], 1.8, 2.2);
    for side in [-1., 1.] {
        let q = x + 2.3 * side;
        s.beam(
            c,
            Vec3::new(q, 3.3, RIVER - 7.),
            Vec3::new(q, 3.3, RIVER + 7.),
            0.11,
        );
        for i in 0..6 {
            s.beam(
                c,
                Vec3::new(q, 2.1, RIVER - 7. + 2.8 * i as f32),
                Vec3::new(q, 3.3, RIVER - 7. + 2.8 * i as f32),
                0.1,
            );
        }
    }
    s.block([146, 134, 120], [x, RIVER, 5., 1.6], 0., 1.9);
    // A cross at the end, on a stone.
    s.block([146, 134, 120], [x - 6., RIVER - 9., 1.8, 1.8], 0., 2.4);
    cross(s, Vec2::new(x - 6., RIVER - 9.), 2.3, 3.);
    s.block([170, 156, 136], [x, RIVER - 18., 5., 23.], 0., 0.64);
}

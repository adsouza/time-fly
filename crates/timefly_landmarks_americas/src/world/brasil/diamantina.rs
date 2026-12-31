//! The bridge at Diamantina. It goes from one house to the other over the street, with a roof and windows,
//! so that nobody could see the girls going across. `z` runs along the street.
use super::*;

const BLUE: Colour = [66, 112, 172];

pub(super) fn bridge(s: &mut Site) {
    let phase = s.phase.unwrap_or("stones");
    s.block([164, 154, 142], [0., 0., 8., 46.], 0., 0.63);
    s.placed(Vec2::new(12., 0.), 0.5 * PI, |s| {
        town_house(s, [WHITE, BLUE], [0., 0., 24., 15.], 2, 7)
    });
    if phase == "diamonds" {
        s.block([150, 126, 98], [-11., 0., 12., 20.], 0., 0.64);
        for i in 0..5 {
            s.beam(
                OAK,
                Vec3::new(-5.6, 0., -9. + 4.5 * i as f32),
                Vec3::new(-5.6, 1.5, -9. + 4.5 * i as f32),
                0.09,
            );
        }
        s.beam(
            OAK,
            Vec3::new(-5.6, 1.4, -9.),
            Vec3::new(-5.6, 1.4, 9.),
            0.07,
        );
        for (x, z) in [(-14., -5.), (-13., 6.)] {
            s.tree(Vec2::new(x, z), 0.6, 6.);
        }
    } else {
        s.placed(Vec2::new(-12., 0.), 0.5 * PI, |s| {
            town_house(s, [WHITE, BLUE], [0., 0., 21., 15.], 2, 6)
        });
        // The bridge itself, blue wood on two beams.
        let y = 4.5;
        s.block(OAK, [0., 1., 9.2, 3.4], y - 0.5, y);
        s.block(WHITE, [0., 1., 9.2, 3.], y, y + 3.1);
        s.ridged(TILES, [0., 1., 9.4, 4.2], y + 3., 1.2);
        for side in [-1., 1.] {
            let v = Vec2::new(0., side);
            let f = 1. + 1.53 * side;
            pane(s, BLUE, Vec3::new(0., y, f), v, [9., 1.2]);
            for i in 0..5 {
                let x = -3.4 + 1.7 * i as f32;
                sash(s, BLUE, Vec3::new(x, y + 1.4, f), v, [1.05, 1.3]);
                if s.near() {
                    // Lattice, for looking out and not in.
                    for k in 0..3 {
                        pane(
                            s,
                            BLUE,
                            Vec3::new(x, y + 1.6 + 0.4 * k as f32, f + 0.1 * side),
                            v,
                            [1.05, 0.07],
                        );
                    }
                }
            }
            for x in [-3.8, 3.8] {
                s.beam(
                    BLUE,
                    Vec3::new(x, y - 2.2, 1. + 1.2 * side),
                    Vec3::new(0.62 * x, y - 0.4, 1. + 1.2 * side),
                    0.16,
                );
            }
        }
    }
    match phase {
        "diamonds" => folk(s, &[(0., -6.), (1., -5.), (-1., 8.), (2., 14.)], 0.63),
        "nuns" => {
            let all: Vec<(f32, f32)> = (0..12)
                .map(|i| (-1.2 + 1.3 * (i % 2) as f32, -17. + 1.5 * (i / 2) as f32))
                .collect();
            folk(s, &all, 0.63);
            s.figure([46, 46, 54], Vec2::new(-0.4, -19.), 0.63, 1.8);
        }
        _ => {
            for i in 0..5 {
                s.boulder(
                    [[128, 116, 104], [168, 142, 118], [104, 120, 116]][i % 3],
                    Vec2::new(-3., 12. + 1.7 * i as f32),
                    0.5,
                    0.7,
                );
            }
            folk(s, &[(0., -8.), (1., -7.), (1., 10.), (2., -16.)], 0.63);
        }
    }
}

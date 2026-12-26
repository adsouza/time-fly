//! The Maison Carrée at Nîmes. `+x` runs north, out of its front.
use super::*;

/// The podium's top, and the columns' height with their foot and capital.
const PODIUM: f32 = 2.85;
const COLUMN: [f32; 2] = [0.45, 8.96];
const STONE: Colour = [222, 212, 188];
/// The podium's ends and width.
const ENDS: [f32; 2] = [-15.9, 10.5];
const WIDE: f32 = 13.54;

pub(super) fn temple(s: &mut Site) {
    let house = s.phase == Some("house");
    let head = PODIUM + COLUMN[1];
    let eaves = head + 2.2;
    let long = ENDS[1] - ENDS[0];
    let mid = 0.5 * (ENDS[0] + ENDS[1]);
    s.with_finish(Finish::Stone, |s| {
        s.block(STONE, [mid, 0., long, WIDE], 0., PODIUM);
        s.block(STONE, [mid, 0., long + 0.5, WIDE + 0.5], 0., 0.64);
        s.block(STONE, [mid, 0., long + 0.4, WIDE + 0.4], 2.5, 2.75);
        for side in [-1., 1.] {
            s.block(STONE, [13.2, side * 6.9, 5.4, 1.1], 0., PODIUM - 0.1);
        }
        s.climb(
            PATCH,
            Vec3::new(15.7, 0., 0.),
            Vec3::new(ENDS[1], PODIUM, 0.),
            12.6,
            0.,
        );
        // The room behind the porch, its walls between the columns.
        s.room(
            STONE,
            [-5.75, 0., 18.3, 11.4],
            0.8,
            [PODIUM, head],
            [NONE, [3.3, 6.9], NONE, NONE],
        );
        s.block(STONE, [mid, 0., long - 0.6, WIDE - 0.7], head, eaves - 0.5);
        s.block(STONE, [mid, 0., long + 0.6, WIDE + 0.5], eaves - 0.5, eaves);
        // A frieze of leaves in scrolls.
        if s.near() {
            for side in [-1., 1.] {
                let z = side * (0.5 * (WIDE - 0.7) + 0.02);
                s.block(PATCH, [mid, z, long - 0.9, 0.1], head + 0.8, head + 1.4);
            }
        }
        s.gable(STONE, [mid, 0., long, WIDE], eaves, 3.);
    });
    let step = |i: usize| ENDS[1] - 1.1 - 2.42 * i as f32;
    let across = 2.38;
    for i in 0..11 {
        for side in [-1., 1.] {
            let p = Vec2::new(step(i), side * 2.5 * across);
            s.order_column(STONE, Order::Corinthian, p, PODIUM, COLUMN, 1.);
        }
    }
    for k in 1..5 {
        let z = across * (k as f32 - 2.5);
        for x in [step(0), step(10)] {
            s.order_column(
                STONE,
                Order::Corinthian,
                Vec2::new(x, z),
                PODIUM,
                COLUMN,
                1.,
            );
        }
    }
    s.with_finish(Finish::RoofTile, |s| {
        let over = [mid, 0., long + 0.9, WIDE + 1.1];
        s.tiles(over, eaves, 3.);
    });
    // The bronze door, folded back.
    for side in [-1., 1.] {
        s.block(TIMBER, [4.2, side * 1.75, 1.7, 0.16], PODIUM, PODIUM + 6.8);
    }
    if house {
        // The porch walled up between its columns, with windows.
        let c = PLASTER;
        let x = step(0);
        s.gateway(
            c,
            Vec2::new(x, 0.),
            [PODIUM, head],
            [11.4, 0.4],
            &[[0., 1.4, 2.6]],
        );
        for side in [-1., 1.] {
            let z = side * 2.5 * across;
            s.block(c, [0.5 * (x + 3.4), z, x - 3.4, 0.4], PODIUM, head);
            for x in [step(1) + 1.2, step(2) + 1.2] {
                for y in [PODIUM + 1.4, PODIUM + 5.] {
                    s.block(DARK, [x, z + side * 0.2, 1., 0.12], y, y + 1.7);
                }
            }
        }
        for z in [-3.6, 3.6] {
            for y in [PODIUM + 1.4, PODIUM + 5.] {
                s.block(DARK, [x + 0.22, z, 0.12, 1.], y, y + 1.7);
            }
        }
    }
}

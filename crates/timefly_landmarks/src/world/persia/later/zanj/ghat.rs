//! Aapravasi Ghat in Port Louis. After slavery ended, nearly half a million people came from India to
//! cut cane, and this is where they landed: up fourteen steps from the boats into a yard with sheds.
//!
//! `+x` is east, `+z` south. The water is on the west side.
use super::*;

const STONE: Colour = [116, 110, 106];
const TRIM: Colour = [152, 146, 138];
const TILE: Colour = [152, 88, 66];
const BOARD: Colour = [164, 148, 124];
const YARD: Colour = [168, 156, 132];
const COVER: Colour = [196, 198, 194];

pub(super) fn depot(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    s.with_finish(Finish::Stone, |s| {
        s.block(STONE, [-2., -2., 38., 42.], 0., 1.5);
        s.block(YARD, [-1.4, -2., 36., 41.], 1.5, 1.6);
        steps(s);
        if stage != "first" {
            gateway(s, stage == "depot");
        }
        for (i, r) in [
            [9., -13., 14., 8.],
            [11., 6., 8., 15.],
            [-8., -17., 12., 6.],
        ]
        .into_iter()
        .enumerate()
        {
            building(s, r, stage, i);
        }
        quarters(s, stage != "now");
    });
    if stage == "now" {
        // A light roof on thin legs keeps the rain off the sheds' floors.
        for x in [5.4, 16.] {
            for z in [-1.4, 13.4] {
                s.rod(COVER, Vec3::new(x, 1.6, z), Vec3::new(x, 6., z), 0.12);
            }
        }
        s.block(COVER, [10.8, 6., 12.4, 17.], 6., 6.3);
        for i in 0..5 {
            s.tree(
                Vec2::new(21.5, -18. + 9. * i as f32),
                0.,
                6. + 3. * spread(i),
            );
        }
    } else {
        for i in 0..3 {
            s.rod(
                POLE,
                Vec3::new(-20.6, 0., -13. + 9. * i as f32),
                Vec3::new(-20.6, 2.3, -13. + 9. * i as f32),
                0.2,
            );
        }
    }
}

/// Fourteen steps up from the water: the ones everyone's great-grandmother climbed.
fn steps(s: &mut Site) {
    s.climb(
        TRIM,
        Vec3::new(-24., 0., 8.),
        Vec3::new(-19.8, 1.6, 8.),
        5.,
        0.,
    );
    for z in [5.2, 10.8] {
        s.block(TRIM, [-21.6, z, 4., 0.6], 0., 1.9);
    }
}

/// The stone gateway of 1865.
fn gateway(s: &mut Site, whole: bool) {
    let x = -15.;
    s.placed(Vec2::new(x, 8.), 0.5 * PI, |s| {
        s.block(STONE, [-4.4, 0., 5., 4.4], 1.6, 4.9);
        s.block(STONE, [4.4, 0., 5., 4.4], 1.6, 4.9);
        s.bay(TRIM, Vec2::ZERO, 1.6, [2.8, 4.3, 4.9], [1.1, 4.5], false);
        s.block(TRIM, [0., 0., 14.2, 4.8], 4.9, 5.2);
        if whole {
            s.taper(TILE, [0., 0., 14.6, 5.4], 5.2, 7.2, [11., 0.3]);
        }
    });
}

/// A long low house of black stone: roofed, or its walls worn down.
fn building(s: &mut Site, [x, z, l, w]: [f32; 4], stage: &str, i: usize) {
    let ruin = stage == "left" || stage == "now" && i > 0;
    if ruin {
        let (a, b, n, f) = (x - 0.5 * l, x + 0.5 * l, z - 0.5 * w, z + 0.5 * w);
        let line = [[a, f], [a, n], [b, n], [b, f], [x + 1., f]];
        for (k, p) in line.windows(2).enumerate() {
            let (p, q): (Vec2, Vec2) = (p[0].into(), p[1].into());
            for j in 0..4 {
                let at = |j: usize| p.lerp(q, j as f32 / 4.);
                segment(
                    &mut s.m,
                    STONE,
                    at(j),
                    at(j + 1),
                    1.6,
                    2.4 + 1.6 * spread(k * 5 + j + i),
                    0.6,
                );
            }
        }
        return;
    }
    s.block(if i == 2 { BOARD } else { STONE }, [x, z, l, w], 1.6, 4.9);
    let ridge = if l > w {
        [l - 0.6 * w, 0.3]
    } else {
        [0.3, w - 0.6 * l]
    };
    s.taper(TILE, [x, z, l + 0.9, w + 0.9], 4.9, 7.4, ridge);
    let n = (l / 2.8) as usize;
    for k in 0..n {
        let at = Vec3::new(
            x + l * ((k as f32 + 0.5) / n as f32 - 0.5),
            1.8,
            z + 0.5 * w,
        );
        pane(
            s,
            if k % 2 == 0 { DUSK } else { TRIM },
            at,
            Vec2::Y,
            [1.1, 2.1],
        );
    }
    let n = (w / 3.) as usize;
    for k in 0..n {
        let at = Vec3::new(
            x - 0.5 * l,
            1.8,
            z + w * ((k as f32 + 0.5) / n as f32 - 0.5),
        );
        pane(s, DUSK, at, Vec2::NEG_X, [1.1, 2.1]);
    }
}

/// Washrooms and the cooks' hearths along the south wall.
fn quarters(s: &mut Site, whole: bool) {
    let h = if whole { 3.6 } else { 2.2 };
    for k in 0..7 {
        let x = -16. + 3. * k as f32;
        s.block(TRIM, [x, 15.6, 0.4, 3.6], 1.6, h);
    }
    s.block(STONE, [-7., 17.5, 19., 0.5], 1.6, h + 0.3);
    if whole {
        s.block(TILE, [-7., 15.6, 19.4, 4.4], h + 0.3, h + 0.55);
    }
}

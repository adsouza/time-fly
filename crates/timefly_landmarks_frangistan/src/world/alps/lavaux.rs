//! The Marsens tower in the Dézaley, among the walls that monks began to build here in the 12th century so
//! that wine would grow on a cliff. `+x` runs down the slope to Lake Geneva. The hill is the game's ground.
use super::*;

const STONE: Colour = [184, 172, 146];
const WALLS: Colour = [168, 160, 142];
const EARTH: Colour = [142, 118, 88];
const VINE: Colour = [104, 140, 62];
/// Half as far as the terraces run to each side.
const HALF: f32 = 44.;
const STEP: f32 = 7.;
const FALL: f32 = 3.3;

pub(super) fn vineyard(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    terraces(s);
    s.with_finish(Finish::Stone, |s| {
        s.block(STONE, [0., 0., 11.4, 10.9], -6., 17.);
        s.block(STONE, [0., 0., 18., 20.], -9., LOW);
    });
    windows(s, phase);
    match phase {
        "tower" => {
            let [x, z] = [5.4, 5.1];
            let c = [
                Vec2::new(-x, -z),
                Vec2::new(x, -z),
                Vec2::new(x, z),
                Vec2::new(-x, z),
            ];
            for i in 0..4 {
                s.merlons(STONE, [c[i], c[(i + 1) % 4]], 17., 2.2, [1.2, 1.4, 0.7]);
            }
        }
        _ => {
            s.taper(TILES, [0., 0., 12.6, 12.1], 17., 23., [2.4, 0.3]);
            for (x, z) in [(5.7, 5.4), (5.7, -5.4)] {
                if phase == "now" {
                    let p = Vec2::new(x, z);
                    s.post(STONE, p, &[(0.4, 12.), (1.4, 13.4), (1.4, 18.)], 8);
                    s.steep(TILES, p, [1.8, 18., 22.], 8);
                }
            }
        }
    }
    if phase == "now" {
        // The vintner's house beside it.
        s.with_finish(Finish::Plaster, |s| {
            s.block(PLASTER, [-1., 14., 10., 12.], -6., 7.);
            s.ridged(TILES, [-1., 14., 11., 13.], 7., 4.);
            for z in bays(10., 3) {
                let at = Vec3::new(4.04, 1.4, 14. + z);
                s.square_pane(PANE, at, Vec2::X, [1.1, 1.6]);
                s.square_pane(PANE, at + Vec3::Y * 3.2, Vec2::X, [1.1, 1.5]);
            }
        });
        tree(s, Vec2::new(4., -15.), 8., 1);
    }
}

fn windows(s: &mut Site, phase: &str) {
    for (v, far) in [
        (Vec2::X, 5.74),
        (Vec2::NEG_X, 5.74),
        (Vec2::Y, 5.49),
        (Vec2::NEG_Y, 5.49),
    ] {
        for (i, y) in [2., 6., 10., 13.6].into_iter().enumerate() {
            let size = if phase == "tower" {
                [0.4, 1.4]
            } else {
                [1.3, 1.8]
            };
            let n = if phase == "tower" || i == 0 { 1 } else { 2 };
            for u in bays(8., n) {
                let at = point(v * far + v.perp() * u, y);
                s.square_pane(
                    [214, 202, 176],
                    at - Vec3::Y * 0.2,
                    v,
                    [size[0] + 0.5, size[1] + 0.4],
                );
                s.square_pane(PANE, at + point(v * 0.05, 0.), v, size);
            }
        }
    }
    let door = Vec3::new(-5.76, LOW, 0.);
    s.light(DARK, door, Vec2::NEG_X, [1.7, 2.6], false);
}

/// One strip of vines over another, each held by a dry stone wall as high as a house door and more.
fn terraces(s: &mut Site) {
    for i in -5..=9 {
        let x = STEP * i as f32;
        let y = -FALL * i as f32;
        for side in [-1., 1.] {
            // The tower's own yard takes the middle of three of the strips.
            let from = if (-1..=1).contains(&i) {
                if side > 0. { 21. } else { 11. }
            } else {
                0.
            };
            let z = side * 0.5 * (from + HALF);
            let wide = HALF - from;
            s.block(EARTH, [x, z, STEP, wide], y - 12., y + 0.62);
            let face = x + 0.5 * STEP;
            s.block(WALLS, [face, z, 0.7, wide], y - 12., y + 1.1);
            vines(s, [x, z, wide], y + 0.6);
        }
    }
    // Stairs run straight down through the walls.
    let [a, b] = [
        Vec3::new(-38., 5. * FALL + 1.4, -HALF - 1.2),
        Vec3::new(66., -9. * FALL - 1., -HALF - 1.2),
    ];
    s.climb(WALLS, b, a, 2., -45.);
}

fn vines(s: &mut Site, [x, z, wide]: [f32; 3], y: f32) {
    for dx in [-2., -0.4, 1.2] {
        s.block(VINE, [x + dx, z, 0.7, wide - 2.], y + 0.5, y + 1.6);
        if s.full() {
            for u in bays(wide - 2., 7) {
                s.block(OAK, [x + dx, z + u, 0.12, 0.12], y, y + 1.8);
            }
        }
    }
}

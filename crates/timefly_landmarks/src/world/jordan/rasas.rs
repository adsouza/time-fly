//! The tower north of Um er-Rasas where a hermit lived out of reach, and the small church by its
//! foot. `+x` runs east by south.
use super::*;

const STONE: Colour = [204, 184, 148];
const WORN_STONE: Colour = [184, 164, 130];
/// The church's outline.
const CHURCH: [f32; 4] = [-9., 0., 12.4, 9.];
const H: f32 = 14.;

pub(super) fn tower(s: &mut Site) {
    let whole = s.phase == Some("tower");
    s.with_finish(Finish::Stone, |s| {
        shaft(s, if whole { STONE } else { WORN_STONE });
        if whole {
            church(s);
        } else {
            let [x, z, l, w] = CHURCH;
            s.block(PATCH, [x, z, l - 1., w - 1.], 0., 0.64);
            s.rooms_broken(WORN_STONE, CHURCH, 0.8, 1.5);
            let n = s.steps(60, 26, 8);
            s.strewn(WORN_STONE, [-2., 0., 52., 36.], 0., n, 0.85);
            for i in 0..4 {
                let p = Vec2::new(
                    x - 4. + 2.6 * i as f32,
                    z + if i % 2 == 0 { 2. } else { -2. },
                );
                let hi = 1. + 1.4 * spread(i * 3 + 2);
                s.post(PATCH, p, &[(0.34, 0.6), (0.3, hi)], s.steps(10, 6, 4));
            }
        }
        cistern(s, whole);
    });
    if whole {
        for (x, z) in [(14., -9.), (-19., 8.), (11., 11.)] {
            s.tree(Vec2::new(x, z), 0., 5.);
        }
    }
}

/// Square and solid but for one small room at the top, with no stair.
fn shaft(s: &mut Site, c: Colour) {
    let x = 4.;
    s.block(c, [x, 0., 3.6, 3.6], 0., 0.7);
    s.block(c, [x, 0., 2.9, 2.9], 0.7, 11.1);
    if s.full() {
        // The courses show as thin dark joints.
        for i in 0..16 {
            let y = 1.3 + 0.62 * i as f32;
            s.block(EARTH, [x, 0., 2.93, 2.93], y, y + 0.05);
        }
    }
    // The room: four corner piers under a small dome, a cross over each window.
    s.block(c, [x, 0., 3.2, 3.2], 11.1, 11.4);
    let sides = [[0.7, 1.2]; 4];
    s.room(c, [x, 0., 2.9, 2.9], 0.45, [11.4, 13.1], sides);
    s.block(c, [x, 0., 3.2, 3.2], 13.1, 13.4);
    s.dome_on(c, [x, 0.], 13.4, 1.2, H - 13.4);
    for out in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        if s.near() {
            let at = |y: f32| Vec3::new(x, y, 0.) + point(out * 1.45, 0.);
            for (l, h, y) in [(0.16, 0.9, 9.4), (0.6, 0.16, 9.85)] {
                let line = [(-0.5, 0.), (0.5, 0.), (0.5, 1.), (-0.5, 1.)]
                    .map(|(a, b): (f32, f32)| Vec2::new(a * l, b * h));
                s.relief(PATCH, at(y), out, &line, if l > 0.3 { 0.08 } else { 0.06 });
            }
        }
    }
}

fn church(s: &mut Site) {
    let [x, z, l, w] = CHURCH;
    s.block(PATCH, [x, z, l - 1., w - 1.], 0., 0.64);
    s.room(
        STONE,
        CHURCH,
        0.8,
        [0., 4.6],
        [[1.6, 2.9], NONE, NONE, NONE],
    );
    s.gable(CLAY_TILE, [x, z, l + 0.5, w + 0.6], 4.6, 2.2);
    s.roundel(
        STONE,
        [x + 0.5 * l, z],
        &[(1.9, 0.), (1.9, 3.4), (1.2, 4.2), (0., 4.5)],
    );
    for side in [-1., 1.] {
        let at = Vec3::new(x, 2.6, z + side * 0.5 * w);
        s.lights(DARK, at, Vec2::Y * side, [3., 3.4], [0.7, 1.2]);
    }
}

/// Cisterns cut in the old quarry's floor.
fn cistern(s: &mut Site, full: bool) {
    for (x, z) in [(10., 12.), (17., 3.)] {
        s.room(WORN_STONE, [x, z, 5., 4.], 0.5, [0., 0.9], [NONE; 4]);
        s.block(if full { WATER } else { DARK }, [x, z, 4., 3.], 0., 0.64);
    }
}

impl Site<'_> {
    /// The four walls round `at`, `t` thick, broken off some `mean` metres up.
    pub(in crate::world) fn rooms_broken(
        &mut self,
        c: Colour,
        [x, z, l, w]: [f32; 4],
        t: f32,
        mean: f32,
    ) {
        for side in [-0.5, 0.5] {
            self.broken(c, [x, z + side * (w - t), l, t], 0., mean);
            self.broken(c, [x + side * (l - t), z, t, w - 2. * t], 0., mean);
        }
    }
}

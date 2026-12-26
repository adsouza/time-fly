//! Delos: the row of lions that watched the Sacred Lake, and the temple of the Delians.
use super::super::super::sculpt::{egg, limb, melt, surface};
use super::*;

/// The lions' row, from its southern end, and how many sat in it.
const ROW_M: f32 = 50.;
const LIONS: usize = 9;

/// A thin lion of about 600 BC, back on its haunches with its mouth open. It faces `+z`, and its
/// plinth is at 0.
fn lion(p: Vec3) -> f32 {
    let side = Vec3::new(p.x.abs(), p.y, p.z);
    let limb = |a: [f32; 3], b: [f32; 3], r: [f32; 2]| limb(side, a.into(), b.into(), r);
    // A long body slopes up from the haunches to the chest.
    let body = limb([0., 0.52, -0.72], [0., 1.12, 0.22], [0.25, 0.23]);
    let chest = egg(p, Vec3::new(0., 1.08, 0.24), Vec3::new(0.24, 0.32, 0.25));
    let neck = limb([0., 1.2, 0.26], [0., 1.55, 0.38], [0.22, 0.17]);
    let head = egg(p, Vec3::new(0., 1.62, 0.46), Vec3::new(0.17, 0.18, 0.22));
    let snout = limb([0., 1.6, 0.56], [0., 1.61, 0.74], [0.12, 0.09]);
    let jaw = limb([0., 1.49, 0.52], [0., 1.42, 0.68], [0.09, 0.06]);
    let haunch = egg(
        side,
        Vec3::new(0.2, 0.42, -0.55),
        Vec3::new(0.15, 0.32, 0.36),
    );
    let shin = limb([0.22, 0.1, -0.62], [0.22, 0.08, -0.12], [0.09, 0.08]);
    let foreleg = limb([0.17, 1.02, 0.32], [0.17, 0.08, 0.42], [0.12, 0.08]);
    let paw = limb([0.17, 0.07, 0.42], [0.17, 0.06, 0.58], [0.08, 0.07]);
    let trunk = melt(melt(body, chest, 0.15), neck, 0.12);
    let face = melt(melt(head, snout, 0.07), jaw, 0.03);
    let legs = haunch.min(shin).min(foreleg).min(paw);
    melt(melt(trunk, face, 0.08), legs, 0.07)
}

pub(super) fn lions(s: &mut Site) {
    let cell = match s.lod {
        Lod::Full => 0.075,
        Lod::Mid => 0.14,
        Lod::Far => 0.26,
    };
    let carved = surface(
        lion,
        Vec3::new(-0.5, -0.1, -1.2),
        Vec3::new(0.5, 2., 1.),
        cell,
    );
    let phase = s.phase;
    let stone = if phase == Some("row") { MARBLE } else { WORN };
    // The terrace wall under the row.
    s.with_finish(Finish::Stone, |s| {
        s.block(RUBBLE, [0., 0., ROW_M + 6., 4.6], 0., 0.7);
    });
    let plinth = if phase == Some("fallen") { 0.7 } else { 1.7 };
    for i in 0..LIONS {
        // Five are nearly whole, and three more are pieces on new bases. One went to Venice.
        let state = [0, 0, 1, 0, 3, 0, 1, 0, 2][i];
        let gone = phase != Some("row") && state == 3;
        if gone {
            continue;
        }
        let x = ROW_M * (i as f32 / (LIONS - 1) as f32 - 0.5);
        if phase != Some("fallen") {
            s.block(ASHLAR, [x, 0., 1., 2.3], 0.7, plinth);
        }
        let toppled = phase == Some("fallen") && i % 2 == 1;
        let height = if phase == Some("row") || state == 0 {
            2.
        } else {
            1.05 + 0.1 * state as f32
        };
        let part = s.m.smooth_part(stone);
        let place = |p: Vec3| {
            let p = if toppled {
                Vec3::new(p.y - 0.8, 0.24 - p.x, p.z)
            } else {
                p
            };
            // Weathered away above.
            let y = if toppled { p.y } else { p.y.min(height) };
            Vec3::new(x + p.x, plinth + y, p.z)
        };
        let points: Vec<Vec3> = carved.points.iter().map(|p| place(*p)).collect();
        part.add(&points, &carved.triangles);
        let tall = if toppled { 0.6 } else { height.min(1.8) };
        s.m.collide(
            Vec3::new(x, plinth + 0.5 * tall, -0.1),
            Vec3::new(0.7, tall, 1.6),
        );
    }
}

const DELIANS: Temple = Temple {
    floor: [28.6, 12.7],
    columns: [13, 6],
    radius: 0.47,
    height: 5.2,
    order: Order::Doric,
    steps: (3, 0.32),
    walls: ([-10.4, 10.4], 3.3, 0.8),
    porches: [2.6, 3.4],
    entablature: 1.5,
    rise: 1.7,
    tile: MARBLE_TILE,
};

pub(super) fn temple(s: &mut Site) {
    match s.phase {
        // Work stopped with the ring of columns up as far as its beams.
        Some("begun") => DELIANS.ruin(
            s,
            &Ruin {
                whole: &[
                    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21,
                    22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33,
                ],
                broken: &[],
                stumps: 0.,
                beams: true,
                walls: 2.4,
                fallen: &[],
            },
        ),
        Some("temple") => DELIANS.whole(s, &PLAIN),
        _ => DELIANS.ruin(
            s,
            &Ruin {
                whole: &[],
                broken: &[(3, 0.3), (15, 0.2)],
                stumps: 0.04,
                beams: false,
                walls: 0.7,
                fallen: &[9, 28],
            },
        ),
    }
}

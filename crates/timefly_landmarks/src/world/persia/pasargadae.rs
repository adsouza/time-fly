//! The tomb of Cyrus at Pasargadae: a small stone house on six great steps.
use super::*;

/// Each step's height, from the ground up.
const STEPS: [f32; 6] = [1.65, 1.05, 1.05, 0.575, 0.575, 0.575];
const FOOT: Vec2 = Vec2::new(13.35, 12.3);
const TOP: Vec2 = Vec2::new(6.4, 5.35);
const WALLS: f32 = 8.55;
const HIGH: f32 = 11.;

pub(super) fn tomb(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        house(s);
        match s.phase {
            Some("mosque") => mosque(s),
            Some("garden") => (),
            _ => s.block(RUBBLE, [0., 0., 22., 21.], 0., 0.6),
        }
    });
    if s.phase == Some("garden") {
        garden(s);
    }
}

fn house(s: &mut Site) {
    let mut lo = 0.;
    for (i, h) in STEPS.into_iter().enumerate() {
        let size = FOOT.lerp(TOP, i as f32 / 5.);
        s.block(LIME, [0., 0., size.x, size.y], lo, lo + h);
        // The joints between the blocks, held once by iron clamps.
        if s.full() {
            for side in [-1., 1.] {
                for k in 0..4 {
                    let u = (0.12 + 0.25 * k as f32 + 0.1 * spread(i * 9 + k) - 0.5) * size.x;
                    s.block(
                        STONE_JOINT,
                        [u, side * 0.5 * size.y, 0.05, 0.03],
                        lo + 0.05,
                        lo + h,
                    );
                }
            }
        }
        lo += h;
    }
    // The chamber, its door on the north-west under a plain moulding.
    let [l, w] = [5.3, 4.3];
    s.block(LIME, [0.45, 0., l - 0.9, w], lo, WALLS);
    for side in [-1., 1.] {
        let part = 0.5 * (w - 0.78);
        let z = side * 0.5 * (0.78 + part);
        s.block(LIME, [-2.2, z, 0.9, part], lo, WALLS);
    }
    s.block(LIME, [-2.2, 0., 0.9, 0.78], lo + 1.4, WALLS);
    s.block(DARK, [-1.8, 0., 0.1, 0.78], lo, lo + 1.4);
    s.block(LIME, [0., 0., l + 0.6, w + 0.6], WALLS, WALLS + 0.3);
    s.block(LIME, [0., 0., l + 0.95, w + 0.7], WALLS + 0.3, WALLS + 0.55);
    s.gable(
        LIME,
        [0., 0., l + 0.95, w + 0.7],
        WALLS + 0.55,
        HIGH - WALLS - 0.55,
    );
}

const STONE_JOINT: Colour = [118, 112, 100];

/// The first garden laid out in four, watered by channels of stone.
fn garden(s: &mut Site) {
    s.block(GRASS, [0., 0., 76., 72.], 0., 0.58);
    s.with_finish(Finish::Stone, |s| {
        s.block(LIME, [0., 0., 20., 19.], 0., 0.64);
        for side in [-1., 1.] {
            s.block(LIME, [side * 24., 0., 28., 3.], 0., 0.63);
            s.block(LIME, [0., side * 22.7, 3., 26.5], 0., 0.63);
            s.block(WATER, [side * 24., 0., 28., 0.7], 0.3, 0.67);
            s.block(WATER, [0., side * 22.7, 0.7, 26.5], 0.3, 0.67);
        }
    });
    for i in 0..9 {
        for k in 0..9 {
            let p = (Vec2::new(i as f32, k as f32) - 4.) * Vec2::new(8.6, 8.2);
            if p.abs().max_element() < 13. || p.abs().min_element() < 3. {
                continue;
            }
            let j = i * 9 + k;
            let p = p + Vec2::new(spread(j), spread(j + 50)) * 1.4 - 0.7;
            s.tree(p, 0.58, 5.5 + 3. * spread(j + 7));
        }
    }
}

/// The mosque of the 13th century: columns carried here from the palaces of Cyrus.
fn mosque(s: &mut Site) {
    s.block(RUBBLE, [0., 0., 34., 32.], 0., 0.6);
    for side in [-1., 1.] {
        for i in 0..8 {
            let u = (i as f32 - 3.5) * 4.1;
            for p in [Vec2::new(u, side * 12.2), Vec2::new(side * 13.2, u * 0.94)] {
                if side < 0. && p.x == u && (3..5).contains(&i) {
                    continue;
                }
                let n = s.steps(12, 8, 5);
                s.post(LIME, p, &[(0.5, 0.6), (0.44, 4.4)], n);
                s.block(RUBBLE, [p.x, p.y, 1.1, 1.1], 4.4, 4.8);
            }
        }
        s.block(MUD, [0., side * 15.4, 34., 1.], 0., 3.2);
        s.block(MUD, [side * 16.4, 0., 1., 30.], 0., 3.2);
    }
}

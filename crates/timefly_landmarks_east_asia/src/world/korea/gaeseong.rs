//! The south gate of the inner wall of Kaesong, capital of the Koryo kings, with their bell
//! upstairs. `+z` is south, away from the old city.
use super::*;
use timefly_landmarks_kit::world::korea::{BLOCKS, BRICKS, rampart, vault};

const BRONZE: Colour = [86, 92, 78];
/// How high the gate's stone base is.
const BASE: f32 = 5.8;

pub(super) fn south_gate(s: &mut Site) {
    let state = s.phase.unwrap_or("now");
    s.block(SAND, [0., 0., 66., 40.], 0., LOW);
    for side in [-1., 1.] {
        s.block(BLOCKS, [side * 8.8, 0., 12.8, 11.], 0., LOW + BASE);
    }
    s.block(BLOCKS, [0., 0., 5., 11.], LOW + 4.8, LOW + BASE);
    vault(s, Vec2::ZERO, [2.4, 5.2, 11.]);
    if state == "walled" {
        for (from, to) in [(30.4, 15.2), (-15.2, -30.4)] {
            rampart(s, [Vec2::new(from, 0.), Vec2::new(to, 0.)], 4.4, 4.2);
        }
    } else {
        // The city wall has gone, and the ends of the base show.
        for side in [-1., 1.] {
            s.block(GRANITE, [side * 15.6, 0., 1.2, 9.], 0., LOW + 0.5);
        }
    }
    let lo = LOW + BASE;
    if state == "broken" {
        s.charred([0., 0., 16., 7.4], lo);
        return;
    }
    for (x, z, l, w) in [
        (0., -5.2, 30.4, 0.5),
        (0., 5.2, 30.4, 0.5),
        (-14.9, 0., 0.5, 10.),
        (14.9, 0., 0.5, 10.),
    ] {
        s.block(BRICKS, [x, z, l, w], lo - 0.1, lo + 1.);
    }
    pavilion(s, lo);
}

/// One storey of posts, three bays by two, with open sides and the bell in its west end.
fn pavilion(s: &mut Site, lo: f32) {
    let (l, w, tall) = (16., 7.4, 4.);
    for a in 0..=3 {
        for b in 0..=2 {
            if b == 1 && (a == 1 || a == 2) {
                continue;
            }
            let q = Vec2::new(l * (a as f32 / 3. - 0.5), w * (b as f32 / 2. - 0.5));
            let line = [(0.32, lo - 0.2), (0.28, lo + tall)];
            s.post(PAINTED.post, q, &line, s.steps(8, 6, 4));
        }
    }
    s.block(
        PAINTED.wall,
        [0., 0., l, w],
        lo + tall - 0.4,
        lo + tall + 0.7,
    );
    let beam = [0., 0., l + 1.4, w + 1.4];
    s.block(PAINTED.post, beam, lo + tall + 0.6, lo + tall + 1.1);
    let half = 0.5 * Vec2::new(l, w) + 2.5;
    let ridge = half.x - 0.8 * half.y;
    s.swept_roof(TILE, Vec2::ZERO, half, ridge, [lo + tall + 1.1, 3.4]);
    s.ridge(LIME, Vec2::ZERO, ridge, lo + tall + 4.5, 0.6);
    // Fourteen tonnes, from a temple that burnt.
    let p = Vec2::new(-5.2, 0.);
    let foot = lo + 0.35;
    let bell = [
        (0.98, foot),
        (0.95, foot + 0.3),
        (0.84, foot + 1.2),
        (0.74, foot + 2.2),
        (0.5, foot + 2.7),
        (0.12, foot + 2.8),
        (0.1, lo + tall - 0.3),
    ];
    s.post(BRONZE, p, &bell, s.steps(16, 10, 6));
}

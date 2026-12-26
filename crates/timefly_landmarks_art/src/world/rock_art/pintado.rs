//! Cerro Pintado, a granite dome on the middle Orinoco: a horned snake 42 m long cut through the
//! black stain of its western face, with a person, a centipede, two animals and signs below.
use super::figures::{Figure, Ink, Wall, draw, fill, line, pose, rounded};
use super::rock::{Rock, corner, noise};
use super::*;

const GRANITE: [Colour; 3] = [[112, 100, 90], [132, 118, 104], [152, 137, 120]];
const STAIN: [Colour; 3] = [[58, 54, 52], [74, 68, 63], [104, 94, 84]];
const SCRUB: [Colour; 3] = [[70, 90, 50], [92, 104, 62], [128, 120, 96]];
/// The granite under the stain, laid bare by the engravers.
const BARE: Colour = [214, 194, 162];

/// The stained slab the figures are cut in: its foot and head, `(z, y)`, and its half length.
const FOOT: Vec2 = Vec2::new(104.0, 58.0);
const HEAD: Vec2 = Vec2::new(77.0, 98.0);
const SLAB: f32 = 42.0;
const HALF: f32 = 190.0;

pub(super) fn dome(s: &mut Site) {
    let section = |x: f32| {
        // The slab is flat along its length; past it the dome rounds away to its ends.
        let past = ((x.abs() - SLAB) / (HALF - SLAB)).max(0.0);
        let round = (1.0 - past * past).max(0.0).sqrt();
        let stands = 0.25 + 0.75 * round;
        let swell = |seed| past.min(0.3) * 26.0 * noise(Vec2::new(x / 48.0, 0.0), seed);
        let at = |z: f32, y: f32, seed| (z * stands + swell(seed), y * round + 0.4 * swell(seed));
        let (foot, head) = (at(FOOT.x, FOOT.y, 3), at(HEAD.x, HEAD.y, 3));
        let run = |(z, y): (f32, f32), rows, rough, look| corner(z, y, rows, rough, look);
        let rough = if past > 0.0 { 1.2 } else { 0.0 };
        // The stain runs down the dome in tongues, and starts as raggedly.
        let tongue = |seed| noise(Vec2::new(x / 13.0, 0.0), seed);
        let (low, high) = (22.0 * tongue(12), 16.0 * tongue(14));
        vec![
            run(
                (
                    158.0 * stands + 5.0 * noise(Vec2::new(x / 17.0, 0.0), 8),
                    0.0,
                ),
                5,
                1.6,
                0,
            ),
            run(at(132.0 - 0.7 * low, 26.0 + 0.7 * low, 5), 7, 1.4, 1),
            run(foot, 9, rough, 1),
            run(head, 7, 1.4, 1),
            run(at(48.0 - 0.7 * high, 132.0 + 0.7 * high, 4), 6, 1.6, 0),
            run(at(6.0, 157.0, 6), 6, 2.4, 2),
            run(at(-48.0, 146.0, 7), 8, 2.6, 0),
            run(at(-98.0, 92.0, 9), 8, 2.2, 1),
            run((-132.0 * stands, 0.0), 1, 0.0, 0),
        ]
    };
    Rock {
        half_m: HALF,
        ends_m: 26.0,
        step_m: 4.4,
        beds_m: Vec2::new(7.0, 70.0),
        palettes: &[GRANITE, STAIN, SCRUB],
        seed: 71,
        section: &section,
    }
    .build(s);
    if s.full() {
        let grown = if s.phase == Some("fresh") { 0.0 } else { 0.34 };
        engravings(s, Ink(blend(BARE, STAIN[1], grown), 0));
    }
}

fn engravings(s: &mut Site, ink: Ink) {
    let wall = &Wall::over(0.0, FOOT, HEAD);
    snake(s, wall, ink);
    let both = [Some(ink), Some(ink)];
    draw(s, wall, &PERSON, pose(-27.0, 4.5, 11.0), both);
    centipede(s, wall, ink, Vec2::new(-14.0, 8.5), 9.0);
    draw(s, wall, &BEAST, pose(9.0, 6.0, 6.4), both);
    draw(s, wall, &BEAST, pose(20.0, 9.5, 4.6).facing_right(), both);
    // A mask, a spiral and a cross in its frame.
    let mask = Vec2::new(31.5, 12.0);
    rings(s, wall, ink, mask, &[2.6]);
    for x in [-1.0, 1.0] {
        rings(s, wall, ink, mask + Vec2::new(x, 0.7), &[0.45]);
    }
    line(
        s,
        wall,
        ink,
        &[mask + Vec2::new(-1.0, -1.1), mask + Vec2::new(1.0, -1.1)],
        0.4,
    );
    rings(s, wall, ink, Vec2::new(-34.5, 34.0), &[0.8, 1.7, 2.6]);
    let frame = [
        [-1.8, -1.8],
        [1.8, -1.8],
        [1.8, 1.8],
        [-1.8, 1.8],
        [-1.8, -1.8],
    ];
    let at = Vec2::new(33.0, 31.0);
    let frame = frame.map(|p| at + Vec2::from(p));
    line(s, wall, ink, &frame, 0.4);
    line(s, wall, ink, &[frame[0], frame[2]], 0.4);
    line(s, wall, ink, &[frame[1], frame[3]], 0.4);
}

/// The snake: a zigzag body narrowing to a point, a three-cornered head and two plumes on it.
fn snake(s: &mut Site, wall: &Wall, ink: Ink) {
    const LONG: f32 = 38.0;
    const BENDS: usize = 11;
    let bend = |i: usize| {
        let t = i as f32 / BENDS as f32;
        let side = if i.is_multiple_of(2) { 1.0 } else { -1.0 };
        let swing = 1.9 * (1.0 - 0.45 * t) * if i == 0 { 0.0 } else { side };
        Vec2::new(-17.5 + LONG * t, 26.0 + 2.2 * t + swing)
    };
    let spine: Vec<Vec2> = (0..=BENDS).map(bend).collect();
    let spine = rounded(&spine, false, 5);
    let last = spine.len() - 1;
    let edge = |i: usize, side: f32| {
        let along = (spine[(i + 1).min(last)] - spine[i.saturating_sub(1)]).normalize();
        let wide = 0.78 * (1.0 - i as f32 / last as f32).powf(0.6) + 0.04;
        spine[i] + along.perp() * (side * wide)
    };
    for i in 0..last {
        let quad = [
            edge(i, -1.0),
            edge(i + 1, -1.0),
            edge(i + 1, 1.0),
            edge(i, 1.0),
        ];
        fill(s, wall, ink, &quad);
    }
    let neck = spine[0];
    let on = |x: f32, y: f32| neck + Vec2::new(x, y);
    fill(s, wall, ink, &[on(-4.0, -0.3), on(0.2, -1.9), on(0.2, 1.9)]);
    for [x, tip] in [[-1.2, -2.6], [-0.4, -0.6]] {
        let plume = [on(x, 1.0), on(0.5 * (x + tip) + 0.5, 3.0), on(tip, 4.4)];
        line(s, wall, ink, &rounded(&plume, false, 4), 0.42);
    }
}

/// A giant centipede climbing the slab, its legs in pairs.
fn centipede(s: &mut Site, wall: &Wall, ink: Ink, at: Vec2, long: f32) {
    let spine = |t: f32| at + Vec2::new(1.1 * (t * 5.0).sin(), long * t);
    let run: Vec<Vec2> = (0..=16).map(|i| spine(i as f32 / 16.0)).collect();
    line(s, wall, ink, &run, 0.62);
    for i in 0..18 {
        let t = (i as f32 + 0.5) / 18.0;
        for side in [-1.0, 1.0] {
            let leg = [[0.0, 0.0], [1.0, 0.25], [1.5, -0.35]];
            let leg = leg.map(|[x, y]| spine(t) + Vec2::new(x * side, y));
            line(s, wall, ink, &leg, 0.17);
        }
    }
    for side in [-1.0, 1.0] {
        let feeler = [[0.0, 0.0], [0.5, 0.9], [1.4, 1.6]];
        let feeler = feeler.map(|[x, y]| spine(1.0) + Vec2::new(x * side, y));
        line(s, wall, ink, &feeler, 0.22);
    }
}

fn rings(s: &mut Site, wall: &Wall, ink: Ink, at: Vec2, radii: &[f32]) {
    for r in radii {
        let ring: Vec<Vec2> = (0..=20)
            .map(|i| at + Vec2::from_angle(TAU * i as f32 / 20.0) * *r)
            .collect();
        line(s, wall, ink, &ring, 0.4);
    }
}

/// A person from the front, rays on the head, arms bent up and knees apart.
const PERSON: Figure = Figure {
    fills: &[
        &[
            [-0.09, 0.86],
            [-0.05, 0.76],
            [0.05, 0.76],
            [0.09, 0.86],
            [0.0, 0.93],
        ],
        &[
            [-0.15, 0.72],
            [-0.08, 0.36],
            [0.08, 0.36],
            [0.15, 0.72],
            [0.0, 0.76],
        ],
    ],
    lines: &[
        (0.06, &[[0.12, 0.69], [0.33, 0.62], [0.36, 0.88]]),
        (0.06, &[[-0.12, 0.69], [-0.33, 0.62], [-0.36, 0.88]]),
        (
            0.07,
            &[[0.04, 0.38], [0.24, 0.26], [0.20, 0.0], [0.30, 0.0]],
        ),
        (
            0.07,
            &[[-0.04, 0.38], [-0.24, 0.26], [-0.20, 0.0], [-0.30, 0.0]],
        ),
        (0.03, &[[0.0, 0.90], [0.0, 1.04]]),
        (0.03, &[[0.05, 0.89], [0.11, 1.01]]),
        (0.03, &[[-0.05, 0.89], [-0.11, 1.01]]),
    ],
};

/// A four-footed animal with a curled tail.
const BEAST: Figure = Figure {
    fills: &[&[
        [0.0, 0.42],
        [0.10, 0.50],
        [0.24, 0.42],
        [0.78, 0.42],
        [0.84, 0.30],
        [0.76, 0.24],
        [0.26, 0.24],
        [0.18, 0.32],
        [0.04, 0.34],
    ]],
    lines: &[
        (0.05, &[[0.28, 0.28], [0.24, 0.12], [0.28, 0.0]]),
        (0.05, &[[0.38, 0.27], [0.37, 0.12], [0.41, 0.0]]),
        (0.05, &[[0.68, 0.27], [0.66, 0.12], [0.70, 0.0]]),
        (0.05, &[[0.78, 0.28], [0.80, 0.12], [0.84, 0.0]]),
        (
            0.04,
            &[
                [0.82, 0.36],
                [1.0, 0.46],
                [1.02, 0.62],
                [0.90, 0.66],
                [0.88, 0.56],
            ],
        ),
        (0.04, &[[0.12, 0.48], [0.15, 0.58]]),
    ],
};

#[cfg(test)]
pub(super) const ALL: &[&Figure] = &[&PERSON, &BEAST];

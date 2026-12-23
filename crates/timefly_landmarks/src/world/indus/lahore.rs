//! Lahore: the Alamgiri Gate of the fort, between two fluted towers that stand on lotus petals,
//! and the Shalimar Gardens, three terraces of water. The gate looks along `+x`; the gardens' `+x`
//! runs down the terraces to the north.
use super::*;

const RED_BRICK: Colour = [164, 88, 66];
const CREAM: Colour = [232, 210, 176];
const OLD_LIME: Colour = [218, 206, 186];
const PINK: Colour = [214, 150, 122];
const WHITE: Colour = [240, 238, 232];
const SPRAY: Colour = [222, 236, 240];

/// How far each tower stands from the middle, its radius and its height.
const TOWER: [f32; 3] = [15.4, 7.6, 17.6];

pub(super) fn gate(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    for side in [-1., 1.] {
        let ends = [23., 48.].map(|z| Vec2::new(-2., side * z));
        s.strip(RED_BRICK, ends, [0., 11.6], 5.);
        s.merlons(
            RED_BRICK,
            ends.map(|p| p + Vec2::X * 2.),
            11.6,
            1.9,
            [1.2, 1.4, 0.7],
        );
    }
    if phase == "akbar" {
        // Akbar's brick gate, with eight-sided towers.
        s.gateway(
            RED_BRICK,
            Vec2::new(-2., 0.),
            [0., 13.],
            [32., 8.],
            &[[0., 5., 7.]],
        );
        for side in [-1., 1.] {
            let p = Vec2::new(1., side * 18.5);
            s.post(RED_BRICK, p, &[(6.6, 0.), (6., 14.)], 8);
            s.chhatri([RED_BRICK, LIME], p, 14., 3., 3.);
        }
        return;
    }
    let c = if phase == "new" { CREAM } else { OLD_LIME };
    let back = [-9., 0., 17., 46.];
    s.slab_round(c, back, &[[-9., 0., 17.1, 5.]], 0., 7.);
    s.block(c, back, 7., 14.6);
    front(s, c, phase == "new");
    for side in [-1., 1.] {
        tower(s, c, Vec2::new(6.4, side * TOWER[0]));
        let at = [1.2, side * TOWER[0], 9., 14.6];
        s.block(c, at, 0., TOWER[2]);
        let ends = [8.4, 22.6].map(|z| Vec2::new(-3., side * z));
        s.merlons(c, ends, TOWER[2], 1.7, [1.1, 1.3, 0.6]);
    }
    // The broad stone landing outside, and its ramp for elephants.
    s.block(HONEY, [13., 0., 26., 15.], 0., 1.2);
    s.climb(
        HONEY,
        Vec3::new(31., 0., 0.),
        Vec3::new(26., 1.2, 0.),
        12.,
        0.,
    );
}

/// The wall between the towers: a tall arch in a frame, a door in the arch and small windows over.
fn front(s: &mut Site, c: Colour, painted: bool) {
    let p = Vec2::new(1.8, 0.);
    s.gateway(c, p, [1., 17.], [15.6, 3.6], &[[0., 7.4, 10.6]]);
    s.gateway(
        PINK,
        Vec2::new(-0.4, 0.),
        [1., 12.],
        [8., 0.8],
        &[[0., 3.8, 5.6]],
    );
    let ends = [-7.4, 7.4].map(|z| Vec2::new(3.2, z));
    s.merlons(c, ends, 17., 1.7, [1.1, 1.4, 0.6]);
    if !s.near() {
        return;
    }
    let face = Vec3::new(3.62, 13.1, 0.);
    s.lights(SHADE, face, Vec2::X, [5., 2.7], [1.1, 1.7]);
    for side in [-1., 1.] {
        for y in [2.6, 6., 9.4] {
            let at = Vec3::new(3.62, y, side * 5.6);
            s.lights(SHADE, at, Vec2::X, [1., 1.], [1.3, 2.]);
        }
        if painted {
            for y in [5.2, 8.6, 12.4, 15.6] {
                s.block(PINK, [3.65, side * 5.6, 0.1, 2.2], y, y + 0.35);
            }
        }
    }
}

/// A round tower of twelve flutes on a flower of petals, with a kiosk on top.
fn tower(s: &mut Site, c: Colour, p: Vec2) {
    let [_, r, h] = TOWER;
    let n = s.steps(48, 24, 12);
    let ribs = s.steps(20, 12, 6);
    s.post(
        c,
        p,
        &[
            (r + 0.5, 0.),
            (r + 0.5, 1.4),
            (r - 0.6, 3.8),
            (r - 0.7, h - 0.8),
            (r + 0.1, h),
        ],
        n,
    );
    if s.near() {
        for i in 0..ribs {
            let q = p + radial(i, ribs) * (r - 0.75);
            s.post(c, q, &[(0.95, 3.4), (0.95, h - 1.2), (0.3, h - 0.5)], 6);
            let q = p + radial(i, ribs) * (r - 0.25);
            s.post(c, q, &[(1.2, 1.2), (1., 2.9), (0., 4.3)], 6);
        }
    }
    s.chhatri([c, WHITE], p, h, 3.4, 3.6);
}

/// The gardens' half length and half width, and the levels of the terraces from the south.
const HALF: [f32; 2] = [310., 135.];
const LEVELS: [f32; 3] = [9., 4.8, 0.8];
/// Where the middle terrace starts and ends.
const MIDDLE: [f32; 2] = [-48., 40.];
/// Each square terrace's crossing of channels.
const CROSS: [f32; 2] = [-171., 176.];

pub(super) fn garden(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let whole = phase == "new";
    let stone = if phase == "bare" { HONEY } else { WHITE };
    terraces(s, stone);
    walls(s);
    pavilions(s, stone, phase);
    water(s, stone, phase != "bare");
    // Rows of fruit trees and cypress in the plots.
    let n = s.steps(13, 9, 6);
    for (k, mid) in CROSS.into_iter().enumerate() {
        let lo = LEVELS[2 * k];
        for i in 0..n {
            for j in 0..n {
                let p = Vec2::new(
                    mid + 226. * (i as f32 / (n - 1) as f32 - 0.5),
                    238. * (j as f32 / (n - 1) as f32 - 0.5),
                );
                let q = p - Vec2::X * mid;
                if q.x.abs().min(q.y.abs()) < 9. || p.x.abs() > 298. {
                    continue;
                }
                let near_path = q.x.abs().min(q.y.abs()) < 22.;
                if whole && near_path {
                    let h = 9. + 3. * spread(i * 7 + j);
                    let line = [(0.5, lo), (1.1, lo + 0.3 * h), (0., lo + h)];
                    s.post(CYPRESS, p, &line, s.steps(7, 5, 4));
                } else if spread(i * 11 + j * 5) < 0.75 {
                    let wander = Vec2::new(spread(i + j * 3), spread(j + i * 5)) * 4. - 2.;
                    s.tree(p + wander, lo, 6. + 5. * spread(i * 3 + j));
                }
            }
        }
    }
}

const CYPRESS: Colour = [52, 84, 52];

fn terraces(s: &mut Site, stone: Colour) {
    let [h, w] = [HALF[0], 2. * HALF[1]];
    let runs = [[-h, MIDDLE[0]], MIDDLE, [MIDDLE[1], h]];
    for (i, [a, b]) in runs.into_iter().enumerate() {
        let at = [0.5 * (a + b), 0., b - a, w];
        s.block(LAWN, at, 0., LEVELS[i]);
        if i < 2 {
            // A red wall holds each terrace up over the next.
            s.block(RED_BRICK, [b + 0.4, 0., 0.8, w], 0., LEVELS[i] + 0.9);
        }
    }
    for (k, mid) in CROSS.into_iter().enumerate() {
        let (lo, long) = (LEVELS[2 * k], 258.);
        for off in [-1., 1.] {
            // Brick walks either side of the channels.
            let y = lo + 0.12;
            s.block(PINK, [mid, off * 6.4, long, 4.2], lo - 0.2, y);
            s.block(PINK, [mid + off * 6.4, 0., 4.2, w - 4.], lo - 0.2, y);
        }
        let y = lo + 0.5;
        s.slab_round(
            stone,
            [mid, 0., 24., 24.],
            &[[mid, 0., 20., 20.]],
            lo - 0.2,
            y,
        );
    }
}

fn walls(s: &mut Site) {
    let [h, w] = HALF;
    let marks = [-h, MIDDLE[0], MIDDLE[1], h];
    for side in [-1., 1.] {
        for i in 0..3 {
            let (a, b) = (marks[i], marks[i + 1]);
            let top = LEVELS[i] + 4.2;
            let z = side * (w + 0.6);
            s.block(RED_BRICK, [0.5 * (a + b), z, b - a, 1.2], 0., top);
            let ends = [a, b].map(|x| Vec2::new(x, z));
            s.merlons(RED_BRICK, ends, top, 2.6, [1.5, 0.9, 0.7]);
        }
        let i = if side < 0. { 0 } else { 2 };
        let top = LEVELS[i] + 4.2;
        s.block(
            RED_BRICK,
            [side * (h + 0.6), 0., 1.2, 2. * w + 2.4],
            0.,
            top,
        );
        for (k, x) in marks.into_iter().enumerate() {
            let lo = LEVELS[k.min(2)] + 4.;
            let p = Vec2::new(x, side * (w + 0.6));
            s.post(RED_BRICK, p, &[(3.8, 0.), (3.5, lo + 1.6)], 8);
            s.chhatri([RED_BRICK, WHITE], p, lo + 1.6, 2.4, 2.8);
        }
    }
}

/// A pavilion of cusped arches, open on every side, over `[x, z, l, w]`.
fn pavilion(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], lo: f32, h: f32) {
    s.block(c, [x, z, l + 1.6, w + 1.6], lo - 0.3, lo + 0.6);
    let bays = (w / 4.4).round().max(3.) as usize;
    let gap = w / bays as f32;
    let doors: Vec<_> = (0..bays)
        .map(|i| {
            let u = gap * (i as f32 - 0.5 * (bays - 1) as f32);
            [u, 0.74 * gap, 0.74 * h]
        })
        .collect();
    for side in [-1., 1.] {
        let p = Vec2::new(x + side * (0.5 * l - 0.4), z);
        s.gateway(c, p, [lo + 0.6, lo + h], [w, 0.8], &doors);
        for i in 0..=2 {
            let u = x + (l - 1.6) * (0.5 * i as f32 - 0.5);
            s.block(
                c,
                [u, z + side * (0.5 * w - 0.4), 0.8, 0.8],
                lo + 0.6,
                lo + h,
            );
        }
    }
    s.block(c, [x, z, l + 2.4, w + 2.4], lo + h, lo + h + 0.35);
    s.block(c, [x, z, l, w], lo + h + 0.35, lo + h + 1.2);
}

fn pavilions(s: &mut Site, stone: Colour, phase: &str) {
    pavilion(
        s,
        stone,
        [MIDDLE[0] + 6., 0., 14., 21.],
        LEVELS[1] + 4.2,
        6.2,
    );
    let base = [MIDDLE[0] + 6., 0., 14., 21.];
    s.block(RED_BRICK, base, LEVELS[1], LEVELS[1] + 4.2);
    // The slope of carved marble the water runs down, and the emperor's seat below it.
    for i in 0..6 {
        let t = i as f32;
        let y = LEVELS[1] + 4. - 0.62 * t;
        let x = MIDDLE[0] + 14.2 + 0.9 * t;
        let c = if i % 2 == 0 { stone } else { SPRAY };
        s.block(c, [x, 0., 0.9, 5.], LEVELS[1], y);
    }
    s.block(stone, [-25.5, 0., 4., 4.], LEVELS[1], LEVELS[1] + 1.2);
    pavilion(s, stone, [36., 0., 8., 17.6], LEVELS[1], 5.6);
    for side in [-1., 1.] {
        pavilion(s, stone, [4., side * 37., 9., 5.2], LEVELS[1], 4.8);
    }
    pavilion(s, HONEY, [-300., 0., 14., 21.], LEVELS[0], 6.);
    for (x, lo) in [(CROSS[0], LEVELS[0]), (CROSS[1], LEVELS[2])] {
        for side in [-1., 1.] {
            pavilion(s, HONEY, [x, side * 126., 20., 12.], lo, 5.6);
        }
    }
    if phase == "bare" {
        return;
    }
    if s.near() {
        // Niches for lamps behind the falling water.
        let at = Vec3::new(MIDDLE[1] + 0.84, LEVELS[2] + 0.6, 0.);
        for (i, y) in [0., 1.3].into_iter().enumerate() {
            let c = [GOLD, SHADE][i];
            s.lights(c, at + Vec3::Y * y, Vec2::X, [15., 1.], [0.5, 0.8]);
        }
    }
}

/// Channels, the wide tank of the middle terrace and jets all along them.
fn water(s: &mut Site, stone: Colour, running: bool) {
    let c = if running { POOL } else { EARTH };
    let mut jets = Vec::new();
    for (k, mid) in CROSS.into_iter().enumerate() {
        let y = LEVELS[2 * k] + 0.2;
        s.block(c, [mid, 0., 240., 6.4], y - 0.4, y);
        s.block(c, [mid, 0., 6.2, 220.], y - 0.4, y);
        s.block(c, [mid, 0., 20., 20.], y - 0.4, y + 0.04);
        let n = s.steps(30, 15, 0);
        for i in 0..n {
            let u = 1. - 2. * (i as f32 + 0.5) / n as f32;
            jets.push((Vec2::new(mid + 118. * u, 0.), y));
            jets.push((Vec2::new(mid, 106. * u), y));
        }
    }
    let y = LEVELS[1] + 0.2;
    let tank = [4., 0., 56., 62.];
    s.block(c, tank, y - 0.4, y);
    s.slab_round(stone, [4., 0., 58., 64.], &[tank], y - 0.4, y + 0.3);
    s.block(PINK, [4., 0., 56., 1.8], y - 0.3, y + 0.35);
    s.block(PINK, [1., 0., 1.8, 74.], LEVELS[1], y + 0.12);
    s.block(stone, [4., 0., 7., 7.], y - 0.3, y + 0.55);
    for i in 0..s.steps(10, 6, 0) {
        for j in 0..10 {
            let n = s.steps(10, 6, 1) as f32;
            let p = Vec2::new(
                4. + 52. * ((i as f32 + 0.5) / n - 0.5),
                58. * ((j as f32 + 0.5) / 10. - 0.5),
            );
            jets.push((p, y));
        }
    }
    if running {
        for (p, y) in jets {
            let line = [(0.09, y), (0.06, y + 1.7), (0.34, y + 2.1), (0., y + 2.4)];
            s.post(SPRAY, p, &line, s.steps(5, 3, 3));
        }
    }
}

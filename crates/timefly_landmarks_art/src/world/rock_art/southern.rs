//! Painted rocks and an old home of southern Africa: the red panel of Tsodilo, the giraffes of
//! Nswatugi, the white creatures of Chentcherere, and the shelter of Sibudu, whose people left
//! no pictures.
use super::beasts::{ELEPHANT, GIRAFFE};
use super::figures::{Figure, HUNTER, Ink, Pose, Wall, draw, line, pose, ring, stamp};
use super::game_pass::eland;
use super::rock::{Corner, Rock, along, block, boulder, chance, corner, noise};
use super::twyfel::{KUDU, RHINO};
use super::*;

const QUARTZITE: [Colour; 3] = [[128, 104, 92], [160, 128, 108], [188, 152, 126]];
const CLEAN: [Colour; 3] = [[204, 172, 140], [210, 178, 146], [216, 184, 152]];
const GRANITE: [Colour; 3] = [[128, 118, 106], [156, 142, 126], [178, 162, 144]];
const HOLLOW: [Colour; 3] = [[206, 184, 156], [212, 190, 162], [218, 196, 168]];
const SANDSTONE: [Colour; 3] = [[132, 112, 86], [162, 138, 106], [186, 162, 126]];
const SHADED: [Colour; 3] = [[146, 128, 106], [156, 138, 114], [168, 150, 124]];
const GRASS: [Colour; 3] = [[118, 112, 64], [136, 130, 78], [154, 148, 96]];
const RED: Colour = [152, 48, 34];
const WHITE: Colour = [240, 234, 220];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "chentcherere-shelter" => chentcherere(s),
        "nswatugi-cave" => nswatugi(s),
        "sibudu-cave" => sibudu(s),
        "tsodilo-hills" => tsodilo(s),
        _ => return None,
    }
    Some(())
}

/// How much of its strength a painting has lost.
fn faded(s: &Site) -> f32 {
    if s.phase == Some("worn") { 0.34 } else { 0.05 }
}

fn wave(x: f32, long: f32, seed: u32) -> f32 {
    noise(Vec2::new(x / long, 0.0), seed)
}

fn boulders(s: &mut Site, tones: [Colour; 3], rows: &[[f32; 3]], seed: u32) {
    for (i, &[x, z, r]) in rows.iter().enumerate() {
        let size = Vec3::new(r, r * 0.8, r * 0.9);
        boulder(s, tones, Vec3::new(x, 0.0, z), size, seed + i as u32);
    }
}

/// The foot of the panel the travellers wrote of, on its smooth face over the talus.
const PANEL: Vec2 = Vec2::new(8.0, 7.0);

/// The cliff of the Female Hill at Tsodilo, with eland, a giraffe and hands' outlines on a clean
/// face over the fallen blocks.
fn tsodilo(s: &mut Site) {
    let section = |x: f32| {
        let out = along(&[[-9.0, 1.6], [-6.5, 0.0], [6.5, 0.0], [9.0, 1.9]], x);
        let rough = if out > 0.01 { 0.9 } else { 0.0 };
        let crest = 34.0 + 5.0 * wave(x, 13.0, 6) + 2.4 * wave(x, 5.0, 7);
        vec![
            corner(19.0 + 2.2 * wave(x, 7.0, 3), 0.0, 4, 1.0, 0),
            corner(PANEL.x + out + 1.4, PANEL.y - 0.5, 1, 0.2, 0),
            corner(PANEL.x + out, PANEL.y, 6, rough, usize::from(out < 0.9)),
            corner(PANEL.x + 0.5 + out, PANEL.y + 6.5, 4, 0.9, 0),
            corner(PANEL.x + 1.8, 0.62 * crest, 4, 1.3, 0),
            corner(PANEL.x - 2.5, 0.88 * crest, 3, 1.4, 0),
            corner(-4.0, crest, 5, 1.6, 0),
            corner(-34.0, 0.0, 1, 0.0, 0),
        ]
    };
    Rock {
        half_m: 40.0,
        ends_m: 13.0,
        step_m: 1.3,
        beds_m: Vec2::new(9.0, 2.6),
        palettes: &[QUARTZITE, CLEAN],
        seed: 211,
        section: &section,
    }
    .build(s);
    for (i, (at, yaw, size)) in [
        ([-15.0, 20.0], 0.5, [3.0, 4.4, 3.4]),
        ([13.0, 21.5], -0.4, [3.6, 5.4, 3.8]),
        ([22.0, 17.0], 0.9, [3.0, 7.0, 4.0]),
    ]
    .into_iter()
    .enumerate()
    {
        beside(s, Vec2::from(at), yaw, |o| {
            block(o, QUARTZITE, size, 214 + i as u32)
        });
    }
    let rows = [[-6.0, 22.0, 1.4], [3.0, 23.0, 1.0], [-24.0, 19.0, 2.0]];
    boulders(s, QUARTZITE, &rows, 220);
    if !s.full() {
        return;
    }
    let wall = &Wall::over(0.0, PANEL, PANEL + Vec2::new(0.5, 6.5));
    let ink = blend(RED, CLEAN[1], faded(s));
    let red = Ink(ink, 1);
    let pale = blend(ink, CLEAN[1], 0.35);
    for (x, y, size) in [(-4.9, 2.2, 1.9), (-1.7, 2.6, 2.2), (-3.4, 0.6, 1.3)] {
        eland(s, wall, pose(x, y, size), false, [ink, pale, ink]);
    }
    let parts = [Some(red), Some(red)];
    draw(s, wall, &GIRAFFE, pose(4.2, 1.7, 2.6).facing_right(), parts);
    draw(s, wall, &RHINO, pose(1.3, 0.5, 1.5), parts);
    // Hands, and shields or nets: circles with a grid in them.
    for (i, [x, y]) in [[1.6, 4.3], [2.5, 4.6], [-0.4, 5.4]]
        .into_iter()
        .enumerate()
    {
        let at = Vec2::new(x, y);
        ring(s, wall, red, at, 0.34, 0.05);
        for k in 0..2 {
            let u = Vec2::from_angle(0.8 * i as f32 + 1.57 * k as f32) * 0.32;
            line(s, wall, red, &[at - u, at + u], 0.04);
        }
    }
}

/// How far in the back wall of Nswatugi is, and its floor.
const NSWATUGI: [f32; 2] = [9.0, 1.2];
const MOUTH: f32 = 12.0;

/// Nswatugi: a dome of granite with a hollow in its side, and on the hollow's wall two shaded
/// giraffes, kudu, and hunters asleep in their camp.
fn nswatugi(s: &mut Site) {
    let [deep, floor] = NSWATUGI;
    let section = |x: f32| {
        let depth = along(&[[-7.4, 0.2], [-5.2, deep], [5.2, deep], [7.4, 0.2]], x);
        let lip = floor + 5.4 - 0.05 * x * x;
        let crest = 23.0 - 0.012 * x * x + 0.7 * wave(x, 9.0, 6);
        vec![
            corner(MOUTH + 6.0 + wave(x, 6.0, 3), 0.0, 3, 0.3, 0),
            corner(MOUTH + 0.8, floor - 0.35, 2, 0.05, 0),
            corner(MOUTH - depth, floor, 4, 0.0, 1),
            corner(MOUTH - depth, floor + 3.8, 5, 0.12, 1),
            corner(MOUTH, lip.max(floor + 0.6), 5, 0.4, 0),
            corner(MOUTH - 1.6, 0.6 * crest, 4, 0.5, 0),
            corner(MOUTH - 8.0, 0.92 * crest, 4, 0.5, 0),
            corner(-8.0, crest, 6, 0.6, 0),
            corner(-34.0, 0.0, 1, 0.0, 0),
        ]
    };
    Rock {
        half_m: 34.0,
        ends_m: 20.0,
        step_m: 1.0,
        beds_m: Vec2::new(12.0, 5.0),
        palettes: &[GRANITE, HOLLOW],
        seed: 231,
        section: &section,
    }
    .build(s);
    let rows = [
        [-13.0, 19.0, 2.4],
        [12.0, 18.6, 3.0],
        [16.0, 21.0, 1.6],
        [-19.0, 16.0, 3.2],
    ];
    boulders(s, GRANITE, &rows, 236);
    if !s.full() {
        return;
    }
    let foot = Vec2::new(MOUTH - deep, floor);
    let wall = &Wall::over(0.0, foot, foot + Vec2::Y);
    let fade = faded(s);
    let ink = |c: Colour| blend(c, HOLLOW[1], fade);
    let (rust, claret, cream) = (ink([176, 98, 52]), ink([120, 48, 40]), ink([244, 232, 206]));
    for (at, body) in [
        (pose(-3.4, 0.7, 2.7), rust),
        (pose(-0.2, 0.75, 2.5), rust),
        (pose(4.4, 1.5, 1.7).facing_right(), claret),
    ] {
        draw(
            s,
            wall,
            &GIRAFFE,
            at,
            [Some(Ink(cream, 1)), Some(Ink(body, 2))],
        );
        draw(
            s,
            wall,
            &GIRAFFE,
            Pose {
                size: at.size * 0.97,
                ..at
            },
            [Some(Ink(body, 3)), None],
        );
    }
    for i in 0..6 {
        let at = pose(-4.7 + 1.5 * i as f32, 0.45 + 0.35 * chance(i, 240), 0.85);
        let red = Some(Ink(claret, 4));
        draw(s, wall, &KUDU, at, [red, red]);
    }
    draw(
        s,
        wall,
        &ELEPHANT,
        pose(2.9, 2.6, 1.0),
        [Some(Ink(claret, 2)), None],
    );
    for i in 0..9 {
        let at = pose(0.9 + 0.42 * i as f32, 0.2 + 0.1 * (i % 2) as f32, 0.62);
        stamp(s, wall, &HUNTER, at, Ink(claret, 5));
    }
}

/// One of the white creatures of Chentcherere, flat as a hide pegged out to dry: a long body,
/// four bent legs and a tail.
const HIDE: Figure = Figure {
    fills: &[&[
        [0.0, 0.5],
        [0.08, 0.6],
        [0.3, 0.6],
        [0.72, 0.62],
        [0.95, 0.54],
        [0.98, 0.46],
        [0.72, 0.38],
        [0.3, 0.4],
        [0.08, 0.41],
    ]],
    lines: &[
        (0.09, &[[0.26, 0.55], [0.2, 0.78], [0.08, 0.84]]),
        (0.09, &[[0.26, 0.45], [0.2, 0.22], [0.08, 0.16]]),
        (0.09, &[[0.74, 0.56], [0.8, 0.8], [0.92, 0.86]]),
        (0.09, &[[0.74, 0.44], [0.8, 0.2], [0.92, 0.14]]),
        (0.05, &[[0.95, 0.5], [1.2, 0.54], [1.38, 0.48]]),
    ],
};

const CHENT: [f32; 2] = [4.6, 1.4];

/// A shelter in the Chentcherere hills: red ladders and rings by the first people there, and over
/// them white creatures that Chewa women painted for the girls' initiation.
fn chentcherere(s: &mut Site) {
    let [deep, floor] = CHENT;
    let face = 9.0;
    let section = |x: f32| {
        let depth = along(&[[-14.0, 0.3], [-10.5, deep], [10.0, deep], [14.0, 0.3]], x);
        let crest = 14.0 - 0.01 * x * x + 1.3 * wave(x, 6.0, 6);
        vec![
            corner(face + 5.5 + wave(x, 5.0, 3), 0.0, 3, 0.4, 2),
            corner(face + 0.6, floor - 0.4, 2, 0.1, 0),
            corner(face - depth, floor, 4, 0.0, 1),
            corner(face - depth + 0.5, floor + 3.4, 4, 0.2, 1),
            corner(face, floor + 4.6 + 0.4 * wave(x, 4.0, 2), 5, 0.8, 0),
            corner(face - 1.0, 0.8 * crest, 3, 1.0, 0),
            corner(face - 5.0, crest, 5, 1.1, 0),
            corner(-20.0, 0.0, 1, 0.0, 2),
        ]
    };
    Rock {
        half_m: 24.0,
        ends_m: 9.0,
        step_m: 1.0,
        beds_m: Vec2::new(6.0, 3.0),
        palettes: &[GRANITE, HOLLOW, GRASS],
        seed: 251,
        section: &section,
    }
    .build(s);
    let rows = [[-15.0, 13.5, 2.4], [9.0, 15.5, 1.3], [17.0, 12.0, 2.9]];
    boulders(s, GRANITE, &rows, 256);
    if !s.full() {
        return;
    }
    let foot = Vec2::new(face - deep, floor);
    let wall = &Wall::over(0.0, foot, foot + Vec2::new(0.5, 3.4));
    let signs = Ink(blend(RED, HOLLOW[1], 0.1 + faded(s)), 1);
    for i in 0..8 {
        let at = Vec2::new(-8.6 + 2.4 * i as f32, 1.5 + 0.9 * chance(i, 260));
        if i % 3 == 0 {
            for r in [0.2, 0.36, 0.52] {
                ring(s, wall, signs, at, r, 0.05);
            }
        } else {
            for k in 0..5 {
                let y = at.y - 0.5 + 0.25 * k as f32;
                let ends = [Vec2::new(at.x - 0.4, y), Vec2::new(at.x + 0.4, y)];
                line(s, wall, signs, &ends, 0.05);
            }
            for x in [-0.4, 0.4] {
                let ends = [-0.5, 0.5].map(|y| at + Vec2::new(x, y));
                line(s, wall, signs, &ends, 0.05);
            }
        }
    }
    if s.phase == Some("begun") {
        return;
    }
    let white = Ink(blend(WHITE, HOLLOW[1], 0.6 * faded(s)), 3);
    for i in 0..13 {
        let r = |k: usize| chance(i * 4 + k, 263);
        let at = pose(-9.0 + 1.42 * i as f32, 0.35 + 1.5 * r(0), 0.95 + 0.7 * r(1));
        stamp(s, wall, &HIDE, at.turned(0.8 * (r(2) - 0.5)), white);
    }
}

/// Sibudu's floor over its slope, and how far in its back wall stands.
const SIBUDU: [f32; 2] = [17.0, 9.0];

/// Sibudu: a long shelter in a sandstone cliff over the uThongathi River. People slept here on
/// beds of sedge and leaves 77,000 years ago.
fn sibudu(s: &mut Site) {
    let [deep, floor] = SIBUDU;
    let face = 16.0;
    let section = |x: f32| -> Vec<Corner> {
        let depth = along(&[[-31.0, 0.4], [-20.0, deep], [18.0, 14.0], [31.0, 0.4]], x);
        let crest = 27.0 + 1.8 * wave(x, 12.0, 6);
        vec![
            corner(face + 18.0 + 2.0 * wave(x, 9.0, 3), 0.0, 5, 1.0, 2),
            corner(face + 0.8, floor - 0.7, 1, 0.1, 0),
            corner(face - 0.4, floor, 4, 0.0, 1),
            corner(face - 0.4 - depth, floor + 0.05, 4, 0.0, 1),
            corner(face - depth, floor + 3.2, 6, 0.5, 1),
            corner(face, floor + 8.2 + 0.7 * wave(x, 6.0, 2), 5, 0.9, 0),
            corner(face - 1.4, 0.88 * crest, 3, 0.8, 0),
            corner(face - 5.0, crest, 4, 0.5, 2),
            corner(-10.0, crest + 1.0, 5, 0.5, 2),
            corner(-34.0, 0.0, 1, 0.0, 2),
        ]
    };
    Rock {
        half_m: 44.0,
        ends_m: 12.0,
        step_m: 1.4,
        beds_m: Vec2::new(20.0, 1.3),
        palettes: &[SANDSTONE, SHADED, GRASS],
        seed: 271,
        section: &section,
    }
    .build(s);
    match s.phase {
        Some("dig") => dig(s, floor),
        Some("iron") => hearths(s, floor),
        _ => {}
    }
    for i in 0..18 {
        let x = -40.0 + 4.7 * i as f32;
        let r = chance(i, 275);
        let below = i % 2 == 0;
        let (z, y) = if below {
            (24.0 + 5.0 * r, 1.5)
        } else {
            (2.0 + 5.0 * r, 26.0)
        };
        let share = ease_ends(x);
        s.tree(Vec2::new(0.92 * x, z), y * share, 5.0 + 4.0 * r);
    }
}

/// How high the cliff still stands `x` metres along it.
fn ease_ends(x: f32) -> f32 {
    super::rock::ease((44.0 - 0.92 * x.abs()) / 12.0)
}

/// Fires on the floor, with ash round them, and beds of sedge.
fn hearths(s: &mut Site, floor: f32) {
    for i in 0..5 {
        let at = Vec3::new(-15.0 + 7.4 * i as f32, floor, 9.0 + 2.5 * chance(i, 281));
        disc(s, [92, 84, 78], at, 1.3, 0.1);
        disc(s, [48, 42, 40], at, 0.6, 0.2);
        let bed = at + Vec3::new(3.2, 0.0, -3.4);
        disc(s, [150, 142, 86], bed, 1.5, 0.22);
    }
}

/// The square pit of the excavation, its string grid, and bags of sand along the edge.
fn dig(s: &mut Site, floor: f32) {
    let b = s.m.part([84, 68, 54]);
    let [x0, x1, z0, z1] = [-6.0, 0.0, 5.0, 9.0];
    let y = floor + 0.09;
    let corners = [[x0, z1], [x1, z1], [x1, z0], [x0, z0]];
    crate::parts::face(b, &corners.map(|[x, z]| Vec3::new(x, y, z)), Vec3::Y);
    for i in 0..s.steps(16, 10, 6) {
        let x = -6.6 + 0.46 * i as f32;
        let bag = Vec3::new(x, floor + 0.22, 9.6 + 0.12 * (i % 2) as f32);
        s.m.part([196, 182, 146])
            .cuboid(bag, Vec3::new(0.24, 0.24, 0.32), Quat::IDENTITY);
    }
    if s.full() {
        for i in 0..=6 {
            let x = x0 + i as f32;
            s.m.part(WHITE).cuboid(
                Vec3::new(x, floor + 0.35, 7.0),
                Vec3::new(0.02, 0.02, 2.0),
                Quat::IDENTITY,
            );
        }
        for i in 0..=4 {
            let z = z0 + i as f32;
            s.m.part(WHITE).cuboid(
                Vec3::new(-3.0, floor + 0.35, z),
                Vec3::new(3.0, 0.02, 0.02),
                Quat::IDENTITY,
            );
        }
    }
}

/// A low round heap.
fn disc(s: &mut Site, c: Colour, at: Vec3, r: f32, high: f32) {
    let n = s.steps(12, 8, 6);
    let ring = |r: f32, y: f32| -> Vec<Vec3> {
        (0..n)
            .map(|i| {
                let a = std::f32::consts::TAU * i as f32 / n as f32;
                at + Vec3::new(r * a.cos(), y, r * a.sin())
            })
            .collect()
    };
    let (low, top) = (ring(r, 0.0), ring(0.5 * r, high));
    let b = s.m.part(c);
    crate::parts::face(b, &top, Vec3::Y);
    for i in 0..n {
        let j = (i + 1) % n;
        let out = low[i] + low[j] - 2.0 * at;
        crate::parts::face(b, &[low[i], low[j], top[j], top[i]], out + Vec3::Y);
    }
}

#[cfg(test)]
pub(super) const ALL: &[&Figure] = &[&HIDE];

//! The park's halls: red steel frames on brick, walled in white metal, with pale green pyramids at
//! their corners. The rink is open at its sides under a green roof with skylights.
use super::*;

const TILE: Colour = [158, 92, 70];
const PANE: Colour = [70, 98, 112];
const ROOF: Colour = [214, 216, 208];
const GREEN: Colour = [116, 164, 132];
const SKYLIGHT: Colour = [222, 236, 232];
const DUCT: Colour = [184, 188, 186];

/// A hall's box `[x, z, l, w]`, and its roof's height.
struct Hall([f32; 4], f32);

const ATHLETIC: Hall = Hall([-88., -74., 68., 24.], 29.);
const POOL: Hall = Hall([49., -39., 52., 34.], 27.6);
const CULTURAL: Hall = Hall([98., 16., 40., 44.], 27.6);
/// The lower rooms in front of them.
const ROOMS: [Hall; 6] = [
    Hall([-88., -50., 68., 24.], 24.),
    Hall([-116., -53., 10., 18.], 27.),
    Hall([-80., -51., 14., 20.], 26.3),
    Hall([49., -14.5, 52., 15.], 27.1),
    Hall([84., 42., 13., 9.], 26.),
    Hall([-28., 75., 46., 20.], 24.),
];
/// The rink's roof, its eaves and its ridge.
const RINK: Hall = Hall([42., 69., 68., 34.], 29.);
const RIDGE_M: f32 = 31.8;

pub(super) fn draw(s: &mut Site) {
    for hall in &ROOMS {
        rooms(s, hall);
    }
    for hall in [&ATHLETIC, &POOL, &CULTURAL] {
        rooms(s, hall);
        pyramids(s, hall);
    }
    plant_on_roofs(s);
    rink(s);
    restaurant(s);
}

/// The frames as they stood in 1991, with what the builders had lying about.
pub(super) fn frames(s: &mut Site) {
    for (hall, clad) in [
        (&ATHLETIC, false),
        (&POOL, false),
        (&CULTURAL, true),
        (&RINK, false),
    ] {
        frame(s, hall);
        if clad {
            let Hall([x, z, l, w], top) = *hall;
            s.with_finish(Finish::Brick, |s| {
                s.block(TILE, [x, z, l - 0.8, w - 0.8], LAWN_M, LAWN_M + 3.);
            });
            s.block(ROOF, [x, z, l + 1., w + 1.], top - 0.4, top);
        }
    }
    const SOIL: Colour = [126, 100, 74];
    const SCREED: Colour = [172, 166, 152];
    mat(s, SCREED, [-206., 12., -100., 84.], LAWN_M + 0.05);
    mat(
        s,
        [160, 152, 136],
        [-300., -212., -98., 70.],
        COURTS_M + 0.05,
    );
    for i in 0..s.steps(16, 10, 5) {
        let p = Vec2::new(-190. + 24.5 * i as f32, 74. - 150. * chance(5 * i));
        if !within(&NORTH.map(Vec2::from), p)
            || [&ATHLETIC, &POOL, &CULTURAL, &RINK]
                .iter()
                .any(|h| near_hall(h, p))
        {
            continue;
        }
        let high = 1.4 + 1.6 * chance(i);
        s.taper(SOIL, [p.x, p.y, 13., 9.], LAWN_M, LAWN_M + high, [3., 2.]);
    }
    for i in 0..s.steps(10, 5, 2) {
        let [x, z] = [-150. + 34. * i as f32, 20. + 12. * chance(i + 3)];
        s.block(RED_STEEL, [x.min(60.), z, 11., 1.6], LAWN_M, LAWN_M + 0.9);
    }
}

fn near_hall(Hall([x, z, l, w], _): &Hall, p: Vec2) -> bool {
    (p.x - x).abs() < 0.5 * l + 8. && (p.y - z).abs() < 0.5 * w + 6.
}

/// Red steel posts and the beams that join them.
fn frame(s: &mut Site, &Hall([x, z, l, w], top): &Hall) {
    let n = s.steps(8, 6, 4);
    let up = top - 0.5;
    for i in 0..=n {
        let at = x + l * (i as f32 / n as f32 - 0.5);
        let ends = [-0.5, 0.5].map(|v| Vec2::new(at, z + v * w));
        for p in ends {
            s.beam(RED_STEEL, point(p, LAWN_M), point(p, up), 0.24);
        }
        s.beam(RED_STEEL, point(ends[0], up), point(ends[1], up), 0.24);
    }
    for v in [-0.5, 0., 0.5] {
        let [a, b] = [-0.5, 0.5].map(|u| Vec3::new(x + u * l, up, z + v * w));
        s.beam(RED_STEEL, a, b, 0.2);
    }
}

/// White metal walls over a brick foot, with posts, windows and a coping.
fn rooms(s: &mut Site, &Hall(at, top): &Hall) {
    let [x, z, l, w] = at;
    s.with_finish(Finish::Brick, |s| {
        s.block(TILE, at, LAWN_M, LAWN_M + 2.4);
    });
    s.block(PANEL, at, LAWN_M + 2.4, top - 0.5);
    s.block(MINT, [x, z, l + 0.7, w + 0.7], top - 0.5, top);
    mat(
        s,
        ROOF,
        [x - 0.5 * l, x + 0.5 * l, z - 0.5 * w, z + 0.5 * w],
        top + 0.04,
    );
    if !s.near() {
        return;
    }
    for (wall, long) in Wall::sides(at, s.lod) {
        let n = (long / 6.5).round().max(1.) as usize;
        for u in bays(long, n) {
            let half = 0.5 * long / n as f32 - 0.7;
            let low = Opening::new(u, 1.5 * half, LAWN_M + 0.3, LAWN_M + 2.2, Head::Flat);
            wall.pane(s.m.part(PANE), low, 0.05);
            if top > 26.5 {
                let high = Opening::new(u, 2. * half, top - 2.6, top - 1.2, Head::Flat);
                wall.pane(s.m.part(PANE), high, 0.05);
            }
        }
        for k in 0..=n {
            let u = long * (k as f32 / n as f32 - 0.5);
            wall.rib(
                s.m.part(RED_STEEL),
                [u - 0.18, u + 0.18],
                [LAWN_M, top - 0.5],
                0.3,
            );
        }
    }
}

/// The four glazed pyramids over a hall's corners, on red posts that stand clear of its walls.
fn pyramids(s: &mut Site, &Hall([x, z, l, w], top): &Hall) {
    const SIZE_M: f32 = 6.4;
    for u in [-1., 1.] {
        for v in [-1., 1.] {
            let at = Vec2::new(
                x + u * (0.5 * l - 0.36 * SIZE_M),
                z + v * (0.5 * w - 0.36 * SIZE_M),
            );
            let box_at = [at.x, at.y, SIZE_M, SIZE_M];
            s.block(PANEL, box_at, top - 2.8, top + 0.4);
            s.taper(MINT, box_at, top + 0.4, top + 3.4, [0.1, 0.1]);
            if s.near() {
                let post = at + 0.46 * SIZE_M * Vec2::new(u, v);
                s.rod(RED_STEEL, point(post, LAWN_M), point(post, top), 0.2);
            }
        }
    }
}

/// The machines and ducts on the lower roofs.
fn plant_on_roofs(s: &mut Site) {
    if !s.near() {
        return;
    }
    let units: [[f32; 5]; 11] = [
        [-104., -48., 7., 4., 24.],
        [-94., -45., 5., 5., 24.],
        [-66., -52., 8., 4., 24.],
        [-60., -46., 4., 6., 24.],
        [40., -17., 7., 4., 27.1],
        [56., -13., 6., 3., 27.1],
        [70., -16., 5., 4., 27.1],
        [90., 8., 9., 5., 27.6],
        [104., 14., 6., 8., 27.6],
        [90., 24., 5., 7., 27.6],
        [-30., 76., 8., 3., 24.],
    ];
    for [x, z, l, w, y] in units {
        s.block(DUCT, [x, z, l, w], y, y + 1.9);
    }
}

/// The covered rink: a low green gable on red posts, open at its sides, with five rows of skylights.
fn rink(s: &mut Site) {
    let Hall([x, z, l, w], eaves) = RINK;
    let [half, wide] = [0.5 * l + 1., 0.5 * w + 1.];
    let base = LAWN_M;
    frame(s, &RINK);
    s.with_finish(Finish::Brick, |s| {
        for side in [-1., 1.] {
            s.block(TILE, [x, z + side * 0.5 * w, l, 0.5], base, base + 1.3);
            s.block(TILE, [x + side * 0.5 * l, z, 0.5, w], base, base + 1.3);
        }
    });
    let slope = |v: f32| RIDGE_M - (RIDGE_M - eaves) * v.abs();
    for side in [-1., 1.] {
        let at =
            |u: f32, v: f32, up: f32| Vec3::new(x + u * half, slope(v) + up, z + v * side * wide);
        let quad = [
            at(-1., 0., 0.),
            at(1., 0., 0.),
            at(1., 1., 0.),
            at(-1., 1., 0.),
        ];
        face(s.m.part(GREEN), &quad, Vec3::Y);
        face(s.m.part(PANEL), &quad, Vec3::NEG_Y);
        s.m.collide(
            Vec3::new(x, 0.5 * (eaves + RIDGE_M), z + side * 0.5 * wide),
            Vec3::new(2. * half, RIDGE_M - eaves, wide),
        );
        for k in 0..5 {
            let u = -0.62 + 0.27 * k as f32;
            let pane = [[0.12, 0.44], [0.52, 0.84]];
            for [v0, v1] in pane {
                let quad = [
                    at(u - 0.055, v0, 0.12),
                    at(u + 0.055, v0, 0.12),
                    at(u + 0.055, v1, 0.12),
                    at(u - 0.055, v1, 0.12),
                ];
                face(s.m.part(SKYLIGHT), &quad, Vec3::Y);
            }
        }
        // The gable's end, in white metal.
        let end = [
            Vec3::new(x + side * half, eaves, z - wide),
            Vec3::new(x + side * half, eaves, z + wide),
            Vec3::new(x + side * half, RIDGE_M, z),
        ];
        face(s.m.part(PANEL), &end, side * Vec3::X);
    }
    mat(
        s,
        [206, 220, 226],
        [x - 0.44 * l, x + 0.44 * l, z - 0.4 * w, z + 0.4 * w],
        base + 0.1,
    );
}

/// The restaurant by the river: a long roof that rises to the north over a lower one.
fn restaurant(s: &mut Site) {
    let low = [[201., 16.], [211., 7.], [211., 47.], [201., 41.]].map(Vec2::from);
    let high = [[211., 7.], [222., 4.], [222., 48.], [211., 48.]].map(Vec2::from);
    for (ring, top) in [(low, 23.9), (high, 25.6)] {
        s.with_finish(Finish::Brick, |s| {
            s.polygon(TILE, &ring, LAWN_M, LAWN_M + 1.2)
        });
        s.polygon(PANEL, &ring, LAWN_M + 1.2, top - 0.4);
        s.polygon(MINT, &ring, top - 0.4, top);
    }
    s.block(ROOF, [217.5, 26., 6., 44.], 25.6, 26.3);
    if s.near() {
        let wall = Wall::new([222., 26.], [1., 0.], s.lod);
        for u in bays(42., 9) {
            let pane = Opening::new(u, 3.9, LAWN_M + 1.3, 24.6, Head::Flat);
            wall.pane(s.m.glass_part(PANE), pane, 0.05);
        }
        let wall = Wall::new([201., 28.5], [-1., 0.], s.lod);
        for u in bays(24., 6) {
            let pane = Opening::new(u, 3., LAWN_M + 0.6, 22.6, Head::Flat);
            wall.pane(s.m.glass_part(PANE), pane, 0.05);
        }
    }
}

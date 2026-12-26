//! Dholavira on its island in the Rann: the castle and bailey behind stone ramparts, the parade
//! ground, the middle town's streets, and stone tanks as deep as a house. `+x` runs along the
//! city's own east, `+z` along its south. The whole stands in a cut as deep as the tanks.
use super::*;

const STONE: Colour = [196, 170, 134];
const PALE_STONE: Colour = [222, 204, 172];
const DUST: Colour = [188, 158, 120];
const BOARD: Colour = [84, 58, 42];
/// The street level over the tanks' floors.
const STREET: f32 = 5.;
const SIZE: [f32; 2] = [368., 464.];
/// The walls round the middle town and the parade ground.
const TOWN: [f32; 4] = [-2., -70., 344., 300.];
const CASTLE: [f32; 4] = [50., 133., 136., 112.];
const BAILEY: [f32; 4] = [-86., 136., 120., 120.];
/// The eastern stepped tank, and three cut in the rock south of the castle.
const TANKS: [[f32; 4]; 4] = [
    [144., 132., 29.3, 73.4],
    [4., 208., 34., 13.],
    [46., 209., 30., 11.],
    [86., 208., 26., 14.],
];

pub(super) fn city(s: &mut Site) {
    let phase = s.phase.unwrap_or("dug");
    let whole = phase == "city";
    let ground = if whole { EARTH } else { DUST };
    let drowned: &[[f32; 4]] = if phase == "lost" { &[] } else { &TANKS };
    s.slab_round(ground, [0., 0., SIZE[0], SIZE[1]], drowned, 0., STREET);
    if phase != "lost" {
        for (i, tank) in TANKS.into_iter().enumerate() {
            basin(s, tank, i == 0, whole);
        }
    }
    let high = if whole { 0. } else { -2. };
    citadel(s, whole, high);
    if whole {
        streets(s);
        return;
    }
    for wall in ring(TOWN, 5.) {
        let mean = if phase == "lost" { 1.5 } else { 2.2 };
        s.broken(STONE, wall, STREET, mean);
    }
    match phase {
        "huts" => {
            for i in 0..26 {
                let p = Vec2::new(
                    260. * (spread(i * 3 + 1) - 0.5),
                    -70. + 230. * (spread(i * 5 + 4) - 0.5),
                );
                let r = 2.4 + 1.2 * spread(i + 9);
                let lift = [STREET, STREET + 2.];
                s.round_wall(STONE, p, [r, 0.5], lift, TAU * spread(i), 1.1);
                s.cone(p, r + 0.6, [STREET + 1.8, 2.2]);
            }
        }
        "dug" => {
            for (i, at) in [
                [-90., -90., 90., 70.],
                [40., -100., 110., 60.],
                [90., -20., 90., 40.],
                [-70., -10., 120., 40.],
            ]
            .into_iter()
            .enumerate()
            {
                s.rooms_left(PALE_STONE, at, [7, 4 + i % 2], 0.9, [STREET, 1.3]);
            }
        }
        _ => {
            for i in 0..s.steps(60, 26, 8) {
                let p = [
                    330. * (spread(i * 3 + 8) - 0.5),
                    420. * (spread(i * 7 + 5) - 0.5),
                ];
                let at = [p[0], p[1], 6., 4.];
                let top = STREET + 0.8 + spread(i);
                s.taper(STONE, at, STREET - 0.1, top, [3., 1.6]);
            }
        }
    }
}

/// The four walls round the inside of an oblong.
fn ring([x, z, l, w]: [f32; 4], t: f32) -> [[f32; 4]; 4] {
    [
        [x, z - 0.5 * (w - t), l, t],
        [x, z + 0.5 * (w - t), l, t],
        [x - 0.5 * (l - t), z, t, w - 2. * t],
        [x + 0.5 * (l - t), z, t, w - 2. * t],
    ]
}

/// A tank walled in dressed stone, with a stair down one corner and water where people live.
fn basin(s: &mut Site, at: [f32; 4], stepped: bool, full: bool) {
    let [x, z, l, w] = at;
    for wall in ring([x, z, l, w], 0.9) {
        s.block(PALE_STONE, wall, 0., STREET + 0.7);
    }
    s.block(DUST, at, 0., 0.62);
    if full {
        s.block(POOL, [x, z, l - 1.8, w - 1.8], 2.6, 3.);
    }
    if stepped {
        let from = Vec3::new(x - 0.5 * l + 3., 0.62, z + 12.);
        let to = Vec3::new(x - 0.5 * l + 3., STREET, z + 26.);
        s.climb(PALE_STONE, from, to, 4., 0.);
        if s.near() {
            // Shelves of stone down the long sides.
            for (i, y) in [3.4, 1.8].into_iter().enumerate() {
                let t = 1.6 * (i + 1) as f32;
                let u = x + 0.5 * (l - t) - 0.9;
                s.block(PALE_STONE, [u, z, t, w - 2.], 0.6, y);
            }
        }
    }
}

/// The castle on its high platform, the bailey beside it and the great north gate.
fn citadel(s: &mut Site, whole: bool, down: f32) {
    let top = STREET + 9. + down;
    let [x, z, l, w] = CASTLE;
    let c = if whole { MUD } else { DUST };
    s.taper(c, CASTLE, STREET - 0.1, top, [l - 12., w - 12.]);
    let low = STREET + 3. + 0.5 * down;
    let [bx, bz, bl, bw] = BAILEY;
    s.taper(c, BAILEY, STREET - 0.1, low, [bl - 6., bw - 6.]);
    let crest = [x, z, l - 12., w - 12.];
    if !whole {
        for wall in ring(crest, 6.) {
            s.broken(STONE, wall, top, 1.6);
        }
        s.rooms_left(PALE_STONE, [x, z, 90., 60.], [7, 5], 1., [top, 1.3]);
        s.rooms_left(PALE_STONE, [bx, bz, 90., 84.], [6, 6], 1., [low, 1.3]);
        gate(s, [x, z - 0.5 * w], top, false);
        return;
    }
    for wall in ring(crest, 6.) {
        s.block(PALE_STONE, wall, top - 0.1, top + 3.6);
    }
    for (u, v) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
        let at = [x + u * (0.5 * l - 8.), z + v * (0.5 * w - 8.), 14., 14.];
        s.taper(PALE_STONE, at, STREET, top + 5.4, [11., 11.]);
    }
    s.dwellings([x, z + 2., 104., 74.], top, 17., 4.4, [MUD, PALE_STONE]);
    for wall in ring([bx, bz, bl - 6., bw - 6.], 4.) {
        s.block(PALE_STONE, wall, low - 0.1, low + 3.);
    }
    s.dwellings([bx, bz, 100., 100.], low, 18., 4., [MUD, STONE]);
    gate(s, [x, z - 0.5 * w], top, true);
}

/// The north gate: a stair down to the parade ground between two raised rooms, and over the way
/// in a board of ten great white signs that no one has read.
fn gate(s: &mut Site, [x, z]: [f32; 2], top: f32, whole: bool) {
    let from = Vec3::new(x, STREET, z - 18.);
    s.climb(
        PALE_STONE,
        from,
        Vec3::new(x, top, z + 6.),
        7.,
        STREET - 0.1,
    );
    for side in [-1., 1.] {
        let at = [x + side * 9., z + 3., 9., 14.];
        s.block(
            PALE_STONE,
            at,
            STREET,
            if whole { top + 5. } else { top + 0.8 },
        );
        for end in [-1., 1.] {
            let p = Vec2::new(x + side * 4.3, z + 3. + 4. * end);
            let y = if whole { top + 4. } else { top + 1.3 };
            s.post(
                PALE_STONE,
                p,
                &[(0.5, top - 3.), (0.4, y)],
                s.steps(10, 6, 4),
            );
        }
    }
    if !whole {
        return;
    }
    s.block(TIMBER, [x, z + 3., 27., 14.], top + 5., top + 5.6);
    let face = z - 4.2;
    s.block(BOARD, [x, face, 5.4, 0.3], top + 5.7, top + 6.9);
    if !s.full() {
        return;
    }
    for i in 0..10 {
        let u = x + 0.5 * (4.5 - i as f32);
        let y = top + 6.;
        let front = face - 0.2;
        if [0, 3, 5, 9].contains(&i) {
            // A wheel with spokes.
            for k in 0..3 {
                let way = Vec2::from_angle(k as f32 * PI / 3.) * 0.2;
                let mid = Vec3::new(u, y + 0.3, front);
                let arm = Vec3::new(way.x, way.y, 0.);
                s.rod(LIME, mid - arm, mid + arm, 0.035);
            }
        } else {
            s.block(LIME, [u, front, 0.07, 0.07], y, y + 0.6);
            let bar = y + 0.12 * (1 + i % 4) as f32;
            s.block(LIME, [u, front, 0.3, 0.07], bar, bar + 0.08);
        }
    }
}

fn streets(s: &mut Site) {
    for (i, wall) in ring(TOWN, 5.).into_iter().enumerate() {
        // The west and north walls have gates through them.
        if i == 0 || i == 2 {
            let [x, z, l, w] = wall;
            for side in [-1., 1.] {
                let half = if i == 0 {
                    [x + side * (0.25 * l + 2.), z, 0.5 * l - 4., w]
                } else {
                    [x, z + side * (0.25 * w + 2.), l, 0.5 * w - 4.]
                };
                s.block(PALE_STONE, half, STREET, STREET + 6.);
            }
        } else {
            s.block(PALE_STONE, wall, STREET, STREET + 6.);
        }
    }
    // Two wide streets cross the middle town, with the parade ground left open to the south.
    for (u, l) in [(-114., 90.), (-20., 80.), (92., 124.)] {
        for (v, w) in [(-178., 62.), (-108., 64.), (-26., 82.)] {
            s.dwellings([u, v, l, w], STREET, 19., 4.4, [MUD, STONE]);
        }
    }
    // Rows of seats along the parade ground.
    for i in 0..3 {
        let y = STREET + 0.7 * (3 - i) as f32;
        let z = 19. + 1.4 * i as f32;
        s.block(PALE_STONE, [-2., z, 300., 1.4], STREET, y);
    }
}

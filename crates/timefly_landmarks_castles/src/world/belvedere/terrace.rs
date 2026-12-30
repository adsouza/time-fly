//! The terrace on top of the rock, and the wooden pavilions on it.
use super::*;

/// The pieces of the terrace, `[x, z, length, width]`.
const PIECES: [[f32; 4]; 7] = [
    [-0.75, -5.75, 14.5, 12.5],
    [-2., -13.15, 6., 2.3],
    [9.75, -7., 7.5, 11.],
    [-2.5, 1.75, 11., 2.5],
    [-4., 5.2, 8., 4.4],
    [-7.5, 11.7, 2.2, 9.],
    [13., -12.2, 3.6, 3.6],
];
const PAVILION: [f32; 4] = [9.75, -7., 6.8, 10.2];
const EAVES: f32 = 17.5;
const SHELTER: Vec2 = Vec2::new(-5.9, -9.9);
const LANTERN: Vec2 = Vec2::new(13., -12.2);

pub(super) fn floor(s: &mut Site, look: &Look) {
    let c = look.walls;
    for [x, z, l, w] in PIECES {
        // Its walls lean in a little, as they do on the side over the pond.
        s.taper(c, [x, z, l + 0.8, w + 0.8], 4., 12.6, [l, w]);
        s.block(c, [x, z, l, w], 12.5, FLOOR - 0.12);
        s.block(PAVING, [x, z, l, w], FLOOR - 0.13, FLOOR);
    }
    // The way in, level with the top of the rock.
    s.block(PAVING, [-10., 2.2, 4.4, 3.6], 11., FLOOR - 0.1);
    for line in [
        [[-8., -2.4], [-8., -12.]],
        [[-8., -12.], [-5., -12.]],
        [[-5., -12.], [-5., -14.3]],
        [[-5., -14.3], [1., -14.3]],
        [[1., -14.3], [1., -12.]],
        [[1., -12.], [6., -12.]],
        [[6.4, 0.5], [3., 3.]],
        [[3., 3.], [0.2, 3.2]],
        [[0.2, 3.2], [0.2, 7.2]],
        [[6.4, 0.5], [6.4, -1.6]],
        [[-8., 6.2], [-8., 7.3]],
        [[-8.6, 7.3], [-8.6, 16.2]],
    ] {
        parapet(s, c, line, FLOOR);
    }
    // Round the pavilion, but for the steps down to the north.
    for line in [
        [[6.2, -1.7], [13.3, -1.7]],
        [[13.3, -1.7], [13.3, -4.8]],
        [[13.3, -8.6], [13.3, -10.4]],
        [[6.2, -12.3], [11.2, -12.3]],
    ] {
        parapet(s, c, line, FLOOR);
    }
    s.climb(
        PAVING,
        Vec3::new(17.6, 11., -6.7),
        Vec3::new(13.4, FLOOR, -6.7),
        3.2,
        6.,
    );
}

pub(super) fn woodwork(s: &mut Site, look: &Look) {
    if look.pavilions {
        pavilion(s);
        shelter(s);
    }
    if look.lantern {
        lantern(s);
    }
    if look.pavilions && s.full() {
        for p in [[-7.2, -7.4], [-7.2, 0.2], [2.4, 1.6], [-1., -11.2]] {
            lamp(s, p.into());
        }
    }
}

/// Curved braces between the posts of an open side: `n` bays along it under a plate at `top`.
fn braces(s: &mut Site, wall: Wall, len: f32, n: usize, top: f32) {
    if !s.near() {
        return;
    }
    let bay = len / n as f32;
    for u in bays(len, n) {
        for (out, side) in [(wall.out, 1.), (-wall.out, -1.)] {
            let seen = Wall { out, ..wall };
            let o = Opening::new(side * u, bay - 0.24, 0., top - 0.14, Head::Round);
            seen.arch(s.m.part(OXBLOOD), o, [bay, top], [-0.05, 0.05]);
        }
    }
}

fn pavilion(s: &mut Site) {
    let [x, z, l, w] = PAVILION;
    let sides = [3, 5];
    s.posts(CREAM, PAVILION, [FLOOR, EAVES], sides, 0.24);
    for (wall, len) in Wall::sides(PAVILION, s.lod) {
        let n = if len > 8. { sides[1] } else { sides[0] };
        braces(s, wall, len, n, EAVES - 0.35);
    }
    s.course(
        OXBLOOD,
        [x, z, l + 1.5, w + 1.5],
        [EAVES - 0.05, EAVES + 0.16],
        0.1,
    );
    s.with_finish(Finish::RoofTile, |s| {
        // Low over the edge, then steeper to the ridge.
        let [m, k] = [l + 1.6, w + 1.6];
        s.taper(SLATE, [x, z, m, k], EAVES + 0.1, 18.3, [m - 2.6, k - 2.6]);
        s.taper(
            SLATE,
            [x, z, m - 2.6, k - 2.6],
            18.28,
            19.8,
            [0.4, k - m + 0.4],
        );
    });
    if s.full() {
        let ridge = 0.5 * (w - l);
        for i in 0..7 {
            let at = z + ridge * (i as f32 / 3. - 1.);
            s.rod(IRON, Vec3::new(x, 19.7, at), Vec3::new(x, 20.1, at), 0.05);
        }
    }
}

/// The small one on the corner, on four stone piers.
fn shelter(s: &mut Site) {
    let [x, z] = SHELTER.into();
    let wide = 3.;
    let eaves = 16.5;
    for i in [-1., 1.] {
        for k in [-1., 1.] {
            let p = [x + 0.5 * i * wide, z + 0.5 * k * wide];
            s.with_finish(Finish::Stone, |s| {
                s.block(SCHIST, [p[0], p[1], 0.7, 0.7], FLOOR, FLOOR + 1.2);
                s.block(GRANITE, [p[0], p[1], 0.84, 0.84], FLOOR + 1.2, FLOOR + 1.36);
            });
            s.block(CREAM, [p[0], p[1], 0.24, 0.24], FLOOR + 1.3, eaves);
        }
    }
    let rect = [x, z, wide, wide];
    for (wall, len) in Wall::sides(rect, s.lod) {
        braces(s, wall, len, 1, eaves);
    }
    s.with_finish(Finish::RoofTile, |s| {
        s.taper(SLATE, [x, z, 4.6, 4.6], eaves - 0.05, 18.4, [1.5, 0.3]);
    });
}

/// The tower at the big pavilion's corner: two open floors, a flared roof, and a lantern on that.
fn lantern(s: &mut Site) {
    let [x, z] = LANTERN.into();
    let wide = 2.7;
    let rect = [x, z, wide, wide];
    s.with_finish(Finish::Stone, |s| {
        s.block(
            SCHIST,
            [x, z, wide + 0.5, wide + 0.5],
            FLOOR - 0.1,
            FLOOR + 1.,
        );
        s.course(
            GRANITE,
            [x, z, wide + 0.5, wide + 0.5],
            [FLOOR + 1., FLOOR + 1.2],
            0.1,
        );
    });
    s.posts(CREAM, rect, [FLOOR + 1., 20.], [1, 1], 0.32);
    for (wall, len) in Wall::sides(rect, s.lod) {
        for top in [17., 19.8] {
            braces(s, wall, len, 2, top);
        }
    }
    s.course(OXBLOOD, rect, [17., 17.25], 0.16);
    s.block(CREAM, [x, z, wide - 0.2, wide - 0.2], 17., 17.2);
    s.course(OXBLOOD, [x, z, wide + 1.2, wide + 1.2], [19.9, 20.05], 0.1);
    s.block(OXBLOOD, [x, z, 1.7, 1.7], 21.4, 22.6);
    for (wall, _) in Wall::sides([x, z, 1.7, 1.7], s.lod) {
        for u in [-0.4, 0.4] {
            s.window(
                [DARK, CREAM],
                wall,
                Opening::new(u, 0.5, 21.7, 22.4, Head::Round),
            );
        }
    }
    s.with_finish(Finish::RoofTile, |s| {
        s.taper(SLATE, [x, z, 4.2, 4.2], 20., 20.8, [2.9, 2.9]);
        s.taper(SLATE, [x, z, 2.9, 2.9], 20.78, 21.6, [1.9, 1.9]);
        s.taper(SLATE, [x, z, 2.6, 2.6], 22.5, 24.1, [0.12, 0.12]);
    });
    s.rod(IRON, Vec3::new(x, 24., z), Vec3::new(x, 24.9, z), 0.06);
}

/// One of the park's iron lamp posts.
fn lamp(s: &mut Site, p: Vec2) {
    s.post(
        IRON,
        p,
        &[
            (0.2, FLOOR),
            (0.12, FLOOR + 0.5),
            (0.07, FLOOR + 0.7),
            (0.06, FLOOR + 3.),
        ],
        6,
    );
    s.post(PALE, p, &[(0.12, FLOOR + 3.), (0.2, FLOOR + 3.45)], 6);
    s.post(IRON, p, &[(0.24, FLOOR + 3.43), (0.02, FLOOR + 3.75)], 6);
}

/// What an empty castle collects in twenty years: weeds, fallen stones and people's names.
pub(super) fn neglect(s: &mut Site) {
    const PAINT: [Colour; 4] = [
        [200, 60, 70],
        [60, 110, 190],
        [226, 196, 70],
        [226, 226, 222],
    ];
    for (i, p) in [
        [-7., -11.],
        [-4.4, -13.2],
        [5.4, -11.4],
        [12.2, -2.6],
        [5.6, -0.6],
        [-7.2, 6.4],
    ]
    .into_iter()
    .enumerate()
    {
        s.boulder(LEAF, p.into(), FLOOR, 0.45 + 0.4 * spread(i + 3));
    }
    s.with_finish(Finish::Stone, |s| {
        s.strewn(GRANITE, [4., -5., 14., 9.], FLOOR, s.steps(14, 7, 3), 0.5);
    });
    if !s.full() {
        return;
    }
    let low = keep::LOW;
    let walls = [
        (
            Wall::new([low[0], low[1] - 0.5 * low[3]], [0., -1.], s.lod),
            4,
        ),
        (
            Wall::new([low[0] + 0.5 * low[2], low[1]], [1., 0.], s.lod),
            3,
        ),
        (Wall::new([-7.76, -7.], [1., 0.], s.lod), 5),
    ];
    for (k, (wall, n)) in walls.into_iter().enumerate() {
        for (i, u) in bays(7.6, n).enumerate() {
            let seed = 11 * k + i;
            let c = PAINT[seed % PAINT.len()];
            let high = 0.35 + 0.35 * spread(seed);
            let spot = |j: usize| {
                let up = if j.is_multiple_of(2) { 0.2 } else { 0.2 + high };
                wall.point(
                    u - 0.6 + 0.24 * j as f32,
                    FLOOR + up + 0.1 * spread(seed + j),
                    0.03,
                )
            };
            for j in 0..5 {
                s.rod(c, spot(j), spot(j + 1), 0.045);
            }
        }
    }
}

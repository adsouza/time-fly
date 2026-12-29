//! The Theodore Roosevelt Memorial Hall: a coffered vault 30 m over a marble floor, tall red
//! columns with murals between them, and since 1991 a Barosaurus rearing over an Allosaurus.
use super::*;
use crate::geometry::Builder;
use crate::interiors::{Shell, arch_section, vault};
use crate::parts::lathe_sides;

const CREAM: Colour = [170, 160, 138];
const RED_MARBLE: Colour = [112, 62, 52];
const GREEN: Colour = [62, 84, 70];
const GOLD: Colour = [196, 154, 82];
const COFFER: Colour = [148, 128, 98];
const DAY: Colour = [186, 200, 208];
const PALE_FLOOR: Colour = [150, 142, 128];
/// Where the vault springs, and its inner crown.
const SPRING: f32 = 25.3;
const HALF: f32 = 10.2;
pub(super) const ROOF: f32 = 38.;

/// The doors to Central Park West.
pub(super) const DOORS: [f32; 3] = [-24.2, -20., -15.8];
pub(super) const DOOR_HALF: f32 = 1.5;
pub(super) const DOOR_TOP: f32 = 9.;

const ROOM_X: [f32; 2] = [77.8, 98.2];
const ROOM_Z: [f32; 2] = [-38.3, -1.7];

const HALL: Hall = Hall {
    wing: [74., 101., -40., 0.],
    hall: [77.8, 98.2, -38.3, -1.7],
    y: [LEVEL, SPRING],
    top: SPRING,
    ways: [
        &[],
        &[],
        &[[-22.5, -17.5, 9.]],
        &[[-25.7, -22.7, 9.], [-21.5, -18.5, 9.], [-17.3, -14.3, 9.]],
    ],
    foot: LEVEL,
    stone: MILFORD,
    lining: CREAM,
    paving: PALE_FLOOR,
};

pub(super) fn draw(s: &mut Site) {
    shell(s);
    order(s);
    murals(s);
    if s.full() {
        coffers(s);
    }
    floor(s);
    beasts(s);
    let gaps = DOORS.map(|z| [z - DOOR_HALF, z + DOOR_HALF, DOOR_TOP]);
    let plane = [100.2, -1.];
    s.m.hang_doors(crate::doors::BRONZE, false, &gaps, plane, LEVEL);
    let room = [
        v(ROOM_X[0] - 0.1, LEVEL - 0.1, ROOM_Z[0] - 0.1),
        v(ROOM_X[1] + 0.1, ROOF - 1., ROOM_Z[1] + 0.1),
    ];
    let warm = Vec3::new(0.54, 0.46, 0.35);
    for z in [-33., -20., -7.] {
        for x in [82., 94.] {
            s.m.light_in(warm, v(x, 13.5, z), 13., room);
        }
        s.m.light_in(warm, v(ROTUNDA_X, 27., z), 14., room);
    }
}

/// The walls, the vault, its two ends with their windows, and the roof over all.
fn shell(s: &mut Site) {
    let m = &mut s.m;
    let ([x0, x1, z0, z1], [a0, a1], [b0, b1]) = (HALL.wing, ROOM_X, ROOM_Z);
    solid_box(m, MILFORD, v(x0, 0., z0), v(x1, LEVEL, z1));
    HALL.walls(m);
    deco_box(
        m,
        PALE_FLOOR,
        v(a0, LEVEL - 0.02, b0),
        v(a1, LEVEL + 0.02, b1),
    );
    let top = ROOF - 1.1;
    for x in [[x0, x0 + 1.8], [x1 - 1.8, x1]] {
        wall(m, MILFORD, false, [z0, z1], x, [SPRING, top], &[]);
    }
    for z in [[z0, b0], [b1, z1]] {
        wall(m, MILFORD, true, [x0, x1], z, [SPRING, top], &[]);
    }
    solid_box(m, MILFORD, v(x0, top, z0), v(x1, ROOF, z1));
    let colours = Shell {
        outer: MILFORD,
        inner: COFFER,
        edge: MILFORD,
    };
    let segs = s.steps(18, 10, 0);
    vault(
        &mut s.m,
        colours,
        false,
        [b0, b1],
        ROTUNDA_X,
        HALF,
        0.8,
        SPRING,
        0.,
        segs,
    );
    // The great segmental windows at each end.
    for (z, out) in [(b0, 1f32), (b1, -1.)] {
        let end = Wall::new([ROTUNDA_X, z], [0., out], s.lod);
        let line = |r: f32, proud: f32| -> Vec<Vec3> {
            arch_section(r, 0., segs)
                .iter()
                .map(|p| end.point(p.x, SPRING + 0.4 + p.y, proud))
                .collect()
        };
        face(s.m.part(DAY), &line(HALF - 1.4, 0.06), point(end.out, 0.));
        let b = s.m.part(BRONZE);
        for u in [-6., -3., 0., 3., 6f32] {
            let tall = ((HALF - 1.4).powi(2) - u * u).sqrt();
            end.rib(
                b,
                [u - 0.1, u + 0.1],
                [SPRING + 0.4, SPRING + 0.4 + tall],
                0.2,
            );
        }
        end.rib(b, [-8.2, 8.2], [SPRING + 3.4, SPRING + 3.6], 0.2);
    }
}

/// The red marble columns in pairs at the hall's ends and before its sides, and the entablature.
fn order(s: &mut Site) {
    let lod = s.lod;
    let n = s.steps(16, 8, 0);
    let mut spots = Vec::new();
    for z in [ROOM_Z[0] + 1.3, ROOM_Z[1] - 1.3] {
        for x in [-5.6, 5.6] {
            spots.push(v2(ROTUNDA_X + x, z));
        }
    }
    for x in [ROOM_X[0] + 1.3, ROOM_X[1] - 1.3] {
        for z in [-9., 9.] {
            spots.push(v2(x, ROTUNDA_Z + z));
        }
    }
    for c in spots {
        let foot = LEVEL + 1.4;
        let base = v(1.05, 0., 1.05);
        solid_box(
            &mut s.m,
            GREEN,
            point(c, LEVEL) - base,
            point(c, foot) + base,
        );
        let shaft = [
            (0.95, foot),
            (0.95, foot + 0.3),
            (0.76, foot + 0.6),
            (0.64, 19.2),
        ];
        lathe_sides(s.m.round_part(RED_MARBLE), c, &shaft, n, 0.);
        let head = [(0.66, 19.2), (0.8, 19.7), (0.78, 20.1), (1.15, 20.8)];
        lathe_sides(s.m.round_part(GOLD), c, &head, n, 0.);
        let cap = v(1.1, 0., 1.1);
        solid_box(&mut s.m, CREAM, point(c, 20.8) - cap, point(c, 23.2) + cap);
        s.m.collide(point(c, 13.), v(1.5, 14., 1.5));
    }
    let sides = [
        (Wall::new([ROTUNDA_X, ROOM_Z[0]], [0., 1.], lod), HALF),
        (Wall::new([ROTUNDA_X, ROOM_Z[1]], [0., -1.], lod), HALF),
        (Wall::new([ROOM_X[0], ROTUNDA_Z], [1., 0.], lod), 18.3),
        (Wall::new([ROOM_X[1], ROTUNDA_Z], [-1., 0.], lod), 18.3),
    ];
    for (side, half) in sides {
        let along = [-half, half];
        for (c, y, proud) in [
            (CREAM, [20.8, 21.7], 0.5),
            (GOLD, [21.7, 22.], 0.6),
            (CREAM, [22., 22.8], 0.45),
            (CREAM, [22.8, 23.2], 1.1),
        ] {
            side.rib(s.m.part(c), along, y, proud);
        }
    }
}

/// The three murals of Theodore Roosevelt's life, on the west, north and south walls, as
/// crowds of painted figures under a sky.
fn murals(s: &mut Site) {
    let lod = s.lod;
    // Each wall, half its width, its sky and its ground.
    for (k, (side, half, sky, land)) in [
        (
            Wall::new([ROOM_X[0], ROTUNDA_Z], [1., 0.], lod),
            7.4,
            [142, 132, 106],
            [104, 84, 60],
        ),
        (
            Wall::new([ROTUNDA_X, ROOM_Z[0]], [0., 1.], lod),
            4.4,
            [112, 124, 126],
            [80, 90, 72],
        ),
        (
            Wall::new([ROTUNDA_X, ROOM_Z[1]], [0., -1.], lod),
            4.4,
            [146, 126, 100],
            [100, 76, 58],
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let (foot, top) = (10.2, 20.2);
        let b = s.m.part(GOLD);
        side.bar(
            b,
            [-half - 0.25, half + 0.25],
            [foot - 0.25, top + 0.25],
            [0., 0.06],
        );
        let o = Opening::new(0., 2. * half, foot, top, Head::Flat);
        side.pane(s.m.part(sky), o, 0.08);
        if !s.full() {
            continue;
        }
        let ground = |t: f32| 12.2 + 1.3 * (3.4 * t + 2. * k as f32).sin().abs();
        let hill: Vec<Vec3> = (0..=8)
            .map(|i| i as f32 / 8.)
            .map(|t| side.point((2. * t - 1.) * half, ground(t), 0.1))
            .chain([side.point(half, foot, 0.1), side.point(-half, foot, 0.1)])
            .collect();
        let hub = side.point(0., foot, 0.1);
        for w in hill[..9].windows(2) {
            face(s.m.part(land), &[w[0], w[1], hub], point(side.out, 0.));
        }
        for (corner, end) in [(9, 8), (10, 0)] {
            let tri = [hill[corner], hill[end], hub];
            face(s.m.part(land), &tri, point(side.out, 0.));
        }
        figures(s, side, half, k);
    }
}

fn figures(s: &mut Site, side: Wall, half: f32, seed: usize) {
    const COATS: [Colour; 5] = [
        [126, 70, 56],
        [66, 76, 88],
        [160, 148, 126],
        [92, 96, 70],
        [74, 60, 52],
    ];
    let n = (half * 3.) as usize;
    for k in 0..n {
        let t = (k as f32 + 0.5) / n as f32;
        let row = (k * 7 + seed) % 3;
        let u = (2. * t - 1.) * (half - 0.7);
        let foot = 10.7 + 1.5 * row as f32;
        let tall = 2.7 - 0.35 * row as f32;
        let coat = COATS[(k * 3 + seed + row) % 5];
        let d = 0.12 + 0.01 * row as f32;
        let at = |x: f32, y: f32| side.point(u + x * tall, foot + y * tall, d);
        let out = point(side.out, 0.);
        let robe = [at(-0.15, 0.), at(0.15, 0.), at(0.13, 0.8), at(-0.13, 0.8)];
        face(s.m.part(coat), &robe, out);
        let head = [at(-0.05, 0.82), at(0.05, 0.82), at(0.05, 1.), at(-0.05, 1.)];
        face(s.m.part([150, 106, 80]), &head, out);
    }
}

/// Gold-backed octagons sunk between the vault's ribs.
fn coffers(s: &mut Site) {
    let (rows, cols) = (9, 14);
    let r = HALF - 0.07;
    let long = ROOM_Z[1] - ROOM_Z[0];
    let mut gold = Vec::new();
    for i in 0..rows {
        let a = PI * (i as f32 + 0.5) / rows as f32;
        let (sin, cos) = a.sin_cos();
        let up = v(-sin, cos, 0.);
        for j in 0..cols {
            let z = ROOM_Z[0] + long * (j as f32 + 0.5) / cols as f32;
            let mid = v(ROTUNDA_X + r * cos, SPRING + r * sin, z);
            let ring: Vec<Vec3> = (0..8)
                .map(|k| (TAU * (k as f32 + 0.5) / 8.).sin_cos())
                .map(|(s, c)| mid + up * 1.38 * s + Vec3::Z * 1.02 * c)
                .collect();
            gold.push((ring, mid, v(-cos, -sin, 0.)));
        }
    }
    let rose = |b: &mut Builder, mid: Vec3, inward: Vec3| {
        let turn = Quat::from_rotation_arc(Vec3::Y, inward);
        b.cuboid(mid + inward * 0.1, v(0.5, 0.2, 0.5), turn);
    };
    for (ring, mid, inward) in gold {
        face(s.m.part(GOLD), &ring, inward);
        rose(s.m.part(CREAM), mid, inward);
    }
}

/// A pattern of darker marble in the floor.
fn floor(s: &mut Site) {
    if !s.near() {
        return;
    }
    for (k, (x, z)) in [(9.4, 17.4), (8.6, 16.6), (5.8, 7.), (5., 6.2)]
        .into_iter()
        .enumerate()
    {
        let c = [GREEN, PALE_FLOOR, RED_MARBLE, PALE_FLOOR][k];
        let y = LEVEL + 0.03 + 0.01 * k as f32;
        let quad =
            [(-x, -z), (x, -z), (x, z), (-x, z)].map(|(x, z)| v(ROTUNDA_X + x, y, ROTUNDA_Z + z));
        face(s.m.part(c), &quad, Vec3::Y);
    }
}

/// The Barosaurus over her young one, and the Allosaurus that comes for it.
fn beasts(s: &mut Site) {
    let foot = LEVEL + 0.4;
    let mid = v(ROTUNDA_X, foot, ROTUNDA_Z);
    s.block(BLACK, rect([84.6, 91.4, -28.6, -11.4]), LEVEL, foot);
    let north = 1.5 * PI;
    creatures::barosaurus(s, Stand::new(mid + v(0.6, 0., 2.4), north, 0.98));
    creatures::walking(s, Stand::new(mid + v(-1.4, 0., 5.2), north, 0.3));
    creatures::hunter(s, Stand::new(mid + v(1., 0., -6.6), 0.5 * PI, 0.72), false);
    for (at, size) in [
        (mid + v(0.6, 5., 1.6), v(1.6, 5.4, 5.)),
        (mid + v(0.6, 11.4, -1.8), v(0.7, 7.4, 1.6)),
        (mid + v(1., 2.2, -6.4), v(1.2, 2.6, 6.)),
        (mid + v(0.6, 1.4, 9.), v(0.6, 0.9, 7.)),
    ] {
        s.m.collide(at, size);
    }
}

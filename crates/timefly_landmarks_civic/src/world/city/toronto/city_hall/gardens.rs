//! The green strip along the square's west side, and the gardens of peace and of memory in it.
use super::square::{PAVED, SOUTH, WEST};
use super::works::GRANITE;
use super::*;

const LEAVES: [Colour; 3] = [[84, 116, 58], [104, 130, 62], [72, 104, 60]];
const TRUNK: Colour = [92, 74, 58];
const FLOWERS: [Colour; 3] = [[150, 92, 132], [196, 164, 74], [98, 134, 74]];
const CEDAR: Colour = [150, 112, 76];
const LIMESTONE: Colour = [206, 198, 176];
const LEAD: Colour = [132, 132, 128];
const MUNTZ: Colour = [176, 142, 74];
const WAMPUM: Colour = [88, 62, 120];
const FLAME: Colour = [255, 170, 70];
/// The level of the lawns and of the paths across them.
const GRASS_M: f32 = 0.68;
const PATH_M: f32 = 0.74;

/// Trees of the plan: in the strip, and in the square's west side.
const STRIP_TREES: [[f32; 2]; 27] = [
    [-88., 56.4],
    [-87.6, 41.9],
    [-87.6, 47.1],
    [-87.3, 52.],
    [-86.4, -14.4],
    [-86.3, 6.1],
    [-86.1, -6.4],
    [-89.8, 28.],
    [-88.6, -30.3],
    [-84., 15.7],
    [-84.1, 66.1],
    [-79., 66.5],
    [-79.6, 27.6],
    [-74.4, 76.6],
    [-70.4, 76.6],
    [-64.3, -13.7],
    [-57., 8.3],
    [-57., 15.],
    [-56.9, -11.6],
    [-88., 78.],
    [-82., 84.],
    [-59., 87.],
    [-66., 88.],
    [-60., -24.],
    [-61., -34.],
    [-70., -36.],
    [-83., -36.],
];
/// Where the peace garden and then the spirit garden fell lawn trees or keep them.
const OLD_TREES: [[f32; 2]; 12] = [
    [-76., -26.],
    [-68., -24.],
    [-77., -8.],
    [-70., 4.],
    [-66., 16.],
    [-78., 18.],
    [-66., 34.],
    [-76., 40.],
    [-62., 48.],
    [-76., 56.],
    [-64., 64.],
    [-60., 74.],
];
const PLAZA_TREES: [[f32; 2]; 6] = [
    [-45., 18.7],
    [-45., 27.3],
    [-45., 35.3],
    [-36.9, 18.5],
    [-36.8, 27.],
    [-36.5, 35.5],
];

fn tree(s: &mut Site, i: usize, [x, z]: [f32; 2], high: f32) {
    let h = high * (0.85 + 0.06 * (i * 7 % 6) as f32);
    let r = h * 0.33;
    if s.near() {
        let foot = Vec3::new(x, 0.5, z);
        s.rod(TRUNK, foot, foot + Vec3::Y * (h * 0.45), 0.025 * h);
    }
    let n = s.steps(7, 5, 4);
    let crown = [
        (r * 0.5, h * 0.28),
        (r, h * 0.52),
        (r * 0.78, h * 0.82),
        (0., h),
    ];
    airy(
        s,
        |s| castles::round(&mut s.m, LEAVES[i % 3], [x, z].into(), &crown, n),
        &[(
            Vec3::new(x, 0.6 * h, z),
            Vec3::new(1.5 * r, 0.6 * h, 1.5 * r),
        )],
    );
}

/// Low planting over `area` from `foot` up, in clumps of two colours.
fn planting(s: &mut Site, [x0, x1, z0, z1]: [f32; 4], foot: f32, k: usize) {
    let colour = |i: usize| FLOWERS[(k + i) % 3];
    bed(s, colour(0), &corners([x0, x1, z0, z1]), foot - 0.3, foot);
    if !s.full() {
        return;
    }
    let [nx, nz] = [x1 - x0, z1 - z0].map(|l| (l / 1.5).floor().max(1.) as usize);
    for i in 0..nx * nz {
        let [u, v] = [(i % nx) as f32, (i / nx) as f32].map(|n| n + 0.5);
        let x = x0 + (x1 - x0) * u / nx as f32;
        let z = z0 + (z1 - z0) * v / nz as f32;
        let r = 0.45 + 0.12 * (i * 5 % 3) as f32;
        let clump = [(r, foot - 0.1), (0.7 * r, foot + r), (0., foot + 1.3 * r)];
        let c = colour((i * 7 / 3 + i / nx) % 2 + usize::from(i % 5 == 0));
        airy(
            s,
            |s| castles::round(&mut s.m, c, [x, z].into(), &clump, 5),
            &[],
        );
    }
}

pub(super) fn lawns(s: &mut Site, rebuilt: bool, spirit: bool) {
    s.block(LAWN, plan([WEST, PAVED[0], SEAM, SOUTH]), 0., GRASS_M);
    path(s, [-92.5, PAVED[0], 21., 25.]);
    path(s, [-92.5, PAVED[0], 81.4, 84.]);
    for (i, &at) in STRIP_TREES.iter().enumerate() {
        tree(s, i, at, 10.);
    }
    let kept = OLD_TREES.iter().enumerate();
    for (i, &at) in kept.filter(|(i, _)| !(spirit || rebuilt && *i < 6)) {
        tree(s, i + 1, at, 11.);
    }
    for (i, &at) in PLAZA_TREES.iter().enumerate() {
        s.block(SHADED, [at[0], at[1], 2.2, 2.2], 0., GROUND + 0.35);
        tree(s, i, at, 8.);
    }
}

fn path(s: &mut Site, area: [f32; 4]) {
    s.block(PAVING, plan(area), 0., PATH_M);
}

/// A cube of pale stone on a granite foot, with an arch in every side and a low pitched roof. At
/// its north-east corner the wall has crumbled from the arches' crowns to a bare post.
fn gazebo(s: &mut Site, [x, z]: [f32; 2], foot: f32) {
    const HALF: f32 = 2.2;
    const WALL: f32 = 0.5;
    let eaves = foot + 3.9;
    let n = s.steps(11, 7, 5);
    let broken_at = Vec2::new(1., -1.);
    for way in 0..4 {
        let out = Vec2::from_angle(PI / 2. * way as f32).round();
        let along = out.perp();
        // Which end of this side is at the broken corner, if either is.
        let toward = if out.dot(broken_at) > 0. {
            along.dot(broken_at)
        } else {
            0.
        };
        for k in 0..n {
            let [a, b] = [k, k + 1].map(|k| HALF * (2. * k as f32 / n as f32 - 1.));
            let mid = (a + b) / 2.;
            if mid * toward > 0.1 {
                continue;
            }
            let t = mid / (0.5 * HALF);
            let wall = [a, b].map(|k| Vec2::new(x, z) + out * (HALF - WALL / 2.) + along * k);
            let lo = if t.abs() < 1. {
                foot + 2.4 + 0.5 * (1. - t * t).sqrt()
            } else {
                bar(s, GRANITE, wall, WALL + 0.1, [foot - 0.1, foot + 1.]);
                foot + 1.
            };
            bar(s, LIMESTONE, wall, WALL, [lo, eaves]);
        }
    }
    let corner = Vec2::new(x, z) + broken_at * (HALF - 0.2);
    s.block(
        GRANITE,
        [corner.x, corner.y, 0.9, 0.9],
        foot - 0.1,
        foot + 0.9,
    );
    s.block(LIMESTONE, [corner.x, corner.y, 0.35, 0.35], foot, eaves);
    let w = 2. * HALF + 0.5;
    s.block(TRUNK, [x, z, w, w], eaves, eaves + 0.18);
    s.taper(LEAD, [x, z, w, w], eaves + 0.18, eaves + 1.6, [0.1, 0.1]);
}

/// The flame that the Pope lit in 1984, in its bowl.
fn flame(s: &mut Site, [x, z]: [f32; 2], foot: f32) {
    s.roundel(GRANITE, [x, z], &[(0.3, foot), (0.55, foot + 0.6)]);
    s.with_finish(Finish::Flare, |s| {
        let tongue = [(0.2, foot + 0.6), (0.26, foot + 0.8), (0., foot + 1.5)];
        s.roundel(FLAME, [x, z], &tongue);
    });
}

fn water(s: &mut Site, outline: &[Vec2]) {
    s.with_finish(Finish::Pond, |s| bed(s, WATER, outline, 0., 0.8));
    let mut edge = outline.to_vec();
    edge.push(outline[0]);
    wall(s, GRANITE, &edge, 0.35, [0., 0.95]);
}

/// A rectangle's corners.
fn corners([x0, x1, z0, z1]: [f32; 4]) -> Vec<Vec2> {
    points(&[[x0, z0], [x1, z0], [x1, z1], [x0, z1]])
}

/// The garden of 1984, a small grove that stood in the middle of the square.
pub(super) fn old_peace_garden(s: &mut Site, [x, z]: [f32; 2]) {
    // Four beds behind low walls, with ways between them to the cube in the middle.
    let corners_at = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]];
    for (i, [dx, dz]) in corners_at.into_iter().enumerate() {
        let [a, b] = [x + dx * 7.9, z + dz * 7.9];
        s.block(SHADED, [a, b, 8.2, 8.2], 0., GROUND + 0.4);
        let soil = [a - 3.8, a + 3.8, b - 3.8, b + 3.8];
        planting(s, soil, GROUND + 0.5, 2 * i);
        for (k, [u, v]) in [[2.2, 2.], [-1.8, 1.2]].into_iter().enumerate() {
            tree(s, 2 * i + k, [a + dx * u, b + dz * v], 8.5);
        }
    }
    gazebo(s, [x, z], GROUND);
    water(s, &corners([x + 2.9, x + 7., z - 3., z - 1.2]));
    flame(s, [x + 3.8, z - 2.1], 0.8);
}

/// The garden of 2016, west of the walk: the old cube beyond a long pool and a granite bridge.
pub(super) fn peace_garden(s: &mut Site) {
    path(s, [-78.2, -72.5, -32.8, 21.]);
    path(s, [-78.2, PAVED[0], -32.8, -16.]);
    path(s, [-88.2, -78.2, -25., -18.6]);
    water(s, &corners([-83.2, -78.6, -32.4, -15.9]));
    s.block(GRANITE, [-80.9, -21.6, 5.2, 2.], 0.7, 1.05);
    gazebo(s, [-85.9, -21.6], PATH_M);
    flame(s, [-81.6, -24.8], 0.8);
    // Planted banks, and terraces that are seats and stairs up to the walk.
    for (i, area) in [
        [-71.8, -62., -12., -5.4],
        [-71.8, -62., 1., 12.],
        [-83., -79., -12., 18.],
    ]
    .into_iter()
    .enumerate()
    {
        s.block(GRANITE, plan(area), 0., PATH_M + 0.4);
        let [x0, x1, z0, z1] = area;
        let soil = [x0 + 0.4, x1 - 0.4, z0 + 0.4, z1 - 0.4];
        planting(s, soil, PATH_M + 0.5, i);
    }
    let steps = s.steps(6, 4, 2);
    for k in 0..steps {
        let [a, b] = [k, k + 1].map(|k| -61. + 6.5 * k as f32 / steps as f32);
        let y = PATH_M + (WALK - PATH_M) * (k as f32 + 1.) / steps as f32;
        s.block(CONCRETE, plan([a, b, -4.9, 3.]), 0., y);
    }
}

/// The garden of 2024 for the survivors of the residential schools.
pub(super) fn spirit_garden(s: &mut Site) {
    path(s, [-77., PAVED[0], 45., 81.4]);
    two_row_walk(s);
    lodge(s);
    water(
        s,
        &points(&[[-68.5, 33.3], [-62.1, 31.2], [-67.5, 51.2], [-71.4, 44.4]]),
    );
    turtle(s, [-67.1, 39.5]);
    canoe(s, [-60.5, 71.9]);
    inuksuk(s, [-57.4, 46.4]);
    // Corn, beans and squash, etched on three sheets of brass.
    for k in 0..3 {
        let x = -61.5 + 2.2 * k as f32;
        s.block(MUNTZ, [x, 60., 1.7, 0.08], PATH_M, PATH_M + 2.1);
    }
    for (i, area) in [
        [-88.6, -82.8, 43., 66.],
        [-76.4, -73., 62., 72.],
        [-59., -55.4, 50., 58.],
    ]
    .into_iter()
    .enumerate()
    {
        planting(s, area, GRASS_M + 0.15, i);
    }
}

/// The walk between its parts is a belt of white wampum with two purple rows: two vessels that
/// travel side by side and neither steers the other.
fn two_row_walk(s: &mut Site) {
    let belt = points(&[[-74., 25.], [-74., 44.], [-71.4, 54.], [-69., 81.4]]);
    band(s, WHITE, &belt, [-1.4, 1.4], [0.3, PATH_M + 0.03]);
    for side in [-0.55, 0.55] {
        let row = [side - 0.22, side + 0.22];
        band(s, WAMPUM, &belt, row, [0.3, PATH_M + 0.06]);
    }
}

/// The teaching lodge: bent ash under white cedar, with the sky let in along its ridge.
fn lodge(s: &mut Site) {
    let middle = Vec2::new(-82., 35.3);
    let [long, wide, high] = [6.9, 4.7, 4.9];
    let at = |u: f32, v: f32, out: f32| {
        let (sin, cos) = (PI / 2. * u).sin_cos();
        let way = Vec2::from_angle(TAU * v) * Vec2::new(long, wide) * (cos.powf(0.55) + out);
        point(middle + way, PATH_M - 0.2 + high * sin + out)
    };
    let [rows, cols] = [s.steps(8, 5, 3), s.steps(24, 14, 8)];
    airy(
        s,
        |s| s.shell(CEDAR, rows, cols, |u, v| at(u, v, 0.)),
        &[
            (point(middle, 2.), Vec3::new(1.7 * long, 4., 1.7 * wide)),
            (point(middle, 4.6), Vec3::new(1.2 * long, 1.3, 1.2 * wide)),
        ],
    );
    if !s.near() {
        return;
    }
    for k in 0..cols {
        let v = k as f32 / cols as f32;
        for i in 0..rows - 1 {
            let [a, b] = [i, i + 1].map(|i| at(i as f32 / rows as f32, v, 0.03));
            s.rod(TRUNK, a, b, 0.06);
        }
    }
    s.skin(GLASS, |s, c| {
        for k in [-1., 0., 1.] {
            let x = middle.x + 2.1 * k;
            s.block(
                c,
                [x, middle.y, 1.5, 1.5],
                high,
                PATH_M + high + 0.15 - 0.25 * k * k,
            );
        }
    });
    // The door looks east.
    let door = Front::new([-75.3, 37.], [-75.3, 34.6]);
    door.quad(s, SHADOW, [0., 2.4], [PATH_M, PATH_M + 2.2], 0.25);
}

/// Solomon King's turtle: ten stones, as tall as a person, looking to magnetic north.
fn turtle(s: &mut Site, [x, z]: [f32; 2]) {
    let mid = Vec2::new(x, z);
    // North on the plan is up it and to the left.
    let north = Vec2::from_angle(-PI / 2. - 0.47);
    let side = north.perp();
    s.turn(GRANITE, [x, z], &[(1.9, 0.), (1.8, 1.)]);
    let foot = 1.;
    let [rows, cols] = [s.steps(6, 4, 2), s.steps(18, 10, 6)];
    let shell = |u: f32, v: f32| {
        let (sin, cos) = (PI / 2. * u).sin_cos();
        let (b, a) = (TAU * v).sin_cos();
        // A ridge round each of the shell's plates.
        let plate = 1. + 0.05 * (6. * TAU * v).cos() * (1. - u);
        point(
            mid + (north * (1.55 * a) + side * (1.2 * b)) * cos * plate,
            foot + 0.45 + 1.2 * sin,
        )
    };
    airy(
        s,
        |s| s.shell(LIMESTONE, rows, cols, shell),
        &[(point(mid, foot + 0.9), Vec3::new(2.2, 1.5, 2.6))],
    );
    let mut stone = |along: f32, across: f32, r: f32, lo: f32, hi: f32| {
        let p = mid + north * along + side * across;
        let mid = (lo + hi) / 2.;
        s.roundel(
            LIMESTONE,
            p.into(),
            &[(r * 0.7, lo), (r, mid), (r * 0.6, hi)],
        );
    };
    stone(1.85, 0., 0.42, foot + 0.55, foot + 1.3);
    for [a, b] in [[1., 1.], [1., -1.], [-1., 1.], [-1., -1.]] {
        stone(a * 1.05, b * 0.95, 0.38, foot, foot + 0.65);
    }
}

/// Tannis Nielsen's canoe, eleven metres of cut steel.
fn canoe(s: &mut Site, [x, z]: [f32; 2]) {
    let way = Vec2::from_angle(0.5);
    let side = way.perp();
    let n = s.steps(20, 10, 4);
    let hull = |u: f32, v: f32| {
        let t = 2. * u - 1.;
        let half = 0.55 * (1. - t * t).max(0.).powf(0.7);
        let w = 2. * v - 1.;
        let sheer = 1.5 + 0.8 * t.abs().powi(5);
        let keel = 0.95 + 0.35 * t.abs().powi(4);
        let p = Vec2::new(x, z) + way * (5.5 * t) + side * (half * w);
        point(p, keel + (sheer - keel) * w.abs().powf(1.6))
    };
    airy(
        s,
        |s| s.shell(STEEL, n, 4, hull),
        &[-3., 0., 3.].map(|t| {
            let p = Vec2::new(x, z) + way * t;
            (point(p, 1.3), Vec3::new(2.6, 0.7, 1.9))
        }),
    );
    for t in [-2.6, 2.6] {
        let p = Vec2::new(x, z) + way * t;
        s.block(GRANITE, [p.x, p.y, 0.5, 0.5], 0., 1.02);
    }
}

fn inuksuk(s: &mut Site, [x, z]: [f32; 2]) {
    let y = PATH_M;
    for dx in [-0.35, 0.35] {
        s.block(GRANITE, [x, z + dx, 0.35, 0.35], y, y + 0.65);
    }
    s.block(GRANITE, [x, z, 0.4, 1.2], y + 0.65, y + 0.85);
    s.block(GRANITE, [x, z, 0.36, 0.6], y + 0.85, y + 1.15);
    s.block(GRANITE, [x, z, 0.34, 1.35], y + 1.15, y + 1.33);
    s.block(GRANITE, [x, z, 0.3, 0.3], y + 1.33, y + 1.6);
}

//! The Mogao Caves at Dunhuang: painted caves by the hundred in a cliff of gravel, and the tower
//! that keeps the wind off the tallest Buddha. `+x` runs north along the cliff, which looks out
//! along `+z` over the river.
use super::colossus::{Paint, Pose};
use super::*;
use crate::sculpt::carve;

const GRAVEL: Colour = [196, 170, 130];
const HOLLOW: Colour = [120, 98, 74];
const DUSK: Colour = [168, 142, 106];
const DESERT: Colour = [204, 180, 138];
const FACING: Colour = [190, 172, 142];
const DOOR: Colour = [112, 88, 70];
const HALF: Vec2 = Vec2::new(72., 36.);
/// The cliff's height, and where its face stands.
const TALL: f32 = 39.;
const FACE: f32 = 3.;
/// The shaft that holds the great Buddha: half its width, its back, and its height.
const SHAFT: [f32; 3] = [9.6, -17., 37.6];
/// Rows of caves: how high their floors are.
const ROWS: [f32; 3] = [1.2, 9.4, 17.6];

/// The mouths of the row `k`: where they are along the cliff.
fn mouths(k: usize) -> impl Iterator<Item = f32> {
    (0..17)
        .map(move |i| 7.4 * (i as f32 - 8.) + 2.6 * (spread(i * 3 + 17 * k) - 0.5))
        .filter(|x| x.abs() > 17.5 && x.abs() < 60.)
}

/// The cliff's bare rock, less than nothing inside. `caves` are the rows dug in it, and `shaft`
/// whether the great Buddha's room is.
fn rock(p: Vec3, caves: usize, shaft: bool) -> f32 {
    let gully = 1.5 * (0.11 * p.x + 0.6 * (0.05 * p.x).sin()).sin() + 0.6 * (0.37 * p.x).sin();
    let beds = 0.5 * (0.9 * p.y + 0.4 * (0.07 * p.x).sin()).sin();
    // Its ends turn back into the bank and come down with it.
    let bend = ((p.x.abs() - 50.) / 22.).max(0.).powi(2);
    let face = p.z - FACE - gully - beds + 0.1 * p.y + 20. * bend;
    let top = p.y - TALL - 0.06 * (FACE - p.z) + 0.8 * (0.2 * p.x).sin() + 9. * bend;
    let mut d = face
        .max(top)
        .max(-p.z - HALF.y + 1.)
        .max(p.x.abs() - HALF.x + 1.);
    for (k, y) in ROWS.into_iter().enumerate().take(caves) {
        for x in mouths(k) {
            let q = Vec3::new(
                (p.x - x).abs() - 1.3,
                (p.y - y - 1.5).abs() - 1.6,
                -p.z - 5.,
            );
            d = carve(d, q.max_element(), 0.3);
        }
    }
    if shaft {
        let [w, back, high] = SHAFT;
        // The room narrows toward his head.
        let q = Vec3::new(
            p.x.abs() - w + 0.09 * p.y,
            p.y - high,
            back - p.z + 0.06 * p.y,
        );
        d = carve(d, q.max_element().max(-p.y), 0.5);
    }
    d
}

pub(super) fn cliff(s: &mut Site) {
    let storeys = match s.phase {
        Some("caves") => 0,
        Some("four") => 4,
        Some("five") => 5,
        Some("seven") => 7,
        _ => 9,
    };
    let rows = if storeys == 0 { 1 } else { 3 };
    let shape = |p: Vec3| rock(p, rows, storeys > 0);
    s.block(DESERT, [0., 0.5 * HALF.y, 2. * HALF.x, HALF.y], 0., LOW);
    s.with_finish(Finish::Stone, |s| {
        let cell = [1.45, 2.4, 4.6][s.steps(0, 1, 2)];
        let (lo, hi) = (point(-HALF, -cell), point(HALF, TALL + 6.));
        s.rock_skin(shape, [lo, hi], cell, [HOLLOW, DUSK, GRAVEL], None);
        s.solid_rock(HALF, TALL + 4., 3., shape);
    });
    if storeys > 0 {
        buddha(s);
        tower(s, storeys);
    }
    if storeys == 9 {
        galleries(s);
    } else if storeys > 0 {
        porches(s);
    }
    // Poplars along the river's edge.
    for i in 0..s.steps(34, 24, 14) {
        let x = 134. * (spread(i * 5 + 1) - 0.5);
        let p = Vec2::new(x, 24. + 10. * spread(i * 3 + 2));
        if x.abs() > 9. {
            poplar(s, p, 9. + 7. * spread(i));
        }
    }
}

/// The Buddha to come, 35.5 m from his feet to the top of his head.
fn buddha(s: &mut Site) {
    let paint = Paint {
        skin: [226, 188, 140],
        robe: [160, 74, 52],
        hair: [58, 74, 92],
        fold: [92, 116, 88],
    };
    let at = Vec3::new(0., LOW, -10.4);
    s.carved_figure(Pose::Feet, paint, at, Vec2::Y, 35.5, [54, 26, 12]);
    s.block(DUSK, [0., -10.4, 13., 11.], 0., 11.6);
    s.block(GILDED, [0., -1.4, 11., 5.4], 0., LOW + 0.5);
    let room = [Vec3::new(-10., 0., -18.), Vec3::new(10., 40., 14.)];
    for y in [5., 16., 29.] {
        s.m.light(Vec3::new(0., y, 6.), 17., room);
    }
}

/// The wooden tower in front of him: `n` storeys against the cliff, open to him inside.
fn tower(s: &mut Site, n: usize) {
    let each = 37.4 / n as f32;
    for i in 0..n {
        let up = i as f32 / n as f32;
        // Wide below, narrow above, and each storey a step back.
        let w = if i == 0 { 13. } else { 11.6 - 3.4 * up * up };
        let (back, front) = (-2., 14.2 - 3. * up);
        let (lo, hi) = (each * i as f32, each * (i + 1) as f32);
        let wall = hi - 0.28 * each;
        for side in [-1., 1.] {
            let end = [side * (w - 0.3), 0.5 * (back + front), 0.6, front - back];
            s.block(OCHRE, end, lo, hi);
        }
        // The middle bay is a door below, and a window for his face and his hands above.
        let open = if i == 0 || (i * 9 / n) % 3 == 1 {
            2.1
        } else {
            0.
        };
        let sill = if i == 0 { lo } else { lo + 0.2 * each };
        for side in [-1., 1.] {
            let (a, b) = (open, w);
            s.block(OCHRE, [side * 0.5 * (a + b), front, b - a, 0.5], lo, hi);
        }
        if open > 0. {
            s.block(OCHRE, [0., front, 2. * open, 0.5], wall, hi);
            if sill > lo {
                s.block(OCHRE, [0., front, 2. * open, 0.5], lo, sill);
            }
        }
        if s.near() {
            let bays = 6;
            for k in 0..=bays {
                let x = 2. * w * (k as f32 / bays as f32 - 0.5);
                let r = 0.3;
                s.block(RED, [x, front + 0.4, 2. * r, 0.5], lo, wall);
            }
            for k in 0..bays {
                let x = 2. * w * ((k as f32 + 0.5) / bays as f32 - 0.5);
                if x.abs() > open + 0.8 {
                    let pane = [x, front + 0.3, 0.5 * w / 3., 0.14];
                    s.block(LIME, pane, lo + 0.25 * each, lo + 0.6 * each);
                }
            }
        }
        let out = 1.9 + 0.12 * each;
        s.cliff_eaves(GREY_TILE, [w, back, front], wall, [out, 0.26 * each]);
    }
    // The crown: an eight-sided roof that clears the cliff.
    let p = Vec2::new(0., 4.5);
    let y = 37.4;
    s.block(OCHRE, [0., 4.5, 12., 12.], y - 0.4, y + 0.2);
    s.post(OCHRE, p, &[(5.2, y), (5., y + 2.4)], 8);
    let roof = [
        (7.6, y + 2.3),
        (4., y + 3.7),
        (1.4, y + 5.4),
        (0.3, y + 6.6),
    ];
    s.with_finish(Finish::RoofTile, |s| s.post(GREY_TILE, p, &roof, 8));
    s.post(
        GILDED,
        p,
        &[(0.45, y + 6.4), (0.6, y + 7.2), (0., y + 8.6)],
        6,
    );
}

/// Wooden porches over some of the old caves.
fn porches(s: &mut Site) {
    for (k, y) in ROWS.into_iter().enumerate() {
        for (i, x) in mouths(k).enumerate() {
            if (i + k) % 3 != 0 {
                continue;
            }
            let z = FACE + 1.6 - 0.1 * y;
            s.block(TIMBER, [x, z + 0.6, 5., 3.2], y - 0.5, y - 0.1);
            for side in [-1., 1.] {
                s.block(RED, [x + side * 2.2, z + 1.9, 0.3, 0.3], y - 0.1, y + 3.2);
            }
            let p = Vec2::new(x, z + 0.6);
            s.swept_roof(GREY_TILE, p, Vec2::new(3.4, 2.5), 2., [y + 3.2, 1.3]);
        }
    }
}

/// The wall of the 1960s that holds the cliff up, with walks along it and a door on every cave.
fn galleries(s: &mut Site) {
    for side in [-1., 1.] {
        let (a, b) = (16., 58.);
        let (x, l) = (side * 0.5 * (a + b), b - a);
        for (k, y) in ROWS.into_iter().enumerate() {
            let z = FACE + 1.9 - 0.7 * k as f32;
            let top = y + 7.4;
            s.block(FACING, [x, z, l, 1.6], y - 0.9, top);
            s.block(FACING, [x, z + 1.8, l, 2.6], y - 0.9, y - 0.2);
            if s.near() {
                s.block(FACING, [x, z + 3., l, 0.16], y - 0.2, y + 0.8);
            }
            for x in mouths(k).filter(|x| x * side > a && x * side < b) {
                s.block(DOOR, [x, z + 0.8, 2.1, 0.16], y - 0.2, y + 2.8);
                if s.full() {
                    s.block(LIME, [x, z + 0.8, 2.7, 0.1], y + 2.8, y + 3.2);
                }
            }
        }
        // Stairs join the walks at the ends nearest the tower.
        for k in 0..2 {
            let z = FACE + 5. - 0.7 * k as f32;
            let [a, b] = [ROWS[k] - 0.2, ROWS[k + 1] - 0.2];
            let from = Vec3::new(side * 30., a, z);
            s.climb(FACING, from, Vec3::new(side * 19., b, z), 1.6, a - 0.6);
        }
    }
}

fn poplar(s: &mut Site, p: Vec2, h: f32) {
    let n = s.steps(7, 5, 4);
    s.post(BARK, p, &[(0.22, 0.), (0.12, 0.5 * h)], n);
    let r = 0.1 * h;
    let crown = [
        (0.4 * r, 0.18 * h),
        (r, 0.42 * h),
        (0.7 * r, 0.75 * h),
        (0., h),
    ];
    s.post([112, 134, 70], p, &crown, n);
}

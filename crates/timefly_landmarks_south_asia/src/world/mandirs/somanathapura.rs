//! The Keshava Temple of Somanathapura: three towers on one star-shaped platform, in a court
//! walled with little shrines. `+x` runs east.
use super::*;

const SOAPSTONE: Colour = [136, 134, 116];
const FLOOR: f32 = 1.;
const HALVES: Vec2 = Vec2::new(33., 26.5);

pub(super) fn court(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c = SOAPSTONE;
    cloister(s, phase == "hurt");
    // Star points swing round each shrine, and the platform repeats them.
    for (p, r) in [
        (Vec2::new(-8.6, 0.), 8.4),
        (Vec2::new(0.4, -7.6), 8.4),
        (Vec2::new(0.4, 7.6), 8.4),
    ] {
        star(s, c, p, r, [0., FLOOR]);
    }
    s.block(c, [6., 0., 22., 17.], 0., FLOOR);
    s.climb(
        c,
        Vec3::new(19.4, 0., 0.),
        Vec3::new(17., FLOOR, 0.),
        4.,
        0.,
    );
    for (i, p) in [
        Vec2::new(-8.6, 0.),
        Vec2::new(0.4, -7.6),
        Vec2::new(0.4, 7.6),
    ]
    .into_iter()
    .enumerate()
    {
        tower(s, c, p, phase == "hurt" && i == 1);
    }
    // The hall between them, with stone screens for windows.
    s.block(c, [1.6, 0., 14., 11.4], FLOOR, 6.4);
    s.block(c, [10.6, 0., 9., 10.], FLOOR, FLOOR + 2.2);
    s.block(SHADE, [10.6, 0., 8.6, 9.6], FLOOR + 2.2, 5.6);
    if s.near() {
        for i in 0..9 {
            let x = 6.6 + i as f32;
            for side in [-1., 1.] {
                s.block(c, [x, side * 4.86, 0.36, 0.36], FLOOR + 2.2, 5.6);
            }
        }
        bands(s, c);
    }
    let roof = [5.4, 0., 21., 12.2];
    s.block(c, roof, 5.6, 6.8);
    s.taper(c, [5.4, 0., 22.6, 13.8], 5., 5.6, [21., 12.2]);
    s.block(SHADE, [15.12, 0., 0.12, 1.6], FLOOR, 4.4);
    s.block(c, [25., 0., 0.8, 0.8], 0., 6.4);
}

/// A sixteen-pointed star between two heights.
fn star(s: &mut Site, c: Colour, p: Vec2, r: f32, [lo, hi]: [f32; 2]) {
    let n = if s.near() { 32 } else { 16 };
    let line: Vec<_> = (0..n)
        .map(|i| {
            let k = if s.near() && i % 2 == 1 { 0.88 } else { 1. };
            p + radial(i, n) * r * k
        })
        .collect();
    s.polygon(c, &line, lo, hi);
}

fn tower(s: &mut Site, c: Colour, p: Vec2, broken: bool) {
    let r = 5.4;
    star(s, c, p, r, [FLOOR, 6.2]);
    star(s, c, p, 1.1 * r, [5.6, 6.4]);
    let n = s.steps(7, 5, 3);
    let last = if broken { n / 2 } else { n };
    let top = 11.8;
    let k = |i: usize| r * (1. - 0.72 * (i as f32 / n as f32).powf(1.5));
    let y = |i: usize| 6.4 + (top - 6.4) * i as f32 / n as f32;
    for i in 0..last {
        star(s, c, p, k(i), [y(i), y(i) + 0.62 * (y(1) - y(0))]);
        star(s, c, p, 0.9 * k(i), [y(i), y(i + 1)]);
    }
    if !broken {
        s.wheel_and_pot(c, p, top, 1.2);
    }
}

/// Six thin bands of elephants, riders and scrolls round the foot of the walls.
fn bands(s: &mut Site, c: Colour) {
    for (i, y) in [1.2, 1.7, 2.2].into_iter().enumerate() {
        for p in [
            Vec2::new(-8.6, 0.),
            Vec2::new(0.4, -7.6),
            Vec2::new(0.4, 7.6),
        ] {
            star(s, c, p, 5.75 - 0.08 * i as f32, [y, y + 0.28]);
        }
    }
    for side in [-1., 1.] {
        for i in 0..11 {
            // Elephants stand at the points of the platform.
            if i % 2 == 0 {
                let a = side * (0.5 + 0.22 * i as f32);
                let p = Vec2::new(-1., 0.) + Vec2::from_angle(a) * Vec2::new(18.2, 17.4);
                if p.x < 15. {
                    s.elephant(c, p, Vec2::from_angle(a), 0., 1.5);
                }
            }
        }
    }
}

fn cloister(s: &mut Site, hurt: bool) {
    let c = SOAPSTONE;
    let [l, w] = [2. * HALVES.x, 2. * HALVES.y];
    for side in [-1., 1.] {
        let v = side * (HALVES.y - 2.);
        let u = side * (HALVES.x - 2.);
        if hurt && side > 0. {
            s.rooms_left(c, [0., v, l, 4.], [16, 1], 0.7, [0., 2.2]);
        } else {
            row_of_cells(s, c, [0., v, l, 4.], side);
        }
        if side < 0. {
            s.placed(Vec2::new(u, 0.), 0.5 * PI, |s| {
                row_of_cells(s, c, [0., 0., w - 8., 4.], 1.);
            });
        } else {
            for half in [-1., 1.] {
                s.block(c, [u, half * (HALVES.y - 11.4), 4., 14.8], 0., 4.4);
            }
            s.pillared(c, [u - 1., 0., 6., 14.], [0.9, 4.8], [3, 5]);
        }
    }
}

/// A range of cells with a walk before them. `side` is where the outer wall stands.
fn row_of_cells(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], side: f32) {
    s.block(c, [x, z, l, w], 0., 0.8);
    s.block(c, [x, z + side * 0.28 * w, l, 0.44 * w], 0.8, 4.2);
    s.block(c, [x, z, l, w + 0.6], 3.7, 4.4);
    let n = s.steps(18, 10, 0);
    for i in 0..n {
        let u = x + l * ((i as f32 + 0.5) / n as f32 - 0.5);
        s.block(c, [u, z - side * 0.4 * w, 0.42, 0.42], 0.8, 3.7);
        let door = z + side * 0.055 * w;
        s.block(SHADE, [u + 0.5 * l / n as f32, door, 0.9, 0.1], 0.8, 2.6);
    }
}

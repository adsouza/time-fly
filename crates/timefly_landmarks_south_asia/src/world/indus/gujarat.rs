//! Two Friday mosques of Gujarat, built with the hands and habits of temple masons: Champaner's,
//! with its pair of minarets, and Ahmedabad's, which lost its own in an earthquake. `+x` runs
//! east, from the prayer hall into the court.
use super::*;

const STONE: Colour = [196, 158, 112];
const GREY_DOME: Colour = [172, 156, 132];
const PAVING: Colour = [218, 200, 168];
const JUNGLE: Colour = [88, 118, 62];

/// A minaret of several stages, each drawn in from the last, with balconies between.
fn minaret(s: &mut Site, p: Vec2, lo: f32, [r, h]: [f32; 2], stages: usize) {
    let n = s.steps(16, 8, 8);
    for i in 0..stages {
        let step = h / stages as f32;
        let (a, b) = (lo + step * i as f32, lo + step * (i + 1) as f32);
        let q = r * (1. - 0.13 * i as f32);
        s.post(STONE, p, &[(q, a), (0.92 * q, b - 0.5)], n);
        if s.near() {
            let ledge = [(0.95 * q, b - 0.9), (1.4 * q, b - 0.4), (1.4 * q, b)];
            s.post(STONE, p, &ledge, n);
            for y in [0.35, 0.65] {
                let y = a + step * y;
                s.post(STONE, p, &[(1.08 * q, y), (1.08 * q, y + 0.35)], n);
            }
        } else {
            s.post(STONE, p, &[(1.1 * q, b - 0.5), (1.1 * q, b)], n);
        }
    }
}

/// A cloister one bay deep along the court's edge from `a` to `b`, roofed toward `back`.
fn cloister(s: &mut Site, [a, b]: [Vec2; 2], back: Vec2, lo: f32, h: f32) {
    let gap = 4.4;
    let n = (a.distance(b) / gap).round() as usize;
    for i in 0..=n {
        if !s.near() && i % 3 > 0 {
            continue;
        }
        let p = a.lerp(b, i as f32 / n as f32);
        s.block(STONE, [p.x, p.y, 0.6, 0.6], lo, lo + h);
    }
    let deep = 4.4;
    let mid = 0.5 * (a + b) + back * 0.5 * deep;
    let along = (b - a).abs() + back.abs() * deep;
    let size = along + Vec2::splat(0.8);
    s.block(STONE, [mid.x, mid.y, size.x, size.y], lo + h, lo + h + 0.7);
    let wall = 0.5 * (a + b) + back * (deep + 0.3);
    let size = (b - a).abs() + back.abs() * 0.8 + (Vec2::ONE - back.abs()) * 0.8;
    s.block(STONE, [wall.x, wall.y, size.x, size.y], 0., lo + h + 1.5);
}

/// Pillars by the hundred under a flat roof with rows of domes on it, open in front.
fn hall(s: &mut Site, [x, z, l, w]: [f32; 4], lo: f32, h: f32, domes: [usize; 2], lofty: [f32; 2]) {
    let (n, m) = ((l / 3.3) as usize, (w / 3.4) as usize);
    for i in 0..n {
        for j in 0..m {
            let sparse = if s.full() { 1 } else { 3 };
            if (i + j) % sparse > 0 || (!s.near() && i + 1 < n) {
                continue;
            }
            let p = [
                x + (l - 3.) * (i as f32 / (n - 1) as f32 - 0.5),
                z + (w - 3.) * (j as f32 / (m - 1) as f32 - 0.5),
            ];
            s.block(STONE, [p[0], p[1], 0.62, 0.62], lo, lo + h);
        }
    }
    s.block(STONE, [x - 0.5 * l + 0.6, z, 1.2, w], 0., lo + h);
    for side in [-1., 1.] {
        s.block(STONE, [x, z + side * (0.5 * w - 0.5), l, 1.], 0., lo + h);
    }
    s.block(STONE, [x, z, l + 0.6, w + 0.6], lo + h, lo + h + 0.9);
    let roof = lo + h + 0.9;
    let [rows, cols] = domes;
    for i in 0..rows {
        for j in 0..cols {
            let p = Vec2::new(
                x + l * ((i as f32 + 0.5) / rows as f32 - 0.5),
                z + w * ((j as f32 + 0.5) / cols as f32 - 0.5),
            );
            let central = 2 * j + 1 == cols;
            let r = 0.36 * (l / rows as f32).min(w / cols as f32);
            let lift = if central { lofty[0] } else { 0. };
            if central && lift > 0. {
                // A gallery of pillars lifts the middle domes into the light.
                let half = 1.12 * r;
                let k = s.steps(5, 3, 2);
                for side in [-1., 1.] {
                    for e in 0..k {
                        let u = 2. * half * (e as f32 / (k - 1) as f32 - 0.5);
                        for q in [[p.x + u, p.y + side * half], [p.x + side * half, p.y + u]] {
                            s.block(STONE, [q[0], q[1], 0.45, 0.45], roof, roof + lift);
                        }
                    }
                }
                let top = roof + lift;
                s.block(STONE, [p.x, p.y, 2.5 * r, 2.5 * r], top, top + 0.6);
            }
            let y = roof + if lift > 0. { lift + 0.6 } else { 0. };
            let r = if central { lofty[1] * r } else { r };
            let n = s.steps(20, 12, 8);
            s.post(GREY_DOME, p, &[(r, y), (r, y + 0.5)], n);
            s.cupola(GREY_DOME, p, y + 0.5, r, 0.95 * r);
            if s.near() {
                let y = y + 0.4 + 0.95 * r;
                s.post(STONE, p, &[(0.3, y), (0.34, y + 0.5), (0., y + 1.1)], 6);
            }
        }
    }
}

pub(super) fn champaner(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let lo = 1.5;
    s.block(PAVING, [0., 0., 68., 56.], 0., lo);
    hall(s, [-20.4, 0., 27., 54.], lo, 6.2, [3, 5], [4.4, 1.25]);
    // The front: a tall middle with a pointed door between the minarets, and two lower doors.
    let face = Vec2::new(-6.2, 0.);
    let doors = [[0., 4.2, 6.8]];
    s.gateway(STONE, face, [lo, lo + 13.5], [13., 1.6], &doors);
    for side in [-1., 1.] {
        let p = face + Vec2::Y * side * 16.7;
        let doors = [[-4.6, 3., 4.8], [4.6, 3., 4.8]];
        s.gateway(STONE, p, [lo, lo + 8.2], [20.5, 1.4], &doors);
        let p = Vec2::new(face.x + 0.8, side * 5.);
        // A gun knocked one of them short in 1812.
        let short = matches!(phase, "shelled" | "now") && side > 0.;
        let (h, stages) = if short { (27.4, 4) } else { (30., 5) };
        minaret(s, p, 0., [1.75, h], stages);
        let r = 1.1;
        s.cupola(STONE, p, h, r, 1.9);
        let ends = [7., 27.].map(|z| Vec2::new(face.x, side * z));
        s.merlons(STONE, ends, lo + 8.2, 1.5, [0.9, 0.9, 0.5]);
        for x in [-33., 33.] {
            let p = Vec2::new(x, side * 27.);
            minaret(s, p, 0., [1.2, 12.], 3);
            s.cupola(STONE, p, 12., 0.8, 1.2);
        }
        cloister(
            s,
            [Vec2::new(-4., side * 23.), Vec2::new(29., side * 23.)],
            Vec2::Y * side,
            lo,
            4.,
        );
        cloister(
            s,
            [Vec2::new(29., side * 4.), Vec2::new(29., side * 23.)],
            Vec2::X,
            lo,
            4.,
        );
    }
    let ends = [-6., 6.].map(|z| Vec2::new(face.x, z));
    s.merlons(STONE, ends, lo + 13.5, 1.5, [0.9, 1., 0.5]);
    porch(s, Vec2::new(39., 0.), lo);
    if matches!(phase, "lost" | "shelled") {
        for i in 0..s.steps(36, 20, 8) {
            let p = Vec2::new(
                8. + 36. * (spread(i * 3) - 0.5),
                40. * (spread(i * 7 + 2) - 0.5),
            );
            s.tree(p, lo, 4. + 5. * spread(i + 3));
        }
        for i in 0..s.steps(24, 12, 5) {
            let p = [
                -20. + 24. * (spread(i * 5) - 0.5),
                48. * (spread(i * 3 + 1) - 0.5),
            ];
            let top = lo + 7.1;
            s.taper(
                JUNGLE,
                [p[0], p[1], 3., 3.],
                top,
                top + 1. + spread(i),
                [1.4, 1.2],
            );
        }
    }
}

/// The domed eastern porch with windows of cut stone.
fn porch(s: &mut Site, p: Vec2, lo: f32) {
    s.block(PAVING, [p.x, p.y, 10., 10.], 0., lo);
    s.climb(
        PAVING,
        Vec3::new(p.x + 9., 0., 0.),
        Vec3::new(p.x + 5., lo, 0.),
        4.,
        0.,
    );
    let doors = [[3., 4.2], [3., 4.2], [2., 3.4], [2., 3.4]];
    s.room(STONE, [p.x, p.y, 9.4, 9.4], 0.9, [lo, lo + 6.], doors);
    s.block(STONE, [p.x, p.y, 10.4, 10.4], lo + 6., lo + 6.7);
    s.dome_on(GREY_DOME, [p.x, p.y], lo + 6.7, 3.8, 3.4);
}

/// The front of the prayer hall at Ahmedabad.
const FRONT: f32 = -29.;

pub(super) fn ahmedabad(s: &mut Site) {
    let shaking = s.phase == Some("shaking");
    let lo = 1.2;
    s.block(PAVING, [0., 0., 119., 79.], 0., lo);
    hall(s, [-44.4, 0., 30., 66.], lo, 6.6, [3, 5], [4., 1.2]);
    let face = Vec2::new(FRONT, 0.);
    // The great arch between the feet of the two towers.
    s.gateway(
        STONE,
        face,
        [lo, lo + 14.4],
        [15.4, 2.2],
        &[[0., 6.6, 10.4]],
    );
    let ends = [-7.4, 7.4].map(|z| Vec2::new(face.x, z));
    s.merlons(STONE, ends, lo + 14.4, 1.4, [0.9, 1.1, 0.5]);
    for side in [-1., 1.] {
        let p = Vec2::new(FRONT + 0.9, side * 6.);
        let h = if shaking { 38. } else { 15.6 };
        minaret(s, p, 0., [1.9, h], if shaking { 6 } else { 3 });
        if shaking {
            s.cupola(STONE, p, h, 1.1, 1.8);
        }
        let p = face + Vec2::Y * side * 13.2;
        s.gateway(STONE, p, [lo, lo + 10.6], [11., 1.8], &[[0., 5., 7.4]]);
        let ends = [7.8, 18.6].map(|z| Vec2::new(face.x, side * z));
        s.merlons(STONE, ends, lo + 10.6, 1.4, [0.9, 1., 0.5]);
        for i in 0..5 {
            let z = side * (20. + 3.2 * i as f32);
            s.block(STONE, [FRONT, z, 0.7, 0.7], lo, lo + 6.6);
        }
        let ends = [18.8, 33.].map(|z| Vec2::new(face.x + 0.2, side * z));
        s.merlons(STONE, ends, lo + 7.5, 1.4, [0.9, 0.9, 0.5]);
        cloister(
            s,
            [
                Vec2::new(FRONT + 4., side * 33.5),
                Vec2::new(53., side * 33.5),
            ],
            Vec2::Y * side,
            lo,
            4.8,
        );
        cloister(
            s,
            [Vec2::new(53., side * 3.), Vec2::new(53., side * 33.5)],
            Vec2::X,
            lo,
            4.8,
        );
    }
    // The tank where people wash, under its own roof.
    let tank = [17., 2., 12., 18.];
    s.block(POOL, [17., 2., 7.4, 13.8], lo - 0.3, lo + 0.25);
    s.slab_round(PAVING, tank, &[[17., 2., 7.4, 13.8]], lo - 0.3, lo + 0.5);
    for side in [-1., 1.] {
        for i in 0..4 {
            let z = 2. + 5. * (i as f32 - 1.5);
            s.block(STONE, [17. + side * 4.6, z, 0.5, 0.5], lo, lo + 4.);
        }
    }
    s.slab_round(STONE, tank, &[[17., 2., 7.4, 13.8]], lo + 4., lo + 4.4);
}

//! Somapura Mahavihara at Paharpur: a square of 177 cells round a cross-shaped temple that climbs
//! in terraces. `+x` runs a little south of east, square to the walls.
use super::*;

/// The square's half width, and how deep the ranges of cells are.
const HALF: f32 = 137.;
const DEEP: f32 = 9.6;
const EAVES: f32 = 5.;
const CLAY: Colour = [186, 112, 76];

/// The cross in plan at each terrace: four oblongs laid over one another.
const CROSS: [[f32; 2]; 4] = [[95., 26.], [26., 108.], [74., 52.], [52., 82.]];

pub(super) fn monastery(s: &mut Site) {
    let phase = s.phase.unwrap_or("dug");
    match phase {
        "great" => {
            ranges(s);
            temple(s, BRICK, [5., 11.5, 18.]);
            crown(s);
        }
        "lost" => hill(s),
        _ => {
            remains(s);
            temple(s, OLD_BRICK, [3.4, 9., 14.]);
            s.rooms_left(OLD_BRICK, [0., 0., 21., 21.], [1, 1], 4., [14., 4.4]);
            s.block(OLD_BRICK, [0., 0., 12., 12.], 14., 21.);
        }
    }
}

/// The three terraces, each a smaller cross on the last, and the stair on the north.
fn temple(s: &mut Site, c: Colour, tops: [f32; 3]) {
    let mut lo = 0.;
    for (i, hi) in tops.into_iter().enumerate() {
        let k = [1., 0.72, 0.46][i];
        for [l, w] in CROSS {
            s.block(c, [0., 0., k * l, k * w], lo, hi);
        }
        // Rows of fired-clay plaques run round the foot of each wall.
        if s.near() {
            for [l, w] in CROSS {
                let at = [0., 0., k * l + 0.3, k * w + 0.3];
                s.block(CLAY, at, lo + 1.3, lo + 2.4);
                s.block(c, [0., 0., k * l + 0.7, k * w + 0.7], hi - 0.8, hi - 0.35);
            }
        }
        lo = hi;
    }
    let foot = Vec3::new(0., 0., -66.);
    let head = Vec3::new(0., tops[0], -54.);
    s.climb(c, foot, head, 9., 0.);
    let head = [Vec3::new(0., tops[0], -48.), Vec3::new(0., tops[1], -38.9)];
    s.climb(c, head[0], head[1], 6., tops[0] - 0.4);
}

/// What stood on top is not known. A square tower with four halls about it is drawn.
fn crown(s: &mut Site) {
    let base = 18.;
    for k in 0..4 {
        let p = radial(k, 4) * 14.;
        s.block(BRICK, [p.x, p.y, 9., 9.], 11.5, 20.);
        s.taper(TILE, [p.x, p.y, 10.4, 10.4], 20., 24., [1., 1.]);
    }
    let n = s.steps(7, 5, 2);
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|j| j as f32 / n as f32);
        let [wide, next] = [a, b].map(|t| 17. - 10. * t * t);
        let [lo, hi] = [a, b].map(|t| base + 22. * t);
        s.taper(BRICK, [0., 0., wide, wide], lo, hi, [next, next]);
        if s.near() {
            s.block(CLAY, [0., 0., wide + 0.6, wide + 0.6], lo, lo + 0.6);
        }
    }
    let line = [
        (3., 40.),
        (4.6, 41.),
        (4.4, 42.6),
        (2., 43.6),
        (1.2, 45.),
        (0., 48.),
    ];
    s.post(GOLD, Vec2::ZERO, &line, s.steps(20, 12, 7));
}

/// The four ranges of cells with a verandah inside, and the great gate on the north.
fn ranges(s: &mut Site) {
    for k in 0..4 {
        s.placed(Vec2::ZERO, 0.5 * PI * k as f32, |s| {
            // Local `-z` is outward. The north side is open at its gate.
            let runs: &[[f32; 2]] = if k == 0 {
                &[[-HALF, -4.], [4., HALF]]
            } else {
                &[[-HALF, HALF]]
            };
            let z = 0.5 * DEEP - HALF;
            for [a, b] in runs {
                let at = [0.5 * (a + b), z, b - a, DEEP];
                s.block(BRICK, at, 0., EAVES);
                s.block(TILE, at, EAVES, EAVES + 0.4);
            }
            let inner = z + 0.5 * DEEP;
            let long = 2. * (HALF - DEEP);
            s.block(BRICK, [0., inner + 1.4, long, 2.8], 0., 0.62);
            s.block(TILE, [0., inner + 1.4, long, 3.], 3.9, 4.3);
            let n = s.steps(44, 22, 0);
            for i in 0..n {
                let x = long * ((i as f32 + 0.5) / n as f32 - 0.5);
                s.block(TIMBER, [x, inner + 2.5, 0.35, 0.35], 0.62, 3.9);
                if x.abs() > 6. || k > 0 {
                    let gap = 0.5 * long / n as f32;
                    s.block(SHADE, [x + gap, inner + 0.06, 1.1, 0.12], 0.62, 2.7);
                }
            }
            if k > 0 {
                // A taller hall in the middle of the other three sides.
                s.block(BRICK, [0., z, 24., DEEP], EAVES, 8.4);
                s.taper(TILE, [0., z, 25., DEEP + 1.], 8.4, 11., [14., 1.]);
                let foot = Vec3::new(0., 0., inner + 11.);
                let head = Vec3::new(0., 0.62, inner + 2.8);
                s.climb(BRICK, foot, head, 4., 0.);
            } else {
                gate(s);
            }
        });
    }
}

fn gate(s: &mut Site) {
    for side in [-1., 1.] {
        s.block(BRICK, [side * 10., 6. - HALF, 12., 12.], 0., 9.);
        s.block(BRICK, [side * 10., 20. - HALF, 9., 10.], 0., 6.4);
    }
    s.block(BRICK, [0., 6. - HALF, 8., 12.], 5., 9.);
    s.taper(TILE, [0., 6. - HALF, 33., 13.], 9., 12.6, [20., 1.]);
}

fn remains(s: &mut Site) {
    for k in 0..4 {
        s.placed(Vec2::ZERO, 0.5 * PI * k as f32, |s| {
            let z = 0.5 * DEEP - HALF;
            for side in [-1., 1.] {
                let at = [side * 0.5 * (HALF + 4.), z - 2.9, HALF - 4., 3.8];
                s.broken(OLD_BRICK, at, 0., 2.6);
                let at = [side * 0.5 * (HALF + 4.), z + 4.2, HALF - 4., 1.2];
                s.broken(OLD_BRICK, at, 0., 1.4);
            }
            let n = s.steps(44, 22, 0);
            for i in 0..=n {
                let x = 2. * (HALF - DEEP) * (i as f32 / n.max(1) as f32 - 0.5);
                let hi = 1.2 + 0.7 * spread(i * 3 + k);
                s.block(OLD_BRICK, [x, z + 1.4, 1.3, 4.8], 0., hi);
            }
            let foot = [0., z + 8.6, 2. * (HALF - DEEP), 2.6];
            s.block(OLD_BRICK, foot, 0., 0.62);
            if k == 0 {
                for side in [-1., 1.] {
                    s.block(OLD_BRICK, [side * 9., z + 2., 9., 13.], 0., 2.4);
                }
            }
        });
    }
}

/// The hill that gave Paharpur its name.
fn hill(s: &mut Site) {
    let line = [
        (50., 0.),
        (41., 5.),
        (30., 11.),
        (17., 17.6),
        (7., 22.),
        (0., 23.),
    ];
    s.mound(TURF, &line, 5.);
    for k in 0..4 {
        s.placed(Vec2::ZERO, 0.5 * PI * k as f32, |s| {
            let at = [0., 7. - HALF, 2. * HALF, 14.];
            s.taper(TURF, at, 0., 3., [2. * HALF - 10., 4.]);
        });
    }
    s.forest([0., 0., 268., 268.], s.steps(120, 70, 30), [6., 13.], |p| {
        let r = p.length();
        let edge = p.x.abs().max(p.y.abs());
        if r < 48. {
            Some(23. * (1. - r / 50.).powf(1.3) - 0.8).filter(|y| *y > 0.)
        } else {
            (edge < 118.).then_some(0.)
        }
    });
}

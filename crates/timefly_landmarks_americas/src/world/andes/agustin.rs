//! Mesita B at San Agustín: three burial mounds, each with its painted guardians standing under
//! great slabs, and more statues in the grass round them. `+x` runs east.
use super::*;

const ROCK: Colour = [150, 142, 128];
const SLAB: Colour = [132, 126, 116];
const YELLOW: Colour = [214, 172, 72];
const RED: Colour = [170, 62, 44];
const BLACK: Colour = [50, 46, 46];
const PALE: Colour = [226, 218, 200];
const TIN: Colour = [120, 104, 86];

/// The three mounds: their middles, radii and heights.
const MOUNDS: [([f32; 2], f32, f32); 3] = [
    ([-32., 0.], 14.5, 4.2),
    ([2., 20.], 15., 4.),
    ([6., -28.], 14., 3.8),
];

pub(super) fn mesita(s: &mut Site) {
    let painted = s.phase == Some("painted");
    let lost = s.phase == Some("lost");
    for (k, ([x, z], r, h)) in MOUNDS.into_iter().enumerate() {
        s.placed(Vec2::new(x, z), 0., |s| mound(s, [r, h], k));
        if lost {
            // One tall head still shows above the brush.
            s.taper(
                ROCK,
                [x, z + 0.75 * r, 1.4, 1.],
                0.,
                1.8 + 0.5 * k as f32,
                [1., 0.8],
            );
            continue;
        }
        shrine(s, Vec2::new(x, z + 0.94 * r), k, painted);
        if s.phase == Some("park") {
            // A light roof keeps the rain off the statues now.
            let at = [x, z + 0.94 * r + 1., 11., 8.];
            for (a, b) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                let p = Vec2::new(at[0] + a * 5., at[1] + b * 3.6);
                s.post(TIMBER, p, &[(0.12, 0.), (0.12, 6.)], 6);
            }
            s.gable(TIN, at, 5.9, 1.5);
        }
    }
    let n = 14;
    for i in 0..n {
        let p = Vec2::new(
            -46. + 92. * (i as f32 + 0.5) / n as f32,
            if i % 2 == 0 { 34. } else { -12. } - 9. * spread(i + 2),
        );
        let near = MOUNDS
            .iter()
            .any(|(m, r, _)| p.distance((*m).into()) < r + 5.);
        if near {
            continue;
        }
        if lost {
            if i % 3 == 0 {
                s.taper(ROCK, [p.x, p.y, 1.5, 1.], 0., 0.9, [0.9, 0.6]);
            }
        } else {
            idol(s, p, 0., 1.6 + 1.6 * spread(i * 5), i, painted);
        }
    }
    // The eagle holding a snake, and the tall one between the mounds.
    if !lost {
        idol(s, Vec2::new(-14., -13.), 0., 3.9, 1, painted);
        idol(s, Vec2::new(25., 2.), 0., 3.6, 2, painted);
    }
    let trees = if lost { 60 } else { 16 };
    s.forest([0., 0., 104., 84.], trees, [5., 11.], |p| {
        let clear = MOUNDS
            .iter()
            .all(|(m, r, _)| p.distance((*m).into()) > r + 3.);
        let edge = p.x.abs() > 44. || p.y.abs() > 36.;
        (clear && (lost || edge)).then_some(0.)
    });
}

/// A low mound of earth, its front cut back for the stone chamber.
fn mound(s: &mut Site, [r, h]: [f32; 2], k: usize) {
    let c = if k.is_multiple_of(2) { GRASS } else { MOSS };
    let line = [
        (r, 0.),
        (0.86 * r, 0.45 * h),
        (0.55 * r, 0.86 * h),
        (0.2 * r, h),
        (0., h),
    ];
    s.mound(c, &line, 2.);
}

/// A chamber of slabs before a mound: a god between two warriors, under one great stone.
fn shrine(s: &mut Site, p: Vec2, k: usize, painted: bool) {
    let h = [3.1, 3.4, 2.9][k];
    s.block(SLAB, [p.x, p.y + 1., 9., 7.], 0., 0.62);
    let z = p.y + 1.6;
    idol(s, Vec2::new(p.x, z - 0.8), 0.6, h - 0.1, 3 * k, painted);
    for side in [-1., 1.] {
        let q = Vec2::new(p.x + side * 2.5, z + 1.1);
        idol(s, q, 0.6, 0.78 * h, 3 * k + 1, painted);
        // A small helper crouches on each warrior's head and holds up the roof.
        s.block(ROCK, [q.x, q.y, 0.9, 0.8], 0.6 + 0.78 * h, 0.62 + h);
        s.block(SLAB, [p.x + side * 3.7, z - 0.4, 0.4, 5.], 0.6, 0.6 + h);
    }
    s.block(SLAB, [p.x, z - 2.7, 7., 0.4], 0.6, 0.6 + h);
    s.taper(SLAB, [p.x, z - 0.2, 8.6, 6.], 0.6 + h, 1.2 + h, [8., 5.4]);
}

/// A stone guardian looking south: a great head with a cat's fangs over a short body, its hands
/// on its breast.
fn idol(s: &mut Site, p: Vec2, lo: f32, h: f32, kind: usize, painted: bool) {
    let (w, d) = (0.36 * h, 0.22 * h);
    let y = |t: f32| lo + t * h;
    let robe = if painted {
        [YELLOW, RED, PALE][kind % 3]
    } else {
        ROCK
    };
    let skin = if painted {
        [RED, YELLOW, YELLOW][kind % 3]
    } else {
        ROCK
    };
    s.taper(robe, [p.x, p.y, w, d], lo, y(0.56), [1.04 * w, d]);
    s.taper(
        skin,
        [p.x, p.y, 1.16 * w, 1.1 * d],
        y(0.56),
        y(0.9),
        [1.1 * w, 1.05 * d],
    );
    let cap = if painted { BLACK } else { ROCK };
    s.taper(
        cap,
        [p.x, p.y, 1.2 * w, 1.14 * d],
        y(0.9),
        y(1.),
        [0.9 * w, 0.9 * d],
    );
    if !s.near() {
        return;
    }
    let (dark, tooth) = if painted { (BLACK, PALE) } else { (SOOT, SLAB) };
    let front = p.y + 0.55 * d;
    let mut mark = |c: Colour, u: f32, wide: f32, a: f32, b: f32, deep: f32| {
        s.block(c, [p.x + u * w, front, wide * w, deep * d], y(a), y(b));
    };
    mark(dark, 0., 0.72, 0.6, 0.67, 0.12);
    for side in [-1., 1.] {
        mark(tooth, side * 0.22, 0.1, 0.585, 0.665, 0.2);
        mark(dark, side * 0.27, 0.3, 0.77, 0.83, 0.12);
        mark(tooth, side * 0.27, 0.1, 0.785, 0.815, 0.18);
        mark(skin, side * 0.3, 0.36, 0.34, 0.42, 0.2);
    }
    mark(skin, 0., 0.4, 0.69, 0.75, 0.34);
}

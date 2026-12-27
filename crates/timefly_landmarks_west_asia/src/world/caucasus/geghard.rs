//! Geghard, the Monastery of the Spear: half of it was built, and the other half was cut down into
//! the cliff from holes in what are now its roofs. A fly can go in and look up at the light.
//!
//! `+x` is east, `+z` south. The cliff is on the north side.
use super::*;

const GREY: Colour = [150, 140, 128];
const DARK: Colour = [122, 112, 104];
const ROCK: Colour = [146, 124, 106];
const CRAG: Colour = [122, 104, 92];
const CUT: Colour = [138, 122, 108];
const HALF: Vec2 = Vec2::new(56., 42.);
const TOP: f32 = 7.6;

/// A room cut in the cliff: `[x, z, length, width]`, floor, ceiling, and the doors on its sides
/// `-x`, `+x`, `-z`, `+z`.
struct Room {
    at: [f32; 4],
    lo: f32,
    hi: f32,
    doors: [[f32; 2]; 4],
}

const SPRING: Room = Room {
    at: [-7.6, -15.4, 7., 8.],
    lo: 0.,
    hi: 7.,
    doors: [[0.; 2], [0.; 2], [0.; 2], [1.8, 2.8]],
};
const HALL: Room = Room {
    at: [1.2, -14.8, 8., 7.],
    lo: 0.,
    hi: 6.,
    doors: [[0.; 2], [1.6, 2.6], [0.; 2], [1.8, 2.8]],
};
const TOMB: Room = Room {
    at: [9.6, -17.6, 7., 7.6],
    lo: 0.,
    hi: 8.,
    doors: [[1.6, 2.6], [0.; 2], [0.; 2], [0.; 2]],
};
const UPPER: Room = Room {
    at: [-8., -26., 10., 9.],
    lo: 9.,
    hi: 14.6,
    doors: [[1.8, 2.6], [0.; 2], [0.; 2], [0.; 2]],
};

/// The cliff over the court.
fn cliff(p: Vec2) -> f32 {
    let back = -p.y - 10.6 - 5. * (0.05 * p.x).sin().powi(2) - 0.07 * p.x.abs();
    let lift = (0.31 * p.x).sin() * (0.27 * p.y).cos();
    let rise = 11. * (back / 2.2).clamp(0., 1.) + 0.66 * (back - 2.).max(0.);
    (rise + 1.7 * lift * (back / 4.).clamp(0., 1.)).max(0.)
}

pub(super) fn monastery(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    let caves: &[Room] = match stage {
        "katoghike" => &[],
        _ => &[SPRING, HALL, TOMB, UPPER],
    };
    s.block(FLAGS, [0., 0., 2. * HALF.x, 2. * HALF.y], 0., LOW);
    s.with_finish(Finish::Stone, |s| {
        mountain(s, caves);
        for r in caves {
            cave(s, r);
        }
        katoghike(s);
        if stage != "katoghike" {
            hall(s);
            ways(s);
        }
        walls(s, stage);
        carved(s);
    });
    for i in 0..s.steps(12, 8, 4) {
        let p = Vec2::new(-46. + 92. * spread(i * 3), 16. + 14. * spread(i * 5 + 1));
        s.tree(p, LOW, 5. + 3. * spread(i));
    }
}

/// The skin of the cliff, and solid rock under it but for the rooms and the ways in.
fn mountain(s: &mut Site, caves: &[Room]) {
    let n = [s.steps(56, 34, 18), s.steps(26, 16, 9)];
    let size = Vec2::new(2. * HALF.x, 32.);
    let step = size / Vec2::new(n[0] as f32, n[1] as f32);
    let at = |i: usize, k: usize| {
        let p = Vec2::new(i as f32, k as f32) * step + Vec2::new(-HALF.x, -HALF.y);
        point(p, cliff(p))
    };
    for i in 0..n[0] {
        for k in 0..n[1] {
            let q = [at(i, k), at(i + 1, k), at(i + 1, k + 1), at(i, k + 1)];
            if q.iter().all(|p| p.y <= 0.01) || doorway(caves, q[0], q[2]) {
                continue;
            }
            let up = (q[1] - q[0]).cross(q[3] - q[0]).normalize_or_zero();
            let c = if up.y.abs() < 0.62 { CRAG } else { ROCK };
            face(s.m.part(c), &[q[0], q[1], q[2]], Vec3::Y);
            face(s.m.part(c), &[q[0], q[2], q[3]], Vec3::Y);
        }
    }
    let cell = 2.;
    for i in 0..56 {
        for k in 0..16 {
            let p = Vec2::new(i as f32 + 0.5, k as f32 + 0.5) * cell - HALF;
            let top = cliff(p);
            let mut lo = 0.;
            for r in caves {
                let [x, z, l, w] = r.at;
                let near = (p.x - x).abs() < 0.5 * l + 0.9 && z - 0.5 * w - 0.9 < p.y;
                let front = if r.lo > 1. {
                    p.y < z + 0.5 * w + 0.9
                } else {
                    true
                };
                if near && front {
                    lo = r.hi + 0.5;
                }
                if r.lo > 1. && p.x < x && p.x > x - 0.5 * l - 14. && (p.y - z).abs() < 1.6 {
                    lo = r.lo + 3.;
                }
            }
            if top > lo + 0.3 {
                s.m.collide(point(p, 0.5 * (lo + top)), Vec3::new(cell, top - lo, cell));
            }
        }
    }
}

/// Whether the piece of skin from `a` to `b` hangs in front of the built way in.
fn doorway(caves: &[Room], a: Vec3, b: Vec3) -> bool {
    !caves.is_empty()
        && a.y.max(b.y) < 12.
        && a.x.max(b.x) > -13.4
        && a.x.min(b.x) < 5.
        && a.z.max(b.z) > -13.4
}

fn cave(s: &mut Site, r: &Room) {
    let [x, z, l, w] = r.at;
    let around = [x, z, l + 0.8, w + 0.8];
    s.room(CUT, around, 0.4, [r.lo, r.hi], r.doors);
    let floor = r.lo + if r.lo > 1. { 0. } else { LOW + 0.06 };
    s.block(DARK, [x, z, l, w], (r.lo - 0.6).max(0.), floor);
    // The ceiling is a stone tent round one hole, the only window there is.
    let hole = 0.9;
    for k in [-1., 1.] {
        s.block(
            CUT,
            [x + k * 0.25 * (l + hole), z, 0.5 * (l - hole), w],
            r.hi,
            r.hi + 0.5,
        );
        s.block(
            CUT,
            [x, z + k * 0.25 * (w + hole), hole, 0.5 * (w - hole)],
            r.hi,
            r.hi + 0.5,
        );
    }
    let sun = [250, 236, 190];
    s.block(sun, [x, z, hole, hole], r.hi + 0.5, r.hi + 0.6);
    for t in 0..s.steps(3, 2, 1) {
        let f = t as f32;
        let y = r.hi - 0.4 * (f + 1.);
        let inset = 0.32 * (3. - f);
        for k in [-1., 1.] {
            s.block(GREY, [x + k * 0.5 * (l - inset), z, inset, w], y, y + 0.4);
            s.block(GREY, [x, z + k * 0.5 * (w - inset), l, inset], y, y + 0.4);
        }
    }
    // Half columns along the walls, a carved cross on the far one.
    for sx in [-1., 1.] {
        for sz in [-0.62, 0.62] {
            let p = Vec2::new(x + sx * (0.5 * l - 0.3), z + sz * 0.5 * w);
            s.post(
                GREY,
                p,
                &[(0.3, floor), (0.24, floor + 0.4), (0.24, r.hi - 1.)],
                6,
            );
        }
    }
    let at = Vec3::new(x, floor + 1.1, z - 0.5 * w);
    pane(s, TUFA, at, Vec2::Y, [1.5, 2.6]);
    pane(s, DARK, at + Vec3::new(0., 0.3, 0.03), Vec2::Y, [0.2, 2.]);
    pane(s, DARK, at + Vec3::new(0., 1.4, 0.03), Vec2::Y, [0.9, 0.2]);
}

/// The great church of 1215 under its drum.
fn katoghike(s: &mut Site) {
    s.placed(Vec2::new(11.6, 0.4), 0., |s| {
        let c = Cross4 {
            size: [13.6, 12.4],
            arms: [6., 6.],
            at: 0.,
            low: 8.,
            high: 11.6,
            rise: 2.6,
        };
        cruciform(s, [GREY, DARK], c);
        crown(s, [GREY, DARK], Vec2::ZERO, [3.2, 12.6, 18., 23.6], 12);
        // The lion and the bull over the south door.
        s.block(TUFA, [0., 6.3, 2., 0.3], 4.4, 5.2);
    });
}

/// The meeting hall between church and cliff, four columns under a tent of stone with a hole.
fn hall(s: &mut Site) {
    let at = [-3., -0.6, 15., 14.8];
    let [x, z, l, w] = at;
    s.room(
        GREY,
        at,
        1.1,
        [0., TOP],
        [[2.2, 3.6], [1.8, 3.], [11.4, 3.2], [0.; 2]],
    );
    for (sx, sz) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        let p = Vec2::new(x + 2.6 * sx, z + 2.6 * sz);
        s.post(
            DARK,
            p,
            &[(0.8, 0.), (0.55, 0.9), (0.55, 4.), (0.9, 4.7)],
            s.steps(10, 8, 6),
        );
    }
    for k in [-1., 1.] {
        s.block(DARK, [x + 2.6 * k, z, 0.8, w - 2.], 4.7, 5.6);
        s.block(DARK, [x, z + 2.6 * k, l - 2., 0.8], 4.7, 5.6);
        s.block(
            DARK,
            [x + k * 0.25 * (l + 2.), z, 0.5 * (l - 2.), w],
            TOP,
            TOP + 0.6,
        );
        s.block(
            DARK,
            [x, z + k * 0.25 * (w + 2.), 2., 0.5 * (w - 2.)],
            TOP,
            TOP + 0.6,
        );
    }
    for i in 0..s.steps(3, 2, 1) {
        let r = 1.5 + 0.8 * (2 - i) as f32;
        let y = TOP + 0.6 + 0.4 * i as f32;
        s.ring(DARK, Vec2::new(x, z), [1., r], y, y + 0.4);
    }
    s.panel(NIGHT, Vec2::new(x, z + 0.5 * w), Vec2::Y, [1.6, 3.], 2.6);
}

/// The wall of dressed stone where the hall meets the cliff, and the outside stair to the upper
/// tomb.
fn ways(s: &mut Site) {
    for (x, l) in [(-11.6, 5.4), (-3.2, 6.2), (5.2, 5.6)] {
        s.block(CUT, [x, -9.6, l, 3.4], 0., TOP);
    }
    s.block(CUT, [-3., -10.6, 22.6, 5.6], TOP, TOP + 1.2);
    s.block(ROCK, [-3., -12.4, 21., 2.6], TOP + 1.2, 13.4);
    s.climb(
        CUT,
        Vec3::new(-20., 0., -4.),
        Vec3::new(-20., 9., -25.),
        2.,
        0.,
    );
    s.block(CUT, [-19.6, -26., 3.4, 3.4], 0., 9.);
    s.block(CUT, [-15.6, -26., 5., 2.4], 8.4, 9.);
    for z in [-27.5, -24.5] {
        s.block(CUT, [-15.6, z, 5., 0.6], 9., 12.);
    }
    s.block(CUT, [-15.6, -26., 5., 3.6], 11.8, 12.3);
}

/// Ramparts on three sides with cells along the inside, and the gate at the east.
fn walls(s: &mut Site, stage: &str) {
    let line = [
        [-54., -14.],
        [-50., 24.],
        [-20., 35.],
        [18., 24.],
        [40., 22.],
        [42., -12.],
    ]
    .map(Vec2::from);
    for w in line.windows(2) {
        rampart(s, DARK, [w[0], w[1]], [0., 6.4], 1.8, 0.);
    }
    s.block(GREY, [41., -14.6, 5., 5.], 0., 7.);
    s.panel(NIGHT, Vec2::new(43.5, -14.6), Vec2::X, [2.6, 4.], LOW);
    s.post(DARK, line[1], &[(3.6, 0.), (3., 8.)], s.steps(12, 9, 6));
    if stage != "now" {
        return;
    }
    s.placed(Vec2::new(-1., 25.5), -0.28, |s| {
        s.block(GREY, [0., 0., 36., 6.4], 0., 6.6);
        s.taper(TUFA, [0., 0., 36.8, 7.2], 6.6, 8.6, [36.8, 0.4]);
        for i in 0..s.steps(9, 9, 0) {
            let x = -16. + 4. * i as f32;
            s.panel(NIGHT, Vec2::new(x, -3.2), Vec2::NEG_Y, [1.3, 2.4], 3.4);
        }
    });
    s.block(GREY, [36., 6., 6.4, 26.], 0., 6.4);
    s.taper(TUFA, [36., 6., 7., 26.6], 6.4, 8.4, [0.4, 26.6]);
}

/// Crosses cut in the cliff, and small caves where hermits lived.
fn carved(s: &mut Site) {
    for i in 0..s.steps(14, 9, 3) {
        let x = -44. + 6.6 * i as f32;
        if (-24. ..14.).contains(&x) {
            continue;
        }
        let z = -11.6 - 5. * (0.05 * x).sin().powi(2) - 0.07 * x.abs();
        let y = LOW + 0.4;
        s.block(TUFA, [x, z + 0.5, 1.1, 1.], 0., y + 2. + spread(i));
        pane(s, CRAG, Vec3::new(x, y + 0.4, z + 1.), Vec2::Y, [0.14, 1.4]);
        pane(s, CRAG, Vec3::new(x, y + 1.2, z + 1.), Vec2::Y, [0.7, 0.14]);
    }
}

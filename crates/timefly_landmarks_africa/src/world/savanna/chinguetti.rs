//! The mosque of Chinguetti in the Sahara: split stone laid with no mortar, a square tower with
//! ostrich eggs on its corners, a floor of sand. Pilgrims met here to cross the desert together.
//!
//! `+x` is about east, `+z` south.
use super::*;

const SPLIT: Colour = [170, 138, 100];
const SPLIT_DARK: Colour = [142, 112, 80];
const SAND: Colour = [224, 190, 138];
const EGG: Colour = [244, 240, 228];

pub(super) fn mosque(s: &mut Site) {
    let now = s.phase == Some("now");
    s.with_finish(Finish::Stone, |s| {
        hall(s);
        yard(s);
        tower(s, Vec2::new(-5.4, 7.4));
        houses(s, now);
    });
}

/// The prayer hall: low, flat, of four aisles, its niche a stub on the east side.
fn hall(s: &mut Site) {
    let at = [1.4, -5.2, 13.6, 18.];
    let [x, z, l, w] = at;
    let h = 3.6;
    if s.near() {
        s.room(
            SPLIT,
            at,
            0.7,
            [0., h],
            [[1.4, 2.3], [0., 0.], [0., 0.], [1.4, 2.3]],
        );
        s.block(SPLIT_DARK, [x, z, l - 1., w - 1.], h - 0.6, h - 0.2);
        s.block(SAND, [x, z, l - 1.3, w - 1.3], 0., LOW);
        for i in 0..4 {
            for k in 0..5 {
                let q = [x - 4.5 + 3. * i as f32, z - 6.4 + 3.2 * k as f32];
                s.block(SPLIT, [q[0], q[1], 0.8, 0.8], LOW, h - 0.6);
            }
        }
        for k in 0..6 {
            let u = z - 7.5 + 3. * k as f32;
            s.block(PALM, [x - 0.5 * l - 0.2, u, 1., 0.2], h - 0.75, h - 0.55);
        }
    } else {
        s.block(SPLIT, at, 0., h);
    }
    s.block(SPLIT, [x + 0.5 * l + 0.5, z, 1.8, 2.6], 0., h + 0.5);
    for (i, k) in [(-1., -1.), (1., -1.), (1., 1.)] {
        let q = [x + i * (0.5 * l - 0.4), z + k * (0.5 * w - 0.4), 0.7, 0.7];
        s.taper(SPLIT, q, h, h + 0.9, [0.3, 0.3]);
    }
}

fn yard(s: &mut Site) {
    let line = [[-5.4, 3.8], [-5.4, 15.4], [8.2, 15.4], [8.2, 3.8]].map(Vec2::from);
    mudwall(s, SPLIT, [line[0], line[1]], 0.6, [0., 2.4]);
    mudwall(
        s,
        SPLIT,
        [line[1], line[1].lerp(line[2], 0.42)],
        0.6,
        [0., 2.4],
    );
    mudwall(
        s,
        SPLIT,
        [line[1].lerp(line[2], 0.56), line[2]],
        0.6,
        [0., 2.4],
    );
    mudwall(s, SPLIT, [line[2], line[3]], 0.6, [0., 2.4]);
}

/// Square, a little narrower toward the top, with a door, slits, and five eggs.
fn tower(s: &mut Site, p: Vec2) {
    let (h, wide, top) = (10.4, 4., 3.5);
    s.taper(SPLIT, [p.x, p.y, wide, wide], 0., h, [top, top]);
    s.block(
        SPLIT_DARK,
        [p.x, p.y, top + 0.35, top + 0.35],
        h - 1.7,
        h - 1.45,
    );
    s.room(SPLIT, [p.x, p.y, top, top], 0.4, [h, h + 0.8], [[0.; 2]; 4]);
    for out in WAYS {
        let half = 0.5 * wide - 0.13;
        pane(s, NIGHT, point(p + out * half, 5.6), out, [0.4, 1.]);
        pane(s, NIGHT, point(p + out * half, 7.4), out, [0.4, 1.]);
    }
    s.panel(
        NIGHT,
        p - Vec2::X * 0.49 * wide,
        Vec2::NEG_X,
        [0.9, 1.8],
        LOW - 0.3,
    );
    let half = 0.5 * top - 0.25;
    let corner = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]].map(|q| Vec2::from(q) * half);
    let n = s.steps(8, 6, 4);
    for q in corner {
        s.taper(
            SPLIT,
            [p.x + q.x, p.y + q.y, 0.5, 0.5],
            h + 0.8,
            h + 1.7,
            [0.2, 0.2],
        );
        egg(s, p + q, h + 1.65, n);
    }
    s.taper(SPLIT, [p.x, p.y, 1.2, 1.2], h, h + 1.9, [0.4, 0.4]);
    egg(s, p, h + 1.85, n);
}

fn egg(s: &mut Site, p: Vec2, y: f32, n: usize) {
    s.post(
        EGG,
        p,
        &[(0.05, y), (0.17, y + 0.2), (0.12, y + 0.4), (0., y + 0.48)],
        n,
    );
}

/// The nearest houses of the old town, with roofs once, now open to the sand that drifts in.
fn houses(s: &mut Site, now: bool) {
    let plots = [
        [-13.4, -13., 9., 10.],
        [-14., -1., 8., 11.],
        [-13.6, 12.4, 9., 11.],
        [14.6, -13.4, 7.4, 11.],
        [15., 0., 7., 12.],
        [14.4, 13., 8., 11.],
        [0., -20.4, 13., 7.],
    ];
    for (i, [x, z, l, w]) in plots.into_iter().enumerate() {
        let h = 3. + 0.6 * spread(i * 3);
        let whole = !now || i % 3 == 0;
        if whole || !s.near() {
            let h = if whole { h } else { 1.6 };
            s.block(SPLIT_DARK, [x, z, l, w], 0., h);
            s.room(SPLIT, [x, z, l, w], 0.4, [h, h + 0.6], [[0.; 2]; 4]);
            s.panel(
                PALM,
                Vec2::new(x, z + 0.5 * w),
                Vec2::Y,
                [1., 1.9],
                LOW - 0.3,
            );
            continue;
        }
        let corner = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]];
        let at = |q: [f32; 2]| Vec2::new(x + 0.5 * (l - 0.5) * q[0], z + 0.5 * (w - 0.5) * q[1]);
        for k in 0..4 {
            let (a, b) = (at(corner[k]), at(corner[(k + 1) % 4]));
            for j in 0..4 {
                let top = h * (0.3 + 0.7 * spread(i * 19 + k * 7 + j * 3));
                let ends = [a.lerp(b, 0.25 * j as f32), a.lerp(b, 0.25 * (j + 1) as f32)];
                mudwall(s, SPLIT_DARK, ends, 0.55, [0., top.max(0.7)]);
            }
        }
        s.taper(SAND, [x, z, 0.8 * l, 0.8 * w], 0., 0.9, [0.3 * l, 0.2 * w]);
    }
}

//! Rila Monastery: a tower of 1335 in the middle, a church of 1837 in black, white and red stripes, and
//! round them a house with four floors of arches. `+x` is east.
use super::*;

const BLACK: Colour = [66, 62, 60];
const RED: Colour = [176, 74, 56];
const SMOKE: Colour = [128, 112, 100];

/// The corners of the great house, outside and towards the yard.
const OUTER: [[f32; 2]; 5] = [[-21., -60.], [-69., 39.], [2., 72.], [69., 22.], [1., -73.]];
const INNER: [[f32; 2]; 5] = [
    [-12., -46.],
    [-51., 30.],
    [0., 51.],
    [43., 19.],
    [-4., -49.],
];

pub(super) fn monastery(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.polygon(GRASS, &OUTER.map(|p| 1.06 * Vec2::from(p)), 0., 0.62);
    tower(s, phase == "now");
    if phase == "tower" {
        old_church(s);
        let line = INNER.map(Vec2::from);
        s.with_finish(Finish::Stone, |s| {
            ringed(s, ROCK, &line, [0., 6.], 1.6, true)
        });
        return;
    }
    s.polygon(FLAGS, &INNER.map(Vec2::from), 0., LOW + 0.03);
    for i in 0..5 {
        let j = (i + 1) % 5;
        wing(
            s,
            [OUTER[i], OUTER[j], INNER[j], INNER[i]].map(Vec2::from),
            i,
        );
    }
    if phase == "wings" {
        old_church(s);
    } else {
        church(s);
    }
    // The kitchen's chimney, a pyramid as high as the roof and higher.
    let p = Vec2::new(12., -46.);
    s.taper(LIME, [p.x, p.y, 8., 8.], 15., 21., [2.6, 2.6]);
    s.taper(TILES, [p.x, p.y, 3.2, 3.2], 21., 22.4, [0.3, 0.3]);
}

/// One side of the house: `line` is its outer wall and then its wall to the yard, the other way round.
fn wing(s: &mut Site, line: [Vec2; 4], i: usize) {
    let eaves = 15.4;
    let [a, b, d, e] = line;
    s.with_finish(Finish::Stone, |s| s.polygon(ROCK, &line, 0., 10.));
    s.polygon(LIME, &line, 9.9, eaves);
    let mid = 0.25 * (a + b + d + e);
    let wide = line.map(|p| p + (p - mid).normalize() * 1.2);
    saddle_over(s, TILES, wide, [eaves - 0.1, eaves + 4.6]);
    let out = |p: Vec2, q: Vec2| {
        let v = (q - p).normalize().perp();
        if v.dot(0.5 * (p + q) - mid) > 0. {
            v
        } else {
            -v
        }
    };
    // Outside it's a fort, with small windows high up.
    let v = out(a, b);
    let n = (a.distance(b) / 3.6) as usize;
    let off = v * 0.05;
    let ends = [a.lerp(b, 0.03) + off, a.lerp(b, 0.97) + off];
    panes(s, ends, v, &[[7.2, 1.2], [10.8, 1.5], [13., 1.4]], n, 1.);
    // Towards the yard every floor is open: a row of arches, striped in white, black and red.
    let v = out(e, d);
    let long = d.distance(e);
    let n = ((long / 3.4) as usize).max(2);
    let way = (d - e) / long;
    let wall = 0.5 * (d + e) + v * 0.05;
    for (f, y) in [LOW, 4.4, 8.1, 11.8].iter().enumerate() {
        for (k, u) in bays(long - 1., n).enumerate() {
            let at = wall + way * u;
            let step = (long - 1.) / n as f32;
            let high = if f == 0 { 3.4 } else { 3. };
            let edge = [LIME, RED][(k + f + i) % 2];
            s.light(edge, point(at, *y), v, [step - 0.24, high + 0.24], false);
            s.light(
                BLACK,
                point(at + v * 0.05, *y),
                v,
                [step - 0.5, high + 0.04],
                false,
            );
            s.light(
                SMOKE,
                point(at + v * 0.1, *y),
                v,
                [step - 0.78, high - 0.12],
                false,
            );
            if f > 0 {
                let rail = point(at + v * 0.16, *y);
                s.square_pane(WOOD, rail, v, [step - 0.8, 0.9]);
            }
            let q = at + way * 0.5 * step + v * 0.2;
            s.post(
                LIME,
                q,
                &[(0.3, *y), (0.26, y + 0.6 * high), (0.36, y + 0.66 * high)],
                8,
            );
        }
        let ends = [e + v * 0.1, d + v * 0.1];
        s.strip(RED, ends, [y + 3.42, y + 3.6], 0.3);
    }
    let p = 0.5 * (d + e);
    // A balcony with a round roof hangs over the yard on the longer sides.
    if long > 40. {
        s.placed(p + v * 1.4, way.y.atan2(way.x), |s| {
            s.block(WOOD, [0., 0., 7., 2.8], 11.4, 11.8);
            for x in [-3.2, 0., 3.2] {
                s.block(WOOD, [x, 0., 0.24, 2.4], 11.8, 15.);
            }
            s.block(WOOD, [0., 0., 7., 2.8], 11.8, 12.8);
            s.half_round(TILES, [0., 0., 3., 7.6], [15., 1.5], 0.3, true);
        });
    }
}

/// Hrelyo's tower: five floors of rough stone, with a chapel on the top one and, from 1844, a belfry.
fn tower(s: &mut Site, bells: bool) {
    s.placed(Vec2::new(5., -16.), -0.19, |s| {
        s.with_finish(Finish::Stone, |s| {
            s.block(ROCK, [0., 0., 8.2, 7.8], 0., 21.);
            for v in SIDES {
                let half = if v.x == 0. { 3.9 } else { 4.1 };
                for u in [-2.6, 0., 2.6] {
                    // Broad ribs that end in arches under the top.
                    let q = v * (half + 0.35) + v.perp() * u * 1.25;
                    s.block(ROCK, [q.x, q.y, 1.1, 1.1], 0., 19.);
                }
                s.light(DARK, point(v * (half + 0.05), 15.6), v, [0.7, 1.5], false);
            }
            s.block(STONE, [0., 0., 9.6, 9.2], 19., 21.2);
        });
        s.merlons(
            STONE,
            [Vec2::new(-4.8, 4.4), Vec2::new(4.8, 4.4)],
            21.2,
            1.9,
            [1., 1., 0.5],
        );
        s.merlons(
            STONE,
            [Vec2::new(-4.8, -4.4), Vec2::new(4.8, -4.4)],
            21.2,
            1.9,
            [1., 1., 0.5],
        );
        s.taper(TILES, [0., 0., 8.4, 8.], 21.2, 24.6, [0.4, 0.4]);
        if bells {
            s.block(LIME, [-7., 0., 5.8, 7.4], 0., 8.4);
            for f in [LOW, 4.8] {
                for u in [-2., 1.9] {
                    let at = Vec3::new(-9.96, f, u);
                    s.light(RED, at, Vec2::NEG_X, [3., 3.4], false);
                    s.light(DARK, at - Vec3::X * 0.05, Vec2::NEG_X, [2.4, 3.], false);
                }
            }
            s.taper(TILES, [-7., 0., 6.8, 8.4], 8.3, 10., [3., 4.]);
        }
    });
}

fn old_church(s: &mut Site) {
    s.placed(Vec2::new(-4., 8.), -0.2, |s| {
        s.with_finish(Finish::Stone, |s| {
            banded(s, [0., 0., 14., 8.], [0., 5.4], 0.8);
            banded_apse(s, Vec2::new(7., 0.), 2.2, [0., 4.8], 0.8);
        });
        s.taper(TILES, [0., 0., 14.8, 8.8], 5.3, 7., [10., 2.]);
        s.steep(TILES, Vec2::new(7., 0.), [2.6, 4.7, 6.], 10);
        byzantine_dome(s, [BRICKS, TILES], Vec2::new(1., 0.), 1.9, [6., 9.]);
        s.light(
            OAK,
            Vec3::new(-7.06, LOW, 0.),
            Vec2::NEG_X,
            [1.4, 2.6],
            false,
        );
    });
}

/// The church of 1837: stripes everywhere, five domes, and a walk of arches with pictures in it.
fn church(s: &mut Site) {
    s.placed(Vec2::new(1., 9.), -0.23, |s| {
        let [l, w, top] = [30., 15., 9.6];
        s.block(LIME, [1., 0., l, w], 0., top);
        for i in 0..8 {
            let y = 0.9 + 1.1 * i as f32;
            let c = if i % 2 == 0 { RED } else { BLACK };
            s.block(c, [1., 0., l + 0.08, w + 0.08], y, y + 0.4);
        }
        for (x, z, r) in [(16., 0., 3.2), (5., 7.5, 2.8), (5., -7.5, 2.8)] {
            let p = Vec2::new(x, z);
            s.post(LIME, p, &[(r, 0.), (r, top - 0.6)], 12);
            for i in 0..7 {
                let y = 0.9 + 1.1 * i as f32;
                let c = if i % 2 == 0 { RED } else { BLACK };
                s.post(c, p, &[(r + 0.05, y), (r + 0.05, y + 0.4)], 12);
            }
            s.steep(LEAD, p, [r + 0.5, top - 0.7, top + 1.4], 12);
        }
        s.taper(
            LEAD,
            [1., 0., l + 1., w + 1.],
            top - 0.1,
            top + 1.8,
            [l - 6., 5.],
        );
        for (x, z, r, up) in [
            (5., 0., 3.4, 6.4),
            (-7., 4., 2.1, 4.2),
            (-7., -4., 2.1, 4.2),
            (11.6, 5., 1.5, 3.4),
            (11.6, -5., 1.5, 3.4),
        ] {
            let p = Vec2::new(x, z);
            byzantine_dome(s, [LIME, LEAD], p, r, [top + 0.6, top + 0.6 + up]);
            s.post(RED, p, &[(r + 0.05, top + 1.7), (r + 0.05, top + 2.1)], 8);
        }
        walk(s, l, w);
    });
}

/// The low walk round the west, north and south sides, whose vaults are full of pictures.
fn walk(s: &mut Site, l: f32, w: f32) {
    let deep = 4.6;
    let west = 1. - 0.5 * l - deep;
    let half = 0.5 * w + deep;
    let paints: [Colour; 4] = [
        [84, 112, 156],
        [196, 148, 82],
        [172, 84, 66],
        [108, 138, 100],
    ];
    let long = 22.;
    let sides = [
        (Vec2::new(west, 0.), Vec2::NEG_X, 2. * half, 7),
        (Vec2::new(west + 0.5 * long, half), Vec2::Y, long, 7),
        (Vec2::new(west + 0.5 * long, -half), Vec2::NEG_Y, long, 7),
    ];
    for (mid, v, long, n) in sides {
        let step = long / n as f32;
        let turn = v.perp().y.atan2(v.perp().x);
        for (k, u) in bays(long, n).enumerate() {
            let p = mid + v.perp() * u - v * 0.4;
            s.placed(p, turn, |s| {
                s.bay(
                    LIME,
                    Vec2::ZERO,
                    0.,
                    [step - 0.7, 4.9, 5.9],
                    [0.7, 0.8],
                    false,
                );
            });
            s.strip(
                [RED, BLACK][k % 2],
                [
                    p + v * 0.42 - v.perp() * 0.4 * step,
                    p + v * 0.42 + v.perp() * 0.4 * step,
                ],
                [5.2, 5.5],
                0.06,
            );
            let q = p - v * (deep - 0.8) + v * 0.06;
            s.light(paints[k % 4], point(q, 2.4), v, [step - 1., 2.6], false);
        }
        let q = mid - v * 0.5 * deep;
        let size = if v.x == 0. {
            [long, deep + 0.8]
        } else {
            [deep + 0.8, long]
        };
        s.taper(
            LEAD,
            [q.x, q.y, size[0], size[1]],
            5.9,
            7.2,
            if v.x == 0. { [long, 1.2] } else { [1.2, long] },
        );
    }
    // Three small domes stand over the front.
    for u in [-7.4, 0., 7.4] {
        let p = Vec2::new(west + 0.5 * deep, u);
        s.post(LIME, p, &[(1.4, 6.2), (1.4, 8.)], 8);
        s.post(
            LEAD,
            p,
            &[(1.7, 7.9), (1.5, 8.7), (0.9, 9.3), (0.1, 9.6)],
            8,
        );
    }
}

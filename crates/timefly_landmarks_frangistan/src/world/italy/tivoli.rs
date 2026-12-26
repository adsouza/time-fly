//! Hadrian's villa near Tivoli: his round island behind its ring of water, and the long pool of the
//! Canopus with a dining room under a half dome at its end.
use super::*;

const TUFA: Colour = [176, 158, 130];
/// The ring of water, 4.8 m wide, round the island.
const ISLAND: f32 = 12.2;
const WATERSIDE: f32 = 17.;
const WALL: f32 = 22.;
const PAVED: f32 = 1.2;
const COLUMNS: usize = 40;

/// `+x` runs north and `+z` east.
pub(super) fn island(s: &mut Site) {
    let whole = s.phase == Some("whole");
    let now = s.phase == Some("now");
    let o = Vec2::ZERO;
    let wet = if whole || now { WATER } else { SCRUB };
    s.ring(wet, o, [ISLAND - 0.2, WATERSIDE + 0.2], 0., 0.64);
    let floor = if whole { MARBLE } else { WORN };
    s.ring(floor, o, [WATERSIDE, WALL], 0., PAVED);
    s.ring(floor, o, [0.01, ISLAND], 0., PAVED);
    // The outer wall.
    s.with_finish(Finish::Brick, |s| {
        let n = s.steps(48, 24, 16);
        for i in 0..n {
            let (a, b) = (radial(i, n), radial(i + 1, n));
            let mid = (a + b) * 0.5;
            // Doors on the north and the south-west.
            if mid.x > 0.995 && whole {
                continue;
            }
            let hi = match s.phase {
                Some("whole") => 8.2,
                Some("now") => 3.4 + 4.6 * spread(i / 2) * f32::from(u8::from(mid.y < 0.4)),
                // The tallest piece left, in every light.
                _ if i == n / 4 => 6.76,
                _ => 2.6 + 4.1 * spread(i / 2),
            };
            let c = if whole { BRICK } else { WORN_BRICK };
            segment(&mut s.m, c, a * (WALL - 0.4), b * (WALL - 0.4), 0., hi, 0.9);
        }
    });
    let r = WATERSIDE + 0.6;
    let size = [0.34, 5.4];
    for i in 0..COLUMNS {
        let p = radial(i, COLUMNS) * r;
        // Eleven or so stand again on the north side, under a piece of their beam.
        let up = whole || now && !(5..=COLUMNS - 7).contains(&i);
        if up {
            s.smooth_column(MARBLE, p, PAVED, size);
        } else if spread(i) > 0.35 || now {
            s.stump(
                WORN,
                p,
                PAVED,
                size,
                0.12 + 0.5 * spread(i + 9) * spread(i + 5),
            );
        }
        let next = whole || now && !(4..=COLUMNS - 7).contains(&i);
        if next {
            let q = radial(i + 1, COLUMNS) * r;
            let lo = PAVED + size[1];
            segment(&mut s.m, MARBLE, p, q, lo, lo + 0.8, 0.7);
        }
    }
    if whole {
        // The vault of the walk round the water, under tiles.
        s.with_finish(Finish::RoofTile, |s| {
            let lo = PAVED + size[1] + 0.8;
            for (k, w) in [4.9, 3.4, 1.9].into_iter().enumerate() {
                let y = lo + 0.35 * k as f32;
                s.ring(
                    CLAY_TILE,
                    Vec2::ZERO,
                    [WALL + 0.1 - w, WALL + 0.1],
                    y,
                    y + 0.36,
                );
            }
        });
    }
    house(s, whole);
    // Two bridges: planks that could be drawn in, and today's stone one.
    let c = if now { WORN } else { TIMBER };
    if whole || now {
        s.block(
            c,
            [0.5 * (ISLAND + WATERSIDE), 0., 5.6, 1.6],
            0.7,
            PAVED + 0.12,
        );
        if whole {
            let at = Vec2::from_angle(2.6) * 0.5 * (ISLAND + WATERSIDE);
            s.placed(at, 2.6, |s| {
                s.block(TIMBER, [0., 0., 5.6, 1.4], 0.7, PAVED + 0.12)
            });
        }
    }
    if !whole {
        let n = s.steps(30, 14, 6);
        s.strewn(
            WORN,
            [0., 0., 38., 38.],
            if now { PAVED } else { 0. },
            n,
            0.8,
        );
    }
}

/// The little house on the island: rooms with curved fronts round a court with a fountain.
fn house(s: &mut Site, whole: bool) {
    let c = if whole { BRICK } else { WORN_BRICK };
    let top = |i: usize| {
        if whole {
            PAVED + 4.6
        } else {
            PAVED + 0.7 + 2.2 * spread(i + 3)
        }
    };
    s.with_finish(Finish::Brick, |s| {
        for k in 0..4 {
            let way = Vec2::from_angle(0.5 * PI * k as f32 + 0.25 * PI);
            // A room fills each corner between the four curved porches.
            let (a, b) = (0.25 * PI - 0.36, 0.25 * PI + 0.36);
            let n = s.steps(6, 4, 2);
            let turn = 0.5 * PI * k as f32;
            s.bow(
                c,
                Vec2::ZERO,
                [ISLAND - 0.7, 0.6],
                [turn + a, turn + b],
                n,
                [PAVED, top(k)],
            );
            for e in [a, b] {
                let out = Vec2::from_angle(turn + e);
                let (p, q) = (out * 5.8, out * (ISLAND - 0.7));
                segment(&mut s.m, c, p, q, PAVED, top(k + 4), 0.6);
            }
            let (p, q) = (
                Vec2::from_angle(turn + a) * 5.8,
                Vec2::from_angle(turn + b) * 5.8,
            );
            segment(&mut s.m, c, p, p.lerp(q, 0.3), PAVED, top(k + 8), 0.6);
            segment(&mut s.m, c, q, q.lerp(p, 0.3), PAVED, top(k + 12), 0.6);
            if whole {
                s.with_finish(Finish::RoofTile, |s| {
                    let lid = [
                        Vec2::from_angle(turn + a) * 5.4,
                        Vec2::from_angle(turn + a) * (ISLAND - 0.2),
                        way * (ISLAND + 0.1),
                        Vec2::from_angle(turn + b) * (ISLAND - 0.2),
                        Vec2::from_angle(turn + b) * 5.4,
                    ];
                    s.polygon(CLAY_TILE, &lid, PAVED + 4.6, PAVED + 5.);
                });
            }
        }
    });
    // Columns stand along the four curves, bowed in toward the court.
    let n = s.steps(5, 4, 3);
    for k in 0..4 {
        let out = Vec2::from_angle(0.5 * PI * k as f32);
        for i in 0..n {
            let u = i as f32 / (n - 1) as f32 - 0.5;
            let p = out * (4.6 + 6. * u * u) + out.perp() * 5.4 * u;
            if whole {
                s.smooth_column(MARBLE, p, PAVED, [0.24, 3.6]);
            } else {
                s.stump(WORN, p, PAVED, [0.24, 3.6], 0.1 + 0.8 * spread(i + 7 * k));
            }
        }
    }
    let wet = if whole { WATER } else { WORN };
    s.block(wet, [0., 0., 2.4, 2.4], PAVED, PAVED + 0.2);
}

/// The pool, 122 by 19.6 m on the map with a round north end.
const POOL: [f32; 2] = [122., 19.6];
const EDGE: f32 = 0.95;

/// `+x` runs south by east along the pool to the half dome, and `+z` west.
pub(super) fn canopus(s: &mut Site) {
    let whole = s.phase == Some("whole");
    let dry = s.phase == Some("ruin");
    let half = 0.5 * POOL[1];
    let from = -0.5 * POOL[0] - 10.;
    let head = from + half;
    let to = from + POOL[0];
    let n = s.steps(16, 10, 6);
    let around = |r: f32| -> Vec<Vec2> {
        let mut line: Vec<_> = (0..=n)
            .map(|i| Vec2::new(head, 0.) + Vec2::from_angle(PI * (0.5 + i as f32 / n as f32)) * r)
            .collect();
        line.push(Vec2::new(to, -r));
        line.push(Vec2::new(to, r));
        line
    };
    s.polygon(if dry { GRASS } else { WATER }, &around(half), 0., 0.66);
    let kerb = if whole { MARBLE } else { WORN };
    let line = around(half + 0.8);
    for i in 0..line.len() {
        let (a, b) = (line[i], line[(i + 1) % line.len()]);
        segment(&mut s.m, kerb, a, b, 0., EDGE, 1.6);
    }
    // Columns round the head of the pool, their beam bent into an arch over every other gap.
    let size = [0.28, 4.4];
    let bays = 9;
    let spot = |i: usize| {
        let a = PI * (0.5 + (i as f32 + 0.5) / (bays + 1) as f32);
        Vec2::new(head, 0.) + Vec2::from_angle(a) * (half + 0.9)
    };
    for i in 0..=bays {
        let p = spot(i);
        if dry {
            s.stump(WORN, p, EDGE, size, 0.1 + 0.4 * spread(i));
            continue;
        }
        s.smooth_column(MARBLE, p, EDGE, size);
        if i == bays {
            break;
        }
        let q = spot(i + 1);
        let lo = EDGE + size[1];
        if i % 2 == 0 {
            segment(&mut s.m, MARBLE, p, q, lo, lo + 0.55, 0.5);
        } else {
            let way = (q - p).normalize();
            let wide = p.distance(q);
            let m = s.steps(8, 5, 3);
            for k in 0..m {
                let on = |k: usize| {
                    let (sin, cos) = (PI * k as f32 / m as f32).sin_cos();
                    let r = 0.5 * wide;
                    (p.lerp(q, 0.5) - way * r * cos, lo + 0.1 + 0.8 * r * sin)
                };
                let ((a, ya), (b, yb)) = (on(k), on(k + 1));
                s.beam(MARBLE, point(a, ya), point(b, yb), 0.24);
            }
        }
    }
    sides(s, whole, dry, [head, to]);
    serapeum(s, to, whole);
    let c = if whole { GRASS } else { SCRUB };
    for i in 0..s.steps(14, 10, 6) {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let u = head + (to - head) * (i as f32 + 0.5) / 14.;
        if !whole {
            continue;
        }
        s.taper(c, [u, side * 20., 5., 2.], 0., 1.2, [4.6, 1.6]);
    }
}

/// Columns on the east side, and on the west figures that carry the beam in their place.
fn sides(s: &mut Site, whole: bool, dry: bool, [head, to]: [f32; 2]) {
    let z = 0.5 * POOL[1] + 0.9;
    let size = [0.28, 4.4];
    let n = 18;
    let step = (to - head - 6.) / n as f32;
    if whole {
        for side in [-1., 1.] {
            let ends = [head + 3., to - 3.].map(|u| Vec2::new(u, side * z));
            s.row(MARBLE, ends, n, EDGE, size, 1.);
            let at = [0.5 * (head + to), side * z, to - head - 5., 0.5];
            s.block(MARBLE, at, EDGE + size[1], EDGE + size[1] + 0.55);
        }
        s.with_finish(Finish::RoofTile, |s| {
            let at = [0.5 * (head + to), -z - 1.8, to - head - 5., 4.2];
            s.block(CLAY_TILE, at, EDGE + size[1] + 0.55, EDGE + size[1] + 0.8);
        });
        let back = Vec2::new(0., -z - 3.6);
        for u in [head + 3., 0.5 * (head + to), to - 3.] {
            s.smooth_column(MARBLE, back + Vec2::X * u, 0., [0.28, EDGE + size[1] + 0.5]);
        }
        return;
    }
    for i in 0..n {
        let p = Vec2::new(head + 3. + step * (i as f32 + 0.5), -z);
        if spread(i) > 0.5 {
            s.stump(WORN, p, EDGE, size, 0.05 + 0.2 * spread(i + 4));
        }
    }
    if dry {
        return;
    }
    // Casts of the four stone women and the two old men with baskets.
    for i in 0..6 {
        let p = Vec2::new(-14. + 4.8 * i as f32, z);
        s.block(WORN, [p.x, p.y, 0.8, 0.8], EDGE, EDGE + 0.4);
        s.figure(MARBLE, p, EDGE + 0.4, 2.3);
        s.block(MARBLE, [p.x, p.y, 0.7, 0.7], EDGE + 2.6, EDGE + 3.);
    }
    // A stone crocodile on the bank.
    let croc = [head + 16., z + 0.1];
    s.taper(
        TUFA,
        [croc[0], croc[1], 2.2, 0.5],
        EDGE,
        EDGE + 0.45,
        [1.6, 0.3],
    );
}

/// The half dome over the couches, cut into the hill, with a wall of water behind the diners.
fn serapeum(s: &mut Site, to: f32, whole: bool) {
    let r = 8.6;
    let x = to + 3.;
    let c = if whole { MARBLE } else { TUFA };
    let spring = 5.2;
    s.block(
        if whole { MARBLE } else { WORN },
        [x + 4., 0., 10., 2. * r + 6.],
        0.,
        EDGE,
    );
    let n = s.steps(14, 10, 6);
    let p = Vec2::new(x, 0.);
    s.with_finish(Finish::Stone, |s| {
        s.bow(c, p, [r + 0.6, 1.4], [-0.5 * PI, 0.5 * PI], n, [0., spring]);
        // Scalloped like a melon.
        let rows = s.steps(8, 5, 3);
        s.shell(c, rows, 2 * n, |u, v| {
            let a = PI * (v - 0.5);
            let (rise, out) = (0.5 * PI * u).sin_cos();
            let q = r * (1. - 0.04 * (9. * a).cos().abs() * out);
            let keep = if whole {
                1.
            } else {
                1. - 0.2 * (5. * a).sin().max(0.)
            };
            Vec3::new(
                x + q * out * a.cos(),
                spring + 0.92 * r * rise * keep,
                q * out * a.sin(),
            )
        });
        // The hill's side holds it up.
        for i in 0..n {
            let a = PI * ((i as f32 + 0.5) / n as f32 - 0.5);
            let q = p + Vec2::from_angle(a) * (r + 2.6);
            let size = 2.8 + 1.4 * spread(i);
            s.taper(
                GRASS,
                [q.x, q.y, size + 1.4, size + 1.4],
                0.,
                spring + 1.5 * spread(i + 4),
                [size, size],
            );
        }
    });
    // The couch bends round the tables, with niches in the wall behind.
    s.bow(
        c,
        p,
        [5., 1.8],
        [-0.42 * PI, 0.42 * PI],
        n,
        [EDGE, EDGE + 0.8],
    );
    for i in 0..5 {
        let a = 0.17 * PI * (i as f32 - 2.);
        let out = Vec2::from_angle(a);
        let line = arch(1.5, 2.8, false, s.steps(5, 3, 1));
        s.relief(
            DARK,
            point(p + out * (r - 0.1), EDGE + 1.),
            -out,
            &line,
            0.05,
        );
    }
    if whole {
        for z in [-6.6, -2.4, 2.4, 6.6] {
            s.smooth_column(MARBLE, Vec2::new(x - 1., z), EDGE, [0.34, 5.]);
        }
        s.block(MARBLE, [x - 1., 0., 0.8, 14.4], EDGE + 5., EDGE + 5.9);
    }
}

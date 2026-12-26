//! Taxila: the Dharmarajika, a great stupa among chapels and small stupas, and Sirkap, a city of
//! blocks either side of one straight street. `+x` runs east at the stupa and up the street,
//! north, at Sirkap.
use super::*;

const GREY: Colour = [168, 158, 138];
const KANJUR: Colour = [202, 184, 148];
const TURF: Colour = [116, 132, 74];

pub(super) fn stupa(s: &mut Site) {
    let phase = s.phase.unwrap_or("dug");
    let n = s.steps(40, 24, 12);
    if phase == "first" {
        let r = 15.;
        s.post(GREY, Vec2::ZERO, &[(r + 3., 0.), (r + 3., 1.6)], n);
        s.dome_on(LIME, [0., 0.], 1.6, r, 11.);
        umbrellas(s, 12.4, 1.8);
        for i in 0..s.steps(40, 20, 10) {
            // A timber fence round the walk.
            let p = radial(i, s.steps(40, 20, 10)) * (r + 7.);
            s.block(TIMBER, [p.x, p.y, 0.4, 0.4], 0., 1.8);
        }
        return;
    }
    let whole = phase == "great";
    terrace(s, whole, n);
    if whole {
        let line = [
            (19.9, 2.6),
            (19.9, 6.4),
            (20.4, 6.8),
            (19.4, 7.2),
            (18.2, 10.6),
            (14.6, 14.4),
            (8.6, 16.8),
            (0., 17.6),
        ];
        s.post(LIME, Vec2::ZERO, &line, n);
        umbrellas(s, 17.4, 2.6);
    } else {
        mound(s, phase);
    }
    chapels(s, whole, phase);
}

fn umbrellas(s: &mut Site, y: f32, r: f32) {
    s.block(LIME, [0., 0., 1.5 * r, 1.5 * r], y - 0.4, y + 1.6);
    let mast = [Vec3::Y * (y + 1.6), Vec3::Y * (y + 2.2 + 2.8 * r)];
    s.beam(GOLD, mast[0], mast[1], 0.14);
    for i in 0..5 {
        let lo = y + 2.2 + 0.52 * r * i as f32;
        let wide = r * (1. - 0.16 * i as f32);
        s.post(GOLD, Vec2::ZERO, &[(wide, lo), (0.1, lo + 0.22 * r)], 10);
    }
}

/// The round terrace with a stair at each quarter.
fn terrace(s: &mut Site, whole: bool, n: usize) {
    let c = if whole { LIME } else { GREY };
    s.post(c, Vec2::ZERO, &[(23.4, 0.), (23.2, 2.4), (22.8, 2.6)], n);
    for k in 0..4 {
        let way = radial(k, 4);
        let [from, to] = [28., 22.8].map(|r| way * r);
        s.climb(c, point(from, 0.), point(to, 2.6), 5.4, 0.);
        if whole {
            for side in [-1., 1.] {
                let p = way * 24.6 + way.perp() * 3.6 * side;
                s.post(KANJUR, p, &[(0.5, 0.), (0.42, 7.)], s.steps(10, 6, 4));
                s.block(GOLD, [p.x, p.y, 1.3, 1.3], 7., 8.);
            }
        }
    }
}

/// The bare core of the stupa with its old trench, or the grown-over heap it was before.
fn mound(s: &mut Site, phase: &str) {
    let (n, m) = (s.steps(40, 24, 12), s.steps(9, 6, 3));
    let grown = phase == "lost";
    let c = if grown { TURF } else { GREY };
    let at = |i: usize, j: usize| {
        let way = radial(i, n);
        let t = j as f32 / m as f32;
        let r = 19.8 * (1. - t * t).max(0.).sqrt();
        // Robbers' trench, cut in from the west.
        let west = (-way.x).max(0.).powi(6) * (1. - way.y.abs());
        let cut = 5.5 * west * (PI * t).sin().max(0.);
        point(
            way * (r - cut).max(0.),
            2.6 + 11.2 * t + 0.5 * spread(i * 3 + j * 7) * t,
        )
    };
    for i in 0..n {
        for j in 0..m {
            let quad = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            let mid = (quad[0] + quad[1] + quad[2] + quad[3]) * 0.25;
            let tone = if j + 1 >= m || (j * 3 > m && spread(i * 5 + j) < 0.6) {
                TURF
            } else {
                c
            };
            for tri in [[0, 1, 2], [0, 2, 3]] {
                let tri = tri.map(|k| quad[k]);
                if (tri[1] - tri[0]).cross(tri[2] - tri[0]).length_squared() > 1e-6 {
                    face(s.m.part(tone), &tri, mid - Vec3::Y * 2.);
                }
            }
        }
    }
    s.heap(Vec2::splat(20.), 3., |p| {
        let r = p.length() / 19.8;
        if r < 1. {
            2.6 + 11. * (1. - r * r).sqrt()
        } else {
            0.
        }
    });
}

/// Chapels in a ring with the walk between, small stupas beyond them, and the monks' courts.
fn chapels(s: &mut Site, whole: bool, phase: &str) {
    let lost = phase == "lost";
    let n = s.steps(28, 28, 14);
    for i in 0..n {
        let way = radial(i, n);
        // The four walks in are left clear.
        if way.x.abs().max(way.y.abs()) > 0.985 {
            continue;
        }
        let p = way * 34.5;
        let yaw = way.y.atan2(way.x);
        let tall = if whole {
            4.6
        } else {
            1.1 + 1.3 * spread(i * 3 + 1)
        };
        let c = if whole { LIME } else { KANJUR };
        s.placed(p, yaw, |s| {
            s.block(c, [2.1, 0., 0.8, 5.], 0., tall);
            for side in [-1., 1.] {
                s.block(c, [-0.2, side * 2.1, 4., 0.8], 0., tall * 0.9);
            }
            if whole {
                s.block(c, [0.3, 0., 4.6, 5.], tall * 0.9, tall);
                s.cupola(LIME, Vec2::new(0.3, 0.), tall, 2., 1.7);
                if s.full() {
                    s.figure(GOLD, Vec2::new(1., 0.), 0.2, 2.4);
                }
            }
        });
    }
    for i in 0..s.steps(26, 26, 10) {
        let p = Vec2::new(
            -58. + 13. * (i % 10) as f32,
            [47., -47., 57.][i / 10] + 3. * spread(i),
        );
        if p.x.abs() < 5. {
            continue;
        }
        let r = 1.8 + 1.4 * spread(i * 3);
        let c = if whole { LIME } else { GREY };
        s.block(c, [p.x, p.y, 2.6 * r, 2.6 * r], 0., 1.3);
        if whole {
            s.post(c, p, &[(r, 1.3), (r, 2.4)], s.steps(10, 8, 6));
            s.cupola(c, p, 2.4, r, 1.3 * r);
        } else if !lost {
            s.post(KANJUR, p, &[(r, 1.3), (0.9 * r, 1.9)], s.steps(10, 8, 6));
        }
    }
    let court = [52., 6., 18., 60.];
    if whole {
        cells(s, court);
    } else if !lost {
        s.rooms_left(GREY, court, [2, 9], 1., [0., 1.6]);
        s.rooms_left(GREY, [-54., 4., 14., 56.], [1, 8], 1., [0., 1.5]);
    }
}

/// Two rows of monks' cells over a covered walk.
fn cells(s: &mut Site, [x, z, l, w]: [f32; 4]) {
    for side in [-1., 1.] {
        s.block(LIME, [x + side * (0.5 * l - 2.6), z, 5.2, w], 0., 6.8);
        if !s.near() {
            continue;
        }
        for i in 0..10 {
            let v = z + (w - 5.) * (i as f32 / 9. - 0.5);
            let u = x + side * (0.5 * l - 5.25);
            for y in [0.2, 3.6] {
                s.block(SHADE, [u, v, 0.1, 1.], y, y + 2.);
            }
            s.block(TIMBER, [x + side * 1.9, v, 0.3, 0.3], 0., 3.2);
        }
        s.block(TIMBER, [x + side * 2.8, z, 2.2, w], 3.2, 3.5);
    }
}

/// The street, 8 m wide, and the blocks on each side of it.
const BLOCKS: usize = 10;
const LONG: f32 = 38.;
const LANE: f32 = 4.;
/// Where the temple and the shrine of the double-headed eagle stand, by block, east of the street.
const TEMPLE: usize = 6;
const EAGLE: usize = 4;

pub(super) fn sirkap(s: &mut Site) {
    let phase = s.phase.unwrap_or("dug");
    let lived = matches!(phase, "greek" | "parthian");
    let [plain, brick] = [KANJUR, MUD];
    s.block(
        if lived { KANJUR } else { EARTH },
        [0., 0., 396., 7.4],
        0.,
        0.62,
    );
    for i in 0..BLOCKS {
        let x = LONG * (i as f32 - 0.5 * (BLOCKS - 1) as f32);
        for (k, side) in [-1., 1.].into_iter().enumerate() {
            let at = [x, side * 45., LONG - LANE, 80.];
            let front = [x, side * 8., LONG - LANE, 6.];
            if side > 0. && i == TEMPLE && phase != "greek" {
                temple(s, x, phase);
                continue;
            }
            if lived {
                s.dwellings(at, 0., 17., 5., [plain, brick]);
                for j in 0..s.steps(6, 6, 0) {
                    // Shops open to the street.
                    let u = x + 5.4 * (j as f32 - 2.5);
                    s.block(plain, [u, front[1], 4.6, 5.], 0., 3.4);
                    let z = side * 5.46;
                    s.block(SHADE, [u, z, 2.8, 0.1], 0.1, 2.4);
                }
            } else if phase == "left" {
                s.rooms_left(brick, at, [2, 5], 1.2, [0., 1.6]);
            } else {
                let split = [3, 5 + (i + k) % 2];
                let split = if s.near() { split } else { [2, 4] };
                s.rooms_left(
                    GREY,
                    [x, side * 45., LONG - LANE, 78.],
                    split,
                    0.9,
                    [0., 1.4],
                );
            }
            if side > 0. && i == EAGLE {
                eagle(s, Vec2::new(x, 13.), phase);
            }
        }
    }
    wall(s, lived);
}

/// The north wall with its gate and square towers.
fn wall(s: &mut Site, lived: bool) {
    let x = 196.;
    for side in [-1., 1.] {
        let at = [x, side * 47., 6.4, 86.];
        if lived {
            s.block(GREY, at, 0., 7.5);
            let ends = [4., 90.].map(|z| Vec2::new(x + 2.6, side * z));
            s.merlons(GREY, ends, 7.5, 2.4, [1.2, 1.3, 0.8]);
        } else {
            s.broken(GREY, at, 0., 2.);
        }
        for z in [12., 48., 84.] {
            let at = [x + 5.4, side * z, 7., 9.];
            if lived {
                s.block(GREY, at, 0., 9.6);
            } else {
                s.broken(GREY, at, 0., 2.2);
            }
        }
    }
}

/// The temple with a round end, in the widest court on the street.
fn temple(s: &mut Site, x: f32, phase: &str) {
    let court = [x, 45., LONG - LANE, 78.];
    let hall = Vec2::new(x, 44.);
    let n = s.steps(14, 10, 6);
    let bow = |r: f32| -> Vec<Vec2> {
        (0..=n)
            .map(|i| hall + Vec2::from_angle(PI * i as f32 / n as f32) * r + Vec2::Y * 11.)
            .collect()
    };
    if phase != "parthian" {
        s.rooms_left(GREY, court, [1, 1], 1.2, [0., 1.4]);
        for side in [-1., 1.] {
            s.broken(KANJUR, [x + side * 6.4, 42., 1.4, 26.], 0., 1.7);
        }
        s.broken(KANJUR, [x, 29., 14., 1.4], 0., 1.5);
        let line = bow(6.4);
        for w in line.windows(2) {
            let lift = [0., 1.3 + 0.6 * spread(w[0].x.abs() as usize)];
            s.strip(KANJUR, [w[0], w[1]], lift, 1.4);
        }
        return;
    }
    let doors = [[0., 0.], [0., 0.], [5., 3.4], [0., 0.]];
    s.room(LIME, court, 1.2, [0., 4.], doors);
    s.block(KANJUR, [x, 41., 18., 38.], 0., 1.6);
    s.climb(
        KANJUR,
        Vec3::new(x, 0., 16.),
        Vec3::new(x, 1.6, 22.),
        9.,
        0.,
    );
    let mut line = vec![Vec2::new(x - 7., 28.), Vec2::new(x - 7., 55.)];
    line.extend(bow(7.).into_iter().rev().skip(1));
    line.push(Vec2::new(x + 7., 28.));
    s.polygon(LIME, &line, 1.6, 8.6);
    s.gable(TILE, [x, 41., 15.2, 28.], 8.6, 0.2);
    s.placed(Vec2::new(x, 41.), 0.5 * PI, |s| {
        s.gable(TILE, [0., 0., 28., 15.2], 8.8, 3.4);
    });
    s.dome_on(TILE, [x, 55.], 8.6, 7., 3.6);
    s.block(SHADE, [x, 27.94, 2.6, 0.1], 1.7, 5.4);
}

const TILE: Colour = [170, 102, 74];

/// A square shrine whose front mixes a Greek gable, an Indian arch and a gateway, each with a bird
/// perched over it, one of them with two heads.
fn eagle(s: &mut Site, p: Vec2, phase: &str) {
    let fresh = matches!(phase, "greek" | "parthian");
    if phase == "greek" {
        return;
    }
    let c = if fresh { LIME } else { KANJUR };
    s.block(c, [p.x, p.y, 7., 7.], 0., 2.7);
    let front = p.y - 3.5;
    s.climb(
        c,
        Vec3::new(p.x, 0., front - 2.6),
        Vec3::new(p.x, 2.7, front),
        1.9,
        0.,
    );
    for i in 0..5 {
        let u = p.x + 1.65 * (i as f32 - 2.);
        s.block(c, [u, front - 0.12, 0.26, 0.24], 0.2, 2.5);
    }
    s.block(c, [p.x, p.y, 7.5, 7.5], 2.7, 3.);
    if s.full() {
        for side in [-1., 1.] {
            for (k, u) in [1.65, 2.5].into_iter().enumerate() {
                let at = Vec3::new(p.x + side * u, 0.5, front - 0.1);
                let niche = if k == 0 {
                    vec![
                        Vec2::new(-0.4, 0.),
                        Vec2::new(-0.4, 1.1),
                        Vec2::new(0., 1.45),
                        Vec2::new(0.4, 1.1),
                        Vec2::new(0.4, 0.),
                    ]
                } else {
                    arch(0.8, 1.4, true, 3)
                };
                s.relief(SHADE, at, Vec2::NEG_Y, &niche, 0.08);
                // The bird over it.
                let top = Vec3::new(at.x, 2.25, front - 0.2);
                s.rod(c, top - Vec3::X * 0.24, top + Vec3::X * 0.24, 0.07);
                s.rod(c, top, top + Vec3::new(-0.1, 0.3, 0.), 0.05);
                s.rod(c, top, top + Vec3::new(0.1, 0.3, 0.), 0.05);
            }
        }
    }
    let r = 2.6;
    if fresh {
        s.post(LIME, p, &[(r, 3.), (r, 4.)], s.steps(16, 10, 6));
        s.cupola(LIME, p, 4., r, 2.7);
        s.beam(GOLD, point(p, 6.6), point(p, 8.8), 0.08);
        for i in 0..3 {
            let y = 7.2 + 0.5 * i as f32;
            s.post(GOLD, p, &[(0.8 - 0.2 * i as f32, y), (0.1, y + 0.2)], 8);
        }
    } else {
        s.post(
            GREY,
            p,
            &[(1.4, 3.), (0.6, 3.5), (0., 3.6)],
            s.steps(12, 8, 6),
        );
    }
}

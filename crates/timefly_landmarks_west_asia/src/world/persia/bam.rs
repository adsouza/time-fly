//! The citadel of Bam: a town of mud brick inside its walls, with the governor's castle on a rock.
//!
//! `+x` runs north and `+z` east. The walls follow the outline mapped by OpenStreetMap.
use super::*;

/// The outline of the walls, and the shift that puts it about the origin.
const WALLS: [[f32; 2]; 22] = [
    [98., -128.],
    [52., -138.],
    [16., -124.],
    [-20., -115.],
    [-109., -100.],
    [-196., -112.],
    [-274., -128.],
    [-316., -124.],
    [-408., -120.],
    [-422., -122.],
    [-438., 145.],
    [-424., 152.],
    [-426., 272.],
    [-314., 291.],
    [-226., 282.],
    [-172., 274.],
    [-165., 194.],
    [-106., 160.],
    [-80., 131.],
    [12., 110.],
    [76., 70.],
    [90., 0.],
];
const MOVE: Vec2 = Vec2::new(170., -76.);
/// The castle's rock, in the same frame.
const ROCK: Vec2 = Vec2::new(-76., 6.);
const STRAW: Colour = [206, 176, 132];
const SHADOW: Colour = [170, 140, 102];

#[derive(Clone, Copy, PartialEq)]
enum Age {
    Fort,
    Town,
    Empty,
    Fallen,
    Mended,
}

pub(super) fn citadel(s: &mut Site) {
    let age = match s.phase {
        Some("fort") => Age::Fort,
        Some("town") => Age::Town,
        Some("fallen") => Age::Fallen,
        Some("mended") => Age::Mended,
        _ => Age::Empty,
    };
    let ring = WALLS.map(|p| Vec2::from(p) + MOVE);
    s.polygon(EARTH, &ring, 0., 0.6);
    s.with_finish(Finish::Plaster, |s| {
        wall(s, &ring, age);
        houses(s, &ring, age);
        castle(s, age);
    });
}

fn wall(s: &mut Site, ring: &[Vec2], age: Age) {
    let n = ring.len();
    let round: f32 = (0..n).map(|i| ring[i].distance(ring[(i + 1) % n])).sum();
    let step = round / 38.;
    let whole = matches!(age, Age::Fort | Age::Town);
    let (mut from, mut tower) = (0.5 * step, 0);
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        let long = a.distance(b);
        let way = (b - a) / long;
        let out = -way.perp();
        // The main gate is in the south wall.
        let gate = i == 9;
        let m = if whole {
            1
        } else {
            s.steps((long / 9.) as usize, (long / 22.) as usize, 1)
                .max(1)
        };
        for k in 0..m {
            let at = |k: usize| a + way * long * k as f32 / m as f32;
            let h = match age {
                Age::Fort | Age::Town => 6.8,
                Age::Mended => 6.6 - 1.2 * spread(i * 31 + k),
                Age::Empty => 6.4 - 2.6 * spread(i * 31 + k),
                Age::Fallen => 4.4 - 3.4 * spread(i * 31 + k),
            };
            let mid = at(k).lerp(at(k + 1), 0.5);
            if gate && m > 1 && mid.distance(a.lerp(b, 0.5)) < 4. {
                continue;
            }
            segment(&mut s.m, STRAW, at(k), at(k + 1), 0., h, 3.4);
        }
        if whole && s.full() {
            let teeth = (long / 3.2) as usize;
            for k in 0..teeth {
                let p = a + way * long * (k as f32 + 0.5) / teeth as f32 + out * 1.3;
                s.placed(p, way.to_angle(), |s| {
                    s.block(STRAW, [0., 0., 1.5, 0.7], 6.8, 7.9);
                });
            }
        }
        while from < long {
            let p = a + way * from;
            let h = match age {
                Age::Fort | Age::Town => 9.,
                Age::Mended => 8.6,
                Age::Empty => 8. - 2. * spread(tower + 9),
                Age::Fallen => 5.5 - 4. * spread(tower + 9),
            };
            let line = [(4.2, 0.), (3.4, h)];
            s.post(STRAW, p, &line, s.steps(12, 8, 5));
            from += step;
            tower += 1;
        }
        from -= long;
    }
    // Two round towers and a high arch at the gate.
    let mid = ring[9].lerp(ring[10], 0.5);
    let h = if age == Age::Fallen { 5. } else { 9.4 };
    for side in [-1., 1.] {
        let p = mid + Vec2::new(0., side * 7.);
        s.post(STRAW, p, &[(4.6, 0.), (3.9, h + 1.)], s.steps(14, 8, 5));
    }
    s.relief(
        DARK,
        point(mid - Vec2::X * 1.8, 0.6),
        Vec2::NEG_X,
        &arch(3.6, 5., true, 5),
        0.3,
    );
}

/// Whether `p` is within `ring`.
fn within(p: Vec2, ring: &[Vec2]) -> bool {
    let mut inside = false;
    for (i, &a) in ring.iter().enumerate() {
        let b = ring[(i + 1) % ring.len()];
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y) {
            inside = !inside;
        }
    }
    inside
}

/// Some 300 houses on crooked lanes, with a bazaar from the gate to the castle.
fn houses(s: &mut Site, ring: &[Vec2], age: Age) {
    let rock = ROCK + MOVE;
    let cell = 16.5;
    // From far off a block of four houses is one.
    let lump = s.steps(1, 1, 2);
    for i in (0..34).step_by(lump) {
        for k in (0..26).step_by(lump) {
            let seed = i * 26 + k;
            let shake = Vec2::new(spread(seed), spread(seed + 400)) - 0.5;
            let p = (Vec2::new(i as f32, k as f32) - Vec2::new(16.5, 12.5)) * cell + shake * 5.;
            let clear = [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y]
                .iter()
                .all(|w| within(p + *w * 15., ring));
            // The bazaar runs north from the gate.
            let main = (p.y - (12. - 76.)).abs() < 11. && p.x < rock.x;
            let round = ((p - rock) / Vec2::new(66., 60.)).length() < 1.;
            if !clear || main || round || spread(seed + 900) < 0.1 {
                continue;
            }
            // The Sasanian town filled only the ground near the rock.
            if age == Age::Fort && p.distance(rock) > 170. {
                continue;
            }
            home(s, p, seed, age, lump as f32);
        }
    }
    let shops = s.steps(17, 9, 5);
    for j in 0..shops {
        let x = -245. + 290. * (j as f32 + 0.5) / shops as f32;
        for side in [-1., 1.] {
            let at = [x, 12. - 76. + side * 5.6, 230. / shops as f32, 5.];
            match age {
                Age::Fort => (),
                Age::Town => {
                    s.block(STRAW, at, 0.3, 4.2);
                    s.block(DARK, [x, at[1] - side * 2.5, 2.4, 0.2], 0.6, 2.8);
                }
                _ => {
                    let mean = if age == Age::Fallen { 0.9 } else { 2.6 };
                    s.broken(STRAW, at, 0.3, mean);
                }
            }
        }
    }
    // The great mosque by the bazaar: a court with an open vault on its south-western side.
    if age != Age::Fort {
        let p = Vec2::new(-120., 20.);
        let tall = if age == Age::Fallen { 1.6 } else { 5.4 };
        for side in [-1., 1.] {
            for at in [
                [p.x, p.y + side * 20., 46., 6.],
                [p.x + side * 20., p.y, 6., 36.],
            ] {
                if matches!(age, Age::Town | Age::Mended) {
                    s.block(STRAW, at, 0.3, tall);
                } else {
                    s.broken(STRAW, at, 0.3, 0.8 * tall);
                }
            }
        }
        if matches!(age, Age::Town | Age::Mended) {
            s.block(STRAW, [p.x - 20., p.y, 8., 13.], 0.3, 10.);
            let front = Vec3::new(p.x - 16., 0.6, p.y);
            s.relief(DARK, front, Vec2::X, &arch(7., 8., true, 5), 0.2);
        }
    }
}

fn home(s: &mut Site, p: Vec2, seed: usize, age: Age, lump: f32) {
    let l = (9. + 4.6 * spread(seed + 50)) * lump;
    let w = (9. + 4.6 * spread(seed + 150)) * lump;
    let h = 3. + 2.2 * spread(seed + 250);
    let c = if seed.is_multiple_of(3) {
        SHADOW
    } else {
        STRAW
    };
    let kept = age == Age::Mended && spread(seed + 77) > 0.8;
    match age {
        Age::Fort | Age::Town => {
            s.block(c, [p.x, p.y, l, w], 0.3, h);
            if !s.near() {
                return;
            }
            // Rooms under domes, a wind tower on the richer ones.
            let q = Vec2::new(p.x - 0.22 * l, p.y + 0.2 * w);
            s.cupola(STRAW, q, h, 0.2 * l, 1.7);
            if spread(seed + 11) > 0.45 {
                s.cupola(
                    STRAW,
                    Vec2::new(p.x + 0.24 * l, p.y + 0.2 * w),
                    h,
                    0.19 * l,
                    1.5,
                );
            }
            if seed.is_multiple_of(7) {
                let q = [p.x + 0.2 * l, p.y - 0.25 * w, 2., 2.];
                s.block(STRAW, q, h, h + 3.);
                s.block(DARK, [q[0], q[1], 2.08, 1.2], h + 1.6, h + 2.6);
            }
        }
        Age::Fallen => {
            // Most came down in twelve seconds: heaps, with a corner left here and there.
            let k = 0.7 + 0.9 * spread(seed + 5);
            s.taper(c, [p.x, p.y, l, w], 0.3, 0.7 + k, [0.6 * l, 0.5 * w]);
            if s.near() && spread(seed + 60) > 0.5 {
                s.block(
                    STRAW,
                    [p.x - 0.4 * l, p.y, 0.8, 0.5 * w],
                    0.3,
                    1. + 2.2 * spread(seed),
                );
            }
        }
        _ => {
            if !s.near() {
                s.block(c, [p.x, p.y, l, w], 0.3, 0.3 + 0.5 * h);
                return;
            }
            // Roofless rooms.
            let m = if kept {
                1.
            } else {
                0.4 + 0.5 * spread(seed + 3)
            };
            let m = if age == Age::Mended && !kept {
                0.6 * m
            } else {
                m
            };
            let top = 0.4 + h * m;
            for side in [-1., 1.] {
                s.block(
                    c,
                    [p.x + side * 0.46 * l, p.y, 0.9, w],
                    0.3,
                    top - 0.6 * spread(seed + 2),
                );
                let at = [p.x, p.y + side * 0.46 * w, l - 1.6, 0.9];
                s.block(c, at, 0.3, 0.5 * (1. + side) * 0.3 * h + 0.7 * top);
            }
            if kept {
                s.cupola(STRAW, p, top - 0.5, 0.3 * l, 1.8);
            }
        }
    }
}

/// How far the rock strays from an oval at the bearing `way`.
fn uneven(way: Vec2) -> f32 {
    let a = way.to_angle();
    1. + 0.09 * (2. * a + 0.8).sin() + 0.06 * (3. * a + 2.).sin()
}

/// The rock with its rings of walls: stables and barracks low down, the governor's house on top.
fn castle(s: &mut Site, age: Age) {
    let p = ROCK + MOVE;
    let worn = match age {
        Age::Fallen => 0.45,
        Age::Mended => 0.9,
        Age::Empty => 0.85,
        _ => 1.,
    };
    let n = s.steps(26, 16, 9);
    // The rock: an egg-shaped hill in three steep stages.
    for (half, lo, hi, lean) in [
        (Vec2::new(54., 46.), 0., 7., 4.),
        (Vec2::new(43., 34.), 6., 17., 6.),
        (Vec2::new(29., 23.), 16., 27., 6.),
    ] {
        let line = |half: Vec2| -> Vec<Vec2> {
            (0..n)
                .map(|i| {
                    let way = radial(i, n);
                    p + way * half * uneven(way) * (0.95 + 0.06 * spread(i + half.x as usize))
                })
                .collect()
        };
        let (a, b) = (line(half), line(half - lean));
        for i in 0..n {
            let j = (i + 1) % n;
            let quad = [
                point(a[i], lo),
                point(a[j], lo),
                point(b[j], hi),
                point(b[i], hi),
            ];
            face(s.m.part(SHADOW), &quad, point(radial(i, n), 0.4));
        }
        prism(s.m.part(EARTH), &b, hi - 0.2, hi, false);
        prism_colliders(&mut s.m, &b, lo, hi);
    }
    // A wall round each stage, broken by the quake.
    for (half, base, high, towers) in [
        (Vec2::new(52., 44.), 5., 8., 9),
        (Vec2::new(38., 29.), 16., 8., 7),
        (Vec2::new(24., 18.), 26., 6., 5),
    ] {
        let m = s.steps(30, 18, 10);
        for i in 0..m {
            let at = |i: usize| p + radial(i, m) * half * uneven(radial(i, m));
            let (a, b) = (at(i), at(i + 1));
            let mut h = high * worn;
            if age != Age::Fort && age != Age::Town {
                h -= (1. - worn) * high * 1.1 * spread(i + 5 * m);
            }
            segment(&mut s.m, STRAW, a, b, base - 4.5, base + h.max(0.8), 2.4);
        }
        for i in 0..towers {
            let q = p + radial(i, towers) * half * uneven(radial(i, towers));
            let h = high * worn + if worn > 0.8 { 2. } else { -2. * spread(i) };
            let line = [(4., base - 4.5), (3.2, base + h)];
            s.post(STRAW, q, &line, s.steps(12, 8, 5));
        }
    }
    // The governor's house, the square watchtower above it and, once, a small open pavilion.
    let top = 27.;
    match age {
        Age::Fallen => {
            for i in 0..s.steps(16, 9, 5) {
                let q = p + radial(i, 16) * (5. + 11. * spread(i));
                let k = 3. + 4. * spread(i + 20);
                s.taper(
                    STRAW,
                    [q.x, q.y, k, k],
                    top - 0.5,
                    top + 1. + 3. * spread(i + 40),
                    [0.5 * k, 0.4 * k],
                );
            }
        }
        _ => {
            let h = if age == Age::Fort { 5. } else { 8. };
            s.block(STRAW, [p.x - 4., p.y + 5., 20., 13.], top - 0.5, top + h);
            s.teeth(STRAW, [p.x - 4., p.y + 5., 20., 13.], top + h, 2.);
            s.taper(
                STRAW,
                [p.x + 9., p.y - 6., 9., 9.],
                top - 0.5,
                top + 14.,
                [7.6, 7.6],
            );
            s.teeth(STRAW, [p.x + 9., p.y - 6., 8., 8.], top + 14., 1.8);
            for u in [-9., -4., 1.] {
                let at = Vec3::new(p.x + u, top + 2., p.y + 11.5);
                s.relief(DARK, at, Vec2::Y, &arch(2.2, 3.8, true, 4), 0.12);
            }
            for way in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
                let q = p + Vec2::new(9., -6.) + way * 3.9;
                s.relief(
                    DARK,
                    point(q, top + 9.5),
                    way,
                    &arch(1.6, 2.8, true, 4),
                    0.25,
                );
            }
        }
    }
}

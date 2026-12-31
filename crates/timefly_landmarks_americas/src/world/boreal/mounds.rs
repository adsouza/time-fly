//! Mound City. Each heap has a house under it, burnt down on purpose, and somebody in it. `+x` is the river.
use super::*;

const GRASS: Colour = [112, 148, 78];
const CLAY: Colour = [176, 146, 104];

/// Where the mounds are, how far across and how high.
const ALL: [(f32, f32, f32, f32); 23] = [
    (4., -6., 15.2, 5.4),
    (-34., 14., 13., 3.6),
    (-62., -10., 12., 2.6),
    (-84., -44., 11., 2.2),
    (-50., -52., 12., 2.6),
    (-22., -36., 9., 1.8),
    (-8., -68., 12., 2.4),
    (24., -50., 10., 2.2),
    (34., -84., 10., 1.8),
    (58., -62., 11., 2.2),
    (86., -80., 9., 1.6),
    (50., -20., 11., 2.4),
    (88., -30., 10., 1.6),
    (66., 14., 12., 2.8),
    (92., 40., 9., 1.4),
    (38., 34., 10., 2.),
    (64., 66., 11., 2.),
    (20., 70., 12., 2.4),
    (-10., 44., 10., 2.),
    (-24., 82., 10., 1.6),
    (-54., 52., 12., 2.6),
    (-88., 26., 10., 1.8),
    (-84., 74., 9., 1.4),
];

pub(super) fn city(s: &mut Site) {
    let phase = s.phase.unwrap_or("mended");
    let low = match phase {
        "ploughed" => 0.42,
        _ => 1.,
    };
    if phase != "ploughed" {
        wall(s);
    }
    for (i, (x, z, r, h)) in ALL.into_iter().enumerate() {
        let p = Vec2::new(x, z);
        if phase == "building" && i % 6 == 4 {
            house(s, p);
            continue;
        }
        let c = if phase == "building" && i % 6 == 1 {
            CLAY
        } else if phase == "ploughed" {
            [150, 128, 86]
        } else {
            GRASS
        };
        hump(s, c, p, r * (1.2 - 0.2 * low), (h * low).max(0.7));
        if phase == "wood" {
            for k in 0..3 {
                let v = Vec2::from_angle(2.1 * k as f32 + x);
                s.tree(p + 0.86 * r * v, 13. + 2. * (k % 2) as f32, 4.4);
            }
        }
    }
    match phase {
        "building" => {
            folk(
                s,
                &[
                    (-20., 22.),
                    (-22., 24.),
                    (-24., 26.),
                    (-47., -34.),
                    (22., -36.),
                    (24., -38.),
                    (70., -4.),
                ],
                0.,
            );
            for (x, z) in [(-20., 26.), (-26., 30.), (-30., 32.)] {
                s.post([172, 132, 84], Vec2::new(x, z), &[(0.3, 0.), (0.5, 0.7)], 7);
            }
        }
        "wood" => {
            for i in 0..s.steps(30, 20, 12) {
                let t = i as f32;
                let p = Vec2::new(
                    -108. + 216. * ((0.618 * t) % 1.),
                    -108. + 216. * ((0.377 * t) % 1.),
                );
                if ALL
                    .iter()
                    .all(|m| p.distance(Vec2::new(m.0, m.1)) > m.2 + 3.)
                {
                    s.tree(p, 15., 5.);
                }
            }
        }
        "ploughed" => {
            for i in 0..s.steps(36, 18, 9) {
                let n = s.steps(36, 18, 9) as f32;
                s.block(
                    [136, 108, 78],
                    [0., -112. + 224. * (i as f32 + 0.5) / n, 226., 1.6],
                    0.,
                    0.63,
                );
            }
        }
        _ => {
            // One's been left flat, with posts, to show where the house was.
            for k in 0..16 {
                let a = TAU * k as f32 / 16.;
                s.block(
                    OAK,
                    [-52. + 9. * a.cos(), 6. * a.sin() + 82., 0.4, 0.4],
                    0.,
                    1.2,
                );
            }
            folk(s, &[(-104., 4.), (-102., 6.), (-12., 14.), (16., 26.)], 0.);
        }
    }
}

/// A bank all the way round, about as high as a person's chest, with a gap at each end of the day.
fn wall(s: &mut Site) {
    let h = 126.;
    let r = 34.;
    let mut line = vec![];
    let n = s.steps(8, 5, 3);
    for (k, (a, b)) in [(1., 1.), (-1., 1.), (-1., -1.), (1., -1.)]
        .into_iter()
        .enumerate()
    {
        for i in 0..=n {
            let t = 0.5 * PI * (k as f32 + i as f32 / n as f32);
            line.push(Vec2::new(
                a * (h - r) + r * t.cos(),
                b * (h - r) + r * t.sin(),
            ));
        }
    }
    let bank = |s: &mut Site, a: Vec2, b: Vec2| {
        s.strip(GRASS, [a, b], [0., 0.75], 4.6);
        s.strip(GRASS, [a, b], [0.7, 1.25], 2.4);
    };
    for i in 0..line.len() {
        let [a, b] = [line[i], line[(i + 1) % line.len()]];
        if a.distance(b) > 100. && (a.x - b.x).abs() < 1. {
            let gap = Vec2::new(0., 6. * (b.y - a.y).signum());
            let m = 0.5 * (a + b);
            bank(s, a, m - gap);
            bank(s, m + gap, b);
        } else {
            bank(s, a, b);
        }
    }
}

/// A house of posts and bark, with a floor of clay and no beds. It wasn't for living in.
fn house(s: &mut Site, p: Vec2) {
    s.block(CLAY, [p.x, p.y, 15., 11.], 0., 0.64);
    for k in 0..s.steps(28, 16, 10) {
        let n = s.steps(28, 16, 10) as f32;
        let a = TAU * k as f32 / n;
        let q = p + Vec2::new(6.6 * a.cos(), 4.6 * a.sin());
        s.block([142, 112, 80], [q.x, q.y, 1., 0.7], 0.6, 3.2);
    }
    s.hipped([164, 142, 108], [p.x, p.y, 15., 11.], [3.1, 6.6]);
    smoke(s, point(p, 7.), 1.);
}

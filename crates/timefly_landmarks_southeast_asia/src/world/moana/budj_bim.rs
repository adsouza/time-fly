//! Tae Rak, at Budj Bim: black rocks from the volcano, moved one at a time, to make a river go where you'd
//! like some eels. `x` runs down the water.
use super::*;

const LAVA: Colour = [78, 74, 74];
const POND: Colour = [84, 116, 112];
const GRASS: Colour = [140, 150, 92];

pub(super) fn traps(s: &mut Site) {
    let phase = s.phase.unwrap_or("looked-after");
    let dry = phase == "drained";
    s.block(GRASS, [0., 0., 104., 72.], 0., LOW);
    let water = if dry { [150, 146, 100] } else { POND };
    let lake: Vec<Vec2> = shore([24., 19.], 1.)
        .iter()
        .map(|p| *p + Vec2::new(-26., -4.))
        .collect();
    let low: Vec<Vec2> = shore([15., 12.], 1.)
        .iter()
        .map(|p| *p + Vec2::new(33., 14.))
        .collect();
    for pond in [&lake, &low] {
        s.polygon(water, pond, 0.3, LOW + 0.1);
        rim(s, pond);
    }
    let path =
        [(-3., 0.), (5., 4.), (12., 3.), (18., 9.), (20., 12.)].map(|(x, z)| Vec2::new(x, z));
    let other =
        [(-10., 10.), (-4., 18.), (6., 22.), (16., 20.), (21., 17.)].map(|(x, z)| Vec2::new(x, z));
    for (k, way) in [path, other].into_iter().enumerate() {
        for (i, w) in way.windows(2).enumerate() {
            let [a, b] = [bank(&way, i), bank(&way, i + 1)];
            let ring = [w[0] + a, w[1] + b, w[1] - b, w[0] - a];
            s.polygon(water, &ring, 0.3, LOW + 0.12 + 0.03 * k as f32);
            wall(s, w[0], w[1], 1.8, i + 9 * k);
            wall(s, w[0], w[1], -1.8, i + 9 * k + 4);
        }
        if !dry {
            weir(s, way[2], way[3] - way[1]);
        }
    }
    let houses = [
        (-4., -20.),
        (6., -24.),
        (15., -17.),
        (26., -23.),
        (36., -14.),
    ]
    .map(|(x, z)| Vec2::new(x, z));
    for (i, p) in houses.into_iter().enumerate() {
        house(s, p, phase == "eels", i);
    }
    for i in 0..s.steps(70, 40, 16) {
        let p = Vec2::new(-50. + 100. * odd(i), -34. + 68. * odd(i + 44));
        let wet = [(Vec2::new(-26., -4.), 27.), (Vec2::new(33., 14.), 18.)]
            .into_iter()
            .any(|(c, r)| c.distance(p) < r);
        let built = houses.iter().any(|h| h.distance(p) < 5.);
        if !wet && !built && !(p.x > -12. && p.x < 24. && p.y > -4. && p.y < 26.) {
            s.boulder(
                tone(LAVA, 14 * (i as i32 % 3)),
                p,
                0.4,
                0.5 + 0.7 * odd(i + 6),
            );
        }
    }
    for (x, z) in [
        (-46., 26.),
        (-36., 30.),
        (-14., 31.),
        (10., 32.),
        (44., 30.),
        (46., -28.),
        (-44., -31.),
        (0., -33.),
    ] {
        s.tree(Vec2::new(x, z), 0.3, 13. + 3. * odd(z.abs() as usize));
    }
    match phase {
        "eels" => {
            // A hollow tree with eels hung up in it and a small fire under.
            s.post(
                [128, 112, 94],
                Vec2::new(0., -12.),
                &[(1.3, 0.3), (0.9, 3.), (0.7, 7.)],
                9,
            );
            pane(s, DARK, Vec3::new(0., 0.7, -10.9), Vec2::Y, [0.9, 1.9]);
            folk(
                s,
                &[
                    (13., 0.),
                    (14., 5.8),
                    (4., 19.),
                    (2., -10.),
                    (-2., -11.),
                    (7., -20.),
                    (17., -13.),
                    (28., -19.),
                ],
                LOW,
            );
        }
        "drained" => {
            for i in 0..14 {
                let a = Vec3::new(-50. + 7.2 * i as f32, 1.7, -7.);
                s.rod(OAK, a - Vec3::Y * 1.7, a, 0.09);
                s.rod(OAK, a - Vec3::Y * 0.3, a + Vec3::new(7.2, -0.3, 0.), 0.04);
            }
            for (x, z) in [(-28., 0.), (-24., 4.), (-33., -1.), (-19., 2.)] {
                s.block(LIME, [x, z, 1.4, 0.6], 1.2, 1.9);
                s.block(DARK, [x + 0.8, z, 0.4, 0.4], 1.5, 2.);
                for q in [-0.5, 0.5] {
                    s.block(DARK, [x + q, z, 0.16, 0.4], 0.7, 1.3);
                }
            }
        }
        _ => {
            s.strip(
                [164, 146, 122],
                [Vec2::new(-12., 30.), Vec2::new(12., 12.)],
                [LOW, LOW + 0.5],
                1.8,
            );
            folk(
                s,
                &[(11., 12.6), (13., 0.), (14., -1.), (-4., 24.), (-6., 25.6)],
                LOW + 0.4,
            );
        }
    }
}

/// From the middle of a channel to its left bank at bend `i`, so that two reaches share a corner.
fn bank(way: &[Vec2], i: usize) -> Vec2 {
    let along = |k: usize| (way[k + 1] - way[k]).normalize();
    let [a, b] = [along(i.max(1) - 1), along(i.min(way.len() - 2))];
    let out = (a + b).normalize().perp();
    out / out.dot(a.perp())
}

fn rim(s: &mut Site, ring: &[Vec2]) {
    let n = ring.len();
    for i in 0..n {
        let [a, b] = [ring[i], ring[(i + 1) % n]];
        for q in 0..s.steps(3, 2, 1) {
            let p = a.lerp(b, q as f32 / 3.);
            s.boulder(
                tone(LAVA, 12 * ((i + q) as i32 % 3)),
                p,
                0.5,
                0.5 + 0.4 * odd(i * 3 + q),
            );
        }
    }
}

/// Rocks along one side of a channel.
fn wall(s: &mut Site, a: Vec2, b: Vec2, off: f32, seed: usize) {
    let side = off * (b - a).normalize().perp();
    let n = (a.distance(b) / if s.near() { 0.9 } else { 2. }) as usize;
    for i in 0..n {
        let p = a.lerp(b, (i as f32 + 0.5) / n as f32) + side;
        s.boulder(
            tone(LAVA, 12 * ((i + seed) as i32 % 3)),
            p,
            0.4,
            0.55 + 0.25 * odd(i + seed),
        );
    }
}

/// A wall across, with a hole in the middle and a very long basket in the hole.
fn weir(s: &mut Site, p: Vec2, way: Vec2) {
    s.placed(p, way.y.atan2(way.x), |s| {
        for z in [-1.7, -1.1, 1.1, 1.7] {
            s.boulder(LAVA, Vec2::new(0., z), 0.5, 0.7);
        }
        let n = 6;
        for i in 0..n {
            let r = [0.6, 0.36, 0.26, 0.2, 0.15, 0.1][i];
            let x = 0.55 * i as f32;
            s.beam(
                [196, 170, 112],
                Vec3::new(x, 1.1, 0.),
                Vec3::new(x + 0.56, 1.05, 0.),
                2. * r,
            );
        }
    });
}

/// A round house with a stone bottom, that you could stand up in the middle of.
fn house(s: &mut Site, p: Vec2, roof: bool, seed: usize) {
    let n = s.steps(14, 10, 7);
    for i in 1..n {
        let v = Vec2::from_angle(0.5 * PI + TAU * i as f32 / n as f32);
        let h = if roof || !(i + seed).is_multiple_of(4) {
            0.6
        } else {
            0.34
        };
        s.boulder(tone(LAVA, 10 * (i as i32 % 3)), p + 2.3 * v, LOW, h);
    }
    if roof {
        s.dome_on([142, 128, 88], [p.x, p.y], LOW + 0.5, 2.3, 1.7);
        pane(
            s,
            DARK,
            Vec3::new(p.x, LOW, p.y + 2.24),
            Vec2::Y,
            [0.9, 1.2],
        );
    }
}

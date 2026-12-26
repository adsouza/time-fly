//! Las Médulas: what was left of a hill of red earth after the Romans had washed it away for its
//! gold. `+x` runs north and `+z` east.
use super::*;

const RED: Colour = [206, 122, 66];
const PALE: Colour = [222, 156, 98];
const DEEP: Colour = [158, 84, 50];
/// The floor of the chestnut woods round the peaks, in the tone of the hills outside.
const FLOOR: Colour = [88, 90, 46];
const HALF: Vec2 = Vec2::new(170., 200.);

/// The mapped peaks: where each stands, how high and how broad it is.
const PEAKS: [[f32; 4]; 9] = [
    [146., 116., 38., 40.],
    [128., -29., 34., 36.],
    [-80., 78., 40., 44.],
    [-97., -6., 32., 38.],
    [-95., -150., 30., 36.],
    [40., -145., 44., 46.],
    [34., -98., 36., 34.],
    [87., 72., 42., 40.],
    [49., 106., 34., 34.],
];
/// The peaks that a ridge still joins.
const RIDGES: [[usize; 2]; 6] = [[0, 7], [7, 8], [8, 2], [2, 3], [5, 6], [4, 5]];

/// The height of the ground at `p`.
fn ground(p: Vec2) -> f32 {
    let mut h = 2.4 + 1.4 * (p.x * 0.05).sin() * (p.y * 0.043 + 1.).sin();
    let steep = |far: f32| {
        let t = ((1. - far) / 0.55).clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    for (i, [x, z, high, broad]) in PEAKS.into_iter().enumerate() {
        let d = p - Vec2::new(x, z);
        let a = d.to_angle();
        let k = i as f32;
        // Gullies run down every side.
        let ribs = 1. + 0.2 * (5. * a + k).sin() + 0.14 * (11. * a + 2. * k).sin();
        let spires = 0.8 + 0.2 * (d.x * 0.32 + k).sin() * (d.y * 0.29 - k).sin();
        h = h.max(high * steep(d.length() / (broad * ribs)) * spires);
    }
    for [i, j] in RIDGES {
        let [a, b] = [i, j].map(|k| Vec2::new(PEAKS[k][0], PEAKS[k][1]));
        let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0., 1.);
        let far = p.distance(a.lerp(b, t)) / (15. + 4. * (p.x * 0.21 + p.y * 0.17).sin());
        let high = 0.6 * PEAKS[i][2].min(PEAKS[j][2]) * (0.85 + 0.15 * (t * 19.).sin());
        h = h.max(high * steep(far));
    }
    // The washed ground lies round the peaks' feet alone, in a ragged outline: the land's own
    // ground shows past it.
    let foot = |[x, z, _, broad]: [f32; 4]| {
        let d = p - Vec2::new(x, z);
        let ragged = 1. + 0.12 * (3. * d.to_angle() + x).sin() + 0.06 * (7. * d.to_angle()).sin();
        1.5 * broad * ragged - d.length()
    };
    let inside = PEAKS.into_iter().map(foot).fold(f32::MIN, f32::max);
    let edge = ((HALF - 3.) - p.abs()).min_element();
    let keep = (inside.min(edge) / 28.).clamp(0., 1.);
    h * keep - 2. * (1. - keep)
}

pub(super) fn cliffs(s: &mut Site) {
    let now = s.phase == Some("now");
    let cell = [4., 7., 13.][s.steps(0, 1, 2)];
    let rock = |p: Vec3| 0.45 * (p.y - ground(p.xz()));
    let (lo, hi) = (
        Vec3::new(-HALF.x, -cell, -HALF.y),
        Vec3::new(HALF.x, 50., HALF.y),
    );
    s.block(FLOOR, [0., 0., 2. * HALF.x, 2. * HALF.y - 8.], 0., 0.62);
    let turf = now.then_some((-1., FLOOR));
    s.rock_skin(rock, [lo, hi], cell, [DEEP, RED, PALE], turf);
    s.solid_rock(HALF, 48., 9., rock);
    // Mouths of the galleries that the water burst out of.
    for (i, [x, z, _, broad]) in PEAKS.into_iter().enumerate() {
        for k in 0..2 {
            let out = Vec2::from_angle(2.4 * i as f32 + 2.2 * k as f32);
            let mut r = broad * 1.2;
            let p = Vec2::new(x, z);
            while r > 2. && ground(p + out * r) < 11. {
                r -= 0.5;
            }
            let line = arch(4., 6., false, s.steps(5, 3, 1));
            s.relief(DARK, point(p + out * (r + 1.6), 5.), out, &line, 0.1);
        }
    }
    if now {
        // Old chestnut trees, brought by the Romans to feed the miners.
        for i in 0..s.steps(230, 120, 46) {
            let p = Vec2::new(spread(i * 3 + 1) - 0.5, spread(i * 5 + 2) - 0.5) * 1.8 * HALF;
            let y = ground(p);
            if y < 6. {
                s.tree(p, y.max(0.) - 0.4, 7. + 6. * spread(i));
            }
        }
    } else {
        // Channels that carried the water and the washed earth away.
        for i in 0..4 {
            let z = -120. + 80. * i as f32;
            for k in 0..14 {
                let p = Vec2::new(-150. + 21. * k as f32, z + 9. * (k as f32 * 0.8).sin());
                let y = ground(p);
                if (0.3..5.).contains(&y) {
                    s.block(
                        MUDDY,
                        [p.x, p.y, 20., 2.4],
                        y.max(0.3) - 0.3,
                        y.max(0.7) + 0.2,
                    );
                }
            }
        }
    }
}

const MUDDY: Colour = [168, 112, 74];

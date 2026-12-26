//! Duoyishu, in the Ailao mountains: the Hani people's rice terraces, full of water and sky, and
//! their houses with thatched roofs like mushrooms. `+x` is east, down the hill.
use super::*;

const MUD: Colour = [128, 104, 74];
const SKY_WATER: Colour = [146, 168, 176];
const STUBBLE: Colour = [132, 134, 82];
const RICE: Colour = [122, 146, 66];
const THATCH: Colour = [142, 122, 86];
const EARTH_WALL: Colour = [178, 142, 98];
pub(super) const HALF: Vec2 = Vec2::new(90., 100.);
/// How many terraces there are, and how far each goes up.
const STEPS: usize = 26;
const RISE: f32 = 1.25;

/// How far out the edge of terrace `k` is at `a`, from the middle of the west side: `a` runs from
/// north (0) over east to south (1).
fn edge(k: usize, a: f32) -> f32 {
    let t = k as f32 / STEPS as f32;
    let round =
        0.08 * (9. * a + 1.).sin() + 0.05 * (17. * a + 4. * t).sin() + 0.03 * (31. * a).sin();
    // Nearly as wide as the ground at the foot.
    let reach = 88. * (1. - 0.72 * t) * (1. + round * (1. - 0.4 * t));
    // Longer down the hill than along it.
    reach * (0.98 + 0.75 * (PI * a).sin().powi(2) * (0.55 + 0.45 * t))
}

fn place(k: usize, a: f32) -> Vec2 {
    let r = edge(k, a);
    let way = Vec2::from_angle(PI * (a - 0.5));
    let p = Vec2::new(-HALF.x, 0.) + way * r;
    p.clamp(-HALF, HALF)
}

fn level(k: usize) -> f32 {
    LOW + RISE * (k + 1) as f32
}

pub(super) fn hillside(s: &mut Site) {
    s.block(RICE, [0., 0., 2. * HALF.x, 2. * HALF.y], 0., LOW);
    let n = s.steps(56, 36, 20);
    for k in 0..STEPS {
        terrace(s, k, n);
    }
    // The top is the village's.
    let top: Vec<_> = (0..=n).map(|i| place(STEPS, i as f32 / n as f32)).collect();
    s.polygon(
        [124, 116, 78],
        &top,
        level(STEPS - 1) - 0.4,
        level(STEPS - 1) + 0.2,
    );
    s.heap(HALF, 6., |p| {
        let from = p + Vec2::X * HALF.x;
        let a = from.y.atan2(from.x.max(0.01)) / PI + 0.5;
        let k = (0..STEPS).filter(|&k| edge(k, a) > from.length()).count();
        if k == 0 { 0. } else { level(k - 1) }
    });
    let y = level(STEPS - 1) + 0.2;
    for (i, [x, z]) in [
        [-82., -14.],
        [-80., 2.],
        [-81., 16.],
        [-69., -9.],
        [-67., 6.],
        [-56., -3.],
        [-55., 9.],
    ]
    .into_iter()
    .enumerate()
    {
        mushroom_house(s, Vec2::new(x, z), y, i);
    }
    for (i, [x, z]) in [[-86., -5.], [-74., 9.], [-61., -12.], [-47., 3.]]
        .into_iter()
        .enumerate()
    {
        s.tree(Vec2::new(x, z), y - 0.1, 5.5 + 0.5 * i as f32);
    }
}

/// One terrace: its bank of mud, the little dyke along its edge, and water or stubble behind it.
fn terrace(s: &mut Site, k: usize, n: usize) {
    let y = level(k);
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|i| i as f32 / n as f32);
        let ring = [place(k, a), place(k, b), place(k + 1, b), place(k + 1, a)];
        let out = 0.5 * (ring[0] + ring[1]) - 0.5 * (ring[2] + ring[3]);
        if out.length() < 0.05 {
            continue;
        }
        let bank = |p: Vec2, back: f32, y: f32| point(p - out.normalize() * back, y);
        let foot = [bank(ring[0], 0., y - RISE), bank(ring[1], 0., y - RISE)];
        let lip = [bank(ring[0], 0.35, y + 0.22), bank(ring[1], 0.35, y + 0.22)];
        let inner = [bank(ring[0], 0.9, y + 0.2), bank(ring[1], 0.9, y + 0.2)];
        let part = s.m.part(if (i + k).is_multiple_of(5) { RICE } else { MUD });
        face(part, &[foot[0], foot[1], lip[1], lip[0]], point(out, 0.));
        face(part, &[lip[0], lip[1], inner[1], inner[0]], Vec3::Y);
        // Paddies a few pieces long share one colour.
        let paddy = spread(k * 13 + (a * (7. + k as f32 % 4.)) as usize * 5);
        let c = match paddy {
            p if p < 0.62 => SKY_WATER,
            p if p < 0.82 => STUBBLE,
            _ => RICE,
        };
        let floor = [
            point(ring[0], y),
            point(ring[1], y),
            point(ring[2], y),
            point(ring[3], y),
        ];
        face(s.m.part(c), &floor, Vec3::Y);
    }
}

/// Earth walls on a stone foot, and a roof of thatch with four slopes.
fn mushroom_house(s: &mut Site, p: Vec2, y: f32, i: usize) {
    s.placed(p, 0.5 * spread(i * 7) - 0.25, |s| {
        let w = 6.4 + (i % 3) as f32;
        s.block(STONE, [0., 0., w + 0.4, 6.4], y - 0.6, y + 0.7);
        s.block(EARTH_WALL, [0., 0., w, 6.], y + 0.7, y + 4.4);
        s.taper(
            THATCH,
            [0., 0., w + 2.2, 8.2],
            y + 4.,
            y + 5.,
            [w + 1.6, 7.6],
        );
        s.taper(THATCH, [0., 0., w + 1.6, 7.6], y + 5., y + 8., [1.8, 0.5]);
        s.block(SHADE, [0.5 * w + 0.02, 0., 0.1, 1.2], y + 0.7, y + 2.6);
        s.block(SHADE, [0.5 * w + 0.02, 2., 0.1, 0.6], y + 2.4, y + 3.1);
    });
}

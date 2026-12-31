//! Mountains in China with their heads in a cloud, and the one thing on each that you'd tell somebody
//! about when you got down.
use super::*;

mod bridge;
mod falls;
mod jade;
mod jianglang;
mod lift;
mod pine;
mod python;
mod shilin;
mod thumb;

const LEAF: Colour = [84, 116, 70];
const PLANK: Colour = [156, 124, 90];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "bailong-elevator" => lift::elevator(s),
        "huangshan-welcoming-pine" => pine::pine(s),
        "jianglang-peaks" => jianglang::three(s),
        "shilin-stone-forest" => shilin::forest(s),
        "sanqingshan-python" => python::python(s),
        "wuyi-jade-maiden" => jade::maiden(s),
        "lushan-guanyin-bridge" => bridge::arch(s),
        "nuorilang-falls" => falls::curtain(s),
        "fanjingshan-golden-summit" => thumb::summit(s),
        _ => return None,
    }
    Some(())
}

/// A number from 0 to 1 that looks picked by nobody.
fn odd(i: usize) -> f32 {
    let mut h = (i as u32 + 7).wrapping_mul(0x9E37_79B9);
    for by in [0x85EB_CA6B, 0xC2B2_AE35_u32] {
        h = (h ^ (h >> 15)).wrapping_mul(by);
    }
    ((h ^ (h >> 16)) >> 8) as f32 / (1 << 24) as f32
}

fn tone(c: Colour, by: i32) -> Colour {
    c.map(|v| (v as i32 + by).clamp(0, 255) as u8)
}

/// A ring with a wobble, `half` across each way.
fn ring(half: [f32; 2], k: f32, seed: usize) -> Vec<Vec2> {
    (0..18)
        .map(|i| {
            let v = Vec2::from_angle(TAU * (i as f32 + 0.37) / 18.);
            k * v * Vec2::from(half) * (0.86 + 0.14 * odd(i + seed))
        })
        .collect()
}

/// A tower of rock with trees on its head and in its cracks: `half` across at the foot, `high` up to where
/// the trees start. `waist` is how much of its foot it still has at the top.
fn tower(s: &mut Site, rock: Colour, p: Vec2, half: [f32; 2], high: f32, waist: f32, seed: usize) {
    let r = half[0].min(half[1]);
    s.placed(p, 0., |s| {
        s.crag(
            &[tone(rock, -12), rock, tone(rock, -8), tone(rock, 8), LEAF],
            &[
                (ring(half, 1.12, seed), -4.),
                (ring(half, 1., seed + 5), 0.16 * high),
                (ring(half, 0.5 * (1. + waist), seed + 9), 0.5 * high),
                (ring(half, 1.06 * waist, seed + 14), 0.84 * high),
                (ring(half, 0.8 * waist, seed + 20), high),
            ],
            0.4 * r,
            0.05,
        );
        for i in 0..s.steps(9, 6, 3) {
            let a = TAU * odd(i + seed);
            let k = 0.66 * waist * odd(i + seed + 60).sqrt();
            let q = Vec2::new(half[0] * k * a.cos(), half[1] * k * a.sin());
            s.boulder(
                tone(LEAF, 9 * (i as i32 % 3) - 9),
                q,
                high + 0.05 * r,
                r * waist * (0.2 + 0.1 * odd(i + seed + 80)),
            );
        }
        for i in 0..s.steps(8, 5, 0) {
            let t = 0.2 + 0.6 * odd(i + seed + 200);
            let v = Vec2::from_angle(TAU * odd(i + seed + 260));
            let k = 0.93 * (1. - (1. - waist) * t);
            s.boulder(
                tone(LEAF, -8),
                v * Vec2::from(half) * k,
                t * high,
                0.13 * r + 0.8,
            );
        }
    });
}

/// People, standing about on `lo` and looking at it.
fn folk(s: &mut Site, all: &[(f32, f32)], lo: f32) {
    const COATS: [Colour; 5] = [
        [196, 72, 60],
        [62, 104, 152],
        [232, 188, 82],
        [232, 226, 212],
        [92, 132, 92],
    ];
    if !s.near() {
        return;
    }
    for (i, &(x, z)) in all.iter().enumerate() {
        let c = COATS[(3 * i + all.len()) % 5];
        s.figure(c, Vec2::new(x, z), lo, 1.7);
    }
}

/// A plank path on posts, with a rail, through `way`.
fn planks(s: &mut Site, way: &[Vec3], wide: f32) {
    for w in way.windows(2) {
        let across = 0.5 * wide * (w[1] - w[0]).cross(Vec3::Y).normalize_or_zero();
        let under = Vec3::Y * 0.25;
        for (ring, out) in [
            (
                [w[0] - across, w[0] + across, w[1] + across, w[1] - across],
                Vec3::Y,
            ),
            (
                [w[0] - across, w[0] + across, w[1] + across, w[1] - across].map(|p| p - under),
                Vec3::NEG_Y,
            ),
        ] {
            face(s.m.part(PLANK), &ring, out);
        }
        for side in [-1., 1.] {
            let e = side * across;
            let ring = [w[0] + e, w[1] + e, w[1] + e - under, w[0] + e - under];
            face(s.m.part(tone(PLANK, -16)), &ring, side * across);
            s.rod(
                BARK,
                w[0] + e + Vec3::Y * 1.1,
                w[1] + e + Vec3::Y * 1.1,
                0.06,
            );
            s.rod(BARK, w[0] + e, w[0] + e + Vec3::Y * 1.1, 0.06);
        }
        let mid = 0.5 * (w[0] + w[1]) - 0.5 * under;
        let size = (w[1] - w[0]).abs() + Vec3::new(wide, 0.3, wide);
        s.m.collide(mid, size);
    }
}

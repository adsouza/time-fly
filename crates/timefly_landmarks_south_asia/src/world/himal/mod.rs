//! High up: a monastery that has been knocked down, burnt and put back, a temple by a lake that is shut for
//! seven months by the snow, and a chair that somebody was made a king on.
use super::*;

mod hemkund;
mod tengboche;
mod throne;

/// The top of any flat thing that lies on a pad, clear of the pad.
const LOW: f32 = 0.64;
const LIME: Colour = [236, 230, 216];
const MAROON: Colour = [132, 58, 52];
const GOLD: Colour = [218, 176, 78];
const OAK: Colour = [104, 80, 60];
const TURF: Colour = [120, 138, 82];
const ROCK: Colour = [142, 136, 126];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "tengboche-monastery" => tengboche::gompa(s),
        "hemkund-sahib" => hemkund::star(s),
        "norbugang-throne" => throne::park(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

fn tone(c: Colour, by: i32) -> Colour {
    c.map(|v| (v as i32 + by).clamp(0, 255) as u8)
}

/// A number from 0 to 1 that looks picked by nobody.
fn odd(i: usize) -> f32 {
    let mut h = (i as u32 + 7).wrapping_mul(0x9E37_79B9);
    for by in [0x85EB_CA6B, 0xC2B2_AE35_u32] {
        h = (h ^ (h >> 15)).wrapping_mul(by);
    }
    ((h ^ (h >> 16)) >> 8) as f32 / (1 << 24) as f32
}

/// A ring with a wobble, `half` across each way.
fn ring(half: [f32; 2], seed: usize) -> Vec<Vec2> {
    (0..22)
        .map(|i| {
            let v = Vec2::from_angle(TAU * (i as f32 + 0.37) / 22.);
            v * Vec2::from(half) * (0.86 + 0.14 * odd(i + seed))
        })
        .collect()
}

/// A few people in big coats. Only near by, since nobody can see a person from there anyway.
fn folk(s: &mut Site, all: &[(f32, f32)], lo: f32) {
    const COATS: [Colour; 5] = [
        [196, 62, 54],
        [226, 164, 62],
        [70, 104, 146],
        [228, 220, 204],
        [104, 128, 88],
    ];
    if s.near() {
        for (i, &(x, z)) in all.iter().enumerate() {
            s.figure(
                COATS[i % 5],
                Vec2::new(x, z),
                lo,
                1.6 + 0.05 * (i % 3) as f32,
            );
        }
    }
}

/// A flat pane on a wall that looks along `out`, from the middle of its foot.
fn pane(s: &mut Site, c: Colour, at: Vec3, out: Vec2, [wide, high]: [f32; 2]) {
    let across = 0.5 * wide * point(out.perp(), 0.);
    let base = at + 0.05 * point(out, 0.);
    let up = high * Vec3::Y;
    let q = [
        base - across,
        base + across,
        base + across + up,
        base - across + up,
    ];
    face(s.m.part(c), &q, point(out, 0.));
}

/// A window as they make them up here: black round it, and wider at the bottom, so that it looks like
/// somebody with a lot of make-up on.
fn window(s: &mut Site, at: Vec3, out: Vec2, [w, h]: [f32; 2]) {
    if s.near() {
        pane(s, [58, 44, 42], at - Vec3::Y * 0.2, out, [w + 0.6, h + 0.4]);
    }
    let lift = 0.05 * point(out, 0.);
    pane(s, [92, 116, 132], at + lift, out, [w, h]);
}

/// A string of flags from `a` to `b`: blue, white, red, green, yellow, and then again.
fn flags(s: &mut Site, a: Vec3, b: Vec3) {
    const FLAGS: [Colour; 5] = [
        [62, 108, 168],
        [236, 234, 228],
        [198, 62, 52],
        [78, 142, 86],
        [230, 190, 66],
    ];
    if !s.near() {
        return;
    }
    let n = (a.distance(b) / 0.8) as usize;
    let sag = |t: f32| a.lerp(b, t) - Vec3::Y * (0.12 * a.distance(b) * 4. * t * (1. - t));
    for i in 0..n {
        let [p, q] = [i as f32, i as f32 + 0.74].map(|t| sag(t / n as f32));
        s.m.flags.push(
            timefly_landmarks_kit::flags::Flag::new(
                p,
                p.distance(q),
                0.55,
                0.0,
                timefly_landmarks_kit::flags::Pattern::Solid(FLAGS[i % 5]),
            )
            .with_shape(timefly_landmarks_kit::flags::Shape::Hanging)
            .with_way((q - p).xz().normalize_or(Vec2::X)),
        );
    }
}

/// A chorten `h` high: steps, a pot, thirteen rings, and the sun and the moon on top.
fn chorten(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    for (k, (a, b)) in [(0.56, 0.13), (0.46, 0.22), (0.38, 0.3)].iter().enumerate() {
        let from = if k == 0 { lo - 0.3 } else { lo };
        s.block(LIME, [p.x, p.y, a * h, a * h], from, lo + b * h);
    }
    let n = s.steps(14, 10, 6);
    s.post(
        LIME,
        p,
        &[
            (0.13 * h, lo + 0.29 * h),
            (0.17 * h, lo + 0.42 * h),
            (0.15 * h, lo + 0.52 * h),
            (0.05 * h, lo + 0.56 * h),
        ],
        n,
    );
    s.block(
        LIME,
        [p.x, p.y, 0.13 * h, 0.13 * h],
        lo + 0.54 * h,
        lo + 0.62 * h,
    );
    s.post(
        GOLD,
        p,
        &[
            (0.055 * h, lo + 0.61 * h),
            (0.02 * h, lo + 0.9 * h),
            (0.05 * h, lo + 0.91 * h),
            (0., lo + h),
        ],
        s.steps(10, 7, 5),
    );
}

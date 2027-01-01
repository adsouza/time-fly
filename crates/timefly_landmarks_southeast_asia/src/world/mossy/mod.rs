//! Woods where it's wet, and old, and there's somebody in every one of them who isn't in any other.
use super::atolls::{LIME, LOW, SOOT, cottage, glider, ground, isle, launch, mix, pane, tree};
use super::moana::{OAK, folk, odd, palm, tone};
use super::*;
use timefly_core::ease::smoothstep_f32 as ease;

mod down_under;
mod islands;
mod misty;

pub(super) const BARK: Colour = [132, 112, 92];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "jomon-sugi" => islands::sugi(s),
        "kinsakubaru" => islands::rabbits(s),
        "minamijima" => islands::pond(s),
        "anmon-falls" => misty::anmon(s),
        "wuyipeng-pandas" => misty::pandas(s),
        "dalongtan-monkeys" => misty::monkeys(s),
        "lamington-treetops" => down_under::treetops(s),
        "barron-falls" => down_under::barron(s),
        "dove-lake" => down_under::dove(s),
        "ubirr" => down_under::ubirr(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A pointy tree, `h` high, all skirts.
pub(super) fn conifer(s: &mut Site, c: Colour, p: Vec2, y: f32, h: f32) {
    s.post(BARK, p, &[(0.03 * h, y - 0.4), (0.02 * h, y + 0.3 * h)], 5);
    s.post(
        c,
        p,
        &[
            (0.19 * h, y + 0.18 * h),
            (0.11 * h, y + 0.52 * h),
            (0.12 * h, y + 0.54 * h),
            (0., y + h),
        ],
        7,
    );
}

/// A lot of pointy trees, wherever `ok` says.
pub(super) fn firs(
    s: &mut Site,
    half: [f32; 2],
    n: usize,
    tall: f32,
    lo: impl Fn(Vec2) -> f32,
    ok: impl Fn(Vec2) -> bool,
) {
    for i in 0..s.steps(n, 3 * n / 4, n / 2) {
        let u = Vec2::new(2. * odd(i + 17) - 1., 2. * odd(i + 1217) - 1.);
        let p = u * Vec2::from(half);
        if u.length() < 0.83 && ok(p) {
            let c = mix([48, 82, 58], [84, 112, 72], odd(i + 2217));
            conifer(s, c, p, lo(p), tall * (0.7 + 0.5 * odd(i + 3217)));
        }
    }
}

/// A fern that thinks it's a palm tree. It's older than palm trees, so it might be the other way about.
fn tree_fern(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    s.post(
        [92, 74, 58],
        p,
        &[(0.05 * h, lo - 0.3), (0.036 * h, lo + h)],
        5,
    );
    let n = s.steps(11, 7, 5);
    for k in 0..n {
        let v = Vec2::from_angle(TAU * k as f32 / n as f32 + p.x);
        let top = point(p, lo + h);
        let [b, c] = [
            top + point(0.3 * h * v, 0.1 * h),
            top + point(0.58 * h * v, -0.04 * h),
        ];
        let w = 0.09 * h * point(v.perp(), 0.);
        let part = s.m.part([92, 146, 62]);
        face(part, &[top, b - w, c, b + w], Vec3::Y);
        face(part, &[top, b + w, c, b - w], Vec3::NEG_Y);
    }
}

/// One wave of `x` and one of `z`, for making things not flat.
pub(super) fn wobble(p: Vec2, x: f32, z: f32) -> f32 {
    (x * p.x).sin() * (z * p.y).cos()
}

/// How far `p` is from the edge of a stream with corners `(x, z, half its width)`. Less than nothing is wet.
pub(super) fn along(p: Vec2, line: &[(f32, f32, f32)]) -> f32 {
    line.windows(2)
        .map(|w| {
            let [a, b] = [0, 1].map(|i| Vec2::new(w[i].0, w[i].1));
            let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0., 1.);
            p.distance(a + t * (b - a)) - w[0].2 - t * (w[1].2 - w[0].2)
        })
        .fold(f32::MAX, f32::min)
}

/// Forest wherever `ok` says, `tall` high. One in `palms` of it is a palm, if that isn't nought.
pub(super) fn jungle(
    s: &mut Site,
    half: [f32; 2],
    n: usize,
    [tall, palms]: [f32; 2],
    lo: impl Fn(Vec2) -> f32,
    ok: impl Fn(Vec2) -> bool,
) {
    for i in 0..s.steps(n, 3 * n / 4, n / 2) {
        let u = Vec2::new(2. * odd(i + 11) - 1., 2. * odd(i + 1311) - 1.);
        let p = u * Vec2::from(half);
        if u.length() > 0.83 || !ok(p) {
            continue;
        }
        let c = mix([56, 98, 52], [116, 146, 66], odd(i + 2311));
        let h = tall * (0.7 + 0.5 * odd(i + 3311));
        if palms > 0. && i % palms as usize == 1 {
            palm(s, p, lo(p) - 0.3, 0.9 * h);
        } else {
            tree(s, c, p, lo(p), h);
        }
    }
}

/// Something with four legs. `[l, w, h]` is its middle, held up on `leg`.
pub(super) fn beast(
    s: &mut Site,
    c: Colour,
    p: Vec2,
    turn: f32,
    lo: f32,
    [l, w, h]: [f32; 3],
    leg: f32,
) {
    if !s.near() {
        return;
    }
    s.placed(p, turn, |s| {
        s.taper(
            c,
            [0., 0., l, w],
            lo + leg,
            lo + leg + h,
            [0.8 * l, 0.7 * w],
        );
        s.taper(
            c,
            [0.6 * l, 0., 0.4 * l, 0.6 * w],
            lo + leg + 0.3 * h,
            lo + leg + h,
            [0.26 * l, 0.44 * w],
        );
        for (a, b) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
            let q = [0.36 * a * l, 0.3 * b * w, 0.16 * l, 0.26 * w];
            s.block(c, q, lo - 0.1, lo + leg + 0.2 * h);
        }
    });
}

/// A tent, for people who mean to go home again.
pub(super) fn tent(s: &mut Site, c: Colour, [x, z]: [f32; 2], lo: f32) {
    s.ridged(c, [x, z, 3.4, 2.8], lo - 0.1, 1.9);
}

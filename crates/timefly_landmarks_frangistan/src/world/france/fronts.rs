//! What stands before a church and on it: doorways, towers and spires.
use super::*;

/// A deep doorway in a wall whose face stands at `at` and looks along `-x`: arches one inside
/// another, `wide` and `high` at the innermost, under a wall `span` wide and `top` high, `deep`
/// through. It stands open.
pub(in crate::world) fn portal(
    s: &mut Site,
    l: Look,
    at: Vec2,
    [wide, high]: [f32; 2],
    [span, top, deep]: [f32; 3],
) {
    s.placed(at, 0.5 * PI, |s| {
        // Now `+z` looks west, out of the church.
        let n = s.steps(4, 2, 1);
        for i in 0..n {
            let t = i as f32 / n as f32;
            let grow = 1. + 0.6 * t;
            let thick = deep / n as f32;
            let z = -deep + thick * (i as f32 + 0.5);
            let w = (wide * grow).min(span - 0.8);
            let c = if i % 2 == 0 {
                l.stone
            } else {
                tone(l.stone, -26)
            };
            s.bay(
                c,
                Vec2::new(0., z),
                0.,
                [w, high * (1. + 0.28 * t), top],
                [span - w, thick],
                l.pointed,
            );
        }
        if !s.near() {
            s.light(
                DARK,
                Vec3::new(0., LOW, 0.),
                Vec2::Y,
                [1.3 * wide, 1.2 * high],
                l.pointed,
            );
        }
    });
}

/// The same doorway shut: dark wood under a carved half circle.
pub(in crate::world) fn shut(s: &mut Site, l: Look, at: Vec2, [wide, high]: [f32; 2]) {
    let out = Vec2::NEG_X;
    for (i, grow) in [1.62, 1.4, 1.18]
        .into_iter()
        .enumerate()
        .take(s.steps(3, 2, 1))
    {
        let c = tone(l.stone, if i % 2 == 0 { -52 } else { 8 });
        let d = 0.05 * i as f32;
        s.light(
            c,
            point(at + out * d, LOW),
            out,
            [wide * grow, high * (0.72 + 0.28 * grow)],
            l.pointed,
        );
    }
    s.light(
        tone(l.stone, -14),
        point(at + out * 0.18, LOW),
        out,
        [wide, high],
        l.pointed,
    );
    s.light(
        OAK,
        point(at + out * 0.24, LOW),
        out,
        [0.92 * wide, 0.62 * high],
        false,
    );
}

pub(in crate::world) fn tone(c: Colour, by: i32) -> Colour {
    c.map(|v| (v as i32 + by).clamp(0, 255) as u8)
}

/// Four corner piers on a square tower at `p`, `half` out, each `r` thick, with a point on top.
pub(in crate::world) fn corners(
    s: &mut Site,
    c: Colour,
    p: Vec2,
    half: f32,
    r: f32,
    [lo, hi, tip]: [f32; 3],
) {
    for (i, k) in [-1., 1.]
        .into_iter()
        .flat_map(|i| [-1., 1.].map(|k| (i, k)))
    {
        let q = p + Vec2::new(i, k) * half;
        s.block(c, [q.x, q.y, r, r], lo, hi);
        if tip > hi {
            s.taper(c, [q.x, q.y, r, r], hi, tip, [0., 0.]);
        }
    }
}

/// An eight-sided spire over a square tower, with small spires at its corners and a cross.
pub(in crate::world) fn spire(s: &mut Site, c: Colour, p: Vec2, [r, lo, hi]: [f32; 3]) {
    s.steep(c, p, [r, lo, hi], 8);
    let tall = 0.26 * (hi - lo);
    for k in 0..4 {
        let q = p + Vec2::from_angle(PI * (0.25 + 0.5 * k as f32)) * 1.12 * r;
        s.steep(c, q, [0.24 * r, lo, lo + tall], 6);
    }
    cross(s, p, hi, 0.03 * (hi - lo) + 0.6);
}

pub(in crate::world) fn cross(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    let r = 0.06 * h + 0.04;
    s.beam(GOLD, point(p, lo - 0.4), point(p, lo + h), r);
    let arm = Vec2::Y * 0.32 * h;
    s.beam(
        GOLD,
        point(p - arm, lo + 0.66 * h),
        point(p + arm, lo + 0.66 * h),
        r,
    );
}

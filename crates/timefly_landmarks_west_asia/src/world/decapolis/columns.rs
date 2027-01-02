//! Columns. You put a roof on them, and then after a bit you don't.
use super::*;

/// One column with a square foot and a square hat.
pub(crate) fn column(s: &mut Site, c: Colour, p: Vec2, [lo, h]: [f32; 2], r: f32) {
    let n = s.steps(8, 6, 4);
    s.block(
        tone(c, -6),
        [p.x, p.y, 2.7 * r, 2.7 * r],
        lo - 0.4,
        lo + 0.6 * r,
    );
    s.post(c, p, &[(r, lo + 0.5 * r), (0.86 * r, lo + h - 1.4 * r)], n);
    s.block(
        tone(c, 9),
        [p.x, p.y, 2.7 * r, 2.7 * r],
        lo + h - 1.5 * r,
        lo + h,
    );
}

/// A row of columns from `a` to `b`, with a beam on top if it's `whole`. If it isn't, some of them are short.
pub(crate) fn row(
    s: &mut Site,
    c: Colour,
    [a, b]: [Vec2; 2],
    n: usize,
    [lo, h]: [f32; 2],
    r: f32,
    whole: bool,
) {
    let at = |i: usize| a.lerp(b, i as f32 / (n - 1).max(1) as f32);
    for i in 0..n {
        let bit = odd(i * 3 + (7. * (a.x + b.y).abs()) as usize);
        let p = at(i);
        if whole || bit > 0.52 {
            column(s, tone(c, (12. * bit) as i32 - 6), p, [lo, h], r);
        } else if bit > 0.2 {
            s.post(
                c,
                p,
                &[(r, lo - 0.3), (0.95 * r, lo + h * (0.12 + 0.7 * bit))],
                s.steps(8, 6, 4),
            );
        }
    }
    if whole {
        span(
            s,
            tone(c, 6),
            2.2 * r,
            [a, b],
            [lo + h - 0.05, lo + h + 0.9 * r],
        );
    }
}

/// Half a circle of steps for sitting on, open towards `+z` once it's `turn`ed.
pub(crate) fn seats(
    s: &mut Site,
    c: Colour,
    p: Vec2,
    turn: f32,
    [inner, outer]: [f32; 2],
    [lo, h]: [f32; 2],
    whole: bool,
) {
    let rows = s.steps(10, 6, 4);
    let n = 10;
    s.placed(p, turn, |s| {
        for i in 0..rows {
            let t = (i as f32 + 0.5) / rows as f32;
            let r = inner + (outer - inner) * t;
            let deep = (outer - inner) / rows as f32 + 0.05;
            for k in 0..n {
                let bit = odd(k + 11 * i);
                if !whole && t > 0.6 && bit < 0.34 {
                    continue;
                }
                let a = PI + PI * (k as f32 + 0.5) / n as f32;
                let long = (r + 0.5 * deep) * PI / n as f32 + 0.1;
                let tint = tone(c, if k % 3 == 1 { 7 } else { -3 });
                s.placed(Vec2::from_angle(a) * r, a - 0.5 * PI, |s| {
                    s.block(
                        tint,
                        [0., 0., long, deep],
                        lo - 1.,
                        lo + h * (i + 1) as f32 / rows as f32,
                    );
                });
            }
        }
    });
}

/// A temple or a church with a pointed roof, its door on `+z`.
pub(crate) fn hall(s: &mut Site, c: Colour, [l, w]: [f32; 2], [lo, h]: [f32; 2], roof: Colour) {
    s.block(c, [0., 0., l, w], lo - 1., lo + h);
    s.placed(Vec2::ZERO, 0.5 * PI, |s| {
        s.ridged(roof, [0., 0., w + 1., l + 1.], lo + h - 0.05, 0.26 * l)
    });
    let line = [(-0.5 * l, 0.), (0., 0.25 * l), (0.5 * l, 0.)].map(Vec2::from);
    s.relief(
        tone(c, 7),
        Vec3::new(0., lo + h, 0.5 * w + 0.52),
        Vec2::Y,
        &line,
        0.12,
    );
    for x in [-0.3, 0., 0.3] {
        let size = if x == 0. {
            [0.16 * l, 0.62 * h]
        } else {
            [0.1 * l, 0.46 * h]
        };
        s.light(
            SHADE,
            Vec3::new(x * l, lo, 0.5 * w + 0.03),
            Vec2::Y,
            size,
            false,
        );
    }
    for i in 0..s.steps(6, 4, 0) {
        let z = w * ((i as f32 + 0.5) / s.steps(6, 4, 1) as f32 - 0.5);
        for k in [-1., 1.] {
            let at = Vec3::new(k * (0.5 * l + 0.03), lo + 0.55 * h, z);
            s.light(SHADE, at, Vec2::new(k, 0.), [0.06 * w, 0.28 * h], false);
        }
    }
}

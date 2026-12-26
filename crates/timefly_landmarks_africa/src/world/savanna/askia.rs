//! The tomb of Askia Mohamed at Gao, a stepped hill of mud 17 m high, stuck full of wood that is
//! ladder and scaffold at once. The mosque beside it grew in the 20th century.
//!
//! `+x` is about east, the way people pray, `+z` south.
use super::*;

const MOUND: Vec2 = Vec2::new(-4.6, 0.6);

pub(super) fn tomb(s: &mut Site) {
    let later = s.phase == Some("now");
    s.with_finish(Finish::Plaster, |s| {
        mound(s);
        if later {
            hall(s, [15.4, 0., 16.6, 48.], 4.4);
            hall(s, [-18.6, 0., 7., 48.], 3.8);
            court(s);
        } else {
            hall(s, [15.4, 0., 12., 28.], 3.8);
            for (a, b) in [
                ((9.4, 14.), (-20., 14.)),
                ((-20., 14.), (-20., -14.)),
                ((-20., -14.), (9.4, -14.)),
            ] {
                mudwall(s, BANCO_DARK, [a.into(), b.into()], 0.6, [0., 2.2]);
            }
        }
    });
}

/// Three steps and a stump, each leaning in, with a ramp that winds round them.
fn mound(s: &mut Site) {
    let Vec2 { x, y: z } = MOUND;
    let steps = [
        [17.4, 15.2, 0., 5.6, 14.6, 12.6],
        [13.2, 11.2, 5.6, 10.6, 10.4, 8.6],
        [9., 7.4, 10.6, 14.6, 6.6, 5.2],
        [5., 4., 14.6, 17., 3.4, 2.6],
    ];
    for (i, [l, w, lo, hi, cl, cw]) in steps.into_iter().enumerate() {
        let c = if i % 2 == 0 { BANCO } else { [180, 137, 94] };
        s.taper(c, [x, z, l, w], lo, hi, [cl, cw]);
        for row in 0..3 {
            let t = (row as f32 + 0.5) / 3.;
            for (k, out) in WAYS.into_iter().enumerate() {
                let (far, long) = if k % 2 == 0 {
                    (l + (cl - l) * t, w)
                } else {
                    (w + (cw - w) * t, l)
                };
                let at = point(MOUND + out * 0.5 * far, lo + t * (hi - lo));
                torons(s, at, out, 0.8 * long, 8 - 2 * i.min(3), 1.1);
            }
        }
    }
    // The way up, on the side away from the prayer hall and round the corner.
    let zs = z + 7.4;
    s.climb(
        BANCO_DARK,
        Vec3::new(x + 7., 0., zs),
        Vec3::new(x - 6., 5.6, zs),
        1.7,
        0.,
    );
    s.climb(
        BANCO_DARK,
        Vec3::new(x - 6.4, 5.6, z + 5.),
        Vec3::new(x - 6.4, 10.4, z - 4.6),
        1.4,
        5.,
    );
}

/// A low prayer hall on thick pillars, open toward the court, with its niche to the east.
fn hall(s: &mut Site, [x, z, l, w]: [f32; 4], h: f32) {
    let n = (w / 4.).round() as usize;
    let bay = w / n as f32;
    if !s.near() {
        s.block(BANCO, [x, z, l, w], 0., h + 0.5);
        return;
    }
    s.block(BANCO_DARK, [x, z, l - 0.4, w - 0.4], 0., LOW);
    s.block(BANCO, [x, z, l, w], h - 0.5, h);
    s.room(BANCO, [x, z, l, w], 0.6, [h, h + 0.55], [[0.; 2]; 4]);
    s.room(
        BANCO,
        [x, z, l, w],
        0.7,
        [0., h - 0.5],
        [[1.6, 2.6], [0., 0.], [1.4, 2.4], [1.4, 2.4]],
    );
    let rows = ((l - 2.) / 3.6).floor().max(1.) as usize;
    for i in 0..rows {
        for k in 1..n {
            let q = [
                x + (l - 1.4) * ((i as f32 + 0.5) / rows as f32 - 0.5),
                z - 0.5 * w + bay * k as f32,
            ];
            s.block(BANCO, [q[0], q[1], 1., 1.2], LOW, h - 0.5);
        }
    }
    for k in 0..n {
        let u = z - 0.5 * w + bay * (k as f32 + 0.5);
        for side in [-1., 1.] {
            let at = Vec2::new(x + side * 0.5 * l, u);
            s.panel(NIGHT, at, Vec2::X * side, [1.2, 2.], LOW);
            if side > 0. && x > 0. {
                s.block(
                    BANCO,
                    [at.x + 0.3, at.y + 0.5 * bay - 0.2, 0.9, 0.9],
                    0.,
                    h + 0.9,
                );
            }
        }
    }
    if x > 0. {
        for u in [-1.7, 1.7] {
            s.taper(
                BANCO,
                [x + 0.5 * l + 0.9, z + u, 2.6, 2.6],
                0.,
                h + 2.4,
                [1., 1.],
            );
        }
    }
}

/// The wall round the yard with a few blunt teeth, and the graves in the open ground.
fn court(s: &mut Site) {
    let edge = [[-28., -29.], [28., -29.], [28., 29.], [-28., 29.]].map(Vec2::from);
    for i in 0..4 {
        let (a, b) = (edge[i], edge[(i + 1) % 4]);
        if i == 3 {
            mudwall(s, BANCO_DARK, [a, a.lerp(b, 0.44)], 0.5, [0., 2.]);
            mudwall(s, BANCO_DARK, [a.lerp(b, 0.56), b], 0.5, [0., 2.]);
        } else {
            mudwall(s, BANCO_DARK, [a, b], 0.5, [0., 2.]);
        }
    }
    s.tree(Vec2::new(0., 21.), 0., 6.5);
    s.tree(Vec2::new(1., -21.), 0., 5.5);
}

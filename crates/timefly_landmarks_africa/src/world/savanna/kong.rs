//! The great mosque of Kong: thick mud buttresses with pointed heads, wood sticking out in rows, and
//! two towers. The Islam of the southern savanna built like this from the 17th century on.
//!
//! `+x` is about east, the way people pray, `+z` south.
use super::*;

const HALF: Vec2 = Vec2::new(10., 9.2);

pub(super) fn mosque(s: &mut Site) {
    let ruin = s.phase == Some("burnt");
    s.with_finish(Finish::Plaster, |s| {
        if ruin {
            broken(s);
        } else {
            whole(s);
        }
    });
}

fn broken(s: &mut Site) {
    let corner = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].map(|(x, z)| Vec2::new(x, z) * HALF);
    for i in 0..4 {
        let (a, b) = (corner[i], corner[(i + 1) % 4]);
        for k in 0..7 {
            let h = 1. + 3.4 * spread(i * 13 + k * 5);
            let ends = [a.lerp(b, k as f32 / 7.), a.lerp(b, (k as f32 + 0.9) / 7.)];
            mudwall(s, BANCO_DARK, ends, 0.9, [0., h]);
        }
    }
    s.taper(BANCO_DARK, [10.6, 0., 4.4, 4.4], 0., 6.4, [2.6, 2.2]);
    for i in 0..9 {
        let p = Vec2::new(-6.6 + 1.5 * i as f32, 5. * (spread(i * 7) - 0.5));
        let r = 1.2 + spread(i * 3);
        s.post(
            BANCO_DARK,
            p,
            &[(r, 0.), (0.6 * r, 0.7), (0., 1.)],
            s.steps(8, 6, 4),
        );
    }
}

fn whole(s: &mut Site) {
    let [l, w] = [2. * HALF.x, 2. * HALF.y];
    let h = 5.4;
    s.block(BANCO, [0., 0., l, w], 0., h);
    s.room(BANCO, [0., 0., l, w], 0.5, [h, h + 0.7], [[0.; 2]; 4]);
    for (i, out) in WAYS.into_iter().enumerate() {
        let (far, long, n) = if i % 2 == 0 {
            (HALF.x, w, 7)
        } else {
            (HALF.y, l, 8)
        };
        for k in 0..n {
            let u = long * (k as f32 / (n - 1) as f32 - 0.5);
            let p = out * far + out.perp() * u;
            buttress(s, p, out, h + 2.);
            if k + 1 == n {
                continue;
            }
            let step = long / (n - 1) as f32;
            let q = p + out.perp() * 0.5 * step;
            torons(s, point(q, 3.), out, 0.4 * step, 2, 0.6);
            torons(s, point(q, 4.6), out, 0.4 * step, 2, 0.6);
            if k % 2 == 1 {
                s.panel(NIGHT, q, out, [1.1, 2.], LOW);
            }
        }
    }
    // The tower of the prayer niche, and the one the call comes from.
    tower(s, Vec2::new(HALF.x + 0.6, 0.), 4.6, 10.6);
    tower(s, Vec2::new(-HALF.x + 2.4, -HALF.y + 2.6), 4.8, 12.4);
}

fn buttress(s: &mut Site, p: Vec2, out: Vec2, top: f32) {
    let q = p + out * 0.3;
    let size = Vec2::new(1.2, 1.2) + Vec2::new(out.x.abs(), out.y.abs()) * 0.5;
    s.taper(BANCO, [q.x, q.y, size.x, size.y], 0., top - 0.9, [0.8, 0.8]);
    s.taper(BANCO, [q.x, q.y, 0.8, 0.8], top - 0.9, top, [0.15, 0.15]);
}

fn tower(s: &mut Site, p: Vec2, wide: f32, h: f32) {
    minaret(s, BANCO, p, [0., h], [wide, 0.5 * wide], 5);
    for out in [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]].map(Vec2::from) {
        let q = p + out * 0.2 * wide;
        s.taper(BANCO, [q.x, q.y, 0.7, 0.7], h, h + 1.1, [0.15, 0.15]);
    }
    s.taper(BANCO, [p.x, p.y, 0.9, 0.9], h, h + 1.9, [0.2, 0.2]);
    s.post(
        KAOLIN,
        p,
        &[(0.1, h + 1.8), (0.24, h + 2.05), (0., h + 2.4)],
        s.steps(8, 5, 4),
    );
}

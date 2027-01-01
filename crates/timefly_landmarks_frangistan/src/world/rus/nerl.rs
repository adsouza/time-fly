//! The church of the Intercession on the Nerl: one white room with one dome, on a small hill made by hand so
//! that the spring flood goes round it. `+x` is where its apses look.
use super::*;

const BASE: f32 = 3.6;

pub(super) fn church(s: &mut Site) {
    let first = s.phase == Some("first");
    let hill = if first { STONE } else { GRASS };
    s.taper(hill, [-1., 0., 34., 32.], 0., BASE, [20.5, 19.]);
    s.block(FLAGS, [-1., 0., 20.4, 18.8], BASE - 0.1, BASE + 0.06);
    s.placed(Vec2::ZERO, 0., |s| raised(s, first));
    for i in 0..5 {
        let p = Vec2::from_angle(1.1 + 0.42 * i as f32) * 21.;
        if !first {
            tree(s, p, 6. + (i % 3) as f32, i);
        }
    }
}

fn raised(s: &mut Site, first: bool) {
    let roof = if first { LEAD } else { IRON };
    let two = [WHITE, roof];
    let [l, w] = [11., 10.];
    let c = Vec2::new(-2., 0.);
    let hi = BASE + 11.4;
    s.block(WHITE, [c.x, 0., l, w], BASE, hi);
    for v in SIDES {
        let (half, long) = if v.x != 0. {
            (0.5 * l, w)
        } else {
            (0.5 * w, l)
        };
        let side = 0.5 * long * v.perp();
        let ends = [c + half * v - side, c + half * v + side];
        strips(s, WHITE, ends, v, [BASE, hi], 3);
        scallops(s, two, ends, v, hi, 3, half);
        // A belt of small arches on thin columns, half way up.
        if v != Vec2::X {
            let n = s.steps(15, 9, 5);
            for i in 0..n {
                let p = ends[0].lerp(ends[1], (i as f32 + 0.5) / n as f32) + 0.12 * v;
                s.light(
                    STONE,
                    point(p, BASE + 5.),
                    v,
                    [0.42 * long / n as f32, 1.5],
                    false,
                );
            }
            s.light(OAK, point(c + half * v, BASE), v, [1.7, 3.2], false);
        }
    }
    for (z, r, top) in [(-3.3, 1.5, 9.6), (0., 1.9, 10.4), (3.3, 1.5, 9.6)] {
        let p = Vec2::new(3.5, z);
        s.post(
            WHITE,
            p,
            &[(r, BASE), (r, BASE + top), (0., BASE + top)],
            12,
        );
        s.post(
            roof,
            p,
            &[(1.06 * r, BASE + top - 0.1), (0., BASE + top + 0.6 * r)],
            12,
        );
        s.light(
            DARK,
            Vec3::new(3.5 + r, BASE + 5., z),
            Vec2::X,
            [0.4, 2.6],
            false,
        );
    }
    s.block(WHITE, [c.x, 0., 4.8, 4.8], hi, hi + 2.4);
    let cap = if first { Cap::Helmet } else { Cap::Onion };
    drum(s, two, c, 1.75, [hi + 2.3, hi + 7.], cap);
    if !first {
        return;
    }
    // The walk round three sides, with a flat roof.
    let y = BASE + 5.4;
    for (x, z, l, w) in [
        (-2.5, 7.4, 17., 0.6),
        (-2.5, -7.4, 17., 0.6),
        (-10.7, 0., 0.6, 15.4),
    ] {
        s.block(WHITE, [x, z, l, w], y - 1.3, y);
        let (n, along) = if l > w {
            (5, Vec2::X * l)
        } else {
            (4, Vec2::Y * w)
        };
        for i in 0..=n {
            let p = Vec2::new(x, z) + (i as f32 / n as f32 - 0.5) * along * 0.95;
            s.block(WHITE, [p.x, p.y, 0.8, 0.8], BASE, y - 1.2);
        }
    }
    for [x, z, l, w] in [
        [-2.5, 6.2, 17., 2.6],
        [-2.5, -6.2, 17., 2.6],
        [-9.2, 0., 3.2, 10.],
    ] {
        s.block(STONE, [x, z, l, w], y - 0.3, y);
    }
}

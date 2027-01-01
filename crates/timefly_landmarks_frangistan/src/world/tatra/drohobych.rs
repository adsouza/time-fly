//! St George's in Drohobych: three log towers in a row with bulbs on top, brought here on carts from another
//! village in about 1657, and a bell tower of 1678 with an open gallery. `+x` is east.
use super::*;

const BELLS: Vec2 = Vec2::new(-22., 9.);

pub(super) fn church(s: &mut Site) {
    s.block(GRASS, [-5., 2., 58., 42.], 0., LOW);
    s.with_finish(Finish::Planking, |s| {
        for (x, w, high) in [(-7.2, 6.4, 0.), (0.4, 8.4, 3.), (7.8, 6., -1.)] {
            // Shingled skirts below, then a square shaft, then eight sides, then the bulb.
            log_room(s, LOGS, [x, 0., w, w], 5.);
            s.taper(SHINGLE, [x, 0., w + 3.4, w + 3.4], 3.6, 6.2, [w, w]);
            s.taper(SHINGLE, [x, 0., w, w], 6., 11. + high, [w - 1.4, w - 1.4]);
            bulb(s, Vec2::new(x, 0.), 0.42 * w, 11. + high);
        }
        for z in [-1., 1.] {
            // Singers stood in the two rooms at the sides.
            let p = Vec2::new(0.4, z * 5.6);
            s.post(LOGS, p, &[(2.4, 0.), (2.4, 5.4)], 8);
            bulb(s, p, 1.7, 5.4);
            for u in bays(20., 9) {
                let at = u + 0.3;
                if at.abs() > 3. {
                    s.block(OAK, [at, z * 5.6, 0.26, 0.26], 0., 3.8);
                }
            }
        }
        belfry(s);
    });
    for x in [-7.2, 7.8] {
        s.square_pane(PANE, Vec3::new(x, 7.6, 3.1), Vec2::Y, [0.9, 1.4]);
    }
    s.light(
        OAK,
        Vec3::new(-10.5, LOW, 0.),
        Vec2::NEG_X,
        [1.6, 2.6],
        false,
    );
    let [w, e, n, t] = [-32., 22., -17., 21.];
    fence(
        s,
        &[[w, -2.], [w, n], [e, n], [e, t], [w, t], [w, 2.]].map(Vec2::from),
    );
    for (i, (x, z)) in [(17., -12.), (16., 16.), (-12., -13.), (-28., 17.)]
        .into_iter()
        .enumerate()
    {
        tree(s, Vec2::new(x, z), 12. + 1.5 * i as f32, i % 2);
    }
}

fn bulb(s: &mut Site, p: Vec2, r: f32, lo: f32) {
    s.post(
        SHINGLE,
        p,
        &[(1.18 * r, lo - 0.2), (r, lo + 0.5), (r, lo + 0.9 * r)],
        8,
    );
    let y = lo + 0.9 * r;
    let line = [
        (1.1, 0.),
        (1.3, 0.45),
        (1.16, 0.95),
        (0.6, 1.35),
        (0.42, 1.5),
        (0.42, 2.),
        (0.58, 2.2),
        (0.4, 2.6),
        (0.06, 3.1),
    ];
    s.post(SHINGLE, p, &line.map(|(a, b)| (a * r, y + b * r)), 8);
    cross(s, p, y + 3. * r, 1.6);
}

/// 27 m high with its cross. The walls lean in, and the bells hang behind open arches.
fn belfry(s: &mut Site) {
    let p = BELLS;
    s.taper(SHINGLE, [p.x, p.y, 10.6, 10.6], 2.6, 4.4, [7., 7.]);
    s.taper(LOGS, [p.x, p.y, 7.5, 7.5], 0., 13.4, [6., 6.]);
    s.block(SHINGLE, [p.x, p.y, 7.6, 7.6], 13., 14.);
    for v in SIDES {
        for u in [-2.7, -0.9, 0.9, 2.7] {
            let q = p + v * 3.3 + v.perp() * u;
            s.block(OAK, [q.x, q.y, 0.3, 0.3], 14., 16.4);
        }
        s.light(OAK, point(p + v * 3.76, LOW), v, [1.4, 2.2], false);
    }
    s.block(DARK, [p.x, p.y, 4.6, 4.6], 14., 16.4);
    s.taper(SHINGLE, [p.x, p.y, 8.6, 8.6], 16.4, 20.6, [2., 2.]);
    s.post(OAK, p, &[(1.1, 20.4), (1.1, 22.)], 8);
    let cap = [(1.6, 22.), (1.5, 22.8), (0.6, 23.9), (0.1, 25.4)];
    s.post(SHINGLE, p, &cap, 8);
    cross(s, p, 25.2, 1.7);
}

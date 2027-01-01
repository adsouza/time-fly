//! The church at Hronsek, 1725 to 1726. Protestants were let build one per county, outside the walls, of wood,
//! in a year and with no tower. So the bells hang in a hut of their own. `+x` is the shorter arm.
use super::*;

const PLANKS: Colour = [150, 122, 90];
const BELLS: Vec2 = Vec2::new(44., -1.5);

pub(super) fn church(s: &mut Site) {
    s.block(GRASS, [10., 0., 82., 42.], 0., LOW);
    s.with_finish(Finish::Planking, |s| {
        for (arm, top) in [([0., 0., 18., 9.4], 6.), ([0., 0., 9.4, 23.6], 6.)] {
            log_room(s, PLANKS, arm, top);
            windows_round(s, arm, &[[1.6, 1.2], [4., 1.2]], [2.6, 0.9]);
        }
        s.taper(SHINGLE, [0., 0., 19.2, 10.8], 5.8, 11.4, [19.2, 0.2]);
        s.taper(SHINGLE, [0., 0., 10.8, 24.8], 5.8, 11.4, [0.2, 24.8]);
        belfry(s);
    });
    for v in SIDES {
        let far = if v.x == 0. { 11.8 } else { 9. };
        s.light(OAK, point(v * (far + 0.08), LOW), v, [1.8, 2.6], false);
        let tip = v * (far + 0.2);
        // Three gables have a cross. The fourth has a cockerel, who faces the weather.
        if v == Vec2::Y {
            s.beam(OAK, point(tip, 11.2), point(tip, 12.6), 0.07);
            s.beam(
                GOLD,
                point(tip + Vec2::X * 0.5, 12.7),
                point(tip - Vec2::X * 0.4, 12.9),
                0.24,
            );
            s.beam(
                GOLD,
                point(tip - Vec2::X * 0.4, 12.9),
                point(tip - Vec2::X * 0.7, 13.5),
                0.14,
            );
        } else {
            s.beam(OAK, point(tip, 11.2), point(tip, 13.), 0.09);
            let arm = 0.45 * v.perp();
            s.beam(OAK, point(tip - arm, 12.5), point(tip + arm, 12.5), 0.08);
        }
    }
    for (i, (x, z)) in [
        (20., 14.),
        (-22., -14.),
        (24., -16.),
        (-20., 15.),
        (44., 13.),
    ]
    .into_iter()
    .enumerate()
    {
        // Limes were planted round it when it was built.
        tree(s, Vec2::new(x, z), 14. + 1.5 * (i % 3) as f32, i % 2);
    }
}

fn belfry(s: &mut Site) {
    let p = BELLS;
    s.taper(PLANKS, [p.x, p.y, 5.6, 5.6], 0., 7.4, [4.6, 4.6]);
    s.taper(SHINGLE, [p.x, p.y, 7., 7.], 3., 4.2, [5., 5.]);
    for v in SIDES {
        s.light(DARK, point(p + v * 2.42, 5.), v, [1.6, 1.8], false);
    }
    s.taper(SHINGLE, [p.x, p.y, 6.2, 6.2], 7.2, 10., [1.6, 1.6]);
    let cap = [
        (0.7, 9.8),
        (0.7, 10.8),
        (1.2, 11.5),
        (0.9, 12.3),
        (0.1, 13.6),
    ];
    s.post(SHINGLE, p, &cap, 8);
    cross(s, p, 13.4, 1.2);
    s.light(
        OAK,
        point(p + Vec2::NEG_X * 2.84, LOW),
        Vec2::NEG_X,
        [1.3, 2.],
        false,
    );
}

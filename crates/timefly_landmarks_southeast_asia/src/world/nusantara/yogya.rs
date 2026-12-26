//! Taman Sari, the water garden of the sultans of Yogyakarta: three bathing pools behind high
//! walls, and the round mosque that was reached only by a tunnel. `+x` runs north.
use super::*;

/// The paved floor inside the walls, and the water in the pools.
const DECK: f32 = 1.7;
const POOL: f32 = 1.1;
const ROSE: Colour = [206, 176, 150];
const MOSS: Colour = [128, 130, 104];

/// The three pools: the north one for the household, the middle one, and the sultan's own.
const POOLS: [[f32; 4]; 3] = [
    [21.5, 0., 13., 18.],
    [2., 0., 13., 18.],
    [-24.5, 0., 9.5, 12.],
];
/// Where the sultan's tower stands.
const TOWER: f32 = -12.;

pub(super) fn pools(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let ruin = phase == "ruined";
    let plaster = match phase {
        "royal" => LIME,
        "ruined" => MOSS,
        _ => ROSE,
    };
    s.block(if ruin { TURF } else { PATH }, [0., 0., 74., 40.], 0., LOW);
    s.slab_round(PATH, [1., 0., 70., 27.], &POOLS, 0.2, DECK);
    for [x, z, l, w] in POOLS {
        let c = if ruin { MOSS } else { WATER };
        s.block(c, [x, z, l, w], 0.2, if ruin { 0.8 } else { POOL });
        if !ruin {
            // Fountains like mushrooms, and flower pots round the rim.
            for k in [-0.28, 0.28] {
                let line = [
                    (0.3, POOL - 0.2),
                    (0.24, 1.8),
                    (0.8, 1.9),
                    (0.5, 2.3),
                    (0., 2.5),
                ];
                s.post(plaster, Vec2::new(x, z + k * w), &line, s.steps(12, 8, 5));
            }
        }
        for i in 0..s.steps(5, 3, 0) {
            for side in [-1., 1.] {
                let p = Vec2::new(x + l * (i as f32 / 4. - 0.5), z + side * (0.5 * w + 1.1));
                let pot = [(0.34, DECK), (0.5, DECK + 0.5), (0.4, DECK + 0.8)];
                s.post(plaster, p, &pot, s.steps(10, 7, 5));
            }
        }
    }
    walls(s, plaster, ruin);
    tower(s, plaster, ruin);
    north_house(s, plaster, ruin);
    for side in [-1., 1.] {
        gate(s, plaster, side, ruin);
    }
    if ruin {
        for i in 0..s.steps(16, 10, 5) {
            let p = Vec2::new(
                66. * (spread(i * 5 + 1) - 0.5),
                24. * (spread(i * 3 + 2) - 0.5),
            );
            if (p.x - TOWER).abs() > 7. && p.x < 27. {
                s.tree(p, 0.6, 3. + 4. * spread(i));
            }
        }
    }
}

fn walls(s: &mut Site, c: Colour, ruin: bool) {
    let high = DECK + 5.4;
    for side in [-1., 1.] {
        let z = side * 14.;
        for [a, b] in [[-34., -2.6], [2.6, 36.]] {
            let (mid, long) = (0.5 * (a + b), b - a);
            let top = if ruin && side * mid > 0. {
                DECK + 3.
            } else {
                high
            };
            s.block(c, [mid, z, long, 1.1], 0., top);
            s.block(c, [mid, z, long, 1.5], top, top + 0.4);
            // Shallow panels break up the wall.
            for i in 0..s.steps(6, 4, 0) {
                let x = a + long * (i as f32 + 0.5) / 6.;
                s.block(c, [x, z, 0.7, 1.5], 0.3, top);
            }
        }
    }
    s.block(c, [-34., 0., 1.1, 28.], 0., high);
    s.block(c, [35.4, 0., 1.1, 28.], 0., high);
}

/// The tower from which the sultan watched, with a wing on each side of it.
fn tower(s: &mut Site, c: Colour, ruin: bool) {
    let roof = if ruin { MOSS } else { TILE };
    for side in [-1., 1.] {
        let at = [TOWER, side * 7.6, 6.4, 8.];
        s.room(
            c,
            at,
            0.6,
            [DECK, DECK + 4.4],
            [[1.6, 2.8], [1.6, 2.8], [0., 0.], [0., 0.]],
        );
        if ruin && side > 0. {
            continue;
        }
        s.four_slopes(roof, [TOWER, side * 7.6, 7.4, 8.8], DECK + 4.6, 2.4);
    }
    let body = [TOWER, 0., 6.8, 7.];
    s.room(
        c,
        body,
        0.8,
        [DECK, DECK + 5.2],
        [[2., 3.2], [2., 3.2], [0., 0.], [0., 0.]],
    );
    s.block(c, [TOWER, 0., 7.6, 7.8], DECK + 5.2, DECK + 5.6);
    let top = DECK + 9.6;
    s.room(
        c,
        [TOWER, 0., 5.4, 5.6],
        0.6,
        [DECK + 5.6, top],
        [[1.4, 2.4]; 4],
    );
    if ruin {
        return;
    }
    s.four_slopes(roof, [TOWER, 0., 6.8, 7.], top + 0.2, 2.8);
    s.post(
        c,
        Vec2::new(TOWER, 0.),
        &[(0.5, top + 2.6), (0.2, top + 3.6), (0., top + 4.4)],
        8,
    );
}

/// The long house on the north side, where the bathers dressed.
fn north_house(s: &mut Site, c: Colour, ruin: bool) {
    let at = [31.6, 0., 5.2, 24.];
    s.room(
        c,
        at,
        0.6,
        [DECK, DECK + 4.2],
        [[2., 3.], [0., 0.], [0., 0.], [0., 0.]],
    );
    for z in [-8., -4., 4., 8.] {
        s.block(DARK, [28.95, z, 0.14, 1.1], DECK + 1.2, DECK + 3.);
    }
    if !ruin {
        s.four_slopes(TILE, [31.6, 0., 6.4, 25.2], DECK + 4.4, 2.6);
    }
}

/// A gate with carved wings over its door, and steps down to the pools.
fn gate(s: &mut Site, c: Colour, side: f32, ruin: bool) {
    let z = side * 15.;
    for x in [-2.1, 2.1] {
        s.block(c, [x, z, 1.8, 3.6], 0., 6.4);
    }
    s.block(c, [0., z, 6., 3.6], 4.6, 6.8);
    if !(ruin && side < 0.) {
        s.taper(c, [0., z, 6.8, 3.8], 6.8, 9.2, [3., 1.6]);
        for x in [-2.7, 0., 2.7] {
            let y = if x == 0. { 9.2 } else { 7. };
            s.post(
                c,
                Vec2::new(x, z),
                &[(0.5, y - 0.4), (0.6, y + 0.4), (0., y + 1.8)],
                s.steps(8, 6, 4),
            );
        }
    }
    let (a, b) = (
        Vec3::new(0., LOW, side * 19.6),
        Vec3::new(0., DECK, side * 16.4),
    );
    s.climb(PATH, a, b, 2.4, 0.3);
}

/// The round mosque: two rings of rooms about a court open to the sky, where four flights of
/// steps meet on a platform and a fifth goes on up.
pub(super) fn round_mosque(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c = match phase {
        "royal" => LIME,
        "ruined" => MOSS,
        _ => ROSE,
    };
    let floor = 0.9;
    s.block(
        if phase == "royal" {
            PATH
        } else {
            [104, 112, 72]
        },
        [0., 0., 30., 30.],
        0.,
        LOW,
    );
    let n = s.steps(24, 16, 8);
    s.post(PATH, Vec2::ZERO, &[(11.6, 0.2), (11.6, floor)], n);
    // Walls in sections, with arches between them on both floors.
    for i in 0..16 {
        let way = radial(i, 16);
        let turn = way.to_angle();
        for (r, wide, open) in [(10.9, 4.35, i % 4 == 0), (5.4, 2.2, i % 2 == 0)] {
            s.placed(way * r, turn, |s| {
                for (lo, hi) in [(floor, floor + 4.1), (floor + 4.5, floor + 8.2)] {
                    if open {
                        for z in [-1., 1.] {
                            let w = 0.5 * wide - 0.7;
                            s.block(c, [0., z * (0.7 + 0.5 * w), 0.7, w], lo, hi);
                        }
                        s.block(c, [0., 0., 0.7, 1.4], lo + 2.6, hi);
                    } else {
                        s.block(c, [0., 0., 0.7, wide], lo, hi);
                        if r > 8. {
                            s.block(DARK, [0.32, 0., 0.14, 0.8], lo + 1.4, lo + 2.8);
                        }
                    }
                }
            });
        }
    }
    s.ring(c, Vec2::ZERO, [5., 11.4], floor + 4.1, floor + 4.5);
    if phase == "ruined" {
        for i in 0..s.steps(12, 8, 4) {
            s.tree(
                radial(i, 12) * (12.5 + 1.6 * spread(i)),
                0.4,
                3. + 3. * spread(i * 3),
            );
        }
    } else {
        s.ring(c, Vec2::ZERO, [5., 11.6], floor + 8.2, floor + 8.7);
    }
    // Four flights meet over a small basin.
    let top = floor + 2.4;
    for k in 0..4 {
        let way = radial(k, 4).rotate(Vec2::from_angle(0.25 * PI));
        s.climb(
            c,
            point(way * 4.6, floor),
            point(way * 1.3, top),
            1.2,
            floor,
        );
    }
    s.block(c, [0., 0., 2.6, 2.6], top - 0.4, top);
    let way = Vec2::X;
    s.climb(
        c,
        point(way * 1.2, top),
        point(way * 5.1, floor + 4.5),
        1.1,
        top - 0.3,
    );
    s.post(WATER, Vec2::ZERO, &[(0.9, floor), (0.9, floor + 0.12)], n);
}

//! Bamberg's Old Town Hall, on a stone boat of its own in the middle of the Regnitz, with a bridge through
//! its tower. `+x` points up the river, `+z` to the bishop's bank. The model's zero is the water.
use super::*;

const STONE: Colour = [206, 186, 150];
const ROSE: Colour = [214, 170, 150];
const OCHRE: Colour = [226, 196, 132];
const TIMBER: Colour = [122, 74, 56];
/// The road on the bridge.
const ROAD: f32 = 6.;

pub(super) fn hall(s: &mut Site) {
    let painted = s.phase == Some("now");
    s.with_finish(Finish::Stone, |s| {
        island(s);
        for (z0, z1, n) in [(6., 27., 2), (-8.2, -50., 4)] {
            span(s, z0, z1, n);
        }
    });
    s.with_finish(Finish::Plaster, |s| {
        long_house(s, painted);
        gate_tower(s, painted);
        riders(s, painted);
    });
}

fn island(s: &mut Site) {
    let line: Vec<Vec2> = [
        (34., 0.),
        (27., 6.4),
        (-27., 6.),
        (-34., 1.),
        (-27., -6.4),
        (5., -8.8),
        (18., -8.8),
        (27., -6.),
    ]
    .map(Vec2::from)
    .to_vec();
    s.polygon([164, 148, 122], &line, s.foot(-1.), 1.4);
    let inner: Vec<Vec2> = line.iter().map(|p| *p * Vec2::new(0.93, 0.95)).collect();
    s.polygon(STONE, &inner, 1.4, ROAD);
}

/// The upper bridge, from the tower to one bank.
fn span(s: &mut Site, z0: f32, z1: f32, n: usize) {
    let step = (z1 - z0) / n as f32;
    for i in 0..n {
        let z = z0 + step * (i as f32 + 0.5);
        s.placed(Vec2::new(11.5, z), 0.5 * PI, |s| {
            let wide = step.abs() - 2.2;
            let shape = [wide, ROAD - 1.1, ROAD];
            s.bay(STONE, Vec2::ZERO, s.foot(-1.), shape, [2.2, 6.6], false);
            for side in [-1., 1.] {
                s.block(
                    STONE,
                    [0., side * 3.3, step.abs() + 0.02, 0.4],
                    ROAD - 0.2,
                    ROAD + 1.,
                );
            }
        });
        s.block(
            COBBLES,
            [11.5, z, 6., step.abs() + 0.02],
            ROAD - 0.1,
            ROAD + 0.06,
        );
    }
}

fn long_house(s: &mut Site, painted: bool) {
    let plan = [-10., 0., 32., 11.4];
    let [lo, hi] = [ROAD, 17.];
    let wall = if painted { ROSE } else { PLASTER };
    s.block(wall, plan, lo, hi);
    s.block(STONE, [plan[0], plan[1], 32.6, 12.], hi - 0.7, hi);
    s.taper(TILES, [plan[0], plan[1], 33., 12.4], hi, 21., [29., 7.6]);
    s.taper(TILES, [plan[0], plan[1], 29., 7.6], 21., 24., [22., 0.4]);
    if !painted {
        for side in [-1., 1.] {
            let ends = [-26., 6.].map(|x| Vec2::new(x, side * 5.72));
            timbers(s, TIMBER, ends, Vec2::new(0., side), [ROAD + 4.4, hi], 10);
            panes(
                s,
                ends,
                Vec2::new(0., side),
                &[[7., 2.], [12.4, 2.]],
                7,
                1.2,
            );
        }
        return;
    }
    // The whole wall is one picture: painted pillars, painted people and a real leg of a cherub.
    for side in [-1., 1.] {
        let out = Vec2::new(0., side);
        let z = side * 5.72;
        for (i, u) in bays(30., 8).enumerate() {
            let x = -10. + u;
            s.square_pane(OCHRE, Vec3::new(x, lo + 0.4, z), out, [2.9, hi - lo - 1.4]);
            let robe = [
                [96, 122, 150],
                [158, 86, 82],
                [112, 134, 98],
                [176, 142, 84],
            ][i % 4];
            for [y, high] in [[7.2, 2.4], [12., 2.6]] {
                let at = Vec3::new(x, y, z + side * 0.05);
                if i % 2 == 0 || !s.near() {
                    s.square_pane(PANE, at, out, [1.5, high]);
                    s.light(STONE, at + Vec3::Y * (high + 0.1), out, [2., 0.7], false);
                } else {
                    s.light(robe, at, out, [1.3, 1.9], false);
                    s.medal(
                        [226, 188, 160],
                        at + Vec3::Y * 2.3 + point(out * 0.03, 0.),
                        out,
                        0.36,
                    );
                }
            }
        }
        for k in 0..9 {
            let x = -25.6 + 3.9 * k as f32;
            s.square_pane(
                [236, 224, 200],
                Vec3::new(x, lo, z + side * 0.03),
                out,
                [0.5, hi - lo - 0.8],
            );
        }
        let leg = Vec3::new(3.6, 9.4, z);
        s.beam(
            [232, 214, 190],
            leg,
            leg + Vec3::new(0.3, -1.2, side * 0.5),
            0.2,
        );
    }
}

fn gate_tower(s: &mut Site, painted: bool) {
    let wall = if painted { OCHRE } else { STONE };
    let top = 25.;
    for z in [-7., 4.8] {
        s.block(wall, [11.5, z, 11., 2.6], ROAD, 11.4);
    }
    for (x, l) in [(7.2, 2.4), (15.8, 2.4)] {
        s.block(wall, [x, -1.1, l, 14.2], ROAD, 11.4);
    }
    s.block(wall, [11.5, -1.1, 11., 14.4], 11., top);
    s.block(STONE, [11.5, -1.1, 11.8, 15.2], top - 0.8, top);
    for (z, side) in [(-8.35, -1.), (6.15, 1.)] {
        let out = Vec2::new(0., side);
        let at = |y: f32| Vec3::new(11.5, y, z);
        s.light(STONE, at(ROAD), out, [5.4, 5.6], false);
        s.light(
            DARK,
            at(ROAD) + point(out * 0.06, 0.),
            out,
            [4.4, 5.],
            false,
        );
        for x in [-3., 3.] {
            for y in [13., 18.] {
                s.square_pane(PANE, at(y) + Vec3::X * x, out, [1.4, 2.6]);
            }
        }
        if painted {
            // A balcony and the town's arms in white stone, over the road.
            s.block(WHITE, [11.5, z + side * 0.9, 5.4, 1.8], 12.2, 12.6);
            s.block(WHITE, [11.5, z + side * 1.7, 5.4, 0.2], 12.6, 13.6);
            s.square_pane(PANE, at(12.8), out, [1.8, 3.4]);
            s.medal(WHITE, at(18.6), out, 1.9);
            s.medal(GOLD, at(18.6) + point(out * 0.05, 0.), out, 1.2);
        }
        s.medal(WHITE, at(22.6), out, 1.3);
        s.medal([44, 52, 74], at(22.6) + point(out * 0.05, 0.), out, 1.05);
    }
    let p = Vec2::new(11.5, -1.1);
    if painted {
        s.taper(SLATE, [p.x, p.y, 11.6, 15.], top, 29., [6.4, 8.]);
        s.taper(SLATE, [p.x, p.y, 6.4, 8.], 29., 32.4, [2.4, 2.4]);
        s.block(WHITE, [p.x, p.y, 2., 2.], 32., 34.6);
        s.steep(SLATE, p, [1.7, 34.6, 38.4], 8);
        s.post(GOLD, p, &[(0.3, 38.), (0.1, 40.)], 6);
    } else {
        s.taper(TILES, [p.x, p.y, 11.6, 15.], top, 36., [0.3, 3.4]);
    }
}

/// The house of the watch, all timber, which hangs over the river on the bow of the boat.
fn riders(s: &mut Site, late: bool) {
    if !late {
        s.block(STONE, [21.6, 0., 9., 9.], ROAD, ROAD + 1.1);
        return;
    }
    let plan = [21.6, 0.2, 9.8, 11.];
    s.taper(
        TIMBER,
        [21.6, 0.2, 8.4, 9.2],
        ROAD - 1.6,
        ROAD + 0.2,
        [9.6, 10.8],
    );
    s.block([226, 196, 118], plan, ROAD, 14.4);
    let [x0, x1, z] = [16.9, 26.55, 5.72];
    for side in [-1., 1.] {
        let ends = [
            Vec2::new(x0, 0.2 + side * z * 0.965),
            Vec2::new(x1, 0.2 + side * z * 0.965),
        ];
        let out = Vec2::new(0., side);
        for y in [ROAD, ROAD + 4.2] {
            timbers(s, TIMBER, ends, out, [y, y + 4.2], 6);
        }
        panes(
            s,
            ends,
            out,
            &[[ROAD + 1.4, 1.7], [ROAD + 5.6, 1.7]],
            3,
            1.3,
        );
    }
    let ends = [Vec2::new(x1, -5.2), Vec2::new(x1, 5.6)];
    for y in [ROAD, ROAD + 4.2] {
        timbers(s, TIMBER, ends, Vec2::X, [y, y + 4.2], 6);
    }
    panes(
        s,
        ends,
        Vec2::X,
        &[[ROAD + 1.4, 1.7], [ROAD + 5.6, 1.7]],
        3,
        1.3,
    );
    s.taper(TILES, [21.6, 0.2, 10.8, 12.], 14.4, 20.6, [6., 0.4]);
}

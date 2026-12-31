//! The water towers at the Red Gate of Augsburg. Water wheels pumped the town's drinking water up into them
//! from 1416 to 1879, and it ran down into every house that paid. `+x` is east, `+z` south.
use super::*;

const BRICK: Colour = [176, 112, 88];
const RENDER: Colour = [232, 220, 190];
const TRIM: Colour = [246, 240, 224];
const BIG: Vec2 = Vec2::new(5., 6.);
const SMALL: Vec2 = Vec2::new(6.4, -3.6);
const BOX: Vec2 = Vec2::new(24., -49.);

pub(super) fn towers(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let late = phase == "now";
    wall(s);
    gate(s, matches!(phase, "three" | "now"));
    if phase == "wood" {
        wooden(s);
    } else {
        s.with_finish(Finish::Plaster, |s| {
            big(s, late);
            small(s, late);
            if phase != "two" {
                kasten(s, late);
            }
        });
    }
    if late {
        aqueduct(s);
    } else {
        channel(s);
    }
    wheels(s);
}

fn wall(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        let line = [
            Vec2::new(-22.6, -1.),
            Vec2::new(1.4, -1.),
            Vec2::new(8.6, -9.),
            Vec2::new(21., -46.),
        ];
        for w in line.windows(2) {
            s.strip(BRICK, [w[0], w[1]], [0., 7.], 1.8);
            s.strip(TILES, [w[0], w[1]], [7., 7.6], 2.6);
            if s.near() {
                let long = w[0].distance(w[1]);
                let way = (w[1] - w[0]) / long;
                for i in 0..(long / 3.) as usize {
                    let p = w[0] + way * (3. * i as f32 + 1.5) - way.perp() * -0.92;
                    s.square_pane(DARK, point(p, 5.), way.perp(), [0.4, 0.9]);
                }
            }
        }
    });
}

/// The Red Gate. Elias Holl gave it its round top in 1622.
fn gate(s: &mut Site, late: bool) {
    let c = if late { [196, 122, 98] } else { BRICK };
    s.with_finish(Finish::Plaster, |s| {
        s.block(c, [-28., -1., 10.4, 9.4], 0., 17.);
        s.block(TRIM, [-28., -1., 11., 10.], 10.4, 11.);
        s.block(TRIM, [-28., -1., 11., 10.], 16.6, 17.2);
        for side in [-1., 1.] {
            let out = Vec2::new(0., side);
            let at = |y: f32| Vec3::new(-28., y, -1. + side * 4.72);
            s.light(TRIM, at(0.), out, [5.2, 6.4], false);
            s.light(DARK, at(0.) + point(out * 0.06, 0.), out, [4., 5.6], false);
            for x in [-3., 3.] {
                s.light(PANE, at(12.) + Vec3::X * x, out, [1.4, 2.8], false);
            }
        }
        if late {
            let p = Vec2::new(-28., -1.);
            s.post(c, p, &[(4.6, 17.), (4.6, 21.6)], s.steps(20, 14, 8));
            s.post(TRIM, p, &[(4.9, 21.2), (4.9, 21.8)], s.steps(20, 14, 8));
            s.post(
                TILES,
                p,
                &[(5., 21.8), (3.4, 24.4), (0.2, 27.4)],
                s.steps(20, 14, 8),
            );
        } else {
            s.taper(TILES, [-28., -1., 11., 10.], 17., 25., [0.4, 3.]);
        }
    });
}

fn wooden(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        s.block(BRICK, [BIG.x, BIG.y, 8.6, 8.6], 0., 9.);
    });
    s.with_finish(Finish::Timber, |s| {
        s.block([142, 110, 78], [BIG.x, BIG.y, 7.4, 7.4], 9., 21.);
        for y in [9., 13., 17., 20.6] {
            s.block(OAK, [BIG.x, BIG.y, 7.8, 7.8], y, y + 0.4);
        }
        for (x, z) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
            s.block(OAK, [BIG.x + 3.7 * x, BIG.y + 3.7 * z, 0.5, 0.5], 9., 21.);
        }
        s.taper(TILES, [BIG.x, BIG.y, 8.6, 8.6], 21., 27., [0.2, 0.2]);
    });
}

/// Each floor of a tower with six or eight sides: `r` out, from `lo` to `hi`.
fn floors(s: &mut Site, p: Vec2, sides: usize, r: f32, [lo, hi]: [f32; 2], rows: usize) {
    s.post(RENDER, p, &[(r, lo), (r, hi)], sides);
    s.post(TRIM, p, &[(r + 0.35, hi - 0.4), (r + 0.35, hi)], sides);
    let flat = r * (PI / sides as f32).cos();
    let high = (hi - lo) / rows as f32;
    for i in 0..sides {
        let v = Vec2::from_angle(TAU * (i as f32 + 0.5) / sides as f32);
        for k in 0..rows {
            let y = lo + high * (k as f32 + 0.22);
            s.light(
                PANE,
                point(p + v * (flat + 0.04), y),
                v,
                [0.34 * r, 0.56 * high],
                false,
            );
        }
    }
}

/// A stone rail round a flat roof, and a small turret to climb out of.
fn rail(s: &mut Site, p: Vec2, sides: usize, r: f32, y: f32) {
    s.post(COPPER, p, &[(r - 0.2, y), (r - 0.4, y + 0.3)], sides);
    for i in 0..sides {
        let [a, b] = [i, i + 1].map(|i| p + Vec2::from_angle(TAU * i as f32 / sides as f32) * r);
        s.block(TRIM, [a.x, a.y, 0.4, 0.4], y, y + 1.5);
        s.strip(TRIM, [a, b], [y + 1., y + 1.24], 0.26);
        for k in 1..s.steps(5, 5, 0) {
            let q = a.lerp(b, k as f32 / 5.);
            s.block(TRIM, [q.x, q.y, 0.16, 0.16], y, y + 1.1);
        }
    }
    s.post(
        COPPER,
        p,
        &[(1.1, y), (1.1, y + 2.), (0.9, y + 2.8), (0.05, y + 3.6)],
        8,
    );
}

fn big(s: &mut Site, late: bool) {
    s.placed(BIG, 0.5, |s| {
        s.block(BRICK, [0., 0., 9., 9.], 0., 10.);
        s.block(RENDER, [0., 0., 8.4, 8.4], 10., 18.);
        s.block(TRIM, [0., 0., 9., 9.], 17.6, 18.1);
        for v in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
            for u in [-2., 2.] {
                let at = |r: f32, y: f32| point(v * r + v.perp() * u, y);
                s.light(DARK, at(4.52, 4.), v, [0.9, 2.], false);
                s.light(PANE, at(4.22, 12.4), v, [1.3, 3.], false);
            }
        }
        if late {
            floors(s, Vec2::ZERO, 8, 4.1, [18., 32.], 3);
            rail(s, Vec2::ZERO, 8, 4.2, 32.);
        } else {
            floors(s, Vec2::ZERO, 8, 4.1, [18., 24.], 1);
            s.steep(TILES, Vec2::ZERO, [4.8, 24., 31.], 8);
        }
    });
}

fn small(s: &mut Site, late: bool) {
    s.block(BRICK, [SMALL.x, SMALL.y, 6.8, 6.8], 0., 7.);
    s.block(RENDER, [SMALL.x, SMALL.y, 6.6, 6.6], 7., 16.);
    s.block(TRIM, [SMALL.x, SMALL.y, 7.2, 7.2], 15.6, 16.1);
    for y in [8.4, 12.2] {
        s.light(
            PANE,
            Vec3::new(SMALL.x + 3.34, y, SMALL.y),
            Vec2::X,
            [1.3, 2.4],
            false,
        );
        s.light(
            PANE,
            Vec3::new(SMALL.x - 3.34, y, SMALL.y),
            Vec2::NEG_X,
            [1.3, 2.4],
            false,
        );
    }
    if late {
        floors(s, SMALL, 6, 3.6, [16., 27.], 2);
        rail(s, SMALL, 6, 3.7, 27.);
    } else {
        s.taper(TILES, [SMALL.x, SMALL.y, 7.4, 7.4], 16., 23., [0.2, 0.2]);
    }
}

fn kasten(s: &mut Site, late: bool) {
    s.post(BRICK, BOX, &[(4.7, 0.), (4.5, 7.)], s.steps(16, 12, 8));
    floors(s, BOX, 6, 4.2, [7., 21.], 3);
    if late {
        rail(s, BOX, 6, 4.3, 21.);
    } else {
        s.steep(TILES, BOX, [4.8, 21., 27.], 6);
    }
}

/// The brook that drives the pumps, over the moat on a wooden trough at first and on arches from 1777.
fn aqueduct(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        for i in 0..6 {
            let z = 15. + 6.6 * i as f32;
            s.placed(Vec2::new(-3., z), 0.5 * PI, |s| {
                s.bay(BRICK, Vec2::ZERO, 0., [4.8, 3.1, 3.8], [1.8, 5.4], false);
                s.bay(BRICK, Vec2::ZERO, 3.8, [4.8, 6., 6.6], [1.8, 5.], false);
            });
        }
        for x in [-5.2, -0.8] {
            s.block(TRIM, [x, 31.5, 0.6, 39.8], 6.5, 7.7);
        }
    });
    s.block(WATER, [-3., 31.5, 4., 39.8], 6.4, 7.);
}

fn channel(s: &mut Site) {
    s.with_finish(Finish::Timber, |s| {
        for i in 0..9 {
            let z = 13. + 4.6 * i as f32;
            for x in [-4.6, -1.4] {
                s.block(OAK, [x, z, 0.4, 0.4], 0., 6.4);
            }
            s.block(OAK, [-3., z, 4.2, 0.3], 5.8, 6.2);
        }
        for x in [-4.8, -1.2] {
            s.block(OAK, [x, 31.5, 0.3, 39.8], 6., 7.3);
        }
    });
    s.block(WATER, [-3., 31.5, 3.4, 39.8], 6.1, 6.7);
}

/// The wheels under the towers, in a low house of the well master's.
fn wheels(s: &mut Site) {
    s.with_finish(Finish::Plaster, |s| {
        s.block(RENDER, [-6., -8., 11., 9.], 0., 6.6);
        s.ridged(TILES, [-6., -8., 11.6, 10.], 6.6, 5.);
        s.gable(RENDER, [-6., -8., 11., 9.], 6.6, 4.6);
        panes(
            s,
            [Vec2::new(-11., -12.52), Vec2::new(-1., -12.52)],
            Vec2::NEG_Y,
            &[[1.6, 1.6], [4.4, 1.4]],
            4,
            1.,
        );
    });
    let c = Vec3::new(-3., 4.6, 8.4);
    let n = s.steps(16, 12, 8);
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|i| {
            let v = Vec2::from_angle(TAU * i as f32 / n as f32) * 3.2;
            c + Vec3::new(0., v.y, v.x)
        });
        for x in [-0.8, 0.8] {
            s.beam(OAK, a + Vec3::X * x, b + Vec3::X * x, 0.12);
        }
        s.beam(OAK, a - Vec3::X * 0.8, a + Vec3::X * 0.8, 0.14);
        if i % 2 == 0 {
            s.beam(OAK, c, a, 0.09);
        }
    }
    s.beam(OAK, c - Vec3::X * 2., c + Vec3::X * 2., 0.2);
    for x in [-1.8, 1.8] {
        s.block(OAK, [c.x + x, c.z, 0.5, 0.8], 0., c.y + 0.3);
    }
}

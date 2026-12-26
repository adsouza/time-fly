//! Ravenna: the eight-sided church of San Vitale, the long basilica of Sant'Apollinare in Classe
//! with its round tower, and the tomb of King Theodoric under one great stone.
use super::*;

const MOSAIC: Colour = [196, 164, 82];
const GREEN: Colour = [96, 132, 96];
/// San Vitale's outer walls and the taller ones round the middle, from the centre to a corner.
const OUTER: f32 = 18.4;
const INNER: f32 = 8.6;
const WALK: f32 = 11.4;
const DRUM: f32 = 23.6;

fn corners(r: f32) -> Vec<Vec2> {
    (0..8).map(|i| radial(2 * i + 1, 16) * r).collect()
}

/// `+x` runs east by south, toward the altar.
pub(super) fn vitale(s: &mut Site) {
    s.with_finish(Finish::Brick, |s| {
        s.polygon(PATCH, &corners(OUTER - 0.4), 0., FLOOR);
        let line = corners(OUTER);
        for i in 0..8 {
            let (a, b) = (line[i], line[(i + 1) % 8]);
            let mid = (a + b) * 0.5;
            let out = mid.normalize();
            // The way in from the porch on the west, and the opening to the altar on the east.
            if out.x < -0.9 || out.x > 0.9 {
                let way = if out.x > 0. {
                    [0., 7.6, 10.]
                } else {
                    [0., 3., 4.6]
                };
                let wide = a.distance(b);
                s.gateway(BRICK, mid, [0., WALK], [wide, 0.9], &[way]);
            } else {
                segment(&mut s.m, BRICK, a, b, 0., WALK, 0.9);
                for (u, y) in [(-3.2, 2.4), (3.2, 2.4), (-3.2, 7.2), (3.2, 7.2)] {
                    let at = point(mid + out * 0.45 + out.perp() * u, y);
                    let line = arch(1.7, 3.2, false, s.steps(5, 3, 1));
                    s.relief(DARK, at, out, &line, 0.05);
                }
            }
            // Buttresses at the corners.
            s.placed(a * 1.02, a.to_angle(), |s| {
                s.block(BRICK, [0., 0., 1.4, 1.2], 0., WALK - 0.8)
            });
        }
        core(s);
        altar(s);
        porch(s);
    });
}

/// Eight piers, two storeys of columns bowed out between them, and the dome over the middle.
fn core(s: &mut Site) {
    let piers = corners(INNER);
    for i in 0..8 {
        let (a, b) = (piers[i], piers[(i + 1) % 8]);
        s.placed(a, a.to_angle(), |s| {
            s.block(MARBLE, [0.5, 0., 2.6, 1.5], FLOOR, 14.4)
        });
        let mid = (a + b) * 0.5;
        let out = mid.normalize();
        // The wall over the arches, up to the drum's roof.
        segment(&mut s.m, BRICK, a * 1.1, b * 1.1, 14., DRUM, 0.8);
        let up = arch(2., 3.6, false, s.steps(5, 3, 1));
        s.relief(DARK, point(mid * 1.1 + out * 0.4, 17.4), out, &up, 0.05);
        s.relief(MOSAIC, point(mid * 1.1 - out * 0.4, 17.4), -out, &up, 0.04);
        if out.x > 0.9 {
            continue;
        }
        for (lo, h) in [(FLOOR, 4.6), (7.2, 3.8)] {
            for k in [-1., 1.] {
                let p = mid + out * 2.4 + out.perp() * 1.15 * k;
                s.smooth_column([188, 194, 192], p, lo, [0.3, h]);
            }
            // The gallery's edge bends out with them.
            let n = s.steps(6, 4, 2);
            let turn = out.to_angle();
            let ends = [turn - 0.42 * PI, turn + 0.42 * PI];
            s.bow(
                MARBLE,
                mid - out * 0.3,
                [2.9, 0.6],
                ends,
                n,
                [lo + h, lo + h + 1.4],
            );
        }
    }
    // The gallery's floor over the walk round.
    for i in 0..8 {
        let (a, b) = (radial(2 * i + 1, 16), radial(2 * i + 3, 16));
        if (a + b).x > 1.7 {
            continue;
        }
        let wedge = [
            a * (INNER + 2.6),
            a * (OUTER - 0.4),
            b * (OUTER - 0.4),
            b * (INNER + 2.6),
        ];
        s.polygon(PATCH, &wedge, 6.6, 7.1);
    }
    // The dome, light clay pots under a tiled roof.
    s.with_finish(Finish::Plaster, |s| {
        let rows = s.steps(6, 4, 2);
        let cols = s.steps(24, 16, 8);
        s.shell(PLASTER, rows, cols, |u, v| {
            let (sin, cos) = (0.5 * PI * u).sin_cos();
            point(Vec2::from_angle(TAU * v) * 8.3 * cos, 20. + 7.4 * sin)
        });
    });
    s.with_finish(Finish::RoofTile, |s| {
        let ring = corners(INNER * 1.1 + 1.);
        let n = s.m.colliders.len();
        s.shell(CLAY_TILE, 1, 8, |u, v| {
            let p = ring[(v * 8.).round() as usize % 8];
            point(p.lerp(Vec2::ZERO, u), DRUM + 0.05 + 5.1 * u)
        });
        s.m.colliders.truncate(n);
        for (r, y) in [(7., 24.6), (4., 26.4), (1.2, 28.)] {
            s.m.collide(Vec3::new(0., y, 0.), Vec3::new(2. * r, 1.4, 2. * r));
        }
        // And the lower roof round it.
        let (out, inner) = (corners(OUTER + 0.6), corners(INNER * 1.1 + 0.4));
        s.shell(CLAY_TILE, 1, 8, |u, v| {
            let i = (v * 8.).round() as usize % 8;
            point(out[i].lerp(inner[i], u), WALK + 0.05 + 3.4 * u)
        });
    });
}

/// The altar's bay under its cross vault, gold and green with mosaics, and the three-sided end.
fn altar(s: &mut Site) {
    let from = INNER * 0.96;
    let to = 19.6;
    let (x, l) = (0.5 * (from + to), to - from);
    for side in [-1., 1.] {
        s.block(BRICK, [x, side * 4.4, l, 0.9], 0., 15.);
        let line = arch(5., 4., false, s.steps(6, 4, 2));
        for (y, c) in [(1.6, MARBLE), (7.4, MOSAIC)] {
            s.relief(
                c,
                Vec3::new(x, y, side * 3.95),
                Vec2::Y * -side,
                &line,
                0.05,
            );
        }
        for (i, c) in [GREEN, MOSAIC, GREEN].into_iter().enumerate() {
            let at = [x + 3. * (i as f32 - 1.), side * 3.9, 2.4, 0.1];
            s.block(c, at, 12., 14.4);
        }
        // Round rooms on either side.
        s.placed(Vec2::new(to - 2., side * 8.4), 0., |s| {
            s.turn(BRICK, [0., 0.], &[(3.4, 0.), (3.4, 9.)]);
            s.with_finish(Finish::RoofTile, |s| {
                s.turn(CLAY_TILE, [0., 0.], &[(3.7, 9.), (0., 10.8)]);
            });
        });
    }
    s.block(PATCH, [x + 2., 0., l + 4., 8.6], 0., FLOOR + 0.02);
    s.block(BRICK, [x, 0., l, 9.6], 15., 15.8);
    s.with_finish(Finish::RoofTile, |s| {
        s.gable(CLAY_TILE, [x, 0., l + 0.6, 10.8], 15.8, 3.);
    });
    // The end, with Christ in gold in its half dome and Justinian on the wall.
    let ring = [
        Vec2::new(to - 0.4, -4.4),
        Vec2::new(to + 3.2, -2.4),
        Vec2::new(to + 3.2, 2.4),
        Vec2::new(to - 0.4, 4.4),
    ];
    for w in ring.windows(2) {
        let (a, b) = (w[0], w[1]);
        segment(&mut s.m, BRICK, a, b, 0., 11.6, 0.8);
        let mid = (a + b) * 0.5;
        let out = (b - a).perp().normalize() * -1.;
        let line = arch(1.8, 3.4, false, s.steps(5, 3, 1));
        s.relief(DARK, point(mid + out * 0.4, 5.6), out, &line, 0.05);
        s.relief(
            MOSAIC,
            point(mid - out * 0.4, 5.6),
            -out,
            &arch(3.2, 5.4, false, 4),
            0.05,
        );
    }
    s.with_finish(Finish::RoofTile, |s| {
        let lid = ring.map(|p| (p - Vec2::new(to, 0.)) * 1.12 + Vec2::new(to, 0.));
        s.polygon(CLAY_TILE, &lid, 11.6, 12.1);
    });
    s.block(MARBLE, [to - 5., 0., 1., 2.2], FLOOR, FLOOR + 1.);
}

/// The porch, set askew to the church, between its two round stair towers.
fn porch(s: &mut Site) {
    let x = -OUTER - 2.6;
    s.block(PATCH, [x, 0., 6.4, 27.], 0., FLOOR - 0.01);
    for z in [-9.6, -4.8, 0., 4.8, 9.6] {
        for u in [-2.3, 2.3] {
            s.block(BRICK, [x - 3., z + u, 0.8, 0.8], 0., 5.6);
        }
    }
    s.block(BRICK, [x - 3., 0., 0.8, 26.], 5.2, 6.6);
    for side in [-1., 1.] {
        s.apse(BRICK, Vec2::new(x, side * 13.), 0.3, 0.7);
        s.block(BRICK, [x, side * 13.2, 6.6, 0.8], 0., 6.6);
    }
    s.with_finish(Finish::RoofTile, |s| {
        s.block(CLAY_TILE, [x, 0., 7.4, 27.4], 6.6, 7.);
    });
    let bells = s.phase == Some("bells");
    for side in [-1., 1.] {
        let p = [-OUTER - 0.4, side * 9.4];
        // The one on the south was raised into a bell tower.
        let top = if bells && side > 0. { 30. } else { 15. };
        s.turn(BRICK, p, &[(3.1, 0.), (3.1, 15.)]);
        if top > 15. {
            s.block(BRICK, [p[0], p[1], 5., 5.], 15., top);
            s.twin_lights(p.into(), 5., top - 6., [1.1, 3.4]);
        }
        s.with_finish(Finish::RoofTile, |s| {
            s.roundel(CLAY_TILE, p, &[(3.8, top), (0., top + 2.2)]);
        });
    }
}

/// `+x` runs east by north, toward the altar, and `+z` south.
pub(super) fn classe(s: &mut Site) {
    let church = Church {
        at: [2., 0., 55.6, 30.3],
        nave: 14.6,
        columns: 12,
        column: [0.42, 6.],
        eaves: [9., 17.],
        door: [3., 5.],
        apse: 7.4,
        walls: BRICK,
    };
    s.with_finish(Finish::Brick, |s| {
        church.lay(s);
        // The gold field and green meadow over the altar.
        let x = 2. + 27.4;
        for side in [-1., 1.] {
            s.block(MOSAIC, [x - 0.6, side * 7.4, 0.1, 1.], 9., 15.);
        }
        let meadow: Vec<_> = (0..=10)
            .map(|i| Vec2::from_angle(PI * i as f32 / 10.) * 5.6)
            .collect();
        let way = Vec2::NEG_X;
        s.relief(GREEN, Vec3::new(x + 6.2, 2.6, 0.), way, &meadow, 0.05);
        s.relief(
            MOSAIC,
            Vec3::new(x + 6.1, 5.4, 0.),
            way,
            &arch(8., 3.2, false, 6),
            0.05,
        );
        // The porch across the front, with a taller block at its north end.
        let px = 2. - 27.8 - 3.4;
        s.room(
            BRICK,
            [px, 0., 7.4, 31.],
            0.8,
            [0., 7.],
            [[4., 5.], NONE, NONE, NONE],
        );
        s.block(BRICK, [px, -13.4, 7., 5.], 7., 11.);
        s.with_finish(Finish::RoofTile, |s| {
            s.block(CLAY_TILE, [px, 0., 8., 31.6], 7., 7.4);
            s.block(CLAY_TILE, [px, -13.4, 7.6, 5.6], 11., 11.4);
        });
        if s.phase == Some("tower") {
            tower(s);
        }
    });
}

/// The round bell tower, 37.5 m high and 9.6 m across, its windows wider at every floor.
fn tower(s: &mut Site) {
    let p = Vec2::new(12.9, -23.9);
    s.turn(BRICK, p.into(), &[(4.8, 0.), (4.7, 36.6)]);
    s.with_finish(Finish::RoofTile, |s| {
        s.turn(CLAY_TILE, p.into(), &[(5., 36.6), (0., 37.5)]);
    });
    for floor in 0..7 {
        let y = 6. + 4.3 * floor as f32;
        let lights = 1 + floor / 3;
        for k in 0..4 {
            for j in 0..lights {
                let turn = 0.24 * (j as f32 - 0.5 * (lights - 1) as f32);
                let out = Vec2::from_angle(0.5 * PI * k as f32 + turn);
                let line = arch(0.9, 2.2, false, s.steps(4, 2, 1));
                s.relief(DARK, point(p + out * 4.72, y), out, &line, 0.08);
            }
        }
    }
}

/// The tomb's stone, of Istria, and how much silt had gathered round it.
const ISTRIA: Colour = [214, 206, 186];

/// `+x` runs west, the way its doors look.
pub(super) fn theodoric(s: &mut Site) {
    let silted = s.phase == Some("silt");
    let ten = |r: f32| -> Vec<Vec2> { (0..10).map(|i| radial(2 * i + 1, 20) * r).collect() };
    s.with_finish(Finish::Stone, |s| {
        s.polygon(PATCH, &ten(7.4), 0., FLOOR);
        let line = ten(7.2);
        for i in 0..10 {
            let (a, b) = (line[i], line[(i + 1) % 10]);
            let mid = (a + b) * 0.5;
            let turn = mid.to_angle();
            let wide = a.distance(b);
            // A deep arch in each side; the one on the west is the door.
            s.placed(mid * 0.93, turn, |s| {
                s.gateway(
                    ISTRIA,
                    Vec2::ZERO,
                    [0., 5.6],
                    [wide, 1.7],
                    &[[0., 2.4, 4.4]],
                );
            });
            if i != 9 {
                s.placed(mid * 0.8, turn, |s| {
                    s.block(ISTRIA, [0., 0., 0.5, wide], 0., 5.6)
                });
            }
        }
        s.polygon(ISTRIA, &ten(7.3), 5.6, 6.1);
        // The upper room, set back behind a walk, whose arcade is lost.
        let top = 11.2;
        let up = ten(5.3);
        for i in 0..10 {
            let (a, b) = (up[i], up[(i + 1) % 10]);
            let mid = (a + b) * 0.5;
            if i == 9 {
                s.gateway(
                    ISTRIA,
                    mid,
                    [6.1, top],
                    [a.distance(b), 0.9],
                    &[[0., 1.3, 2.6]],
                );
            } else {
                segment(&mut s.m, ISTRIA, a, b, 6.1, top, 0.9);
                let out = mid.normalize();
                let line = arch(1.9, 2.6, false, s.steps(4, 2, 1));
                s.relief(WORN, point(mid + out * 0.45, 6.6), out, &line, 0.04);
            }
        }
        if s.phase == Some("tomb") {
            for i in 0..20 {
                s.smooth_column(MARBLE, radial(i, 20) * 6.6, 6.1, [0.13, 2.2]);
            }
            s.ring(ISTRIA, Vec2::ZERO, [6.3, 6.9], 8.3, 8.8);
        }
        s.ring(ISTRIA, Vec2::ZERO, [4.6, 5.45], top, 12.4);
        lid(s, 12.4);
        // The king's bath-shaped coffin of purple stone.
        s.taper([112, 60, 64], [0., 0., 3., 1.5], 6.1, 7.2, [3.3, 1.8]);
        if silted {
            s.taper(GRASS, [0., 0., 24., 24.], 0., 2.4, [19., 19.]);
        } else if s.phase == Some("now") {
            // Stairs of iron climb to the upper door.
            let n = s.steps(20, 10, 5);
            for side in [-1., 1.] {
                let on = |t: f32, x: f32| Vec3::new(x, 6. * t, side * (6.8 - 5.8 * t));
                for i in 0..n {
                    let p = on((i as f32 + 1.) / n as f32, 8.6);
                    s.block(STEEL, [p.x, p.z, 1.1, 5.6 / n as f32], p.y - 0.12, p.y);
                }
                for x in [8., 9.2] {
                    s.beam(STEEL, on(0.05, x), on(1., x), 0.16);
                }
            }
            s.block(STEEL, [7.6, 0., 2.6, 2.], 5.8, 6.1);
        }
    });
}

/// The roof, one stone about 10 m across and 230 tonnes, with twelve handles round its edge.
fn lid(s: &mut Site, lo: f32) {
    let r = 5.4;
    let line = [
        (r, lo),
        (r, lo + 0.9),
        (0.86 * r, lo + 1.5),
        (0.5 * r, lo + 2.3),
        (0., lo + 2.6),
    ];
    s.turn(ISTRIA, [0., 0.], &line);
    for i in 0..12 {
        let out = radial(i, 12);
        s.placed(out * (0.88 * r), out.to_angle(), |s| {
            s.block(ISTRIA, [0., 0., 0.8, 0.6], lo + 0.9, lo + 2.2);
        });
    }
}

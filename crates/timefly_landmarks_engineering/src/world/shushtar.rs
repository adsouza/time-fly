//! Shushtar's waterworks: the weir-bridge that Roman prisoners built across the Karun,
//! and the mills in the gorge of the Gargar.
use super::anatolia::ROOF;
use super::falls::{Fall, WHITE_WATER};
use super::*;

const SANDSTONE: Colour = [186, 158, 116];
const ROCK: Colour = [174, 146, 108];

const BAYS: usize = 44;
const STEP: f32 = 11.1;

/// How far the weir wanders off its line: the builders followed the firmest rock.
fn wander(x: f32) -> f32 {
    7. * (x * 0.017).sin() + 2.6 * (x * 0.049 + 1.).sin()
}

/// The weir-bridge: a wall across the river with a road on pointed arches along its top.
pub(super) fn weir(s: &mut Site) {
    let whole = s.phase == Some("bridge");
    s.with_finish(Finish::Stone, |s| {
        for i in 0..BAYS {
            let x = (i as f32 - 0.5 * (BAYS - 1) as f32) * STEP;
            let (a, b) = (
                Vec2::new(x - 0.5 * STEP, wander(x - 0.5 * STEP)),
                Vec2::new(x + 0.5 * STEP, wander(x + 0.5 * STEP)),
            );
            let mid = 0.5 * (a + b);
            let yaw = (b - a).to_angle();
            // The river took the middle in 1885; a few arches are left by either bank.
            let left = whole || !(6..35).contains(&i) || i == 9;
            let stump = !left && spread(i * 3) < 0.55;
            s.placed(mid, yaw, |s| {
                let floor = if left || stump { 2.4 } else { 0.9 };
                if left || stump || i % 2 == 0 {
                    s.block(RUBBLE, [0., 0., STEP + 0.3, 9.6], -3., floor);
                }
                if left {
                    s.bay(
                        SANDSTONE,
                        Vec2::ZERO,
                        2.4,
                        [7.4, 8., 10.2],
                        [STEP - 7.3, 6.4],
                        true,
                    );
                    for z in [-2.9, 2.9] {
                        s.block(SANDSTONE, [0., z, STEP, 0.5], 10.2, 11.);
                    }
                }
                if left || stump {
                    // Cutwaters upstream, and small flood arches over the piers.
                    for side in [-1., 1.] {
                        let x = side * 0.5 * STEP;
                        let h = if left { 6.4 } else { 3. + 3. * spread(i) };
                        s.taper(RUBBLE, [x, -4.6, 3., 2.6], 2., h, [1.2, 1.6]);
                        if !left {
                            let h = 4. + 3.5 * spread(i + 60);
                            s.taper(SANDSTONE, [x, 0., 3.6, 6.4], 2., h, [2.4, 4.6]);
                        }
                    }
                }
            });
        }
    });
}

/// The gorge floor lies 10 m under the town: the ground is cut that deep.
const TOWN: f32 = 10.;

/// Water let through tunnels in the rock falls past the mills into the gorge.
pub(super) fn mills(s: &mut Site) {
    let busy = s.phase == Some("busy");
    s.block(EARTH, [0., 0., 172., 118.], 0., 0.6);
    // The pool between the ledges, with rocks in it.
    let pool = [
        [-71., -16.],
        [-50., -20.],
        [-24., -15.],
        [4., -21.],
        [30., -17.],
        [61., -26.],
        [61., 27.],
        [38., 20.],
        [12., 24.],
        [-18., 17.],
        [-44., 21.],
        [-71., 14.],
    ];
    s.polygon(WATER, &pool.map(Vec2::from), 0.3, 0.72);
    for i in 0..s.steps(11, 11, 6) {
        let p = Vec2::new(-60. + 11. * i as f32, 26. * (spread(i + 17) - 0.5));
        let k = 1.6 + 3. * spread(i + 71);
        s.taper(
            ROCK,
            [p.x, p.y, 1.5 * k, k],
            0.3,
            1.1 + 0.4 * k,
            [0.8 * k, 0.5 * k],
        );
    }
    s.with_finish(Finish::Stone, |s| {
        cliffs(s);
        dam(s);
    });
    // Mill houses on ledges under the cliffs, each over its own shaft.
    s.with_finish(Finish::Brick, |s| {
        for i in 0..16 {
            let (side, x) = if i < 10 {
                (-1., -62. + 12.4 * i as f32)
            } else {
                (1., -52. + 20. * (i - 10) as f32)
            };
            let z = side * (31.5 - 5. * spread(i));
            let [l, w] = [6. + 2. * spread(i + 20), 5.4 + 2.6 * spread(i + 40)];
            let lo = 0.3;
            let floor = 1.6 + 2.2 * spread(i + 60);
            s.block(RUBBLE, [x, z, l + 1.6, w + 2.4], lo, floor);
            let roof = busy || spread(i + 7) > 0.35;
            if roof {
                s.block(SANDSTONE, [x, z, l, w], floor, floor + 3.4);
                s.block(ROOF, [x, z, l + 0.5, w + 0.5], floor + 3.4, floor + 3.9);
                if i % 3 == 0 {
                    s.cupola(SANDSTONE, Vec2::new(x, z), floor + 3.9, 1.9, 1.5);
                }
                let line = arch(1.5, 2.3, true, 4);
                let front = point(Vec2::new(x, z - side * 0.5 * w), floor);
                s.relief(DARK, front, Vec2::Y * -side, &line, 0.1);
            } else {
                for u in [-1., 1.] {
                    s.broken(SANDSTONE, [x + u * 0.45 * l, z, 0.7, w], floor, 1.8);
                    s.broken(SANDSTONE, [x, z + u * 0.45 * w, l, 0.7], floor, 1.8);
                }
            }
            // A stair down to the water.
            let z = z - side * (0.5 * w + 2.4);
            s.climb(
                RUBBLE,
                Vec3::new(x - 3.4, 0.6, z),
                Vec3::new(x + 2.4, floor, z),
                1.4,
                0.3,
            );
        }
    });
    // The falls: from the tunnels' mouths, and out from under the mills.
    for i in 0..15 {
        let (side, x) = if i < 10 {
            (-1., -55.8 + 12.4 * i as f32)
        } else {
            (1., -42. + 20. * (i - 10) as f32)
        };
        let z = side * 38.4;
        let from = 5. + 4. * spread(i + 80);
        let wide = 1.4 + 1.5 * spread(i + 33);
        s.block(ROCK, [x, z + side * 0.6, wide + 1.6, 3.4], 0., from);
        s.block(DARK, [x, z + side * 1.5, wide + 0.8, 0.5], from, from + 1.4);
        s.waterfall(Fall {
            lip: Vec3::new(x, from + 0.15, z - side * 1.),
            out: Vec2::new(0., -side),
            wide,
            drop: from - 0.65,
            throw: 2.4,
        });
        s.with_finish(Finish::Falls, |s| {
            s.block(
                WHITE_WATER,
                [x, z + side * 0.2, wide, 2.6],
                from,
                from + 0.15,
            );
        });
        s.block(WATER, [x, z - side * 14., wide + 0.4, 16.], 0.3, 0.78);
    }
}

/// Rock on three sides and the town's edge on it; the stream leaves on the south.
fn cliffs(s: &mut Site) {
    let n = s.steps(16, 9, 5);
    for side in [-1., 1.] {
        for i in 0..n {
            let x = 172. * ((i as f32 + 0.5) / n as f32 - 0.5);
            let k = 172. / n as f32;
            let z = side * (49.6 - 1.2 * spread(i + 3));
            s.block(ROCK, [x, z, k, 118. - 2. * z.abs() + 0.6], 0., TOWN + 0.2);
            // Harder beds stand out along the face.
            for (j, y) in [2.6, 5.4, 8.2].into_iter().enumerate() {
                let out = 0.8 + 1.5 * spread(i * 3 + j);
                let face = z - side * (0.5 * (118. - 2. * z.abs()) + 0.5 * out);
                s.block(SANDSTONE, [x, face, k, out], y - 1.2, y);
            }
        }
    }
    s.block(ROCK, [-79., 0., 14., 100.], 0., TOWN + 0.2);
    let line = arch(12., 7., false, s.steps(8, 5, 3));
    s.relief(DARK, Vec3::new(-72., 0.6, 6.), Vec2::X, &line, 0.2);
    // Low houses look down into the gorge.
    for i in 0..s.steps(16, 16, 8) {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let x = -74. + 10. * i as f32;
        if x > 62. {
            continue;
        }
        let h = 3.2 + 2.6 * spread(i + 11);
        s.block(SANDSTONE, [x, side * 54.6, 7.6, 6.4], TOWN, TOWN + h);
        s.block(ROOF, [x, side * 54.6, 7.8, 6.6], TOWN + h, TOWN + h + 0.3);
    }
}

/// The dam of the Gargar, a bridge along its crest.
fn dam(s: &mut Site) {
    s.block(SANDSTONE, [75., 0., 22., 118.], 0., TOWN + 0.4);
    for z in [-9., 9.] {
        s.taper(SANDSTONE, [62.6, 3. * z, 4., 5.], 0., 8.4, [2., 4.]);
    }
    for x in [65., 85.] {
        s.block(SANDSTONE, [x, 0., 0.7, 100.], TOWN + 0.4, TOWN + 1.4);
    }
    for z in [-14., 0., 14.] {
        let at = Vec3::new(64., 0.7, z);
        s.relief(DARK, at, Vec2::NEG_X, &arch(3., 4.4, false, 5), 0.15);
        s.waterfall(Fall {
            lip: Vec3::new(63.4, 3., z),
            out: Vec2::NEG_X,
            wide: 2.4,
            drop: 2.5,
            throw: 1.6,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blocked(m: &Model, p: Vec3) -> bool {
        m.colliders.iter().any(|c| {
            let d = p - c.centre;
            let flat = Vec2::from_angle(c.yaw).rotate(d.xz());
            flat.x.abs() <= c.half.x && d.y.abs() <= c.half.y && flat.y.abs() <= c.half.z
        })
    }

    #[test]
    fn the_weir_loses_its_middle_and_keeps_its_ends() {
        let [whole, broken] = ["bridge", "broken"].map(|p| {
            crate::world::build("shushtar-band-e-kaisar", Some(p), None, Lod::Full).unwrap()
        });
        let road = |m: &Model, bay: f32| {
            let x = (bay - 21.5) * 11.1;
            let z = 7. * (x * 0.017).sin() + 2.6 * (x * 0.049 + 1.).sin();
            blocked(m, Vec3::new(x, 9.5, z))
        };
        for bay in [1., 20., 40.] {
            assert!(road(&whole, bay), "bay {bay}");
        }
        assert!(road(&broken, 1.) && road(&broken, 40.) && !road(&broken, 20.));
        assert!(!blocked(&whole, Vec3::new(-238.65, 5., -8.)));
    }
}

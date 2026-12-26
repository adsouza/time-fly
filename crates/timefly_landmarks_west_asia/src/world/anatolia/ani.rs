//! The cathedral of Ani, finished in 1001 in a city on the Silk Road, now a shell on the plain.
use super::*;

const TUFF: Colour = [206, 146, 100];
const RED_TUFF: Colour = [172, 96, 70];
const DUSK_TUFF: Colour = [128, 84, 70];

const HALF: Vec2 = Vec2::new(17.15, 10.95);
const T: f32 = 1.4;
/// The eaves of the aisles, the eaves and ridge of the cross, the dome's base and the tip.
const AISLE: f32 = 13.6;
const EAVES: f32 = 17.6;
const RIDGE: f32 = 21.6;
const DRUM: [f32; 2] = [24., 30.6];
const TIP: f32 = 38.;
const ARM: f32 = 5.2;

pub(super) fn cathedral(s: &mut Site) {
    let dome = s.phase == Some("dome");
    let gap = s.phase == Some("corner");
    s.with_finish(Finish::Stone, |s| {
        for i in 0..3 {
            let out = 0.7 * (2 - i) as f32;
            let hi = 0.62 + 0.3 * i as f32;
            let lo = if i == 0 { 0. } else { hi - 0.3 };
            s.block(
                TUFF,
                [0., 0., 2. * (HALF.x + out), 2. * (HALF.y + out)],
                lo,
                hi,
            );
        }
        shell(s, gap);
        roofs(s, dome, gap);
        // Four tall clustered piers under the dome.
        for x in [-1., 1.] {
            for z in [-1., 1.] {
                s.block(DUSK_TUFF, [x * ARM, z * ARM, 1.7, 1.7], 1.2, EAVES);
                s.block(DUSK_TUFF, [x * ARM, z * ARM, 2.2, 1.], 1.2, EAVES - 0.4);
            }
        }
    });
    if dome {
        let [lo, hi] = DRUM;
        s.with_finish(Finish::Stone, |s| {
            s.block(TUFF, [0., 0., 2.2 * ARM, 2.2 * ARM], RIDGE - 4., lo - 1.);
            s.turn(
                TUFF,
                [0., 0.],
                &[(5.6, lo - 1.), (5.6, hi), (6., hi), (6., hi + 0.4)],
            );
            s.turn(RED_TUFF, [0., 0.], &[(6., hi + 0.4), (0., TIP)]);
        });
        for i in 0..12 {
            let way = radial(i, 12);
            let at = point(way * 5.5, lo);
            s.relief(RED_TUFF, at, way, &arch(1.9, 5.8, false, 5), 0.26);
            s.relief(TUFF, at, way, &arch(1.4, 5.3, false, 5), 0.3);
            if i % 3 == 0 {
                s.relief(DARK, at + Vec3::Y, way, &arch(0.55, 3.4, false, 4), 0.34);
            }
        }
    }
    arcades(s, gap);
}

/// The four walls, hollow inside, with a door on the west, the north and the south.
fn shell(s: &mut Site, gap: bool) {
    let (lo, h) = (1.2, HALF - 0.5 * T);
    // Each wall in three lengths, the middle one rising to the cross's gable.
    for z in [-1., 1.] {
        let side = 0.5 * (HALF.x - ARM);
        for x in [-1., 1.] {
            // The north-western corner fell in 1988.
            if gap && z < 0. && x < 0. {
                s.broken(RUBBLE, [-(ARM + side), -h.y, 2. * side, T], lo, 3.);
                continue;
            }
            s.block(TUFF, [x * (ARM + side), z * h.y, 2. * side, T], lo, AISLE);
        }
        for x in [-1., 1.] {
            s.block(TUFF, [x * 3.2, z * h.y, 4., T], lo, EAVES);
        }
        s.block(TUFF, [0., z * h.y, 2.4, T], 5.4, EAVES);
        let gable = [
            Vec2::new(-ARM - 0.2, 0.),
            Vec2::new(ARM + 0.2, 0.),
            Vec2::new(0., RIDGE - EAVES),
        ];
        s.relief(
            TUFF,
            Vec3::new(0., EAVES, z * (HALF.y - T)),
            Vec2::Y * z,
            &gable,
            T,
        );
    }
    for x in [-1., 1.] {
        let side = 0.5 * (HALF.y - ARM);
        for z in [-1., 1.] {
            if gap && z < 0. && x < 0. {
                s.broken(RUBBLE, [-h.x, -(ARM + side), T, 2. * side], lo, 2.7);
                continue;
            }
            s.block(TUFF, [x * h.x, z * (ARM + side), T, 2. * side], lo, AISLE);
        }
        for z in [-1., 1.] {
            s.block(TUFF, [x * h.x, z * 3.3, T, 3.8], lo, EAVES);
        }
        let door = if x < 0. { 6. } else { lo };
        s.block(TUFF, [x * h.x, 0., T, 2.8], door, EAVES);
        let gable = [
            Vec2::new(-ARM - 0.2, 0.),
            Vec2::new(ARM + 0.2, 0.),
            Vec2::new(0., RIDGE - EAVES),
        ];
        s.relief(
            TUFF,
            Vec3::new(x * (HALF.x - T), EAVES, 0.),
            Vec2::X * x,
            &gable,
            T,
        );
    }
    // The apse, hidden behind the flat east wall.
    let n = s.steps(10, 8, 5);
    for i in 0..n {
        let at = |i: usize| {
            let a = PI * (i as f32 / n as f32 - 0.5);
            Vec2::new(10.6, 0.) + Vec2::from_angle(a) * 4.7
        };
        segment(&mut s.m, DUSK_TUFF, at(i), at(i + 1), lo, EAVES - 1., 0.7);
    }
}

fn roofs(s: &mut Site, dome: bool, gap: bool) {
    // The arms of the cross, stopping short of the crossing.
    for side in [-1., 1.] {
        let long = HALF.x - ARM;
        let mid = side * (ARM + 0.5 * long);
        s.gable(
            RED_TUFF,
            [mid, 0., long + 0.6, 2. * ARM + 1.2],
            EAVES,
            RIDGE - EAVES + 0.35,
        );
        let long = HALF.y - ARM;
        let mid = side * (ARM + 0.5 * long);
        s.taper(
            RED_TUFF,
            [0., mid, 2. * ARM + 1.2, long + 0.6],
            EAVES,
            RIDGE + 0.36,
            [0.05, long + 0.6],
        );
        // Walls over the aisles hold the arms up.
        for z in [-1., 1.] {
            let long = HALF.x - ARM - T;
            let x = side * (ARM + 0.5 * long);
            if !(gap && side < 0. && z < 0.) {
                s.block(TUFF, [x, z * ARM, long, 0.9], AISLE - 4., EAVES);
            }
        }
    }
    if !dome {
        // Where the drum broke off.
        for x in [-1., 1.] {
            s.broken(TUFF, [x * ARM, 0., 1.4, 2. * ARM], EAVES, 4.6);
            s.broken(TUFF, [0., x * ARM, 2. * ARM, 1.4], EAVES, 4.4);
        }
    }
    // Lean-to roofs over the four corners.
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            if gap && x < 0. && z < 0. {
                continue;
            }
            let (x0, x1) = (x * (ARM - 0.4), x * (HALF.x + 0.3));
            let (z0, z1) = (z * ARM, z * (HALF.y + 0.3));
            let top = [
                Vec3::new(x0, EAVES - 0.6, z0),
                Vec3::new(x1, EAVES - 0.6, z0),
                Vec3::new(x1, AISLE, z1),
                Vec3::new(x0, AISLE, z1),
            ];
            let under = top.map(|p| p - Vec3::Y * 0.5);
            let part = s.m.part(RED_TUFF);
            face(part, &top, Vec3::new(0., 1., 0.5 * z));
            face(part, &under, Vec3::new(0., -1., -0.5 * z));
            for i in 0..4 {
                let j = (i + 1) % 4;
                let quad = [top[i], top[j], under[j], under[i]];
                let mid = (top[0] + top[2]) * 0.5;
                let out = (top[i] + top[j]) * 0.5 - mid;
                face(part, &quad, Vec3::new(out.x, 0., out.z));
            }
            for i in 0..3 {
                let t = (i as f32 + 0.5) / 3.;
                let y = EAVES - 0.8 + (AISLE - EAVES + 0.6) * t;
                let at = Vec3::new(0.5 * (x0 + x1), y, z0 + (z1 - z0) * t);
                s.m.collide(at, Vec3::new((x1 - x0).abs(), 1.4, (z1 - z0).abs() / 3.));
            }
        }
    }
}

/// Thin columns and round arches run right round the walls, with slit windows between.
fn arcades(s: &mut Site, gap: bool) {
    for (out, count, long) in [
        (Vec2::NEG_Y, 9, 2. * HALF.x),
        (Vec2::Y, 9, 2. * HALF.x),
        (Vec2::NEG_X, 5, 2. * HALF.y),
        (Vec2::X, 5, 2. * HALF.y),
    ] {
        let half = (out.abs() * HALF).element_sum();
        let across = out.perp();
        let bay = long / count as f32;
        for i in 0..count {
            let u = bay * (i as f32 + 0.5 - 0.5 * count as f32);
            let mid = across * u;
            let fell = gap
                && ((out == Vec2::NEG_Y && mid.x < -ARM) || (out == Vec2::NEG_X && mid.y < -ARM));
            if fell {
                continue;
            }
            let tall = if u.abs() < 1. { 15. } else { 11. };
            let at = point(out * half + mid, 1.2);
            let n = s.steps(8, 5, 3);
            s.relief(
                RED_TUFF,
                at,
                out,
                &arch(bay - 0.12, tall + 0.5, false, n),
                0.16,
            );
            s.relief(TUFF, at, out, &arch(bay - 0.75, tall, false, n), 0.2);
            if u.abs() < 1. && out != Vec2::X {
                let h = if out == Vec2::NEG_X { 4.8 } else { 4.2 };
                s.relief(DARK, at, out, &arch(2., h, false, n), 0.24);
                s.relief(
                    DARK,
                    at + Vec3::Y * 8.,
                    out,
                    &arch(1.1, 3.6, false, n),
                    0.24,
                );
            } else if i % 2 == count / 2 % 2 {
                let up = Vec3::Y * 3.6;
                s.relief(RED_TUFF, at + up, out, &arch(1.2, 4.8, false, n), 0.26);
                s.relief(
                    DARK,
                    at + up + Vec3::Y * 0.3,
                    out,
                    &arch(0.6, 4., false, n),
                    0.3,
                );
            }
        }
    }
}

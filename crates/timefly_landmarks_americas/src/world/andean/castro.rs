//! San Francisco in Castro. The architect was Italian and drew it in stone. The carpenters were from
//! Chiloé and built it in wood. `-x` is the front.
use super::*;

const YELLOW: Colour = [240, 196, 84];
const VIOLET: Colour = [136, 104, 164];
const ZINC: Colour = [158, 162, 164];
const PLANK: Colour = [186, 150, 108];

pub(super) fn church(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    if phase == "burnt" {
        s.block([134, 124, 104], [0., 0., 40., 16.], 0., 0.64);
        for i in 0..11 {
            for side in [-1., 1.] {
                let h = 1.4 + 1.1 * ((i * 5) % 4) as f32;
                s.block(
                    [64, 58, 54],
                    [-19. + 3.8 * i as f32, 7.6 * side, 0.5, 0.5],
                    0.,
                    h,
                );
            }
        }
        s.beam(
            [64, 58, 54],
            Vec3::new(-8., 0.9, -3.),
            Vec3::new(3., 0.9, 4.),
            0.3,
        );
        s.beam(
            [64, 58, 54],
            Vec3::new(4., 0.9, -4.),
            Vec3::new(12., 2.4, -2.),
            0.3,
        );
        folk(s, &[(-26., 2.), (-27., 3.), (-24., -5.)], 0.);
        return;
    }
    let [wall, trim] = if phase == "new" {
        [ZINC, tone(ZINC, -26)]
    } else {
        [YELLOW, VIOLET]
    };
    s.block([150, 146, 138], [-29., 0., 6., 26.], 0., 0.64);
    s.block(wall, [2., 0., 48., 24.], 0., 7.4);
    s.block(wall, [2., 0., 48., 12.], 7.4, 12.);
    s.block(wall, [12., 0., 12., 25.4], 0., 11.);
    s.ridged(ZINC, [2., 0., 49., 13.4], 11.9, 4.1);
    for side in [-1., 1.] {
        let v = Vec2::new(0., side);
        // The side roofs lean on the middle.
        let q = |x: f32, z: f32, y: f32| Vec3::new(x, y, z * side);
        face(
            s.m.part(ZINC),
            &[
                q(-22., 12.6, 7.2),
                q(26., 12.6, 7.2),
                q(26., 5.9, 9.6),
                q(-22., 5.9, 9.6),
            ],
            Vec3::new(0., 1., 0.3 * side),
        );
        for x in [-22., 26.] {
            face(
                s.m.part(wall),
                &[q(x, 12., 7.3), q(x, 6., 7.3), q(x, 6., 9.5)],
                Vec3::X * x.signum(),
            );
        }
        s.block(trim, [2., 12.06 * side, 48.2, 0.2], 6.8, 7.3);
        for i in 0..9 {
            let x = -18.6 + 5. * i as f32;
            if (x - 12.).abs() > 6.6 {
                s.light(trim, Vec3::new(x, 1.8, 12.04 * side), v, [2., 4.4], false);
                s.light(PANE, Vec3::new(x, 2.1, 12.1 * side), v, [1.4, 3.8], false);
                pane(s, PANE, Vec3::new(x, 10.1, 6.04 * side), v, [1.4, 1.2]);
            }
        }
        s.light(trim, Vec3::new(12., 2.4, 12.74 * side), v, [4.2, 7.], false);
        s.light(PANE, Vec3::new(12., 2.8, 12.8 * side), v, [3.2, 6.2], false);
    }
    // The dome, on a box with eight sides.
    let eight = |r: f32| -> Vec<Vec2> {
        (0..8)
            .map(|i| Vec2::new(12., 0.) + r * Vec2::from_angle((i as f32 + 0.5) * PI / 4.))
            .collect()
    };
    s.polygon(wall, &eight(6.), 11., 22.);
    s.polygon(trim, &eight(6.5), 21.6, 22.2);
    for i in 0..8 {
        let v = Vec2::from_angle(i as f32 * PI / 4.);
        s.light(
            trim,
            point(Vec2::new(12., 0.) + 5.58 * v, 16.6),
            v,
            [2., 4.2],
            false,
        );
        s.light(
            PANE,
            point(Vec2::new(12., 0.) + 5.64 * v, 17.),
            v,
            [1.4, 3.4],
            false,
        );
    }
    s.dome_on(ZINC, [12., 0.], 22.1, 6.1, 6.);
    s.post(
        trim,
        Vec2::new(12., 0.),
        &[(1., 27.8), (0.9, 29.8), (1.2, 29.9), (0., 31.6)],
        8,
    );
    front(s, wall, trim);
    if phase == "new" {
        for i in 0..5 {
            s.block(
                tone(PLANK, 5 * i),
                [-34., -9. + 0.1 * i as f32, 6., 1.4],
                0.3 * i as f32,
                0.3 * (i + 1) as f32,
            );
        }
    }
    folk(
        s,
        &[
            (-34., 3.),
            (-35., 4.),
            (-38., -4.),
            (-33., 10.),
            (-40., 13.),
        ],
        0.,
    );
}

fn front(s: &mut Site, wall: Colour, trim: Colour) {
    let out = Vec2::NEG_X;
    let x = -24.;
    s.block(wall, [x, 0., 5., 13.], 0., 15.);
    s.taper(wall, [x, 0., 4., 13.], 15., 20.4, [3., 1.]);
    s.block(trim, [x, 0., 5.4, 13.], 14.6, 15.2);
    cross(s, Vec2::new(x, 0.), 20.2, 2.);
    let f = x - 2.55;
    s.light(trim, Vec3::new(f, 0.6, 0.), out, [5., 8.2], false);
    s.light(OAK, Vec3::new(f - 0.06, 0.6, 0.), out, [3.6, 6.8], false);
    s.medal(trim, Vec3::new(f, 11.8, 0.), out, 2.);
    s.medal(PANE, Vec3::new(f - 0.06, 11.8, 0.), out, 1.5);
    for side in [-1., 1.] {
        let p = Vec2::new(x, 9.6 * side);
        let mut lo = 0.;
        for (h, hi) in [(3.4, 14.), (3.1, 21.), (2.7, 27.)] {
            s.block(wall, [p.x, p.y, 2. * h, 2. * h], lo, hi);
            s.block(
                trim,
                [p.x, p.y, 2. * h + 0.7, 2. * h + 0.7],
                hi - 0.3,
                hi + 0.3,
            );
            for v in SIDES {
                let q = p + (h + 0.03) * v;
                let w = 0.8 * h;
                let up = 0.5 * (hi - lo).min(9.);
                s.light(trim, point(q, hi - up - 1.6), v, [w + 0.6, up + 0.6], false);
                s.light(
                    if hi > 24. { DARK } else { PANE },
                    point(q + 0.06 * v, hi - up - 1.4),
                    v,
                    [w, up],
                    false,
                );
            }
            if s.near() {
                // Corner boards. All the walls are tin, nailed on over the wood, because it rains.
                for a in [-1., 1.] {
                    for b in [-1., 1.] {
                        s.block(
                            trim,
                            [p.x + a * h, p.y + b * h, 0.4, 0.4],
                            lo + 0.3,
                            hi - 0.3,
                        );
                    }
                }
            }
            lo = hi;
        }
        s.taper(trim, [p.x, p.y, 5.8, 5.8], 27.2, 30., [3.2, 3.2]);
        s.taper(trim, [p.x, p.y, 3.2, 3.2], 30., 40., [0.1, 0.1]);
        cross(s, p, 39.6, 2.2);
    }
}

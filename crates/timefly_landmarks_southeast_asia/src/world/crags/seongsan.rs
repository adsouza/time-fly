//! Seongsan Ilchulbong, a bowl somebody left in the sea. The somebody was a volcano. `-x` is Jeju, `+x` is
//! where the sun comes up.
use super::*;

const TUFF: Colour = [118, 110, 92];
const GREEN: Colour = [116, 146, 78];
const SEA: Colour = [70, 112, 128];

pub(super) fn crater(s: &mut Site) {
    let phase = s.phase.unwrap_or("stairs");
    let apron: Vec<Vec2> = shore([392., 372.], 1.);
    s.polygon(SEA, &apron, -40., -0.4);
    if phase != "steam" {
        // The sand that came along later and tied it on.
        s.block([214, 200, 164], [-330., 60., 210., 120.], -40., 0.7);
        s.block(GREEN, [-316., 60., 190., 92.], -2., 3.4);
    }
    bowl(s, phase == "steam");
    match phase {
        "steam" => {
            for i in 0..7 {
                let t = i as f32;
                s.boulder(
                    tone([206, 204, 200], -6 * (i % 3)),
                    Vec2::new(8. * t * odd(i as usize), 14. * t - 20.),
                    96. + 34. * t,
                    34. + 7. * t,
                );
            }
        }
        "horses" => {
            for i in 0..9 {
                let p = Vec2::new(-90. + 170. * odd(i + 7), -80. + 150. * odd(i + 70));
                horse(s, p, 88.6, 6. * odd(i + 30));
            }
        }
        "holes" => {
            holes(s);
            for i in 0..6 {
                s.block(
                    [150, 166, 84],
                    [-60. + 24. * i as f32, 10., 14., 90.],
                    88.,
                    89.6,
                );
            }
        }
        _ => {
            holes(s);
            stairs(s);
        }
    }
}

/// Up the outside, along the points, and down into the middle, which is a field.
fn bowl(s: &mut Site, bare: bool) {
    let n = s.steps(64, 36, 18);
    let rim = |i: usize| {
        let q = i % n;
        let a = TAU * q as f32 / n as f32;
        // Ninety-nine points, people say. It's one short of having a tiger.
        let jag = 13. * odd(q * 97 / n + 11) - 5. * (a - 0.4).cos();
        164. + jag
            + if q == n / 2 + 1 {
                182. - 164. - jag
            } else {
                0.
            }
            .max(-20.)
    };
    let on = |i: usize, k: f32| {
        let a = TAU * (i % n) as f32 / n as f32;
        let wob = 1. + 0.04 * (3. * a).sin() + 0.03 * (7. * a + 1.).sin();
        Vec2::new(k * wob * a.cos(), 0.95 * k * wob * a.sin())
    };
    let [ledge, field] = if bare {
        [[142, 132, 112], [112, 100, 86]]
    } else {
        [GREEN, tone(GREEN, 14)]
    };
    for i in 0..n {
        let j = i + 1;
        let up = |i: usize, k: f32, y: f32| point(on(i, k), y);
        let mid = |i: usize| 0.5 * rim(i);
        let out = point(on(i, 1.), 0.6);
        let c = tone(TUFF, 9 * (i as i32 % 3) - 9);
        let land = on(i, 1.).x < -0.45;
        let foot = if land { 372. } else { 318. };
        let wall = if land && !bare { GREEN } else { c };
        let quads = [
            (
                c,
                [
                    up(i, foot, -34.),
                    up(j, foot, -34.),
                    up(j, 296., mid(j)),
                    up(i, 296., mid(i)),
                ],
                out,
            ),
            (
                wall,
                [
                    up(i, 296., mid(i)),
                    up(j, 296., mid(j)),
                    up(j, 262., rim(j)),
                    up(i, 262., rim(i)),
                ],
                out,
            ),
            (
                c,
                [
                    up(i, 262., rim(i)),
                    up(j, 262., rim(j)),
                    up(j, 236., rim(j) - 34.),
                    up(i, 236., rim(i) - 34.),
                ],
                Vec3::Y - 0.5 * out,
            ),
            (
                ledge,
                [
                    up(i, 236., rim(i) - 34.),
                    up(j, 236., rim(j) - 34.),
                    up(j, 170., 92.),
                    up(i, 170., 92.),
                ],
                Vec3::Y,
            ),
        ];
        for (c, q, out) in quads {
            face(s.m.part(c), &q, out);
        }
        face(
            s.m.part(field),
            &[up(i, 170., 92.), up(j, 170., 92.), Vec3::Y * 88.],
            Vec3::Y,
        );
    }
    let blocks = 26;
    for i in 0..blocks {
        let v = Vec2::from_angle(TAU * i as f32 / blocks as f32);
        s.m.collide(point(264. * v, 60.), Vec3::new(66., 200., 66.));
    }
    s.m.collide(Vec3::Y * 24., Vec3::new(360., 128., 360.));
    if bare {
        return;
    }
    for i in 0..s.steps(90, 44, 16) {
        let v = Vec2::from_angle(TAU * odd(i + 400));
        let k = 150. + 60. * odd(i + 500);
        s.boulder(
            tone(LEAF, 10 * (i as i32 % 3) - 6),
            k * v,
            92. + 0.5 * (k - 170.).max(0.),
            4. + 4. * odd(i + 600),
        );
    }
}

/// Eighteen caves for small fast boats that nobody was ever going to come back in. The war stopped first.
fn holes(s: &mut Site) {
    for i in 0..18 {
        let a = 0.9 + 0.09 * i as f32;
        let v = Vec2::from_angle(a);
        s.placed(306. * v, a, |s| {
            s.block([84, 78, 68], [0., 0., 22., 9.], -6., 9.);
            s.light(DARK, Vec3::new(11.05, 0.2, 0.), Vec2::X, [5.4, 6.], false);
        });
    }
}

/// The steps, and everybody who got up at four in the morning to be on them.
fn stairs(s: &mut Site) {
    let way = [
        (-392., 40., 4.),
        (-336., 26., 52.),
        (-312., -8., 92.),
        (-286., 14., 132.),
        (-262., -4., 166.),
        (-240., 0., 170.),
    ]
    .map(|(x, z, y)| Vec3::new(x, y + 3., z));
    for w in way.windows(2) {
        s.beam([168, 134, 96], w[0], w[1], 1.6);
    }
    for i in 0..5 {
        s.block(
            [168, 134, 96],
            [-240. + 4. * i as f32, 0., 4., 44.],
            150.,
            176. - 1.4 * i as f32,
        );
        let all: Vec<(f32, f32)> = (0..9)
            .map(|k| {
                (
                    -240. + 4. * i as f32,
                    -19. + 4.6 * k as f32 + odd(k + 9 * i),
                )
            })
            .collect();
        folk(s, &all, 176. - 1.4 * i as f32);
    }
}

fn horse(s: &mut Site, p: Vec2, lo: f32, turn: f32) {
    let c = [[122, 84, 58], [168, 132, 94], [84, 66, 56]][(p.x.abs() as usize) % 3];
    s.placed(p, turn, |s| {
        for (x, z) in [(-0.6, -0.2), (0.6, -0.2), (0.6, 0.2), (-0.6, 0.2)] {
            s.block(c, [x, z, 0.16, 0.16], lo - 0.3, lo + 0.9);
        }
        s.beam(
            c,
            Vec3::new(-0.7, lo + 1.1, 0.),
            Vec3::new(0.7, lo + 1.1, 0.),
            0.32,
        );
        s.rod(
            c,
            Vec3::new(0.7, lo + 1.2, 0.),
            Vec3::new(1.3, lo + 0.7, 0.),
            0.17,
        );
        s.beam(
            c,
            Vec3::new(1.2, lo + 0.6, 0.),
            Vec3::new(1.5, lo + 0.3, 0.),
            0.13,
        );
    });
}

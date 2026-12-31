//! The Python at Sanqingshan: a hundred and twenty-eight metres of granite that's coming out of the mountain
//! to see who's there. The plank walk is on the cliff at `-x`.
use super::*;

const GRANITE_BIG: Colour = [186, 170, 148];

pub(super) fn python(s: &mut Site) {
    let phase = s.phase.unwrap_or("walk");
    s.crag(
        &[LEAF, tone(LEAF, 8), tone(LEAF, -8)],
        &[
            (ring([150., 120.], 1., 2), -8.),
            (ring([110., 84.], 1., 7), 16.),
            (ring([60., 44.], 1., 12), 30.),
        ],
        13.,
        0.04,
    );
    // Fat, then thin, then a bend, then a flat head that's looking left.
    let at = [
        (0., 14., 15.),
        (1., 40., 10.5),
        (-0.6, 66., 8.8),
        (-2., 88., 8.),
        (-1., 104., 7.),
        (1.6, 116., 7.6),
        (4.4, 124., 8.2),
        (6., 130., 6.6),
        (6.4, 134., 2.4),
    ];
    let n = s.steps(14, 10, 7);
    for (i, w) in at.windows(2).enumerate() {
        let [(xa, ya, ra), (xb, yb, rb)] = [w[0], w[1]];
        let c = tone(GRANITE_BIG, if i.is_multiple_of(2) { 0 } else { -12 });
        let ring = |x: f32, y: f32, r: f32, k: usize| {
            let a = TAU * k as f32 / n as f32;
            Vec3::new(x + r * a.cos(), y, 0.84 * r * a.sin())
        };
        for k in 0..n {
            let q = [
                ring(xa, ya, ra, k),
                ring(xa, ya, ra, k + 1),
                ring(xb, yb, rb, k + 1),
                ring(xb, yb, rb, k),
            ];
            let v = Vec2::from_angle(TAU * (k as f32 + 0.5) / n as f32);
            face(s.m.part(c), &q, point(v, 0.1));
        }
        let mid = Vec3::new(0.5 * (xa + xb), 0.5 * (ya + yb), 0.);
        s.m.collide(
            mid,
            Vec3::new(1.5 * (ra + rb) * 0.5, yb - ya, 1.3 * (ra + rb) * 0.5),
        );
    }
    let end = at[8];
    let cap: Vec<Vec3> = (0..n)
        .map(|k| {
            let a = TAU * k as f32 / n as f32;
            Vec3::new(end.0 + end.2 * a.cos(), end.1, 0.84 * end.2 * a.sin())
        })
        .collect();
    face(s.m.part(GRANITE_BIG), &cap, Vec3::Y);
    // The mountain it's coming out of, and its friends.
    for (i, (x, z, r, h)) in [
        (-74., -20., 26., 150.),
        (-104., 24., 22., 132.),
        (-58., -64., 24., 126.),
        (60., -56., 14., 92.),
        (86., 10., 11., 74.),
        (28., -50., 10., 84.),
    ]
    .into_iter()
    .enumerate()
    {
        tower(
            s,
            tone(GRANITE_BIG, 6 * (i as i32 % 3) - 6),
            Vec2::new(x, z),
            [r, r],
            h,
            0.72,
            23 * i + 90,
        );
    }
    for i in 0..s.steps(44, 24, 10) {
        let v = Vec2::from_angle(TAU * odd(i + 300));
        let k = 0.4 + 0.52 * odd(i + 400);
        let y = 34. * (1. - k);
        s.old_pine(
            v * Vec2::new(130., 104.) * k,
            y - 1.,
            8. + 6. * odd(i + 500),
            i,
        );
    }
    match phase {
        "monks" => {
            s.block(GRANITE, [44., 34., 26., 18.], 4., 30.6);
            s.placed(Vec2::new(44., 32.), 0., |s| {
                s.hall(
                    Look {
                        post: GREY_BRICK,
                        wall: GRANITE,
                        tile: GREY_TILE,
                    },
                    [0., 0., 14., 8.],
                    30.6,
                    3,
                    [4., 3.4],
                );
            });
            folk(s, &[(38., 40.), (41., 41.)], 30.6);
        }
        "walk" => {
            let y = 78.;
            let way: Vec<Vec3> = (0..=9)
                .map(|i| {
                    let a = 1.25 - 1.9 * i as f32 / 9.;
                    Vec3::new(
                        -74. + 27.5 * a.cos(),
                        y - 0.4 * i as f32,
                        -20. + 27.5 * a.sin(),
                    )
                })
                .collect();
            planks(s, &way, 2.4);
            for w in way.windows(2) {
                let p = w[0];
                let back = Vec3::new(-74., p.y - 6., -20.).lerp(p, 0.72);
                s.rod(
                    BARK,
                    p - Vec3::Y * 0.2,
                    Vec3::new(back.x, p.y - 6., back.z),
                    0.2,
                );
            }
            for i in [2, 3, 5, 6] {
                let p = way[i];
                folk(
                    s,
                    &[
                        (p.x, p.z),
                        (0.5 * (p.x + way[i + 1].x), 0.5 * (p.z + way[i + 1].z)),
                    ],
                    p.y - 0.2,
                );
            }
        }
        _ => {}
    }
}

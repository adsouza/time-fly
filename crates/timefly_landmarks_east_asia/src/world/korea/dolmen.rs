//! The table dolmen of Bugeun-ri on Ganghwa island: fifty tonnes of rock on two stone legs, since
//! before there was a Korea. `+x` runs along its top.
use super::*;

const ROCK: Colour = [142, 134, 122];
const DARKER: Colour = [122, 116, 106];

pub(super) fn table(s: &mut Site) {
    s.block(TURFED, [0., 0., 44., 40.], 0., LOW);
    let raised = s.phase == Some("new");
    if raised {
        // The end stones are still in, and there is fresh earth round it.
        s.block([150, 128, 96], [0., 0., 16., 13.], 0., LOW + 0.16);
        for side in [-1., 1.] {
            s.block(DARKER, [side * 2.2, 0., 0.4, 1.7], 0., LOW + 1.9);
        }
    } else {
        for side in [-1., 1.] {
            for (x, z, l, w) in [(0., side * 13., 26., 0.12), (side * 13., 0., 0.12, 26.)] {
                s.block(TIMBER, [x, z, l, w], LOW + 0.7, LOW + 0.82);
            }
        }
        for i in 0..28 {
            let u = 26. * ((i % 7) as f32 / 7. - 0.5);
            let way = radial(i / 7, 4);
            let p = way * 13. + way.perp() * u;
            s.block(TIMBER, [p.x, p.y, 0.16, 0.16], 0., LOW + 0.95);
        }
    }
    // Both legs lean the same way.
    for z in [-1.15, 1.15] {
        let ring = |y: f32, l: f32, lean: f32| {
            [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
                .map(|(a, b)| Vec3::new(0.5 * a * l, y, z + lean + 0.36 * b))
        };
        let (foot, head) = (ring(0., 4.9, 0.), ring(LOW + 1.85, 4.3, 0.22));
        for i in 0..4 {
            let j = (i + 1) % 4;
            let out = foot[i] + foot[j] - Vec3::new(0., 0., 2. * z);
            face(s.m.part(DARKER), &[foot[i], foot[j], head[j], head[i]], out);
        }
        s.m.collide(Vec3::new(0., 1.25, z + 0.1), Vec3::new(4.6, 2.5, 0.9));
    }
    // The top, 6.5 by 5.2 m, thicker in the middle and with no straight edge.
    let n = 14;
    let rim = |i: usize, r: f32, y: f32| {
        let way = radial(i % n, n);
        let rough = 1. - 0.13 * spread((i % n) * 5 + 2);
        point(
            way * Vec2::new(3.45, 2.75) * r * rough,
            y + 0.14 * (spread((i % n) * 3) - 0.5),
        )
    };
    let y = LOW + 1.8;
    let rows = [(0.86, y), (1., y + 0.42), (0.9, y + 0.86)];
    for i in 0..n {
        for w in rows.windows(2) {
            let quad = [
                rim(i, w[0].0, w[0].1),
                rim(i + 1, w[0].0, w[0].1),
                rim(i + 1, w[1].0, w[1].1),
                rim(i, w[1].0, w[1].1),
            ];
            face(s.m.part(ROCK), &quad, point(radial(i, n), 0.));
        }
        let top = [
            rim(i, 0.9, y + 0.86),
            rim(i + 1, 0.9, y + 0.86),
            Vec3::Y * (y + 1.12),
        ];
        face(s.m.part(ROCK), &top, Vec3::Y);
        let under = [rim(i, 0.86, y), rim(i + 1, 0.86, y), Vec3::Y * (y - 0.04)];
        face(s.m.part(DARKER), &under, Vec3::NEG_Y);
    }
    s.m.collide(Vec3::Y * (y + 0.5), Vec3::new(6.4, 1.05, 4.9));
}

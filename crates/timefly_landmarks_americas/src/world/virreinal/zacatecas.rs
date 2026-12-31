//! Zacatecas cathedral, with the most crowded front in Mexico. There's no plain bit on it bigger than a hand.
use super::*;

const PINK: Colour = [208, 148, 122];
const DEEP: Colour = [184, 124, 100];
const FRONT: f32 = -31.;

pub(super) fn cathedral(s: &mut Site) {
    let both = s.phase != Some("one");
    let c = [PINK, DEEP];
    s.block(PAVING, [0., 0., 68., 44.], 0., 0.7);
    body(s, c, [FRONT + 4., 31.], [0., 17.5], 13.);
    body(s, c, [FRONT + 2., 30.], [0., 7.], 20.);
    dome(s, [PINK, DEEP], Vec2::new(16., 0.), 6.4, [20.6, 5., 6.4]);
    s.block(PINK, [FRONT + 1.6, 0., 3.2, 18.], 0., 22.);
    lace(s);
    for (z, there) in [(12.8, true), (-12.8, both)] {
        let p = Vec2::new(FRONT + 5., z);
        if there {
            Tower {
                at: p,
                half: 4.7,
                foot: 20.,
                wall: PINK,
                trim: DEEP,
                tiers: &[Tier(4.2, 8.4, 2), Tier(3.4, 7., 1)],
                bells: true,
                cap: (PINK, 4.),
            }
            .build(s);
            if s.near() {
                // More carving, wrapped all the way round the columns.
                for v in SIDES {
                    for (y, h) in [(21., 4.2), (30., 3.4)] {
                        for t in [-0.86, 0., 0.86] {
                            let q = p + (h + 0.2) * v + t * h * v.perp();
                            for k in 0..4 {
                                s.block(
                                    DEEP,
                                    [q.x, q.y, 0.6, 0.6],
                                    y + 1.7 * k as f32,
                                    y + 1.7 * k as f32 + 0.7,
                                );
                            }
                        }
                    }
                }
            }
        } else {
            s.block(PINK, [p.x, p.y, 9.4, 9.4], 0., 20.);
            cornice(s, DEEP, [p.x, p.y, 9.4, 9.4], 20.);
        }
    }
    if both {
        s.medal(LIME, Vec3::new(FRONT + 0.24, 15., -12.8), Vec2::NEG_X, 1.4);
        s.medal(DARK, Vec3::new(FRONT + 0.2, 15., -12.8), Vec2::NEG_X, 0.16);
    }
    folk(s, &[(-37., 3.), (-38., 4.), (-36.6, -8.), (0., 20.6)], 0.7);
}

/// The front: three storeys and a round top, with Jesus and the apostles, and leaves over everything else.
fn lace(s: &mut Site) {
    Front {
        x: FRONT,
        z: 0.,
        wide: 8.,
        rows: &[8.4, 15.6, 22.],
        stone: DEEP,
        columns: 3,
    }
    .build(s);
    s.light(
        DEEP,
        Vec3::new(FRONT - 0.5, 22., 0.),
        Vec2::NEG_X,
        [13., 7.],
        false,
    );
    s.block(DEEP, [FRONT - 0.72, 0., 0.5, 3.4], 8.8, 15.2);
    s.medal(PINK, Vec3::new(FRONT - 1., 12.4, 0.), Vec2::NEG_X, 2.1);
    s.medal(PANE, Vec3::new(FRONT - 1.05, 12.4, 0.), Vec2::NEG_X, 1.5);
    if !s.full() {
        return;
    }
    for i in 0..23 {
        for j in 0..15 {
            let z = -7.6 + 0.69 * i as f32;
            let y = 1. + 1.42 * j as f32;
            if z.abs() < 2.2 || (i + j) % 2 == 0 {
                continue;
            }
            s.block(PINK, [FRONT - 0.86, z, 0.24, 0.34], y, y + 0.5);
        }
    }
    for i in 0..7 {
        let a = PI * (i as f32 + 0.5) / 7.;
        let [z, y] = [4.6 * a.cos(), 22.6 + 4.4 * a.sin()];
        s.figure(PINK, Vec2::new(FRONT - 0.9, z), y - 0.8, 1.6);
    }
}

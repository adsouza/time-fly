//! The Sé at Olinda, up on its hill. People have changed its face four times, and then changed it back.
//! `-x` is the front.
use super::*;

const SAND: Colour = [206, 184, 146];
const GREY: Colour = [198, 194, 182];

pub(super) fn cathedral(s: &mut Site) {
    let phase = s.phase.unwrap_or("back");
    s.block(PAVING, [-32., 0., 16., 40.], 0., 0.63);
    for (x, z) in [(-36., -22.), (-28., 23.), (22., 24.), (28., -22.)] {
        palm(s, Vec2::new(x, z), 0., 11. + (x.abs() % 3.));
    }
    if phase == "burnt" {
        let c = [150, 132, 112];
        for side in [-1., 1.] {
            s.broken(c, [2., 11. * side, 44., 1.4], 0., 4.6);
            for i in 0..5 {
                s.broken(
                    SAND,
                    [-14. + 8. * i as f32, 5. * side, 1.4, 1.4],
                    0.,
                    3. + (i % 2) as f32,
                );
            }
        }
        s.broken(c, [24., 0., 1.4, 23.], 0., 6.);
        s.broken(c, [-20., 0., 1.8, 23.], 0., 6.6);
        for i in 0..5 {
            s.beam(
                [52, 46, 44],
                Vec3::new(-10. + 7. * i as f32, 0.6, -4.),
                Vec3::new(-7. + 7. * i as f32, 2.6, 4.),
                0.28,
            );
        }
        folk(s, &[(-29., 2.), (-30., 3.)], 0.63);
        return;
    }
    s.block(WHITE, [2., 0., 44., 24.], 0., 8.);
    s.block(WHITE, [2., 0., 44., 11.], 7.9, 12.);
    s.ridged(TILES, [2.6, 0., 43.8, 12.6], 11.9, 3.2);
    for side in [-1., 1.] {
        s.block(TILES, [2., 9. * side, 45., 7.4], 7.9, 8.5);
        for i in 0..5 {
            let x = -13. + 8. * i as f32;
            sash(
                s,
                SAND,
                Vec3::new(x, 4., 12.03 * side),
                Vec2::new(0., side),
                [1.4, 2.2],
            );
            sash(
                s,
                SAND,
                Vec3::new(x, 9.4, 5.53 * side),
                Vec2::new(0., side),
                [1.2, 1.5],
            );
        }
    }
    let x = -21.;
    let f = x - 1.03;
    let out = Vec2::NEG_X;
    if phase == "points" {
        // It was the fashion. One tower with a point on, and pointy windows.
        s.block(GREY, [x, 0., 2., 24.], 0., 12.);
        s.taper(GREY, [x, 0., 2., 12.], 12., 19., [1.6, 0.6]);
        for z in [-8., 0., 8.] {
            let h = if z == 0. { 6.4 } else { 4.6 };
            s.light(
                tone(GREY, -34),
                Vec3::new(f, 0.6, z),
                out,
                [3.2, h + 1.],
                true,
            );
            s.light(OAK, Vec3::new(f - 0.06, 0.6, z), out, [2.2, h], true);
        }
        s.medal(PANE, Vec3::new(f, 11., 0.), out, 1.7);
        for side in [-1., 1.] {
            let p = Vec2::new(x + 1.6, 10. * side);
            s.block(GREY, [p.x, p.y, 5.4, 5.4], 0., 17.);
            s.taper(GREY, [p.x, p.y, 5.6, 5.6], 17., 27., [0.2, 0.2]);
            for v in SIDES {
                s.light(DARK, point(p + 2.73 * v, 12.), v, [1.6, 3.6], true);
            }
            for a in SIDES {
                s.post(
                    GREY,
                    p + 2.4 * (a + a.perp()),
                    &[(0.4, 17.), (0.3, 18.6), (0., 20.4)],
                    5,
                );
            }
        }
        cross(s, Vec2::new(x, 0.), 19., 1.8);
    } else {
        s.block(WHITE, [x, 0., 2., 24.], 0., 10.);
        s.block(SAND, [x, 0., 2.5, 24.4], 9.6, 10.2);
        s.taper(WHITE, [x, 0., 2., 11.], 10.2, 15.4, [1.6, 1.6]);
        s.light(SAND, Vec3::new(f, 0.6, 0.), out, [4.6, 6.4], false);
        s.light(
            [84, 58, 44],
            Vec3::new(f - 0.06, 0.6, 0.),
            out,
            [3., 5.],
            false,
        );
        for z in [-2.6, 2.6] {
            s.post(
                SAND,
                Vec2::new(f - 0.3, z),
                &[(0.5, 0.6), (0.4, 1.4), (0.36, 6.4), (0.6, 7.2)],
                8,
            );
        }
        s.medal(SAND, Vec3::new(f, 9., 0.), out, 1.2);
        s.medal(PANE, Vec3::new(f - 0.06, 9., 0.), out, 0.85);
        cross(s, Vec2::new(x, 0.), 15.3, 1.8);
        for side in [-1., 1.] {
            Tower {
                at: Vec2::new(x + 1.7, 9.6 * side),
                half: 2.9,
                foot: 11.,
                wall: WHITE,
                trim: SAND,
                tiers: &[Tier(2.7, 4.2, 1)],
                bells: true,
                cap: (WHITE, 2.8),
            }
            .build(s);
        }
    }
    folk(
        s,
        &[
            (-29., 2.),
            (-30., 3.),
            (-34., -8.),
            (-27., 11.),
            (-37., 14.),
        ],
        0.63,
    );
    if phase == "back" {
        giant(s, Vec2::new(-34., -2.), [226, 92, 70]);
        giant(s, Vec2::new(-36., 4.), [86, 132, 190]);
    }
}

/// A person with a very big paper person on their shoulders. It's for carnival. It isn't for scaring flies.
fn giant(s: &mut Site, p: Vec2, c: Colour) {
    s.figure(LIME, p, 0.63, 1.7);
    s.post(c, p, &[(0.75, 1.5), (0.8, 2.4), (0.5, 3.7), (0., 3.75)], 8);
    s.boulder([222, 170, 130], p, 3.6, 0.62);
    s.post(OAK, p, &[(0.66, 4.5), (0.4, 4.95), (0., 5.)], 8);
    for v in [Vec2::Y, Vec2::NEG_Y] {
        s.beam(c, point(p + 0.5 * v, 3.4), point(p + 1.3 * v, 2.3), 0.17);
    }
}

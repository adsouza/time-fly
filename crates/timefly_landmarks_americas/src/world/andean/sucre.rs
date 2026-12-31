//! The cathedral of Sucre, white, with a clock that came from London by ship and then by mule. `-z` is the
//! square and the tower's on the corner of it.
use super::*;

const WHITE: Colour = [242, 240, 232];
const BROWN: Colour = [176, 134, 104];

pub(super) fn cathedral(s: &mut Site) {
    let phase = s.phase.unwrap_or("clock");
    s.block(PAVING, [4., -26., 76., 16.], 0., 0.63);
    s.block(WHITE, [6., 0., 58., 26.], 0., 10.4);
    s.block(WHITE, [6., 0., 58., 10.], 10.3, 14.6);
    s.ridged(TILES, [6., 0., 59.4, 11.4], 14.5, 2.8);
    for side in [-1., 1.] {
        s.block(TILES, [6., 9.2 * side, 59., 8.4], 10.3, 10.9);
        let v = Vec2::new(0., side);
        for i in 0..7 {
            let x = -18. + 8. * i as f32;
            s.block(WHITE, [x + 4., 13.4 * side, 1.6, 1.8], 0., 9.2);
            s.light(PANE, Vec3::new(x, 5.6, 13.03 * side), v, [1.6, 3.], false);
            s.light(PANE, Vec3::new(x, 11.6, 5.03 * side), v, [1.4, 2.], false);
        }
    }
    dome(s, [WHITE, TILES], Vec2::new(20., 0.), 4.6, [14.4, 4., 4.]);
    if phase != "one" {
        door(s);
        tower(s, phase != "done");
    } else {
        s.block(WHITE, [-27., -19., 11., 11.], 0., 7.);
        s.broken(BROWN, [-27., -19., 11., 11.], 7., 1.4);
        s.light(
            OAK,
            Vec3::new(2., 0.6, -13.06),
            Vec2::NEG_Y,
            [3., 5.],
            false,
        );
    }
    // The stone rail along the square, with somebody standing on each post.
    for i in 0..9 {
        let x = -16. + 6.4 * i as f32;
        s.block(BROWN, [x, -33., 1., 1.], 0., 1.8);
        s.beam(
            BROWN,
            Vec3::new(x, 1.5, -33.),
            Vec3::new((x + 6.4).min(36.), 1.5, -33.),
            0.16,
        );
        if i % 2 == 0 && phase != "one" {
            s.figure(BROWN, Vec2::new(x, -33.), 1.8, 1.7);
        }
    }
    if phase == "free" {
        banner(
            s,
            Vec2::new(26., -29.),
            0.6,
            &[[196, 48, 48], [86, 140, 84], [196, 48, 48]],
        );
        let all: Vec<(f32, f32)> = (0..22)
            .map(|i| {
                (
                    -14. + 2.4 * i as f32,
                    -28. + 2.2 * ((i * 7) % 3) as f32 - 1.,
                )
            })
            .collect();
        folk(s, &all, 0.63);
    } else {
        folk(
            s,
            &[
                (0., -24.),
                (1., -25.),
                (14., -28.),
                (-10., -27.),
                (30., -24.),
            ],
            0.63,
        );
    }
}

/// The door to the square. It's from the end of the building, so it's got the most on it.
fn door(s: &mut Site) {
    let [x, z] = [2., -13.];
    let out = Vec2::NEG_Y;
    s.block(BROWN, [x, z - 0.5, 11., 1.6], 0., 11.);
    s.block(BROWN, [x, z - 0.5, 7.6, 1.4], 11., 14.4);
    s.taper(BROWN, [x, z - 0.5, 7.6, 1.4], 14.4, 16.6, [1.4, 1.]);
    s.light(OAK, Vec3::new(x, 0.6, z - 1.36), out, [3.2, 6.2], false);
    s.light(PANE, Vec3::new(x, 11.4, z - 1.24), out, [1.8, 2.4], false);
    for side in [-1., 1.] {
        for t in [2.6, 4.6] {
            s.post(
                tone(BROWN, 16),
                Vec2::new(x + t * side, z - 1.6),
                &[(0.5, 0.6), (0.4, 1.4), (0.36, 9.6), (0.6, 10.6)],
                8,
            );
        }
    }
    s.block(tone(BROWN, 16), [x, z - 1.1, 12., 1.6], 10.6, 11.2);
}

/// Three floors of tower, and saints along the edges of each.
fn tower(s: &mut Site, clock: bool) {
    let p = Vec2::new(-27., -19.);
    let mut lo = 0.;
    for (k, (h, hi)) in [(5.5, 16.), (4.8, 25.), (3.8, 32.)].into_iter().enumerate() {
        s.block(WHITE, [p.x, p.y, 2. * h, 2. * h], lo, hi);
        cornice(s, BROWN, [p.x, p.y, 2. * h, 2. * h], hi);
        for v in SIDES {
            if k > 0 {
                for t in [-0.45, 0.45] {
                    s.light(
                        DARK,
                        point(p + (h + 0.03) * v + t * h * v.perp(), lo + 1.2),
                        v,
                        [0.56 * h, 0.66 * (hi - lo)],
                        false,
                    );
                }
            } else {
                s.light(PANE, point(p + (h + 0.03) * v, 8.), v, [1.6, 2.8], false);
            }
            if clock && k == 0 {
                s.medal(BROWN, point(p + (h + 0.04) * v, 13.4), v, 1.6);
                s.medal(LIME, point(p + (h + 0.1) * v, 13.4), v, 1.3);
                s.rod(
                    DARK,
                    point(p + (h + 0.16) * v, 13.4),
                    point(p + (h + 0.16) * v + 0.5 * v.perp(), 14.3),
                    0.06,
                );
            }
            if k < 2 && s.near() {
                let q = p + (h - 0.2) * (v + v.perp());
                s.figure(BROWN, q, hi + 0.6, 1.9);
            }
        }
        lo = hi;
    }
    s.dome_on(TILES, [p.x, p.y], 32.6, 3.2, 3.);
    cross(s, p, 35.4, 2.2);
}

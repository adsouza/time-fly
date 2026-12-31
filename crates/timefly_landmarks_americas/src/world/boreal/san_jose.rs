//! Mission San José, San Antonio. The church used to be painted all over, like a tablecloth. `-x` is the front.
use super::super::virreinal::{Front, dome};
use super::*;

const STONE: Colour = [206, 188, 156];

pub(super) fn mission(s: &mut Site) {
    let phase = s.phase.unwrap_or("mended");
    convent(s, phase);
    if phase == "begun" {
        s.broken(STONE, [0., -2., 32., 11.], 0., 3.4);
        for i in 0..5 {
            s.beam(
                OAK,
                Vec3::new(-15.4 + 6. * i as f32, 0., -8.4),
                Vec3::new(-15.4 + 6. * i as f32, 7., -8.4),
                0.2,
            );
        }
        s.beam(
            OAK,
            Vec3::new(-15.4, 4.6, -8.4),
            Vec3::new(8.6, 4.6, -8.4),
            0.2,
        );
        s.strewn(STONE, [-26., 6., 12., 10.], 0., 14, 1.);
        folk(
            s,
            &[(-24., 0.), (-25., 2.), (-20., 8.), (-3., -11.), (3., -11.)],
            0.,
        );
        return;
    }
    let whole = phase != "fallen";
    let paint = phase == "painted";
    if whole {
        s.block(STONE, [0., -2., 32., 11.], 0., 10.4);
        s.half_round(
            tone(STONE, -12),
            [0., -2., 31., 9.6],
            [10.2, 2.4],
            0.4,
            false,
        );
        dome(
            s,
            [STONE, tone(STONE, -10)],
            Vec2::new(7., -2.),
            4.2,
            [10.3, 3., 3.4],
        );
    } else {
        // The dome came in, and then the roof went after it.
        s.broken(STONE, [0., -2., 32., 11.], 0., 8.8);
        s.strewn(STONE, [3., -2., 24., 8.], 0., 40, 1.4);
    }
    s.block(STONE, [-15.4, -2., 1.6, 13.], 0., 11.6);
    Front {
        x: -16.,
        z: -2.,
        wide: 3.4,
        rows: &[5.4, 9.6],
        stone: tone(STONE, 14),
        columns: 2,
    }
    .build(s);
    let p = Vec2::new(-12.6, 7.4);
    s.block(STONE, [p.x, p.y, 7., 7.], 0., 13.);
    s.block(tone(STONE, 14), [p.x, p.y, 7.6, 7.6], 12.6, 13.2);
    s.block(STONE, [p.x, p.y, 6.2, 6.2], 13.1, 18.4);
    for v in SIDES {
        let at = point(p + 3.13 * v, 14.);
        s.light(tone(STONE, 14), at, v, [2.5, 3.6], false);
        s.light(DARK, at + point(0.06 * v, 0.), v, [1.9, 3.2], false);
    }
    s.taper(STONE, [p.x, p.y, 6.8, 6.8], 18.3, 23., [0.6, 0.6]);
    cross(s, p, 22.8, 1.2);
    if paint {
        flowers(s, p);
    }
    // The room at the side with the famous window. Nobody knows who Rosa was.
    s.block(STONE, [6., 7.4, 18., 8.], 0., if whole { 7.4 } else { 6.6 });
    for x in [0., 6., 12.] {
        if whole {
            s.dome_on(tone(STONE, -10), [x, 7.4], 7.3, 2.7, 1.5);
        }
    }
    let at = Vec3::new(3., 2., 11.43);
    s.light(tone(STONE, 22), at, Vec2::Y, [3.6, 4.4], false);
    s.light(
        PANE,
        at + Vec3::new(0., 0.7, 0.06),
        Vec2::Y,
        [1.9, 2.9],
        false,
    );
    for k in 0..10 {
        let a = PI * (k as f32 + 0.5) / 10.;
        s.boulder(
            tone(STONE, 26),
            Vec2::new(at.x + 1.6 * a.cos(), 11.6),
            at.y + 1. + 2.9 * a.sin(),
            0.3,
        );
    }
    for i in 0..4 {
        sash(
            s,
            tone(STONE, 14),
            Vec3::new(-9. + 6. * i as f32, 6.6, -7.53),
            Vec2::NEG_Y,
            [1.2, 1.9],
        );
    }
    let crowd: &[(f32, f32)] = match phase {
        "painted" => &[
            (-22., -2.),
            (-23., 0.),
            (-24., -4.),
            (-26., 8.),
            (-21., 14.),
            (6., 24.),
        ],
        "fallen" => &[(-26., 3.)],
        _ => &[(-23., -2.), (-24., -1.), (-22., 9.), (4., 16.)],
    };
    folk(s, crowd, 0.);
}

/// Red, blue and yellow, in squares with a flower in each.
fn flowers(s: &mut Site, p: Vec2) {
    if !s.near() {
        return;
    }
    for (v, c) in [(Vec2::NEG_X, p), (Vec2::Y, p)] {
        for i in 0..4 {
            for j in 0..6 {
                let at = point(
                    c + 3.53 * v + (1.6 * i as f32 - 2.4) * v.perp(),
                    1.4 + 1.8 * j as f32,
                );
                pane(
                    s,
                    [[190, 86, 66], [78, 112, 150]][(i + j) % 2],
                    at,
                    v,
                    [1.3, 1.5],
                );
                s.medal(
                    [222, 180, 82],
                    at + Vec3::Y * 0.75 + point(0.08 * v, 0.),
                    v,
                    0.42,
                );
            }
        }
    }
}

/// Where the friars lived: two rows of arches, one on top of the other, and lately nothing on top of those.
fn convent(s: &mut Site, phase: &str) {
    let whole = matches!(phase, "begun" | "painted");
    for (z, up) in [(18., true), (28., false)] {
        for i in 0..8 {
            let x = -4. + 5.4 * i as f32;
            let hi = if whole {
                7.8
            } else {
                [7.8, 7.2, 4., 7.6, 4.2, 3.9, 7.4, 4.1][i]
            };
            s.block(STONE, [x, z, 1.4, 1.2], 0., hi);
            if i < 7 {
                for (y, on) in [(3.2, true), (7., up || whole)] {
                    if on && hi > y {
                        s.arch_bay(STONE, [x + 2.7, z, 4., 1.], y - 1.7, 1.7, y + 0.7);
                    }
                }
            }
        }
    }
    if whole {
        s.block(STONE, [15., 23., 40., 9.], 7.2, 7.9);
    } else {
        s.block([128, 148, 88], [15., 23., 38., 8.], 0., 0.63);
    }
}

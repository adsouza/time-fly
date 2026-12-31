//! Lady Bowen Falls, at the end of Milford Sound: 162 m in two goes, a short one that throws it out and a
//! long one that catches it. `+z` is the sea.
use super::*;

const WALL: Colour = [104, 102, 98];
const SEA: Colour = [54, 92, 102];
const TOP: f32 = 162.;
/// The bowl it hits on the way down.
const BOWL: f32 = 138.;

pub(super) fn falls(s: &mut Site) {
    let phase = s.phase.unwrap_or("boats");
    s.block(SEA, [0., 66., 236., 76.], -10., LOW);
    // The cliff, in upright slabs, with trees holding on by one hand.
    let n = s.steps(17, 13, 9);
    let step = 236. / n as f32;
    for i in 0..n {
        let x = -118. + step * (i as f32 + 0.5);
        let near = (1. - x.abs() / 30.).max(0.);
        let z = 6. * odd(i + 5) - 7. * near;
        let h = if x.abs() < 0.5 * step {
            BOWL
        } else if i == 0 {
            TOP + 31.
        } else {
            (TOP + 4. + 26. * odd(i + 25) + 0.1 * x.abs()).min(TOP + 31.)
        };
        s.taper(
            tone(WALL, 9 * (i as i32 % 3) - 9),
            [x, z - 20., step + 2., 64.],
            -6.,
            h,
            [step - 0.6, 44.],
        );
        s.block(
            tone(LEAF, 8 * (i as i32 % 3) - 14),
            [x, z - 28., step - 0.8, 38.],
            h - 1.,
            h + 1.4,
        );
    }
    for i in 0..s.steps(110, 56, 20) {
        let x = -114. + 228. * odd(i + 100);
        if x.abs() < 15. {
            continue;
        }
        let t = odd(i + 300);
        let y = 8. + 150. * t;
        s.boulder(
            tone(LEAF, 12 * (i as i32 % 3) - 18),
            Vec2::new(x, 11.4 - 9. * t),
            y,
            3.4 + 3.4 * odd(i + 500),
        );
    }
    s.block([112, 146, 150], [0., -32., 9., 40.], TOP - 6., TOP - 1.);
    s.block(WALL, [0., -34., 11., 40.], 120., TOP - 2.);
    let wide = 7.;
    s.waterfall(crate::world::falls::Fall {
        lip: Vec3::new(0., TOP - 1., -12.4),
        out: Vec2::Y,
        wide,
        drop: TOP - BOWL - 2.,
        throw: 7.,
    });
    s.waterfall(crate::world::falls::Fall {
        lip: Vec3::new(0., BOWL + 3., -3.),
        out: Vec2::Y,
        wide: 1.3 * wide,
        drop: BOWL + 2.,
        throw: 26.,
    });
    for i in 0..s.steps(26, 15, 7) {
        s.boulder(
            tone(WALL, 10 * (i as i32 % 3)),
            Vec2::new(-34. + 68. * odd(i + 700), 23. + 8. * odd(i + 730)),
            LOW - 0.6,
            1.2 + 2.6 * odd(i + 760),
        );
    }
    match phase {
        "canoe" => {
            s.placed(Vec2::new(-46., 62.), 0.2, |s| {
                super::super::moana::canoe(s, 11., LOW, false);
                folk(s, &[(-3., 0.), (-1., 0.), (1.4, 0.), (3.2, 0.)], LOW + 0.3);
            });
        }
        "hermit" => {
            // Donald Sutherland, who said this was a city. It was him and a dog.
            s.block([92, 122, 78], [84., 36., 60., 22.], -4., 1.6);
            for (x, z) in [(70., 34.), (84., 33.), (98., 35.)] {
                s.block([148, 122, 92], [x, z, 6., 4.6], 1.4, 4.2);
                s.ridged([168, 146, 104], [x, z, 7.2, 6.4], 4.1, 2.);
                s.block(DARK, [x, z + 2.32, 1.1, 0.08], 1.7, 3.6);
            }
            folk(s, &[(77., 40.)], 1.6);
            s.block([72, 60, 52], [79., 40.6, 0.8, 0.3], 1.8, 2.2);
            s.placed(Vec2::new(60., 54.), 0.4, |s| {
                let hull = [
                    (-2.6, -0.7),
                    (1.6, -0.7),
                    (2.8, 0.),
                    (1.6, 0.7),
                    (-2.6, 0.7),
                ]
                .map(|(x, z)| Vec2::new(x, z));
                s.polygon(OAK, &hull, LOW - 0.1, LOW + 0.7);
            });
        }
        "boats" => {
            ship(s, Vec2::new(-12., 64.), 0.35, 1.);
            ship(s, Vec2::new(-84., 86.), 2.9, 0.8);
            for (i, x) in [44., 48., 53.].into_iter().enumerate() {
                s.placed(Vec2::new(x, 58. + 3. * i as f32), 0.5, |s| {
                    let c = [[226, 92, 52], [232, 186, 60], [88, 152, 96]][i];
                    let hull = [(-2.3, 0.), (0., 0.34), (2.3, 0.), (0., -0.34)]
                        .map(|(x, z)| Vec2::new(x, z));
                    s.polygon(c, &hull, LOW - 0.1, LOW + 0.35);
                });
                folk(s, &[(x, 58. + 3. * i as f32)], LOW - 0.4);
            }
        }
        _ => {}
    }
}

/// A boat for looking up from. They go right in under the water, and everybody screams, and then they buy
/// a cup of tea.
fn ship(s: &mut Site, p: Vec2, turn: f32, k: f32) {
    s.placed(p, turn, |s| {
        let hull = [(-13., -3.6), (8., -3.6), (15., 0.), (8., 3.6), (-13., 3.6)]
            .map(|(x, z)| k * Vec2::new(x, z));
        s.polygon([40, 62, 92], &hull, LOW - 0.6, LOW + 1.6 * k);
        s.polygon([236, 236, 232], &hull, LOW + 1.5 * k, LOW + 2.6 * k);
        s.block(
            [236, 236, 232],
            [-2. * k, 0., 19. * k, 6. * k],
            LOW + 2.4 * k,
            LOW + 5.4 * k,
        );
        s.block(
            [70, 92, 108],
            [-2. * k, 0., 18. * k, 6.12 * k],
            LOW + 3.4 * k,
            LOW + 4.6 * k,
        );
        s.block(
            [236, 236, 232],
            [3. * k, 0., 6. * k, 5. * k],
            LOW + 5.3 * k,
            LOW + 7.8 * k,
        );
        s.block(
            [70, 92, 108],
            [3.1 * k, 0., 6. * k, 5.1 * k],
            LOW + 6.2 * k,
            LOW + 7.2 * k,
        );
        s.rod(
            [206, 206, 202],
            Vec3::new(2. * k, LOW + 7.7 * k, 0.),
            Vec3::new(2. * k, LOW + 11. * k, 0.),
            0.12,
        );
        folk(
            s,
            &[(-9. * k, -1.), (-7. * k, 1.), (-5. * k, 0.), (-3. * k, 1.4)],
            LOW + 5.4 * k,
        );
    });
}

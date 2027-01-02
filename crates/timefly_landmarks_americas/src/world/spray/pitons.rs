//! The two Pitons of Saint Lucia, straight up out of the sea. Each is the plug out of the middle of a
//! volcano. The map has them as a bump, so here they are at the size they really are.
use super::*;

const BUSH: Colour = [70, 112, 62];
const STONE: Colour = [128, 118, 106];

pub(super) fn peak(s: &mut Site, little: bool) {
    let phase = s.phase.unwrap_or("listed");
    let [high, long, wide] = if little {
        [743., 520., 430.]
    } else {
        [798., 780., 690.]
    };
    let ring = |k: f32, seed: usize| -> Vec<Vec2> {
        shore([k * long, k * wide], seed + if little { 0 } else { 100 })
    };
    // How wide it is all the way up: the little one's a tooth and the big one's a loaf.
    let shape: [(f32, f32); 8] = if little {
        [
            (1., -0.05),
            (0.86, 0.06),
            (0.66, 0.2),
            (0.5, 0.38),
            (0.38, 0.57),
            (0.27, 0.76),
            (0.16, 0.91),
            (0.03, 1.),
        ]
    } else {
        [
            (1., -0.05),
            (0.84, 0.08),
            (0.68, 0.26),
            (0.55, 0.46),
            (0.43, 0.65),
            (0.32, 0.82),
            (0.19, 0.94),
            (0.05, 1.),
        ]
    };
    let rings: Vec<(Vec<Vec2>, f32)> = shape
        .into_iter()
        .enumerate()
        .map(|(i, (k, y))| (ring(k, 7 * i), y * high))
        .collect();
    let bare = if little { STONE } else { tone(BUSH, 12) };
    s.crag(
        &[
            tone(BUSH, 10),
            BUSH,
            tone(BUSH, 8),
            bare,
            BUSH,
            bare,
            tone(BUSH, 10),
        ],
        &rings,
        34.,
        0.035,
    );
    // Trees, as far up as a tree can hold on.
    for i in 0..s.steps(420, 190, 60) {
        let t = (0.03 + 0.93 * odd(i)) * 0.97;
        let w = shape.windows(2).find(|w| w[1].1 >= t).map_or(0.1, |w| {
            w[0].0 + (w[1].0 - w[0].0) * (t - w[0].1) / (w[1].1 - w[0].1)
        });
        let v = Vec2::from_angle(TAU * odd(i + 1000));
        let p = 0.93 * w * v * Vec2::new(long, wide);
        s.boulder(
            tone(BUSH, 9 * (i as i32 % 4) - 8),
            p,
            t * high,
            9. + 9. * odd(i + 2000),
        );
    }
    match (phase, little) {
        ("climbed", true) => {
            flag(s, high);
            folk(s, &[(1.6, 0.)], high - 0.5);
        }
        ("listed", true) => rope(s, &shape, [long, wide], high),
        ("hiding", false) => {
            // Two huts, a long way up, that aren't here. You didn't see them.
            for (x, z) in [(150., 226.), (168., 214.)] {
                let p = Vec2::new(x, z);
                s.block(tone(BUSH, -6), [p.x, p.y, 16., 14.], 300., 366.);
                hut(s, [p.x, p.y, 7., 5.], 366., 2.4);
            }
            folk(s, &[(158., 226.), (161., 219.)], 366.);
        }
        ("listed", false) => {
            flag(s, high);
            folk(s, &[(3., 1.), (5., -1.), (2., -3.), (6., 2.)], high - 0.5);
        }
        _ => {}
    }
}

/// Something to say you've been.
fn flag(s: &mut Site, y: f32) {
    s.rod(
        OAK,
        Vec3::new(0., y - 2., 0.),
        Vec3::new(0., y + 5., 0.),
        0.12,
    );
    s.m.flags.push(timefly_landmarks_kit::flags::Flag::new(
        Vec3::new(0., y + 4.9, 0.),
        2.2,
        1.5,
        0.13,
        timefly_landmarks_kit::flags::Pattern::Solid([112, 186, 226]),
    ));
}

/// The way up, which is mostly somebody else's rope.
fn rope(s: &mut Site, shape: &[(f32, f32)], [long, wide]: [f32; 2], high: f32) {
    let v = Vec2::from_angle(0.9);
    for w in shape.windows(2).skip(2) {
        let on = |(k, y): (f32, f32)| point(1.03 * k * v * Vec2::new(long, wide), y * high + 2.);
        s.rod([232, 196, 92], on(w[0]), on(w[1]), 0.5);
    }
}

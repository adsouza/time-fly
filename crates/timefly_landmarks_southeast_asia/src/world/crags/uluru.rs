//! Uluru, at its real size: one stone, three and a half kilometres long. `+x` is east. No place on it is
//! named or marked here, because the people whose it is have asked for that.
use super::*;

const ROCK: Colour = [190, 98, 62];

pub(super) fn rock(s: &mut Site) {
    let phase = s.phase.unwrap_or("shut");
    // The outline, once round, and then up. It's got steep sides and a long flat back.
    let edge = [
        (1640., 40.),
        (1500., 330.),
        (1120., 560.),
        (640., 640.),
        (180., 780.),
        (-260., 720.),
        (-620., 900.),
        (-1080., 860.),
        (-1430., 560.),
        (-1620., 160.),
        (-1540., -260.),
        (-1230., -560.),
        (-860., -520.),
        (-420., -700.),
        (90., -610.),
        (520., -700.),
        (960., -520.),
        (1380., -290.),
    ]
    .map(|(x, z)| Vec2::new(x, z));
    let ring = |k: f32| -> Vec<Vec2> { edge.iter().map(|p| k * *p).collect() };
    s.crag(
        &[
            tone(ROCK, -14),
            ROCK,
            tone(ROCK, 8),
            ROCK,
            tone(ROCK, 12),
            tone(ROCK, 6),
        ],
        &[
            (ring(1.), -6.),
            (ring(0.975), 90.),
            (ring(0.94), 190.),
            (ring(0.87), 276.),
            (ring(0.72), 322.),
            (ring(0.36), 344.),
            (ring(0.05), 348.),
        ],
        90.,
        0.016,
    );
    streaks(s, &edge);
    // Desert oaks and round grass all the way along the bottom, where the water runs off.
    for i in 0..s.steps(240, 110, 40) {
        let t = 18. * odd(i);
        let k = t as usize % 18;
        let p = edge[k].lerp(edge[(k + 1) % 18], t.fract()) * (1.04 + 0.09 * odd(i + 300));
        let r = 3. + 4. * odd(i + 600);
        s.boulder(
            tone([112, 122, 72], 12 * (i as i32 % 3) - 10),
            p,
            0.6 * r,
            r,
        );
    }
    match phase {
        "chain" => {
            let foot = Vec3::new(-1575., 6., -30.);
            let top = Vec3::new(-1180., 316., -20.);
            let n = s.steps(26, 13, 6);
            for i in 0..=n {
                let t = i as f32 / n as f32;
                let p = foot.lerp(top, t) + Vec3::Y * (6. + 60. * (PI * t).sin() * 0.7);
                s.rod([128, 126, 122], p - Vec3::Y * 9., p + Vec3::Y * 1.2, 0.3);
            }
            folk(
                s,
                &[
                    (-1640., -20.),
                    (-1646., -16.),
                    (-1652., -26.),
                    (-1638., -30.),
                ],
                0.,
            );
        }
        "shut" => {
            // Everybody goes round it now. It takes three hours, and there's a tap.
            folk(
                s,
                &[(-1700., 40.), (-1704., 44.), (-1690., 160.), (-1660., 320.)],
                0.,
            );
        }
        _ => {}
    }
}

/// Black stripes down the sides, where it's a waterfall about twice a year.
fn streaks(s: &mut Site, edge: &[Vec2]) {
    let n = s.steps(46, 24, 10);
    for i in 0..n {
        let t = 18. * (i as f32 + 0.7 * odd(i + 70)) / n as f32;
        let k = t as usize % 18;
        let p = edge[k].lerp(edge[(k + 1) % 18], t.fract());
        let across = (edge[(k + 1) % 18] - edge[k]).normalize() * (5. + 9. * odd(i + 90));
        let on = |f: f32, y: f32| point(1.012 * f * p, y);
        let line = [
            on(1.004, 0.),
            on(0.985, 90.),
            on(0.952, 190.),
            on(0.885, 276.),
        ];
        for w in line.windows(2) {
            let v = point(across, 0.);
            let ring = [w[0] - v, w[0] + v, w[1] + 0.6 * v, w[1] - 0.6 * v];
            face(s.m.part([112, 66, 52]), &ring, point(p, 200.));
        }
    }
}

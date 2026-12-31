//! The Jade Maiden, at the second bend of the Nine-Bend River. She's a hill with her hair up. `+z` is the
//! river, and `+x` is downstream.
use super::*;

const PINK: Colour = [196, 158, 138];
const WATER: Colour = [84, 128, 118];

pub(super) fn maiden(s: &mut Site) {
    let phase = s.phase.unwrap_or("rafts");
    s.block([206, 196, 170], [0., 58., 230., 16.], 0., LOW);
    s.block(WATER, [0., 92., 230., 56.], -1., LOW - 0.02);
    s.crag(
        &[LEAF, tone(LEAF, 8), tone(LEAF, -6)],
        &[
            (ring([96., 52.], 1., 2), -4.),
            (ring([66., 34.], 1., 7), 12.),
            (ring([40., 20.], 1., 12), 20.),
        ],
        8.,
        0.04,
    );
    // Her, and two sisters who are a bit behind.
    for (i, (x, z, half, h, waist)) in [
        (6., 4., [21., 17.], 112., 0.94),
        (-26., -6., [15., 14.], 82., 0.86),
        (-50., -14., [12., 12.], 54., 0.8),
    ]
    .into_iter()
    .enumerate()
    {
        tower(
            s,
            tone(PINK, -7 * i as i32),
            Vec2::new(x, z),
            half,
            h,
            waist,
            47 * i + 3,
        );
    }
    if s.near() {
        for i in 0..11 {
            let x = -9. + 2.9 * i as f32;
            let z = 21.4 - 0.016 * (x - 6.).powi(2);
            s.rod(
                tone(PINK, -34),
                Vec3::new(x, 14., z),
                Vec3::new(x + 0.4, 96. - 8. * odd(i), z - 1.6),
                0.24,
            );
        }
    }
    for i in 0..s.steps(40, 22, 9) {
        let x = -108. + 216. * odd(i + 300);
        s.tree(
            Vec2::new(x, 38. + 10. * odd(i + 400)),
            0.2,
            8. + 6. * odd(i + 500),
        );
    }
    match phase {
        "coffins" => {
            // Boats for people who'd finished with rivers, put up in a crack where nobody could borrow them.
            for (x, y) in [(-31., 46.), (-24., 40.), (-28., 34.)] {
                s.block(SHADE, [x, 7., 6.4, 3.], y - 0.6, y + 2.4);
                s.beam(
                    PLANK,
                    Vec3::new(x - 2.6, y + 0.4, 8.8),
                    Vec3::new(x + 2.6, y + 0.4, 8.8),
                    0.5,
                );
            }
            raft(s, Vec2::new(10., 78.), 0.1, 2);
        }
        "songs" => {
            raft(s, Vec2::new(24., 84.), -0.2, 3);
            s.placed(Vec2::new(66., 44.), -0.4, |s| {
                s.hall(TEMPLE, [0., 0., 14., 8.], LOW, 3, [3.6, 3.])
            });
            folk(s, &[(60., 54.), (62., 55.), (58., 56.)], LOW);
        }
        _ => {
            for (i, x) in [-84., -44., -4., 38., 82.].into_iter().enumerate() {
                raft(
                    s,
                    Vec2::new(x, 78. + 24. * odd(i + 8)),
                    0.3 * odd(i) - 0.1,
                    6,
                );
            }
        }
    }
}

/// Eight bamboos tied together, some chairs, and a person with a pole who knows all the jokes.
fn raft(s: &mut Site, p: Vec2, turn: f32, n: usize) {
    s.placed(p, turn, |s| {
        for i in 0..s.steps(8, 5, 2) {
            let k = s.steps(8, 5, 2) as f32;
            let z = 2.2 * ((i as f32 + 0.5) / k - 0.5);
            let r = 1.1 / k;
            s.rod(
                [176, 168, 104],
                Vec3::new(-4.6, LOW + 0.1, z),
                Vec3::new(4., LOW + 0.1, z),
                r,
            );
            s.rod(
                [176, 168, 104],
                Vec3::new(4., LOW + 0.1, z),
                Vec3::new(5.2, LOW + 0.6, z),
                r,
            );
        }
        let all: Vec<(f32, f32)> = (0..n)
            .map(|i| match i {
                0 => (3.6, 0.),
                i => (
                    2.2 - 1.6 * ((i - 1) / 2) as f32,
                    if i.is_multiple_of(2) { 0.5 } else { -0.5 },
                ),
            })
            .collect();
        folk(s, &all, LOW + 0.2);
        s.rod(
            BARK,
            Vec3::new(3.7, LOW - 0.6, 0.9),
            Vec3::new(3.4, LOW + 4.2, 0.3),
            0.05,
        );
    });
}

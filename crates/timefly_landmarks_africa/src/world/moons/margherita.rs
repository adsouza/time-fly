//! Margherita, 5,109 m, twenty-six miles from the equator, with ice on it. `+x` is the way the ice comes down.
use super::*;

const ROCK: Colour = [112, 102, 96];
const ICE: Colour = [226, 236, 242];
const BLUE: Colour = [152, 194, 216];
/// How far the summit stands over the ice at its foot.
const HIGH: f32 = 128.;

pub(super) fn peak(s: &mut Site) {
    let phase = s.phase.unwrap_or("little");
    // How much ice there is, from all of it down.
    let ice: f32 = match phase {
        "deep" | "duke" => 1.,
        "less" => 0.62,
        _ => 0.26,
    };
    s.crag(
        &[tone(ROCK, -10), ROCK, tone(ROCK, 10), tone(ROCK, -6), ROCK],
        &[
            (ring([150., 116.], 3), -8.),
            (ring([118., 84.], 7), 26.),
            (ring([82., 52.], 11), 66.),
            (ring([48., 26.], 15), 104.),
            (ring([20., 9.], 19), HIGH - 4.),
        ],
        13.,
        0.09,
    );
    s.boulder(ROCK, Vec2::ZERO, HIGH - 5., 5.9);
    // The other tops on the ridge: Alexandra, and one that never gets introduced.
    for (i, (x, z, r, h)) in [
        (-84., 14., 24., 96.),
        (-46., -22., 18., 106.),
        (62., 30., 16., 74.),
    ]
    .into_iter()
    .enumerate()
    {
        s.placed(Vec2::new(x, z), 0., |s| {
            s.crag(
                &[tone(ROCK, -14), tone(ROCK, 6), ROCK],
                &[
                    (ring([1.5 * r, 1.3 * r], 30 * i), 10.),
                    (ring([r, 0.8 * r], 30 * i + 9), 0.66 * h),
                    (ring([0.3 * r, 0.24 * r], 30 * i + 18), h),
                ],
                7.,
                0.1,
            );
        });
    }
    glacier(s, ice);
    if ice > 0.5 {
        cornices(s, ice);
    }
    match phase {
        "duke" => {
            // The duke, two guides and a porter, on one rope. They'd named every bump by teatime.
            let way = [(96., 27.), (92., 29.), (88., 31.), (84., 33.)];
            for (i, &(x, y)) in way.iter().enumerate() {
                folk(s, &[(x, 4. + 0.8 * i as f32)], y + 3.4);
            }
            flag(s, [214, 70, 58]);
        }
        "less" => flag(s, [232, 196, 72]),
        "little" => {
            // A sign to say you're there. It's been moved, because what it was standing on went.
            for z in [-0.9, 0.9] {
                s.block([96, 74, 58], [3., z, 0.16, 0.16], HIGH - 1.2, HIGH + 1.6);
            }
            s.block([72, 126, 84], [3., 0., 0.12, 2.4], HIGH + 0.2, HIGH + 1.5);
            // Ladders, over the part where you used to just walk up the snow.
            for z in [-0.4, 0.4] {
                s.rod(
                    [196, 196, 192],
                    Vec3::new(56., 60., 6. + z),
                    Vec3::new(46., 88., 4. + z),
                    0.12,
                );
            }
        }
        _ => {}
    }
    if !matches!(phase, "duke" | "less" | "little") {
        // Lobelias, which are what lettuces would be if nobody stopped them.
        for i in 0..s.steps(12, 6, 0) {
            let p = Vec2::new(118. + 14. * odd(i), -40. + 80. * odd(i + 20));
            s.post(
                [122, 142, 108],
                p,
                &[(0.8, 6.), (0.5, 9.), (0., 13. + 3. * odd(i))],
                6,
            );
        }
    }
}

/// The ice on the slope at `+x`: steps of it, broken into blocks, that stop sooner the less there is.
fn glacier(s: &mut Site, much: f32) {
    let rows = s.steps(12, 9, 6);
    let lanes = s.steps(12, 8, 5);
    for i in 0..rows {
        let t = i as f32 / rows as f32;
        // From the top down.
        if t > 0.18 + 0.86 * much {
            break;
        }
        let x = 26. + 112. * t;
        let y = 108. - 100. * t.powf(0.82);
        let half = (12. + 56. * t) * (0.45 + 0.55 * much);
        for k in 0..lanes {
            let u = (k as f32 + 0.5) / lanes as f32 - 0.5;
            let q = i * 17 + k;
            let z = 6. + 2. * half * u;
            let thick = (10. + 9. * odd(q)) * (0.4 + 0.6 * much);
            let [l, w] = [112. / rows as f32 + 2., 2. * half / lanes as f32 + 1.2];
            s.taper(
                if q.is_multiple_of(5) {
                    BLUE
                } else {
                    tone(ICE, 6 * (q as i32 % 3) - 8)
                },
                [x, z, l, w],
                0.3 * y - 5.,
                y + thick - 5.,
                [0.8 * l, 0.8 * w],
            );
        }
    }
}

/// Ice that hangs over the ridge like a hat that's too big, with teeth.
fn cornices(s: &mut Site, much: f32) {
    let n = s.steps(14, 9, 6);
    for i in 0..n {
        let t = i as f32 / (n - 1) as f32;
        let x = -58. + 76. * t;
        let y = 92. + 30. * t - 5. * (PI * t).sin();
        let r = (7. + 4. * odd(i + 700)) * (0.5 + 0.5 * much);
        let z = 4. + 6. * odd(i + 720);
        s.boulder(tone(ICE, 5 * (i as i32 % 3) - 6), Vec2::new(x, z), y, r);
        if s.near() {
            for k in 0..3 {
                let p = Vec2::new(x - 2. + 2. * k as f32, z + 0.8 * r);
                let l = 3. + 5. * odd(i * 3 + k + 740);
                s.post(BLUE, p, &[(0., y - l), (0.6, y + 0.3)], 5);
            }
        }
    }
}

fn flag(s: &mut Site, c: Colour) {
    s.rod(
        [96, 74, 58],
        Vec3::new(1.4, HIGH - 0.8, 0.),
        Vec3::new(1.4, HIGH + 2.6, 0.),
        0.07,
    );
    let part = s.m.part(c);
    let q = [
        Vec3::new(1.4, HIGH + 2.5, 0.),
        Vec3::new(2.9, HIGH + 2.4, 0.2),
        Vec3::new(2.9, HIGH + 1.5, 0.2),
        Vec3::new(1.4, HIGH + 1.6, 0.),
    ];
    face(part, &q, Vec3::Z);
    face(part, &[q[3], q[2], q[1], q[0]], Vec3::NEG_Z);
}

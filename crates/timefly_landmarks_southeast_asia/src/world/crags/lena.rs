//! The Lena Pillars, standing in a row on the bank as if they're waiting for a boat. `+z` is the river.
use super::*;

const LIME: Colour = [190, 164, 132];
const RUST: Colour = [168, 122, 92];
const LARCH: Colour = [96, 118, 76];
const RIVER: Colour = [92, 122, 136];

pub(super) fn pillars(s: &mut Site) {
    let phase = s.phase.unwrap_or("boats");
    s.block([204, 196, 172], [0., 74., 940., 46.], 0., LOW);
    s.block(RIVER, [0., 136., 940., 82.], -2., LOW - 0.02);
    // The slope behind, that they're the front of.
    let n = 12;
    for i in 0..n {
        let x = -430. + 860. * i as f32 / (n - 1) as f32;
        s.taper(
            tone(LARCH, 8 * (i % 2) - 4),
            [x, -34., 96., 190.],
            0.,
            104. + 36. * odd(i as usize + 7),
            [90., 60.],
        );
    }
    let m = s.steps(64, 40, 22);
    for i in 0..m {
        let t = (i as f32 + 0.6 * odd(i)) / m as f32;
        let x = -455. + 910. * t;
        let row = i % 3;
        let z = 34. - 24. * row as f32 + 10. * odd(i + 40);
        let high = 92. + 34. * row as f32 + 46. * odd(i + 80);
        pillar(s, Vec2::new(x, z), 6.5 + 5. * odd(i + 120), high, i);
    }
    for i in 0..s.steps(150, 70, 24) {
        let p = Vec2::new(-460. + 920. * odd(i + 300), 46. - 130. * odd(i + 500));
        let y = if p.y > 32. {
            0.
        } else {
            (1.5 * (58. - p.y)).min(106.)
        };
        larch(s, p, y - 2., 13. + 8. * odd(i + 700));
    }
    match phase {
        "raft" => {
            s.placed(Vec2::new(40., 116.), 0.1, |s| canoe(s, 7., LOW, false));
            s.placed(Vec2::new(62., 122.), 0.2, |s| canoe(s, 7., LOW, false));
            folk(s, &[(36., 86.), (38., 88.), (30., 84.)], LOW);
            s.post(
                [176, 148, 112],
                Vec2::new(20., 80.),
                &[(2.4, 0.4), (0.1, 4.4)],
                8,
            );
        }
        "boats" => {
            ship(s, Vec2::new(-60., 138.));
            let way = [(-40., 92.), (-30., 60.), (0., 40.), (30., 20.)];
            for (i, w) in way.windows(2).enumerate() {
                let [a, b] = [w[0], w[1]].map(|(x, z)| Vec2::new(x, z));
                let y = |i: usize| [1., 6., 44., 74.][i];
                s.rod(
                    [186, 158, 118],
                    point(a, y(i) + 1.4),
                    point(b, y(i + 1) + 1.4),
                    0.7,
                );
            }
            folk(
                s,
                &[(-42., 94.), (-44., 92.), (-50., 90.), (-38., 96.)],
                LOW,
            );
        }
        _ => {}
    }
}

/// Shelves of old sea floor, one on another, and not very carefully.
fn pillar(s: &mut Site, p: Vec2, r: f32, high: f32, seed: usize) {
    let k = s.steps(7, 5, 3);
    let n = s.steps(8, 6, 5);
    let mut line = vec![(1.5 * r, -2.)];
    for b in 1..=k {
        let t = b as f32 / k as f32;
        let w = r * (1.24 - 0.62 * t) * (0.86 + 0.3 * odd(seed * 11 + b));
        line.push((w, t * high - 0.05 * high));
        line.push((0.86 * w, t * high));
    }
    s.post(
        if seed.is_multiple_of(3) {
            RUST
        } else {
            tone(LIME, 10 * (seed as i32 % 2))
        },
        p,
        &line,
        n,
    );
}

fn larch(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    s.post(
        LARCH,
        p,
        &[
            (0.03 * h, lo),
            (0.03 * h, lo + 0.2 * h),
            (0.17 * h, lo + 0.24 * h),
            (0., lo + h),
        ],
        s.steps(6, 5, 4),
    );
}

/// A white boat with a restaurant in, from Yakutsk. It takes all night and there's a piano.
fn ship(s: &mut Site, p: Vec2) {
    s.placed(p, 0., |s| {
        let hull = |k: f32| {
            [(-38., -5.), (30., -5.), (42., 0.), (30., 5.), (-38., 5.)]
                .map(|(x, z)| k * Vec2::new(x, z))
        };
        s.polygon([232, 230, 222], &hull(1.), 0., 3.6);
        s.polygon([62, 92, 140], &hull(1.01), 0.4, 1.3);
        s.block([232, 230, 222], [-6., 0., 56., 8.4], 3.5, 6.2);
        s.block([232, 230, 222], [-6., 0., 48., 7.4], 6.1, 8.8);
        s.block([232, 230, 222], [14., 0., 9., 6.], 8.7, 11.);
        for (y, l) in [(4.4, 54.), (7., 46.)] {
            let w = if y < 5. { 8.5 } else { 7.5 };
            s.block([64, 84, 98], [-6., 0., l, w], y, y + 1.);
        }
        s.block([176, 62, 52], [-14., 0., 5., 3.], 8.7, 12.);
    });
}

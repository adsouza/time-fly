//! Ħal Saflieni on Malta: rooms cut deep into the rock for the dead, which nobody can see from above. What
//! stood over them is lost; here is a ring of great stones round the way down, and the museum of today.
use super::*;

const LIMESTONE: Colour = [222, 200, 154];
const WORN: Colour = [196, 176, 136];
const OCHRE: Colour = [168, 74, 52];

pub(super) fn hypogeum(s: &mut Site) {
    match s.phase.unwrap_or("now") {
        "shrine" => shrine(s, true),
        "lost" => shrine(s, false),
        _ => museum(s),
    }
}

/// A ring of tall stones with a gate of three, and steps that go down into the dark.
fn shrine(s: &mut Site, whole: bool) {
    s.block(DUST, [0., 0., 44., 44.], 0., 0.62);
    s.with_finish(Finish::Stone, |s| {
        let n = 18;
        for i in 0..n {
            let v = Vec2::from_angle(std::f32::consts::TAU * (i as f32 + 0.5) / n as f32);
            if v.x < -0.93 || (!whole && i % 3 != 0) {
                continue;
            }
            let high = if whole {
                3.6 + 0.5 * (i % 3) as f32
            } else {
                1. + 0.4 * (i % 4) as f32
            };
            s.placed(v * 11., v.y.atan2(v.x), |s| {
                s.taper(LIMESTONE, [0., 0., 1., 3.2], 0., high, [0.7, 2.8]);
            });
            if whole {
                let w = Vec2::from_angle(std::f32::consts::TAU * (i as f32 + 1.) / n as f32);
                if w.x > -0.93 {
                    s.placed(w * 11., w.y.atan2(w.x), |s| {
                        s.block(WORN, [0., 0., 1.2, 3.9], high - 0.3, high + 0.6);
                    });
                }
            }
        }
    });
    if !whole {
        for i in 0..9 {
            let a = 2.4 * i as f32;
            let p = Vec2::from_angle(a) * (3. + 1.7 * i as f32);
            s.boulder([132, 146, 90], p, 0.4, 0.9 + 0.3 * (i % 3) as f32);
        }
        s.strewn(WORN, [0., 0., 30., 30.], 0.55, 24, 0.8);
        return;
    }
    s.with_finish(Finish::Stone, |s| {
        for z in [-1.7, 1.7] {
            s.taper(LIMESTONE, [-11., z, 1.3, 1.2], 0., 3.8, [1.1, 1.]);
        }
        s.block(LIMESTONE, [-11., 0., 1.6, 5.2], 3.7, 4.7);
        // The stairs, with red walls.
        for z in [-1.9, 1.9] {
            s.block(OCHRE, [0., z, 7.4, 0.6], 0., 1.3);
        }
        s.block(OCHRE, [3.9, 0., 0.6, 4.4], 0., 1.3);
    });
    s.block(DARK, [0.2, 0., 7., 3.2], LOW, LOW + 0.03);
    for i in 0..4 {
        let deep = 1.1 - 0.12 * i as f32;
        s.block(
            WORN,
            [-3.2 + 0.7 * i as f32, 0., 0.5, 3.1],
            LOW,
            LOW + 0.3 * deep,
        );
    }
    for i in 0..9 {
        let p = Vec2::new(-20. + 2.1 * i as f32, 0.9 * (i % 2) as f32 - 0.4);
        if (p.x + 11.).abs() < 1. || p.x > -4. {
            continue;
        }
        s.figure([[206, 190, 160], [186, 150, 112]][i % 2], p, LOW, 1.5);
    }
    for (x, z) in [(6.5, -4.), (6.5, 4.), (-4., 6.)] {
        // Bowls of red earth.
        s.post(
            OCHRE,
            Vec2::new(x, z),
            &[(0.3, LOW), (0.7, LOW + 0.5), (0.05, LOW + 0.52)],
            10,
        );
    }
}

/// The house over it today, in a street of houses.
fn museum(s: &mut Site) {
    s.block(FLAGS, [0., 0., 40., 40.], 0., 0.62);
    s.with_finish(Finish::Stone, |s| {
        s.block(LIMESTONE, [0., 0., 16., 22.], 0., 7.4);
        s.block(LIMESTONE, [-2., 5., 10., 9.], 7.3, 10.4);
    });
    s.block(PALE, [0., 0., 16.5, 22.5], 7.2, 7.7);
    s.block(PALE, [-2., 5., 10.4, 9.4], 10.3, 10.7);
    let front = -8.06;
    s.block([92, 96, 98], [front - 0.8, -3., 1.8, 7.], 3.6, 3.9);
    s.square_pane(PANE, Vec3::new(front, LOW, -3.), Vec2::NEG_X, [5.4, 2.8]);
    // A panel with a spiral, as on the painted ceilings below.
    s.square_pane(PALE, Vec3::new(front, 1.6, 5.4), Vec2::NEG_X, [4.6, 4.6]);
    let mid = Vec3::new(front - 0.1, 3.9, 5.4);
    let n = s.steps(26, 14, 0);
    let on = |i: usize| {
        let t = i as f32 / n.max(1) as f32;
        let v = Vec2::from_angle(15. * t) * (0.2 + 1.7 * t);
        mid + Vec3::new(0., v.y, v.x)
    };
    for i in 0..n {
        s.beam(OCHRE, on(i), on(i + 1), 0.09);
    }
    for z in bays(20., 5) {
        s.square_pane(PANE, Vec3::new(front, 5., z), Vec2::NEG_X, [1.2, 1.5]);
        s.square_pane(PANE, Vec3::new(8.06, 4.6, z), Vec2::X, [1.2, 1.6]);
    }
    for x in [-13., 13.] {
        for z in [-14., 14.] {
            tree(s, Vec2::new(x, z), 5., (x + z) as usize % 3);
        }
    }
}

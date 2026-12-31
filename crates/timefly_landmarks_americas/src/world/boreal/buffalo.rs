//! Head-Smashed-In. A cliff, and people who understood buffalo. `+x` is down.
use super::*;

const HALF: Vec2 = Vec2::new(66., 72.);
const GRASS: Colour = [168, 162, 102];
const SAND: Colour = [196, 170, 128];

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// The top's flat and then it isn't.
fn lie(p: Vec2) -> f32 {
    let edge = 3. * (0.07 * p.y).sin() + 1.2 * (0.19 * p.y + 1.).sin();
    let x = p.x + 8. - edge;
    let top = 17.;
    let foot = 6.4 * (1. - ease(x / 44.));
    let y = if x < 0. {
        top - 0.02 * x
    } else {
        foot + (top - foot) * (1. - ease(x / 3.4))
    };
    let rim = ease((p.x + HALF.x - 1.) / 20.)
        .min(ease((HALF.y - 1. - p.y.abs()) / 18.))
        .min(ease((HALF.x - 1. - p.x) / 4.));
    y * rim
}

pub(super) fn jump(s: &mut Site) {
    let phase = s.phase.unwrap_or("centre");
    s.land(HALF, [66, 60], lie, |p, steep| {
        Some(if steep > 0.95 {
            SAND
        } else if (0.21 * p.x + 0.13 * p.y).sin() + (0.17 * p.y - 0.09 * p.x).sin() > 1.2 {
            [146, 146, 92]
        } else {
            GRASS
        })
    });
    s.heap(HALF, 3., lie);
    match phase {
        "jump" => {
            herd(s);
            lanes(s);
            camp(s);
        }
        "quiet" => lanes(s),
        _ => {
            lanes(s);
            centre(s);
        }
    }
}

fn buffalo(s: &mut Site, at: Vec3, turn: f32, pitch: f32) {
    let v = Vec2::from_angle(turn);
    let along = point(v * pitch.cos(), -pitch.sin());
    let c = [92, 66, 48];
    let b = at + Vec3::Y * 1.3;
    s.beam(c, b - along * 1.2, b + along * 0.2, 1.1);
    s.beam(
        [72, 50, 38],
        b - along * 0.1 + Vec3::Y * 0.2,
        b + along * 1.1 + Vec3::Y * 0.2,
        1.5,
    );
    s.beam(
        [52, 38, 32],
        b + along * 1.,
        b + along * 1.8 - Vec3::Y * 0.35,
        0.8,
    );
    for t in [-0.9, 0.8] {
        for w in [-0.3, 0.3] {
            let q = b + along * t + point(v.perp() * w, -0.4);
            s.beam([52, 38, 32], q, q - Vec3::Y * 1., 0.2);
        }
    }
}

/// They run at the edge, and the ones at the back can't see why the ones at the front have stopped.
fn herd(s: &mut Site) {
    if !s.near() {
        for i in 0..5 {
            let p = Vec2::new(-46. + 7. * i as f32, -3. + 3. * (i % 3) as f32);
            s.block([84, 60, 44], [p.x, p.y, 5., 4.], lie(p), lie(p) + 1.9);
        }
        return;
    }
    for i in 0..26 {
        let p = Vec2::new(-52. + 1.62 * i as f32, 9. * ((0.618 * i as f32) % 1.) - 4.5);
        buffalo(s, point(p, lie(p)), 0.1 * ((i % 5) as f32 - 2.), 0.);
    }
    for (x, y, z, a) in [
        (-6., 15.4, -2., 0.5),
        (-4.6, 12., 3., 0.9),
        (-5., 14.8, 5.4, 0.6),
    ] {
        buffalo(s, Vec3::new(x, y, z), 0., a);
    }
    // Two people dressed as wolves, and one dressed as a calf.
    for (x, z, c) in [
        (-50., 12., [150, 146, 140]),
        (-46., -13., [150, 146, 140]),
        (-14., 9., [168, 118, 78]),
    ] {
        let p = Vec2::new(x, z);
        s.beam(
            c,
            point(p, lie(p) + 0.6),
            point(p + Vec2::new(1.3, 0.), lie(p) + 0.8),
            0.6,
        );
        s.figure([172, 120, 84], p, lie(p), 1.1);
    }
}

/// Rows of little stone heaps, for miles. A buffalo thinks a heap with a branch in is somebody.
fn lanes(s: &mut Site) {
    for side in [-1., 1.] {
        for i in 0..11 {
            let x = -54. + 4.4 * i as f32;
            let p = Vec2::new(x, side * (22. - 1.1 * i as f32));
            s.boulder([152, 144, 134], p, lie(p) - 0.1, 0.8);
        }
    }
}

fn camp(s: &mut Site) {
    for (x, z) in [(46., -40.), (54., -28.), (50., 26.), (42., 38.), (56., 42.)] {
        let p = Vec2::new(x, z);
        let y = lie(p);
        s.post(
            [206, 186, 150],
            p,
            &[(2.7, y - 0.3), (0.3, y + 5.)],
            s.steps(12, 8, 6),
        );
        for k in 0..5 {
            let v = Vec2::from_angle(TAU * k as f32 / 5.);
            s.rod(OAK, point(p, y + 4.6), point(p + 0.7 * v, y + 6.2), 0.07);
        }
        pane(s, DARK, Vec3::new(x - 2.3, y, z), Vec2::NEG_X, [0.9, 1.5]);
    }
    for (x, z) in [(38., 30.), (40., -34.), (44., 32.)] {
        let p = Vec2::new(x, z);
        for a in [-1.6, 1.6] {
            s.rod(
                OAK,
                point(p + Vec2::new(0., a), lie(p)),
                point(p + Vec2::new(0., a), lie(p) + 2.),
                0.08,
            );
        }
        s.beam(
            [150, 74, 60],
            point(p - Vec2::Y * 1.5, lie(p) + 1.7),
            point(p + Vec2::Y * 1.5, lie(p) + 1.7),
            0.4,
        );
    }
    for (x, z) in [
        (20., 4.),
        (24., -3.),
        (30., 12.),
        (36., 28.),
        (42., -30.),
        (18., -8.),
    ] {
        folk(s, &[(x, z)], lie(Vec2::new(x, z)));
    }
}

/// The museum. It's mostly inside the hill, with its windows looking out, like me in a biscuit tin.
fn centre(s: &mut Site) {
    for i in 0..5 {
        let x = 26. - 7. * i as f32;
        let y = 3.4 * (i + 1) as f32;
        let wide = 22. - 2. * i as f32;
        let z = 40. - 1. * i as f32;
        s.block([204, 180, 142], [x - 5., z, 13., wide], 0., y + 0.6);
        s.block(
            [182, 158, 122],
            [x - 5., z, 13.6, wide + 0.6],
            y + 0.2,
            y + 0.7,
        );
        pane(
            s,
            PANE,
            Vec3::new(x + 1.53, y - 2.2, z),
            Vec2::X,
            [wide - 3., 1.7],
        );
    }
    s.block([198, 186, 164], [44., 40., 20., 16.], 0., 0.7);
    folk(s, &[(42., 36.), (43., 37.), (46., 44.), (48., 41.)], 0.7);
}

//! Sun Temple at Konark. The long axis runs east to the detached dance hall.
use super::*;

const KHAKI: Colour = [156, 119, 83];
const CARVING: Colour = [195, 154, 109];
const RECESS: Colour = [91, 72, 56];

fn wheel(s: &mut Site, x: f32, side: f32) {
    let hub = Vec3::new(x, 2.22, side * 15.65);
    let n = s.steps(32, 16, 8);
    for i in 0..n {
        let a = radial(i, n);
        let b = radial(i + 1, n);
        s.rod(
            CARVING,
            hub + (a * 1.58).extend(0.),
            hub + (b * 1.58).extend(0.),
            0.18,
        );
        if s.full() {
            s.rod(
                RECESS,
                hub + (a * 1.29).extend(0.),
                hub + (b * 1.29).extend(0.),
                0.07,
            );
        }
    }
    for i in 0..8 {
        let d = radial(i, 8);
        s.rod(CARVING, hub, hub + (d * 1.5).extend(0.), 0.115);
        if s.full() {
            let p = hub + d.extend(0.);
            s.rod(PALE, p, p + Vec3::Z * side * 0.14, 0.2);
        }
    }
    s.beam(
        KHAKI,
        hub - Vec3::Z * side * 0.3,
        hub + Vec3::Z * side * 0.4,
        0.42,
    );
}

fn spire(s: &mut Site) {
    // Approximate the lost curving tower with successive square courses.
    // The intermediate view retains a broken strip of its western wall.
    let partial = s.phase == Some("fragment");
    let n = if partial { 7 } else { 12 };
    for j in 0..n {
        let t = j as f32;
        let w = 27. - 0.106 * t * t;
        let cap = 27. - 0.106 * (t + 1.).powi(2);
        let y = 5. + t * 4.5;
        if partial {
            s.taper(KHAKI, [-45., 0., 7., w - t], y, y + 4.5, [6., cap - t]);
        } else {
            s.taper(KHAKI, [-34., 0., w, w], y, y + 4.5, [cap, cap]);
            for side in [-1., 1.] {
                s.block(CARVING, [-34., w * 0.5 * side, 6., 2.], y, y + 4.5);
                s.block(CARVING, [-34. + w * 0.5 * side, 0., 2., 6.], y, y + 4.5);
            }
        }
    }
    if !partial {
        s.turn(
            CARVING,
            [-34., 0.],
            &[
                (6., 59.),
                (9., 61.),
                (8., 63.),
                (4., 64.),
                (2., 67.),
                (0., 69.),
            ],
        );
    }
}
pub(super) fn konark(s: &mut Site) {
    s.block(RECESS, [-16., 0., 72., 31.], 0., 4.3);
    s.block(CARVING, [-16., 0., 73., 32.], 4.3, 5.);
    for side in [-1., 1.] {
        for j in 0..12 {
            wheel(s, -48.5 + 5.9 * j as f32, side);
        }
    }
    if s.phase.is_some() {
        spire(s);
    } else {
        for i in -2..=2 {
            let w = i as f32;
            s.taper(
                KHAKI,
                [-34., w * 5., 24., 5.],
                5.,
                10. - w.abs(),
                [19., 4.7],
            );
        }
    }

    // The surviving assembly hall has three banks of sharply projecting eaves.
    s.block(KHAKI, [0., 0., 27., 27.], 5., 17.);
    for i in -4..=4 {
        let x = i as f32 * 2.95;
        for side in [-1., 1.] {
            s.block(CARVING, [x, side * 13.6, 1.25, 1.], 5., 17.);
        }
    }
    s.block(RECESS, [13.55, 0., 0.5, 6.], 5., 15.);
    for i in 0..10 {
        s.block(
            CARVING,
            [20. + i as f32, 0., 1., 10.],
            0.,
            5. - i as f32 * 0.48,
        );
    }
    for j in 0..12 {
        let t = j as f32;
        let w = 30. - 1.46 * t;
        let y = 17. + t * 1.55;
        s.taper(
            if j % 4 == 0 { RECESS } else { KHAKI },
            [0., 0., w, w],
            y,
            y + 1.65,
            [w - 2.4, w - 2.4],
        );
        s.block(CARVING, [0., 0., w + 0.8, w + 0.8], y, y + 0.36);
    }
    s.turn(
        KHAKI,
        [0., 0.],
        &[(5., 35.), (6., 36.), (5., 37.), (2., 38.), (0., 39.)],
    );

    s.block(KHAKI, [45., 0., 24., 24.], 0., 3.);
    s.block(CARVING, [45., 0., 25., 25.], 3., 3.8);
    for z in [-9., -3., 3., 9.] {
        s.colonnade(KHAKI, [45., z, 18.], 3.8, 10., 3, 1.55);
    }
    if s.phase == Some("chariot") {
        s.taper(KHAKI, [45., 0., 25., 25.], 10., 20., [8., 8.]);
    }
}

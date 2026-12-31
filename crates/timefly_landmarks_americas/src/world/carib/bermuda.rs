//! St Peter's at St George's in Bermuda. It's been a church since three years after a ship hit the island,
//! which is how they found it. `+z` is south, where the steps come up from the street.
use super::*;

const WHITE: Colour = [240, 238, 228];
const CEDAR: Colour = [136, 88, 58];

pub(super) fn church(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    if phase == "thatch" {
        s.block([158, 130, 98], [0., 0., 16., 8.], 0., 2.8);
        s.ridged(THATCH, [0., 0., 18., 10.6], 2.4, 4.4);
        pane(s, OAK, Vec3::new(0., 0.1, 4.03), Vec2::Y, [1.6, 2.2]);
        for (x, z) in [(-18., 12.), (18., 14.), (-20., -10.)] {
            hut(s, [x, z, 7., 5.], 0., 2.2);
        }
        cedar(s, Vec2::new(-8., -12.), true);
        folk(s, &[(2., 8.), (3., 9.), (-4., 10.), (10., 12.)], 0.);
        return;
    }
    s.block(WHITE, [0., 0., 22., 15.], 0., 6.);
    roof(s, [0., 0., 23., 16.], 5.9);
    s.block(WHITE, [12.4, 0., 4., 9.], 0., 5.4);
    roof(s, [12.4, 0., 4.6, 10.], 5.3);
    s.block(WHITE, [-12., 0., 3.6, 5.], 0., 4.6);
    roof(s, [-12., 0., 4.2, 6.], 4.5);
    for side in [-1., 1.] {
        for x in [-8., -4.6, 4.6, 8.] {
            s.light(
                CEDAR,
                Vec3::new(x, 1.7, 7.53 * side),
                Vec2::new(0., side),
                [1.8, 3.2],
                false,
            );
            s.light(
                PANE,
                Vec3::new(x, 1.9, 7.6 * side),
                Vec2::new(0., side),
                [1.3, 2.7],
                false,
            );
        }
    }
    let tower = matches!(phase, "tower" | "now");
    if tower {
        s.block(WHITE, [0., 10., 6., 5.6], 0., 13.);
        for y in [6.2, 10., 13.] {
            s.block(tone(WHITE, -14), [0., 10., 6.5, 6.1], y - 0.2, y + 0.2);
        }
        s.merlons(
            WHITE,
            [Vec2::new(-2.8, 12.6), Vec2::new(2.8, 12.6)],
            13.2,
            1.9,
            [1.1, 0.8, 0.4],
        );
        s.merlons(
            WHITE,
            [Vec2::new(-2.8, 7.4), Vec2::new(2.8, 7.4)],
            13.2,
            1.9,
            [1.1, 0.8, 0.4],
        );
        for v in SIDES {
            s.light(
                DARK,
                point(Vec2::new(0., 10.) + Vec2::new(3.03 * v.x, 2.83 * v.y), 10.5),
                v,
                [1.3, 1.9],
                false,
            );
        }
        s.medal(CEDAR, Vec3::new(0., 8.2, 12.84), Vec2::Y, 1.1);
        s.medal(LIME, Vec3::new(0., 8.2, 12.88), Vec2::Y, 0.9);
    } else {
        s.block(WHITE, [0., 9.6, 5., 4.8], 0., 4.6);
        roof(s, [0., 9.6, 5.8, 5.4], 4.5);
    }
    s.light(
        CEDAR,
        Vec3::new(0., 1.6, if tower { 12.84 } else { 12.04 }),
        Vec2::Y,
        [2., 2.8],
        false,
    );
    // Wide steps, wider at the bottom.
    for k in 0..8 {
        let y = 1.6 - 0.2 * k as f32;
        s.block(
            tone(LIME, -8),
            [0., 13.4 + 0.8 * k as f32, 5. + 1.3 * k as f32, 1.6],
            0.,
            y.max(0.62),
        );
    }
    s.block(PAVING, [0., 23., 52., 7.], 0., 0.62);
    graves(s);
    cedar(s, Vec2::new(-7., -13.), phase != "now");
    for (x, z, h) in [(20., -10., 6.), (-22., 10., 7.)] {
        s.tree(Vec2::new(x, z), 0., h);
    }
    folk(
        s,
        &[(-6., 23.), (-5., 24.), (8., 22.), (1.4, 21.6), (-16., -4.)],
        0.62,
    );
}

/// A white roof in steps, to slow the rain down so that you can catch it. There aren't any rivers.
fn roof(s: &mut Site, [x, z, l, w]: [f32; 4], y: f32) {
    let n = s.steps(8, 5, 3);
    for k in 0..n {
        let t = k as f32 / n as f32;
        let h = 0.44 * w;
        s.block(
            WHITE,
            [x, z, l - 0.3 * t, w * (1. - t)],
            y + h * t,
            y + h * (t + 1. / n as f32),
        );
    }
}

/// The people who owned things on one side, and on the other, through the wall, the people they owned.
fn graves(s: &mut Site) {
    for i in 0..5 {
        for j in 0..2 {
            slab(
                s,
                [214, 210, 196],
                Vec2::new(4. + 4.2 * i as f32, -12. - 4. * j as f32),
                2.2,
            );
        }
    }
    s.strip(
        [226, 222, 208],
        [Vec2::new(-15.6, -18.), Vec2::new(-15.6, 17.)],
        [0., 1.4],
        0.5,
    );
    for i in 0..6 {
        s.boulder(
            [176, 168, 150],
            Vec2::new(-19. - 3. * (i % 2) as f32, -14. + 5. * i as f32),
            0.,
            0.5,
        );
    }
}

/// The cedar behind the church. The bell hung in it, before they thought of a tower.
fn cedar(s: &mut Site, p: Vec2, up: bool) {
    if up {
        s.post(CEDAR, p, &[(0.8, 0.), (0.5, 3.), (0.3, 8.)], 7);
        for k in 0..6 {
            let v = Vec2::from_angle(1.1 * k as f32);
            let a = point(p, 3. + 0.8 * k as f32);
            s.rod(CEDAR, a, a + point(3.2 * v, 1.2), 0.15);
            s.boulder([64, 98, 70], p + 3.2 * v, a.y + 0.6, 1.5);
        }
        s.post(
            [150, 116, 66],
            p + Vec2::new(2.2, 0.),
            &[(0.5, 3.), (0.3, 3.7), (0., 3.8)],
            7,
        );
    } else {
        s.beam(
            CEDAR,
            point(p, 0.8),
            point(p + Vec2::new(-9., -3.), 0.9),
            0.5,
        );
        s.boulder(CEDAR, p + Vec2::new(0.8, 0.2), 0., 1.3);
    }
}

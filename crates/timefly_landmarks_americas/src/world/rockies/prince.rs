//! The Prince of Wales Hotel, which is seven floors of wood on a hill where it's always windy. `+z` is the lake.
use super::*;

const BROWN: Colour = [142, 98, 70];
const CREAM: Colour = [232, 222, 196];
const ROOF: Colour = [88, 118, 104];
const GRASS: Colour = [148, 152, 96];

pub(super) fn hotel(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.polygon(GRASS, &shore([72., 50.], 5), 0., LOW);
    middle(s);
    for side in [-1., 1.] {
        arm(s, side);
    }
    let guests = [(-6., 18.), (-2., 20.), (3., 17.), (8., 21.), (-12., 22.)];
    if phase == "new" {
        folk(s, &guests, LOW);
        return;
    }
    s.strip(
        [190, 178, 156],
        [Vec2::new(0., 10.), Vec2::new(0., 42.)],
        [0.3, LOW + 0.07],
        3.,
    );
    folk(
        s,
        &[(0., 26.), (1., 32.), (-14., 22.), (-17., 23.), (12., 25.)],
        LOW + 0.07,
    );
    // A flag, going as hard as it can.
    s.rod(
        OAK,
        Vec3::new(18., 0.6, 21.),
        Vec3::new(18., 11., 21.),
        0.12,
    );
    s.m.flags.push(timefly_landmarks_kit::flags::Flag::new(
        Vec3::new(18., 10.8, 21.),
        3.0,
        1.8,
        0.13,
        timefly_landmarks_kit::flags::Pattern::Solid([198, 58, 50]),
    ));
    bighorn(s, Vec2::new(-34., 28.), 0.8);
}

/// The tall part: a roof that starts at the third floor and just keeps going, with balconies in it.
fn middle(s: &mut Site) {
    s.block([136, 126, 116], [0., 0., 27., 18.6], 0., 1.3);
    s.block(BROWN, [0., 0., 26., 18.], 1.1, 11.4);
    s.block(CREAM, [0., 0., 26.5, 18.5], 4.6, 5.1);
    s.block(CREAM, [0., 0., 26.5, 18.5], 8., 8.5);
    s.taper(ROOF, [0., 0., 31., 21.], 11.2, 27.4, [25., 2.2]);
    // Three tall fronts on each side.
    for v in [-1., 1.] {
        for x in [-8.6, 0., 8.6] {
            let hi = if x == 0. { 22.4 } else { 18.6 };
            s.block(CREAM, [x, v * 5.2, 6.4, 8.8], 11., hi);
            s.gable(ROOF, [x, v * 5.2, 7.8, 10.2], hi - 0.1, 4.4);
            let floors = ((hi - 11.) / 3.6) as usize;
            for f in 0..floors {
                let y = 11.9 + 3.6 * f as f32;
                for dx in [-1.6, 1.6] {
                    sash(
                        s,
                        BROWN,
                        Vec3::new(x + dx, y, v * 9.62),
                        Vec2::Y * v,
                        [1.4, 1.9],
                    );
                }
                s.block(BROWN, [x, v * 10.1, 6.8, 1.1], y - 0.9, y - 0.4);
                if s.near() {
                    s.block(BROWN, [x, v * 10.6, 6.8, 0.1], y - 0.5, y + 0.4);
                }
            }
            for y in [1.7, 5.7, 8.9] {
                for dx in [-1.7, 1.7] {
                    let h = if y < 2. { 2.6 } else { 1.8 };
                    sash(
                        s,
                        CREAM,
                        Vec3::new(x + dx, y, v * 9.04),
                        Vec2::Y * v,
                        [1.8, h],
                    );
                }
            }
        }
    }
    // A small bell tower on the ridge, that has never had a bell.
    s.block(CREAM, [0., 0., 4., 4.], 26., 30.6);
    s.block(BROWN, [0., 0., 4.7, 4.7], 30.3, 30.9);
    s.taper(ROOF, [0., 0., 5.4, 5.4], 30.8, 36., [0.4, 0.4]);
    s.rod(OAK, Vec3::new(0., 35.6, 0.), Vec3::new(0., 37., 0.), 0.14);
    for v in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        s.light(DARK, point(2.03 * v, 27.6), v, [1.8, 2.4], false);
    }
    s.block([124, 112, 104], [-10., 0., 1.8, 2.6], 12., 29.4);
}

/// An arm on each side, five floors, and a lower bit at the end.
fn arm(s: &mut Site, side: f32) {
    for (x, l, w, h, top) in [(20.6, 16., 14., 8.4, 20.), (33.4, 10., 11., 5.2, 13.4)] {
        let x = side * x;
        s.block([136, 126, 116], [x, 0., l + 0.6, w + 0.6], 0., 1.3);
        s.block(BROWN, [x, 0., l, w], 1.1, h);
        s.block(CREAM, [x, 0., l + 0.4, w + 0.4], 4.4, 4.9);
        s.taper(ROOF, [x, 0., l + 2., w + 2.6], h - 0.1, top, [l - 0.5, 1.2]);
        let n = (l / 3.4) as usize;
        for i in 0..n {
            let u = x + l * ((i as f32 + 0.5) / n as f32 - 0.5);
            for v in [-1., 1.] {
                for y in [1.7, 5.4] {
                    if y + 2. < h {
                        let at = Vec3::new(u, y, v * (0.5 * w + 0.04));
                        sash(s, CREAM, at, Vec2::Y * v, [1.5, 1.9]);
                    }
                }
                // Windows in the roof, two rows if there's room.
                let rows = if h > 7. { 2 } else { 1 };
                for f in 0..rows {
                    let t = 0.12 + 0.36 * f as f32;
                    let y = h + t * (top - h);
                    let z = v * (0.5 * w + 1.3) * (1. - t);
                    s.block(CREAM, [u, z - 0.9 * v, 2.2, 2.4], y, y + 2.3);
                    s.gable(ROOF, [u, z - 0.9 * v, 2.7, 3.], y + 2.2, 1.2);
                    let at = Vec3::new(u, y + 0.5, z + 0.32 * v);
                    pane(s, PANE, at, Vec2::Y * v, [1.2, 1.4]);
                }
            }
        }
    }
}

/// A bighorn sheep. It lives here in the winter, and it doesn't pay.
fn bighorn(s: &mut Site, p: Vec2, turn: f32) {
    if !s.near() {
        return;
    }
    let c = [158, 128, 98];
    s.placed(p, turn, |s| {
        s.block(c, [0., 0., 1.3, 0.55], LOW + 0.5, LOW + 1.15);
        for (x, z) in [(-0.5, -0.18), (0.5, -0.18), (0.5, 0.18), (-0.5, 0.18)] {
            s.block(c, [x, z, 0.14, 0.14], LOW - 0.1, LOW + 0.6);
        }
        s.block(c, [0.85, 0., 0.5, 0.3], LOW + 1., LOW + 1.4);
        for z in [-0.25, 0.25] {
            s.beam(
                tone(CREAM, -40),
                Vec3::new(0.7, LOW + 1.4, z - 0.07),
                Vec3::new(0.7, LOW + 1.4, z + 0.07),
                0.24,
            );
        }
    });
}

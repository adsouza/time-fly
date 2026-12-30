//! The horse carriages that wait for passengers along the park's south side, as they have since the
//! 1860s: open victorias with a coachman in a tall hat.
//!
//! They stand in a line along `+z`, toward Fifth Avenue.
use super::figures::{horse, limb, person};
use super::*;

const TYRE: Colour = [40, 38, 38];
const SPOKE: Colour = [196, 60, 50];
const BRASS: Colour = [206, 168, 84];
const SETTS: Colour = [118, 114, 110];
const BLACK: Colour = [40, 40, 46];
const COATS: [Colour; 4] = [[116, 74, 48], [206, 200, 190], [66, 48, 40], [148, 104, 66]];
const BODIES: [Colour; 4] = [[128, 34, 42], [236, 232, 222], [34, 62, 96], [48, 84, 62]];
const SEATS: [Colour; 4] = [[166, 52, 56], [176, 46, 58], [178, 152, 112], [150, 44, 48]];

pub(super) fn carriages(s: &mut Site) {
    let y = GROUND;
    s.with_finish(Finish::Asphalt, |s| {
        s.block(SETTS, [0., 0., 6., 48.], 0., y + 0.05)
    });
    for i in 0..5_usize {
        let at = Vec2::new(0.25 * (i % 2) as f32, -18.4 + 9.2 * i as f32);
        s.placed(at, 0.5 * PI, |s| carriage(s, i));
    }
    // The trough, and one of the drivers by it.
    s.with_finish(Finish::Stone, |s| {
        s.block([176, 170, 158], [-2.5, 23., 0.9, 1.7], 0., y + 0.85);
        s.block([80, 116, 122], [-2.5, 23., 0.6, 1.4], y + 0.85, y + 0.87);
    });
    person(
        s,
        Vec2::new(-2.4, 20.6),
        y + 0.05,
        1.,
        [[52, 52, 60], BLACK],
    );
    person(
        s,
        Vec2::new(-2.4, -14.6),
        y + 0.05,
        0.2,
        [[186, 92, 72], [74, 80, 98]],
    );
    person(
        s,
        Vec2::new(-2.5, -13.8),
        y + 0.05,
        -0.3,
        [[222, 208, 170], [60, 66, 92]],
    );
}

/// A victoria and its horse, which look along `+x`.
fn carriage(s: &mut Site, i: usize) {
    let y = GROUND + 0.05;
    let [body, seat] = [BODIES[i % 4], SEATS[i % 4]];
    for (x, r) in [(-1.9, 0.56), (-0.1, 0.44)] {
        for z in [-0.72, 0.72] {
            wheel(s, Vec3::new(x, y + r, z), r);
        }
        s.rod(
            TYRE,
            Vec3::new(x, y + r, -0.7),
            Vec3::new(x, y + r, 0.7),
            0.04,
        );
    }
    // The low open body, the folded hood behind and the coachman's box before.
    s.taper(body, [-1.2, 0., 1.5, 1.], y + 0.45, y + 0.72, [2., 1.16]);
    for (x, l, hi) in [(-1.95, 0.7, 1.25), (-0.35, 0.5, 1.12)] {
        s.block(body, [x, 0., l, 1.18], y + 0.72, y + hi - 0.2);
        s.block(seat, [x, 0., l - 0.06, 1.08], y + hi - 0.2, y + hi - 0.06);
    }
    s.block(seat, [-2.3, 0., 0.16, 1.12], y + 0.9, y + 1.62);
    limb(
        s,
        &[
            (Vec3::new(-2.75, y + 1.3, 0.), 0.1),
            (Vec3::new(-2.6, y + 1.5, 0.), 0.3),
            (Vec3::new(-2.4, y + 1.72, 0.), 0.12),
        ],
        BLACK,
    );
    s.block(body, [0.2, 0., 0.5, 0.95], y + 0.9, y + 1.4);
    s.block(seat, [0.2, 0., 0.5, 0.9], y + 1.4, y + 1.5);
    s.block(BLACK, [0.72, 0., 0.5, 0.8], y + 0.88, y + 0.94);
    for z in [-0.62, 0.62] {
        s.roundel(
            BRASS,
            [0.5, z],
            &[(0.07, y + 1.2), (0.09, y + 1.38), (0., y + 1.5)],
        );
        s.rod(
            BLACK,
            Vec3::new(0.2, y + 0.8, 0.7 * z),
            Vec3::new(3.5, y + 1., 0.7 * z),
            0.03,
        );
    }
    // The coachman.
    person(s, Vec2::new(0.24, 0.), y + 0.72, 0., [[48, 48, 58], BLACK]);
    let hat = y + 0.72 + 1.7;
    s.roundel(
        BLACK,
        [0.22, 0.],
        &[
            (0.2, hat),
            (0.2, hat + 0.02),
            (0.12, hat + 0.03),
            (0.13, hat + 0.26),
            (0., hat + 0.27),
        ],
    );
    horse(s, Vec2::new(2.75, 0.), y, 1., [COATS[i % 4], BLACK]);
    s.rod(
        BLACK,
        Vec3::new(0.5, y + 1.5, 0.),
        Vec3::new(3.5, y + 1.5, 0.),
        0.012,
    );
    // A plume in the bridle.
    s.roundel(
        SPOKE,
        [3.75, 0.],
        &[(0.03, y + 2.), (0.08, y + 2.16), (0., y + 2.4)],
    );
    s.m.collide(Vec3::new(-1., y + 0.8, 0.), Vec3::new(3.2, 1.6, 1.5));
}

fn wheel(s: &mut Site, hub: Vec3, r: f32) {
    let n = s.steps(14, 8, 6);
    let rim = |i: usize| hub + point(Vec2::ZERO, 0.) + (radial(i, n) * r).extend(0.);
    for i in 0..n {
        s.rod(TYRE, rim(i), rim(i + 1), 0.035);
        if s.near() {
            s.rod(SPOKE, hub, rim(i), 0.018);
        }
    }
}

//! The hospital of Roça Água Izé on São Tomé, a cocoa plantation with its own railway and town: two
//! floors under a pediment at the top of a wide stair. The workers were bound to the place, long after
//! slavery had ended in law. Families live in its rooms now.
//!
//! `+z` is the front, to the north-west.
use super::*;

const WALL: Colour = [222, 200, 158];
const STAINED: Colour = [168, 152, 126];
const TRIM: Colour = [240, 232, 214];
const MOSS: Colour = [96, 112, 72];

const L: f32 = 27.;
const W: f32 = 12.;
const EAVES: f32 = 9.;
const FLOOR: f32 = 1.8;

pub(super) fn hospital(s: &mut Site) {
    let now = s.phase == Some("now");
    let wall = if now { STAINED } else { WALL };
    s.with_finish(Finish::Plaster, |s| {
        s.block(TRIM, [0., 0., L + 0.6, W + 0.6], 0., FLOOR);
        if now {
            // The roof over one wing fell in, and the rooms under it stand open.
            s.block(wall, [-4.5, 0., L - 9., W], FLOOR, EAVES);
            s.room(
                wall,
                [L * 0.5 - 4.5, 0., 9., W],
                0.5,
                [FLOOR, EAVES - 1.2],
                [[0., 0.], [0., 0.], [0., 0.], [0., 0.]],
            );
            s.block(wall, [L * 0.5 - 4.5, 1., 8., 0.4], FLOOR, EAVES - 3.);
        } else {
            s.block(wall, [0., 0., L, W], FLOOR, EAVES);
        }
        let bands = if now { L - 9. } else { L };
        let x = if now { -4.5 } else { 0. };
        s.block(TRIM, [x, 0., bands + 0.4, W + 0.4], 5.2, 5.5);
        s.block(TRIM, [x, 0., bands + 0.7, W + 0.7], EAVES - 0.4, EAVES);
        hip(s, ROOFTILE, [x, 0., bands, W], EAVES, 3.6);
        middle(s, wall);
        windows(s, now);
        stair(s);
        if now {
            overgrown(s);
        }
    });
    for (x, z) in [(-19., 9.), (19., 11.), (-20., -7.), (21., -6.)] {
        palm(s, Vec2::new(x, z), 10. + 3. * spread((x + 30.) as usize));
    }
}

/// The bay in the middle stands forward under a pediment.
fn middle(s: &mut Site, wall: Colour) {
    let z = 0.5 * W + 0.7;
    s.block(TRIM, [0., z, 8.4, 1.6], 0., FLOOR);
    s.block(wall, [0., z, 8., 1.4], FLOOR, EAVES + 0.6);
    s.block(TRIM, [0., z, 8.6, 1.9], EAVES + 0.6, EAVES + 0.95);
    let gable = [Vec2::new(-4.3, 0.), Vec2::new(4.3, 0.), Vec2::new(0., 2.3)];
    s.pierced(wall, Vec3::new(0., EAVES + 0.95, z), Vec2::X, &gable, 1.4);
    s.m.collide(Vec3::new(0., EAVES + 1.7, z), Vec3::new(4., 1.6, 1.4));
    for x in [-3.7, 3.7] {
        s.block(TRIM, [x, z + 0.75, 0.6, 0.2], FLOOR, EAVES + 0.6);
    }
}

fn windows(s: &mut Site, now: bool) {
    let shutter = if now { SHADE } else { [92, 124, 98] };
    for i in 0..8 {
        let x = 3.2 * (i as f32 - 3.5);
        for (side, y, high) in [
            (1., FLOOR + 0.9, 2.1),
            (1., 6., 2.1),
            (-1., FLOOR + 0.9, 2.1),
            (-1., 6., 2.1),
        ] {
            let in_bay = side > 0. && x.abs() < 4.;
            let z = side * 0.5 * W + if in_bay { 1.4 } else { 0. };
            let at = Vec2::new(if in_bay { 0.75 * x } else { x }, z);
            if s.near() {
                s.panel(TRIM, at, Vec2::new(0., side), [1.6, high + 0.4], y - 0.2);
            }
            s.panel(
                shutter,
                at + Vec2::new(0., 0.05 * side),
                Vec2::new(0., side),
                [1.1, high],
                y,
            );
        }
    }
    for side in [-1., 1.] {
        for k in [-3.4, 0., 3.4] {
            for y in [FLOOR + 0.9, 6.] {
                s.panel(
                    shutter,
                    Vec2::new(side * 0.5 * L, k),
                    Vec2::new(side, 0.),
                    [1.1, 2.1],
                    y,
                );
            }
        }
    }
    s.panel(
        SHADE,
        Vec2::new(0., 0.5 * W + 1.45),
        Vec2::Y,
        [1.7, 3.],
        FLOOR,
    );
}

/// The wide stair, with a step at each side for lamps and flower pots.
fn stair(s: &mut Site) {
    let z = 0.5 * W + 1.5;
    s.climb(
        TRIM,
        Vec3::new(0., 0., z + 5.4),
        Vec3::new(0., FLOOR, z),
        6.,
        0.,
    );
    for side in [-1., 1.] {
        for (k, top) in [(0.9, 2.4), (2.9, 1.8), (4.8, 1.2)] {
            s.block(TRIM, [side * 3.4, z + k, 0.7, 1.9], 0., top);
        }
        s.post(
            TRIM,
            Vec2::new(side * 3.4, z + 5.2),
            &[(0.2, 1.2), (0.45, 1.7), (0.4, 1.9)],
            s.steps(10, 6, 4),
        );
    }
}

/// Ferns and young trees on the ledges and out of the broken wing.
fn overgrown(s: &mut Site) {
    for i in 0..s.steps(16, 10, 5) {
        let x = 5.2 + 8. * spread(i * 3);
        let z = -5. + 10. * spread(i * 7);
        let r = 0.6 + 0.8 * spread(i);
        s.post(
            MOSS,
            Vec2::new(x, z),
            &[(0.4 * r, FLOOR), (r, FLOOR + 0.8), (0., FLOOR + 1.7 * r)],
            s.steps(7, 5, 4),
        );
    }
    s.tree(Vec2::new(9.4, -2.), FLOOR, 7.5);
}

//! De Eenhoorn, "the Unicorn", a farm of 1682 on the floor of a lake that windmills had emptied in 1612.
//! House, cows and hay are all under one pyramid of thatch; a town house's gable is stuck on the front
//! for show. The land about it is cut in squares. `+z` is the road.
use super::*;

const THATCH: Colour = [142, 124, 92];
const BOARDS: Colour = [64, 82, 66];
const TRIM: Colour = [232, 226, 208];
const PANE: Colour = [70, 80, 88];
const WATER: Colour = [90, 108, 100];
const RYE: Colour = [122, 148, 80];

pub(super) fn farm(s: &mut Site) {
    ground(s);
    farmhouse(s, true);
    // The long barn behind, of boards.
    s.block(BOARDS, [0., -23., 13., 16.], 0., 3.2);
    s.taper(THATCH, [0., -23., 14.4, 17.], 3., 8.6, [0.3, 12.]);
    if s.phase == Some("now") {
        s.block([176, 180, 178], [27., -26., 13., 24.], 0., 4.);
        s.gabled([120, 126, 128], [27., -26., 24., 13.6], [4., 6.6]);
    }
    for x in [-14.5, 14.5] {
        for k in 0..4 {
            tree(s, Vec2::new(x, 20. - 9. * k as f32), 11., k);
        }
    }
}

/// Meadows between straight ditches, and a ditch all round the yard with one bridge.
fn ground(s: &mut Site) {
    s.block(RYE, [0., 0., 104., 88.], 0., 0.62);
    s.with_finish(Finish::Glass, |s| {
        for x in [-18.5, 18.5, -44., 44.] {
            s.block(WATER, [x, 0., 2.4, 72.], 0., 0.68);
        }
        s.block(WATER, [0., 25., 90.4, 2.6], 0., 0.7);
        s.block(WATER, [0., -36., 90.4, 2.6], 0., 0.7);
    });
    s.block(FLAGS, [0., 31.5, 104., 5.], 0., 0.76);
    s.block(FLAGS, [0., 21., 3., 18.], 0., 1.);
    for side in [-1., 1.] {
        s.rod(
            TRIM,
            Vec3::new(side * 1.5, 1.9, 23.),
            Vec3::new(side * 1.5, 1.9, 27.),
            0.08,
        );
        for z in [23., 27.] {
            s.rod(
                TRIM,
                Vec3::new(side * 1.5, 0.9, z),
                Vec3::new(side * 1.5, 1.95, z),
                0.09,
            );
        }
    }
    for x in 0..s.steps(13, 9, 6) {
        let u = -48. + 8. * x as f32;
        tree(s, Vec2::new(u, 36.), 12., x);
    }
}

fn farmhouse(s: &mut Site, _own: bool) {
    let (w, d) = (18., 18.);
    s.block(BRICK, [0., 4.6, w, 8.8], 0., 3.2);
    s.block(BOARDS, [0., -4.4, w, 9.2], 0., 3.2);
    s.taper(THATCH, [0., 0., w + 1.4, d + 1.4], 3., 15., [1., 1.]);
    // The ridge cap, and the panel of tiles over the front rooms.
    s.block(TILES, [0., 0., 1.4, 1.4], 14.7, 15.5);
    // The show front: a neck of brick with scrolls and a unicorn on the crown.
    s.block(BRICK, [0., 8.4, 5.4, 1.6], 3., 7.8);
    s.block(TRIM, [0., 8.5, 5.8, 1.8], 7.6, 7.9);
    s.block(BRICK, [0., 8.6, 3., 1.2], 7.9, 10.6);
    for side in [-1., 1.] {
        for (u, y) in [(2.1, 8.9), (1.8, 9.6)] {
            s.medal(TRIM, Vec3::new(side * u, y, 9.24), Vec2::Y, 0.5);
        }
    }
    s.taper(TRIM, [0., 8.6, 3.6, 1.5], 10.6, 11.7, [0.2, 1.5]);
    unicorn(s, Vec3::new(0., 11.7, 8.6));
    let z = 9.02;
    for x in [-7.2, -4.7, -2., 2., 4.7, 7.2] {
        s.square_pane(TRIM, Vec3::new(x, 0.9, z), Vec2::Y, [1.5, 2.1]);
        s.square_pane(PANE, Vec3::new(x, 1., z + 0.06), Vec2::Y, [1.2, 1.85]);
    }
    s.square_pane([44, 70, 56], Vec3::new(0., 0.7, z), Vec2::Y, [1.3, 2.4]);
    for (y, w) in [(4.6, 1.2), (8.4, 0.9)] {
        for x in if y < 5. { &[-1.5, 1.5][..] } else { &[0.][..] } {
            s.square_pane(TRIM, Vec3::new(*x, y - 0.1, 9.24), Vec2::Y, [w + 0.3, 1.9]);
            s.square_pane(PANE, Vec3::new(*x, y, 9.3), Vec2::Y, [w, 1.65]);
        }
    }
    // The doors that a loaded hay cart goes through.
    s.square_pane(
        [150, 60, 46],
        Vec3::new(5., 0.66, -9.02),
        Vec2::NEG_Y,
        [3.4, 2.4],
    );
}

fn unicorn(s: &mut Site, at: Vec3) {
    let p = |x: f32, y: f32| at + Vec3::new(x, y, 0.);
    s.beam(TRIM, p(-0.5, 0.75), p(0.4, 0.85), 0.2);
    s.beam(TRIM, p(0.35, 0.8), p(0.6, 1.4), 0.13);
    s.beam(TRIM, p(0.55, 1.4), p(0.85, 1.3), 0.1);
    s.rod(GOLD, p(0.68, 1.45), p(1., 2.), 0.04);
    for x in [-0.45, -0.3, 0.2, 0.35] {
        s.rod(TRIM, p(x, 0.), p(x, 0.75), 0.06);
    }
}

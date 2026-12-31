//! The friary of Huejotzingo, below a volcano. The church looks like a fort. The yard's enormous, because
//! the whole town had to stand in it, and there's a tiny chapel in every corner. `x = 0` is the church's front.
use super::*;

const STONE_TAN: Colour = [198, 170, 134];
const PALE_TAN: Colour = [222, 204, 174];
const RED_WALL: Colour = [178, 96, 72];

pub(super) fn friary(s: &mut Site) {
    let new = s.phase == Some("new");
    church(s, new);
    cloister(s, new);
    s.placed(Vec2::new(0., 16.), 0., |s| yard(s, new));
}

/// The yard, its four chapels and whoever's in it.
fn yard(s: &mut Site, new: bool) {
    // The yard's wall with teeth, and a gate with three arches at the west.
    let c = if new { PALE_TAN } else { STONE_TAN };
    for side in [-1., 1.] {
        let z = 42. * side;
        s.block(c, [-38., z, 78., 1.2], 0., 3.2);
        s.merlons(
            c,
            [Vec2::new(-77., z), Vec2::new(1., z)],
            3.2,
            2.4,
            [1.2, 1., 1.2],
        );
        s.block(c, [-77., 24.6 * side, 1.2, 34.], 0., 3.2);
        s.merlons(
            c,
            [Vec2::new(-77., 8. * side), Vec2::new(-77., 41. * side)],
            3.2,
            2.4,
            [1.2, 1., 1.2],
        );
    }
    for z in [-4., 0., 4.] {
        s.arch_bay(PALE_TAN, [-77., z, 1.6, 3.2], 3., 1.6, 6.);
    }
    for z in [-6., -2., 2., 6.] {
        s.block(PALE_TAN, [-77., z, 1.6, 0.9], 0., 6.);
    }
    s.block(PALE_TAN, [-77., 0., 2., 13.4], 5.9, 6.6);
    for (x, z) in [(-71., -36.), (-71., 36.), (-6., -36.), (-6., 36.)] {
        posa(s, Vec2::new(x, z));
    }
    s.block(PAVING, [-38., 0., 74., 5.], 0., 0.63);
    // The cross in the middle, cut like a tree with its branches off.
    let p = Vec2::new(-40., 0.);
    s.taper(STONE_TAN, [p.x, p.y, 5., 5.], 0., 1.6, [3., 3.]);
    s.beam(PALE_TAN, point(p, 1.5), point(p, 6.4), 0.34);
    s.beam(
        PALE_TAN,
        point(p - 1.5 * Vec2::Y, 5.),
        point(p + 1.5 * Vec2::Y, 5.),
        0.3,
    );
    if new {
        let mut all = vec![];
        for i in 0..36 {
            all.push((
                -12. - 3. * (i / 9) as f32 - 0.6 * (i % 2) as f32,
                -20. + 4.8 * (i % 9) as f32,
            ));
        }
        folk(s, &all, 0.62);
    } else {
        for i in 0..12 {
            let x = -66. + 9. * (i % 6) as f32;
            laurel(
                s,
                Vec2::new(x, if i < 6 { -26. } else { 26. }),
                8. + (i % 3) as f32,
            );
        }
        folk(s, &[(-10., 3.), (-11., 4.), (-34., 6.), (-50., -4.)], 0.63);
    }
}

/// Sixty metres long, one room wide, and with teeth along the top.
fn church(s: &mut Site, new: bool) {
    let c = [33., 0., 66., 17.];
    let wall = if new { LIME } else { PALE_TAN };
    s.block(wall, c, 0., 20.);
    s.block(STONE_TAN, [33., 0., 66.8, 17.8], 19.4, 20.);
    for side in [-1., 1.] {
        let z = 8.2 * side;
        s.merlons(
            STONE_TAN,
            [Vec2::new(0., z), Vec2::new(66., z)],
            20.,
            3.2,
            [1.6, 1., 1.8],
        );
        for i in 0..5 {
            let x = 6. + 13.4 * i as f32;
            s.taper(wall, [x, 10. * side, 2.4, 4.], 0., 17., [2.4, 1.]);
            s.light(
                PANE,
                Vec3::new(x + 6.6, 12., 8.52 * side),
                Vec2::new(0., side),
                [1.6, 4.4],
                false,
            );
        }
    }
    for x in [0.5, 65.5] {
        s.merlons(
            STONE_TAN,
            [Vec2::new(x, -8.), Vec2::new(x, 8.)],
            20.,
            3.2,
            [1.6, 1., 1.8],
        );
    }
    // A plain front with one good door.
    for z in [-8.6, 8.6] {
        s.block(wall, [1.2, z, 4., 4.], 0., 21.4);
        s.post(
            STONE_TAN,
            Vec2::new(1.2, z),
            &[(1.6, 21.3), (1.1, 23.), (0., 24.6)],
            8,
        );
    }
    let out = Vec2::NEG_X;
    s.block(STONE_TAN, [-0.3, 0., 0.8, 8.4], 0., 9.);
    s.light(PALE_TAN, Vec3::new(-0.75, 0.6, 0.), out, [5., 7.2], false);
    s.light(OAK, Vec3::new(-0.8, 0.6, 0.), out, [3.6, 6.], false);
    s.light(STONE_TAN, Vec3::new(-0.05, 11., 0.), out, [3.6, 5.4], false);
    s.light(PANE, Vec3::new(-0.1, 11.4, 0.), out, [2.4, 4.4], false);
    if s.near() {
        for z in [-3.3, 3.3] {
            s.post(
                PALE_TAN,
                Vec2::new(-1., z),
                &[(0.4, 0.6), (0.32, 1.2), (0.3, 8.), (0.5, 8.6)],
                8,
            );
        }
    }
}

/// The friars' house, two floors round a yard, with orange trees.
fn cloister(s: &mut Site, new: bool) {
    let wall = if new { LIME } else { RED_WALL };
    for c in [
        [22., 13.4, 40., 7.],
        [22., 41., 40., 7.],
        [5.5, 27., 7., 34.],
        [38.5, 27., 7., 34.],
    ] {
        s.block(wall, c, 0., 9.);
        cornice(s, PALE_TAN, c, 9.);
    }
    for (v, half) in [
        (Vec2::X, 13.),
        (Vec2::Y, 10.6),
        (Vec2::NEG_X, 13.),
        (Vec2::NEG_Y, 10.6),
    ] {
        for i in 0..5 {
            let q = Vec2::new(22., 27.) + half * v + (4.2 * i as f32 - 8.4) * v.perp();
            for y in [0.6, 5.2] {
                s.light(DARK, point(q - 0.02 * v, y), -v, [2.6, 3.2], false);
            }
        }
    }
    // The porch onto the big yard.
    for z in [15.4, 20.8] {
        s.light(
            PALE_TAN,
            Vec3::new(1.95, 0.6, z),
            Vec2::NEG_X,
            [4.6, 5.8],
            false,
        );
        s.light(DARK, Vec3::new(1.9, 0.6, z), Vec2::NEG_X, [3.8, 5.2], false);
    }
    for (x, z) in [(17., 23.), (27., 23.), (17., 31.), (27., 31.)] {
        laurel(s, Vec2::new(x, z), 4.4);
    }
    s.post(
        PALE_TAN,
        Vec2::new(22., 27.),
        &[(1.8, 0.), (1.8, 1.), (0.3, 1.1), (0.3, 2.4), (0., 2.6)],
        8,
    );
}

/// A corner chapel: one small room with a pointed roof, for the parade to stop at.
fn posa(s: &mut Site, p: Vec2) {
    s.block(PALE_TAN, [p.x, p.y, 6.4, 6.4], 0., 6.);
    cornice(s, STONE_TAN, [p.x, p.y, 6.4, 6.4], 6.);
    s.taper(STONE_TAN, [p.x, p.y, 6.2, 6.2], 6.6, 11., [0.4, 0.4]);
    cross(s, p, 10.9, 1.4);
    let ways = [
        Vec2::new(0., -p.y.signum()),
        Vec2::new(if p.x < -30. { 1. } else { -1. }, 0.),
    ];
    for v in ways {
        s.light(STONE_TAN, point(p + 3.2 * v, 0.6), v, [4., 5.], false);
        s.light(DARK, point(p + 3.26 * v, 0.6), v, [2.8, 4.1], false);
        if s.near() {
            for t in [-1.3, 1.3] {
                s.figure(STONE_TAN, p + 3.3 * v + t * v.perp(), 4.9, 1.);
            }
        }
    }
}

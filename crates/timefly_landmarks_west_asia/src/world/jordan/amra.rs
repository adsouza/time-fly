//! Quseir Amra, a caliph's bath and painted hall in the desert. `+x` runs a little south of east
//! and `+z` toward the throne's alcove in the south; the bath's rooms lie east of the hall and the
//! deep well beyond them.
use super::*;

const LIME: Colour = [206, 178, 136];
const FADED: Colour = [192, 166, 128];
const BLUE: Colour = [70, 98, 128];
const OCHRE: Colour = [184, 128, 70];
const FLESH: Colour = [204, 158, 118];
const BASALT: Colour = [92, 88, 84];
/// The hall, inside.
const HALL: [f32; 4] = [-7.6, -1.4, 7.8, 8.];
const T: f32 = 0.6;

pub(super) fn bath(s: &mut Site) {
    let c = if s.phase == Some("bath") { LIME } else { FADED };
    s.with_finish(Finish::Stone, |s| {
        hall(s, c);
        rooms(s, c);
        well(s, s.phase == Some("bath"));
    });
    match s.phase {
        Some("bath") => {
            for (x, z) in [(-14., -9.), (-15.5, 4.), (20., 9.), (4., -12.)] {
                palm(s, Vec2::new(x, z), 0., 6.);
            }
        }
        Some("empty") => s.strewn(FADED, [0., -2., 40., 26.], 0., s.steps(50, 22, 8), 0.6),
        _ => {
            // A low rail keeps visitors to the path.
            for i in 0..12 {
                let p = Vec2::new(-19. + 2.2 * i as f32, -13.);
                s.beam(TIMBER, point(p, 0.), point(p, 1.), 0.05);
            }
            s.beam(
                TIMBER,
                Vec3::new(-19., 1., -13.),
                Vec3::new(5.2, 1., -13.),
                0.04,
            );
        }
    }
}

fn hall(s: &mut Site, c: Colour) {
    let [x, z, l, w] = HALL;
    let (lo, rise) = (3.4, 1.35);
    s.block(PATCH, [x, z, l, w], 0., 0.64);
    let outer = [x, z, l + 2. * T, w + 2. * T];
    // A door in the north, and the alcove's wide mouth in the south.
    s.room(c, outer, T, [0., lo], [NONE, NONE, [1.5, 3.], [2.4, 3.2]]);
    let bay = l / 3.;
    for i in [-1., 0., 1.] {
        let at = [x + i * bay, z, bay - 0.1, w];
        s.half_round(c, at, [lo, rise], 0.28, true);
    }
    // Two wide arches carry the vaults down the hall's length.
    for side in [-0.5, 0.5] {
        s.placed(Vec2::new(x + side * bay, z), 0.5 * PI, |s| {
            s.bay(
                c,
                Vec2::ZERO,
                0.6,
                [w - 1.2, 3.15, lo + 0.3],
                [1.2, 0.5],
                false,
            );
        });
    }
    paintings(s);
    // The alcove, between two small dark rooms with rounded ends.
    let back = z + 0.5 * w + T;
    s.block(PATCH, [x, back + 1.3, 2.6, 2.6], 0., 0.7);
    s.room(
        c,
        [x, back + 1.3, 3.4, 3.2],
        0.4,
        [0., 2.6],
        [NONE, NONE, [2.4, 2.6], NONE],
    );
    s.half_round(c, [x, back + 1.2, 2.6, 2.6], [2.6, 1.1], 0.25, true);
    for side in [-1., 1.] {
        let u = x + side * 2.95;
        s.block(c, [u, back + 1., 2.4, 2.6], 0., 2.7);
        s.roundel(
            c,
            [u, back + 2.3],
            &[(1.15, 0.), (1.15, 2.7), (0.8, 3.2), (0., 3.4)],
        );
        s.half_round(c, [u, back + 1., 1.9, 2.], [2.7, 0.8], 0.22, true);
    }
}

/// What is left of the paintings: a blue ground, hunters, bathers and a row of kings.
fn paintings(s: &mut Site) {
    if !s.near() {
        return;
    }
    let [x, z, l, w] = HALL;
    for side in [-1., 1.] {
        let u = x + side * (0.5 * l - 0.02);
        s.block(OCHRE, [u, z, 0.05, w - 0.4], 0.7, 1.5);
        s.block(BLUE, [u, z, 0.05, w - 0.4], 1.55, 3.3);
        for i in 0..s.steps(9, 4, 0) {
            let v = z - 3.2 + 6.4 * i as f32 / (s.steps(9, 4, 2) - 1) as f32;
            let h = 1.1 + 0.3 * spread(i * 7 + 3);
            // A standing figure: robe, shoulders and head, cut out of flat paint.
            let line = [
                (-0.2, 0.),
                (0.2, 0.),
                (0.16, 0.55 * h),
                (0.22, 0.78 * h),
                (0.07, 0.83 * h),
                (0.1, 0.94 * h),
                (0., h),
                (-0.1, 0.94 * h),
                (-0.07, 0.83 * h),
                (-0.22, 0.78 * h),
                (-0.16, 0.55 * h),
            ]
            .map(Vec2::from);
            let c = if i % 2 == 0 { FLESH } else { OCHRE };
            s.relief(
                c,
                Vec3::new(u - side * 0.03, 1.7, v),
                Vec2::X * -side,
                &line,
                0.03,
            );
        }
    }
}

fn rooms(s: &mut Site, c: Colour) {
    // The changing room, the warm room and, under its dome, the hot room.
    let z = 0.6;
    let doors = [[0.9, 1.9], NONE, NONE, NONE];
    for (i, x) in [-1.6_f32, 1.7, 5.2].into_iter().enumerate() {
        let size = 3.3 + if i == 2 { 0.3 } else { 0. };
        s.block(PATCH, [x, z, 2.5, 2.5], 0., 0.64);
        s.room(c, [x, z, size, 3.6], 0.45, [0., 2.7], doors);
        match i {
            0 => s.half_round(c, [x, z, 2.4, 2.7], [2.7, 1.1], 0.25, true),
            1 => {
                s.half_round(c, [x, z, 2.5, 2.3], [2.7, 1.05], 0.25, true);
                s.half_round(c, [x, z, 2.3, 2.5], [2.7, 1.05], 0.25, false);
            }
            _ => {
                s.block(c, [x, z, 3.6, 3.6], 2.7, 3.1);
                s.dome_on(c, [x, z], 3.1, 1.75, 1.75);
                for side in [-1., 1.] {
                    let v = z + side * 1.9;
                    s.roundel(c, [x, v], &[(1.1, 0.), (1.1, 2.2), (0.7, 2.8), (0., 3.)]);
                }
            }
        }
    }
    // The furnace's vaulted passage.
    s.room(
        c,
        [8., z, 2.6, 2.6],
        0.45,
        [0., 1.9],
        [NONE, [1., 1.7], NONE, NONE],
    );
    s.half_round(c, [8., z, 1.7, 1.7], [1.9, 0.8], 0.25, false);
}

/// The well, 40 m deep, its tank, and the walk of the animal that turned the wheel.
fn well(s: &mut Site, working: bool) {
    let at = Vec2::new(16., -5.);
    s.ring(BASALT, at, [1., 1.6], 0., 1.);
    s.block(DARK, [at.x, at.y, 1.4, 1.4], 0., 0.62);
    s.ring(PATCH, at, [2.6, 4.2], 0., 0.64);
    s.room(
        BASALT,
        [at.x + 0.4, at.y + 6.2, 5., 3.2],
        0.5,
        [0., 2.2],
        [NONE; 4],
    );
    s.block(
        if working { WATER } else { EARTH },
        [at.x + 0.4, at.y + 6.2, 4., 2.2],
        0.,
        1.6,
    );
    // A bank of stone turns floods aside.
    for (a, b) in [((13., -15.), (18., -13.)), ((18., -13.), (21., -8.))] {
        segment(&mut s.m, BASALT, a.into(), b.into(), 0., 1.3, 0.9);
    }
    if working {
        for side in [-1., 1.] {
            let p = at + Vec2::X * side * 1.4;
            s.beam(TIMBER, point(p, 0.9), point(p, 3.), 0.1);
        }
        let y = 2.9;
        s.beam(
            TIMBER,
            point(at - Vec2::X * 1.5, y),
            point(at + Vec2::X * 1.5, y),
            0.1,
        );
        s.beam(
            TIMBER,
            point(at, y),
            point(at + Vec2::new(0., -3.6), 1.5),
            0.07,
        );
        for i in 0..s.steps(12, 8, 6) {
            let n = s.steps(12, 8, 6);
            let (a, b) = (radial(i, n) * 0.9, radial(i + 1, n) * 0.9);
            let rim = |q: Vec2| Vec3::new(at.x, 1.9 + q.y, at.y + q.x);
            s.rod(TIMBER, rim(a), rim(b), 0.07);
        }
    }
}

//! Grimeton, a wireless station that sent telegrams to New York with six steel towers in a row, each with
//! its arms out. `+x` runs along the row, away from the station; the ground goes up a metre a tower.
use super::*;

const STEEL: Colour = [150, 158, 160];
const WALL: Colour = [228, 196, 130];
/// Where the first tower stands and how far it is to the next, and the ground under each.
const FIRST: f32 = -859.;
const APART: f32 = 378.5;
const FEET: [f32; 6] = [-3., -2., 0., 1., 2., 3.];
const HOUSE: Vec2 = Vec2::new(-1018., -47.);

pub(super) fn station(s: &mut Site) {
    for (i, g) in FEET.into_iter().enumerate() {
        tower(s, FIRST + APART * i as f32, g);
    }
    if s.near() {
        // Eight wires over everything, and one down from each tower to the ground.
        for i in 0..5 {
            for k in 0..8 {
                let z = 5.6 * (k as f32 - 3.5);
                let at = |i: usize| Vec3::new(FIRST + APART * i as f32, FEET[i] + 122.4, z);
                let mid = 0.5 * (at(i) + at(i + 1)) - Vec3::Y * 9.;
                s.rod(DARK, at(i), mid, 0.07);
                s.rod(DARK, mid, at(i + 1), 0.07);
            }
        }
        for k in [-3.5, 3.5] {
            s.rod(
                DARK,
                Vec3::new(FIRST, FEET[0] + 122.4, 5.6 * k),
                point(HOUSE + Vec2::new(14., 4. + k), 6.),
                0.07,
            );
        }
    }
    house(s);
}

/// 127 metres of steel, with arms 46 metres across.
fn tower(s: &mut Site, x: f32, g: f32) {
    let high = 127.;
    let half = |y: f32| 6.4 - 5.2 * (y / high).powf(0.8);
    let n = s.steps(14, 8, 3);
    let y = |i: usize| high * (i as f32 / n as f32);
    let at = |i: usize, a: f32, b: f32| Vec3::new(x + a * half(y(i)), g + y(i), b * half(y(i)));
    for a in [-1., 1.] {
        for b in [-1., 1.] {
            s.block(FLAGS, [x + 6.4 * a, 6.4 * b, 2.4, 2.4], g - 5., g + 0.9);
            for i in 0..n {
                s.beam(
                    STEEL,
                    at(i, a, b),
                    at(i + 1, a, b),
                    if i < n / 2 { 0.3 } else { 0.22 },
                );
            }
        }
    }
    if s.near() {
        for i in 0..n {
            for (p, q) in [
                ((-1., -1.), (1., -1.)),
                ((1., -1.), (1., 1.)),
                ((1., 1.), (-1., 1.)),
                ((-1., 1.), (-1., -1.)),
            ] {
                s.rod(STEEL, at(i, p.0, p.1), at(i + 1, q.0, q.1), 0.12);
                if s.full() {
                    s.rod(STEEL, at(i, q.0, q.1), at(i + 1, p.0, p.1), 0.12);
                }
                s.rod(STEEL, at(i + 1, p.0, p.1), at(i + 1, q.0, q.1), 0.12);
            }
        }
    }
    for dx in [-0.9, 0.9] {
        s.beam(
            STEEL,
            Vec3::new(x + dx, g + 124., -23.),
            Vec3::new(x + dx, g + 124., 23.),
            0.24,
        );
        for b in [-1., 1.] {
            s.beam(
                STEEL,
                Vec3::new(x + dx, g + 126.8, b),
                Vec3::new(x + dx, g + 124.2, 22. * b),
                0.16,
            );
        }
    }
}

/// The station: a tall pale house with arched windows, like a church for one very big machine.
fn house(s: &mut Site) {
    let g = -4.;
    s.placed(HOUSE, -0.5 * PI, |s| {
        let c = [0., 0., 40., 16.];
        s.block(STONE, [0., 0., 40.6, 16.6], g - 3., g + 1.);
        s.block(WALL, c, g + 0.9, g + 9.4);
        s.block(WHITE, [0., 0., 41., 17.], g + 9., g + 9.7);
        s.hipped(TILES, [0., 0., 41.2, 17.2], [g + 9.7, g + 14.6]);
        for side in [-1., 1.] {
            for x in crate::world::facade::bays(38., 8) {
                let v = Vec2::new(0., side);
                s.light(
                    WHITE,
                    Vec3::new(x, g + 1.8, 8. * side),
                    v,
                    [2.9, 6.5],
                    false,
                );
                s.light(
                    PANE,
                    Vec3::new(x, g + 2., 8.05 * side),
                    v,
                    [2.3, 5.9],
                    false,
                );
            }
        }
        for e in [-1., 1.] {
            s.light(
                PANE,
                Vec3::new(20. * e, g + 2., 0.),
                Vec2::new(e, 0.),
                [3., 6.],
                false,
            );
        }
        s.block(WALL, [-2., 10., 9., 5.], g - 3., g + 6.);
        s.hipped(TILES, [-2., 10.2, 9.8, 5.8], [g + 6., g + 8.6]);
        s.square_pane(OAK, Vec3::new(-2., g + 0.9, 12.54), Vec2::Y, [2., 3.]);
        folk(s, &[(-2., 17.), (-3.4, 18.), (4., 16.)], g + 0.2);
    });
}

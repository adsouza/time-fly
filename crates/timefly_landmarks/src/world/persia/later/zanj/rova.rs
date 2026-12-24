//! The royal city on the blue hill of Ambohimanga, inside its wall of lime and white of egg: a king's
//! house of black wood with one tall pillar, two pavilions his great-granddaughters' time put beside it,
//! and the graves of kings under small wooden houses.
//!
//! `+x` is east, `+z` south.
use super::*;

const LIMED: Colour = [214, 200, 172];
const BLACK: Colour = [66, 54, 48];
const PLANK: Colour = [128, 88, 62];
const CREAM: Colour = [222, 206, 168];
const SHINGLE: Colour = [112, 96, 84];
const RED: Colour = [150, 54, 46];
const GLASS: Colour = [128, 156, 164];

/// The wall, with gates in the north and the south-west.
const WALL: [&[[f32; 2]]; 2] = [
    &[
        [-22., 19.],
        [2., 25.],
        [14., 25.],
        [22., 23.],
        [25., 18.],
        [28., 10.],
        [27., 3.],
        [18., -11.],
        [10., -20.],
    ],
    &[
        [5., -23.],
        [-2., -27.],
        [-14., -12.],
        [-20., -1.],
        [-25., 10.],
        [-22., 13.],
    ],
];

pub(super) fn city(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    let court: Vec<Vec2> = WALL
        .concat()
        .iter()
        .map(|&p| Vec2::from(p) * 0.94)
        .collect();
    s.polygon(LIMED, &court, 0., LOW);
    if stage == "king" {
        for line in WALL {
            palisade(s, line);
        }
    } else {
        s.with_finish(Finish::Plaster, |s| {
            for line in WALL {
                wall(s, LIMED, line, [0., 4.2], 0.8);
                for w in line.windows(2) {
                    segment(&mut s.m, BASALT, w[0].into(), w[1].into(), 0., 0.9, 1.1);
                }
            }
        });
    }
    gate(s, Vec2::new(7.5, -21.5), 0.54);
    gate(s, Vec2::new(-22., 16.), 1.57);
    black_house(s, Vec2::new(0.5, 3.));
    if stage == "queen" || stage == "now" {
        s.with_finish(Finish::Timber, |s| {
            s.placed(Vec2::new(6.5, -10.), 0.46, |s| pavilion(s, [9.6, 8.], 2));
            s.placed(Vec2::new(13.5, -1.5), 0.46, |s| pavilion(s, [5.4, 6.], 1));
        });
    }
    if stage != "queen" {
        for i in 0..4 {
            let p = Vec2::new(17.5 - 1.3 * i as f32, 5.5 + 3.7 * i as f32);
            grave(s, p, i);
        }
    }
    pools(s);
    // Fig trees, which only kings might plant, on the slopes round the wall.
    for i in 0..13 {
        let p = Vec2::from_angle(0.48 * i as f32) * Vec2::new(34., 33.) + Vec2::new(1., 0.);
        if p.distance(Vec2::new(9., -26.)) > 7. && p.distance(Vec2::new(-28., 16.)) > 7. {
            s.tree(p, 0., 8. + 5. * spread(i));
        }
    }
}

/// Posts set side by side, sharp at the top.
fn palisade(s: &mut Site, line: &[[f32; 2]]) {
    for (i, w) in line.windows(2).enumerate() {
        let (a, b): (Vec2, Vec2) = (w[0].into(), w[1].into());
        let n = s
            .steps(
                (a.distance(b) / 0.8) as usize,
                (a.distance(b) / 2.) as usize,
                1,
            )
            .max(1);
        for k in 0..n {
            let at = |k: usize| a.lerp(b, k as f32 / n as f32);
            segment(
                &mut s.m,
                PLANK,
                at(k),
                at(k + 1),
                0.,
                3.6 + 0.5 * spread(i + 5 * k),
                0.35,
            );
        }
    }
}

/// Two stone posts and a lintel, with the round stone that shuts it standing by.
fn gate(s: &mut Site, p: Vec2, turn: f32) {
    s.with_finish(Finish::Stone, |s| {
        s.placed(p, turn, |s| {
            for x in [-1.9, 1.9] {
                s.block(BASALT, [x, 0., 1.2, 1.6], 0., 3.4);
            }
            s.block(BASALT, [0., 0., 5.4, 1.7], 3.4, 4.);
            s.taper(SHINGLE, [0., 0., 6., 2.6], 4., 5.4, [5.6, 0.2]);
            let n = s.steps(18, 12, 8);
            let disc: Vec<Vec2> = (0..n).map(|i| radial(i, n) * 1.9).collect();
            s.relief(CORAL, Vec3::new(3.6, 1.9, -1.5), Vec2::Y, &disc, 0.3);
        });
    });
}

/// One room of black planks under a roof far taller than its walls, whose gable boards cross at the
/// top like horns.
fn black_house(s: &mut Site, p: Vec2) {
    let [l, w, eaves, top] = [7.4, 6., 3.6, 11.4];
    s.with_finish(Finish::Timber, |s| {
        s.placed(p, 0.46 + 0.5 * PI, |s| {
            s.block(CORAL, [0., 0., l + 1., w + 1.], LOW - 0.1, LOW + 0.3);
            s.block(BLACK, [0., 0., l, w], LOW + 0.3, eaves);
            s.taper(
                SHINGLE,
                [0., 0., l + 0.8, w + 1.4],
                eaves - 0.3,
                top,
                [l + 0.4, 0.12],
            );
            for x in [-0.5 * l - 0.45, 0.5 * l + 0.45] {
                for side in [-1., 1.] {
                    let foot = Vec3::new(x, eaves - 0.4, side * (0.5 * w + 0.7));
                    let head = Vec3::new(x, top + 2., -side * 0.75);
                    s.rod(BLACK, foot, head, 0.13);
                }
            }
            for x in [-1.8, 1.8] {
                s.block(PLANK, [x, 0.5 * w, 1.1, 0.12], LOW + 0.3, 3.);
            }
        });
    });
}

/// A pavilion of cream boards and glass with a veranda round each of its `floors`.
fn pavilion(s: &mut Site, [l, w]: [f32; 2], floors: usize) {
    s.block(CORAL, [0., 0., l + 2.6, w + 2.6], LOW - 0.1, LOW + 0.35);
    let mut lo = LOW + 0.35;
    for _ in 0..floors {
        s.block(CREAM, [0., 0., l, w], lo, lo + 3.);
        for side in [-1., 1.] {
            for i in 0..3 {
                let x = l * (i as f32 - 1.) / 3.2;
                pane(
                    s,
                    GLASS,
                    Vec3::new(x, lo + 0.5, side * 0.5 * w),
                    Vec2::Y * side,
                    [0.22 * l, 2.],
                );
                let z = w * (i as f32 - 1.) / 3.2;
                pane(
                    s,
                    GLASS,
                    Vec3::new(side * 0.5 * l, lo + 0.5, z),
                    Vec2::X * side,
                    [0.22 * w, 2.],
                );
            }
        }
        for i in 0..s.steps(4, 4, 2) {
            for side in [-1., 1.] {
                let x = (0.5 * l + 1.1) * (2. * i as f32 / 3. - 1.);
                let z = side * (0.5 * w + 1.1);
                s.rod(
                    RED,
                    Vec3::new(x.clamp(-0.5 * l - 1.1, 0.5 * l + 1.1), lo, z),
                    Vec3::new(x.clamp(-0.5 * l - 1.1, 0.5 * l + 1.1), lo + 3., z),
                    0.09,
                );
            }
        }
        s.block(CREAM, [0., 0., l + 2.6, w + 2.6], lo + 3., lo + 3.25);
        lo += 3.25;
    }
    s.taper(
        SHINGLE,
        [0., 0., l + 3., w + 3.],
        lo,
        lo + 3.4,
        [0.5 * l, 0.2],
    );
}

/// A stone box with a little wooden house on it: the taller the name, the taller the house.
fn grave(s: &mut Site, p: Vec2, i: usize) {
    s.placed(p, 0.46, |s| {
        s.block(CORAL, [0., 0., 3.4, 3.], 0., 1.3);
        s.block(
            if i == 0 { RED } else { PLANK },
            [0., 0., 2.4, 2.],
            1.3,
            2.7,
        );
        s.taper(SHINGLE, [0., 0., 3., 2.6], 2.6, 4.6, [2.8, 0.1]);
    });
}

/// The basins cut in the rock, where the king bathed once a year.
fn pools(s: &mut Site) {
    for [x, z, l, w] in [[2., 18., 8., 4.4], [-9., 14.5, 5., 3.6]] {
        s.block(CORAL, [x, z, l + 1., w + 1.], 0., LOW + 0.4);
        s.block([88, 118, 112], [x, z, l, w], LOW + 0.4, LOW + 0.44);
    }
}

//! The Banditaccia at Cerveteri, a town of tombs: round mounds of earth on cut drums of rock, and
//! streets of tombs like small houses. `+x` runs north-east along the main street.
use super::*;

const TUFA: Colour = [178, 144, 104];
const OLD_TUFA: Colour = [152, 130, 98];
/// Each mound: where it stands, its radius and how many years pass before it is heaped up.
const MOUNDS: [(f32, f32, f32, usize); 9] = [
    (-24., -22., 20., 0),
    (22., -26., 14., 0),
    (38., 22., 15., 0),
    (-6., 22., 9., 1),
    (-32., 30., 8., 1),
    (12., 40., 7., 1),
    (46., -10., 6.5, 1),
    (-50., 10., 7., 1),
    (6., -40., 5.5, 1),
];

pub(super) fn tombs(s: &mut Site) {
    let early = s.phase == Some("mounds");
    let wild = s.phase == Some("wild");
    let c = if wild || s.phase == Some("now") {
        OLD_TUFA
    } else {
        TUFA
    };
    s.with_finish(Finish::Stone, |s| {
        for (i, (x, z, r, when)) in MOUNDS.into_iter().enumerate() {
            if early && when > 0 {
                continue;
            }
            if i == 0 {
                great(s, c, Vec2::new(x, z), r);
                continue;
            }
            // Its doorway looks on the street.
            let yaw = if z > 0. { -0.5 * PI } else { 0.5 * PI };
            s.placed(Vec2::new(x, z), yaw, |s| mound(s, c, r, i));
        }
        if !early {
            street(s, c, wild);
        }
    });
    if s.phase == Some("now") || wild {
        let n = if wild { 26 } else { 14 };
        for i in 0..n {
            let p = Vec2::new(
                112. * (spread(i * 3 + 1) - 0.5),
                96. * (spread(i * 5 + 2) - 0.5),
            );
            let clear = MOUNDS
                .iter()
                .all(|&(x, z, r, _)| p.distance(Vec2::new(x, z)) > r + 2.);
            if clear && p.y.abs() > 6. {
                cypress(s, p, 7. + 5. * spread(i));
            }
        }
    }
}

fn cypress(s: &mut Site, p: Vec2, h: f32) {
    let r = 0.13 * h;
    s.roundel(
        [58, 84, 52],
        p.into(),
        &[(0.5 * r, 0.), (r, 0.25 * h), (0.7 * r, 0.7 * h), (0., h)],
    );
}

/// The drum's height for a mound of radius `r`.
fn drum(r: f32) -> f32 {
    1.6 + 0.09 * r
}

/// A shut mound, its door toward `+x`.
fn mound(s: &mut Site, c: Colour, r: f32, i: usize) {
    let y = drum(r);
    s.turn(
        c,
        [0., 0.],
        &[(r, 0.), (r, y - 0.5), (r + 0.35, y - 0.35), (r + 0.35, y)],
    );
    s.turn(
        GRASS,
        [0., 0.],
        &[
            (r - 0.2, y),
            (0.75 * r, y + 0.26 * r),
            (0.4 * r, y + 0.42 * r),
            (0., y + 0.47 * r),
        ],
    );
    let line = arch(1.1, 1.8, true, 1);
    s.block(c, [r + 0.2, 0., 1.4, 2.6], 0., 2.3);
    s.relief(DARK, Vec3::new(r + 0.9, 0.05, 0.), Vec2::X, &line, 0.05);
    // Stone posts for men and little stone houses for women stand by the door.
    for k in 0..4 {
        let z = 1.9 + 0.8 * k as f32;
        if (i + k).is_multiple_of(2) {
            s.roundel(PLASTER, [r + 1.3, z], &[(0.18, 0.), (0.14, 0.9), (0., 1.)]);
        } else {
            s.gable(PLASTER, [r + 1.3, z, 0.6, 0.4], 0., 0.8);
        }
    }
}

/// The greatest mound, open: a passage from the street into a room cut like a house, with two
/// stone chairs and shields on its wall.
fn great(s: &mut Site, c: Colour, p: Vec2, r: f32) {
    let y = drum(r);
    s.placed(p, 0.5 * PI, |s| {
        // The rock, left open along the passage and round the rooms.
        let n = s.steps(36, 24, 14);
        let gap = (1. / r).asin();
        s.bow(c, Vec2::ZERO, [r - 0.6, 1.2], [gap, TAU - gap], n, [0., y]);
        let [hall, long, wide] = [2., 9., 7.];
        let high = 2.9;
        for side in [-1., 1.] {
            let z = side * (1. + 0.6);
            let from = hall + 0.5 * long;
            s.block(c, [0.5 * (from + r), z, r - from - 0.4, 1.2], 0., y);
        }
        s.block(
            c,
            [
                0.5 * (hall + 0.5 * long + r) - 0.4,
                0.,
                r - hall - 0.5 * long - 1.2,
                2.2,
            ],
            2.3,
            y,
        );
        s.room(
            c,
            [hall, 0., long + 2., wide + 2.],
            1.,
            [0., high],
            [NONE, [2., 2.2], NONE, NONE],
        );
        s.block(OLD, [hall, 0., long, wide], 0., 0.62);
        // Beams carved in the ceiling, on two square pillars.
        s.block(c, [hall, 0., long + 2., wide + 2.], high, y + 0.4);
        for z in [-1.9, 0., 1.9] {
            s.block(OLD, [hall, z, long, 0.4], high - 0.25, high + 0.1);
        }
        for z in [-1.9, 1.9] {
            s.block(OLD, [hall - 1., z, 0.7, 0.7], 0.6, high - 0.2);
            s.block(OLD, [hall - 1., z, 1., 1.], high - 0.5, high - 0.2);
            // The chairs stand either side of the door to the bedchambers.
            let x = hall - 0.5 * long + 0.7;
            s.block(OLD, [x, z, 0.9, 0.9], 0.6, 1.1);
            s.block(OLD, [x - 0.4, z, 0.16, 1.], 1.1, 2.);
        }
        for side in [-1., 1.] {
            for k in 0..3 {
                let at = Vec3::new(hall + 2.6 * (k as f32 - 1.), 1.7, side * 0.5 * wide);
                let shield: Vec<_> = (0..10).map(|i| radial(i, 10) * 0.42).collect();
                s.relief(PLASTER, at, Vec2::Y * -side, &shield, 0.08);
            }
            // Beds of stone along both sides.
            s.block(
                OLD,
                [hall, side * (0.5 * wide - 0.5), long - 2., 1.],
                0.6,
                1.05,
            );
        }
        for z in [-2.4, 0., 2.4] {
            let line = arch(0.9, 1.7, true, 1);
            let at = Vec3::new(hall - 0.5 * long, 0.62, z);
            s.relief(DARK, at, Vec2::X, &line, 0.04);
        }
        // The earth over it all.
        let line = [
            (r - 0.2, y),
            (0.75 * r, y + 0.24 * r),
            (0.4 * r, y + 0.38 * r),
            (0., y + 0.42 * r),
        ];
        let rings = s.steps(3, 3, 3);
        let turns = s.steps(36, 20, 12);
        let before = s.m.colliders.len();
        s.shell(GRASS, rings, turns, |u, v| {
            let k = (u * 3.).min(2.999);
            let (i, t) = (k as usize, k.fract());
            let t = if u >= 1. { 1. } else { t };
            let (a, b) = (line[i], line[i + 1]);
            let q = Vec2::from_angle(TAU * v) * (a.0 + (b.0 - a.0) * t);
            point(q, a.1 + (b.1 - a.1) * t)
        });
        s.m.colliders.truncate(before);
        for w in line.windows(2) {
            let [(a, lo), (b, hi)] = [w[0], w[1]];
            let side = 1.42 * 0.5 * (a + b);
            s.m.collide(
                Vec3::new(0., 0.5 * (lo + hi), 0.),
                Vec3::new(side, hi - lo, side),
            );
        }
    });
}
const OLD: Colour = [164, 128, 92];

/// Tombs in rows like terraced houses, all alike, on streets that cross at right angles.
fn street(s: &mut Site, c: Colour, wild: bool) {
    s.block(EARTH, [0., 0., 112., 5.], 0., 0.6);
    for side in [-1., 1.] {
        for i in 0..16 {
            let x = -52. + 6.9 * i as f32;
            let near = MOUNDS
                .iter()
                .any(|&(u, v, r, _)| Vec2::new(x, side * 5.2).distance(Vec2::new(u, v)) < r + 4.);
            if near {
                continue;
            }
            let h = if wild { 1.6 + spread(i) } else { 2.9 };
            s.block(c, [x, side * 5.4, 6.7, 5.4], 0., h);
            s.block(c, [x, side * 5.3, 6.9, 5.8], h, h + 0.3);
            s.block(GRASS, [x, side * 5.6, 6., 4.8], h + 0.3, h + 0.5);
            let line = arch(0.9, 1.5, true, 1);
            let at = Vec3::new(x, 0.1, side * 2.7);
            s.relief(DARK, at, Vec2::Y * -side, &line, 0.05);
        }
    }
}

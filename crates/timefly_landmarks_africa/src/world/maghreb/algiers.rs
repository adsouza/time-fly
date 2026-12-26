//! The Ketchaoua mosque at the foot of Algiers' casbah: a small mosque, then a pasha's fine one with
//! a wide dome, then the cathedral the French put in its place, and a mosque again since 1962.
//!
//! `+z` is the front, toward the harbour.
use super::*;

const CREAM_STONE: Colour = [230, 214, 182];
const ROSE: Colour = [196, 134, 104];
const LEAD: Colour = [142, 150, 150];

pub(super) fn mosque(s: &mut Site) {
    match s.phase.unwrap_or("now") {
        "first" => small(s),
        "pasha" => pasha(s),
        "cathedral" => church(s, true),
        _ => church(s, false),
    }
}

fn small(s: &mut Site) {
    s.block(FLAGS, [0., 0., 34., 58.], 0., LOW);
    s.block(LIMEWASH, [0., -8., 22., 22.], 0., 6.);
    s.teeth(LIMEWASH, [0., -8., 22., 22.], 6., 1.4);
    s.cupola(LIMEWASH, Vec2::new(0., -8.), 6., 4.6, 4.2);
    ring(
        s,
        LIMEWASH,
        [0., 12., 22., 18.],
        [0., 12., 14., 11.],
        [0., 4.2],
    );
    let tower = Minaret {
        at: Vec2::new(-12.6, 1.),
        wide: 3.8,
        lo: 0.,
        hi: 15.,
        wall: LIMEWASH,
        net: GYPSUM,
        band: GLAZE,
    };
    tower.build(s);
    s.cupola(LIMEWASH, tower.at, tower.crown(), 0.9, 1.1);
    s.panel(TIMBER, Vec2::new(0., 21.), Vec2::Y, [2., 3.], LOW);
}

/// The mosque of 1794: a square hall with galleries on three sides of a dome 11.5 m wide.
fn pasha(s: &mut Site) {
    s.block(FLAGS, [0., 0., 35., 60.], 0., LOW);
    s.block(LIMEWASH, [0., -4., 28., 28.], 0., 9.);
    s.teeth(LIMEWASH, [0., -4., 28., 28.], 9., 1.5);
    let mid = Vec2::new(0., -4.);
    let n = 8;
    s.post(LIMEWASH, mid, &[(7., 9.), (7., 12.4)], n);
    s.turn(
        LIMEWASH,
        mid.into(),
        &[
            (6.2, 12.4),
            (5.8, 15.),
            (4.3, 17.2),
            (2.2, 18.4),
            (0., 18.8),
        ],
    );
    for x in [-10.4, 10.4] {
        for z in [-14.4, -4., 6.4] {
            s.post(LIMEWASH, Vec2::new(x, z), &[(2.9, 9.), (2.9, 10.2)], n);
            s.cupola(LIMEWASH, Vec2::new(x, z), 10.2, 2.7, 2.3);
        }
    }
    if s.near() {
        for i in 0..8 {
            let way = radial(i, 8).rotate(Vec2::from_angle(PI / 8.));
            s.panel(NIGHT, mid + way * 6.5, way, [0.9, 1.6], 10.2);
        }
        // The porch of marble columns up its steps.
        for i in 0..4 {
            s.bay(
                GYPSUM,
                Vec2::new(-7.5 + 5. * i as f32, 13.6),
                2.,
                [3.8, 6., 7.4],
                [1.2, 1.2],
                false,
            );
        }
    }
    s.block(GYPSUM, [0., 12., 21., 4.6], 7.4, 8.);
    s.block(FLAGS, [0., 12.6, 21., 5.6], 0., 2.);
    s.climb(
        FLAGS,
        Vec3::new(0., 0., 21.),
        Vec3::new(0., 2., 15.4),
        14.,
        0.,
    );
    s.panel(TIMBER, Vec2::new(0., 10.), Vec2::Y, [2.4, 3.8], 2.);
    let tower = Minaret {
        at: Vec2::new(-14.4, 13.),
        wide: 4.4,
        lo: 0.,
        hi: 22.,
        wall: LIMEWASH,
        net: GYPSUM,
        band: BLUE,
    };
    tower.build(s);
    s.cupola(LIMEWASH, tower.at, tower.crown(), 1., 1.3);
}

/// The church with two towers, half Byzantine and half Moorish.
fn church(s: &mut Site, cross: bool) {
    const FLOOR: f32 = 4.4;
    s.block(FLAGS, [0., -4., 35., 52.], 0., LOW);
    s.block(CREAM_STONE, [0., -7., 30., 44.], 0., 13.);
    s.block(CREAM_STONE, [0., -7., 15., 44.], 13., 18.);
    s.turn(LEAD, [0., -30.], &[(0.1, 0.5), (0.1, 0.6)]);
    s.taper(LEAD, [0., -7., 15.6, 44.4], 18., 20.4, [2., 44.]);
    bands(s, [0., -7., 30., 44.], 13.);
    for side in [-1., 1.] {
        let ends = [Vec2::new(side * 15., -28.), Vec2::new(side * 15., 13.)];
        s.blind(NIGHT, ends, Vec2::X * side, 8, [6., 1.6, 4.6]);
        s.block(LEAD, [side * 11.3, -7., 7.4, 44.], 13., 13.4);
    }
    // The dome over the choir, and the round end behind it.
    let mid = Vec2::new(0., -18.);
    s.post(CREAM_STONE, mid, &[(7.6, 18.), (7.6, 22.)], 8);
    s.turn(
        LIMEWASH,
        mid.into(),
        &[(7., 22.), (6.5, 24.8), (4.9, 27.4), (2.5, 28.9), (0., 29.4)],
    );
    // The front between the towers: an arch over a porch of three, at the head of 23 steps.
    s.block(FLAGS, [0., 18., 30., 8.], 0., FLOOR);
    s.climb(
        FLAGS,
        Vec3::new(0., 0., 30.),
        Vec3::new(0., FLOOR, 22.),
        16.,
        0.,
    );
    s.block(CREAM_STONE, [0., 15.6, 15., 3.], 0., 20.4);
    bands(s, [0., 15.6, 15., 3.], 20.4);
    let gable = [
        Vec2::new(-7.5, 0.),
        Vec2::new(7.5, 0.),
        Vec2::new(4., 2.6),
        Vec2::new(0., 3.6),
        Vec2::new(-4., 2.6),
    ];
    s.relief(CREAM_STONE, Vec3::new(0., 20.4, 16.), Vec2::Y, &gable, 1.);
    s.panel(ROSE, Vec2::new(0., 17.1), Vec2::Y, [9., 9.4], 10.);
    for x in [-2.8, 0., 2.8] {
        s.panel(NIGHT, Vec2::new(x, 17.2), Vec2::Y, [1.7, 5.], 11.4);
        s.panel(TIMBER, Vec2::new(x * 1.5, 17.1), Vec2::Y, [2.2, 4.2], FLOOR);
    }
    if s.near() {
        for x in [-4.6, 0., 4.6] {
            s.bay(
                CREAM_STONE,
                Vec2::new(x, 20.6),
                FLOOR,
                [3.4, 9.2, 10.8],
                [1.2, 1.2],
                false,
            );
        }
    }
    s.block(CREAM_STONE, [0., 19., 15.4, 4.4], 10.8, 11.5);
    s.teeth(GYPSUM, [0., 19., 15.4, 4.4], 11.5, 1.2);
    for side in [-1., 1.] {
        tower(s, Vec2::new(side * 11.6, 17.4), cross);
    }
    let y = 24.;
    if cross {
        s.block(GYPSUM, [0., 16., 0.3, 0.3], y, y + 2.4);
        s.block(GYPSUM, [0., 16., 1.5, 0.3], y + 1.4, y + 1.7);
    }
}

fn tower(s: &mut Site, p: Vec2, cross: bool) {
    let n = 8;
    s.block(CREAM_STONE, [p.x, p.y, 7.6, 7.6], 0., 17.);
    bands(s, [p.x, p.y, 7.6, 7.6], 17.);
    let turned = |r: f32| r / (PI / 8.).cos();
    s.post(CREAM_STONE, p, &[(turned(3.5), 17.), (turned(3.4), 30.)], n);
    s.post(ROSE, p, &[(turned(3.7), 22.6), (turned(3.7), 23.3)], n);
    s.post(GYPSUM, p, &[(turned(4.), 30.), (turned(4.), 31.)], n);
    s.post(CREAM_STONE, p, &[(turned(2.1), 31.), (turned(2.), 34.4)], n);
    s.cupola(LIMEWASH, p, 34.4, 2.2, 2.6);
    if s.near() {
        for i in 0..8 {
            let way = radial(i, 8).rotate(Vec2::from_angle(PI / 8.));
            s.panel(NIGHT, p + way * 3.45, way, [1.1, 4.2], 24.4);
            s.panel(ROSE, p + way * 3.5, way, [1.2, 3.8], 18.2);
        }
        for x in [-1.6, 1.6] {
            s.panel(NIGHT, p + Vec2::new(x, 3.8), Vec2::Y, [1.2, 4.4], 11.);
        }
    }
    let gold = [206, 168, 74];
    if cross {
        s.block(gold, [p.x, p.y, 0.2, 0.2], 37., 39.);
        s.block(gold, [p.x, p.y, 1.1, 0.2], 38.1, 38.3);
    } else {
        s.post(
            gold,
            p,
            &[(0.1, 37.), (0.35, 37.6), (0.1, 38.2), (0.05, 39.)],
            6,
        );
    }
}

/// Courses of rosy stone round a wall.
fn bands(s: &mut Site, [x, z, l, w]: [f32; 4], top: f32) {
    if !s.near() {
        return;
    }
    let mut y = 2.;
    while y < top - 0.8 {
        s.block(ROSE, [x, z, l + 0.08, w + 0.08], y, y + 0.42);
        y += 2.1;
    }
    s.block(GYPSUM, [x, z, l + 0.5, w + 0.5], top - 0.6, top);
}

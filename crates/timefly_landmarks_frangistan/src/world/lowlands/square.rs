//! The Grand-Place of Brussels: the Town Hall behind (`-z`) with its lace of a tower, the King's House
//! across from it, and guild houses all round, which the French king's cannons knocked down in 1695
//! and the guilds put up again in gold within five years. `+x` is north-west.
use super::*;

const STONE: Colour = [212, 204, 184];
const WARM: Colour = [222, 204, 164];
const TIMBER: Colour = [176, 154, 120];
/// The Town Hall's front, from end to end, and where its tower stands.
const HALL: [f32; 2] = [-14., 47.];
const TOWER_X: f32 = 19.5;
const FRONT_Z: f32 = -21.;

/// The houses on the north-west side, from the middle of the square's corner: where each starts and
/// ends along `z`, and its height.
const WEST: [[f32; 3]; 7] = [
    [-29., -24., 21.],
    [-24., -16., 25.],
    [-16., -9., 26.],
    [-9., -1., 25.],
    [-1., 6., 24.],
    [6., 14., 23.],
    [14., 28., 22.],
];
/// Those beside the King's House and beside the Town Hall: `x` from and to, and the height.
const NORTH: [[f32; 3]; 7] = [
    [-40., -34., 21.],
    [-34., -25., 24.],
    [-25., -21., 20.],
    [-21., -17., 19.],
    [-17., -8., 21.],
    [41., 49., 20.],
    [49., 55., 18.],
];
const SOUTH: [[f32; 3]; 5] = [
    [-24., -18., 19.],
    [-33., -24., 21.],
    [-41., -33., 24.],
    [-46., -41., 21.],
    [-52., -46., 19.],
];

pub(super) fn grand_place(s: &mut Site) {
    let old = s.phase == Some("timber");
    s.block(COBBLES, [0., 0., 150., 118.], 0., LOW);
    if s.near() {
        for i in 0..5 {
            let r = 7. + 8. * i as f32;
            s.block(
                [170, 164, 152],
                [0., 8., 2. * r, 1.2],
                LOW - 0.1,
                LOW + 0.02,
            );
        }
    }
    s.with_finish(Finish::Stone, |s| {
        town_hall(s);
        tower(s);
        kings_house(s);
    });
    let row = |s: &mut Site, k: usize, wide: f32, top: f32, at: Vec2, out: Vec2| {
        let walls = [WARM, STONE, [206, 190, 156], [226, 214, 186]];
        let house = House {
            wall: if old {
                [TIMBER, [196, 178, 146], BRICK][k % 3]
            } else {
                walls[k % 4]
            },
            trim: if old { OAK } else { STONE },
            roof: if old { TILES } else { SLATE },
            wide: wide - 0.1,
            deep: 18.,
            eaves: top * if old { 0.5 } else { 0.68 },
            top: top * if old { 0.8 } else { 1. },
            floors: if old { 3 } else { 4 },
            gable: if old { Gable::Plain } else { Gable::Scrolled },
            gilt: !old,
        };
        house.build(s, at, out);
    };
    for (k, [a, b, top]) in WEST.into_iter().enumerate() {
        if k == 6 && !old {
            continue;
        }
        row(
            s,
            k,
            b - a,
            top,
            Vec2::new(54.5, 0.5 * (a + b)),
            Vec2::NEG_X,
        );
    }
    for (k, [a, b, top]) in NORTH.into_iter().enumerate() {
        row(
            s,
            k + 1,
            b - a,
            top,
            Vec2::new(0.5 * (a + b), 38.),
            Vec2::NEG_Y,
        );
    }
    for (k, [a, b, top]) in SOUTH.into_iter().enumerate() {
        row(
            s,
            k + 2,
            b - a,
            top,
            Vec2::new(0.5 * (a + b), -24.),
            Vec2::Y,
        );
    }
    if old {
        for i in 0..6 {
            let z = -8. + 8. * i as f32;
            row(s, i, 7.8, 19. + (i % 3) as f32, Vec2::new(-56., z), Vec2::X);
        }
    } else {
        king_of_spain(s);
        dukes(s);
    }
}

/// The Town Hall: two wings of windows under a steep roof with four rows of dormers.
fn town_hall(s: &mut Site) {
    let [a, b] = HALL;
    let (mid, long) = (0.5 * (a + b), b - a);
    let plan = [mid, FRONT_Z - 8., long, 13.];
    let (eaves, ridge) = (22., 37.);
    s.block(STONE, plan, 0., eaves);
    s.taper(
        SLATE,
        [mid, plan[1], long, 13.],
        eaves,
        ridge,
        [long - 2., 0.4],
    );
    // The three wings behind it, round a court.
    for (plan, top) in [
        ([a + 5., FRONT_Z - 26., 10., 23.], 17.),
        ([b - 5., FRONT_Z - 26., 10., 23.], 17.),
        ([mid, -56., long, 8.], 17.),
    ] {
        s.block(WARM, plan, 0., top);
        let cap = if plan[2] > plan[3] {
            [plan[2], 0.3]
        } else {
            [0.3, plan[3]]
        };
        s.taper(SLATE, plan, top, top + 7., cap);
    }
    let front = FRONT_Z - 1.5;
    let n = s.steps(18, 18, 9);
    for i in 0..n {
        let x = a + 1.2 + (long - 2.4) * (i as f32 + 0.5) / n as f32;
        if (x - TOWER_X).abs() < 5. {
            continue;
        }
        let w = (long - 2.4) / n as f32;
        // An arcade below, two rows of tall windows over it.
        s.light(
            DARK,
            Vec3::new(x, LOW, front),
            Vec2::Y,
            [0.74 * w, 4.6],
            true,
        );
        for (y, h) in [(7.6, 5.4), (14.6, 5.2)] {
            tracery(s, STONE, Vec3::new(x, y, front), Vec2::Y, [0.62 * w, h]);
        }
        if s.near() {
            let x = x + 0.5 * w;
            s.block(STONE, [x, front + 0.2, 0.5, 0.9], 0., eaves + 0.4);
            s.taper(
                STONE,
                [x, front + 0.2, 0.5, 0.9],
                eaves + 0.4,
                eaves + 2.6,
                [0., 0.],
            );
        }
        if s.full() {
            for (k, y) in [23.4, 26.6, 29.8].into_iter().enumerate() {
                if (i + k) % 2 == 0 {
                    let z = front - 0.6 - 0.43 * (y - 22.);
                    s.block(WARM, [x, z, 1., 1.6], y, y + 1.3);
                    s.taper(SLATE, [x, z, 1.2, 1.8], y + 1.3, y + 2.6, [0., 0.]);
                    s.light(
                        DARK,
                        Vec3::new(x, y + 0.2, z + 0.8),
                        Vec2::Y,
                        [0.6, 1.],
                        false,
                    );
                }
            }
        }
    }
    if s.near() {
        s.block(STONE, [mid, front + 0.4, long, 0.4], 6.6, 7.2);
        s.block(
            STONE,
            [mid, front + 0.2, long, 0.5],
            eaves - 0.6,
            eaves + 0.9,
        );
        for (x, z) in [(a, front), (b, front)] {
            s.post(STONE, Vec2::new(x, z), &[(1.3, 0.), (1.3, 27.)], 8);
            s.steep(SLATE, Vec2::new(x, z), [1.5, 27., 35.], 8);
        }
    }
}

/// The tower: a square foot, eight sides over it, and a spire of stone that the light shines through,
/// with the archangel on top, 96 m up.
fn tower(s: &mut Site) {
    let p = Vec2::new(TOWER_X, FRONT_Z - 5.);
    let half = 4.2;
    for side in [-1., 1.] {
        s.block(STONE, [p.x + side * 3.1, p.y, 2.2, 2. * half], 0., 8.);
    }
    s.block(STONE, [p.x, p.y - 3., 4., 2.4], 0., 8.);
    s.block(STONE, [p.x, p.y, 2. * half, 2. * half], 8., 46.);
    s.light(
        DARK,
        Vec3::new(p.x, LOW, p.y - 1.7),
        Vec2::Y,
        [3.6, 6.8],
        true,
    );
    corners(s, STONE, p, half, 1.4, [0., 46., 54.]);
    for (lo, high) in [(10., 7.), (20., 7.), (30., 6.), (38., 6.4)] {
        for out in [Vec2::Y, Vec2::X, Vec2::NEG_X, Vec2::NEG_Y] {
            if lo < 36. && out != Vec2::Y {
                continue;
            }
            for k in [-1., 1.] {
                let at = p + out * half + out.perp() * k * 1.7;
                tracery(s, STONE, point(at, lo), out, [1.9, high]);
            }
        }
    }
    s.post(STONE, p, &[(4.1, 46.), (3.9, 60.)], 8);
    s.post(STONE, p, &[(3.4, 60.), (3.2, 70.)], 8);
    for i in 0..8 {
        let v = Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.);
        tracery(s, STONE, point(p + v * 3.75, 48.), v, [1.8, 9.6]);
        tracery(s, STONE, point(p + v * 3.1, 61.), v, [1.5, 7.4]);
        if s.near() {
            let w = Vec2::from_angle(TAU * i as f32 / 8.);
            s.beam(
                STONE,
                point(p + w * 4.4, 46.),
                point(p + w * 4.4, 61.),
                0.28,
            );
            s.taper(
                STONE,
                [p.x + w.x * 4.4, p.y + w.y * 4.4, 0.7, 0.7],
                61.,
                65.,
                [0., 0.],
            );
            // The spire's ribs stand free up close.
            s.beam(STONE, point(p + w * 3., 70.), point(p + w * 0.3, 90.), 0.2);
            for k in 1..5 {
                let (t, u) = (k as f32 / 5., TAU * (i + 1) as f32 / 8.);
                let r = 3. - 2.7 * t;
                let q = Vec2::from_angle(u);
                s.rod(
                    STONE,
                    point(p + w * r, 70. + 20. * t),
                    point(p + q * r, 70. + 20. * t),
                    0.12,
                );
            }
        }
    }
    s.steep(
        tone(STONE, -18),
        p,
        if s.near() {
            [2., 70., 90.]
        } else {
            [3.2, 70., 90.]
        },
        8,
    );
    s.post(
        GOLD,
        p,
        &[
            (0.5, 89.6),
            (0.7, 91.4),
            (0.3, 92.6),
            (0.5, 94.),
            (0., 95.4),
        ],
        6,
    );
    s.beam(
        GOLD,
        point(p, 93.6) - Vec3::X * 1.1,
        point(p, 94.6) + Vec3::X * 1.1,
        0.16,
    );
}

/// The King's House, where no king ever lived. The one of today is a careful copy from 1875.
fn kings_house(s: &mut Site) {
    let new = s.phase == Some("now");
    let plan = [8.5, 45., 31., 15.];
    let (eaves, ridge) = if new { (17., 29.) } else { (13.5, 23.) };
    let wall = if new { STONE } else { [196, 184, 158] };
    s.block(wall, plan, 0., eaves);
    s.taper(SLATE, plan, eaves, ridge, [plan[2] - 8., 0.6]);
    let front = 37.5;
    let n = s.steps(9, 9, 5);
    for i in 0..n {
        let x = 8.5 + 30. * ((i as f32 + 0.5) / n as f32 - 0.5);
        let w = 30. / n as f32;
        if !new {
            for y in [1.6, 6., 10.2] {
                s.light(
                    PANE,
                    Vec3::new(x, y, front),
                    Vec2::NEG_Y,
                    [0.5 * w, 2.8],
                    false,
                );
            }
            continue;
        }
        // Two galleries of arches stand before the wall.
        for (y, h) in [(LOW, 5.), (7., 4.4)] {
            s.light(
                DARK,
                Vec3::new(x, y, front - 1.6),
                Vec2::NEG_Y,
                [0.76 * w, h],
                true,
            );
        }
        tracery(
            s,
            STONE,
            Vec3::new(x, 12.4, front),
            Vec2::NEG_Y,
            [0.6 * w, 3.8],
        );
        if s.near() && i % 2 == 0 {
            s.block(STONE, [x, front + 1.2, 1.8, 2.4], eaves, eaves + 3.);
            s.taper(
                SLATE,
                [x, front + 1.2, 2., 2.8],
                eaves + 3.,
                eaves + 6.6,
                [0., 0.],
            );
            s.light(
                DARK,
                Vec3::new(x, eaves + 0.6, front),
                Vec2::NEG_Y,
                [0.9, 2.],
                true,
            );
        }
    }
    if new {
        s.block(STONE, [8.5, front - 0.8, 31., 1.6], 0., 11.8);
        let p = Vec2::new(8.5, front + 0.4);
        s.block(STONE, [p.x, p.y, 4.4, 4.4], 11., 31.);
        s.louvres(p, 2.2, [2., 1.1, 26., 3.4], true);
        s.post(SLATE, p, &[(2.9, 31.), (2., 35.), (1., 38.)], 8);
        s.post(STONE, p, &[(1., 38.), (1., 41.)], 8);
        s.steep(SLATE, p, [1.3, 41., 48.], 8);
    }
}

/// The bakers' house on the corner: flat, with a small dome and a trumpet.
fn king_of_spain(s: &mut Site) {
    let house = Range {
        walls: Walls {
            wall: WARM,
            trim: STONE,
            roof: COPPER,
            pane: PANE,
        },
        plan: [64., 21., 19., 14.],
        foot: 0.,
        eaves: 18.,
        ridge: 19.2,
        top: Top::Flat,
        rows: &[[1.2, 3.8], [7., 4.2], [13., 3.4]],
        wide: 1.5,
        bay: 2.,
        arched: false,
        dormers: false,
        chimneys: 0,
    };
    house.build(s);
    let p = Vec2::new(57.5, 21.);
    s.post(STONE, p, &[(2.6, 18.), (2.6, 21.6)], 8);
    s.post(
        COPPER,
        p,
        &[
            (2.9, 21.6),
            (2.5, 23.6),
            (1.2, 25.),
            (0.5, 25.4),
            (0.5, 26.6),
            (0., 27.4),
        ],
        8,
    );
    s.post(GOLD, p, &[(0.2, 27.), (0.3, 28.2), (0., 29.)], 5);
    for z in [15., 27.] {
        s.post(
            GOLD,
            Vec2::new(55.4, z),
            &[(0.3, 19.), (0.4, 20.4), (0., 21.6)],
            5,
        );
    }
}

/// The house of the Dukes of Brabant: seven houses behind one front.
fn dukes(s: &mut Site) {
    let house = Range {
        walls: Walls {
            wall: STONE,
            trim: WARM,
            roof: SLATE,
            pane: PANE,
        },
        plan: [-65.5, 14., 18., 50.],
        foot: 0.,
        eaves: 17.5,
        ridge: 24.,
        top: Top::Mansard,
        rows: &[[1.6, 3.4], [6.6, 4.], [12., 3.6]],
        wide: 1.5,
        bay: 2.6,
        arched: false,
        dormers: true,
        chimneys: 0,
    };
    house.build(s);
    s.placed(Vec2::new(-56.2, 14.), facing(Vec2::X), |s| {
        for i in 0..if s.near() { 20 } else { 0 } {
            let x = 48. * (i as f32 / 19. - 0.5);
            s.block(WARM, [x, 0., 0.7, 0.5], 5.6, 16.8);
            s.block(GOLD, [x, 0.05, 0.9, 0.6], 16., 16.7);
        }
        let line: Vec<_> = (0..=10)
            .map(|i| Vec2::from_angle(PI * i as f32 / 10.) * Vec2::new(10., 4.6))
            .collect();
        s.pierced(WARM, Vec3::new(0., 17.6, -0.3), Vec2::X, &line, 0.8);
        s.m.collide(Vec3::new(0., 19.4, -0.3), Vec3::new(15., 3.6, 0.8));
        s.medal(GOLD, Vec3::new(0., 19.6, 0.15), Vec2::Y, 1.3);
    });
}

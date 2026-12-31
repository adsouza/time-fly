//! The Residence of the prince-bishops of Würzburg: two blocks with two courts each, and a wide middle
//! between them. `+x` is the front, toward the square; the garden is behind.
use super::*;

const STONE: Colour = [214, 190, 142];
const TRIM: Colour = [232, 214, 172];
const HALF: [f32; 2] = [46., 83.6];
/// Half the width of the court of honour, and where the middle's front stands.
const COURT: f32 = 23.6;
const FRONT: f32 = -11.;
const EAVES: f32 = 19.5;

pub(super) fn residence(s: &mut Site) {
    let ruined = s.phase == Some("ruined");
    s.block(
        FLAGS,
        [0.5 * (HALF[0] + FRONT), 0., HALF[0] - FRONT, 2. * COURT],
        0.,
        LOW,
    );
    s.with_finish(Finish::Plaster, |s| {
        for side in [-1., 1.] {
            for z in [COURT + 7.5, HALF[1] - 7.5] {
                range(s, [0., side * z, 2. * HALF[0], 15.], false, ruined);
            }
            for x in [-38.5, 0., 38.5] {
                let w = if x == 0. { 13. } else { 15. };
                range(s, [x, side * 53.6, w, 60.], true, ruined);
            }
            bow(s, side, ruined);
        }
        middle(s, ruined);
    });
    garden(s);
    if s.phase == Some("gate") {
        railing(s);
    } else {
        fountain(s);
    }
    if ruined {
        let area = [18., 0., 50., 40.];
        s.strewn(STONE, area, 0.4, s.steps(40, 24, 10), 1.6);
    }
}

fn range(s: &mut Site, [x, z, l, w]: [f32; 4], across: bool, ruined: bool) {
    let (yaw, long, wide) = if across { (0.5 * PI, w, l) } else { (0., l, w) };
    s.placed(Vec2::new(x, z), yaw, |s| {
        let plan = [0., 0., long, wide];
        if ruined {
            s.block(STONE, plan, 0., EAVES - 1.);
            burnt(s, STONE, plan, EAVES - 1.);
            for side in [-1., 1.] {
                let ends = [-0.5, 0.5].map(|u| Vec2::new(u * long, side * 0.5 * wide));
                dark(s, ends, Vec2::new(0., side), (long / 5.) as usize);
            }
            return;
        }
        Range {
            walls: Walls {
                wall: STONE,
                trim: TRIM,
                roof: SLATE,
                pane: PANE,
            },
            plan,
            foot: 0.,
            eaves: EAVES,
            ridge: 28.5,
            top: Top::Mansard,
            rows: &[[1.6, 3.2], [6., 1.6], [10., 4.2], [15.6, 1.6]],
            wide: 1.7,
            bay: 4.6,
            arched: false,
            dormers: true,
            chimneys: 3,
        }
        .build(s);
    });
}

fn dark(s: &mut Site, [a, b]: [Vec2; 2], out: Vec2, n: usize) {
    if !s.near() {
        return;
    }
    for i in 0..n {
        let p = a.lerp(b, (i as f32 + 0.5) / n as f32);
        for [y, high] in [[1.6, 3.6], [9.8, 4.8]] {
            s.square_pane(DARK, point(p, y), out, [2., high]);
        }
    }
}

/// The half round room in the middle of each end; the southern one is the court's chapel.
fn bow(s: &mut Site, side: f32, ruined: bool) {
    let n = s.steps(12, 8, 5);
    let line: Vec<Vec2> = (0..=n)
        .map(|i| {
            let v = Vec2::from_angle(PI * i as f32 / n as f32);
            Vec2::new(12. * v.x, side * (HALF[1] - 1. + 9. * v.y))
        })
        .collect();
    let top = if ruined { EAVES - 2. } else { EAVES };
    s.polygon(STONE, &line, 0., top);
    if ruined {
        return;
    }
    let grown: Vec<Vec2> = line.iter().map(|p| *p * Vec2::new(1.05, 1.007)).collect();
    s.polygon(TRIM, &grown, EAVES - 0.8, EAVES + 0.1);
    for (k, y) in [(1., 0.), (0.86, 3.), (0.6, 5.4)] {
        let ring: Vec<Vec2> = line
            .iter()
            .map(|p| {
                Vec2::new(
                    p.x * k,
                    side * (HALF[1] - 1.) + (p.y - side * (HALF[1] - 1.)) * k,
                )
            })
            .collect();
        s.polygon(SLATE, &ring, EAVES + y, EAVES + y + 3.);
    }
    for (i, &p) in line.iter().enumerate().take(n).skip(1) {
        let v = Vec2::from_angle(PI * i as f32 / n as f32) * Vec2::new(1., side);
        if s.near() {
            for [y, high] in [[2., 4.], [9., 5.]] {
                s.light(PANE, point(p + v * 0.15, y), v, [1.7, high], false);
            }
        }
    }
}

/// The part that lived through 1945: the stairs, and the Emperor's Hall over the garden.
fn middle(s: &mut Site, ruined: bool) {
    let deep = FRONT + HALF[0];
    let x = 0.5 * (FRONT - HALF[0]);
    s.block(STONE, [x, 0., deep, 2. * COURT], 0., EAVES + 1.);
    let garden: Vec<Vec2> = [
        (-HALF[0] + 1., -12.),
        (-HALF[0] - 5., -8.),
        (-HALF[0] - 7., -4.),
        (-HALF[0] - 7., 4.),
        (-HALF[0] - 5., 8.),
        (-HALF[0] + 1., 12.),
    ]
    .map(Vec2::from)
    .to_vec();
    s.polygon(STONE, &garden, 0., 23.);
    if ruined {
        // Bare vaults: the roofs burnt off, but Tiepolo's ceilings held.
        s.block(
            [128, 116, 100],
            [x, 0., deep - 1.6, 45.],
            EAVES + 0.4,
            EAVES + 2.,
        );
        s.dome_on([120, 110, 98], [x, 0.], EAVES + 1.9, 9., 2.4);
    } else {
        s.block(
            TRIM,
            [x, 0., deep + 0.6, 2. * COURT + 0.4],
            EAVES + 0.4,
            EAVES + 1.2,
        );
        s.taper(
            SLATE,
            [x, 0., deep, 47.],
            EAVES + 1.2,
            27.,
            [deep - 9., 40.],
        );
        s.taper(SLATE, [x, 0., deep - 9., 40.], 27., 32., [6., 30.]);
        let cap: Vec<Vec2> = garden.iter().map(|p| *p * 1.01).collect();
        s.polygon(TRIM, &cap, 22.4, 23.3);
        s.taper(SLATE, [-HALF[0] + 1., 0., 15., 22.], 23.3, 33., [3., 9.]);
    }
    for (k, z) in bays(42., 9).enumerate() {
        let at = |y: f32| Vec3::new(FRONT, y, z);
        let door = (3..6).contains(&k);
        let c = if ruined { DARK } else { PANE };
        let high = if door { 6. } else { 3.6 };
        s.light(TRIM, at(LOW), Vec2::X, [2.9, high + 0.5], false);
        s.light(
            if door { DARK } else { c },
            at(LOW) + Vec3::X * 0.06,
            Vec2::X,
            [2.2, high],
            false,
        );
        s.light(c, at(10.) + Vec3::X * 0.06, Vec2::X, [2., 5.4], false);
        s.light(
            c,
            Vec3::new(-HALF[0] - 0.05, 10., z),
            Vec2::NEG_X,
            [2., 5.4],
            false,
        );
    }
    // Columns before the three doors carry a balcony, under the bishop's arms.
    for z in [-9.4, -4.7, 4.7, 9.4] {
        s.post(
            TRIM,
            Vec2::new(FRONT + 2.4, z),
            &[(0.7, 0.), (0.6, 7.2), (0.85, 7.6)],
            10,
        );
        s.block(TRIM, [FRONT + 0.4, z, 0.9, 1.1], 8.6, EAVES + 0.6);
    }
    s.block(TRIM, [FRONT + 1.6, 0., 3.4, 21.], 7.6, 8.3);
    s.block(TRIM, [FRONT + 3.1, 0., 0.3, 21.], 8.3, 9.4);
    if !ruined {
        let line = [
            Vec2::new(-10.4, 0.),
            Vec2::new(10.4, 0.),
            Vec2::new(0., 5.2),
        ];
        s.relief(
            TRIM,
            Vec3::new(FRONT + 0.3, EAVES + 1.2, 0.),
            Vec2::X,
            &line,
            1.2,
        );
        s.medal(GOLD, Vec3::new(FRONT + 1.6, EAVES + 3., 0.), Vec2::X, 1.3);
        for z in [-20., -10.4, 0., 10.4, 20.] {
            let lift = if z == 0. { 5.2 } else { 0. };
            s.figure(TRIM, Vec2::new(FRONT + 0.2, z), EAVES + 1.2 + lift, 2.2);
        }
    }
}

fn garden(s: &mut Site) {
    let x = -78.;
    s.block([198, 184, 152], [x, 0., 42., 74.], 0., LOW);
    let n = s.steps(28, 18, 10);
    s.post(
        [112, 142, 78],
        Vec2::new(x, 0.),
        &[(12., LOW - 0.2), (12., LOW + 0.1)],
        n,
    );
    s.post(TRIM, Vec2::new(x, 0.), &[(5., LOW), (5., LOW + 0.5)], n);
    s.post(WATER, Vec2::new(x, 0.), &[(4.5, LOW), (4.5, LOW + 0.56)], n);
    for side in [-1., 1.] {
        for u in [-11., 11.] {
            s.block(
                [112, 142, 78],
                [x + u, side * 24., 17., 18.],
                LOW - 0.2,
                LOW + 0.1,
            );
            for (a, b) in [(-6.5, -7.), (-6.5, 7.), (6.5, -7.), (6.5, 7.)] {
                let p = Vec2::new(x + u + a, side * 24. + b);
                s.steep([62, 92, 58], p, [1.3, LOW, LOW + 4.6], s.steps(8, 6, 4));
            }
        }
    }
}

/// Franconia and three artists, given to the regent in 1894.
fn fountain(s: &mut Site) {
    let p = Vec2::new(66., 0.);
    let n = s.steps(24, 16, 8);
    s.post(FLAGS, p, &[(8.6, 0.), (8.6, LOW)], n);
    s.post([190, 184, 172], p, &[(6.6, LOW), (6.6, 1.7)], n);
    s.post(WATER, p, &[(6.1, LOW), (6.1, 1.76)], n);
    s.post(
        [190, 184, 172],
        p,
        &[(2.8, 1.), (2.4, 3.6), (1.2, 4.2), (1., 7.4), (1.4, 7.8)],
        12,
    );
    s.figure([96, 130, 112], p, 7.8, 3.2);
    for i in 0..3 {
        let v = Vec2::from_angle(TAU * i as f32 / 3.);
        s.figure([96, 130, 112], p + v * 1.9, 3.6, 1.9);
    }
}

/// The iron gates that shut the court of honour off from the square until 1821.
fn railing(s: &mut Site) {
    let x = HALF[0] - 1.;
    for z in [-20., -12., -4., 4., 12., 20.] {
        s.block(TRIM, [x, z, 1.6, 1.6], 0., 5.);
        s.figure(TRIM, Vec2::new(x, z), 5., 2.);
    }
    for (a, b) in [
        (-23., -20.),
        (-20., -12.),
        (-12., -4.),
        (4., 12.),
        (12., 20.),
        (20., 23.),
    ] {
        let n = if s.near() {
            ((b - a) / 0.7) as usize
        } else {
            0
        };
        for i in 0..=n {
            let z = a + (b - a) * (i as f32 / n.max(1) as f32);
            s.block([54, 56, 62], [x, z, 0.12, 0.12], LOW, 4.);
        }
        for y in [1.2, 3.6] {
            s.block(GOLD, [x, 0.5 * (a + b), 0.16, b - a], y, y + 0.16);
        }
    }
}

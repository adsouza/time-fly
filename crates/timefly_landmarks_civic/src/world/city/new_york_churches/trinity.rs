//! Trinity Church on Broadway, at the head of Wall Street: the second church, of 1790, and
//! Upjohn's, of 1846, whose spire stood over every other roof in the city until 1890.
//!
//! `+x` runs to Broadway and `+z` south; the anchor is the tower's middle. Upjohn's plan is
//! OpenStreetMap's, and its heights are measured in Stacy's photograph of 1863 against the
//! recorded 281 feet. The second church follows a drawing of the 1830s, scaled to its recorded
//! 200 feet. Guesses: the plan of the second church, the backs of both, and the vestry's roof.
use super::*;
use crate::stained::PARIS;

/// New Jersey brownstone: as cut, black with a century's soot, and cleaned.
const FRESH: Colour = [152, 116, 96];
const SOOT: Colour = [82, 72, 66];
const CLEANED: Colour = [138, 100, 82];
const LEAD: Colour = [162, 164, 160];
/// The second church's rubble, its white woodwork and its shingled spire.
const RUBBLE: Colour = [146, 136, 120];
const WOODWORK: Colour = [214, 208, 194];
const SHINGLES: Colour = [168, 164, 154];
const PANES: Colour = [70, 78, 82];
const CLOCK: Colour = [214, 184, 96];

/// Half the core of the tower, and the heights at which its buttresses step in.
const CORE: f32 = 4.85;
const STEPS: [f32; 3] = [16., 26.5, 36.];
const PARAPET: f32 = 46.;
/// The nave's side walls, its bays and the aisles' walls.
const NAVE: f32 = 6.85;
const AISLE: f32 = 12.5;
const FIRST_PIER: f32 = -12.7;
const BAY: f32 = 4.97;
const BACK: f32 = -45.6;

const HALL: Hall = Hall {
    along: Along::X,
    run: [BACK, -4.],
    across: [-NAVE, NAVE],
    foot: 0.,
    eaves: 23.6,
    ridge: 27.6,
    eave: 0.,
};

/// How far the church had grown.
#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Age {
    Upjohn,
    Vestry,
    AllSaints,
    Manning,
    Cleaned,
}

pub(super) fn draw(s: &mut Site) -> Option<()> {
    let age = match s.phase? {
        "second" => {
            second(s);
            return Some(());
        }
        "upjohn" => Age::Upjohn,
        "vestry" => Age::Vestry,
        "all-saints" => Age::AllSaints,
        "manning" => Age::Manning,
        "cleaned" => Age::Cleaned,
        _ => return None,
    };
    let stone = match age {
        Age::Upjohn | Age::Vestry => FRESH,
        Age::AllSaints | Age::Manning => SOOT,
        Age::Cleaned => CLEANED,
    };
    let glass = Tracery {
        bars: stone,
        trim: stone,
        glass: PARIS,
        lights: 2,
    };
    nave(s, stone, &glass);
    for side in [-1., 1.] {
        aisle(s, stone, &glass, side);
        porch(s, stone, side);
    }
    tower(s, stone, &glass);
    spire(s, stone);
    if age >= Age::Vestry {
        vestry(s, stone);
    }
    if age >= Age::AllSaints {
        let chapel = Hall {
            along: Along::X,
            run: [-53.4, -28.4],
            across: [-18.1, -12.3],
            foot: 0.,
            eaves: 11.,
            ridge: 15.,
            eave: 0.35,
        };
        wing(s, stone, &glass, &chapel, Vec2::NEG_Y);
    }
    if age >= Age::Manning {
        let offices = Hall {
            along: Along::X,
            run: [-55., -29.],
            across: [15.1, 25.7],
            foot: 0.,
            eaves: 12.5,
            ridge: 17.,
            eave: 0.35,
        };
        wing(s, stone, &glass, &offices, Vec2::Y);
        s.block(stone, [-37.3, 13.8, 16.6, 2.8], 0., 12.);
    }
    Some(())
}

/// The clerestory: a tall pointed window in each bay, a pier with a pinnacle between them, and
/// battlements before a low lead roof.
fn nave(s: &mut Site, stone: Colour, glass: &Tracery) {
    HALL.draw(s, stone, LEAD, 0.5);
    for side in [-1.0_f32, 1.] {
        let wall = HALL.wall(Vec2::Y * side, s.lod);
        for i in 0..7 {
            let x = FIRST_PIER + BAY * (0.5 - i as f32);
            let u = along(&wall, [x, 0.]);
            glass.lancet(s, &wall, [u, 16.2], [2.5, 5.6]);
        }
        for i in 0..7 {
            let x = FIRST_PIER - BAY * i as f32;
            let u = along(&wall, [x, 0.]);
            proud(s, stone, &wall, [u - 0.45, u + 0.45], [13., 24.6], 0.5);
            pinnacle(s, stone, [x, side * (NAVE + 0.1)], 0.9, [24.6, 27.2, 30.6]);
        }
        parapet(s, stone, &wall, [HALL.run[1] - HALL.run[0], 23.4]);
    }
    let end = HALL.wall(Vec2::NEG_X, s.lod);
    let great = Tracery {
        lights: 4,
        ..*glass
    };
    great.lancet(s, &end, [0., 9.5], [6.4, 11.5]);
    for z in [-NAVE, NAVE] {
        pinnacle(s, stone, [BACK + 0.6, z], 1.4, [0., 27.6, 32.]);
    }
}

/// A battlement along the whole of `wall`, over a string course at `y`.
fn parapet(s: &mut Site, stone: Colour, wall: &Wall, [long, y]: [f32; 2]) {
    let half = 0.5 * long;
    let part = s.m.part(stone);
    wall.bar(part, [-half, half], [y - 0.3, y], [0., 0.35]);
    wall.bar(part, [-half, half], [y, y + 0.7], [-0.3, 0.12]);
    if s.full() {
        let n = (long / 1.7) as usize;
        let part = s.m.part(stone);
        for u in facade::bays(long, n) {
            wall.bar(
                part,
                [u - 0.45, u + 0.45],
                [y + 0.7, y + 1.25],
                [-0.3, 0.12],
            );
        }
    }
}

fn aisle(s: &mut Site, stone: Colour, glass: &Tracery, side: f32) {
    let [a, b] = [BACK, -6.8];
    let mid = 0.5 * (a + b);
    let z = side * 0.5 * (NAVE + AISLE);
    s.with_finish(Finish::Stone, |s| {
        s.block(stone, [mid, z, b - a, AISLE - NAVE + 0.4], 0., 13.6);
    });
    let roof = [
        Vec2::new(side * AISLE, 13.6),
        Vec2::new(side * NAVE, 13.6),
        Vec2::new(side * NAVE, 15.4),
    ];
    extrude(s, LEAD, Along::X, [a, b], &roof);
    let wall = Wall::new([mid, side * AISLE], [0., side], s.lod);
    parapet(s, stone, &wall, [b - a, 13.7]);
    for i in 0..7 {
        let x = FIRST_PIER + BAY * (0.5 - i as f32);
        // The first bay is the porch's.
        if i > 0 {
            let u = along(&wall, [x, 0.]);
            glass.lancet(s, &wall, [u, 4.2], [2.7, 7.4]);
        }
        let x = FIRST_PIER - BAY * i as f32;
        let u = along(&wall, [x, 0.]);
        buttress(s, stone, &wall, u, 0.95, &[[1.5, 5.5], [1., 11.5]]);
        pinnacle(s, stone, [x, side * (AISLE + 0.2)], 0.8, [12., 15.4, 18.]);
    }
}

/// The porch before each side door.
fn porch(s: &mut Site, stone: Colour, side: f32) {
    let (x, z) = (-10.2, side * 15.3);
    let hall = Hall {
        along: Along::Z,
        run: if side > 0. {
            [AISLE, 18.1]
        } else {
            [-18.1, -AISLE]
        },
        across: [x - 3.3, x + 3.3],
        foot: 0.,
        eaves: 4.4,
        ridge: 7.2,
        eave: 0.35,
    };
    hall.draw(s, stone, LEAD, 0.4);
    let front = hall.wall(Vec2::Y * side, s.lod);
    let door = Opening::new(0., 2.5, 0., 4.6, Head::Pointed);
    front.pane(s.m.part(DARK), door, 0.05);
    hood(s, stone, &front, [0., 0.], [2.5, 4.6], Head::Pointed);
    for u in [-3.3, 3.3] {
        pinnacle(s, stone, [x + u, z + side * 2.7], 0.9, [0., 5.6, 8.]);
    }
}

/// The tower: two buttresses at each corner that step in as they climb, the great door, a clock
/// in a diamond and two louvred windows in each side, and an openwork parapet.
fn tower(s: &mut Site, stone: Colour, glass: &Tracery) {
    let square = [0., 0., 2. * CORE, 2. * CORE];
    s.with_finish(Finish::Stone, |s| s.block(stone, square, 0., PARAPET - 1.5));
    for (i, (wall, _)) in Wall::sides(square, s.lod).into_iter().enumerate() {
        let behind = i == 3;
        for side in [-1., 1.] {
            let stages = [
                [2.15, STEPS[0]],
                [1.4, STEPS[1]],
                [0.75, STEPS[2]],
                [0.45, 43.],
            ];
            buttress(s, stone, &wall, side * (CORE - 0.75), 1.5, &stages);
        }
        for y in [STEPS[0] + 1.6, STEPS[1] + 1.4, PARAPET - 1.7] {
            let reach = CORE - 1.5;
            wall.rib(s.m.part(stone), [-reach, reach], [y - 0.4, y], 0.35);
        }
        for u in [-1.3, 1.3] {
            let bell = Opening::new(u, 1.65, 33., 40.4, Head::Pointed);
            wall.pane(s.m.part(DARK), bell, 0.05);
            hood(s, stone, &wall, [u, 33.], [1.65, 7.4], Head::Pointed);
            if s.full() {
                let part = s.m.part(stone);
                wall.rib(part, [u - 0.09, u + 0.09], [33., 39.4], 0.12);
                for k in 0..9 {
                    let y = 33.5 + 0.65 * k as f32;
                    wall.rib(part, [u - 0.8, u + 0.8], [y, y + 0.12], 0.14);
                }
            }
            if s.near() {
                wall.gable(s.m.part(stone), [u, 2.3], [40.2, 1.9], 0.25);
            }
        }
        clock(s, stone, &wall, 28.8);
        crown(s, stone, &wall);
        if behind {
            continue;
        }
        if i == 2 {
            front(s, stone, glass, &wall);
        } else if s.near() {
            for u in [-1.2, 1.2] {
                let slit = Opening::new(u, 0.9, 17.8, 20.6, Head::Pointed);
                wall.pane(s.m.part(DARK), slit, 0.05);
                hood(s, stone, &wall, [u, 17.8], [0.9, 2.8], Head::Pointed);
            }
        }
    }
    for x in [-1.0_f32, 1.] {
        for z in [-1.0_f32, 1.] {
            let p = [x * (CORE - 0.65), z * (CORE - 0.65)];
            pinnacle(s, stone, p, 2.0, [PARAPET - 3., 50.4, 55.4]);
            // A flying buttress from each pinnacle to the spire.
            let from = Vec3::new(p[0], 49.4, p[1]);
            let to = Vec3::new(0.42 * p[0], 52.6, 0.42 * p[1]);
            s.beam(stone, from, to, 0.3);
            for q in [
                [x * (CORE + 0.35), z * (CORE - 0.75)],
                [x * (CORE - 0.75), z * (CORE + 0.35)],
            ] {
                pinnacle(s, stone, q, 0.7, [42., 44.2, 46.4]);
            }
        }
    }
}

/// The main door on Broadway under its deep arch and gable, and the great window over it.
fn front(s: &mut Site, stone: Colour, glass: &Tracery, wall: &Wall) {
    let reach = CORE - 1.5;
    proud(s, stone, wall, [-reach, reach], [0., 8.4], 1.5);
    let ahead = Wall {
        at: wall.at + wall.out * 1.5,
        ..*wall
    };
    let mut open = [3.9, 7.4];
    let shades = [stone, DARK];
    ahead.pane(
        s.m.part(shades[1]),
        Opening::new(0., open[0], 0., open[1], Head::Pointed),
        0.04,
    );
    hood(s, stone, &ahead, [0., 0.], open, Head::Pointed);
    if s.near() {
        open = [open[0] - 1.1, open[1] - 1.2];
        let doors = Opening::new(0., open[0], 0., open[1], Head::Pointed);
        ahead.pane(s.m.part([112, 88, 52]), doors, 0.08);
        ahead.frame(s.m.part(stone), doors, 0.3, 0.14);
    }
    ahead.gable(s.m.part(stone), [0., 2. * reach], [8.4, 3.2], 0.);
    raking(
        s,
        stone,
        &ahead,
        [reach, 8.4, 3.2],
        [-0.1, 0.45],
        [-1.5, 0.15],
    );
    let great = Tracery {
        lights: 4,
        ..*glass
    };
    great.lancet(s, wall, [0., 11.8], [4.1, 9.6]);
}

/// A gilded dial in a diamond of stone.
fn clock(s: &mut Site, stone: Colour, wall: &Wall, y: f32) {
    let ahead = point(wall.out, 0.);
    let ring = |n: usize, r: f32, off: f32| -> Vec<Vec3> {
        (0..n)
            .map(|k| {
                let v = radial(k, n) * r;
                wall.point(v.x, y + v.y, off)
            })
            .collect()
    };
    if s.near() {
        face(s.m.part(stone), &ring(4, 2.9, 0.25), ahead);
        face(s.m.part(DARK), &ring(16, 1.75, 0.3), ahead);
    }
    let dial = ring(s.steps(16, 12, 8), 1.6, 0.34);
    face(s.m.part(CLOCK), &dial, ahead);
    if s.near() {
        face(s.m.part(DARK), &ring(16, 1.15, 0.37), ahead);
        let hands = s.m.part(CLOCK);
        wall.rib(hands, [-0.07, 0.07], [y, y + 1.05], 0.42);
        wall.rib(hands, [0., 0.7], [y - 0.07, y + 0.07], 0.42);
    }
}

/// The openwork parapet round the tower's head.
fn crown(s: &mut Site, stone: Colour, wall: &Wall) {
    let reach = CORE - 1.4;
    let part = s.m.part(stone);
    wall.bar(
        part,
        [-reach, reach],
        [PARAPET - 1.6, PARAPET - 1.2],
        [-0.4, 0.4],
    );
    wall.bar(
        part,
        [-reach, reach],
        [PARAPET - 0.1, PARAPET + 0.2],
        [-0.2, 0.2],
    );
    let n = s.steps(9, 5, 0);
    let part = s.m.part(stone);
    for u in facade::bays(2. * reach, n) {
        wall.bar(
            part,
            [u - 0.13, u + 0.13],
            [PARAPET - 1.3, PARAPET],
            [-0.12, 0.12],
        );
    }
    let part = s.m.part(stone);
    for u in facade::bays(2. * reach, n) {
        wall.bar(
            part,
            [u - 0.3, u + 0.3],
            [PARAPET + 0.2, PARAPET + 0.8],
            [-0.15, 0.15],
        );
    }
}

/// The eight-sided stone spire, its edges set with crockets, two rings of little gabled windows
/// on it, and a gilded cross.
fn spire(s: &mut Site, stone: Colour) {
    let [lo, tip, half] = [PARAPET - 1.5, 83.4, 4.15];
    let at = |y: f32| half * (tip - y) / (tip - lo);
    s.with_finish(Finish::Stone, |s| {
        turned(s, stone, [0., 0.], 8, &[(half, lo), (0.16, tip)]);
    });
    turned(
        s,
        stone,
        [0., 0.],
        8,
        &[(0.2, tip - 0.6), (0.42, tip), (0.2, tip + 0.5)],
    );
    cross(s, GOLD, [0., 0.], [tip, 85.6], Along::Z);
    if !s.near() {
        return;
    }
    for (foot, high, k0) in [(47., 6.4, 0), (57.5, 3.6, 1)] {
        for k in (k0..8).step_by(2) {
            let way = TAU * k as f32 / 8.;
            let r = at(foot);
            let wall = Wall::round(Vec2::ZERO, r, way, s.lod);
            let wide = 0.62 * r;
            let part = s.m.part(stone);
            wall.bar(
                part,
                [-0.5 * wide, 0.5 * wide],
                [foot, foot + 0.6 * high],
                [-1., 0.15],
            );
            wall.gable(
                part,
                [0., 1.15 * wide],
                [foot + 0.6 * high, 0.4 * high],
                0.2,
            );
            let light = Opening::new(
                0.,
                0.55 * wide,
                foot + 0.3,
                foot + 0.58 * high,
                Head::Pointed,
            );
            wall.pane(s.m.part(DARK), light, 0.18);
        }
    }
    let n = s.steps(24, 12, 0);
    let grow = 1. / (PI / 8.).cos();
    for k in 0..8 {
        let way = Vec2::from_angle(TAU * (k as f32 + 0.5) / 8.);
        for i in 0..n {
            let y = lo + 2. + (tip - lo - 3.) * i as f32 / n as f32;
            let r = at(y) * grow;
            let p = way * (r + 0.12);
            let size = Vec3::new(0.2, 0.17, 0.2);
            let c = point(p, y);
            crate::parts::block(s.m.part(stone), c - size, c + size);
        }
    }
}

/// The one-storeyed vestry behind the chancel, of 1877.
fn vestry(s: &mut Site, stone: Colour) {
    let [x0, x1] = [-53., BACK];
    s.with_finish(Finish::Stone, |s| {
        s.block(stone, [0.5 * (x0 + x1), 1.3, x1 - x0, 27.6], 0., 7.4);
        s.block(stone, [-54.8, -8.8, 3.6, 6.4], 0., 6.4);
    });
    let roof = [
        Vec2::new(-12.6, 7.4),
        Vec2::new(15.2, 7.4),
        Vec2::new(1.3, 9.),
    ];
    extrude(s, LEAD, Along::X, [x0, x1], &roof);
    let wall = Wall::new([x0, 1.3], [-1., 0.], s.lod);
    for u in [-9., -4., 1., 6.] {
        s.window(
            [PANES, stone],
            wall,
            Opening::new(u, 1.5, 2., 5., Head::Pointed),
        );
    }
}

/// A gabled wing along the church's side, with pointed windows toward `out`.
fn wing(s: &mut Site, stone: Colour, glass: &Tracery, hall: &Hall, out: Vec2) {
    hall.draw(s, stone, LEAD, 0.4);
    let wall = hall.wall(out, s.lod);
    let long = hall.run[1] - hall.run[0];
    for u in facade::bays(long, 5) {
        glass.lancet(s, &wall, [u, 3.4], [2.3, 5.6]);
    }
    for i in 0..=5 {
        let u = long * (i as f32 / 5. - 0.5) * 0.97;
        buttress(
            s,
            stone,
            &wall,
            u,
            0.8,
            &[[1., 4.5], [0.6, hall.eaves - 1.4]],
        );
    }
    let end = hall.wall(Vec2::NEG_X, s.lod);
    let great = Tracery {
        lights: 4,
        ..*glass
    };
    great.lancet(s, &end, [0., 4.4], [3.2, 6.6]);
}

/// The second church: a rubble hall with tall pointed windows and a tower toward Broadway, a
/// round porch at its foot and a tall shingled spire.
fn second(s: &mut Site) {
    let hall = Hall {
        along: Along::X,
        run: [-34., 1.],
        across: [-11., 11.],
        foot: 0.,
        eaves: 12.6,
        ridge: 17.6,
        eave: 0.35,
    };
    hall.draw(s, RUBBLE, SHINGLES, 0.3);
    for side in [-1.0_f32, 1.] {
        let wall = hall.wall(Vec2::Y * side, s.lod);
        for u in facade::bays(32.6, 6) {
            old_window(s, &wall, u, [1.9, 2.6, 9.6]);
        }
        let part = s.m.part(WOODWORK);
        wall.rib(part, [-17.5, 17.5], [11.4, 12.], 0.4);
        wall.rib(part, [-17.5, 17.5], [12., 12.6], 0.9);
        // The railing over the cornice, with a pinnacle at each bay.
        wall.bar(part, [-17.5, 17.5], [13.7, 13.9], [0.2, 0.5]);
        for u in facade::bays(35., s.steps(48, 24, 0)) {
            let part = s.m.part(WOODWORK);
            wall.bar(part, [u - 0.12, u + 0.12], [12.6, 13.7], [0.28, 0.42]);
        }
        for i in 0..7 {
            let x = -33.6 + 34.2 * i as f32 / 6.;
            pinnacle(s, WOODWORK, [x, side * 11.4], 0.7, [12.6, 14.2, 17.2]);
        }
    }
    let front = hall.wall(Vec2::X, s.lod);
    for u in [-7.4, 7.4] {
        old_window(s, &front, u, [1.9, 2.6, 9.6]);
    }
    for wall in [front, hall.wall(Vec2::NEG_X, s.lod)] {
        wall.rib(s.m.part(WOODWORK), [-11., 11.], [11.8, 12.6], 0.7);
        raking(s, WOODWORK, &wall, [11.7, 12.6, 5.], [0., 0.6], [-0.7, 0.7]);
    }
    let back = hall.wall(Vec2::NEG_X, s.lod);
    old_window(s, &back, 0., [4., 3., 10.6]);
    let square = [1.5, 0., 7.4, 7.4];
    s.with_finish(Finish::Stone, |s| s.block(RUBBLE, square, 0., 30.));
    s.course(WOODWORK, square, [20.2, 20.9], 0.4);
    s.course(WOODWORK, square, [29.4, 30.2], 0.6);
    for (i, (wall, _)) in Wall::sides(square, s.lod).into_iter().enumerate() {
        louvre(s, &wall, [1.6, 22.8, 27.8]);
        if i == 2 {
            louvre(s, &wall, [1.6, 14.2, 18.4]);
        }
        let part = s.m.part(WOODWORK);
        wall.bar(part, [-3.8, 3.8], [31.2, 31.4], [0., 0.3]);
        for u in facade::bays(7.6, s.steps(14, 7, 0)) {
            let part = s.m.part(WOODWORK);
            wall.bar(part, [u - 0.1, u + 0.1], [30.2, 31.2], [0.08, 0.22]);
        }
    }
    for x in [-2.1, 5.1] {
        for z in [-3.6, 3.6] {
            pinnacle(s, WOODWORK, [x, z], 0.9, [30., 32.2, 37.4]);
        }
    }
    turned(s, SHINGLES, [1.5, 0.], 8, &[(3.05, 30.2), (0.12, 59.4)]);
    turned(
        s,
        GOLD,
        [1.5, 0.],
        8,
        &[(0.1, 59.2), (0.32, 59.6), (0.06, 60.)],
    );
    s.block(GOLD, [1.5, 0., 0.08, 1.4], 60., 60.2);
    s.block(GOLD, [1.5, 0., 0.1, 0.1], 59.8, 61.);
    // The half-round porch, on clustered columns, under a little dome.
    let c = Vec2::new(5.2, 0.);
    turned(
        s,
        WOODWORK,
        c.into(),
        16,
        &[(3.7, 7.6), (3.9, 8.4), (3.9, 8.7)],
    );
    turned(
        s,
        SHINGLES,
        c.into(),
        16,
        &[(2.1, 8.7), (2., 9.6), (1.4, 10.6), (0., 11.1)],
    );
    for k in [-2, -1, 1, 2] {
        let p = c + Vec2::from_angle(0.62 * k as f32) * 3.4;
        turned(s, WOODWORK, p.into(), 8, &[(0.26, 0.), (0.24, 7.6)]);
    }
    turned(s, WOODWORK, c.into(), 16, &[(3.9, 0.), (3.9, 0.6)]);
    let door = Wall::new([5.2, 0.], [1., 0.], s.lod);
    door.pane(
        s.m.part(DARK),
        Opening::new(0., 1.8, 0.6, 5., Head::Pointed),
        0.05,
    );
}

/// A pointed window of small clear panes in a white frame.
fn old_window(s: &mut Site, wall: &Wall, u: f32, [wide, lo, hi]: [f32; 3]) {
    let o = Opening::new(u, wide, lo, hi, Head::Pointed);
    wall.pane(s.m.part(PANES), o, 0.05);
    hood(s, WOODWORK, wall, [u, lo], [wide, hi - lo], Head::Pointed);
    if s.full() {
        let part = s.m.part(WOODWORK);
        for i in 1..4 {
            let x = u + wide * (i as f32 / 4. - 0.5);
            wall.rib(part, [x - 0.03, x + 0.03], [lo, hi - 0.6 * wide], 0.1);
        }
        let n = ((hi - lo) / 0.8) as usize;
        for i in 1..n {
            let y = lo + 0.8 * i as f32;
            let half = if y > hi - 0.87 * wide { 0.3 } else { 0.5 } * wide;
            wall.rib(part, [u - half, u + half], [y - 0.03, y + 0.03], 0.1);
        }
    }
}

fn louvre(s: &mut Site, wall: &Wall, [wide, lo, hi]: [f32; 3]) {
    let o = Opening::new(0., wide, lo, hi, Head::Pointed);
    wall.pane(s.m.part(DARK), o, 0.05);
    hood(s, WOODWORK, wall, [0., lo], [wide, hi - lo], Head::Pointed);
}

//! The Cathedral of St. John the Divine on Amsterdam Avenue, the largest cathedral there is and
//! never finished: a round-arched choir and crossing of 1911, a Gothic nave and west front of
//! 1941, one tower begun in 1982, a third of one transept and none of the other.
//!
//! `+x` runs from the west front to the apse and `+z` south. The plan is OpenStreetMap's; the
//! lengths and the ridge of 177 feet are the city's landmark report's, and the front's storeys
//! are measured in photographs, as are the nave's stepped sides. No photograph of the choir or the
//! crossing was at hand: those follow the report's words and a guide of 1920, so the sizes of the
//! choir's windows, its chapels' heights and the crossing's plain walls are guesses. So is how far
//! the nave had risen in 1929.
use super::*;
use crate::stained::PARIS;
use std::f32::consts::FRAC_PI_2;

/// Mohegan granite, the darker granite of the bare crossing, and the front's weathered parts.
const GRANITE: Colour = [172, 162, 142];
const ROUGH: Colour = [138, 132, 122];
const LIMESTONE: Colour = [190, 182, 164];
const DARK_STONE: Colour = [92, 86, 78];
/// The new stone of the south tower.
const FRESH: Colour = [204, 196, 180];
const CEMENT: Colour = [160, 156, 148];
const COPPER: Colour = [146, 160, 150];
const NEW_COPPER: Colour = [142, 96, 70];
const LEAD: Colour = [128, 132, 132];
const BRONZE: Colour = [74, 88, 76];
const PANES: Colour = [58, 64, 72];

/// The west front: its face, its back, half its width and its cornice.
const FACE: f32 = -87.;
const BEHIND: f32 = -73.;
const HALF: f32 = 28.9;
const CORNICE: f32 = 45.4;
/// The nave's walls: the clerestory's, the chapels', and where it meets the crossing.
const CLERESTORY: f32 = 11.;
const CHAPELS: f32 = 21.2;
const AISLE: f32 = 4.4;
const WEST: f32 = -10.;
const EAVES: f32 = 43.;
const RIDGE: f32 = 54.;
/// The crossing's middle and half of the square its arches stand on.
const CROSS: f32 = 11.6;
const SQUARE: f32 = 18.6;
/// The choir's half width inside its chapels, its eaves, and the middle of its round end.
const CHOIR: f32 = 10.6;
const CHOIR_EAVES: f32 = 38.;
const CHOIR_RIDGE: f32 = 47.;
const APSE: f32 = 63.;

/// How far the cathedral had grown.
#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Age {
    Choir,
    Rising,
    Nave,
    Tower,
    Copper,
}

pub(super) fn draw(s: &mut Site) -> Option<()> {
    let age = match s.phase? {
        "choir" => Age::Choir,
        "rising" => Age::Rising,
        "nave" => Age::Nave,
        "tower" => Age::Tower,
        "copper" => Age::Copper,
        _ => return None,
    };
    choir(s);
    radiating(s);
    crossing(s, age);
    if age >= Age::Rising {
        transept(s, age);
    }
    match age {
        Age::Choir => {}
        Age::Rising => half_built(s),
        _ => {
            nave(s);
            front(s);
        }
    }
    if age >= Age::Tower {
        south_tower(s);
    }
    Some(())
}

fn glazing() -> Tracery {
    Tracery {
        bars: LIMESTONE,
        trim: LIMESTONE,
        glass: PARIS,
        lights: 2,
    }
}

/// The choir: a tall hall with a round end over a ring of chapels, under a hipped roof on which
/// Gabriel blows his trumpet to the east.
fn choir(s: &mut Site) {
    let straight = [CROSS + SQUARE + 2., APSE];
    let mid = 0.5 * (straight[0] + straight[1]);
    let long = straight[1] - straight[0];
    s.with_finish(Finish::Stone, |s| {
        s.block(GRANITE, [mid, 0., long, 2. * CHOIR], 0., CHOIR_EAVES);
        // The aisle round it, as high as the chapels' roofs.
        s.block(GRANITE, [mid, 0., long, 2. * 18.], 0., 20.);
        turned(
            s,
            GRANITE,
            [APSE, 0.],
            14,
            &[(CHOIR, 0.), (CHOIR, CHOIR_EAVES)],
        );
        turned(s, GRANITE, [APSE, 0.], 14, &[(15.5, 0.), (15.5, 18.)]);
    });
    turned(s, LEAD, [APSE, 0.], 14, &[(15.7, 18.), (CHOIR - 0.2, 21.)]);
    let line = [
        Vec2::new(CHOIR + 0.4, CHOIR_EAVES),
        Vec2::new(0., CHOIR_RIDGE),
        Vec2::new(-CHOIR - 0.4, CHOIR_EAVES),
    ];
    extrude(s, LEAD, Along::X, straight, &line);
    turned(
        s,
        LEAD,
        [APSE, 0.],
        14,
        &[(CHOIR + 0.4, CHOIR_EAVES), (0., CHOIR_RIDGE)],
    );
    for side in [-1.0_f32, 1.] {
        let wall = Wall::new([mid, side * CHOIR], [0., side], s.lod);
        for u in facade::bays(long, 3) {
            glazing().lancet(s, &wall, [u, 25.], [5.2, 8.6]);
        }
        let part = s.m.part(LIMESTONE);
        wall.bar(
            part,
            [-0.5 * long, 0.5 * long],
            [CHOIR_EAVES - 0.8, CHOIR_EAVES + 0.9],
            [0., 0.6],
        );
        for i in 0..=3 {
            let u = long * (i as f32 / 3. - 0.5);
            buttress(
                s,
                GRANITE,
                &wall,
                u.clamp(1. - 0.5 * long, 0.5 * long - 1.),
                1.8,
                &[[3.4, 29.], [1.6, 36.]],
            );
            let p = wall.point(u.clamp(1. - 0.5 * long, 0.5 * long - 1.), 0., 1.);
            pinnacle(s, LIMESTONE, [p.x, p.z], 1.6, [35., 41.5, 45.]);
        }
    }
    // Between the clerestory windows of the round end stand gabled buttresses with turrets.
    for k in 0..5 {
        let wall = Wall::round(Vec2::new(APSE, 0.), CHOIR, spoke(k as f32 + 1.), s.lod);
        glazing().lancet(s, &wall, [0., 25.], [3.8, 8.6]);
    }
    for k in 0..6 {
        let way = Vec2::from_angle(spoke(k as f32 + 0.5));
        let ends = [way * (CHOIR - 0.4), way * (CHOIR + 4.4)].map(|p| p + Vec2::new(APSE, 0.));
        s.with_finish(Finish::Stone, |s| s.strip(GRANITE, ends, [0., 27.5], 1.7));
        let p = Vec2::new(APSE, 0.) + way * (CHOIR + 0.7);
        pinnacle(s, LIMESTONE, p.into(), 1.7, [0., 41.5, 45.5]);
    }
    s.figure(BRONZE, Vec2::new(APSE + 0.4, 0.), CHOIR_RIDGE - 0.5, 2.9);
}

/// The bearing of the `k`th of the seven chapels round the apse, the fourth due east.
fn spoke(k: f32) -> f32 {
    (k - 3.) * PI / 6.5
}

/// The seven chapels, one for each of the peoples who came to New York: each with its own plan,
/// a tall window at its end, buttresses and a battlement or a gable.
fn radiating(s: &mut Site) {
    for k in 0..7_usize {
        let way = Vec2::from_angle(spoke(k as f32));
        let c = Vec2::new(APSE, 0.);
        match k {
            // St. James and St. Ansgarius lie along the choir, both far bigger than the rest.
            0 | 6 => {
                let side = if k == 6 { 1. } else { -1. };
                let depth = if k == 6 { 12.6 } else { 8.2 };
                let z = side * (21. + 0.5 * depth);
                s.with_finish(Finish::Stone, |s| {
                    s.block(GRANITE, [53.2, z, 21.6, depth], 0., 16.5);
                    s.block(GRANITE, [53.2, side * 19.6, 21.6, 4.], 0., 16.5);
                });
                let wall = Wall::new([53.2, z + side * 0.5 * depth], [0., side], s.lod);
                battlement(s, &wall, 21.6, 16.5);
                for u in facade::bays(21.6, 3) {
                    glazing().lancet(s, &wall, [u, 5.], [3.6, 8.6]);
                }
                for i in 0..=3 {
                    let u = 20. * (i as f32 / 3. - 0.5);
                    post_buttress(s, &wall, u, 16.5);
                }
                let end = Wall::new([64., z], [1., 0.], s.lod);
                battlement(s, &end, depth, 16.5);
                glazing().lancet(s, &end, [0., 5.], [4.2, 9.4]);
            }
            // St. Saviour, the longest, points due east under a gable.
            3 => {
                let hall = Hall {
                    along: Along::X,
                    run: [APSE + 14., 87.2],
                    across: [-5.5, 5.5],
                    foot: 0.,
                    eaves: 16.,
                    ridge: 22.5,
                    eave: 0.3,
                };
                hall.draw(s, GRANITE, LEAD, 0.6);
                let east = hall.wall(Vec2::X, s.lod);
                glazing().lancet(s, &east, [0., 5.], [5., 11.]);
                for side in [-1.0_f32, 1.] {
                    post_buttress(s, &east, side * 4.7, 17.);
                    let wall = hall.wall(Vec2::Y * side, s.lod);
                    for u in facade::bays(9.6, 2) {
                        glazing().lancet(s, &wall, [u, 5.], [2.6, 8.]);
                    }
                }
                cross(s, LIMESTONE, [86.9, 0.], [22.6, 25.2], Along::Z);
            }
            _ => {
                let mid = c + way * 17.;
                let reach = 21.8;
                s.with_finish(Finish::Stone, |s| {
                    let ends = [c + way * 13., c + way * reach];
                    s.strip(GRANITE, ends, [0., 15.5], 8.6);
                });
                let end = Wall {
                    at: c + way * reach,
                    out: way,
                    lod: s.lod,
                };
                glazing().lancet(s, &end, [0., 5.], [4.2, 8.6]);
                battlement(s, &end, 8.6, 15.5);
                for side in [-1.0_f32, 1.] {
                    post_buttress(s, &end, side * 3.8, 15.5);
                    let out = Vec2::new(-way.y, way.x) * side;
                    let wall = Wall {
                        at: mid + way * 1.6 + out * 4.3,
                        out,
                        lod: s.lod,
                    };
                    battlement(s, &wall, 6., 15.5);
                }
            }
        }
    }
}

fn battlement(s: &mut Site, wall: &Wall, long: f32, y: f32) {
    let part = s.m.part(LIMESTONE);
    wall.bar(
        part,
        [-0.5 * long, 0.5 * long],
        [y - 0.5, y + 0.8],
        [-0.4, 0.25],
    );
    if s.near() {
        let part = s.m.part(LIMESTONE);
        for u in facade::bays(long, (long / 1.5) as usize) {
            wall.bar(part, [u - 0.4, u + 0.4], [y + 0.8, y + 1.6], [-0.4, 0.25]);
        }
    }
}

/// A chapel's buttress and the pinnacle on it.
fn post_buttress(s: &mut Site, wall: &Wall, u: f32, y: f32) {
    buttress(s, GRANITE, wall, u, 1.3, &[[1.9, 0.55 * y], [1.2, y - 1.]]);
    let p = wall.point(u, 0., 0.5);
    pinnacle(s, LIMESTONE, [p.x, p.z], 1.1, [y - 1.5, y + 1.8, y + 4.]);
}

/// The crossing: four bare granite arches meant to carry a great tower, plain walls closing
/// them, and Guastavino's tiled dome, put up in fifteen weeks of 1909 to last ten years.
fn crossing(s: &mut Site, age: Age) {
    const CROWN: f32 = 43.5;
    let square = [CROSS, 0., 2. * SQUARE, 2. * SQUARE];
    s.with_finish(Finish::Stone, |s| {
        s.block(
            CEMENT,
            [CROSS, 0., 2. * SQUARE - 3., 2. * SQUARE - 3.],
            0.,
            CROWN,
        );
        for dx in [-1.0_f32, 1.] {
            for dz in [-1.0_f32, 1.] {
                let p = [CROSS + dx * (SQUARE - 0.5), dz * (SQUARE - 0.5)];
                s.taper(ROUGH, [p[0], p[1], 7.6, 7.6], 0., 31., [6., 6.]);
                s.taper(ROUGH, [p[0], p[1], 5.4, 5.4], 31., 38.5, [4., 4.]);
            }
        }
    });
    for (i, (wall, _)) in Wall::sides(square, s.lod).into_iter().enumerate() {
        let part = s.m.part(ROUGH);
        let arch = Opening::new(0., 28., 0., 39.5, Head::Round);
        // Each arch is of rough blocks with a flat back on which more was to stand.
        wall.arch(part, arch, [2. * SQUARE - 4., CROWN + 0.6], [-2., 0.4]);
        // To the north and south, where the transepts would open, rows of plain windows.
        if i % 2 == 1 && s.near() {
            let inner = Wall {
                at: wall.at - wall.out * 1.5,
                ..wall
            };
            for u in facade::bays(21., 5) {
                let light = Opening::new(u, 2.2, 26., 33., Head::Round);
                inner.pane(s.m.part(PANES), light, 0.06);
            }
        }
    }
    let roof = if age >= Age::Copper {
        NEW_COPPER
    } else {
        CEMENT
    };
    let dome: Vec<_> = (0..=8)
        .map(|i| {
            let t = i as f32 / 8. * 0.82;
            (
                20.6 * (0.82 - t).sin() / 1.001,
                CROWN + 20.6 * ((0.82 - t).cos() - 0.82_f32.cos()),
            )
        })
        .collect();
    turned(s, roof, [CROSS, 0.], s.steps(32, 20, 12), &dome);
}

/// The third of the north transept that was built: thick walls that stop at the spring of the
/// great arch, under a low roof.
fn transept(s: &mut Site, age: Age) {
    let top = if age == Age::Rising { 9. } else { 14.5 };
    let rect = [CROSS, -31.6, 40., 23.];
    s.with_finish(Finish::Stone, |s| {
        s.block(GRANITE, rect, 0., top);
        for x in [7.4, 23.4] {
            s.block(GRANITE, [x, -45.4, 3.4, 6.], 0., top + 1.2);
        }
        for x in [-6.6, 29.8] {
            s.block(GRANITE, [x, -43.4, 5., 3.6], 0., top + 1.2);
        }
    });
    if age == Age::Rising {
        return;
    }
    s.ridged(LEAD, [CROSS, -31.6, 37., 20.], top, 2.6);
    let north = Wall::new([CROSS + 3.8, -43.1], [0., -1.], s.lod);
    portal(s, &north, 0., [9., 12.4], None);
}

/// What there may have been to see in 1929: walls as high as the chapels, and the front up to
/// its doors' arches.
fn half_built(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        let mid = 0.5 * (FACE + BEHIND);
        for (z, w) in [(-24.4, 9.), (-12.6, 8.), (12.6, 8.), (24.4, 9.)] {
            s.block(GRANITE, [mid, z, BEHIND - FACE, w], 0., 12.);
        }
        for side in [-1.0_f32, 1.] {
            s.block(GRANITE, [-41.5, side * (CHAPELS - 0.8), 63., 1.6], 0., 11.);
            for i in 0..=4 {
                let x = -72. + 15. * i as f32;
                s.block(GRANITE, [x, side * 16.4, 2.2, 10.], 0., 14.);
                s.block(LIMESTONE, [x, side * 8.5, 2., 2.], 0., 13.);
            }
        }
        s.block(ROUGH, [-41.5, 0., 63., 40.], 0., 1.2);
    });
}

/// The nave: chapels along both sides, the aisle over them, and a clerestory whose windows are
/// each two lancets under a rose, all behind buttresses that part it into four double bays.
fn nave(s: &mut Site) {
    let hall = Hall {
        along: Along::X,
        run: [BEHIND, WEST + 3.],
        across: [-CLERESTORY, CLERESTORY],
        foot: 0.,
        eaves: EAVES,
        ridge: RIDGE,
        eave: 0.,
    };
    hall.draw(s, GRANITE, COPPER, 0.);
    let long = hall.run[1] - hall.run[0];
    let double = long / 4.;
    for side in [-1.0_f32, 1.] {
        let wall = hall.wall(Vec2::Y * side, s.lod);
        let low = Wall {
            at: wall.at + wall.out * (CHAPELS - CLERESTORY),
            ..wall
        };
        let mid = 0.5 * (hall.run[0] + hall.run[1]);
        s.with_finish(Finish::Stone, |s| {
            let z = side * 0.5 * (CLERESTORY + CHAPELS);
            let across = CHAPELS - CLERESTORY;
            s.block(GRANITE, [mid, z, long, across], 0., 15.5);
        });
        // Over the chapels the aisle goes on up, with a lancet to each bay.
        let aisle = Wall {
            at: wall.at + wall.out * AISLE,
            ..wall
        };
        s.with_finish(Finish::Stone, |s| {
            let z = side * (CLERESTORY + 0.5 * AISLE);
            s.block(GRANITE, [mid, z, long, AISLE], 15., 25.);
        });
        let part = s.m.part(LIMESTONE);
        let run = [-0.5 * long, 0.5 * long];
        low.bar(part, run, [14.9, 16.9], [-0.4, 0.3]);
        aisle.bar(part, run, [24.4, 25.6], [-0.4, 0.3]);
        wall.bar(part, run, [EAVES - 0.6, EAVES + 1.4], [-0.5, 0.45]);
        for i in 0..8 {
            let u = double * (0.5 * i as f32 + 0.25) - 0.5 * long;
            glazing().lancet(s, &wall, [u, 26.4], [4., 13.7]);
            glazing().lancet(s, &low, [u, 4.6], [3.4, 8.2]);
            let slit = Opening::new(u, 1.7, 17.4, 23.2, Head::Pointed);
            s.window([PANES, LIMESTONE], aisle, slit);
        }
        for i in 0..=8 {
            let u =
                (0.5 * double * i as f32 - 0.5 * long).clamp(1.3 - 0.5 * long, 0.5 * long - 1.3);
            stepped(s, &wall, u, i % 2 == 0);
        }
        // Gabled dormers stand on the roof over each double bay.
        if s.near() {
            for u in facade::bays(long, 4) {
                let p = wall.point(u, 0., -3.6);
                let foot = EAVES + 2.6;
                s.block(COPPER, [p.x, p.z, 1.8, 2.6], foot, foot + 2.4);
                s.ridged(COPPER, [p.x, p.z, 2.2, 2.8], foot + 2.4, 1.4);
            }
        }
    }
}

/// A buttress of the nave's side: it steps in three times on its way to the eaves, where a tall
/// dark pinnacle stands on those between the double bays and a slight one on the rest.
fn stepped(s: &mut Site, wall: &Wall, u: f32, great: bool) {
    let deep = CHAPELS - CLERESTORY + 0.9;
    let p = wall.point(u, 0., 2.2);
    if great {
        let stages = [[deep, 21.], [7.4, 30.], [4., 40.]];
        buttress(s, GRANITE, wall, u, 2.7, &stages);
        spirelet(s, [p.x, p.z], [2., 39., 45., 53.5]);
    } else {
        let stages = [[deep, 18.5], [6.4, 27.], [3.4, 37.]];
        buttress(s, GRANITE, wall, u, 1.7, &stages);
        spirelet(s, [p.x, p.z], [1., 36., 42., 47.5]);
    }
}

/// The west front: five doors, a row of niches over them, the rose of ten thousand pieces of
/// glass and the stumps of two towers.
fn front(s: &mut Site) {
    let mid = 0.5 * (FACE + BEHIND);
    let body = [mid, 0., BEHIND - FACE, 2. * HALF];
    s.with_finish(Finish::Stone, |s| s.block(GRANITE, body, 0., CORNICE));
    let wall = Wall::new([FACE, 0.], [-1., 0.], s.lod);
    let whole = [-HALF, HALF];
    let bands: [([f32; 2], Colour, f32); 3] = [
        ([17., 17.8], DARK_STONE, 0.5),
        ([23.4, 24.2], DARK_STONE, 0.5),
        ([CORNICE - 0.8, CORNICE + 0.7], DARK_STONE, 0.7),
    ];
    for (y, c, out) in bands {
        wall.bar(s.m.part(c), whole, y, [-0.6, out]);
    }
    piers(s, &wall);
    arcade(s, &wall);
    portal(s, &wall, 0., [13., 18.2], Some(25.6));
    for side in [-1.0_f32, 1.] {
        portal(s, &wall, side * 23., [8.6, 12.2], Some(17.6));
        portal(s, &wall, side * 12.7, [5., 9.8], None);
        let glass = Tracery {
            lights: 2,
            ..glazing()
        };
        glass.lancet(s, &wall, [side * 12.7, 26.], [4.4, 13.6]);
        // The blind niches of the towers, each with a slit.
        for u in [-2.3, 2.3] {
            let u = side * 23. + u;
            let niche = Opening::new(u, 3.4, 25.4, 38.4, Head::Pointed);
            wall.pane(s.m.part(LIMESTONE), niche, 0.05);
            hood(s, GRANITE, &wall, [u, 25.4], [3.4, 13.], Head::Pointed);
            let slit = Opening::new(u, 0.9, 30., 34.5, Head::Pointed);
            wall.pane(s.m.part(PANES), slit, 0.12);
            let high = Opening::new(
                u,
                if side > 0. { 2. } else { 0.7 },
                40.4,
                43.4,
                Head::Pointed,
            );
            wall.pane(s.m.part(PANES), high, 0.06);
        }
    }
    let arch = Opening::new(0., 14., 24.4, 42., Head::Pointed);
    wall.pane(s.m.part(LIMESTONE), arch, 0.05);
    hood(s, LIMESTONE, &wall, [0., 24.4], [14., 17.6], Head::Pointed);
    glazing().rose(s, &wall, [0., 31.4], 6., 10);
    gable_stump(s);
}

/// The unfinished gable in the middle: courses that step in, two slits and a small rosette.
fn gable_stump(s: &mut Site) {
    let steps = s.steps(9, 5, 3);
    for i in 0..steps {
        let t = i as f32 / steps as f32;
        let rise = 9. / steps as f32;
        let y = CORNICE + 9. * t;
        let half = if y < CORNICE + 3. {
            9.4 - 0.4 * (y - CORNICE)
        } else {
            8. * (1. - (y - CORNICE - 3.) / 6.6)
        };
        let rect = [FACE + 2.4, 0., 3.6, 2. * half.max(0.6)];
        s.with_finish(Finish::Stone, |s| s.block(GRANITE, rect, y - 0.1, y + rise));
    }
    let wall = Wall::new([FACE + 0.6, 0.], [-1., 0.], s.lod);
    for u in [-1.8, 1.8] {
        let slit = Opening::new(u, 0.8, CORNICE + 0.8, CORNICE + 3., Head::Pointed);
        wall.pane(s.m.part(PANES), slit, 0.06);
    }
}

/// Six deep piers part the five bays, each with a dark crocketed pinnacle where it steps in.
fn piers(s: &mut Site, wall: &Wall) {
    for side in [-1.0_f32, 1.] {
        for (u, wide) in [(8.6, 2.6), (17.1, 3.), (28.6, 3.6)] {
            let u = side * u;
            s.with_finish(Finish::Stone, |s| {
                let run = [u - 0.5 * wide, u + 0.5 * wide];
                proud(s, GRANITE, wall, run, [0., 6.], 3.6);
                proud(s, GRANITE, wall, run, [6., 23.8], 3.1);
                proud(s, GRANITE, wall, run, [23.8, 36.], 1.5);
                proud(s, GRANITE, wall, run, [36., CORNICE], 1.1);
            });
            let part = s.m.part(DARK_STONE);
            let edge = [u - 0.55 * wide, u + 0.55 * wide];
            wall.bar(part, edge, [5.4, 6.1], [0., 3.9]);
            wall.bar(part, edge, [23.2, 24.], [0., 3.4]);
            wall.bar(part, edge, [CORNICE - 0.4, CORNICE + 1.7], [-1.4, 1.4]);
            let p = wall.point(u, 0., 2.2);
            spirelet(s, [p.x, p.z], [0.62 * wide, 24., 28.6, 35.4]);
            if u.abs() < 10. {
                let p = wall.point(u, 0., 1.4);
                spirelet(s, [p.x, p.z], [1.3, 36.6, 40.6, 44.6]);
            }
        }
        // The tower's outer side has the same piers.
        let flank = Wall::new([0.5 * (FACE + BEHIND), side * HALF], [0., side], s.lod);
        for u in [-5.4, 5.4] {
            buttress(
                s,
                GRANITE,
                &flank,
                u,
                3.,
                &[[2.4, 23.8], [1.4, 36.], [0.9, CORNICE]],
            );
            let p = flank.point(u, 0., 1.7);
            spirelet(s, [p.x, p.z], [1.8, 24., 28.6, 35.4]);
        }
        let light = Opening::new(0., 3.4, 26., 38., Head::Pointed);
        flank.pane(s.m.part(LIMESTONE), light, 0.05);
        let part = s.m.part(DARK_STONE);
        flank.bar(part, [-7., 7.], [CORNICE - 0.8, CORNICE + 0.7], [-0.6, 0.7]);
    }
}

/// A dark canopied niche under a thin spire.
fn spirelet(s: &mut Site, p: [f32; 2], [wide, lo, shoulder, tip]: [f32; 4]) {
    s.with_finish(Finish::Stone, |s| {
        pinnacle(s, DARK_STONE, p, wide, [lo, shoulder, tip]);
    });
    if s.full() {
        for k in 0..4 {
            let v = Vec2::from_angle(FRAC_PI_2 * (k as f32 + 0.5)) * 0.62 * wide;
            pinnacle(
                s,
                DARK_STONE,
                [p[0] + v.x, p[1] + v.y],
                0.3 * wide,
                [lo, shoulder - 0.4, shoulder + 1.6],
            );
        }
    }
}

/// The row of twin-arched niches across the front above the doors.
fn arcade(s: &mut Site, wall: &Wall) {
    let bays: [(f32, f32, usize); 6] = [
        (-23., 7.8, 4),
        (-12.7, 5.6, 2),
        (-5.4, 3.4, 2),
        (5.4, 3.4, 2),
        (12.7, 5.6, 2),
        (23., 7.8, 4),
    ];
    for (mid, long, n) in bays {
        for u in facade::bays(long, n) {
            let wide = 0.72 * long / n as f32;
            let niche = Opening::new(mid + u, wide, 18.4, 22.8, Head::Pointed);
            wall.pane(s.m.part(DARK_STONE), niche, 0.05);
            if s.near() {
                wall.frame(s.m.part(LIMESTONE), niche, 0.2, 0.5);
            }
        }
    }
}

/// A door in a deep pointed arch of many mouldings, `wide` and `high`, with a rosette over its
/// twin leaves and, to `tip`, a steep gable.
fn portal(s: &mut Site, wall: &Wall, u: f32, [wide, high]: [f32; 2], tip: Option<f32>) {
    let deep = 0.11 * wide;
    let rings = s.steps(5, 3, 1);
    let shut = Opening::new(u, wide, 0., high, Head::Pointed);
    wall.pane(s.m.part(LIMESTONE), shut, 0.05);
    for k in 0..rings {
        let t = k as f32 / rings as f32;
        let ring = Opening::new(
            u,
            wide * (0.62 + 0.38 * t),
            0.,
            high * (0.8 + 0.2 * t),
            Head::Pointed,
        );
        let c = if k % 2 == 0 { LIMESTONE } else { GRANITE };
        let thick = 0.4 * wide / rings as f32 * 0.55;
        wall.frame(s.m.part(c), ring, thick, 0.25 + deep * t);
    }
    if let Some(tip) = tip {
        let half = 0.5 * wide + 0.09 * wide;
        let foot = 0.62 * high;
        let gable = [half, foot, tip - foot];
        let at = wall.point(u, 0., 0.);
        let own = Wall {
            at: Vec2::new(at.x, at.z),
            ..*wall
        };
        raking(s, DARK_STONE, &own, gable, [-0.2, 0.7], [0., 0.6 + deep]);
        // The gable's stone, on both sides of the arch and over it.
        let n = s.steps(10, 6, 4);
        let part = s.m.part(LIMESTONE);
        for i in 0..n {
            let at = |i: usize| {
                let v = 2. * i as f32 / n as f32 - 1.;
                let lo = high * (0.62 + 0.38 * (1. - v * v).max(0.).sqrt()) + 0.2;
                let hi = (foot + (tip - foot) * (1. - v.abs())).max(lo);
                [u + v * half, lo.min(hi), hi]
            };
            let [a, b] = [at(i), at(i + 1)];
            let off = 0.4 + deep;
            let quad = [
                wall.point(a[0], a[1], off),
                wall.point(b[0], b[1], off),
                wall.point(b[0], b[2], off),
                wall.point(a[0], a[2], off),
            ];
            face(part, &quad, point(wall.out, 0.));
        }
        if s.near() {
            let r = 0.09 * wide;
            glazing().rose(
                s,
                &Wall {
                    at: wall.at + wall.out * (0.42 + deep),
                    ..*wall
                },
                [u, high + 0.36 * (tip - high)],
                r,
                5,
            );
        }
        let p = wall.point(u, 0., 0.4 + 0.5 * deep);
        if wide > 10. {
            pinnacle(
                s,
                LIMESTONE,
                [p.x, p.z],
                0.8,
                [tip - 0.6, tip + 3.4, tip + 3.6],
            );
            cross(s, LIMESTONE, [p.x, p.z], [tip + 1.4, tip + 5.4], Along::Z);
        } else {
            s.figure(DARK_STONE, Vec2::new(p.x, p.z), tip, 2.1);
        }
    }
    let leaf = 0.24 * wide;
    let lintel = 0.44 * high;
    for v in [-0.55, 0.55] {
        let door = Opening::new(u + v * leaf, 0.92 * leaf, 0., lintel, Head::Pointed);
        let c = if wide > 10. { BRONZE } else { [98, 56, 36] };
        wall.pane(s.m.part(c), door, 0.12);
        hood(
            s,
            LIMESTONE,
            wall,
            [u + v * leaf, 0.],
            [0.92 * leaf, lintel],
            Head::Pointed,
        );
    }
    if s.near() && wide > 7. {
        glazing().rose(s, wall, [u, 0.6 * high], 0.13 * wide, 8);
    }
}

/// The fifty feet that the stone yard's apprentices added to the south tower before the money
/// ran out in 1992: corner piers, two twin windows a side, and stubs where the next courses
/// would go.
fn south_tower(s: &mut Site) {
    const TOP: f32 = 57.6;
    let c = [0.5 * (FACE + BEHIND) - 0.2, 22.9];
    let core = [c[0], c[1], 11., 11.];
    s.with_finish(Finish::Stone, |s| {
        s.block(FRESH, core, CORNICE, TOP);
        for dx in [-1.0_f32, 1.] {
            for dz in [-1.0_f32, 1.] {
                let p = [c[0] + dx * 5.1, c[1] + dz * 5.1];
                s.block(FRESH, [p[0], p[1], 3.4, 3.4], CORNICE, 59.4);
                s.block(
                    FRESH,
                    [p[0] + 0.5 * dx, p[1] - 0.6 * dz, 2., 1.7],
                    59.4,
                    61.8,
                );
                s.block(
                    FRESH,
                    [p[0] - 0.7 * dx, p[1] + 0.5 * dz, 1.5, 2.],
                    59.4,
                    61.,
                );
            }
        }
        for v in [-3.2, 3.2] {
            for w in [-5., 5.] {
                s.block(FRESH, [c[0] + w, c[1] + 0.35 * v, 0.9, 0.9], TOP, TOP + 2.6);
                s.block(FRESH, [c[0] + 0.35 * v, c[1] + w, 0.9, 0.9], TOP, TOP + 2.6);
            }
        }
    });
    for (wall, _) in Wall::sides(core, s.lod) {
        for u in [-1.8, 1.8] {
            let light = Opening::new(u, 2.2, 48., 54.4, Head::Pointed);
            wall.pane(s.m.part(PANES), light, 0.06);
            hood(s, LIMESTONE, &wall, [u, 48.], [2.2, 6.4], Head::Pointed);
            if s.near() {
                wall.bar(
                    s.m.part(LIMESTONE),
                    [u - 0.14, u + 0.14],
                    [48., 53.],
                    [0., 0.2],
                );
                wall.gable(s.m.part(LIMESTONE), [u, 2.8], [54.6, 1.6], 0.3);
            }
        }
    }
}

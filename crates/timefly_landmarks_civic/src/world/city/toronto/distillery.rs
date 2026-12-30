//! The Distillery District: Gooderham and Worts' works, the brick streets between its buildings,
//! and the windmill that stood there first.
//!
//! The plans are OpenStreetMap's outlines. The works' `+x` runs up Mill Street (east by north)
//! and `+z` south to the lake; the stone distillery stands askew to them, along the old shore,
//! and has a model of its own.
use super::fronts::Front;
use super::liberty::{LINTEL, RED_BRICK, STEEL, YARD};
use super::*;
use parks::grove;

const LIMESTONE: Colour = [158, 154, 142];
/// The green of the shutters, the doors and the bridge over Trinity Street.
const SHUTTER: Colour = [46, 74, 60];
const PARASOL: Colour = [186, 58, 46];
const TIMBER: Colour = [126, 92, 60];

/// The works' own middle, from the corner of Trinity Street and Tank House Lane, where their
/// outlines were measured from.
const MIDDLE: Vec2 = Vec2::new(68., -9.);

/// What a building's walls are of, and how its windows stand in them.
#[derive(Clone, Copy)]
struct Kind {
    wall: Colour,
    finish: Finish,
    floor_m: f32,
    /// One window and the wall beside it, and the window's share of it.
    bay_m: f32,
    share: f32,
    /// How high in its floor a window starts and ends, in metres from below and from above.
    sill: [f32; 2],
    /// Piers between the windows.
    piers: bool,
    shutters: bool,
}

const WORKS: Kind = Kind {
    wall: RED_BRICK,
    finish: Finish::Brick,
    floor_m: 3.6,
    bay_m: 3.6,
    share: 0.36,
    sill: [1., 0.6],
    piers: false,
    shutters: false,
};
/// The tall lights of the still houses.
const STILLS: Kind = Kind {
    floor_m: 7.2,
    bay_m: 3.4,
    share: 0.62,
    sill: [0.9, 0.8],
    piers: true,
    ..WORKS
};
/// The barrels' houses: small barred windows between buttresses.
const RACKS: Kind = Kind {
    floor_m: 3.3,
    bay_m: 4.4,
    share: 0.24,
    sill: [1.3, 0.8],
    piers: true,
    ..WORKS
};
const DISTILLERY: Kind = Kind {
    wall: LIMESTONE,
    finish: Finish::Stone,
    floor_m: 3.7,
    bay_m: 3.9,
    share: 0.34,
    sill: [1.1, 0.8],
    piers: false,
    shutters: true,
};

/// A roof over a building: how high it climbs and whether its ridge runs along `x`.
#[derive(Clone, Copy)]
enum Top {
    Flat,
    Gable(f32, bool),
    Hipped(f32),
}

/// One building over `[west, east, north, south]`, `floors` high.
fn building(s: &mut Site, k: &Kind, [x0, x1, z0, z1]: [f32; 4], floors: usize, top: Top) {
    let eaves = k.floor_m * floors as f32 + 0.4;
    let p = [(x0 + x1) / 2., (z0 + z1) / 2., x1 - x0, z1 - z0];
    let [x, z, l, w] = p;
    s.with_finish(k.finish, |s| s.block(k.wall, p, 0., eaves));
    for wall in [
        Front::new([x0, z0], [x0, z1]),
        Front::new([x0, z1], [x1, z1]),
        Front::new([x1, z1], [x1, z0]),
        Front::new([x1, z0], [x0, z0]),
    ] {
        windows(s, k, &wall, floors);
    }
    match top {
        Top::Flat => {
            s.block(LINTEL, [x, z, l + 0.5, w + 0.5], eaves - 0.5, eaves + 0.4);
            s.roofing([x, z, l, w], eaves + 0.4);
        }
        Top::Hipped(rise) => {
            let ridge = if l > w { [l - w, 0.4] } else { [0.4, w - l] };
            s.taper(TILE, [x, z, l + 0.8, w + 0.8], eaves, eaves + rise, ridge);
        }
        Top::Gable(rise, along_x) => {
            let ridge = if along_x {
                [l + 0.6, 0.1]
            } else {
                [0.1, w + 0.6]
            };
            let over = [x, z, l + 0.6, w + 0.6];
            s.taper(TILE, over, eaves, eaves + rise, ridge);
            let ends = if along_x {
                [
                    Front::new([x0, z0], [x0, z1]),
                    Front::new([x1, z1], [x1, z0]),
                ]
            } else {
                [
                    Front::new([x0, z1], [x1, z1]),
                    Front::new([x1, z0], [x0, z0]),
                ]
            };
            s.with_finish(k.finish, |s| {
                for end in ends {
                    end.gable(s, k.wall, [eaves, rise * 0.94], 0.36);
                }
            });
        }
    }
}

/// The windows of one front, floor by floor, under low arches.
fn windows(s: &mut Site, k: &Kind, wall: &Front, floors: usize) {
    let bays = (wall.long / k.bay_m).round().max(1.) as usize;
    let bay = wall.long / bays as f32;
    let half = bay * k.share / 2.;
    for i in 0..bays {
        let mid = bay * (i as f32 + 0.5);
        for floor in 0..floors {
            let y = k.floor_m * floor as f32;
            let [lo, hi] = [y + k.sill[0], y + k.floor_m - k.sill[1]];
            s.skin(GLASS, |s, c| {
                wall.arch(s, c, [mid - half, mid + half], [lo, hi], 0.25, 0.07)
            });
            if s.near() && k.shutters {
                for side in [-1., 1.] {
                    let at = mid + side * half * 1.45;
                    let leaf = [at - half * 0.4, at + half * 0.4];
                    wall.quad(s, SHUTTER, leaf, [lo, hi - 0.1], 0.1);
                }
            }
            if s.full() {
                wall.quad(
                    s,
                    LINTEL,
                    [mid - half - 0.1, mid + half + 0.1],
                    [lo - 0.2, lo],
                    0.1,
                );
                let rail = (lo + hi) / 2.;
                wall.quad(
                    s,
                    SHUTTER,
                    [mid - half, mid + half],
                    [rail - 0.05, rail + 0.05],
                    0.1,
                );
            }
        }
    }
    if k.piers && s.near() {
        let top = k.floor_m * floors as f32 - 0.4;
        s.with_finish(k.finish, |s| {
            for i in 0..=bays {
                let at = (bay * i as f32).clamp(0.35, wall.long - 0.35);
                wall.block(s, k.wall, [at - 0.35, at + 0.35], [0., 0.35], [0., top]);
            }
        });
    }
}

/// The works round Trinity Street, `bottled` with the case goods warehouse of 1927 and `open`
/// to people on foot since 2003.
pub(super) fn works(s: &mut Site, bottled: bool, open: bool) {
    s.placed(-MIDDLE, 0., |s| {
        maltings(s);
        stills(s);
        warehouses(s, bottled);
        streets(s, open);
    });
}

/// The malt house with its kilns under the cupola, and the cooperage behind it.
fn maltings(s: &mut Site) {
    building(s, &WORKS, [-30., -6., -45., -23.], 4, Top::Hipped(6.));
    building(
        s,
        &WORKS,
        [-29.5, -6.5, -23., -0.5],
        3,
        Top::Gable(4.4, false),
    );
    // The cupola on the kilns' roof, open on all sides.
    let [x, z] = [-18., -34.];
    s.block(SHUTTER, [x, z, 4.6, 4.6], 19.6, 20.6);
    s.block(LINTEL, [x, z, 3.6, 3.6], 20.6, 23.2);
    for wall in square(x, z, 1.8) {
        s.skin(GLASS, |s, c| {
            wall.arch(s, c, [0.7, 2.9], [21., 22.9], 0.6, 0.05)
        });
    }
    s.taper(SHUTTER, [x, z, 4.6, 4.6], 23.2, 26., [0.2, 0.2]);
    // The cooperage.
    building(s, &WORKS, [-38., -5., 6.5, 20.], 3, Top::Gable(3.6, true));
    building(s, &WORKS, [-15., -5., 20., 27.], 2, Top::Flat);
    // The offices and still house of 1902 over Mill Street, and its two wings.
    building(s, &WORKS, [-44., -24., -94., -65.], 3, Top::Flat);
    building(s, &WORKS, [-60., -44., -84., -64.], 2, Top::Flat);
    building(s, &WORKS, [-24., -9., -94., -65.], 2, Top::Flat);
}

/// The four walls of a square of `half` metres round `x`, `z`.
fn square(x: f32, z: f32, half: f32) -> [Front; 4] {
    let [a, b, c, d] = [
        [x - half, z - half],
        [x - half, z + half],
        [x + half, z + half],
        [x + half, z - half],
    ];
    [
        Front::new(a, b),
        Front::new(b, c),
        Front::new(c, d),
        Front::new(d, a),
    ]
}

/// The boiler house and its stack, the pure spirits buildings and the pump house.
fn stills(s: &mut Site) {
    building(s, &WORKS, [13., 65., -46., -34.], 2, Top::Gable(3.4, true));
    building(s, &WORKS, [13., 22., -34., -20.5], 1, Top::Flat);
    building(s, &WORKS, [38., 64., -34., -23.5], 2, Top::Flat);
    s.with_finish(Finish::Brick, |s| {
        s.block(RED_BRICK, [30., -28., 5.2, 5.2], 0., 7.);
        let line = [
            (2.3, 7.),
            (1.75, 32.6),
            (2.1, 33.4),
            (2.1, 34.2),
            (1.5, 34.5),
            (0., 34.3),
        ];
        s.turn(RED_BRICK, [30., -28.], &line);
    });
    building(s, &WORKS, [14.5, 54., -14.5, -4.5], 1, Top::Flat);
    building(s, &STILLS, [15., 40., 6., 27.], 2, Top::Gable(4.4, true));
    building(s, &WORKS, [15.5, 25., 27., 34.], 1, Top::Flat);
    building(s, &STILLS, [15., 40., 34., 52.], 2, Top::Gable(3.8, true));
    building(s, &WORKS, [40., 77., 5., 51.5], 4, Top::Flat);
    building(s, &WORKS, [84., 108., 4.5, 31.], 1, Top::Gable(3.6, true));
    building(s, &WORKS, [15.5, 31., 59.8, 73.], 1, Top::Gable(3.2, false));
}

/// The rack houses along Mill Street, six floors and three, and the case goods warehouse.
fn warehouses(s: &mut Site, bottled: bool) {
    building(s, &RACKS, [11.5, 49., -96.5, -66.5], 6, Top::Flat);
    building(s, &RACKS, [73.5, 130., -49.5, -7.], 3, Top::Flat);
    building(s, &RACKS, [139., 195.5, -51., -8.5], 3, Top::Flat);
    building(s, &WORKS, [130., 139., -49., -21.5], 2, Top::Flat);
    if bottled {
        building(s, &WORKS, [38.5, 92., 59., 75.5], 4, Top::Flat);
    }
}

/// Trinity Street and the lanes, laid in brick, the bridge over them, and what stands in them.
fn streets(s: &mut Site, open: bool) {
    s.with_finish(Finish::Brick, |s| {
        for [x0, x1, z0, z1] in [
            [-4.5, 12.5, -61., 78.],
            [12.5, 135., -3.6, 3.6],
            [12.5, 92., 53., 58.4],
            [66., 72.5, -48., -3.6],
        ] {
            let p = [(x0 + x1) / 2., (z0 + z1) / 2., x1 - x0, z1 - z0];
            s.block(YARD, p, 0., 0.55);
        }
    });
    // The bridge that carried the spirit pipes over the street.
    s.block(SHUTTER, [5., 29.5, 21., 2.6], 6.2, 6.6);
    s.block(LINTEL, [5., 29.5, 20.6, 2.2], 6.6, 8.6);
    s.block(SHUTTER, [5., 29.5, 21., 2.8], 8.6, 9.);
    if !open || !s.near() {
        return;
    }
    grove(s, 5, |t| [-2.4, -40. + 100. * t], 0.5, 5.5);
    for i in 0..7 {
        let at = Vec2::new(10.4, -52. + 17. * i as f32);
        s.post(
            STEEL,
            at,
            &[(0.07, 0.5), (0.07, 4.2), (0.24, 4.3), (0.24, 4.8), (0., 5.)],
            4,
        );
    }
    // Café tables under red parasols.
    for (i, [x, z]) in [
        [8.5, -12.],
        [8.5, -7.],
        [2., -20.],
        [2., 12.],
        [8., 16.],
        [8., 21.],
        [30., 0.],
        [36., 0.4],
        [58., -0.4],
        [82., 0.4],
        [88., 0.],
        [104., 0.],
    ]
    .into_iter()
    .enumerate()
    {
        let lift = 0.1 * (i % 3) as f32;
        let at = Vec2::new(x, z);
        s.post(TIMBER, at, &[(0.55, 1.2), (0.55, 1.28), (0., 1.29)], 6);
        s.post(STEEL, at, &[(0.05, 0.5), (0.05, 2.9 + lift)], 4);
        s.post(PARASOL, at, &[(1.5, 2.7 + lift), (0., 3.3 + lift)], 8);
    }
}

/// The stone distillery of 1859 to 1861, five floors along the old shore, with the fermenting
/// cellar at its end and the brick cannery past it.
pub(super) fn stone_distillery(s: &mut Site) {
    let long = [-84.5, -3.5, 1., 25.];
    building(s, &DISTILLERY, long, 5, Top::Gable(4.6, true));
    if s.near() {
        plates(s, long);
    }
    let cellar = Kind {
        floor_m: 6.4,
        ..DISTILLERY
    };
    building(s, &cellar, [-3.5, 36., 0., 25.4], 1, Top::Gable(5.4, true));
    building(s, &WORKS, [36., 84.5, -1.4, 25.6], 3, Top::Gable(4., true));
    building(s, &WORKS, [20.6, 50.6, -22., -13.6], 2, Top::Flat);
}

/// The round iron plates of the tie rods, between the windows of the long walls.
fn plates(s: &mut Site, [x0, x1, z0, z1]: [f32; 4]) {
    let k = &DISTILLERY;
    for wall in [
        Front::new([x0, z1], [x1, z1]),
        Front::new([x1, z0], [x0, z0]),
    ] {
        let bays = (wall.long / k.bay_m).round();
        let bay = wall.long / bays;
        for i in 1..bays as usize {
            for floor in 1..5 {
                let [at, y] = [bay * i as f32, k.floor_m * floor as f32 + 0.1];
                wall.arch(s, STEEL, [at - 0.28, at + 0.28], [y, y + 0.5], 0.25, 0.05);
            }
        }
    }
}

/// James Worts' windmill: a brick tower of seven floors, with its sails until steam did the work.
pub(super) fn windmill(s: &mut Site, sails: bool) {
    s.with_finish(Finish::Brick, |s| {
        s.turn(RED_BRICK, [0., 0.], &[(5.4, 0.), (3.7, 18.), (0., 18.)]);
    });
    s.turn(TIMBER, [0., 0.], &[(4.1, 18.), (3.6, 19.), (0., 21.)]);
    let tilt = 1.7 / 18.;
    for floor in 0..6 {
        let y = 1.2 + 2.8 * floor as f32;
        let out = 5.4 - tilt * y;
        for wall in square(0., 0., out) {
            let mid = wall.long / 2.;
            wall.quad(s, DARK, [mid - 0.4, mid + 0.4], [y, y + 1.2], 0.02);
        }
    }
    if sails {
        let hub = Vec3::new(0., 18.6, 4.6);
        s.beam(TIMBER, Vec3::new(0., 18.6, 0.), hub, 0.3);
        for i in 0..4 {
            let way = Vec2::from_angle(PI / 2. * i as f32 + 0.5);
            let tip = hub + (way * 10.).extend(0.);
            s.beam(TIMBER, hub, tip, 0.14);
            let side = (way.perp() * 0.9).extend(0.);
            let root = hub + (way * 2.).extend(0.);
            let cloth = [root - side, root + side, tip + side, tip - side];
            face(s.m.part(LINTEL), &cloth, Vec3::Z);
            face(s.m.part(LINTEL), &cloth, Vec3::NEG_Z);
        }
    }
}

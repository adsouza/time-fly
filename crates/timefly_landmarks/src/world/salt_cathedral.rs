//! The Salt Cathedral of Zipaquirá: a church hewn in a salt mine under a hill in Colombia,
//! opened on 16 December 1995 to Roswell Garavito Pearl's design.
//!
//! The way of the cross goes down a tunnel 386 m long past fourteen chambers, each with its
//! cross and stone kneelers. The tunnel ends under a dome 8 m across and 11 m high, by a choir
//! that looks down the middle nave to a lit cross 16 m high. Stairs lead down to the narthex and
//! the three naves (birth, life, and death and resurrection), each 80 m long, 10 m wide and 16 m
//! high.
//!
//! Local `+x` points west, into the hill. The hill has about 60 m of rock over the naves here,
//! not the 180 m of the true mine, whose tunnels wind down under a higher ridge.
use super::super::beckon::WayIn;
use super::super::doors::WARM;
use super::super::interiors as kit;
use super::super::mine::{Hall, Mine, Paint, Roof, Tone, noise};
use super::super::models::Dusk;
use super::super::parts::{block, lathe};
use super::*;

pub(super) const ID: &str = "zipaquira-salt-cathedral";

/// The front of the tunnel's portal, where the tunnel starts behind it, and its end under the
/// dome.
pub(super) const FRONT_X: f32 = 18.0;
const START_X: f32 = 20.0;
const END_X: f32 = 406.0;
/// The tunnel's half width and height, and its floor at each end.
const HALF_M: f32 = 2.5;
const HEIGHT_M: f32 = 6.0;
const FLOOR_M: f32 = kit::FLOOR_Y;
const CHOIR_M: f32 = -15.0;
/// The naves' floor and height, half their width, how far the outer two lie off the axis, and
/// where they start and end.
const NAVE_M: f32 = -26.0;
const NAVE_HEIGHT_M: f32 = 16.0;
const NAVE_HALF_M: f32 = 5.0;
const AISLE_M: f32 = 22.0;
const NAVE_X: [f32; 2] = [435.0, 515.0];
/// How deep the great cross is cut, half the width of its beams, and its arms' foot over the
/// floor.
const CUT_M: f32 = 2.2;
const BEAM_M: f32 = 1.3;
const ARMS_M: f32 = 9.3;
/// The stations of the cross.
const STATIONS: usize = 14;

const SALT: [Colour; 4] = [
    [90, 89, 93],
    [114, 112, 115],
    [144, 141, 140],
    [186, 182, 176],
];
const PALE: Colour = [226, 228, 234];
const PAVED: Colour = [92, 89, 90];
const CUT: Colour = [122, 119, 120];
/// The paving of the square.
const SQUARE: Colour = [150, 143, 132];
/// The turf over the tunnel's roof before the hill closes on it.
const TURF: Colour = [48, 91, 58];
const MARBLE: Colour = [214, 208, 198];
const OAK: Colour = [112, 82, 56];
/// The benches, out of the weather.
const PEW: Colour = [104, 74, 50];
const LOG: Colour = [128, 98, 70];
const MASONRY: Colour = [168, 156, 138];

/// How much brighter the mine's coloured lights burn than a building's lamps, on rock this dark,
/// and those behind the crosses.
const SHINE: f32 = 2.6;
const CROSS_SHINE: f32 = 4.0;
const BLUE: Vec3 = Vec3::new(0.16, 0.36, 1.0);
const VIOLET: Vec3 = Vec3::new(0.62, 0.22, 1.0);
const ROSE: Vec3 = Vec3::new(1.0, 0.28, 0.42);
const TEAL: Vec3 = Vec3::new(0.12, 0.80, 0.72);
const WHITE: Vec3 = Vec3::new(0.80, 0.90, 1.0);

/// One chamber of the way of the cross.
#[derive(Clone, Copy)]
struct Station {
    /// Its middle along the tunnel, and the side it opens on (`z`: 1 or -1).
    x: f32,
    side: f32,
    floor: f32,
    height: f32,
}

impl Station {
    /// Half its width along the tunnel, where the wall with its cross stands and how deep the
    /// cross is cut in it.
    const HALF_M: f32 = 4.0;
    const WALL_M: f32 = 11.0;
    const CUT_M: f32 = 1.2;

    fn z(&self, a: f32, b: f32) -> [f32; 2] {
        let (a, b) = (self.side * a, self.side * b);
        [a.min(b), a.max(b)]
    }

    fn hall(&self) -> Hall {
        Hall::level(
            [self.x - Self::HALF_M, self.x + Self::HALF_M],
            self.z(HALF_M - 1.0, Self::WALL_M + Self::CUT_M),
            self.floor,
            self.height,
        )
    }
}

fn tunnel() -> Hall {
    Hall {
        lo: Vec3::new(START_X, FLOOR_M, -HALF_M),
        hi: Vec3::new(END_X, FLOOR_M + HEIGHT_M, HALF_M),
        fall: (FLOOR_M - CHOIR_M) / (END_X - START_X),
        roof: Roof::Flat,
    }
}

fn stations() -> impl Iterator<Item = Station> {
    (0..STATIONS).map(|i| {
        let x = 84.0 + 22.0 * i as f32;
        Station {
            x,
            side: if i % 2 == 0 { 1.0 } else { -1.0 },
            floor: tunnel().floor(x),
            height: 6.8 + 0.42 * i as f32,
        }
    })
}

fn dome() -> Hall {
    Hall {
        roof: Roof::Dome(7.0),
        ..Hall::level([404.0, 412.0], [-4.0, 4.0], CHOIR_M, 11.0)
    }
}

/// The stairs down from the dome to the narthex, past the choir.
fn stairs() -> Hall {
    let [x0, x1] = [410.0, 426.0];
    Hall {
        lo: Vec3::new(x0, CHOIR_M, -12.5),
        hi: Vec3::new(x1, CHOIR_M + 4.0, -9.0),
        fall: (CHOIR_M - NAVE_M) / (x1 - x0),
        roof: Roof::Flat,
    }
}

fn nave(z: f32, x1: f32) -> Hall {
    Hall::level(
        [NAVE_X[0] - 1.0, x1],
        [z - NAVE_HALF_M, z + NAVE_HALF_M],
        NAVE_M,
        NAVE_HEIGHT_M,
    )
}

/// The pool at the end of the nave of the birth, so still that it shows the roof.
fn pool() -> Hall {
    Hall {
        roof: Roof::Mirrored,
        ..Hall::level(
            [NAVE_X[1] - 1.0, 527.0],
            [-AISLE_M - NAVE_HALF_M, -AISLE_M + NAVE_HALF_M],
            NAVE_M,
            9.0,
        )
    }
}

/// The clefts in the rock that join the naves.
fn clefts() -> impl Iterator<Item = Hall> {
    [470.0, 500.0].into_iter().flat_map(|x| {
        [[-18.0, -4.0], [4.0, 18.0]].map(|z| Hall::level([x, x + 2.6], z, NAVE_M, 9.0))
    })
}

fn mine() -> Mine {
    let mut halls = vec![
        tunnel(),
        dome(),
        Hall::level([405.5, 411.0], [-12.5, -3.0], CHOIR_M, 4.0),
        stairs(),
        Hall::level([410.5, NAVE_X[0]], [-5.0, 5.0], CHOIR_M, 5.0),
        Hall::level([425.0, NAVE_X[0]], [-27.0, 27.0], NAVE_M, 6.0),
        nave(0.0, NAVE_X[1] + CUT_M),
        nave(-AISLE_M, NAVE_X[1]),
        nave(AISLE_M, NAVE_X[1]),
        pool(),
    ];
    halls.extend(stations().map(|s| s.hall()));
    halls.extend(clefts());
    let ground = 0.3;
    let porch = Hall {
        fall: -(FLOOR_M - ground) / (START_X - 2.0),
        ..Hall::level([2.0, START_X], [-HALF_M, HALF_M], ground, HEIGHT_M)
    };
    Mine {
        halls,
        porch,
        sky: f32::INFINITY,
    }
}

/// Where the tunnel comes out of the hill.
pub(super) fn mouth() -> super::super::Mouth {
    let at = |x: f32| Vec3::new(x, tunnel().floor(x), 0.0).as_dvec3();
    super::super::Mouth {
        ends: [at(START_X), at(50.0)],
        half_width_m: HALF_M + 1.0,
        height_m: HEIGHT_M + 1.0,
    }
}

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    if id != ID {
        return None;
    }
    portal(s);
    if !s.full() {
        s.block(
            SALT[0],
            [START_X + 1.4, 0., 0.8, 2. * HALF_M],
            0.,
            HEIGHT_M + FLOOR_M,
        );
        return Some(());
    }
    s.m.ways_in.push(WayIn {
        at: Vec2::new(FRONT_X, 0.0),
        inward: Vec2::X,
        y: [FLOOR_M, FLOOR_M + HEIGHT_M],
    });
    s.m.dusk = Some(Dusk {
        mouth: Vec3::X * START_X,
        inward: Vec3::X,
        fade_m: 9.0,
    });
    let mine = mine();
    let paint = Paint {
        tone,
        bed,
        ends: [-0.22, 0.30, 0.62],
        water: Some(NAVE_M),
    };
    mine.carve(&mut s.m, START_X + 1.0, &paint);
    mine.collide(&mut s.m);
    lining(s);
    for station in stations() {
        cross_chamber(s, &station);
    }
    choir(s);
    great_cross(s);
    middle_nave(s);
    outer_naves(s);
    lamps(s);
    Some(())
}

/// `colour` as still, dark water shows it.
fn in_water([r, g, b]: Colour) -> Colour {
    let dim = |v: u8, share: f32| (f32::from(v) * share) as u8;
    [dim(r, 0.42), dim(g, 0.58), dim(b, 0.72)]
}

/// The rock's look at `p`, facing `n`, or its picture's in the pool.
fn tone(p: Vec3, n: Vec3) -> Tone {
    let depth = NAVE_M - p.y;
    if depth > 0.01 && in_pool(p) {
        return match rock(p.with_y(NAVE_M + depth), n) {
            Tone::Plain(colour) => Tone::Plain(in_water(colour)),
            Tone::Beds(colours) => Tone::Beds(colours.map(in_water)),
        };
    }
    rock(p, n)
}

fn in_pool(p: Vec3) -> bool {
    let water = pool();
    p.x > water.lo.x && p.z < water.hi.z + 1.0
}

/// Grey salt in beds, with white veins; the floors are trodden smooth.
fn rock(p: Vec3, n: Vec3) -> Tone {
    // The crosses are cut to clean pale salt, which takes the light behind them.
    let in_cross = if p.x < END_X {
        p.z.abs() > Station::WALL_M + 0.15
    } else {
        p.x > NAVE_X[1] + 0.15 && p.z.abs() < NAVE_HALF_M + 1.0
    };
    if in_cross {
        Tone::Plain(PALE)
    } else if n.y > 0.8 {
        Tone::Plain(PAVED)
    } else {
        Tone::Beds(SALT)
    }
}

/// Which bed of the salt `p` lies in.
fn bed(mut p: Vec3) -> f32 {
    if in_pool(p) {
        p.y = NAVE_M + (p.y - NAVE_M).abs();
    }
    let bend = 1.6 * noise(p * Vec3::new(0.05, 0.1, 0.05));
    noise(Vec3::new(p.x * 0.04, p.y * 0.5 + bend, p.z * 0.04))
}

/// The square before the mine, dug into the foot of the hill, and the portal.
fn portal(s: &mut Site) {
    let top = FLOOR_M + HEIGHT_M;
    if !s.near() {
        s.block(MASONRY, [19.4, 0., 2.8, 18.], -1., 8.);
        return;
    }
    s.with_finish(Finish::Stone, |s| {
        kit::wall(
            &mut s.m,
            MASONRY,
            false,
            [-9., 9.],
            [FRONT_X, START_X + 0.8],
            [-1., 8.],
            &[[-HALF_M, HALF_M, top]],
        );
        // The walls that hold up the bank round the square, higher toward the hill.
        for side in [-1., 1.] {
            s.block(MASONRY, [21.2, side * 11.6, 0.8, 5.6], -1., 6.6);
            for i in 0..5 {
                let x = -18. + 8. * i as f32;
                let head = 1.6 + 0.85 * i as f32;
                s.block(MASONRY, [x, side * 14.4, 8., 0.8], -1., head);
            }
        }
        // They turn the corner to the portal.
        for side in [-1., 1.] {
            s.block(MASONRY, [19.8, side * 14.4, 3.6, 0.8], -1., 5.9);
        }
        // The tunnel's roof, until the hill has closed over it.
        for i in 0..4 {
            let x0 = START_X + 0.8 + 6. * i as f32;
            let roof = tunnel().floor(x0) + HEIGHT_M;
            let x = x0 + 3.;
            s.block(MASONRY, [x, 0., 6., 7.2], roof + 0.4, roof + 1.2);
            for side in [-1., 1.] {
                s.block(MASONRY, [x, side * 3.25, 6., 0.7], -2., roof + 0.4);
            }
        }
    });
    block(
        s.m.part(SQUARE),
        Vec3::new(-22., -0.5, -14.),
        Vec3::new(FRONT_X, 0.62, 14.),
    );
    // The threshold, as far as the hewn floor.
    block(
        s.m.part(PAVED),
        Vec3::new(FRONT_X - 0.1, -0.5, -HALF_M - 0.5),
        Vec3::new(START_X + 1.6, FLOOR_M - 0.04, HALF_M + 0.5),
    );
    // The square runs on to the foot of the walls beside the portal.
    for side in [-1., 1.] {
        s.block(SQUARE, [19.5, side * 11.6, 3.2, 5.6], -0.5, 0.6);
    }
    turf(s);
    s.with_finish(Finish::Timber, |s| {
        let x = FRONT_X - 0.35;
        for side in [-1., 1.] {
            s.block(LOG, [x, side * 2.9, 0.7, 0.7], -1., top + 0.2);
        }
        s.block(LOG, [x, 0., 0.7, 8.], top + 0.2, top + 0.9);
    });
    // The cross on the square, 4.2 m high, and the miners' monument.
    s.block(MARBLE, [-9., -8., 0.45, 0.45], -1., FLOOR_M + 4.2);
    s.block(MARBLE, [-9., -8., 0.45, 2.4], FLOOR_M + 2.7, FLOOR_M + 3.15);
    s.with_finish(Finish::Stone, |s| {
        s.block(MASONRY, [-9., 8., 2.2, 2.2], -1., FLOOR_M + 1.4);
    });
    s.roundel(
        [96, 78, 58],
        [-9., 8.],
        &[
            (0.42, 2.0),
            (0.5, 3.1),
            (0.18, 3.5),
            (0.24, 3.75),
            (0., 4.0),
        ],
    );
}

/// The turf banked over the tunnel's roof, running out into the hill on each side.
fn turf(s: &mut Site) {
    // The hill climbs about a tenth of the way in, from 5 m over the square behind the portal.
    let hill = |x: f32| 5.0 + 0.1 * (x - 24.0);
    let (near, far) = (START_X + 0.8, 45.5);
    let top = |x: f32| (tunnel().floor(x) + HEIGHT_M + 1.6).max(hill(x) - 0.3);
    // Out in the open: rough earth, which the dusk of the mine under it leaves alone.
    s.with_finish(Finish::Plaster, |s| {
        let part = s.m.part(TURF);
        let n = 4;
        for i in 0..n {
            let x = |i: usize| near + (far - near) * i as f32 / n as f32;
            let (x0, x1) = (x(i), x(i + 1));
            let row = |x: f32| {
                [
                    (-9.0, hill(x) - 0.6),
                    (-3.7, top(x)),
                    (3.7, top(x)),
                    (9.0, hill(x) - 0.6),
                ]
                .map(|(z, y)| Vec3::new(x, y, z))
            };
            let (a, b) = (row(x0), row(x1));
            for k in 0..3 {
                part.add(&[a[k], a[k + 1], b[k + 1], b[k]], &[[0, 1, 2], [0, 2, 3]]);
            }
        }
    });
}

/// Eucalyptus logs that prop the tunnel near its mouth.
fn lining(s: &mut Site) {
    let bore = tunnel();
    for i in 0..12 {
        let x = START_X + 1.5 + 3. * i as f32;
        let (foot, head) = (bore.floor(x), bore.floor(x) + HEIGHT_M - 0.2);
        let z = HALF_M - 0.05;
        for side in [-1., 1.] {
            let at = |y: f32| Vec3::new(x, y, side * z);
            s.m.part(OAK).prism(at(foot - 0.3), at(head), 0.17);
        }
        s.m.part(OAK).prism(
            Vec3::new(x, head, -z - 0.2),
            Vec3::new(x, head, z + 0.2),
            0.19,
        );
    }
}

/// The wall of a chamber with a cross cut through it to the lit rock behind, and the kneelers
/// before it.
fn cross_chamber(s: &mut Site, station: &Station) {
    let Station {
        x, floor, height, ..
    } = *station;
    let foot = floor + 0.8;
    let tall = (height - 2.2).min(8.);
    let (beam, arm) = (0.075 * tall + 0.12, 0.31 * tall);
    let arms = foot + 0.6 * tall;
    let wide = Station::HALF_M + 0.4;
    let [z0, z1] = station.z(Station::WALL_M, Station::WALL_M + Station::CUT_M);
    let part = s.m.part(CUT);
    let mut slab = |x0: f32, x1: f32, y0: f32, y1: f32| {
        block(part, Vec3::new(x + x0, y0, z0), Vec3::new(x + x1, y1, z1));
    };
    slab(-wide, wide, floor - 0.3, foot);
    slab(-wide, wide, foot + tall, floor + height + 0.4);
    for side in [-1., 1.] {
        let mut half = |inner: f32, y0: f32, y1: f32| {
            let (a, b) = (side * inner, side * wide);
            slab(a.min(b), a.max(b), y0, y1);
        };
        half(beam, foot, arms);
        half(arm, arms, arms + 2. * beam);
        half(beam, arms + 2. * beam, foot + tall);
    }
    s.m.collide(
        Vec3::new(x, floor + 0.5 * height, 0.5 * (z0 + z1)),
        Vec3::new(2. * wide, height + 0.8, z1 - z0),
    );
    let part = s.m.part(CUT);
    for row in 0..3 {
        let z = station.side * (5.2 + 1.5 * row as f32);
        for i in [-1., 1.] {
            let at = Vec3::new(x + 1.5 * i, floor + 0.2, z);
            block(
                part,
                at - Vec3::new(1., 0.4, 0.28),
                at + Vec3::new(1., 0.2, 0.28),
            );
        }
    }
}

/// The choir's rail over the middle nave, and the stairs' treads.
fn choir(s: &mut Site) {
    let x = NAVE_X[0] - 1.25;
    s.block(CUT, [x, 0., 0.3, 10.6], CHOIR_M - 0.3, CHOIR_M + 0.9);
    let flight = stairs();
    let part = s.m.part(CUT);
    let n = 44;
    let run = (flight.hi.x - flight.lo.x) / n as f32;
    for i in 0..n {
        let x0 = flight.lo.x + run * i as f32;
        block(
            part,
            Vec3::new(x0, flight.floor(x0) - 1., flight.lo.z - 0.3),
            Vec3::new(x0 + run, flight.floor(x0 + run) + 0.12, flight.hi.z + 0.3),
        );
    }
}

/// The wall at the end of the middle nave, with a cross 16 m high cut in it.
fn great_cross(s: &mut Site) {
    let [x0, x1] = [NAVE_X[1], NAVE_X[1] + CUT_M + 0.4];
    let out = NAVE_HALF_M + 0.4;
    let arms = [NAVE_M + ARMS_M, NAVE_M + ARMS_M + 2. * BEAM_M];
    for side in [-1., 1.] {
        let z = side * 0.5 * (BEAM_M + out);
        for [lo, hi] in [
            [NAVE_M - 0.3, arms[0]],
            [arms[1], NAVE_M + NAVE_HEIGHT_M + 0.4],
        ] {
            s.block(CUT, [0.5 * (x0 + x1), z, x1 - x0, out - BEAM_M], lo, hi);
        }
    }
}

/// The nave of life: the marble medallion of the creation of man, the four round columns of the
/// evangelists, benches, the rail and the high altar.
fn middle_nave(s: &mut Site) {
    let f = NAVE_M;
    for (colour, r, y) in [
        (MARBLE, 1.9, 0.07),
        (PAVED, 1.6, 0.09),
        (MARBLE, 1.45, 0.12),
    ] {
        lathe(
            s.m.part(colour),
            Vec2::new(444., 0.),
            &[(r, f - 0.2), (r, f + y)],
            32,
            0.,
        );
    }
    for x in [453., 489.] {
        for side in [-1., 1.] {
            let at = Vec2::new(x, side * 3.6);
            let (r, top) = (1.15, f + NAVE_HEIGHT_M + 0.4);
            lathe(
                s.m.round_part(SALT[2]),
                at,
                &[(r, f - 0.2), (r, top)],
                20,
                0.,
            );
            s.m.collide(
                point(at, f + 0.5 * NAVE_HEIGHT_M),
                Vec3::new(1.8 * r, NAVE_HEIGHT_M, 1.8 * r),
            );
        }
    }
    let part = s.m.part(PEW);
    for row in 0..20 {
        let x = 456.5 + 1.5 * row as f32;
        for side in [-1., 1.] {
            let mut plank = |x: [f32; 2], y: [f32; 2]| {
                let (a, b): (f32, f32) = (side * 1.1, side * 4.4);
                block(
                    part,
                    Vec3::new(x[0], f + y[0], a.min(b)),
                    Vec3::new(x[1], f + y[1], a.max(b)),
                );
            };
            plank([x, x + 0.4], [-0.1, 0.45]);
            plank([x - 0.08, x], [-0.1, 0.92]);
        }
    }
    for side in [-1., 1.] {
        s.m.collide(
            Vec3::new(471., f + 0.4, side * 2.75),
            Vec3::new(29.4, 1., 3.3),
        );
        s.block(MARBLE, [502.5, side * 3.1, 0.35, 3.8], f - 0.2, f + 0.85);
    }
    s.block(CUT, [510., 0., 9., 9.], f - 0.2, f + 0.3);
    s.block(MARBLE, [509., 0., 1.2, 3.2], f + 0.3, f + 1.4);
    s.block(MARBLE, [509., 0., 1.5, 3.6], f + 1.4, f + 1.55);
}

/// The font in the nave of the birth, and three crosses in the nave of death and resurrection.
fn outer_naves(s: &mut Site) {
    let f = NAVE_M;
    let font = Vec2::new(452., -AISLE_M);
    s.turn(
        MARBLE,
        font.into(),
        &[
            (0.9, f - 0.2),
            (0.5, f + 0.3),
            (0.5, f + 0.7),
            (1.3, f + 1.1),
            (1.3, f + 1.25),
        ],
    );
    let kerb = [NAVE_X[1] - 1.2, -AISLE_M, 0.4, 2. * NAVE_HALF_M + 0.6];
    s.block(CUT, kerb, f - 0.6, f + 0.25);
    // Lumps of salt that break the water, each with its picture under it.
    for (x, z, r, h) in [
        (518.4, -3.2, 1.0, 0.9),
        (521.5, 2.9, 1.3, 1.5),
        (524.3, -1.6, 0.8, 0.6),
    ] {
        let at = [x, z - AISLE_M];
        let half = [(r, 0.), (0.82 * r, 0.45 * h), (0.4 * r, 0.85 * h), (0., h)];
        s.turn(SALT[3], at, &half.map(|(r, y)| (r, f + y)));
        let mut under = half.map(|(r, y)| (r, f - y));
        under.reverse();
        s.turn(in_water(SALT[3]), at, &under);
    }
    for (x, z, tall) in [(509., 0., 7.0), (507., -3.1, 4.6), (507., 3.1, 4.6)] {
        let z = AISLE_M + z;
        let w = 0.09 * tall;
        let arms = f + 0.62 * tall;
        s.block(SALT[3], [x, z, w, w], f - 0.2, f + tall);
        s.block(SALT[3], [x, z, w, 0.52 * tall], arms, arms + w);
    }
}

/// The coloured lights: along the tunnel, behind each cross, and in the halls.
fn lamps(s: &mut Site) {
    const PAST: f32 = 0.4;
    let bore = tunnel();
    let tints = [
        WARM, VIOLET, BLUE, VIOLET, TEAL, BLUE, ROSE, VIOLET, BLUE, WARM,
    ];
    let along = [30., 62., 95., 139., 183., 227., 271., 315., 359., 394.];
    for (x, tint) in along.into_iter().zip(tints) {
        let [x0, x1] = [f32::max(x - 34., START_X - 6.), x + 34.];
        let room = [
            Vec3::new(x0, bore.floor(x1) - 1., -HALF_M - PAST),
            Vec3::new(x1, bore.floor(x0) + HEIGHT_M + 0.6, HALF_M + PAST),
        ];
        let at = Vec3::new(x, bore.floor(x) + HEIGHT_M - 1.2, 0.);
        s.m.light_in(tint * SHINE, at, 6.5, room);
    }
    for (i, station) in stations().enumerate() {
        let z = station.z(-HALF_M - PAST, Station::WALL_M + Station::CUT_M + PAST);
        let half = Station::HALF_M + PAST;
        let room = [
            Vec3::new(station.x - half, station.floor - 0.6, z[0]),
            Vec3::new(
                station.x + half,
                station.floor + station.height + PAST,
                z[1],
            ),
        ];
        let at = Vec3::new(
            station.x,
            station.floor + 0.62 * station.height,
            station.side * (Station::WALL_M + 0.45),
        );
        let tint = [BLUE, WHITE, VIOLET, BLUE, ROSE, WHITE, TEAL][i % 7];
        s.m.light_in(tint * CROSS_SHINE, at, 5., room);
    }
    let mut hall = |h: Hall, tint: Vec3, at: Vec3, reach: f32| {
        let low = if h.roof == Roof::Mirrored {
            2. * h.lo.y - h.hi.y
        } else {
            h.floor(h.hi.x).min(h.lo.y)
        };
        let room = [h.lo.with_y(low) - PAST, h.hi + PAST];
        s.m.light_in(tint * SHINE, at, reach, room);
    };
    let c = CHOIR_M;
    let f = NAVE_M;
    hall(dome(), BLUE, Vec3::new(408., c + 5.5, 0.), 6.);
    let way_down = Hall::level([405.5, 426.], [-12.5, -5.], f, 15.);
    hall(way_down, WARM, Vec3::new(412., c + 2.6, -10.7), 6.);
    let gallery = Hall::level([410.5, NAVE_X[0]], [-5., 5.], c, 5.);
    hall(gallery, VIOLET, Vec3::new(424., c + 4., 0.), 5.);
    let narthex = Hall::level([425., NAVE_X[0]], [-27., 27.], f, 6.);
    for (z, tint) in [(-13., BLUE), (13., VIOLET)] {
        hall(narthex, tint, Vec3::new(430., f + 4.6, z), 7.);
    }
    let life = nave(0., NAVE_X[1] + CUT_M);
    for (x, tint) in [(446., VIOLET), (462., BLUE), (478., VIOLET), (494., BLUE)] {
        hall(life, tint, Vec3::new(x, f + 12.5, 0.), 7.5);
    }
    hall(life, WARM, Vec3::new(444., f + 4., 0.), 2.2);
    // The great cross glows from within, and lights the altar before it.
    let deep = NAVE_X[1] + 0.9;
    let recess = Hall::level(
        [NAVE_X[1] - 0.2, NAVE_X[1] + CUT_M],
        [-NAVE_HALF_M, NAVE_HALF_M],
        f,
        NAVE_HEIGHT_M,
    );
    for (y, z) in [(3., 0.), (7.5, 0.), (10.6, -3.), (10.6, 3.), (13.8, 0.)] {
        hall(recess, 1.5 * WHITE, Vec3::new(deep, f + y, z), 4.5);
    }
    hall(life, WHITE, Vec3::new(deep - 0.5, f + 9., 0.), 14.);
    for (z, tints) in [(-AISLE_M, [TEAL, BLUE]), (AISLE_M, [VIOLET, ROSE])] {
        for (x, tint) in [452., 490.].into_iter().zip(tints) {
            hall(nave(z, NAVE_X[1]), tint, Vec3::new(x, f + 9., z), 10.);
        }
    }
    for cleft in clefts() {
        let at = (0.5 * (cleft.lo + cleft.hi)).with_y(f + 6.);
        hall(cleft, BLUE, at, 4.);
    }
    // The pool, and what it shows.
    for y in [5., -5.] {
        let at = Vec3::new(520., f + y, -AISLE_M);
        hall(pool(), WHITE, at, 5.);
    }
}

#[cfg(test)]
#[path = "salt_cathedral_tests.rs"]
mod tests;

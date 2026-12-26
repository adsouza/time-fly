//! Ephesus: the temple of Artemis, one of the ancient wonders, the library of Celsus and the great
//! theatre.
use super::*;

/// The marble temple of about 550 BC. Its front faces west.
const FIRST: Temple = Temple {
    floor: [112., 44.],
    columns: [21, 8],
    radius: 0.78,
    height: 13.,
    order: Order::Ionic,
    steps: (2, 0.35),
    walls: ([-40., 38.], 10.5, 1.6),
    porches: [7., 14.],
    entablature: 2.4,
    rise: 4.6,
    tile: CLAY_TILE,
};

/// The one built again after the fire of 356 BC, on a tall flight of steps.
pub(super) const SECOND: Temple = Temple {
    floor: [118., 57.],
    columns: [21, 8],
    radius: 0.92,
    height: 17.65,
    order: Order::Ionic,
    steps: (13, 0.21),
    walls: ([-42., 38.], 12.2, 1.9),
    porches: [7., 14.],
    entablature: 2.7,
    rise: 5.9,
    tile: MARBLE_TILE,
};

/// The second ring of columns, inside the first.
fn inner_ring(s: &mut Site, t: &Temple) {
    let lo = t.floor_m();
    let [long, wide] = t.columns;
    let bay = Vec2::new(
        (t.floor[0] - 2.3 * t.radius) / (long - 1) as f32,
        (t.floor[1] - 2.3 * t.radius) / (wide - 1) as f32,
    );
    let column = [0.94 * t.radius, t.height];
    let half = Vec2::from(t.floor) * 0.5 - Vec2::splat(1.15 * t.radius) - bay;
    for i in 0..long - 2 {
        for z in [-half.y, half.y] {
            let p = Vec2::new(-half.x + bay.x * i as f32, z);
            s.order_column(MARBLE, t.order, p, lo, column, 1.);
        }
    }
    for k in 1..wide - 3 {
        for x in [-half.x, half.x] {
            let p = Vec2::new(x, -half.y + bay.y * k as f32);
            s.order_column(MARBLE, t.order, p, lo, column, 1.);
        }
    }
}

pub(super) fn artemis(s: &mut Site) {
    let open = Dress {
        open: true,
        ..PLAIN
    };
    match s.phase {
        Some("first") => {
            FIRST.whole(s, &open);
            inner_ring(s, &FIRST);
        }
        Some("burnt") => FIRST.ruin(
            s,
            &Ruin {
                whole: &[2, 9, 10, 31, 40, 41],
                broken: &[(0, 0.6), (5, 0.7), (14, 0.5), (27, 0.4), (47, 0.6)],
                stumps: 0.16,
                beams: true,
                walls: 5.,
                fallen: &[8, 13, 16, 36, 43],
            },
        ),
        Some("second") => {
            SECOND.whole(s, &open);
            inner_ring(s, &SECOND);
        }
        Some("ruin") => SECOND.ruin(
            s,
            &Ruin {
                whole: &[3, 20],
                broken: &[(1, 0.6), (6, 0.4), (12, 0.5), (30, 0.3), (44, 0.6)],
                stumps: 0.1,
                beams: false,
                walls: 3.,
                fallen: &[9, 14, 17, 37, 42],
            },
        ),
        phase => pit(s, phase == Some("column")),
    }
}

/// The diggers' pit, half full of water, with the lowest courses of both temples in it, and since
/// 1973 one column put together from odd drums.
fn pit(s: &mut Site, column: bool) {
    s.block(SCRUB, [0., 0., 96., 50.], 0., 0.62);
    let part = [Vec2::new(-34., -17.), Vec2::new(20., 15.)];
    let mid = (part[0] + part[1]) * 0.5;
    let size = part[1] - part[0];
    s.block(WATER, [mid.x, mid.y, size.x, size.y], 0.62, 0.68);
    s.with_finish(Finish::Stone, |s| {
        for z in [-14.5, -9., 8.5, 13.] {
            s.broken(RUBBLE, [mid.x, z, size.x - 5., 1.5], 0., 1.35);
        }
        for x in [-31., -18., -4., 9.] {
            s.broken(RUBBLE, [x, mid.y, 1.7, size.y - 7.], 0., 1.25);
        }
        for i in 0..14 {
            let x = 26. + 18. * spread(i);
            let z = 34. * (spread(i + 30) - 0.5);
            let h = 0.9 + 0.7 * spread(i + 60);
            s.block(RUBBLE, [x, z, 1.6, 1.1], 0., h);
        }
    });
    if column {
        let p = Vec2::new(-22., 11.);
        s.block(PATCH, [p.x, p.y, 3.2, 3.2], 0., 1.6);
        let mut lo = 1.6;
        for i in 0..14 {
            let off = Vec2::new(spread(i) - 0.5, spread(i + 40) - 0.5) * 0.16;
            let r = 0.86 - 0.012 * i as f32 + 0.1 * (spread(i + 9) - 0.5);
            let hi = lo + 0.84 + 0.12 * (spread(i + 70) - 0.5);
            let c = if i % 5 == 3 { PATCH } else { WORN };
            s.turn(c, (p + off).into(), &[(r, lo), (r, hi)]);
            lo = hi;
        }
        // The storks' nest.
        s.turn(TIMBER, p.into(), &[(0.6, lo), (1.05, lo + 0.45)]);
    }
}

/// The library's front, in local `+x`, and how high its two storeys stand.
const FRONT: f32 = 4.4;
const FRONT_W: f32 = 21.;
const PODIUM: f32 = 2.1;
const STOREY: [f32; 2] = [9.8, 16.4];

pub(super) fn library(s: &mut Site) {
    match s.phase {
        Some("library") => {
            hall(s, 15.6);
            front(s, true);
            s.with_finish(Finish::RoofTile, |s| {
                s.taper(CLAY_TILE, [-5., 0., 16., 21.6], 15.6, 18.6, [16., 0.4]);
            });
        }
        // The fire spared the front, which later had a fountain before it.
        Some("burnt") => {
            shell(s, 6.);
            front(s, true);
            s.block(ASHLAR, [14.2, 0., 0.5, 19.], 0., 1.3);
            s.block(WATER, [12.6, 0., 2.7, 18.], 0., 0.8);
        }
        Some("fallen") => {
            shell(s, 2.6);
            steps(s, RUBBLE);
            s.with_finish(Finish::Stone, |s| {
                s.broken(RUBBLE, [FRONT, 0., 1.4, FRONT_W], 0., 3.4);
            });
            for i in 0..5 {
                let p = Vec2::new(6.4 + 1.3 * (i % 2) as f32, 4.2 * (i as f32 - 2.));
                s.fallen(MARBLE, p, Vec2::X, PODIUM * 0.5, 0.42, 5);
            }
        }
        _ => {
            shell(s, 3.4);
            front(s, true);
        }
    }
}

fn hall(s: &mut Site, top: f32) {
    s.with_finish(Finish::Stone, |s| {
        s.block(ASHLAR, [-4.6, 0., 15.2, 21.], 0., PODIUM);
        for z in [-9.6, 9.6] {
            s.block(ASHLAR, [-4.6, z, 15.2, 1.6], PODIUM, top);
        }
        s.block(ASHLAR, [-11.4, 0., 1.6, 18.], PODIUM, top);
    });
    // Niches for the scrolls in three rows round the room.
    if s.near() {
        for row in 0..3 {
            let lo = PODIUM + 1. + 4. * row as f32;
            for z in [-6.6, -4., 4., 6.6] {
                s.block(TIMBER, [-10.5, z, 0.2, 1.1], lo, lo + 2.6);
            }
            for x in [-7.4, -4.6, -1.8] {
                for z in [-8.7, 8.7] {
                    s.block(TIMBER, [x, z, 1.1, 0.2], lo, lo + 2.6);
                }
            }
        }
    }
}

fn shell(s: &mut Site, high: f32) {
    s.with_finish(Finish::Stone, |s| {
        s.block(RUBBLE, [-4.6, 0., 15.2, 21.], 0., PODIUM);
        for z in [-9.6, 9.6] {
            s.broken(RUBBLE, [-4.6, z, 15.2, 1.6], PODIUM, high - PODIUM);
        }
        s.broken(RUBBLE, [-11.4, 0., 1.6, 18.], PODIUM, high - PODIUM);
    });
}

fn steps(s: &mut Site, c: Colour) {
    let n = s.steps(9, 9, 4);
    s.with_finish(Finish::Stone, |s| {
        for i in 0..n.min(9) {
            let t = (i + 1) as f32 / n as f32;
            let lo_x = 11.2 - 3.4 * t;
            let hi = (PODIUM * t).max(0.61 + 0.01 * i as f32);
            s.block(c, [0.5 * (3. + lo_x), 0., lo_x - 3., FRONT_W], 0., hi);
        }
    });
}

/// Two storeys of columns in pairs, the upper pairs astride the gaps of the lower.
fn front(s: &mut Site, statues: bool) {
    steps(s, ASHLAR);
    let [mid, top] = STOREY;
    let doors = [(-5.4, 1.9), (0., 2.5), (5.4, 1.9)];
    s.with_finish(Finish::Stone, |s| {
        // The wall between and over the doors.
        let mut z = -0.5 * FRONT_W;
        for (at, w) in doors {
            let edge = at - 0.5 * w;
            s.block(
                ASHLAR,
                [FRONT - 0.6, 0.5 * (z + edge), 1.1, edge - z],
                PODIUM,
                8.4,
            );
            z = at + 0.5 * w;
        }
        let end = 0.5 * FRONT_W;
        s.block(
            ASHLAR,
            [FRONT - 0.6, 0.5 * (z + end), 1.1, end - z],
            PODIUM,
            8.4,
        );
        for (at, w) in doors {
            let head = if w > 2. { 6.6 } else { 5.6 };
            s.block(ASHLAR, [FRONT - 0.6, at, 1.1, w], head, 8.4);
        }
        s.block(ASHLAR, [FRONT - 0.6, 0., 1.1, FRONT_W], 8.4, top - 0.9);
    });
    for (at, w) in doors {
        // Marble frames, and windows above.
        let head = if w > 2. { 6.6 } else { 5.6 };
        for side in [-1., 1.] {
            let z = at + side * (0.5 * w + 0.18);
            s.block(MARBLE, [FRONT, z, 0.34, 0.36], PODIUM, head);
        }
        s.block(MARBLE, [FRONT + 0.1, at, 0.6, w + 1.], head, head + 0.4);
        s.block(DARK, [FRONT - 0.02, at, 0.16, 0.8 * w], 11.4, 14.2);
    }
    let pairs = [-8.1, -2.75, 2.75, 8.1];
    for z in pairs {
        s.block(MARBLE, [FRONT + 1.1, z, 2.2, 3.1], PODIUM, PODIUM + 1.1);
        for side in [-1.15, 1.15] {
            let p = Vec2::new(FRONT + 1.7, z + side);
            let column = [0.34, mid - 1.2 - PODIUM - 1.1];
            s.order_column(MARBLE, Order::Corinthian, p, PODIUM + 1.1, column, 1.);
        }
        s.block(MARBLE, [FRONT + 0.95, z, 2.3, 3.3], mid - 1.2, mid);
        s.block(PAINT_BLUE, [FRONT + 0.02, z, 0.12, 1.4], 4.2, 7.);
        if statues {
            s.figure(MARBLE, Vec2::new(FRONT + 0.6, z), PODIUM + 1.1, 2.);
        }
    }
    s.block(MARBLE, [FRONT + 0.1, 0., 0.5, FRONT_W], mid - 1.2, mid);
    // Above, a pair over each door, and one column at each end.
    for (z, w) in [(-5.4, 3.), (0., 3.), (5.4, 3.)] {
        for side in [-1.25, 1.25] {
            let p = Vec2::new(FRONT + 1.7, z + side);
            s.block(MARBLE, [p.x, p.y, 0.9, 0.9], mid, mid + 0.7);
            let column = [0.27, top - 1. - mid - 0.7];
            s.order_column(MARBLE, Order::Corinthian, p, mid + 0.7, column, 1.);
        }
        s.block(MARBLE, [FRONT + 0.95, z, 2.3, w + 0.3], top - 1., top - 0.2);
        s.with_finish(Finish::Matte, |s| {
            let at = [FRONT + 0.95, z, 2.3, w + 0.3];
            s.gable(MARBLE, at, top - 0.2, if z == 0. { 0.01 } else { 0.9 });
        });
    }
    for z in [-9.7, 9.7] {
        let p = Vec2::new(FRONT + 1.7, z);
        s.block(MARBLE, [p.x, p.y, 0.9, 0.9], mid, mid + 0.7);
        let column = [0.27, top - 1. - mid - 0.7];
        s.order_column(MARBLE, Order::Corinthian, p, mid + 0.7, column, 1.);
        s.block(MARBLE, [FRONT + 0.95, z, 2.3, 1.3], top - 1., top - 0.2);
    }
    s.block(
        MARBLE,
        [FRONT - 0.3, 0., 1.2, FRONT_W + 0.4],
        top - 0.95,
        top + 0.3,
    );
}

pub(super) const THEATRE: Theatre = Theatre {
    centre_x: 20.,
    front: 14.3,
    tiers: &[
        Tier {
            rows: 24,
            row: [0.77, 0.4],
            wedges: 11,
            sweep: 208.,
        },
        Tier {
            rows: 22,
            row: [0.77, 0.42],
            wedges: 22,
            sweep: 204.,
        },
        Tier {
            rows: 21,
            row: [0.77, 0.44],
            wedges: 22,
            sweep: 200.,
        },
    ],
    walk: [1.7, 1.1],
    bank: 9.,
    earth: SCRUB,
};

pub(super) fn theatre(s: &mut Site) {
    let greek = Theatre {
        tiers: &THEATRE.tiers[..1],
        bank: 14.,
        earth: SCRUB,
        ..THEATRE
    };
    let look = match s.phase {
        Some("greek" | "roman") => Seats::Whole,
        Some("buried") => Seats::Buried,
        _ => Seats::Worn,
    };
    if s.phase == Some("greek") {
        greek.seats(s, look);
    } else {
        THEATRE.seats(s, look);
    }
    if look == Seats::Buried {
        return;
    }
    THEATRE.orchestra(s, 12.9, ASHLAR, WORN);
    let x = THEATRE.centre_x + 15.;
    if s.phase == Some("greek") {
        s.with_finish(Finish::Stone, |s| {
            s.block(ASHLAR, [x + 1.6, 0., 3.2, 40.], 0., 2.6);
            s.block(ASHLAR, [x + 7., 0., 8., 41.7], 0., 6.4);
        });
        s.with_finish(Finish::RoofTile, |s| {
            s.taper(CLAY_TILE, [x + 7., 0., 9., 42.6], 6.4, 8.6, [0.4, 36.]);
        });
        return;
    }
    // The stage on its rows of stub columns, before the actors' house.
    let whole = s.phase == Some("roman");
    s.block(ASHLAR, [x + 2.8, 0., 5.6, 25.4], 2.2, 2.6);
    for i in 0..10 {
        let z = 2.6 * (i as f32 - 4.5);
        for dx in [0.4, 3.] {
            s.roundel(WORN, [x + dx, z], &[(0.26, 0.), (0.24, 2.2)]);
        }
    }
    if !whole {
        s.with_finish(Finish::Stone, |s| {
            s.broken(RUBBLE, [x + 6.4, 0., 1.4, 40.], 0., 4.6);
            s.broken(RUBBLE, [x + 13., 0., 1.4, 40.], 0., 3.4);
            for i in 0..9 {
                s.broken(RUBBLE, [x + 9.7, 4.8 * (i as f32 - 4.), 6., 1.], 0., 3.4);
            }
        });
        for z in [-9., -5., 6., 10.] {
            let p = Vec2::new(x + 5., z);
            s.order_column(WORN, Order::Ionic, p, 2.6, [0.3, 3.6], 1.);
        }
        return;
    }
    s.with_finish(Finish::Stone, |s| {
        s.block(ASHLAR, [x + 9.8, 0., 8., 41.7], 0., 18.);
    });
    for storey in 0..3 {
        let lo = 2.6 + 5. * storey as f32;
        for i in 0..12 {
            let p = Vec2::new(x + 4.7, 3.3 * (i as f32 - 5.5));
            s.order_column(MARBLE, Order::Corinthian, p, lo, [0.29, 4.1], 1.);
        }
        s.block(MARBLE, [x + 5., 0., 1.6, 38.6], lo + 4.1, lo + 4.7);
        for z in [-13.2, -6.6, 0., 6.6, 13.2] {
            s.block(DARK, [x + 5.7, z, 0.2, 1.8], lo, lo + 3.2);
            if s.near() {
                s.figure(MARBLE, Vec2::new(x + 5.1, z + 3.3), lo, 2.1);
            }
        }
    }
    s.with_finish(Finish::RoofTile, |s| {
        s.taper(CLAY_TILE, [x + 9.8, 0., 9., 42.6], 18., 20.6, [0.4, 36.]);
    });
}

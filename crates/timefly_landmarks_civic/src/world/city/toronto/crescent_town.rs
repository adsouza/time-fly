//! Crescent Town (1971): towers of brown brick and cream concrete round a square of brick paving
//! and lawns, all of it one storey over the road, with a covered walk to the subway.
//!
//! The plans are OpenStreetMap's outlines. The model's `+x` runs east by north along the
//! square, `+z` south to Dentonia Park.
use super::fronts::Front;
use super::*;
use parks::grove;

const BROWN: Colour = [122, 82, 64];
/// The barns' roofs.
const SHINGLE: Colour = [70, 66, 64];
const CREAM: Colour = [219, 211, 182];
const PANEL: Colour = [186, 187, 180];
const PAVED: Colour = [160, 104, 86];
const LAWN: Colour = [104, 136, 74];

/// From one flat's floor to the next.
const FLOOR_M: f32 = 2.75;
/// The first floor of flats, over the lobby.
const LOBBY_M: f32 = 4.6;
/// The square's height over the road.
const SQUARE_M: f32 = 4.4;
/// A balcony's front and how deep the balconies are.
const RAIL_M: f32 = 1.05;
const DEEP_M: f32 = 1.7;

/// One stack of balconies: dark rooms behind cream fronts, between two upright fins.
fn balconies(s: &mut Site, wall: &Front, [a, b]: [f32; 2], floors: usize) {
    let top = LOBBY_M + FLOOR_M * floors as f32;
    wall.quad(s, DARK, [a, b], [LOBBY_M, top], 0.06);
    let flats = ((b - a) / 6.).round().max(1.) as usize;
    let fins = if s.near() { flats } else { 1 };
    for i in 0..=fins {
        let at = a + (b - a) * i as f32 / fins as f32;
        let at = at.clamp(a + 0.15, b - 0.15);
        wall.block(s, CREAM, [at - 0.15, at + 0.15], [0., DEEP_M], [0., top]);
    }
    for k in 0..floors {
        let y = LOBBY_M + FLOOR_M * k as f32;
        if s.near() {
            wall.block(
                s,
                CREAM,
                [a, b],
                [DEEP_M - 0.14, DEEP_M],
                [y - 0.2, y + RAIL_M],
            );
            wall.ledge(s, PANEL, [a, b], [0.06, DEEP_M - 0.14], y);
        } else {
            wall.quad(s, CREAM, [a, b], [y - 0.2, y + RAIL_M], DEEP_M);
        }
    }
    wall.block(s, CREAM, [a, b], [0., DEEP_M], [top - 0.25, top + 0.9]);
    wall.solid(s, [a, b], [0., DEEP_M], [0., top + 0.9]);
}

/// A run of flat wall in pale panels, two windows a floor.
fn panels(s: &mut Site, wall: &Front, [a, b]: [f32; 2], floors: usize) {
    let top = LOBBY_M + FLOOR_M * floors as f32 + 0.9;
    wall.quad(s, PANEL, [a, b], [0., top], 0.05);
    windows(s, wall, [a, b], floors, 2);
}

fn windows(s: &mut Site, wall: &Front, [a, b]: [f32; 2], floors: usize, bays: usize) {
    if !s.near() {
        return;
    }
    s.skin(GLASS, |s, c| {
        let bay = (b - a) / bays as f32;
        for k in 0..floors {
            let y = LOBBY_M + FLOOR_M * k as f32 + 0.9;
            for i in 0..bays {
                let mid = a + bay * (i as f32 + 0.5);
                let half = (bay * 0.32).min(0.95);
                wall.quad(s, c, [mid - half, mid + half], [y, y + 1.35], 0.09);
            }
        }
    });
}

fn brick(s: &mut Site, p: [f32; 4], hi: f32) {
    s.with_finish(Finish::Brick, |s| s.block(BROWN, p, 0., hi));
}

/// The machine rooms on a roof.
fn plant(s: &mut Site, rooms: &[([f32; 4], f32)], roof: f32) {
    for &(p, high) in rooms {
        s.block(CREAM, p, roof, roof + high);
    }
}

/// Two slabs of flats side by side, one half a length ahead of the other, `+x` along them.
fn double_slab(s: &mut Site, floors: usize, top_m: f32) {
    let roof = LOBBY_M + FLOOR_M * floors as f32 + 0.9;
    // The lifts and stairs stand between the two.
    brick(s, [0., 0., 15., 3.7], roof + 2.);
    for turn in [1., -1.] {
        // The second slab is the first one turned about.
        let at = |x: f32, z: f32| [x * turn, z * turn];
        let rect = |x: [f32; 2], z: [f32; 2]| {
            let [cx, cz] = at((x[0] + x[1]) / 2., (z[0] + z[1]) / 2.);
            [cx, cz, x[1] - x[0], z[1] - z[0]]
        };
        brick(s, rect([-45., 7.5], [1.8, 17.8]), roof);
        brick(s, rect([-47., -45.], [7., 13.]), roof - 3.);
        s.roofing(rect([-45., 7.5], [1.8, 17.8]), roof);
        // Seen from outside, a wall runs to the right.
        let outer = Front::new(at(-45., 17.8), at(7.5, 17.8));
        let inner = Front::new(at(-11., 1.8), at(-45., 1.8));
        for run in [[5., 17.], [24., 35.], [42., 48.]] {
            balconies(s, &outer, run, floors);
        }
        for run in [[0.4, 4.6], [17.4, 23.6], [35.4, 41.6], [48.4, 52.1]] {
            panels(s, &outer, run, floors);
        }
        for run in [[0., 10.], [17., 29.]] {
            balconies(s, &inner, run, floors);
        }
        for run in [[10.4, 16.6], [29.4, 33.6]] {
            panels(s, &inner, run, floors);
        }
        // One window a floor lights the passage at each end.
        let end = Front::new(at(-47., 7.), at(-47., 13.));
        windows(s, &end, [2.2, 3.8], floors - 1, 1);
        plant(
            s,
            &[
                (rect([-26., -12.], [5., 14.]), top_m - roof),
                (rect([-41., -35.], [6., 12.]), 2.6),
            ],
            roof,
        );
    }
}

/// 3 Massey Square, the tallest: a square tower with a pair of fins on each front.
fn square_tower(s: &mut Site, floors: usize, top_m: f32) {
    let roof = LOBBY_M + FLOOR_M * floors as f32 + 0.9;
    brick(s, [0., 0., 26., 32.], roof);
    s.roofing([0., 0., 26., 32.], roof);
    for turn in [1., -1.] {
        let at = |x: f32, z: f32| [x * turn, z * turn];
        for x in [-9., 9.] {
            brick(s, [x, 17.5 * turn, 8., 3.], roof);
        }
        let long = Front::new(at(-13., 16.), at(13., 16.));
        balconies(s, &long, [10., 16.], floors);
        for x in [-13., 5.] {
            let fin = Front::new(at(x, 19.), at(x + 8., 19.));
            windows(s, &fin, [0.6, 7.4], floors, 2);
        }
        let side = Front::new(at(13., 16.), at(13., -16.));
        for run in [[4., 11.], [21., 28.]] {
            balconies(s, &side, run, floors);
        }
        for run in [[0.1, 3.8], [28.2, 31.9]] {
            panels(s, &side, run, floors);
        }
        windows(s, &side, [11.4, 20.6], floors, 3);
    }
    // Cream bands halfway up and round the top.
    for y in [LOBBY_M + FLOOR_M * (floors / 2) as f32 - 0.4, roof - 1.6] {
        for p in [
            [0., 0., 26.3, 32.3],
            [-9., 0., 8.3, 38.3],
            [9., 0., 8.3, 38.3],
        ] {
            s.block(CREAM, p, y, y + 1.7);
        }
    }
    plant(s, &[([0., 0., 14., 18.], top_m - roof)], roof);
}

/// 11 Crescent Place: ten floors in one slab, `+x` along it.
fn long_block(s: &mut Site) {
    const FLOORS: usize = 9;
    let roof = LOBBY_M + FLOOR_M * FLOORS as f32 + 0.9;
    brick(s, [0., 0., 84., 15.], roof);
    s.roofing([0., 0., 84., 15.], roof);
    for turn in [1., -1.] {
        let wall = Front::new([-42. * turn, 7.5 * turn], [42. * turn, 7.5 * turn]);
        for i in 0..6 {
            let a = 1. + 14. * i as f32;
            balconies(s, &wall, [a, a + 8.], FLOORS);
            windows(s, &wall, [a + 8.4, a + 13.6], FLOORS, 2);
        }
    }
    plant(
        s,
        &[([-20., 0., 9., 7.], 3.2), ([20., 0., 9., 7.], 3.2)],
        roof,
    );
}

/// A low block of brick on the square's edge: two pavilions and the link between them, their
/// windows in bands under cream boards.
fn low_block(s: &mut Site, [x, z]: [f32; 2]) {
    let roof = SQUARE_M + 6.4;
    for (p, hi) in [
        ([x - 8.6, z, 8.8, 26.], roof),
        ([x + 8.6, z, 8.8, 26.], roof),
        ([x, z, 8.4, 19.], roof - 0.6),
    ] {
        brick(s, p, hi);
        s.roofing(p, hi);
    }
    for turn in [1., -1.] {
        for u in [-13., 4.2] {
            let end = Front::new(
                [x + u * turn, z + 13. * turn],
                [x + (u + 8.8) * turn, z + 13. * turn],
            );
            bands(s, &end, [0.8, 8.]);
        }
        let side = Front::new(
            [x + 13. * turn, z + 13. * turn],
            [x + 13. * turn, z - 13. * turn],
        );
        bands(s, &side, [1., 25.]);
    }
}

/// Two floors of windows between cream boards, over the square.
fn bands(s: &mut Site, wall: &Front, [a, b]: [f32; 2]) {
    for k in 0..2 {
        let y = SQUARE_M + 0.2 + 3. * k as f32;
        wall.quad(s, CREAM, [a, b], [y + 2.2, y + 3.], 0.07);
        s.skin(GLASS, |s, c| {
            let bays = if s.near() {
                ((b - a) / 4.).round().max(1.) as usize
            } else {
                1
            };
            let bay = (b - a) / bays as f32;
            for i in 0..bays {
                let left = a + bay * i as f32;
                wall.quad(
                    s,
                    c,
                    [left + 0.3, left + bay - 0.3],
                    [y + 0.9, y + 2.2],
                    0.07,
                );
            }
        });
    }
}

/// A brick deck at the square's height, paved on top.
fn deck(s: &mut Site, p: [f32; 4]) {
    let [x, z, l, w] = p;
    brick(s, p, SQUARE_M - 0.1);
    s.with_finish(Finish::Brick, |s| {
        s.block(PAVED, p, SQUARE_M - 0.1, SQUARE_M)
    });
    if !s.near() {
        return;
    }
    // The wall round its edge.
    for side in [-1., 1.] {
        s.block(
            CREAM,
            [x, z + side * (w / 2. - 0.15), l, 0.3],
            SQUARE_M,
            SQUARE_M + 0.55,
        );
        s.block(
            CREAM,
            [x + side * (l / 2. - 0.15), z, 0.3, w],
            SQUARE_M,
            SQUARE_M + 0.55,
        );
    }
}

/// A raised lawn with trees in a row along it.
fn lawn(s: &mut Site, p: [f32; 4], trees: usize) {
    let [x, z, l, w] = p;
    if s.near() {
        s.block(CREAM, [x, z, l + 0.6, w + 0.6], SQUARE_M, SQUARE_M + 0.35);
    }
    s.block(LAWN, p, SQUARE_M, SQUARE_M + 0.45);
    grove(
        s,
        trees,
        |t| {
            if l > w {
                [x + l * (t - 0.4), z]
            } else {
                [x, z + w * (t - 0.4)]
            }
        },
        SQUARE_M + 0.45,
        6.5,
    );
}

/// A roofed footbridge, level at the square's height, open at the sides over cream rails.
fn covered_walk(s: &mut Site, from: [f32; 2], to: [f32; 2], piers: &[f32]) {
    let wall = Front::new(from, to);
    let run = [0., wall.long];
    let bar = |s: &mut Site, c: Colour, run: [f32; 2], out: [f32; 2], y: [f32; 2]| {
        wall.block(s, c, run, out, y);
        wall.solid(s, run, out, y);
    };
    let roof = SQUARE_M + 2.7;
    bar(s, PANEL, run, [-1.8, 1.8], [SQUARE_M - 0.6, SQUARE_M]);
    bar(s, BROWN, run, [-2.1, 2.1], [roof, roof + 0.3]);
    for side in [-1.8, 1.65] {
        let rail = [side, side + 0.15];
        if !s.near() {
            continue;
        }
        bar(s, CREAM, run, rail, [SQUARE_M, SQUARE_M + 1.1]);
        let posts = (wall.long / 4.5).round().max(1.) as usize;
        for i in 0..=posts {
            let at = (wall.long * i as f32 / posts as f32).clamp(0.1, wall.long - 0.1);
            if s.full() {
                bar(
                    s,
                    BROWN,
                    [at - 0.08, at + 0.08],
                    rail,
                    [SQUARE_M + 1.1, roof],
                );
            }
        }
    }
    for &at in piers {
        bar(
            s,
            PANEL,
            [at - 0.5, at + 0.5],
            [-1.2, 1.2],
            [0., SQUARE_M - 0.6],
        );
    }
}

/// Massey Square: three towers and the low blocks round the brick square, with the shops
/// carried over the road.
pub(super) fn massey_square(s: &mut Site) {
    // The slabs stand across the square.
    s.set_down([-64., -34.], PI / 2., |s| double_slab(s, 29, 87.2));
    s.set_down([29., 11.], PI / 2., |s| double_slab(s, 28, 90.));
    s.set_down([2., -74.], PI / 2., |s| square_tower(s, 36, 108.));
    for at in [
        [-132., -66.],
        [-114., -37.],
        [-97., 13.],
        [-79., 42.],
        [-37., 57.],
        [-8., 76.],
    ] {
        low_block(s, at);
    }
    // The square steps round the towers.
    deck(s, [-103.5, -9., 39., 62.]);
    deck(s, [-17.5, 33., 54., 44.]);
    deck(s, [-17., -23.5, 50., 69.]);
    deck(s, [56.5, 43., 14., 14.]);
    let hall = SQUARE_M + 5.;
    brick(s, [66., 61.5, 31., 23.], hall);
    s.roofing([66., 61.5, 31., 23.], hall);
    bands(s, &Front::new([50.5, 73.], [81.5, 73.]), [1., 30.]);
    lawn(s, [-17., -40., 18., 30.], 4);
    lawn(s, [-17., -2., 30., 14.], 5);
    lawn(s, [-18., 32., 34., 10.], 5);
    lawn(s, [-93., -12., 9., 20.], 4);
    market_place(s);
}

/// The shops: a low brick hall on the square and a slanting one over Crescent Town Road.
fn market_place(s: &mut Site) {
    let roof = SQUARE_M + 5.2;
    brick(s, [75., 23., 24., 28.], roof);
    s.roofing([75., 23., 24., 28.], roof);
    let front = Front::new([63., 37.], [87., 37.]);
    bands(s, &front, [1., 23.]);
    let ring = [
        [87., 9.],
        [92.5, 45.],
        [123., 66.],
        [145., 67.],
        [145., 78.],
        [121., 77.],
        [81., 52.],
        [79., 37.],
    ];
    let ring = ring.map(Vec2::from);
    s.with_finish(Finish::Brick, |s| {
        // Clear of the road's traffic.
        s.polygon(BROWN, &ring, SQUARE_M + 0.8, SQUARE_M + 4.6);
    });
    for [x, z] in [[84., 26.], [100., 56.], [122., 71.], [142., 72.]] {
        s.block(PANEL, [x, z, 1.4, 1.4], 0., SQUARE_M + 0.8);
    }
    for (a, b) in [(ring[6], ring[5]), (ring[2], ring[1])] {
        let wall = Front::new(b.into(), a.into());
        let long = wall.long;
        s.skin(GLASS, |s, c| {
            wall.quad(
                s,
                c,
                [1., long - 1.],
                [SQUARE_M + 1.8, SQUARE_M + 3.6],
                0.08,
            );
        });
    }
}

/// Crescent Place: two more towers and a long block round a garden.
pub(super) fn crescent_place(s: &mut Site) {
    s.set_down([9., -44.], PI / 2., |s| double_slab(s, 27, 85.3));
    s.set_down([-41., 36.], PI / 2., |s| double_slab(s, 27, 85.3));
    s.set_down([49., 36.], PI / 2., long_block);
    deck(s, [9., 38.5, 62., 70.]);
    lawn(s, [9., 52., 34., 16.], 6);
    lawn(s, [-4., 22., 14., 24.], 4);
    lawn(s, [22., 22., 14., 24.], 4);
}

/// The covered walk over Victoria Park Avenue to the subway station.
pub(super) fn walkway(s: &mut Site) {
    covered_walk(s, [-45., 5.], [41., 5.], &[4., 28., 46., 74.]);
    covered_walk(s, [-43., -8.], [-43., 3.], &[2.]);
}

/// A long red barn `h` m to the eaves under a steep dark roof, with white doors in one side.
fn barn(s: &mut Site, p: [f32; 4], h: f32) {
    let [x, z, l, w] = p;
    s.with_finish(Finish::Timber, |s| s.block(RED, p, 0., h));
    let ridge = if l >= w { [l, 0.4] } else { [0.4, w] };
    s.taper(SHINGLE, [x, z, l + 0.8, w + 0.8], h, h * 1.8, ridge);
    if s.near() {
        let (a, b) = if l >= w {
            ([x - l / 2., z + w / 2.], [x + l / 2., z + w / 2.])
        } else {
            ([x + l / 2., z + w / 2.], [x + l / 2., z - w / 2.])
        };
        let side = Front::new(a, b);
        let bays = (side.long / 7.).round().max(1.);
        for i in 0..bays as usize {
            let mid = side.long * (i as f32 + 0.5) / bays;
            side.quad(s, PANEL, [mid - 1.1, mid + 1.1], [0.3, h * 0.55], 0.08);
        }
    }
}

/// Dentonia Park Farm, which Walter Massey laid out for clean milk before the towers: barns, a
/// dairy and a silo among its pastures. Where each stood isn't known.
pub(super) fn farm(s: &mut Site, school: bool) {
    for (p, h) in [
        ([-30., -20., 36., 14.], 6.5),
        ([14., -26., 14., 30.], 6.),
        ([-6., 16., 22., 9.], 3.6),
    ] {
        barn(s, p, h);
    }
    s.turn(PANEL, [-52., -20.], &[(2.6, 0.), (2.6, 11.), (0., 13.)]);
    s.with_finish(Finish::Brick, |s| {
        s.range([BRICK, TILE], [34., 20., 13., 10.], 6.4, 3.4)
    });
    if school {
        // Susan Massey's house, a long front between two wings.
        for (p, h) in [
            ([-14., 38., 46., 11.], 8.6),
            ([-37., 34., 10., 19.], 7.8),
            ([9., 34., 10., 19.], 7.8),
        ] {
            s.with_finish(Finish::Brick, |s| s.range([BRICK, TILE], p, h, 4.4));
        }
    }
    grove(s, 7, |t| [-60. + 125. * t, 56.], 0., 9.);
}

//! Pier 86: until 2006 a plain deck with a canopy at its street end, since 2008 a paved public
//! pier with a visitor centre, stair towers up to the ship and, from 2003, a Concorde.
use super::super::*;
use super::carrier::{FLIGHT_DECK, HANGAR_DECK};
use super::{Berth, Fleet, decks, park};
use crate::parts::crown;

/// The pier's paving (m over the water).
pub(super) const PAVING: f32 = 2.4;
/// Its deck: `[west end, upriver edge, east end, downriver edge]`.
const EDGES: [f32; 4] = [-153.6, -40.2, 153.6, 7.2];

const CONCRETE: Colour = [150, 149, 144];
const PALE_BAND: Colour = [164, 162, 156];
const DARK_BAND: Colour = [130, 130, 127];
const TERRACOTTA: Colour = [170, 128, 108];
const CANVAS: Colour = [230, 232, 230];
const COPPER_GREEN: Colour = [124, 158, 144];
const ROOF: Colour = [66, 68, 72];
const LEAF: Colour = [78, 112, 58];
const TRUNK: Colour = [96, 78, 60];

/// Where the stair towers stand along the pier, and which of the ship's decks each serves.
const TOWERS: [(f32, f32); 4] = [
    (-82.5, FLIGHT_DECK),
    (-24.5, FLIGHT_DECK),
    (36.2, HANGAR_DECK),
    (58.7, FLIGHT_DECK),
];
const TOWER_Z: f32 = -12.5;

pub(super) fn draw(s: &mut Site, fleet: Fleet) {
    piles(s);
    if fleet == Fleet::Today {
        paving(s);
        today(s);
    } else {
        let [x0, z0, x1, z1] = EDGES;
        slab(s, CONCRETE, [x0, z0, x1, z1]);
        first_years(s);
    }
}

/// A piece of the deck between its edges.
fn slab(s: &mut Site, c: Colour, [x0, z0, x1, z1]: [f32; 4]) {
    s.block(
        c,
        [(x0 + x1) / 2., (z0 + z1) / 2., x1 - x0, z1 - z0],
        PAVING - 1.4,
        PAVING,
    );
}

/// The piles go down to the river's bed, where the nymph swims between them.
fn piles(s: &mut Site) {
    if !s.full() {
        return;
    }
    let [x0, z0, x1, z1] = EDGES;
    s.founded = true;
    for i in 0..18 {
        for j in 0..4 {
            let x = x0 + 2. + (x1 - x0 - 4.) * i as f32 / 17.;
            let z = z0 + 1.6 + (z1 - z0 - 3.2) * j as f32 / 3.;
            s.block(DARK, [x, z, 0.9, 0.9], -4., PAVING - 1.4);
        }
    }
    s.founded = false;
}

/// Terracotta round the river end and along the upriver edge, and the rest in bands of two greys.
fn paving(s: &mut Site) {
    let [x0, z0, x1, z1] = EDGES;
    let (west, walk) = (x0 + 32., z0 + 6.4);
    slab(s, TERRACOTTA, [x0, z0, x1, walk]);
    slab(s, TERRACOTTA, [x0, walk, west, z1]);
    let bands = s.steps(20, 10, 1);
    let wide = (x1 - west) / bands as f32;
    for i in 0..bands {
        let from = west + wide * i as f32;
        let colour = if bands == 1 {
            CONCRETE
        } else if i % 2 == 0 {
            PALE_BAND
        } else {
            DARK_BAND
        };
        slab(s, colour, [from, walk, from + wide, z1]);
    }
}

/// A stair tower on open legs under a pyramid roof, with a gangway across to the ship.
fn tower(s: &mut Site, (x, deck): (f32, f32), roof: Colour) {
    let half = 4.2;
    for (u, v) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        s.block(
            METAL,
            [x + u * half, TOWER_Z + v * half, 0.5, 0.5],
            PAVING,
            FLIGHT_DECK + 3.4,
        );
    }
    s.block(GLASS, [x, TOWER_Z, 3., 3.], PAVING, FLIGHT_DECK + 3.2);
    for i in 1..=5 {
        let y = PAVING + (FLIGHT_DECK - PAVING) * i as f32 / 5.;
        s.block(CONCRETE, [x, TOWER_Z, 8.2, 8.2], y - 0.3, y);
    }
    s.taper(
        roof,
        [x, TOWER_Z, 10.4, 10.4],
        FLIGHT_DECK + 3.4,
        FLIGHT_DECK + 6.6,
        [0.6, 0.6],
    );
    // The flight deck overhangs the pier, and the hangar deck lies further in.
    let reach = if deck == FLIGHT_DECK {
        if x < 40. { 0. } else { 4.8 }
    } else {
        11.8
    };
    let from = TOWER_Z + half;
    s.block(
        CONCRETE,
        [x, (from + reach) / 2., 2.6, reach - from],
        deck - 0.5,
        deck,
    );
    if s.full() {
        for side in [-1.25, 1.25] {
            s.block(
                METAL,
                [x + side, (from + reach) / 2., 0.1, reach - from],
                deck,
                deck + 1.1,
            );
        }
    }
}

fn tent(s: &mut Site, [x, z, l, w]: [f32; 4], eaves: f32, peak: f32) {
    for u in [-1., 1.] {
        s.block(
            METAL,
            [x + u * l * 0.42, z, 0.25, 0.25],
            PAVING,
            eaves + 0.4,
        );
    }
    s.taper(CANVAS, [x, z, l, w], eaves, peak, [l * 0.12, w * 0.12]);
}

fn tree(s: &mut Site, x: f32, z: f32) {
    s.block(TRUNK, [x, z, 0.35, 0.35], PAVING, PAVING + 3.);
    let c = Vec3::new(x, PAVING + 5., z);
    crown(s.m.part(LEAF), c, 2.6, 1.1);
    s.m.collide(c, Vec3::splat(3.2));
}

fn today(s: &mut Site) {
    for t in TOWERS {
        tower(s, t, COPPER_GREEN);
    }
    // The visitor centre: glass below, a deep dark roof with its plant above.
    s.block(GLASS, [107.2, -7.6, 45., 26.2], PAVING, PAVING + 7.4);
    s.block(ROOF, [107.2, -7.6, 45.8, 27.2], PAVING + 7.4, PAVING + 8.6);
    if s.near() {
        for (x, z) in [(94., -4.), (104., -9.), (113., -3.)] {
            s.block(METAL, [x, z, 4., 3.], PAVING + 8.6, PAVING + 10.2);
        }
        // Awnings where the visitors queue, and a row of them down the upriver side.
        for z in [-28., -18.6, -7.] {
            for x in [138., 144.4] {
                tent(s, [x, z, 5.8, 8.6], PAVING + 3.6, PAVING + 6.);
            }
        }
        for x in [-74.5, -56., -37.5, -18.8, -0.5, 18.2, 36.7, 55.] {
            tent(s, [x, -35., 13., 5.4], PAVING + 2.8, PAVING + 4.6);
        }
        for x in [93., 100., 106.4, 116., 132.5, 140., 148.6] {
            tree(s, x, -37.4);
        }
        for (x, z) in [(-145., -32.), (-142.5, -8.), (-147., -2.4), (-138., -4.)] {
            tree(s, x, z);
        }
    }
    s.block(CANVAS, [85., -31.4, 24.6, 7.4], PAVING, PAVING + 4.6);
    s.block(CANVAS, [-37.6, -11.4, 11., 10.], PAVING, PAVING + 4.6);
    // The gangways down to the submarine.
    for x in [34.6, 71.6] {
        s.block(METAL, [x, -40.6, 1.6, 6.6], PAVING - 0.2, PAVING);
    }
    park(
        s,
        &Berth {
            deck: PAVING,
            craft: decks::PIER,
        },
    );
}

fn first_years(s: &mut Site) {
    for &t in &TOWERS[1..] {
        tower(s, t, ROOF);
    }
    // The white space-frame canopy over the way in from Twelfth Avenue.
    for x in [122., 134., 146.] {
        for z in [-34., -20., -6.] {
            s.block(METAL, [x, z, 0.4, 0.4], PAVING, PAVING + 6.);
        }
    }
    s.block(CANVAS, [134., -20., 30., 34.], PAVING + 6., PAVING + 7.4);
    s.block(CONCRETE, [96., -2., 34., 14.], PAVING, PAVING + 5.);
}

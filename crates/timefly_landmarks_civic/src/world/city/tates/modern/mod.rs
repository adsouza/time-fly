//! Tate Modern, which was Bankside Power Station.
//!
//! `+x` looks east down the river and `+z` south, away from it. `y` is up from the street; the
//! model is lifted at the end, for its ground is cut to the floor of the Turbine Hall.
//!
//! The first station of 1891 grew southward from the river in sheds with tall stacks. Giles
//! Gilbert Scott's replaced it in two halves, the western one with the chimney in 1952 and the
//! eastern one in 1963. It shut in 1981. Since 2000 the gallery has been in it: a ramp leads from
//! the west end down into the Turbine Hall, a bridge crosses the hall at the street's level, and
//! the pictures hang where the boilers stood. The brick tower at the back opened in 2016.
//!
//! The outline and the heights of the roofs are OpenStreetMap's. The first station's sheds, the
//! machines' places and the rooms' sizes are estimates.
mod flyer;
mod hall;
mod old;
mod power;
mod rooms;
#[cfg(test)]
mod tests;
mod tower;

use super::*;

const BRICKWORK: Colour = [132, 86, 66];
const TRIM: Colour = [112, 72, 56];
const SLIT: Colour = [42, 48, 54];
const PAVE: Colour = [150, 146, 138];
const STEELWORK: Colour = [62, 66, 68];
const CONCRETE: Colour = [128, 126, 120];
const DAY: Colour = [212, 218, 214];
const DOORS: Colour = [54, 58, 60];

/// The street's surface, the Turbine Hall's floor under it, and how far the model is lifted.
const STREET: f32 = 0.6;
const PIT: f32 = -3.8;
const LIFT: f32 = STREET - PIT;
/// Half the paving, along and across.
const PLOT: [f32; 2] = [86., 64.];
/// The body of the station: its west end, the end of its hall's wing, and its sides.
const WEST: f32 = -82.3;
const EAST: f32 = 74.2;
const NORTH: f32 = -50.4;
const SOUTH: f32 = -2.;
const ROOF: f32 = 26.;
/// The Turbine Hall within its walls, and its ceiling.
const HALL_X: [f32; 2] = [-80.3, 73.];
const HALL_Z: [f32; 2] = [-32.2, -9.4];
const CEILING: f32 = 25.2;
/// The walls of the hall's wing across the station.
const WING_Z: [f32; 2] = [-33.4, -8.4];
/// The doors at the west end: from, to and head.
const WEST_DOORS: &[[f32; 3]] = &[[-26.2, -23., 4.2], [-22.4, -19.2, 4.2], [-18.6, -15.4, 4.2]];
/// The way from the hall into the middle of the boiler house.
const THROUGH: &[[f32; 3]] = &[[-10., 10., 5.4]];
/// The chimney: `[x0, x1, z0, z1]` and its top.
const CHIMNEY: [f32; 4] = [-6.2, 5.4, -61.8, NORTH];
const CROWN: f32 = 99.;

/// What the station is at the time.
#[derive(Copy, Clone, PartialEq, PartialOrd)]
enum Age {
    /// The first station, with its stacks.
    Sheds,
    /// The same with its larger boiler house of the 1920s.
    Stacks,
    /// At work, burning oil.
    Power,
    /// Shut, its machines still in it.
    Silent,
    /// The gallery, since 2016 with the tower behind it.
    Gallery,
}

pub(super) fn draw(s: &mut Site) {
    let age = match s.phase {
        Some("sheds") => Age::Sheds,
        Some("stacks") => Age::Stacks,
        Some("power") => Age::Power,
        Some("silent") => Age::Silent,
        _ => Age::Gallery,
    };
    ground(s, age);
    if age < Age::Power {
        old::draw(s, age);
    } else {
        station(s, age);
    }
    lift(&mut s.m, LIFT);
}

/// Lifts a finished model with all that is in it.
fn lift(m: &mut Model, y: f32) {
    m.raise(y);
    for d in &mut m.doors {
        d.y = d.y.map(|at| at + y);
    }
    for l in &mut m.lamps {
        l.at.y += y;
        l.room.centre.y += y;
    }
    for c in m.paintings.iter_mut().flat_map(|p| &mut p.corners) {
        c.at.y += y;
    }
}

/// The paving, round the pit that is the hall's floor since 2000, and the birches.
fn ground(s: &mut Site, age: Age) {
    let [x, z] = PLOT;
    let y = [PIT - 1.6, STREET];
    if age == Age::Gallery && s.near() {
        // The walls round the hall go down past it on their own.
        let [x0, x1] = [WEST, EAST];
        let [z0, z1] = WING_Z;
        for [a, b, c, d] in [
            [-x, x, -z, z0],
            [-x, x, z1, z],
            [-x, x0, z0, z1],
            [x1, x, z0, z1],
        ] {
            solid_box(&mut s.m, PAVE, v(a, y[0], c), v(b, y[1], d));
        }
    } else {
        solid_box(&mut s.m, PAVE, v(-x, y[0], -z), v(x, y[1], z));
    }
    if age == Age::Gallery {
        for from in [-72., 26.] {
            let spots: Vec<[f32; 2]> = (0..8)
                .map(|k| [from + 6. * k as f32, -57. - (k % 2) as f32 * 3.])
                .collect();
            trees(s, &spots, 8.);
        }
    }
}

/// Scott's station, or the gallery in it.
fn station(s: &mut Site, age: Age) {
    if s.near() {
        hall::draw(s, age);
        if age == Age::Gallery {
            rooms::draw(s);
        } else {
            let boilers = rect([WEST, EAST, NORTH, WING_Z[0]]);
            s.block(BRICKWORK, boilers, 0., ROOF);
            power::draw(s, age);
        }
        let range = rect([WEST, EAST, WING_Z[1], SOUTH]);
        s.block(BRICKWORK, range, 0., ROOF);
    } else {
        s.block(BRICKWORK, rect([WEST, EAST, NORTH, SOUTH]), 0., ROOF);
    }
    // The low range at the east end, and the switch house at the back.
    s.block(BRICKWORK, rect([EAST, -WEST, NORTH, -10.2]), 0., 7.);
    s.block(BRICKWORK, rect([EAST, -WEST, -10.2, SOUTH]), 0., ROOF);
    s.block(BRICKWORK, rect([-31., 50.7, SOUTH, 15.4]), 0., ROOF);
    chimney(s);
    fronts(s, age);
    if age == Age::Gallery {
        let beam = rect([WEST, EAST, NORTH + 0.4, -32.4]);
        s.curtain(GLASS, beam, ROOF, 34.);
        if s.phase != Some("opened") {
            tower::draw(s);
        }
    } else {
        for x in [-62., -36., 22., 50.] {
            s.block(TRIM, [x, -41.5, 16., 9.], ROOF, 29.);
        }
    }
}

/// The great brick chimney on the river front, square and grooved.
fn chimney(s: &mut Site) {
    let at = rect(CHIMNEY);
    s.block(BRICKWORK, at, 0., CROWN - 3.);
    let [x, z, w, d] = at;
    s.block(TRIM, [x, z, w - 1., d - 1.], CROWN - 3., CROWN);
    // The lower shoulders beside it.
    for [a, b] in [[-19.6, CHIMNEY[0]], [CHIMNEY[1], 18.5]] {
        s.block(BRICKWORK, rect([a, b, -57.7, NORTH]), 5., 12.);
    }
    if !s.near() {
        return;
    }
    for (side, len) in Wall::sides(at, s.lod) {
        let part = s.m.part(TRIM);
        for u in [-0.5, 0.5] {
            side.rib(
                part,
                [
                    u * len - 0.8 * u.signum() - 0.7,
                    u * len - 0.8 * u.signum() + 0.7,
                ],
                [STREET, CROWN - 3.],
                0.25,
            );
        }
        let grooves = s.steps(5, 3, 0);
        for u in bays(len * 0.62, grooves) {
            let o = Opening::new(u, 0.5, 30., CROWN - 9., Head::Flat);
            side.pane(s.m.part(SLIT), o, 0.04);
        }
    }
}

/// The tall slits of the long fronts and of the two ends, and the brick courses over them.
fn fronts(s: &mut Site, age: Age) {
    if !s.near() {
        return;
    }
    let river = Wall::new([0., NORTH], [0., -1.], s.lod);
    let back = Wall::new([9.85, 15.4], [0., 1.], s.lod);
    // Along the river front `u` runs west.
    for mid in [-62., -46., -30., 29., 45., 61.] {
        for step in [-3.2, 0., 3.2] {
            slit(s, river, -mid + step, 1.7, [6., 22.5]);
        }
    }
    for mid in bays(76., 5) {
        for step in [-3.2, 0., 3.2] {
            slit(s, back, mid + step, 1.5, [5., 22.]);
        }
    }
    let z = (HALL_Z[0] + HALL_Z[1]) / 2.;
    for (x, out) in [(WEST, -1.), (EAST, 1.)] {
        let end = Wall::new([x, z], [out, 0.], s.lod);
        let foot = 8.5;
        for u in bays(17., 5) {
            slit(s, end, u, 1.8, [foot, 23.]);
        }
    }
    let body = rect([WEST, EAST, NORTH, SOUTH]);
    for (y, tall, proud) in [(23.6, 0.35, 0.22), (ROOF - 1.1, 0.7, 0.34)] {
        moulding(s, TRIM, body, [y, y + tall], proud);
        moulding(
            s,
            TRIM,
            rect([-31., 50.7, SOUTH - 0.4, 15.4]),
            [y, y + tall],
            proud - 0.02,
        );
    }
    if age == Age::Gallery {
        // The canopies over the ways in, from the ramp and from the river.
        let c = v(WEST - 2.6, 4.5, HALL_Z[0] + 4.);
        solid_box(&mut s.m, STEELWORK, c, v(WEST, 4.9, HALL_Z[1] - 4.));
    }
}

/// One tall window in a brick reveal, with its bars.
fn slit(s: &mut Site, side: Wall, u: f32, w: f32, [lo, hi]: [f32; 2]) {
    side.pane(s.m.part(SLIT), Opening::new(u, w, lo, hi, Head::Flat), 0.05);
    if !s.full() {
        return;
    }
    let part = s.m.part(TRIM);
    for edge in [-1., 1.] {
        let at = u + edge * (w / 2. + 0.2);
        side.rib(part, [at - 0.2, at + 0.2], [lo - 0.4, hi + 0.4], 0.3);
    }
    let bars = s.m.part(STEELWORK);
    let n = ((hi - lo) / 2.4).round() as usize;
    for k in 1..n {
        let y = lo + (hi - lo) * k as f32 / n as f32;
        side.rib(bars, [u - w / 2., u + w / 2.], [y - 0.06, y + 0.06], 0.1);
    }
}

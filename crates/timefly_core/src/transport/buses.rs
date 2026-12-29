//! The buses of London and Karachi and the cabs and ambulances of New York ([`Town`]): the streets
//! they drive on, with the stops and traffic lights along them (`data/buses`, baked by `tools/bakers/bake_buses.py`), and how they
//! drive ([`drive`]).
//!
//! The buses follow no real route: at each junction a bus picks one of the ways on. Every
//! direction in the table leads on to others for ever, so a bus never reaches a dead end.
use std::collections::HashMap;
use std::io::Read;

use bevy_math::DVec2;

use crate::geo::{geo_to_render, latlon_to_geo};
use crate::region::frame::FrameBasis;

pub mod cars;
pub mod carts;
pub mod drive;
pub mod kinds;
pub mod laid;
pub mod lights;
mod town;
pub mod trikes;

pub use town::Town;

const MAGIC: &[u8; 4] = b"BUS1";
/// The most the table may decompress to.
const MAX_TABLE_BYTES: u64 = 4 * 1024 * 1024;

/// The side of the squares the streets are filed under (1e-7 degrees): some 560 m north to
/// south, and 350 m across.
const CELL: i32 = 50_000;
/// Metres to a degree of latitude.
const DEGREE_M: f64 = 111_250.0;
/// The sharpest turn a bus takes, as a cosine of the change of heading (the bake's `SHARPEST`).
pub const SHARPEST: f64 = -0.35;
const SHARPEST_SLACK: f64 = 0.02;

/// A stretch of street between two junctions.
#[derive(Clone, Debug)]
struct Street {
    ends: [u32; 2],
    half_m: f64,
    both_ways: bool,
    /// Longitude and latitude (1e-7 degrees).
    points: Vec<[i32; 2]>,
    length_m: f64,
    /// Where its stops are (m from its start), and whether each serves the buses that run
    /// against it.
    stops: Vec<(f64, bool)>,
    /// Where its traffic lights are (m from its start).
    lights: Vec<f64>,
}

/// A street driven one way: from its first point to its last, or `back`.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Run {
    street: u32,
    back: bool,
}

/// The streets the buses drive on.
#[derive(Debug, Default)]
pub struct Network {
    streets: Vec<Street>,
    /// The runs that leave each junction.
    leaving: Vec<Vec<Run>>,
    /// The streets that meet at each junction, those that only lead to it too.
    meeting: Vec<Vec<u32>>,
    /// The streets that pass through each square.
    cells: HashMap<[i32; 2], Vec<u32>>,
    keeps_right: bool,
}

/// Reads the table's little-endian values in turn. The table is compiled in and checked by its
/// tests.
struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> [u8; N] {
        let (head, rest) = self.0.split_first_chunk().expect("the bus table is whole");
        self.0 = rest;
        *head
    }
    fn u8(&mut self) -> u8 {
        self.take::<1>()[0]
    }
    fn u16(&mut self) -> u16 {
        u16::from_le_bytes(self.take())
    }
    fn i16(&mut self) -> i16 {
        i16::from_le_bytes(self.take())
    }
    fn u32(&mut self) -> u32 {
        u32::from_le_bytes(self.take())
    }
    fn i32(&mut self) -> i32 {
        i32::from_le_bytes(self.take())
    }
}

/// Metres east and south between two of the table's points.
fn step_m(a: [i32; 2], b: [i32; 2]) -> DVec2 {
    let lat = (f64::from(a[1]) + f64::from(b[1])) * 0.5e-7;
    DVec2::new(
        f64::from(b[0] - a[0]) * lat.to_radians().cos(),
        f64::from(a[1] - b[1]),
    ) * (DEGREE_M * 1e-7)
}

impl Network {
    /// Unpacks a table.
    fn unpack(table: &[u8]) -> Network {
        let packed = table.strip_prefix(MAGIC).expect("a bus table");
        let mut raw = Vec::new();
        ruzstd::decoding::StreamingDecoder::new(packed)
            .expect("the bus table is a zstd frame")
            .take(MAX_TABLE_BYTES)
            .read_to_end(&mut raw)
            .expect("the bus table unpacks");
        Network::read(&raw)
    }

    fn read(raw: &[u8]) -> Network {
        let mut r = Reader(raw);
        let [chains, _, stops, lights] = [(); 4].map(|()| r.u32() as usize);
        let mut streets: Vec<Street> = (0..chains)
            .map(|_| Street {
                ends: [r.u32(), r.u32()],
                half_m: f64::from(r.u8()) / 20.0,
                both_ways: r.u8() & 1 != 0,
                points: Vec::new(),
                length_m: 0.0,
                stops: Vec::new(),
                lights: Vec::new(),
            })
            .collect();
        for street in &mut streets {
            let count = r.u16();
            let mut at = [r.i32(), r.i32()];
            street.points.push(at);
            for _ in 1..count {
                at = at.map(|v| v + i32::from(r.i16()));
                street.points.push(at);
            }
            street.length_m = street
                .points
                .windows(2)
                .map(|p| step_m(p[0], p[1]).length())
                .sum();
        }
        for _ in 0..stops {
            let (street, at, flags) = (r.u32(), r.u16(), r.u8());
            let stop = (f64::from(at) / 10.0, flags & 1 != 0);
            streets[street as usize].stops.push(stop);
        }
        for _ in 0..lights {
            let (street, at, _) = (r.u32(), r.u16(), r.u8());
            let lights = &mut streets[street as usize].lights;
            lights.push(f64::from(at) / 10.0);
        }
        Network::new(streets)
    }

    fn new(streets: Vec<Street>) -> Network {
        let nodes = streets.iter().flat_map(|s| s.ends).max();
        let nodes = nodes.map_or(0, |n| n as usize + 1);
        let mut leaving = vec![Vec::new(); nodes];
        let mut meeting = vec![Vec::new(); nodes];
        let mut cells: HashMap<[i32; 2], Vec<u32>> = HashMap::new();
        for (street, s) in (0u32..).zip(&streets) {
            for back in [false, true].into_iter().take(1 + usize::from(s.both_ways)) {
                leaving[s.ends[usize::from(back)] as usize].push(Run { street, back });
            }
            for end in s.ends {
                meeting[end as usize].push(street);
            }
            for p in &s.points {
                let cell = cells.entry(p.map(|v| v.div_euclid(CELL))).or_default();
                if cell.last() != Some(&street) {
                    cell.push(street);
                }
            }
        }
        Network {
            streets,
            leaving,
            meeting,
            cells,
            keeps_right: false,
        }
    }

    /// The same streets where one drives on the right.
    fn on_the_right(self) -> Network {
        Network {
            keeps_right: true,
            ..self
        }
    }

    /// Which side of a street one keeps to: 1 for the left and -1 for the right.
    pub fn side(&self) -> f64 {
        if self.keeps_right { -1.0 } else { 1.0 }
    }

    fn street(&self, run: Run) -> &Street {
        &self.streets[run.street as usize]
    }

    /// The streets with a point in the squares within about `reach_m` of a place.
    pub fn near(&self, lat: f64, lon: f64, reach_m: f64) -> Vec<Run> {
        let [x, y] = [lon, lat].map(|v| (v * 1e7) as i32);
        let up = (reach_m / DEGREE_M * 1e7) as i32;
        let across = (f64::from(up) / lat.to_radians().cos()) as i32;
        let span = |v: i32, reach: i32| (v - reach).div_euclid(CELL)..=(v + reach).div_euclid(CELL);
        let mut streets: Vec<u32> = span(x, across)
            .flat_map(|cx| span(y, up).map(move |cy| [cx, cy]))
            .filter_map(|cell| self.cells.get(&cell))
            .flatten()
            .copied()
            .collect();
        streets.sort_unstable();
        streets.dedup();
        streets
            .into_iter()
            .map(|street| Run {
                street,
                back: false,
            })
            .collect()
    }

    /// The street of `run` driven the other way, where buses may.
    pub fn turned(&self, run: Run) -> Option<Run> {
        self.street(run).both_ways.then_some(Run {
            back: !run.back,
            ..run
        })
    }

    pub fn length_m(&self, run: Run) -> f64 {
        self.street(run).length_m
    }

    /// Half the carriageway's width (m).
    pub fn half_m(&self, run: Run) -> f64 {
        self.street(run).half_m
    }

    /// The junction a run leads to.
    pub fn end(&self, run: Run) -> u32 {
        self.street(run).ends[usize::from(!run.back)]
    }

    /// The middle of the street in the region's frame, in the direction of travel. `None` where
    /// the region's ground doesn't reach.
    pub fn path(&self, run: Run, basis: &FrameBasis) -> Option<Vec<DVec2>> {
        let mut path = self
            .street(run)
            .points
            .iter()
            .map(|p| {
                let [lon, lat] = p.map(|v| f64::from(v) * 1e-7);
                let (x, z) = basis.dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))?;
                Some(DVec2::new(x, z))
            })
            .collect::<Option<Vec<_>>>()?;
        if run.back {
            path.reverse();
        }
        Some(path)
    }

    /// Turns a distance from the street's start into one from the run's. The bake measured it on
    /// a flat map, up to 2 m in a kilometre out.
    fn along(&self, run: Run, at: f64) -> f64 {
        let length = self.street(run).length_m;
        let at = at.clamp(0.0, length);
        if run.back { length - at } else { at }
    }

    /// How far along the run its own stops are (m).
    pub fn stops(&self, run: Run) -> impl Iterator<Item = f64> {
        let stops = self.street(run).stops.iter();
        stops
            .filter(move |&&(_, back)| back == run.back)
            .map(move |&(at, _)| self.along(run, at))
    }

    /// How far along the run its traffic lights are (m).
    pub fn lights(&self, run: Run) -> impl Iterator<Item = f64> {
        let lights = self.street(run).lights.iter();
        lights.map(move |&at| self.along(run, at))
    }

    /// The run's unit headings (east, south) as it starts and as it ends.
    fn headings(&self, run: Run) -> [DVec2; 2] {
        let p = &self.street(run).points;
        let n = p.len();
        let first = step_m(p[0], p[1]).normalize_or_zero();
        let last = step_m(p[n - 2], p[n - 1]).normalize_or_zero();
        if run.back {
            [-last, -first]
        } else {
            [first, last]
        }
    }

    /// The runs a bus can take after `run`, with the turn onto each: its cosine, and its sine,
    /// positive to the right. Never back the way it came, nor round a hairpin.
    pub fn onward(&self, run: Run) -> impl Iterator<Item = (Run, DVec2)> {
        let [_, coming] = self.headings(run);
        self.leaving[self.end(run) as usize]
            .iter()
            .filter(move |next| next.street != run.street)
            .map(move |&next| {
                let [going, _] = self.headings(next);
                (next, DVec2::new(coming.dot(going), coming.perp_dot(going)))
            })
            .filter(|(_, turn)| turn.x > SHARPEST - SHARPEST_SLACK)
    }

    /// The streets that meet where a run ends, but for its own.
    fn meeting(&self, run: Run) -> impl Iterator<Item = &Street> {
        let streets = self.meeting[self.end(run) as usize].iter();
        streets
            .filter(move |&&street| street != run.street)
            .map(|&street| &self.streets[street as usize])
    }

    /// Whether a run ends at a junction, not just where its street changes.
    pub fn at_junction(&self, run: Run) -> bool {
        self.meeting(run).count() > 1
    }

    /// Half the width (m) of the widest other street at the junction a run ends at.
    pub fn across_m(&self, run: Run) -> f64 {
        self.meeting(run).map(|s| s.half_m).fold(0.0, f64::max)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::region::frame::RegionFrame;

    pub(crate) fn frame(lat: f64, lon: f64) -> FrameBasis {
        RegionFrame {
            center: geo_to_render(latlon_to_geo(lat, lon)),
        }
        .basis()
    }

    /// A made-up network of streets 9 m wide about (51.5, 0): each street's ends, whether it
    /// runs both ways, and its points in metres east and south.
    pub(crate) fn made_up(streets: &[(u32, u32, bool, &[[f64; 2]])]) -> Network {
        let across = 51.5f64.to_radians().cos();
        let lonlat = |p: &[f64; 2]| {
            [
                (p[0] / (DEGREE_M * across) * 1e7).round() as i32,
                515_000_000 - (p[1] / DEGREE_M * 1e7).round() as i32,
            ]
        };
        Network::new(
            streets
                .iter()
                .map(|&(from, to, both_ways, points)| {
                    let points: Vec<_> = points.iter().map(lonlat).collect();
                    Street {
                        ends: [from, to],
                        half_m: 4.5,
                        both_ways,
                        length_m: points.windows(2).map(|p| step_m(p[0], p[1]).length()).sum(),
                        points,
                        stops: Vec::new(),
                        lights: Vec::new(),
                    }
                })
                .collect(),
        )
    }

    fn runs(net: &Network) -> impl Iterator<Item = Run> {
        net.leaving.iter().flatten().copied()
    }

    #[test]
    fn every_way_a_bus_can_drive_leads_on() {
        for (town, least) in [
            (Town::London, 6_000),
            (Town::Karachi, 5_000),
            (Town::NewYork, 3_000),
        ] {
            let net = town.streets();
            assert!(runs(net).count() > least, "{town:?}");
            for run in runs(net) {
                assert!(net.onward(run).next().is_some(), "{run:?} is a dead end");
            }
        }
    }

    #[test]
    fn stops_and_lights_lie_on_their_streets_inside_the_box() {
        for (town, least) in [
            (Town::London, [4_000, 6_000]),
            (Town::Karachi, [40, 400]),
            (Town::NewYork, [1_000, 6_000]),
        ] {
            let net = town.streets();
            let (mut stops, mut lights) = (0, 0);
            for run in runs(net) {
                let length = 0.0..=net.length_m(run);
                assert!(net.stops(run).all(|at| length.contains(&at)));
                assert!(net.lights(run).all(|at| length.contains(&at)));
                assert!((3.5..=5.0).contains(&net.half_m(run)));
                stops += net.stops(run).count();
                lights += net.lights(run).count();
                for [lon, lat] in &net.street(run).points {
                    let at = Town::at(f64::from(*lat) * 1e-7, f64::from(*lon) * 1e-7);
                    assert_eq!(at, Some(town));
                }
            }
            assert!(stops > least[0] && lights > least[1], "{stops} {lights}");
        }
    }

    #[test]
    fn streets_are_found_from_the_squares_about_a_place() {
        let net = Town::London.streets();
        let near = net.near(51.513, -0.1, 500.0);
        assert!((20..1_000).contains(&near.len()), "{}", near.len());
        let basis = frame(51.513, -0.1);
        // Every street with a point within reach is among them.
        for run in runs(net).filter(|r| !r.back) {
            let path = net.path(run, &basis).unwrap();
            if path.iter().any(|p| p.length() < 480.0) {
                assert!(near.contains(&run));
            }
        }
        assert!(net.near(48.86, 2.35, 500.0).is_empty());
    }

    #[test]
    fn a_street_driven_back_is_its_mirror() {
        let net = made_up(&[
            (0, 1, true, &[[0.0, 0.0], [30.0, 0.0], [100.0, 0.0]]),
            (1, 2, false, &[[100.0, 0.0], [100.0, 80.0]]),
            (2, 0, false, &[[100.0, 80.0], [0.0, 0.0]]),
        ]);
        let run = net.leaving[0][0];
        let back = net.turned(run).unwrap();
        assert_eq!((net.end(run), net.end(back)), (1, 0));
        let basis = frame(51.5, 0.0);
        let mut path = net.path(run, &basis).unwrap();
        path.reverse();
        assert_eq!(net.path(back, &basis).unwrap(), path);
        // East then south is a right turn, and the one-way street can't be turned round in.
        let (next, turn) = net.onward(run).next().unwrap();
        assert!(turn.distance(DVec2::Y) < 1e-3, "{turn}");
        assert_eq!(net.turned(next), None);
        assert_eq!((net.at_junction(run), net.across_m(run)), (false, 4.5));
    }
}

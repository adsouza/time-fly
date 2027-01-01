//! The Tamil temple town ([`Style::TempleTown`](super::Style::TempleTown)): the Cholas' and
//! Vijayanagara's towns grew round their temple, not round a market or a palace (owner,
//! 2026-12-10: regional diversity for the Cholas).
//!
//! The temple stands in its walled court square to the compass, its gateway (gopuram) on the
//! east, and the town lies round it in rings of streets that follow the court's walls: the car
//! streets (ratha veedhi) along which the temple's chariots were drawn at the festivals, with
//! the four axial streets running out from the gates through every ring (Madurai's Chithirai,
//! Avani Moola and Masi streets; Srirangam's seven enclosures; Kanchipuram, Chidambaram,
//! Thanjavur; Michell 1993, Branfoot 2007). Along each car street the houses stand wall to wall
//! in rows, their fronts on the street and their yards behind, back to back with the next
//! ring's.
//!
//! - **The temple:** the sanctum in the middle of the court and its gateway on the east axis,
//!   the first two buildings, so [`super::architecture::regional_layout`] makes them its vimana
//!   and gopuram. A processional path runs from the gate to the sanctum.
//! - **The rings:** the first car street runs round the court's wall; each further one lies two
//!   house depths and a street out. A ring takes houses on all four sides, evenly round it
//!   when it is the last and not full, and leaves the corners open and the axial streets clear.
//! - **The houses:** [`HOUSE_M`] frontage and depth, wall to wall [`HOUSE_GAP_M`] apart, a
//!   short path from each front door to the street's middle.

use super::Site;
use super::layout::fields;
use super::model::seed_unit_at;
use super::model::{
    Building, FORM_HOUSE, FORM_STEPPED, Layout, MATERIAL_MONUMENT, MATERIAL_MUD_BRICK,
    OrientedRect, Path,
};
use crate::deep_time::YearCe;

/// The temple court's half side (m): about 70 m square, Thanjavur's inner court is about
/// 240 by 120 m, a town temple's far smaller.
pub const COURT_HALF_M: f64 = 36.0;
/// The sanctum's half side and the gateway's half length and half depth (m).
pub const SANCTUM_HALF_M: f64 = 11.0;
pub const GATE_HALF_M: [f64; 2] = [9.0, 6.0];
/// A car street's width (m): wide enough for the temple chariot and the crowd round it.
pub const CAR_STREET_M: f64 = 9.0;
/// An axial street's width (m), from each gate out through the rings.
pub const AXIAL_STREET_M: f64 = 10.0;
/// A row house's frontage and depth (m, the frontage ±10 % by the seed), and the gap between
/// neighbours (party walls).
pub const HOUSE_M: [f64; 2] = [7.5, 15.0];
pub const HOUSE_GAP_M: f64 = 0.4;
/// The share of its plot's depth a house fills, from the street; its yard behind.
const HOUSE_FILL: f64 = 0.8;
/// A house's height (m).
const HOUSE_HEIGHT_M: [f32; 2] = [4.0, 6.5];
/// The temple's buildings' heights before the regional design sets them (m).
const SANCTUM_HEIGHT_M: f32 = 14.0;
const GATE_HEIGHT_M: f32 = 10.0;
/// A house's spur path's width (m).
const SPUR_M: f64 = 1.5;

const STREAM_HOUSE: u32 = 0x7E_0001;
/// The axial streets' directions: east, south, west, north.
const AXES: [(f64, f64); 4] = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)];

/// A house plot on one side of a ring: the side (0 north, 1 east, 2 south, 3 west), its
/// position along the side, its band's inner and outer distance from the centre, and whether
/// its front faces in (onto the street inside it) or out.
#[derive(Copy, Clone, Debug)]
struct Plot {
    side: usize,
    along: f64,
    band: [f64; 2],
    faces_in: bool,
}

/// The temple town of `site` (a market town or town).
pub fn layout(site: &Site) -> Layout {
    let n = site.buildings.max(1) as usize;
    let unit = |k: u64| seed_unit_at(site.seed, STREAM_HOUSE, k);
    let mut out = Layout::default();
    out.buildings.push(Building {
        footprint: OrientedRect {
            centre: [0.0, 0.0],
            half: [SANCTUM_HALF_M; 2],
            yaw: 0.0,
        },
        height_m: SANCTUM_HEIGHT_M,
        form: FORM_STEPPED,
        material: MATERIAL_MONUMENT,
    });
    // The processional way from the east gate's outer face to the sanctum.
    out.paths.push(Path {
        points: vec![
            [COURT_HALF_M, 0.0],
            [COURT_HALF_M - 2.0 * GATE_HALF_M[1], 0.0],
            [SANCTUM_HALF_M, 0.0],
        ],
        width_m: 4.0,
    });
    if n >= 2 {
        // Long side along the court's east wall, its passage running east to west.
        out.buildings.push(Building {
            footprint: OrientedRect {
                centre: [COURT_HALF_M - GATE_HALF_M[1], 0.0],
                half: [GATE_HALF_M[1], GATE_HALF_M[0]],
                yaw: 0.0,
            },
            height_m: GATE_HEIGHT_M,
            form: FORM_STEPPED,
            material: MATERIAL_MONUMENT,
        });
    }
    let mut houses = n.saturating_sub(2);
    let ring_pitch = 2.0 * HOUSE_M[1] + CAR_STREET_M;
    let mut street = COURT_HALF_M + CAR_STREET_M / 2.0;
    let mut streets = Vec::new();
    let mut k = 0u64;
    let mut reach = COURT_HALF_M;
    while houses > 0 {
        streets.push(street);
        // The band outside this street (its houses face in) and, once a ring is out, the next
        // street's inner band (facing out): back to back.
        let a = street + CAR_STREET_M / 2.0;
        let plots: Vec<Plot> = [([a, a + HOUSE_M[1]], true)]
            .into_iter()
            .chain(std::iter::once((
                [a + HOUSE_M[1], a + 2.0 * HOUSE_M[1]],
                false,
            )))
            .flat_map(|(band, faces_in)| side_plots(band, faces_in))
            .collect();
        // The outer band faces the next street: open that street only if houses face it.
        let take = plots.len().min(houses);
        let mut faces_next = false;
        for i in 0..take {
            let p = plots[i * plots.len() / take];
            faces_next |= !p.faces_in;
            let size = 0.9 + 0.2 * unit(3 * k);
            let height = HOUSE_HEIGHT_M[0]
                + (HOUSE_HEIGHT_M[1] - HOUSE_HEIGHT_M[0]) * unit(3 * k + 1) as f32;
            let (b, spur) = house(p, size, height);
            out.buildings.push(b);
            out.paths.push(spur);
            reach = reach.max(p.band[1]);
            k += 1;
        }
        houses -= take;
        street += ring_pitch;
        if faces_next {
            streets.push(street);
        }
    }
    streets.dedup();
    for &s in &streets {
        out.paths.push(Path {
            points: vec![[s, s], [s, -s], [-s, -s], [-s, s], [s, s]],
            width_m: CAR_STREET_M,
        });
    }
    // The axial streets, from each gate of the court out to the last car street.
    let outer = streets.last().copied().unwrap_or(COURT_HALF_M);
    // None without a car street to reach (a town of its temple alone).
    let axes: &[(f64, f64)] = if streets.is_empty() { &[] } else { &AXES };
    for &(dx, dz) in axes {
        out.paths.push(Path {
            points: vec![
                [dx * COURT_HALF_M, dz * COURT_HALF_M],
                [dx * outer, dz * outer],
            ],
            width_m: AXIAL_STREET_M,
        });
    }
    if site.farming {
        out.fields = fields(site, reach.max(outer) + 20.0);
    }
    out
}

/// The plots of a band `[inner, outer]` (m from the centre) on all four sides, their fronts
/// facing in or out: along each side within the band's inner half side, so the corners stay
/// open, and clear of the axial street.
fn side_plots(band: [f64; 2], faces_in: bool) -> Vec<Plot> {
    let half = band[0];
    let pitch = HOUSE_M[0] * 1.1 + HOUSE_GAP_M;
    let count = ((2.0 * half) / pitch).floor() as usize;
    let step = 2.0 * half / count.max(1) as f64;
    let clear = AXIAL_STREET_M / 2.0 + HOUSE_M[0] * 0.55 + HOUSE_GAP_M;
    let mut out = Vec::new();
    for side in 0..4 {
        for j in 0..count {
            let along = -half + (j as f64 + 0.5) * step;
            if along.abs() < clear {
                continue;
            }
            out.push(Plot {
                side,
                along,
                band,
                faces_in,
            });
        }
    }
    out
}

/// The house on plot `p`, its frontage `size` times [`HOUSE_M`]'s, and the path from its front
/// door to the middle of the street it faces.
fn house(p: Plot, size: f64, height_m: f32) -> (Building, Path) {
    let depth = (p.band[1] - p.band[0]) * HOUSE_FILL;
    let front = if p.faces_in { p.band[0] } else { p.band[1] };
    let inward = if p.faces_in { 1.0 } else { -1.0 };
    let mid = front + inward * depth / 2.0;
    let street_mid = front - inward * CAR_STREET_M / 2.0;
    // (x, z) of a point `r` out from the centre on side `p.side`, `along` it.
    let at = |r: f64, along: f64| match p.side {
        0 => [along, -r],
        1 => [r, along],
        2 => [-along, r],
        _ => [-r, -along],
    };
    let frontage = HOUSE_M[0] * size / 2.0;
    let half = if p.side.is_multiple_of(2) {
        [frontage, depth / 2.0]
    } else {
        [depth / 2.0, frontage]
    };
    (
        Building {
            footprint: OrientedRect {
                centre: at(mid, p.along),
                half,
                yaw: 0.0,
            },
            height_m,
            form: FORM_HOUSE,
            material: MATERIAL_MUD_BRICK,
        },
        Path {
            points: vec![at(front, p.along), at(street_mid, p.along)],
            width_m: SPUR_M,
        },
    )
}

/// The recorded cities whose car streets ring their great temple, and the temple's point
/// (latitude, longitude): [`super::city::fabric`] lays their districts' houses in rings round it, not
/// in blocks round the city's recorded point. Madurai's Meenakshi (the Chithirai, Avani Moola and
/// Masi streets), Thanjavur's Brihadeeswarar, Kanchipuram's Ekambareswarar and Kumbakonam's Adi
/// Kumbeswarar. Vijayanagar (Hampi) is not ringed: its temples open onto long straight car
/// streets lined with colonnaded bazaars ([`BAZAAR_STREETS`]).
pub const CITY_TEMPLES: [(&str, [f64; 2]); 4] = [
    ("Madurai", [9.9197, 78.1194]),
    ("Thanjavur", [10.7828, 79.1318]),
    ("Kanchipuram", [12.8472, 79.7003]),
    ("Kumbakonam", [10.9583, 79.3711]),
];
/// A city temple's court half side (m): the Meenakshi temple's court is about 240 m square.
pub const CITY_COURT_HALF_M: f64 = 120.0;
/// A city temple's sanctum half side, and its gateway's half length and half depth (m):
/// Thanjavur's vimana stands on a base about 30 m square.
pub const CITY_SANCTUM_HALF_M: f64 = 15.0;
pub const CITY_GATE_HALF_M: [f64; 2] = [15.0, 9.0];
/// How long a city block runs along its car street before a cross lane cuts it, and the lane's
/// width (m).
pub const CITY_BLOCK_M: f64 = 120.0;
pub const CROSS_LANE_M: f64 = 5.0;

/// The point (latitude, longitude) of the great temple that `city`'s car streets ring, if they
/// do ([`CITY_TEMPLES`]).
pub fn city_temple(city: &str) -> Option<[f64; 2]> {
    CITY_TEMPLES
        .iter()
        .find(|(name, _)| *name == city)
        .map(|&(_, at)| at)
}

/// A block of row houses between two of a city's car streets: its centre (east and south of the
/// temple, m), its length along the streets and its depth (two houses back to back), and
/// whether it runs north to south (on the rings' east and west sides).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct RingBlock {
    pub centre: [f64; 2],
    pub size: [f64; 2],
    pub north_south: bool,
}

impl RingBlock {
    /// Its least and greatest corner (east, south of the temple).
    pub fn bounds(&self) -> ([f64; 2], [f64; 2]) {
        let [l, d] = self.size;
        let half = if self.north_south {
            [d / 2.0, l / 2.0]
        } else {
            [l / 2.0, d / 2.0]
        };
        let [x, z] = self.centre;
        ([x - half[0], z - half[1]], [x + half[0], z + half[1]])
    }
}

/// The distance (m) from a city temple out to ring `k`'s band of houses, inside and outside: the
/// first car street runs round the court's wall, each band two house depths deep, a car street
/// between bands.
pub fn city_band(k: u32) -> [f64; 2] {
    let pitch = 2.0 * HOUSE_M[1] + CAR_STREET_M;
    let inner = CITY_COURT_HALF_M + CAR_STREET_M + f64::from(k) * pitch;
    [inner, inner + 2.0 * HOUSE_M[1]]
}

/// The blocks of a city's rings whose bands lie between `near` and `far` (m, along the larger
/// of the two axes from the temple): on all four sides of each ring, the north and south sides
/// running out across the corners, cut by the axial streets and every [`CITY_BLOCK_M`] or so
/// by a cross lane.
pub fn city_ring_blocks(near: f64, far: f64) -> Vec<RingBlock> {
    let pitch = 2.0 * HOUSE_M[1] + CAR_STREET_M;
    let first = city_band(0)[0];
    let k_lo = ((near - first - 2.0 * HOUSE_M[1]) / pitch).floor().max(0.0) as u32;
    let k_hi = ((far - first) / pitch).ceil().max(0.0) as u32;
    let mut out = Vec::new();
    for k in k_lo..=k_hi {
        let [a, b] = city_band(k);
        if b < near || a > far {
            continue;
        }
        let mid = (a + b) / 2.0;
        let gap = AXIAL_STREET_M / 2.0;
        // North and south sides run out to the band's outer corners; east and west fill
        // between them.
        for (reach, north_south, across) in [
            (b, false, -mid),
            (b, false, mid),
            (a, true, mid),
            (a, true, -mid),
        ] {
            for (lo, hi) in [(-reach, -gap), (gap, reach)] {
                let len = hi - lo;
                let n = ((len + CROSS_LANE_M) / (CITY_BLOCK_M + CROSS_LANE_M))
                    .round()
                    .max(1.0);
                let step = (len + CROSS_LANE_M) / n;
                let block = step - CROSS_LANE_M;
                if block < 2.0 * HOUSE_M[0] {
                    continue;
                }
                for i in 0..n as usize {
                    let along = lo + i as f64 * step + block / 2.0;
                    out.push(RingBlock {
                        centre: if north_south {
                            [across, along]
                        } else {
                            [along, across]
                        },
                        size: [block, 2.0 * HOUSE_M[1]],
                        north_south,
                    });
                }
            }
        }
    }
    out
}

/// A temple whose car street runs straight out from its gateway, lined on both sides with
/// colonnaded bazaar pavilions (Vijayanagara's capital: Fritz & Michell, *Hampi*; the ASI's
/// survey of the sacred centre). Points are (latitude, longitude) from OpenStreetMap's
/// buildings and paths; the open street's width between the colonnades is an estimate from
/// the ruins' plan.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct BazaarStreet {
    /// The recorded city it stands in.
    pub city: &'static str,
    pub temple: &'static str,
    /// The main shrine.
    pub sanctum: [f64; 2],
    /// The gateway the street runs out from.
    pub gate: [f64; 2],
    /// The street's bearing (degrees clockwise from north), its length from the gate and its
    /// open width between the colonnades (m).
    pub bearing_deg: f64,
    pub length_m: f64,
    pub width_m: f64,
    /// The calendar year the street and its colonnades were laid out (about).
    pub from_ce: YearCe,
}

/// Vijayanagar's four great bazaars: the Virupaksha bazaar, 750 m east from the temple's east
/// gopura to the Nandi; the Krishna bazaar, about 570 m long and 50 m wide with its colonnades,
/// east from Krishnadevaraya's temple of 1515; the Achyutaraya (Sule) bazaar, north from the
/// temple of 1534 toward the river; and the Vitthala bazaar, almost a kilometre east-south-east
/// from the temple's east gate.
pub const BAZAAR_STREETS: [BazaarStreet; 4] = [
    BazaarStreet {
        city: "Vijayanagar",
        temple: "Virupaksha",
        sanctum: [15.335171, 76.458683],
        gate: [15.335062, 76.45993],
        bearing_deg: 100.5,
        length_m: 750.0,
        width_m: 30.0,
        from_ce: YearCe(1336.0),
    },
    BazaarStreet {
        city: "Vijayanagar",
        temple: "Krishna",
        sanctum: [15.330204, 76.460438],
        gate: [15.3302, 76.461],
        bearing_deg: 90.0,
        length_m: 600.0,
        width_m: 34.0,
        from_ce: YearCe(1515.0),
    },
    BazaarStreet {
        city: "Vijayanagar",
        temple: "Achyutaraya",
        sanctum: [15.331961, 76.470085],
        gate: [15.332617, 76.470146],
        bearing_deg: 355.3,
        length_m: 325.0,
        width_m: 25.0,
        from_ce: YearCe(1534.0),
    },
    BazaarStreet {
        city: "Vijayanagar",
        temple: "Vitthala",
        sanctum: [15.342229, 76.475178],
        gate: [15.3422, 76.47645],
        bearing_deg: 106.2,
        length_m: 940.0,
        width_m: 30.0,
        from_ce: YearCe(1513.0),
    },
];
/// A bazaar pavilion's length along the street and its depth (m): a colonnaded hall of a few
/// bays under a flat granite roof, one or two storeys.
pub const COLONNADE_M: [f64; 2] = [24.0, 8.0];
/// The gap between neighbouring pavilions (m), and how far the first stands from the gate.
pub const COLONNADE_GAP_M: f64 = 3.0;
pub const COLONNADE_START_M: f64 = 12.0;
/// A pavilion's height (m).
pub const COLONNADE_HEIGHT_M: f32 = 5.5;
/// How far the houses keep from a bazaar street's colonnades and from its temple's shrine and
/// gateway (m): the temple's court.
pub const BAZAAR_CLEAR_M: f64 = 3.0;
pub const BAZAAR_COURT_M: f64 = 45.0;

/// The bit (in [`super::city::fabric::District::bazaars`]) of each of `city`'s bazaar streets laid
/// out by calendar `year`.
pub fn city_bazaars(city: &str, year: YearCe) -> u8 {
    BAZAAR_STREETS
        .iter()
        .enumerate()
        .filter(|(_, b)| b.city == city && year >= b.from_ce)
        .fold(0, |bits, (k, _)| bits | 1 << k)
}

/// The pavilions along a bazaar street of `length` and open `width`, in the street's axes (m
/// along it from the gate, and across it, positive on its right): two rows facing each other
/// across the street, evenly from [`COLONNADE_START_M`] to its end; and their length along it
/// (about [`COLONNADE_M`]).
pub fn colonnades(length: f64, width: f64) -> (f64, Vec<[f64; 2]>) {
    let [bay, depth] = COLONNADE_M;
    let run = length - COLONNADE_START_M;
    let n = ((run + COLONNADE_GAP_M) / (bay + COLONNADE_GAP_M)).floor();
    if n < 1.0 {
        return (0.0, Vec::new());
    }
    let step = (run + COLONNADE_GAP_M) / n;
    let across = width / 2.0 + depth / 2.0;
    let mut out = Vec::new();
    for i in 0..n as usize {
        let along = COLONNADE_START_M + i as f64 * step + (step - COLONNADE_GAP_M) / 2.0;
        out.push([along, -across]);
        out.push([along, across]);
    }
    (step - COLONNADE_GAP_M, out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whichever side of its ring a house stands on and whichever way it faces, its front stands
    /// on the street's edge of its plot, its depth fills most of the plot behind, and its path
    /// runs from its door to the middle of the street before it.
    #[test]
    fn a_house_fronts_its_street_on_every_side() {
        let band = [54.0, 69.0];
        for (side, out) in [[0.0, -1.0], [1.0, 0.0], [0.0, 1.0], [-1.0, 0.0]]
            .into_iter()
            .enumerate()
        {
            // Along the side: turned a quarter clockwise (seen from above, z south) from `out`.
            let along = [-out[1], out[0]];
            for faces_in in [true, false] {
                let (house, path) = house(
                    Plot {
                        side,
                        along: 20.0,
                        band,
                        faces_in,
                    },
                    1.1,
                    5.0,
                );
                let r = |p: [f64; 2]| p[0] * out[0] + p[1] * out[1];
                let t = |p: [f64; 2]| p[0] * along[0] + p[1] * along[1];
                let f = house.footprint;
                let depth = 0.8 * 15.0;
                let (front, mid, street) = if faces_in {
                    (54.0, 54.0 + depth / 2.0, 54.0 - 4.5)
                } else {
                    (69.0, 69.0 - depth / 2.0, 69.0 + 4.5)
                };
                assert!((r(f.centre) - mid).abs() < 1e-9, "{side} {faces_in}: {f:?}");
                assert!((t(f.centre) - 20.0).abs() < 1e-9, "{side}: {f:?}");
                let (deep, wide) = if out[0] == 0.0 {
                    (f.half[1], f.half[0])
                } else {
                    (f.half[0], f.half[1])
                };
                assert!((deep - depth / 2.0).abs() < 1e-9 && (wide - 7.5 * 0.55).abs() < 1e-9);
                assert!((r(path.points[0]) - front).abs() < 1e-9, "{path:?}");
                assert!((r(path.points[1]) - street).abs() < 1e-9, "{path:?}");
                assert!(path.points.iter().all(|&p| (t(p) - 20.0).abs() < 1e-9));
            }
        }
    }

    /// The plots of a ring stand evenly along each side, the same on both of its halves, clear
    /// of the axial street in the middle.
    #[test]
    fn a_rings_plots_are_even_and_leave_the_axial_street_open() {
        let plots = side_plots([54.0, 69.0], true);
        for side in 0..4 {
            let at: Vec<f64> = plots
                .iter()
                .filter(|p| p.side == side)
                .map(|p| p.along)
                .collect();
            assert!(at.len() >= 10 && at.len().is_multiple_of(2), "{at:?}");
            for (a, b) in at.iter().zip(at.iter().rev()) {
                assert!((a + b).abs() < 1e-9, "{at:?}");
            }
            let pitch = at[1] - at[0];
            assert!(pitch >= HOUSE_M[0] * 1.1 + HOUSE_GAP_M);
            assert!((at[0] - pitch / 2.0 + 54.0).abs() < 1e-9, "{at:?}");
            let middle = at.windows(2).map(|w| w[1] - w[0]).fold(0.0, f64::max);
            assert!(middle >= AXIAL_STREET_M + HOUSE_M[0], "{at:?}");
        }
    }
}

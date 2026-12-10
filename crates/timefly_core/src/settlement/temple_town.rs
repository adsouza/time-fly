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
use super::layout::{
    Building, FORM_HOUSE, FORM_STEPPED, Layout, MATERIAL_MONUMENT, MATERIAL_MUD_BRICK,
    OrientedRect, Path, fields,
};
use super::sites::seed_unit_at;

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

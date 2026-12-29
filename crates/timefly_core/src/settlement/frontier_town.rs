//! The towns of the American West ([`Style::Frontier`](super::Style::Frontier)): one wide dirt
//! main street lined with timber stores behind false fronts, a boardwalk before them, hitching
//! rails along it, a livery barn at the end and a saloon or several (Tony, 2026-12-28: "Does the
//! 'wild West' era of America feature saloons with their swinging half doors?", then "Yes, let's
//! build that.").
//!
//! - **The street** is about 80 ft wide between the fronts, room to turn a team of oxen, and runs
//!   the way the ground does ([`super::Setting`]). A side street cuts each side after every few lots.
//! - **The fronts** are [`Design::FalseFront`] stores, [`Design::FrontierHotel`]s of two storeys,
//!   [`Design::Saloon`]s the fly can enter and a [`Design::Livery`] at each end. Their sizes are
//!   fixed ([`FrontierLot`]), since the saloon's room and doors are built to them.
//! - **Behind them** boarded houses stand on lots of their own along back streets, a white church
//!   among them.
//! - **Which towns:** the real ones of `data/culture/sites/frontier_towns.json`, by the years they
//!   stood, and from [`from_year`] to [`UNTIL`] the made-up market towns of the lattice
//!   ([`holds`]). The recorded cities keep their brick blocks, and the upper Rio Grande its adobe.
//!
//! Half doors were rarer than films have it, and the saloons that hung them had full doors too,
//! for the night (Legends of America, "Saloons of the American West"). Here every saloon has them.

use super::architecture::Design;
use super::layout::{
    Building, FORM_HOUSE, FORM_SHELTER, Layout, MATERIAL_BAKED_BRICK, MATERIAL_MUD_BRICK,
    MATERIAL_REED, MATERIAL_STONE, MaterialId, OrientedRect, Path,
};
use super::sites::seed_unit_at;
use super::{Site, Tier};
use crate::deep_time::{YearCe, YearsBp};
use crate::geo::{GeoDir, geo_to_latlon};

/// The culture that marks a real frontier town in the site tables.
pub const CULTURE: &str = "Old West";
/// The kit family its buildings are drawn in.
pub const FAMILY: &str = "frontier-timber";
/// The year by which a town's burnt timber fronts had mostly been rebuilt in brick.
pub const UNTIL: YearCe = YearCe(1915.0);

/// A main street building's lot (m): its frontage, its depth with the boardwalk, and its height
/// from its foot, which stands [`EMBED_M`] in the ground.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct FrontierLot {
    pub width_m: f64,
    pub depth_m: f64,
    pub height_m: f32,
}

/// How far (m) a building's foot is sunk in the ground (`timefly_settlement`'s
/// `BUILDING_EMBED_M`).
pub const EMBED_M: f32 = 0.3;
/// The top of the boardwalk and of the floors, over a building's foot (m).
pub const FLOOR_M: f32 = 0.55;
/// The boardwalk's depth (m), inside the front of the lot.
pub const WALK_M: f64 = 2.6;

impl FrontierLot {
    /// The lot of a main street building; `None` for any other design.
    pub const fn of(design: Design) -> Option<Self> {
        let (width_m, depth_m, height_m) = match design {
            Design::FalseFront => (7.0, 16.0, 6.0),
            Design::FrontierHotel => (11.0, 18.0, 9.0),
            Design::Saloon => (9.0, 18.0, 6.8),
            Design::Livery => (12.0, 18.0, 7.6),
            _ => return None,
        };
        Some(Self {
            width_m,
            depth_m,
            height_m,
        })
    }
}

/// The street between the boardwalks (m), and a side street and a back street.
const STREET_M: f64 = 19.0;
const SIDE_STREET_M: f64 = 9.0;
const BACK_STREET_M: f64 = 7.0;
/// The gap between neighbouring fronts (m).
const GAP_M: f64 = 0.3;
/// The depth kept behind the fronts for sheds and yards (m).
const YARD_M: f64 = 9.0;
/// A house's lot along its back street and away from it (m).
const HOUSE_LOT_M: [f64; 2] = [15.0, 20.0];
/// The share of a town's buildings on the main street, and the fewest and most of them.
const FRONT_SHARE: f64 = 0.4;
const FRONTS: [usize; 2] = [8, 64];
/// How many fronts stand between two side streets, on one side.
const BLOCK_FRONTS: usize = 7;
/// The share of the fronts' lots that lie empty, burnt or not yet built on.
const EMPTY_SHARE: f64 = 0.07;
/// A hitching rail (m): its half length and half thickness, and its height from its foot.
const RAIL_HALF_M: [f64; 2] = [1.6, 0.07];
pub const RAIL_HEIGHT_M: f32 = EMBED_M + 1.05;
/// How far (m) a rail stands out from the boardwalk.
const RAIL_OUT_M: f64 = 0.55;

const STREAM_YAW: u32 = 0xF20_0001;
const STREAM_FRONT: u32 = 0xF20_0002;
const STREAM_HOUSE: u32 = 0xF20_0003;
const STREAM_NAMES: u32 = 0xF20_0004;

/// The settled American West (longitude, latitude): west of the 97th meridian, within the
/// borders with Canada and Mexico.
const WEST: [[f64; 2]; 22] = [
    [-117.1, 32.55],
    [-114.8, 32.5],
    [-111.07, 31.33],
    [-108.2, 31.33],
    [-108.2, 31.78],
    [-106.5, 31.78],
    [-104.9, 30.6],
    [-103.1, 28.98],
    [-102.3, 29.88],
    [-101.4, 29.77],
    [-100.3, 28.3],
    [-99.5, 27.5],
    [-97.15, 25.95],
    [-97.4, 27.8],
    [-97.0, 30.0],
    [-97.0, 49.0],
    [-123.3, 49.0],
    [-124.75, 48.4],
    [-124.5, 40.4],
    [-122.1, 36.5],
    [-120.7, 34.4],
    [-118.4, 33.6],
];
/// The upper Rio Grande's towns of adobe round a plaza: south, north, west, east.
const RIO_GRANDE: [f64; 4] = [31.8, 37.0, -107.4, -104.9];

fn in_west(lat: f64, lon: f64) -> bool {
    let n = WEST.len();
    let crossings = (0..n)
        .filter(|&i| {
            let ([ax, ay], [bx, by]) = (WEST[i], WEST[(i + 1) % n]);
            (ay > lat) != (by > lat) && lon < ax + (lat - ay) / (by - ay) * (bx - ax)
        })
        .count();
    let [s, n, w, e] = RIO_GRANDE;
    crossings % 2 == 1 && !((s..=n).contains(&lat) && (w..=e).contains(&lon))
}

/// The year the first timber main streets stood at (`lat`, `lon`): California's and Oregon's gold
/// camps, then the rest with the later strikes and the railroads.
fn from_year(lat: f64, lon: f64) -> YearCe {
    let pacific = if lat >= 42.0 { -120.0 } else { -119.0 };
    YearCe(if lon < pacific && lat > 34.5 {
        1849.0
    } else {
        1859.0
    })
}

/// Whether a made-up settlement of `tier` at `geo` is a frontier town at `age`: a market town in
/// land no longer held by its own people ([`super::contact`]).
pub fn holds(geo: GeoDir, age: YearsBp, tier: Tier) -> bool {
    let year = age.date();
    if tier < Tier::MarketTown || year >= UNTIL {
        return false;
    }
    let (lat, lon) = geo_to_latlon(geo);
    in_west(lat, lon)
        && year >= from_year(lat, lon)
        && super::contact::native_area(geo, age).is_none()
}

/// The layout's axes: `u` along the main street, `v` across it.
struct Axes {
    yaw: f64,
}

impl Axes {
    fn at(&self, u: f64, v: f64) -> [f64; 2] {
        let (s, c) = self.yaw.sin_cos();
        [u * c + v * s, -u * s + v * c]
    }

    /// A building `size` across its front and deep about (`u`, `v`), its front facing the street
    /// from `side` (1 or -1) of it.
    fn rect(&self, [u, v]: [f64; 2], size: [f64; 2], side: f64) -> OrientedRect {
        OrientedRect {
            centre: self.at(u, v),
            half: [size[0] / 2.0, size[1] / 2.0],
            // The front is +z of the building's own axes: towards v = 0.
            yaw: self.yaw
                + if side > 0.0 {
                    std::f64::consts::PI
                } else {
                    0.0
                },
        }
    }
}

/// The finish of a front or a house: bare boards most often, and paint.
fn finish(roll: f64) -> MaterialId {
    match roll {
        r if r < 0.32 => MATERIAL_MUD_BRICK,
        r if r < 0.55 => MATERIAL_REED,
        r if r < 0.8 => MATERIAL_BAKED_BRICK,
        _ => MATERIAL_STONE,
    }
}

/// The designs along the street, one side after the other lot by lot: a livery barn at each end
/// (the first and the last lots), a saloon next to the middle and one in six beyond it, a hotel
/// in nine.
fn fronts(site: &Site, n: usize) -> Vec<Design> {
    let mut out = vec![Design::FalseFront; n];
    for (k, d) in out.iter_mut().enumerate() {
        *d = match seed_unit_at(site.seed, STREAM_FRONT, 4 * k as u64) {
            r if r < 0.17 => Design::Saloon,
            r if r < 0.28 => Design::FrontierHotel,
            _ => Design::FalseFront,
        };
    }
    out[n / 2] = Design::Saloon;
    out[n / 2 - 1] = Design::FrontierHotel;
    out[0] = Design::Livery;
    out[n - 1] = Design::Livery;
    out
}

/// How many names the saloons have between them.
pub const SALOON_NAMES: u32 = 44;

/// The look `look` of the saloon of the town `site` that has `nth` others before it, turned to a
/// name no other there has: its remainder by [`SALOON_NAMES`] is the name's number. Every town
/// starts somewhere in the list, and takes them in steps of its own (Tony, 2026-12-29: "Saloons
/// in any given town should have unique names.").
pub fn saloon_look(site: &Site, nth: u32, look: u32) -> u32 {
    /// Steps that come round to every name before any twice.
    const STEPS: [u32; 10] = [3, 5, 7, 9, 13, 15, 17, 19, 21, 23];
    let roll = |i| seed_unit_at(site.seed, STREAM_NAMES, i);
    let first = (roll(0) * f64::from(SALOON_NAMES)) as u32;
    let step = STEPS[(roll(1) * STEPS.len() as f64) as usize % STEPS.len()];
    let name = (first + nth % SALOON_NAMES * step) % SALOON_NAMES;
    let floor = look - look % SALOON_NAMES;
    floor
        .checked_add(name)
        .unwrap_or_else(|| floor - SALOON_NAMES + name)
}

/// The plan of the frontier town `site`.
pub fn layout(site: &Site) -> Layout {
    let axes = Axes {
        yaw: site
            .setting
            .axis_yaw
            .unwrap_or_else(|| std::f64::consts::PI * seed_unit_at(site.seed, STREAM_YAW, 0)),
    };
    let n = site.buildings.max(FRONTS[0] as u32) as usize;
    let shown = ((n as f64 * FRONT_SHARE).round() as usize).clamp(FRONTS[0], FRONTS[1]) & !1;
    let designs = fronts(site, shown);
    let mut out = Layout::default();
    let mut ends = [0.0f64; 2];
    let mut cuts: Vec<f64> = Vec::new();
    let mut taken = 0;
    // Both sides start at the town's west end and share their side streets, so each block is as
    // long as its longer side.
    let half: f64 = designs.iter().map(|&d| lot(d).width_m + GAP_M).sum::<f64>() / 4.0
        + SIDE_STREET_M * (shown / 2 / BLOCK_FRONTS) as f64 / 2.0;
    let mut start = -half;
    for block in designs.chunks(2 * BLOCK_FRONTS) {
        let mut longest = start;
        for (k, side) in [(0, -1.0), (1, 1.0)] {
            let mut u = start;
            for (j, &d) in block.iter().enumerate().skip(k).step_by(2) {
                let l = lot(d);
                let i = (taken + j) as u64;
                let mid = u + l.width_m / 2.0;
                u += l.width_m + GAP_M;
                let needed = !matches!(d, Design::FalseFront);
                if !needed && seed_unit_at(site.seed, STREAM_FRONT, 4 * i + 1) < EMPTY_SHARE {
                    continue;
                }
                front(site, &axes, &mut out, (d, i), (mid, side));
            }
            longest = longest.max(u);
        }
        taken += block.len();
        ends = [ends[0].min(start), longest];
        start = longest + SIDE_STREET_M;
        cuts.push(longest + SIDE_STREET_M / 2.0);
    }
    cuts.pop();
    out.paths.push(Path {
        points: vec![axes.at(ends[0] - 30.0, 0.0), axes.at(ends[1] + 30.0, 0.0)],
        width_m: STREET_M,
    });
    houses(site, &axes, &mut out, (n - shown, ends, &cuts));
    out
}

/// A main street building's lot.
fn lot(d: Design) -> FrontierLot {
    FrontierLot::of(d).expect("a main street building")
}

/// Stands front `d`, the `i`th, on its `side` of the street with its middle at `u`, and a hitching
/// rail before it.
fn front(site: &Site, axes: &Axes, out: &mut Layout, (d, i): (Design, u64), (u, side): (f64, f64)) {
    let l = lot(d);
    let v = side * (STREET_M + l.depth_m) / 2.0;
    out.buildings.push(Building {
        footprint: axes.rect([u, v], [l.width_m, l.depth_m], side),
        height_m: l.height_m,
        form: d.form(),
        material: finish(seed_unit_at(site.seed, STREAM_FRONT, 4 * i + 2)),
    });
    // Clear of the doors, which stand in the middle: to one side of them.
    let rail = d != Design::Livery
        && (d == Design::Saloon || seed_unit_at(site.seed, STREAM_FRONT, 4 * i + 3) < 0.45);
    if !rail {
        return;
    }
    let v = side * (STREET_M / 2.0 - RAIL_OUT_M);
    let off = l.width_m / 2.0 - RAIL_HALF_M[0] - 0.2;
    let both = d != Design::FalseFront;
    for along in [off, -off].into_iter().take(if both { 2 } else { 1 }) {
        out.buildings.push(Building {
            footprint: axes.rect([u + along, v], RAIL_HALF_M.map(|h| 2.0 * h), side),
            height_m: RAIL_HEIGHT_M,
            form: Design::HitchingRail.form(),
            material: MATERIAL_REED,
        });
    }
}

/// Lays the `n` houses along back streets on both sides, clear of the side streets at `cuts`, and
/// the church among them.
fn houses(site: &Site, axes: &Axes, out: &mut Layout, (n, ends, cuts): (usize, [f64; 2], &[f64])) {
    let unit = |k: usize, s: u64| seed_unit_at(site.seed, STREAM_HOUSE, 8 * k as u64 + s);
    let [along, deep] = HOUSE_LOT_M;
    let first = STREET_M / 2.0 + lot(Design::Livery).depth_m + YARD_M;
    let lots: Vec<f64> = (0..((ends[1] - ends[0]) / along) as usize)
        .map(|j| ends[0] + (j as f64 + 0.5) * along)
        .filter(|u| {
            cuts.iter()
                .all(|c| (c - u).abs() > (along + SIDE_STREET_M) / 2.0)
        })
        .collect();
    if lots.is_empty() {
        return;
    }
    let (mut stood, mut tried, mut row) = (0, 0, 0);
    let mut reach = STREET_M / 2.0;
    while stood < n && row < 12 {
        // Two rows to a back street, their fronts on it.
        let street = first + deep + (row / 2) as f64 * (2.0 * deep + BACK_STREET_M);
        for side in [-1.0, 1.0] {
            let outer = row % 2 == 1;
            let front_v = street + BACK_STREET_M / 2.0 * if outer { 1.0 } else { -1.0 };
            for &u in &lots {
                tried += 1;
                if stood >= n || unit(tried, 0) < 0.18 {
                    continue;
                }
                let church = stood == 0;
                let size = if church {
                    [8.0, 14.0]
                } else {
                    [7.0 + 2.5 * unit(tried, 1), 6.0 + 1.5 * unit(tried, 2)]
                };
                let set_back = 1.5 + 2.0 * unit(tried, 3);
                let away = if outer { 1.0 } else { -1.0 };
                let v = front_v + away * (set_back + size[1] / 2.0);
                let shift = (unit(tried, 4) - 0.5) * (along - size[0] - 1.5);
                let mut b = Building {
                    footprint: axes.rect([u + shift, side * v], size, side * away),
                    height_m: 4.4 + 1.0 * unit(tried, 5) as f32,
                    form: if unit(tried, 6) < 0.45 {
                        FORM_SHELTER
                    } else {
                        FORM_HOUSE
                    },
                    material: finish(unit(tried, 7)),
                };
                if church {
                    (b.form, b.height_m) = (Design::Chapel.form(), 13.0);
                    b.material = MATERIAL_BAKED_BRICK;
                }
                out.buildings.push(b);
                stood += 1;
            }
            if !outer {
                out.paths.push(Path {
                    points: vec![
                        axes.at(ends[0], side * street),
                        axes.at(ends[1], side * street),
                    ],
                    width_m: BACK_STREET_M,
                });
            }
            reach = reach.max(street);
        }
        row += 1;
    }
    // The side streets, and one past each end of the town, join them all.
    let edges = [ends[0] - SIDE_STREET_M / 2.0, ends[1] + SIDE_STREET_M / 2.0];
    for u in cuts.iter().copied().chain(edges) {
        out.paths.push(Path {
            points: vec![axes.at(u, -reach), axes.at(u, reach)],
            width_m: SIDE_STREET_M - 2.0,
        });
    }
}

#[cfg(test)]
mod tests;

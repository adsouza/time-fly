//! The listed falls: ones the game makes for itself from their river and the ground round them,
//! where the great ones ([`super`]) each have a survey of their own.
//!
//! `data/terrain/listed_falls.json` (tools/bakers/falls/listed.py) holds, per falls, where each
//! leap's brink lies, its lip's level and its drop, how wide the water is and how much of it there
//! is, and the river's line through it. That is under a kilobyte, against 70 for a survey.
//!
//! **The rule.** One patch lies along the river, its +u the way the water leaves the tallest leap.
//! Its nodes start from the region's own ground ([`Land`]). The river keeps the game's level where
//! that is over the lip above a brink and under the pool below it, so it only ever runs down.
//! Within reach of a brink the ground that the coarse survey blurred to a slope is stood up again:
//! what lay over the middle of the drop goes up to the lip, the rest down to scree. Below, the river
//! runs in a gorge no wider than its scree and walls need, where the ground round it is higher.
//! A brink runs from node to node, so that the cliff is one cell of the patch and stands upright.
//!
//! In a canyon narrower than the region's texels the river cuts them into a broad valley, so the row
//! gives the country round the falls too (`ground`), and the walls are the survey's.
//!
//! A falls whose river a power station has taken runs on as a stream from that year on (`later`):
//! the same cliff, with another width of water and another flow.

use serde::Deserialize;

use super::{Column, Curtain, Falls, PROFILE_POINTS, Patch, Phase};
use crate::deep_time::{CalendarYear, YearsBp};
use crate::geo::EARTH_RADIUS_KM;
use crate::region::falls_ground::{FallsPatch, NodeWater};
use crate::region::noise::gradient_noise2;
use crate::table_read::{Fault, ReadError};

pub const LISTED_FALLS_JSON: &str = include_str!("../../../../data/terrain/listed_falls.json");

/// A brink of a listed falls, for the river that runs over it.
#[derive(Clone, Copy, Debug)]
pub struct Brink {
    pub lat: f64,
    pub lon: f64,
    pub lip_m: f64,
    pub foot_m: f64,
}

/// The brinks of the listed falls that run at an age.
pub fn brinks(age: YearsBp) -> impl Iterator<Item = Brink> {
    let running = super::all().iter();
    running
        .filter_map(move |f| f.made_at(age))
        .flat_map(|made| {
            made.leaps.iter().map(|l| Brink {
                lat: l.latlon[0],
                lon: l.latlon[1],
                lip_m: f64::from(l.lip_m),
                foot_m: f64::from(l.foot_m),
            })
        })
}

/// The ring round the tallest leap at which the table gives today's heights, from north clockwise
/// (`ROUND_M` and `ROUND` in listed.py).
const ROUND_M: f64 = 900.0;
const ROUND: usize = 16;

/// How much (m) of the river's line at each end leads out of the patch (`LEAD_M` in listed.py).
const LEAD_M: f32 = 700.0;
/// How far (m) the patch goes on beside the river's line, and how much of that is its shoulder.
const MARGIN_M: f32 = 380.0;
const SHOULDER_M: f32 = 240.0;
/// The finest step (m) between nodes, and about how many nodes a patch has at the most.
const STEP_M: f32 = 8.0;
const MOST_NODES: f32 = 90_000.0;
/// How far (m) apart the river's line is read.
const STATION_M: f32 = 20.0;
/// How far (m) under the lowest pool the patch's levels count from: the river runs on down.
const BASE_UNDER_M: f32 = 160.0;

/// From how far (m) off a brink the river leaves its mapped line for the region's own channel, over
/// what length, and how far to each side it looks for it.
const LED_FROM_M: f32 = 350.0;
const LED_OVER_M: f32 = 350.0;
const LED_ASIDE_M: f32 = 240.0;
/// Half the width (m) at the most of a river the region doesn't draw.
const NARROW_M: f32 = 20.0;
/// How far (m) from a brink the river has its own width again.
const WIDENS_M: f32 = 500.0;
/// How far (m) above and below a brink the water is as wide as the falls.
const APRON_M: f32 = 45.0;
/// How far (m) above a brink the river quickens.
const QUICKENS_M: f32 = 200.0;
/// How steeply a river comes down to its lip, at the most.
const RUN_IN_SLOPE: f32 = 0.35;
/// A river steeper than this runs white.
const RAPID_SLOPE: f32 = 0.02;

/// The scree at the foot of a gorge's wall: its slope, and the share of the drop it reaches up...
const SCREE_SLOPE: f32 = 0.6;
const SCREE_SHARE: f32 = 0.3;
/// ...and the wall over it.
const WALL_SLOPE: f32 = 3.0;
/// How steeply a bank above the falls rises, at the most.
const BANK_SLOPE: f32 = 0.45;
/// How the ground beside the water rises at the least, and how far (m): the region's own channel
/// may lie there, a little beside this river.
const SHORE_SLOPE: f32 = 0.06;
const SHORE_M: f32 = 50.0;
/// How far (m) a wall's face is worn in and out.
const WORN_M: f32 = 7.0;
/// Falls at least this wide (m) part round rocks on their brink.
const PARTS_M: f32 = 150.0;

/// A lake or canal this far (m) from the river keeps its water, where it stands within
/// [`LAKE_M`] of the river's level.
const BESIDE_M: f32 = 90.0;
const LAKE_M: f32 = 3.0;
const DRY_M: f32 = -1.0e4;

const GRAVITY: f32 = 9.81;

/// What a falls is made from: the region's own ground and rivers, at local `[x, z]` metres.
pub trait Land {
    fn height_m(&self, at: [f32; 2]) -> f32;
    fn river(&self, at: [f32; 2]) -> Option<River>;
    /// The level (m) of any lake or broad water there.
    fn lake_m(&self, at: [f32; 2]) -> Option<f32>;
}

/// The region's own river at a point.
#[derive(Clone, Copy, Debug)]
pub struct River {
    pub level_m: f32,
    pub half_width_m: f32,
    /// How far (m) inside its bank the point is.
    pub inside_m: f32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    id: String,
    name: String,
    to_age_years: f64,
    flow_m3s: f32,
    width_m: f32,
    later: Option<Later>,
    ground: Option<Survey>,
    sources: String,
    around_m: [f32; ROUND],
    /// From upstream down.
    leaps: Vec<RowLeap>,
    line: Vec<[f64; 2]>,
}

/// What is left of a river since a year (CE).
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Later {
    year: CalendarYear,
    flow_m3s: f32,
    width_m: f32,
}

/// Today's heights (m) round a falls, row by row from its south-west corner.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Survey {
    south_west: [f64; 2],
    /// Between rows and between columns (degrees).
    step_deg: [f64; 2],
    columns: usize,
    heights_m: Vec<i16>,
}

impl Survey {
    fn check(&self) -> Result<(), Fault> {
        let whole = self.columns > 1 && self.heights_m.len().is_multiple_of(self.columns);
        if !whole
            || self.heights_m.len() < 2 * self.columns
            || self.step_deg.iter().any(|&d| d <= 0.0)
        {
            return Err(Fault::rule("a ground without its rows"));
        }
        Ok(())
    }

    /// The height at a place (latitude and longitude), or at the survey's edge nearest to it.
    fn height_m(&self, at: [f64; 2]) -> f32 {
        let last = [self.heights_m.len() / self.columns - 1, self.columns - 1];
        let [(j, fj), (i, fi)] = [0, 1].map(|k| {
            let steps = (at[k] - self.south_west[k]) / self.step_deg[k];
            let steps = steps.clamp(0.0, last[k] as f64);
            let low = (steps as usize).min(last[k] - 1);
            (low, (steps - low as f64) as f32)
        });
        let read = |j: usize, i: usize| f32::from(self.heights_m[j * self.columns + i]);
        let row = |j: usize| mix(read(j, i), read(j, i + 1), fi);
        mix(row(j), row(j + 1), fj)
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RowLeap {
    at: [f64; 2],
    lip_m: f32,
    drop_m: f32,
}

impl Row {
    fn check(&self) -> Result<(), Fault> {
        if self.leaps.is_empty() || self.line.len() < 2 {
            return Err(Fault::rule("a falls without a leap or a river"));
        }
        let later = self.later.map_or(f32::INFINITY, |l| l.width_m);
        if self.width_m.min(later) < 2.0 || self.leaps.iter().any(|l| l.drop_m < 5.0) {
            return Err(Fault::rule("a falls without a width or a drop"));
        }
        self.ground.as_ref().map_or(Ok(()), Survey::check)?;
        let foot = |l: &RowLeap| l.lip_m - l.drop_m;
        if self
            .leaps
            .windows(2)
            .any(|l| l[1].lip_m > foot(&l[0]) + 1.0)
        {
            return Err(Fault::Order("leaps"));
        }
        Ok(())
    }

    fn tallest(&self) -> &RowLeap {
        let taller = |a: &&RowLeap, b: &&RowLeap| a.drop_m.total_cmp(&b.drop_m);
        self.leaps.iter().max_by(taller).expect("checked")
    }
}

/// Reads the listed falls as falls of the table.
pub(super) fn parse(json: &str) -> Result<Vec<Falls>, ReadError> {
    let rows: Vec<Row> = serde_json::from_str(json)?;
    rows.into_iter()
        .map(|row| {
            row.check().map_err(|e| e.at(&row.id))?;
            Ok(falls_of(row))
        })
        .collect()
}

/// A listed falls' leaps and its river, in the axes of its patch.
#[derive(Clone, Debug)]
pub(super) struct Made {
    pub(super) flow_m3s: f32,
    width_m: f32,
    around_m: [f32; ROUND],
    /// Today's heights at its patch's nodes, where its row gives them; else they are the region's.
    ground_m: Vec<f32>,
    leaps: Vec<Leap>,
    /// The river's line, [`STATION_M`] apart.
    line: Vec<[f32; 2]>,
    /// Half the patch's length along its u.
    half_u_m: f32,
    step_m: f32,
}

#[derive(Clone, Debug)]
struct Leap {
    at: [f32; 2],
    latlon: [f64; 2],
    lip_m: f32,
    foot_m: f32,
    /// Its place along the line: the first station past it.
    station: usize,
}

fn metres_per_degree() -> f64 {
    EARTH_RADIUS_KM * 1000.0 * 1f64.to_radians()
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Noise within about ±1 that changes over `cell_m` metres.
fn noise(at: [f32; 2], cell_m: f32, seed: u32) -> f32 {
    let at = at.map(|m| m / cell_m);
    gradient_noise2(
        at.map(|m| m.floor() as i32),
        at.map(|m| m - m.floor()),
        seed,
    )
}

/// `line` read at every `step` metres of its length.
fn stations(line: &[[f32; 2]], step: f32) -> Vec<[f32; 2]> {
    let mut out = vec![line[0]];
    let mut left = step;
    for w in line.windows(2) {
        let length = distance(w[0], w[1]);
        let mut at = left;
        while at <= length {
            out.push([0, 1].map(|k| mix(w[0][k], w[1][k], at / length)));
            at += step;
        }
        left = at - length;
    }
    out
}

fn nearest(line: impl Iterator<Item = [f32; 2]>, at: [f32; 2]) -> usize {
    line.map(|p| (p[0] - at[0]).powi(2) + (p[1] - at[1]).powi(2))
        .enumerate()
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map_or(0, |(k, _)| k)
}

fn falls_of(row: Row) -> Falls {
    let tallest = row.tallest();
    let [lat, lon] = tallest.at;
    let per_degree = metres_per_degree();
    let east = per_degree * lat.to_radians().cos();
    let plane = |[a, b]: [f64; 2]| [((b - lon) * east) as f32, (-(a - lat) * per_degree) as f32];
    let line: Vec<[f32; 2]> = row.line.iter().copied().map(plane).collect();
    let line = stations(&line, STATION_M);
    let brink = nearest(line.iter().copied(), [0.0; 2]);
    let (from, to) = (
        line[brink.saturating_sub(1)],
        line[(brink + 4).min(line.len() - 1)],
    );
    let yaw = (to[1] - from[1]).atan2(to[0] - from[0]);
    let (sin, cos) = yaw.sin_cos();
    let own = |[x, z]: [f32; 2]| [x * cos + z * sin, z * cos - x * sin];
    let line: Vec<[f32; 2]> = line.into_iter().map(own).collect();
    let lead = ((LEAD_M / STATION_M) as usize).min((line.len() - 1) / 3);
    let ends = |k: usize| {
        let of = line[lead..line.len() - lead].iter().map(|p| p[k]);
        let ends = (
            of.clone().fold(f32::MAX, f32::min),
            of.fold(f32::MIN, f32::max),
        );
        (ends.0 - MARGIN_M, ends.1 + MARGIN_M)
    };
    let (u, v) = (ends(0), ends(1));
    let area = (u.1 - u.0) * (v.1 - v.0);
    let step_m = (area / MOST_NODES).sqrt().max(STEP_M);
    let count = |(low, high): (f32, f32)| ((high - low) / step_m).ceil() as u32 + 1;
    let (columns, rows) = (count(u), count(v));
    let middle = [0.5 * (u.0 + u.1), 0.5 * (v.0 + v.1)];
    let shifted = |[u, v]: [f32; 2]| [u - middle[0], v - middle[1]];
    let line: Vec<[f32; 2]> = line.into_iter().map(shifted).collect();
    let leaps: Vec<Leap> = (row.leaps.iter())
        .map(|l| {
            let at = shifted(own(plane(l.at)));
            Leap {
                at,
                latlon: l.at,
                lip_m: l.lip_m,
                foot_m: l.lip_m - l.drop_m,
                station: nearest(line.iter().copied(), at) + 1,
            }
        })
        .collect();
    let [x, z] = [
        middle[0] * cos - middle[1] * sin,
        middle[0] * sin + middle[1] * cos,
    ];
    let patch = Patch {
        lat: lat - f64::from(z) / per_degree,
        lon: lon + f64::from(x) / east,
        yaw_deg: f64::from(yaw).to_degrees(),
        step_m,
        shoulder_m: SHOULDER_M,
        base_m: leaps[leaps.len() - 1].foot_m - BASE_UNDER_M,
        columns,
        rows,
    };
    let half = [columns, rows].map(|n| 0.5 * (n - 1) as f32 * step_m);
    let ground_m = row.ground.as_ref().map_or_else(Vec::new, |survey| {
        coarse(columns as usize, rows as usize, |i, j| {
            let at = [i, j].map(|n| n as f32 * step_m);
            let [u, v] = [0, 1].map(|k| at[k] - half[k] + middle[k]);
            let (x, z) = (u * cos - v * sin, u * sin + v * cos);
            survey.height_m([lat - f64::from(z) / per_degree, lon + f64::from(x) / east])
        })
    });
    let made = Made {
        ground_m,
        flow_m3s: row.flow_m3s,
        width_m: row.width_m,
        around_m: row.around_m,
        half_u_m: half[0],
        step_m,
        leaps,
        line,
    };
    let since = row.later.map(|l| {
        let left = Made {
            flow_m3s: l.flow_m3s,
            width_m: l.width_m,
            ..made.clone()
        };
        (YearsBp::of_year(l.year.0).0, left)
    });
    let runs: Vec<(f64, Made)> = (since.into_iter())
        .chain([(row.to_age_years, made)])
        .collect();
    let phase = |&(to_age_years, _): &(f64, Made)| Phase {
        to_age_years,
        changes: Vec::new(),
        curtains: Vec::new(),
    };
    Falls {
        id: row.id,
        name: row.name,
        lat,
        lon,
        to_age_years: row.to_age_years,
        flow_m3s: row.flow_m3s,
        sources: row.sources,
        patches: vec![patch],
        phases: runs.iter().map(phase).collect(),
        ground: 0,
        curtains: 0,
        changes: None,
        made: runs.into_iter().map(|(_, made)| made).collect(),
    }
}

impl Made {
    /// The places of a ring round the brink (latitude and longitude) and today's heights there.
    pub(super) fn around(&self, lat: f64, lon: f64) -> impl Iterator<Item = ([f64; 2], f32)> {
        let per_degree = metres_per_degree();
        self.around_m.iter().enumerate().map(move |(k, &h)| {
            let (sin, cos) = (k as f64 * std::f64::consts::TAU / ROUND as f64).sin_cos();
            let north = ROUND_M * cos / per_degree;
            let east = ROUND_M * sin / (per_degree * lat.to_radians().cos());
            ([lat + north, lon + east], h)
        })
    }

    fn half_m(&self) -> f32 {
        0.5 * self.width_m
    }

    /// How far (m) from a brink the cliff round it is stood up.
    fn reach_m(&self, leap: &Leap) -> f32 {
        (0.9 * self.width_m)
            .max(leap.lip_m - leap.foot_m)
            .max(120.0)
    }

    /// The u of a brink's last high node on the row at `v`: the edge is worn back in its middle.
    fn edge(&self, leap: &Leap, v: f32) -> f32 {
        let across = v - leap.at[1];
        let t = (across / self.half_m()).clamp(-1.6, 1.6);
        let back = (0.12 * self.width_m).min(25.0) * (t * t - 0.5);
        // So little that the edge never moves by more than a node from one row to the next.
        let rough = (0.08 * self.width_m).min(10.0);
        let worn = rough * noise([across, leap.lip_m], 60.0, 71);
        let u = leap.at[0] + back + worn;
        ((u + self.half_u_m) / self.step_m).floor() * self.step_m - self.half_u_m
    }

    /// Whether a rock on the brink parts the water on the row at `v`.
    fn parted(&self, leap: &Leap, v: f32) -> bool {
        let across = v - leap.at[1];
        self.width_m >= PARTS_M && noise([across, leap.foot_m], 38.0, 72) > 0.42
    }

    /// The sheets it falls in, over the patch's base.
    pub(super) fn curtains(&self, patch: &Patch) -> Vec<Curtain> {
        (self.leaps.iter())
            .flat_map(|leap| self.sheets(leap, patch))
            .collect()
    }

    fn sheets(&self, leap: &Leap, patch: &Patch) -> Vec<Curtain> {
        let half_v = 0.5 * (patch.rows - 1) as f32 * self.step_m;
        let count = (self.width_m / (0.5 * self.step_m)).ceil().max(6.0) as usize;
        let rows = |v: f32| {
            let j = (v + half_v) / self.step_m;
            let at = |j: f32| j * self.step_m - half_v;
            (at(j.floor()), at(j.floor() + 1.0), j - j.floor())
        };
        let columns = (0..=count).map(|k| {
            let v = leap.at[1] + self.half_m() * (2.0 * k as f32 / count as f32 - 1.0);
            let (a, b, t) = rows(v);
            let parted = self.parted(leap, a) || self.parted(leap, b);
            let u = mix(self.edge(leap, a), self.edge(leap, b), t);
            (!parted).then(|| self.column(leap, [u, v], patch.base_m))
        });
        let columns: Vec<Option<Column>> = columns.collect();
        columns
            .split(Option::is_none)
            .filter(|run| run.len() >= 4)
            .map(|run| Curtain {
                patch: 0,
                columns: run.iter().flatten().copied().collect(),
            })
            .collect()
    }

    /// Water that leaves the brink level, fast enough to clear the cell its cliff stands in, also
    /// where the next row's stands a node further out.
    fn column(&self, leap: &Leap, brink: [f32; 2], base_m: f32) -> Column {
        let drop = leap.lip_m - leap.foot_m;
        let falls_s = (2.0 * drop / GRAVITY).sqrt();
        let speed = (2.1 * self.step_m / falls_s).max(3.2);
        let lip = leap.lip_m - base_m;
        Column {
            brink,
            out: [1.0, 0.0],
            profile: std::array::from_fn(|k| match k {
                0 => [-5.0, lip + 0.3],
                1 => [0.0, lip + 0.1],
                _ => {
                    let t = falls_s * (k - 1) as f32 / (PROFILE_POINTS - 2) as f32;
                    [speed * t, lip - 0.5 * GRAVITY * t * t]
                }
            }),
        }
    }

    /// Its ground in a region where `land` stands `moved_m` over today's. `patch` has its place and
    /// size there, and no nodes yet.
    pub(super) fn ground(
        &self,
        mut patch: FallsPatch,
        land: &impl Land,
        moved_m: f32,
    ) -> FallsPatch {
        let river = self.river(&patch, land, moved_m);
        let (columns, rows) = (patch.columns as usize, patch.rows as usize);
        let heights = if self.ground_m.is_empty() {
            let read = |i, j| land.height_m(patch.node_at(i, j)) - moved_m;
            &coarse(columns, rows, read)
        } else {
            &self.ground_m
        };
        // Dry ground lies far under every level, so that a shore falls between the two.
        let waters = coarse(columns, rows, |i, j| {
            land.lake_m(patch.node_at(i, j)).unwrap_or(DRY_M)
        });
        let half_v = 0.5 * (rows - 1) as f32 * self.step_m;
        let mut nodes = Vec::with_capacity(columns * rows);
        for j in 0..rows {
            let v = j as f32 * self.step_m - half_v;
            let edges: Vec<f32> = self.leaps.iter().map(|l| self.edge(l, v)).collect();
            let beside = |l: &Leap| [v - self.step_m, v + self.step_m].map(|v| self.edge(l, v));
            let brows: Vec<f32> = (self.leaps.iter().zip(&edges))
                .map(|(l, edge)| beside(l).into_iter().fold(*edge, f32::max))
                .collect();
            for i in 0..columns {
                let u = i as f32 * self.step_m - self.half_u_m;
                let node = Node {
                    made: self,
                    river: &river,
                    edges: &edges,
                    brows: &brows,
                    at: [u, v],
                };
                let k = j * columns + i;
                let (height, water) = node.shape(heights[k], waters[k] - moved_m);
                let water = NodeWater {
                    level_m: water.level_m - patch.base_m,
                    ..water
                };
                nodes.push([height, water.pack()]);
            }
        }
        patch.nodes = nodes;
        patch.raise(moved_m);
        patch
    }

    /// How far (m) station `k` lies from the nearest brink, along the river.
    fn away_m(&self, k: usize) -> f32 {
        (self.leaps.iter())
            .map(|l| (l.station as f32 - k as f32).abs() * STATION_M)
            .fold(f32::MAX, f32::min)
    }

    /// The river's mapped line inside its patch, every 5 m, but by its brinks.
    #[cfg(test)]
    pub(super) fn course_past_brinks(&self, patch: &FallsPatch) -> Vec<[f32; 2]> {
        let half = [patch.columns, patch.rows].map(|n| 0.5 * (n - 1) as f32 * self.step_m);
        let inside = |p: &[f32; 2]| (0..2).all(|k| p[k].abs() < half[k] - 2.0 * self.step_m);
        (stations(&self.line, 5.0).into_iter())
            .filter(inside)
            .filter(|p| self.leaps.iter().all(|l| distance(*p, l.at) > 60.0))
            .collect()
    }

    /// The way the river runs at station `k`.
    fn way(&self, k: usize) -> [f32; 2] {
        let last = self.line.len() - 1;
        let [a, b] = [k.saturating_sub(2), (k + 2).min(last)].map(|k| self.line[k]);
        let length = distance(a, b).max(1.0);
        [(b[0] - a[0]) / length, (b[1] - a[1]) / length]
    }

    /// The river's line in a region: over the brinks where it is mapped, and away from them in the
    /// region's own channel, so that the two meet at the patch's edge.
    fn led(&self, patch: &FallsPatch, land: &impl Land) -> Vec<[f32; 2]> {
        let aside = |k: usize, off: f32| {
            let ([u, v], [du, dv]) = (self.line[k], self.way(k));
            [u - dv * off, v + du * off]
        };
        let steps = (LED_ASIDE_M / STEP_M) as i32;
        let mut offs = vec![0.0; self.line.len()];
        for (k, off) in offs.iter_mut().enumerate() {
            let share = smooth((self.away_m(k) - LED_FROM_M) / LED_OVER_M);
            if share <= 0.0 {
                continue;
            }
            let found = (-steps..=steps).filter_map(|n| {
                let off = n as f32 * STEP_M;
                let [u, v] = aside(k, off);
                let [x, _, z] = patch.local([u, 0.0, v]);
                Some((land.river([x, z])?.inside_m, off))
            });
            let middle = found.max_by(|a, b| a.0.total_cmp(&b.0));
            *off = middle.map_or(0.0, |(_, off)| off * share);
        }
        (0..offs.len())
            .map(|k| {
                let near = &offs[k.saturating_sub(3)..(k + 4).min(offs.len())];
                aside(k, near.iter().sum::<f32>() / near.len() as f32)
            })
            .collect()
    }

    /// The river along its line: down from the game's level to each lip, and on from each pool.
    fn river(&self, patch: &FallsPatch, land: &impl Land, moved_m: f32) -> Vec<Station> {
        let line = self.led(patch, land);
        let mut level = f32::INFINITY;
        let mut out: Vec<Station> = Vec::with_capacity(line.len());
        for (k, at) in line.into_iter().enumerate() {
            let [x, _, z] = patch.local([at[0], 0.0, at[1]]);
            let river = land.river([x, z]);
            let here = river.map_or_else(|| land.height_m([x, z]), |r| r.level_m) - moved_m;
            let part = self.leaps.iter().filter(|l| l.station <= k).count();
            if let Some(last) = part.checked_sub(1) {
                level = level.min(self.leaps[last].foot_m);
            }
            level = level.min(here);
            if let Some(next) = self.leaps.get(part) {
                let to_lip = (next.station - 1 - k) as f32 * STATION_M;
                let most = next.lip_m + RUN_IN_SLOPE * (to_lip - STATION_M).max(0.0);
                level = level.clamp(next.lip_m, most);
            }
            let own = river.map_or(self.half_m().min(NARROW_M), |r| r.half_width_m);
            let half = mix(self.half_m(), own, smooth(self.away_m(k) / WIDENS_M));
            let falls_here = self.leaps.iter().any(|l| l.station == k);
            let before = out.last().map_or(level, |s| s.level_m);
            out.push(Station {
                at,
                level_m: level,
                half_m: half.max(0.8 * self.step_m),
                way: self.way(k),
                steep: !falls_here && (before - level) / STATION_M > RAPID_SLOPE,
            });
        }
        out
    }
}

/// What the land holds at a patch's nodes (column and row), read at every fourth: its own texels lie
/// far wider apart.
fn coarse(columns: usize, rows: usize, land: impl Fn(usize, usize) -> f32) -> Vec<f32> {
    const EVERY: usize = 4;
    let wide = (columns - 1).div_ceil(EVERY) + 1;
    let tall = (rows - 1).div_ceil(EVERY) + 1;
    let read: Vec<f32> = (0..wide * tall)
        .map(|k| land(k % wide * EVERY, k / wide * EVERY))
        .collect();
    let part = |i: usize| (i / EVERY, (i % EVERY) as f32 / EVERY as f32);
    let mut out = Vec::with_capacity(columns * rows);
    for (j, fv) in (0..rows).map(part) {
        for (i, fu) in (0..columns).map(part) {
            let at = |i: usize, j: usize| read[j.min(tall - 1) * wide + i.min(wide - 1)];
            let row = |j: usize| mix(at(i, j), at(i + 1, j), fu);
            out.push(mix(row(j), row(j + 1), fv));
        }
    }
    out
}

/// The river at a point of its line.
#[derive(Clone, Copy, Debug)]
struct Station {
    at: [f32; 2],
    level_m: f32,
    half_m: f32,
    way: [f32; 2],
    steep: bool,
}

/// The river at the point of its line nearest to a node.
#[derive(Clone, Copy, Debug)]
struct Near {
    /// The nearest station.
    station: usize,
    /// The two stations it lies between, and how far from the first to the second (0 to 1).
    between: [usize; 2],
    t: f32,
    /// How far (m) outside the river's own water the node is: negative in it.
    out_m: f32,
}

/// One node of a patch being made.
struct Node<'a> {
    made: &'a Made,
    river: &'a [Station],
    /// Each leap's brink on the node's row.
    edges: &'a [f32],
    /// The furthest out that each stands on that row and the two beside it.
    brows: &'a [f32],
    at: [f32; 2],
}

/// Where a node lies by the river.
struct Place {
    /// How many leaps the river has made before it.
    part: usize,
    /// How far (m) outside the water it is: negative in it.
    out_m: f32,
    station: Station,
    /// How far (m) above the next brink it is, on the falls' own width.
    above_m: Option<f32>,
    /// Whether it touches the cliff under a brink: water that ran there would climb it.
    under: bool,
}

impl Node<'_> {
    /// How many brinks lie behind it: near one its own side of the edge tells, but by the river
    /// itself, which may turn back beside its cliff, the river's line does.
    fn part(&self, Near { station, out_m, .. }: Near) -> usize {
        let past = |(leap, edge): (&Leap, &f32)| {
            let apart = station.abs_diff(leap.station) as f32 * STATION_M;
            let by_river = out_m < APRON_M && apart > self.made.half_m() + 2.0 * APRON_M;
            if by_river || distance(self.at, leap.at) > 1.5 * self.made.reach_m(leap) {
                station >= leap.station
            } else {
                self.at[0] > edge + 0.5
            }
        };
        let passed = self.made.leaps.iter().zip(self.edges).map(past);
        passed.take_while(|&p| p).count()
    }

    fn near(&self) -> Near {
        let station = nearest(self.river.iter().map(|s| s.at), self.at);
        let end = self.river.len() - 1;
        let on = |a: usize| {
            let (from, to) = (self.river[a], self.river[a + 1]);
            let (du, dv) = (to.at[0] - from.at[0], to.at[1] - from.at[1]);
            let (u, v) = (self.at[0] - from.at[0], self.at[1] - from.at[1]);
            let t = ((u * du + v * dv) / (du * du + dv * dv).max(1.0)).clamp(0.0, 1.0);
            let half_m = mix(from.half_m, to.half_m, t);
            Near {
                station,
                between: [a, a + 1],
                t,
                out_m: (u - du * t).hypot(v - dv * t) - half_m,
            }
        };
        let (before, after) = (on(station.clamp(1, end) - 1), on(station.min(end - 1)));
        if before.out_m < after.out_m {
            before
        } else {
            after
        }
    }

    fn place(&self) -> Place {
        let made = self.made;
        let near = self.near();
        let part = self.part(near);
        let first = part.checked_sub(1).map_or(0, |k| made.leaps[k].station);
        let last = (made.leaps.get(part)).map_or(self.river.len() - 1, |l| l.station - 1);
        let own = |k: usize| self.river[k.clamp(first.min(last), last)];
        let [a, b] = near.between.map(own);
        let station = Station {
            level_m: mix(a.level_m, b.level_m, near.t),
            ..own(near.station)
        };
        let mut out_m = near.out_m;
        let step = made.step_m;
        // By a brink the water is as wide as the falls, and only there does it come to the edge.
        let mut beside = |leap: &Leap, along: f32, edge_m: f32| {
            let across = (self.at[1] - leap.at[1]).abs() - made.half_m();
            let near = (0.0..APRON_M.max(5.0 * step)).contains(&along);
            if near && across < made.reach_m(leap) {
                out_m = out_m.min(across);
                if along < edge_m {
                    out_m = out_m.max(across);
                }
            }
            near && across < 0.5 * step
        };
        let above = made.leaps.get(part).zip(self.edges.get(part));
        let above_m = above.and_then(|(leap, edge)| {
            let along = edge - self.at[0];
            beside(leap, along + 0.5, 2.5 * step).then_some(along)
        });
        let under = part.checked_sub(1).is_some_and(|k| {
            beside(&made.leaps[k], self.at[0] - self.edges[k], 1.5 * step)
                && self.at[0] - self.brows[k] < 1.5 * step
        });
        Place {
            part,
            out_m,
            station,
            above_m,
            under,
        }
    }

    /// The land with the cliff round each brink it lies by stood up.
    fn stood(&self, mut height: f32, part: usize) -> f32 {
        for (k, leap) in self.made.leaps.iter().enumerate() {
            if k != part && k + 1 != part {
                continue;
            }
            let (away, reach) = (distance(self.at, leap.at), self.made.reach_m(leap));
            let drop = leap.lip_m - leap.foot_m;
            let up = (height - leap.foot_m) / drop;
            let lip = leap.lip_m + 0.8 + noise(self.at, 40.0, 73);
            let to = if k == part || up > 0.5 {
                height.max(lip)
            } else {
                height.min(leap.foot_m + 1.0 + SCREE_SLOPE * away)
            };
            height = mix(height, to, 1.0 - smooth(away / reach - 1.0));
        }
        height
    }

    /// The highest (m over the river) that ground `out` metres from it stands.
    fn wall(&self, part: usize, out: f32) -> f32 {
        let Some(leap) = part.checked_sub(1).map(|k| &self.made.leaps[k]) else {
            return BANK_SLOPE * out;
        };
        let scree = SCREE_SHARE * (leap.lip_m - leap.foot_m) / SCREE_SLOPE;
        let worn = WORN_M * noise(self.at, 28.0, 74) + 0.5 * WORN_M * noise(self.at, 11.0, 75);
        let out = (out + worn * smooth(out / 25.0)).max(0.0);
        SCREE_SLOPE * out.min(scree) + WALL_SLOPE * (out - scree).max(0.0)
    }

    /// The node's height and its water, whose level is over the sea.
    fn shape(&self, land_m: f32, lake_m: f32) -> (f32, NodeWater) {
        let place = self.place();
        let level = place.station.level_m;
        if place.out_m > BESIDE_M && (lake_m - level).abs() < LAKE_M {
            let mut lake = self.water(&place, true);
            lake.level_m = lake_m;
            return (land_m.min(lake_m - 0.6), lake);
        }
        let step = self.made.step_m;
        let stood = self.stood(land_m, place.part);
        let rock = place.above_m.is_some_and(|along| {
            let leap = &self.made.leaps[place.part];
            along < 3.5 * step && self.made.parted(leap, self.at[1])
        });
        let wet = place.out_m < 0.0 && !rock;
        let height = if wet {
            let near_brink = place.above_m.is_some_and(|along| along < 3.5 * step);
            let deep = if near_brink {
                0.4
            } else {
                (0.6 - 0.06 * place.out_m).min(3.0)
            };
            level - deep
        } else if rock {
            level + 1.2
        } else {
            let out = place.out_m.max(0.0);
            stood
                .min(level + 1.0 + self.wall(place.part, out))
                .max(level + 0.6 + SHORE_SLOPE * out.min(SHORE_M))
        };
        let shown = place.under || wet || place.out_m < 1.5 * step;
        (height, self.water(&place, shown))
    }

    fn water(&self, place: &Place, shown: bool) -> NodeWater {
        let [du, dv] = place.station.way;
        let turn = dv.atan2(du) / std::f32::consts::TAU * 64.0;
        let quick = (self.made.leaps.get(place.part))
            .is_some_and(|leap| distance(self.at, leap.at) < QUICKENS_M + self.made.half_m());
        NodeWater {
            level_m: place.station.level_m,
            way: turn.round().rem_euclid(64.0) as u8,
            // No speed marks a node under a brink, which the river above doesn't run on down to.
            speed_mps: match place.under {
                true => 0,
                false if quick || place.station.steep => 5,
                false => 3,
            },
            shown,
        }
    }
}

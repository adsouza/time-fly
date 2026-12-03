//! A site's layout (D7): a street or path skeleton, building footprints along it and field
//! patches round it. A pure function of the site (its seed, tier, kit and building count), in
//! the site's own tangent frame (metres east `x` and south `z` of its centre), so overlapping
//! regions agree on every footprint. It reads no ground (ruling R18): the shell seats each
//! building on the drawn ground.
//!
//! - **Towns, market towns and cities:** a street grid near the cardinal directions (as the
//!   Harappan towns' were), blocks of four house plots, each plot on a street; a spur path
//!   joins each house to its street.
//! - **Villages and hamlets:** rows of plots along lanes, looser and turned further.
//! - **Camps:** shelters in a ring round a hearth, a path from each to the centre.
//!
//! Each plot holds at most one building, smaller than the plot, so footprints never overlap;
//! every street spans the whole grid, so the paths form one network.

use super::sites::seed_unit_at;
use super::{Site, Tier};

/// A building form (Task 12's kit forms).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct FormId(pub u16);
/// A building material (Task 12's kit materials).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct MaterialId(pub u16);

pub const FORM_COURTYARD_HOUSE: FormId = FormId(0);
pub const FORM_HOUSE: FormId = FormId(1);
pub const FORM_SHELTER: FormId = FormId(2);
pub const MATERIAL_BAKED_BRICK: MaterialId = MaterialId(0);
pub const MATERIAL_MUD_BRICK: MaterialId = MaterialId(1);
pub const MATERIAL_REED: MaterialId = MaterialId(2);

/// A rectangle turned `yaw` radians (counter-clockwise seen from above, from `+x` towards
/// `−z`) about its centre.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct OrientedRect {
    pub centre: [f64; 2],
    pub half: [f64; 2],
    pub yaw: f64,
}

impl OrientedRect {
    /// The point `(x, z)` in the rectangle's own axes.
    pub fn to_local(&self, x: f64, z: f64) -> [f64; 2] {
        let (dx, dz) = (x - self.centre[0], z - self.centre[1]);
        let (s, c) = self.yaw.sin_cos();
        [dx * c - dz * s, dx * s + dz * c]
    }

    /// Whether `(x, z)` lies within `margin` of the rectangle.
    pub fn contains(&self, x: f64, z: f64, margin: f64) -> bool {
        let [u, v] = self.to_local(x, z);
        u.abs() <= self.half[0] + margin && v.abs() <= self.half[1] + margin
    }

    /// Its four corners.
    pub fn corners(&self) -> [[f64; 2]; 4] {
        let (s, c) = self.yaw.sin_cos();
        [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|[a, b]| {
            let (u, v) = (a * self.half[0], b * self.half[1]);
            [
                self.centre[0] + u * c + v * s,
                self.centre[1] - u * s + v * c,
            ]
        })
    }
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Building {
    pub footprint: OrientedRect,
    pub height_m: f32,
    pub form: FormId,
    pub material: MaterialId,
}

/// A path: a polyline (site-local metres) with a width.
#[derive(Clone, Debug, PartialEq)]
pub struct Path {
    pub points: Vec<[f64; 2]>,
    pub width_m: f64,
}

/// A field round a farming site.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct FieldPatch {
    pub area: OrientedRect,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
    pub buildings: Vec<Building>,
    pub paths: Vec<Path>,
    pub fields: Vec<FieldPatch>,
}

/// The layout's seed streams.
const STREAM_YAW: u32 = 10;
const STREAM_PLOT: u32 = 11;
const STREAM_FIELDS: u32 = 12;

/// How a tier lays out its plots.
struct Grid {
    /// Plot side (m).
    plot_m: f64,
    /// Streets every this many plots (2: every plot on a street).
    plots_per_block: usize,
    street_m: f64,
    /// Largest turn from the cardinal directions (radians).
    max_yaw: f64,
    /// Building size as a share of the plot: `[lo, hi]`.
    fill: [f64; 2],
    height_m: [f32; 2],
    form: FormId,
    material: MaterialId,
    /// Lanes along one axis only (villages).
    rows_only: bool,
}

fn grid_for(site: &Site) -> Grid {
    match site.tier {
        Tier::Town | Tier::MarketTown => Grid {
            plot_m: 18.0,
            plots_per_block: 2,
            street_m: 6.0,
            max_yaw: 8f64.to_radians(),
            fill: [0.6, 0.85],
            height_m: [4.0, 7.0],
            form: FORM_COURTYARD_HOUSE,
            material: MATERIAL_BAKED_BRICK,
            rows_only: false,
        },
        Tier::Village | Tier::Hamlet | Tier::Camp => Grid {
            plot_m: 22.0,
            plots_per_block: 2,
            street_m: 3.0,
            max_yaw: 25f64.to_radians(),
            fill: [0.4, 0.6],
            height_m: [2.5, 4.0],
            form: FORM_HOUSE,
            material: MATERIAL_MUD_BRICK,
            rows_only: true,
        },
    }
}

/// The layout of `site` (module docs).
pub fn layout(site: &Site) -> Layout {
    if site.tier == Tier::Camp {
        return camp(site);
    }
    let g = grid_for(site);
    let unit = |stream: u32, k: u64| seed_unit_at(site.seed, stream, k);
    let yaw = (2.0 * unit(STREAM_YAW, 0) - 1.0) * g.max_yaw;
    let (s, c) = yaw.sin_cos();
    let rot = |u: f64, v: f64| [u * c + v * s, -u * s + v * c];
    let n = site.buildings.max(1) as usize;
    // A square of blocks holding at least n plots (plots sorted by distance from the centre).
    let pitch = g.plot_m * g.plots_per_block as f64 + g.street_m;
    let blocks = ((n as f64 / (g.plots_per_block * g.plots_per_block) as f64)
        .sqrt()
        .ceil() as i64
        + 1)
        | 1;
    let half_span = blocks as f64 * pitch / 2.0;
    let mut plots: Vec<(f64, i64, i64, usize, usize, [f64; 2])> = Vec::new();
    let half_blocks = blocks / 2;
    for bj in -half_blocks..=half_blocks {
        for bi in -half_blocks..=half_blocks {
            for pj in 0..g.plots_per_block {
                for pi in 0..g.plots_per_block {
                    // Plot centre in grid axes: the block's street on its low sides.
                    let u =
                        bi as f64 * pitch - pitch / 2.0 + g.street_m + (pi as f64 + 0.5) * g.plot_m;
                    let v =
                        bj as f64 * pitch - pitch / 2.0 + g.street_m + (pj as f64 + 0.5) * g.plot_m;
                    plots.push((u.hypot(v), bj, bi, pj, pi, [u, v]));
                }
            }
        }
    }
    plots.sort_by(|a, b| {
        a.0.total_cmp(&b.0)
            .then((a.1, a.2, a.3, a.4).cmp(&(b.1, b.2, b.3, b.4)))
    });
    let mut out = Layout::default();
    // Streets: every block line across the whole square (lanes along one axis for villages).
    let lines = |along_u: bool| {
        (-half_blocks..=half_blocks + 1).map(move |k| {
            let w = k as f64 * pitch - pitch / 2.0 + g.street_m / 2.0;
            if along_u {
                [[-half_span - pitch / 2.0, w], [half_span + pitch / 2.0, w]]
            } else {
                [[w, -half_span - pitch / 2.0], [w, half_span + pitch / 2.0]]
            }
        })
    };
    for [a, b] in lines(true) {
        out.paths.push(Path {
            points: vec![rot(a[0], a[1]), rot(b[0], b[1])],
            width_m: g.street_m,
        });
    }
    // A cross street joins the lanes even in a village.
    if g.rows_only {
        out.paths.push(Path {
            points: vec![
                rot(0.0, -half_span - pitch / 2.0),
                rot(0.0, half_span + pitch / 2.0),
            ],
            width_m: g.street_m,
        });
    } else {
        for [a, b] in lines(false) {
            out.paths.push(Path {
                points: vec![rot(a[0], a[1]), rot(b[0], b[1])],
                width_m: g.street_m,
            });
        }
    }
    let identical = site.city;
    for (k, &(_, _, _, pj, _, [u, v])) in plots.iter().take(n).enumerate() {
        let k = k as u64;
        let pick = |i: u64| {
            if identical {
                0.5
            } else {
                unit(STREAM_PLOT, 4 * k + i)
            }
        };
        let side = g.plot_m * (g.fill[0] + (g.fill[1] - g.fill[0]) * pick(0));
        let depth = g.plot_m * (g.fill[0] + (g.fill[1] - g.fill[0]) * pick(1));
        // Set back against the plot's street side (its low v edge for row pj = 0, high for 1).
        let street_side = if pj == 0 { -1.0 } else { 1.0 };
        let cv = v + street_side * (g.plot_m - depth) / 2.0 * 0.8;
        let centre = rot(u, cv);
        let height = g.height_m[0] + (g.height_m[1] - g.height_m[0]) * pick(2) as f32;
        out.buildings.push(Building {
            footprint: OrientedRect {
                centre,
                half: [side / 2.0, depth / 2.0],
                yaw,
            },
            height_m: height,
            form: g.form,
            material: g.material,
        });
        // A spur from the door to the street line on that side.
        let street_v = v + street_side * g.plot_m / 2.0 + street_side * g.street_m / 2.0;
        let door_v = cv + street_side * depth / 2.0;
        out.paths.push(Path {
            points: vec![rot(u, door_v), rot(u, street_v)],
            width_m: 1.5,
        });
    }
    if site.farming {
        out.fields = fields(site, half_span + pitch);
    }
    out
}

/// A camp: shelters in a ring round a hearth, each joined to the centre.
fn camp(site: &Site) -> Layout {
    let n = site.buildings.max(1) as usize;
    let radius = 6.0 + 2.5 * n as f64;
    let mut out = Layout::default();
    let turn = std::f64::consts::TAU * seed_unit_at(site.seed, STREAM_YAW, 0);
    for k in 0..n {
        let a = turn + std::f64::consts::TAU * k as f64 / n as f64;
        let centre = [radius * a.cos(), radius * a.sin()];
        let size = 2.0 + 1.5 * seed_unit_at(site.seed, STREAM_PLOT, k as u64);
        out.buildings.push(Building {
            footprint: OrientedRect {
                centre,
                half: [size / 2.0, size / 2.0],
                yaw: a,
            },
            height_m: 1.8 + 0.8 * seed_unit_at(site.seed, STREAM_PLOT, 100 + k as u64) as f32,
            form: FORM_SHELTER,
            material: MATERIAL_REED,
        });
        out.paths.push(Path {
            points: vec![
                [0.0, 0.0],
                [
                    centre[0] * (1.0 - size / 2.0 / radius),
                    centre[1] * (1.0 - size / 2.0 / radius),
                ],
            ],
            width_m: 1.0,
        });
    }
    if site.farming {
        out.fields = fields(site, radius + 20.0);
    }
    out
}

/// Field patches in a ring outside `inner_m`.
fn fields(site: &Site, inner_m: f64) -> Vec<FieldPatch> {
    let count = match site.tier {
        Tier::Camp => 2,
        Tier::Hamlet => 4,
        Tier::Village => 8,
        Tier::MarketTown | Tier::Town => 12,
    };
    (0..count)
        .map(|k| {
            let u = |i: u64| seed_unit_at(site.seed, STREAM_FIELDS, 4 * k + i);
            let a = std::f64::consts::TAU * (k as f64 + 0.3 * u(0)) / count as f64;
            let half = [40.0 + 35.0 * u(1), 30.0 + 30.0 * u(2)];
            let r = inner_m + 20.0 + half[0].max(half[1]) * std::f64::consts::SQRT_2;
            FieldPatch {
                area: OrientedRect {
                    centre: [r * a.cos(), r * a.sin()],
                    half,
                    yaw: -a,
                },
            }
        })
        .collect()
}

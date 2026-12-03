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
//! - **The ground:** a site whose [`Setting`](super::Setting) has an axis turns its grid to it
//!   (give or take [`AXIS_JITTER`]) and stretches it that way. Plots are taken by that stretched
//!   distance scaled by two slow waves round the centre, so outlines are ragged, not round, and
//!   each street runs only as far as its plots and the spine across it.
//! - **Camps:** shelters in a ring round a hearth, a path from each to the centre.
//!
//! Each plot holds at most one building, smaller than the plot, so footprints never overlap;
//! every street reaches a spine that crosses all the others, so the paths form one network.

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
const STREAM_OUTLINE: u32 = 13;

/// The most a lined-up site turns off its setting's axis (radians).
const AXIS_JITTER: f64 = 0.1;
/// The depth of each wave in a site's outline (a share of its radius).
const LOBE_DEPTH: f64 = 0.12;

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
    let turn = 2.0 * unit(STREAM_YAW, 0) - 1.0;
    let yaw = match site.setting.axis_yaw {
        Some(axis) => axis + turn * AXIS_JITTER,
        None => turn * g.max_yaw,
    };
    let stretch = site.setting.stretch.max(1.0);
    let (s, c) = yaw.sin_cos();
    let rot = |u: f64, v: f64| [u * c + v * s, -u * s + v * c];
    let n = site.buildings.max(1) as usize;
    let per_block = (g.plots_per_block * g.plots_per_block) as f64;
    // A rectangle of blocks, `stretch` times longer along u than v, with room to spare for the
    // ragged outline below.
    let need = n as f64 / per_block;
    let span = |share: f64| ((need * share).sqrt().ceil() as i64 + 2) | 1;
    let (half_u, half_v) = (span(stretch) / 2, span(1.0 / stretch) / 2);
    let pitch = g.plot_m * g.plots_per_block as f64 + g.street_m;
    // The block lines (streets) at index k lie at k * pitch - pitch / 2 + street / 2.
    let line = |k: i64| k as f64 * pitch - pitch / 2.0 + g.street_m / 2.0;
    // The outline: plots are taken by an elliptical distance (stretched along u) scaled by a
    // few slow waves round the centre, so no two sites share a round or square edge.
    let lobes: [(f64, f64, f64); 2] = [2.0, 3.0].map(|m| {
        let k = m as u64;
        (
            m,
            LOBE_DEPTH * unit(STREAM_OUTLINE, 2 * k),
            std::f64::consts::TAU * unit(STREAM_OUTLINE, 2 * k + 1),
        )
    });
    let sq = stretch.sqrt();
    let key = |u: f64, v: f64| {
        let (eu, ev) = (u / sq, v * sq);
        let a = ev.atan2(eu);
        let wave: f64 = lobes
            .iter()
            .map(|&(m, depth, phase)| depth * (m * a - phase).cos())
            .sum();
        eu.hypot(ev) * (1.0 + wave)
    };
    let mut plots: Vec<(f64, i64, i64, usize, usize, [f64; 2])> = Vec::new();
    for bj in -half_v..=half_v {
        for bi in -half_u..=half_u {
            for pj in 0..g.plots_per_block {
                for pi in 0..g.plots_per_block {
                    // Plot centre in grid axes: the block's street on its low sides.
                    let u =
                        bi as f64 * pitch - pitch / 2.0 + g.street_m + (pi as f64 + 0.5) * g.plot_m;
                    let v =
                        bj as f64 * pitch - pitch / 2.0 + g.street_m + (pj as f64 + 0.5) * g.plot_m;
                    plots.push((key(u, v), bj, bi, pj, pi, [u, v]));
                }
            }
        }
    }
    plots.sort_by(|a, b| {
        a.0.total_cmp(&b.0)
            .then((a.1, a.2, a.3, a.4).cmp(&(b.1, b.2, b.3, b.4)))
    });
    plots.truncate(n);
    let mut out = Layout::default();
    // Streets run only as far as the plots along them, and each reaches the spine across it,
    // so the paths form one network. A plot fronts the lane (along u) at line bj + pj, and a
    // town's plot the street (along v) at line bi + pi.
    let reach = |lo: f64, hi: f64, spine: f64| [lo.min(spine), hi.max(spine)];
    let half_plot = g.plot_m / 2.0;
    let mut lanes: std::collections::BTreeMap<i64, [f64; 2]> = Default::default();
    let mut cross: std::collections::BTreeMap<i64, [f64; 2]> = Default::default();
    for &(_, bj, bi, pj, pi, [u, v]) in &plots {
        let e = lanes.entry(bj + pj as i64).or_insert([f64::MAX, f64::MIN]);
        *e = [e[0].min(u - half_plot), e[1].max(u + half_plot)];
        let e = cross.entry(bi + pi as i64).or_insert([f64::MAX, f64::MIN]);
        *e = [e[0].min(v - half_plot), e[1].max(v + half_plot)];
    }
    // The spines: the cross street at u = 0 in a village, the street lines nearest the centre
    // in a town.
    let (spine_u, spine_v) = if g.rows_only {
        (0.0, line(0))
    } else {
        (line(0), line(0))
    };
    let lane_vs: Vec<f64> = lanes.keys().map(|&k| line(k)).collect();
    let lane_span = [
        lane_vs.iter().copied().fold(spine_v, f64::min),
        lane_vs.iter().copied().fold(spine_v, f64::max),
    ];
    let cross_us: Vec<f64> = cross.keys().map(|&k| line(k)).collect();
    let cross_span = [
        cross_us.iter().copied().fold(spine_u, f64::min),
        cross_us.iter().copied().fold(spine_u, f64::max),
    ];
    let mut street = |a: [f64; 2], b: [f64; 2]| {
        out.paths.push(Path {
            points: vec![rot(a[0], a[1]), rot(b[0], b[1])],
            width_m: g.street_m,
        })
    };
    for (&k, &[lo, hi]) in &lanes {
        let [lo, hi] = if line(k) == spine_v && !g.rows_only {
            reach(lo.min(cross_span[0]), hi.max(cross_span[1]), spine_u)
        } else {
            reach(lo, hi, spine_u)
        };
        street([lo, line(k)], [hi, line(k)]);
    }
    if g.rows_only {
        // A cross street joins the lanes even in a village.
        street([0.0, lane_span[0]], [0.0, lane_span[1]]);
    } else {
        for (&k, &[lo, hi]) in &cross {
            let [lo, hi] = if line(k) == spine_u {
                reach(lo.min(lane_span[0]), hi.max(lane_span[1]), spine_v)
            } else {
                reach(lo, hi, spine_v)
            };
            street([line(k), lo], [line(k), hi]);
        }
        if !cross.contains_key(&0) {
            street([spine_u, lane_span[0]], [spine_u, lane_span[1]]);
        }
        if !lanes.contains_key(&0) {
            street([cross_span[0], spine_v], [cross_span[1], spine_v]);
        }
    }
    let identical = site.city;
    let mut extent: f64 = 0.0;
    for (k, &(_, _, _, pj, _, [u, v])) in plots.iter().enumerate() {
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
        extent = extent.max(u.abs().max(v.abs()) + half_plot);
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
        out.fields = fields(site, extent + pitch);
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

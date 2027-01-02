//! Cluster cultivation on the accessible side of a farming settlement. Work in
//! site metres, after water fitting, so the lane starts at a surviving house.
use super::{architecture::Design, layout::*, *};
use crate::deep_time::{YearCe, YearsBp};
use crate::{
    ranges::{self, Area},
    spatial::blended_byte,
    terrain::{
        blended_height_m, blended_surface_m, blended_water, river_bank::on_bank, river_taps_near,
    },
};

use std::sync::LazyLock;

pub const YARD_M: f64 = 34.;

/// Whether region-local `(x, z)` is under water or on a river's bare bank, where nothing is
/// built, tilled or driven over.
fn waterside(grid: &RegionGrid, x: f64, z: f64) -> bool {
    blended_surface_m(grid, x, z) > blended_height_m(grid, x, z) + 0.05
        || (river_taps_near(grid, x, z) && on_bank(&blended_water(grid, x, z), 1.0))
}

/// Animals a farm keeps in its stockyard.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
pub enum Livestock {
    /// Humpless (taurine) cattle.
    Cattle,
    Sheep,
    Llama,
    /// Humped cattle of South Asia, and crossed into Africa's herds.
    Zebu,
    Goat,
    Pig,
    Chicken,
    /// Water buffalo.
    Buffalo,
    Horse,
}

impl Livestock {
    /// Every kind, in declaration order (the shell's meshes index by it).
    pub const ALL: [Livestock; 9] = [
        Livestock::Cattle,
        Livestock::Sheep,
        Livestock::Llama,
        Livestock::Zebu,
        Livestock::Goat,
        Livestock::Pig,
        Livestock::Chicken,
        Livestock::Buffalo,
        Livestock::Horse,
    ];
}

/// The stockyard table in `data/ecology/livestock.json`.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Herding {
    #[serde(rename = "about")]
    _about: String,
    regions: Vec<HerdRegion>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct HerdRegion {
    /// Names the region in table errors.
    region: String,
    areas: Vec<Area>,
    herds: Vec<Herd>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Herd {
    animals: Vec<Livestock>,
    #[serde(default)]
    since: Option<f64>,
    #[serde(default)]
    until: Option<f64>,
    #[serde(default)]
    since_ce: Option<YearCe>,
    #[serde(default)]
    until_ce: Option<YearCe>,
    /// Kept only once settlers farm the place (`landuse::frontier::settled`).
    #[serde(default)]
    settlers: bool,
    /// Limits the herd to part of its region.
    #[serde(default)]
    areas: Vec<Area>,
    #[serde(default, rename = "note")]
    _note: Option<String>,
}

impl Herd {
    fn kept(&self, age: YearsBp, lat: f64, lon: f64) -> bool {
        let dates = Area {
            lat: [-90., 90.],
            lon: [-180., 180.],
            since: self.since,
            until: self.until,
            since_ce: self.since_ce,
            until_ce: self.until_ce,
            ..Area::default()
        };
        dates.dated(age) && (self.areas.is_empty() || ranges::any(&self.areas, age, lat, lon))
    }
}

static HERDING: LazyLock<Herding> = LazyLock::new(|| {
    let table: Herding =
        serde_json::from_str(include_str!("../../../../data/ecology/livestock.json"))
            .unwrap_or_else(|e| panic!("data/ecology/livestock.json: {e}"));
    for r in &table.regions {
        let herds = r.herds.iter().flat_map(|h| &h.areas);
        if let Some(e) = r.areas.iter().chain(herds).find_map(|a| a.check().err()) {
            panic!("data/ecology/livestock.json, {}: {e}", r.region);
        }
    }
    table
});

/// The livestock farms kept at a present-day `lat`, `lon` (degrees) and
/// `age`; empty where none were herded yet. The
/// regions and dates are in `data/ecology/livestock.json`.
pub fn herded(lat: f64, lon: f64, age: YearsBp) -> &'static [Livestock] {
    let settled = || crate::landuse::frontier::settled(lat, lon, age.date());
    let Some(region) = HERDING
        .regions
        .iter()
        .find(|r| r.areas.iter().any(|a| a.covers(lat, lon)))
    else {
        return &[];
    };
    region
        .herds
        .iter()
        .find(|h| h.kept(age, lat, lon) && (!h.settlers || settled()))
        .map_or(&[], |h| h.animals.as_slice())
}

/// Weighted mix of [`Livestock`] kinds kept at a farm (`[u16]` weights indexed by `Livestock`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HerdMix {
    weights: [u16; 9],
}

impl HerdMix {
    /// Total weight across all livestock kinds.
    pub fn total(&self) -> u32 {
        self.weights.iter().map(|&w| u32::from(w)).sum()
    }

    /// Whether no livestock are kept.
    pub fn is_empty(&self) -> bool {
        self.total() == 0
    }

    /// Fraction in `[0.0, 1.0]` for `kind`.
    pub fn share(&self, kind: Livestock) -> f32 {
        let total = self.total();
        if total == 0 {
            0.0
        } else {
            f32::from(self.weights[kind as usize]) / total as f32
        }
    }

    /// Whether `kind` has positive weight.
    pub fn contains(&self, kind: Livestock) -> bool {
        self.weights[kind as usize] > 0
    }

    /// Deterministic weighted pick from `seed`.
    pub fn pick(&self, seed: u32) -> Option<Livestock> {
        let total = self.total();
        if total == 0 {
            return None;
        }
        let mut r = seed % total;
        for kind in Livestock::ALL {
            let w = u32::from(self.weights[kind as usize]);
            if r < w {
                return Some(kind);
            }
            r -= w;
        }
        None
    }
}

/// Minimum share threshold for [`keeps_livestock`] so trace (< 3%) herds do not trigger grazing
/// features like sheep on solar farms.
const KEEPS_MIN_SHARE: f32 = 0.03;

/// Gridded modern livestock mix layered over [`herded`], preserving polar exclusions,
/// `frontier::settled`, regional `Zebu` vs taurine `Cattle` taxonomy, and Andean `Llama` shares.
/// Falls back to `livestock.json` weights before 1961 CE or in unmapped cells.
pub fn herd_mix(lat: f64, lon: f64, age: YearsBp) -> HerdMix {
    use super::livestock_grid::{
        self, CH_BUFFALO, CH_CATTLE, CH_CHICKEN, CH_GOAT, CH_HORSE, CH_PIG, CH_SHEEP,
    };
    let base = herded(lat, lon, age);
    if base.is_empty() {
        return HerdMix::default();
    }
    if let Some(grid) = livestock_grid::shares(lat, lon, age) {
        let mut weights = [0u16; 9];
        // Scale by 2 so a 50/50 Cattle/Zebu split is exact integer math.
        let bovines = u16::from(grid[CH_CATTLE]) * 2;
        let has_cattle = base.contains(&Livestock::Cattle);
        let has_zebu = base.contains(&Livestock::Zebu);
        if has_zebu && !has_cattle {
            weights[Livestock::Zebu as usize] = bovines;
        } else if has_zebu && has_cattle {
            weights[Livestock::Cattle as usize] = bovines / 2;
            weights[Livestock::Zebu as usize] = bovines / 2;
        } else {
            weights[Livestock::Cattle as usize] = bovines;
        }
        weights[Livestock::Buffalo as usize] = u16::from(grid[CH_BUFFALO]) * 2;
        weights[Livestock::Horse as usize] = u16::from(grid[CH_HORSE]) * 2;
        weights[Livestock::Sheep as usize] = u16::from(grid[CH_SHEEP]) * 2;
        weights[Livestock::Goat as usize] = u16::from(grid[CH_GOAT]) * 2;
        weights[Livestock::Pig as usize] = u16::from(grid[CH_PIG]) * 2;
        weights[Livestock::Chicken as usize] = u16::from(grid[CH_CHICKEN]) * 2;

        if base.contains(&Livestock::Llama) {
            let llama_count = base.iter().filter(|&&k| k == Livestock::Llama).count() as u32;
            let other_count = (base.len() as u32).saturating_sub(llama_count).max(1);
            let non_llama_sum: u32 = weights.iter().map(|&w| u32::from(w)).sum();
            let llama_w = (non_llama_sum * llama_count) / other_count;
            weights[Livestock::Llama as usize] = llama_w.min(u32::from(u16::MAX)) as u16;
        }
        return HerdMix { weights };
    }
    let mut weights = [0u16; 9];
    for &kind in base {
        weights[kind as usize] = weights[kind as usize].saturating_add(1);
    }
    HerdMix { weights }
}

/// Deterministic weighted pick from [`herd_mix`].
pub fn choose_livestock(lat: f64, lon: f64, age: YearsBp, seed: u32) -> Option<Livestock> {
    herd_mix(lat, lon, age).pick(seed)
}

/// Whether `kind` makes up at least 3% of the local livestock mix at `(lat, lon)` and `age`.
pub fn keeps_livestock(lat: f64, lon: f64, age: YearsBp, kind: Livestock) -> bool {
    herd_mix(lat, lon, age).share(kind) >= KEEPS_MIN_SHARE
}

pub fn fit_farm(inputs: &SiteInputs, site: &Site, layout: &mut Layout) {
    let candidates = std::mem::take(&mut layout.fields);
    if !site.farming || site.city || site.tier == Tier::Camp || candidates.is_empty() {
        return;
    }
    let year = inputs.age().date();
    let modern = farms_modern(inputs, site, year);
    let (length, width, strip, lane) = farm_size(site.style, modern, year);
    let grid = inputs.grid;
    let basis = grid.spec.frame().basis();
    let Some(carry) = SiteCarry::new(&basis, site) else {
        return;
    };
    let scale = if site.tier == Tier::Hamlet { 0.7 } else { 1. };
    let length = length * (0.85 + 0.3 * sites::seed_unit_at(site.seed, 71, 0));
    let width = width * (0.85 + 0.3 * sites::seed_unit_at(site.seed, 71, 1));
    // Rank the dry sectors left by WaterFit. Start at the outermost wall on
    // that side, keeping the yard, then the fields, beyond the village bounds.
    let Some((x, z)) = carry.point(&basis, [0.; 2]) else {
        return;
    };
    let ground = FarmGround {
        carry: &carry,
        basis: &basis,
        grid,
        site,
        length: length * scale,
        width: width * scale,
        village_height: blended_height_m(grid, x, z),
    };
    let mut options = Vec::with_capacity(4);
    let mut tried = [false; 4];
    for patch in candidates {
        let [x, z] = patch.area.centre;
        let side = if x.abs() > z.abs() {
            if x > 0. { 0 } else { 2 }
        } else if z > 0. {
            1
        } else {
            3
        };
        if !std::mem::replace(&mut tried[side], true) {
            options.extend(ground.side(layout, side));
        }
    }
    // The best side first; if its farmyard would stand in water, the next.
    options.sort_by(|a, b| a.0.total_cmp(&b.0));
    let geo = crate::geo::render_to_geo(site.centre);
    let (lat, lon) = crate::geo::geo_to_latlon(geo);
    let pen = (inputs.landuse)(geo).pasture.unwrap_or_default() > 0.02
        && !herd_mix(lat, lon, inputs.age()).is_empty();
    for (_, edge, yaw) in options {
        if let Some(buildings) = farmyard(&carry, &basis, grid, site, modern, pen, edge, yaw) {
            ground.lay(layout, buildings, (edge, yaw), (strip, lane));
            return;
        }
    }
}

/// Whether the site's farms are mechanised. The modern architecture rule applies only to
/// towns; nearby villages share that regional transition to mechanised farming.
fn farms_modern(inputs: &SiteInputs, site: &Site, year: YearCe) -> bool {
    let modern = |style| matches!(style, Style::Modern | Style::Metro);
    year >= YearCe(1900.0)
        && (modern(site.style)
            || modern(style_at(
                crate::geo::render_to_geo(site.centre),
                inputs.age(),
                Tier::Town,
            )))
}

/// A farm's field length and width, its strips' width and its lane's (m), by the site's style.
fn farm_size(style: Style, modern: bool, year: YearCe) -> (f64, f64, f64, f64) {
    match style {
        _ if modern => (380., 270., 135., 5.),
        Style::Medieval => (310., 195., 13., 3.),
        Style::Wards | Style::Tell | Style::Packed => (175., 160., 20., 2.),
        Style::Ring | Style::Homesteads | Style::Spheres | Style::Terraces => (90., 76., 19., 1.4),
        Style::Castrum | Style::Hippodamian | Style::Colonial | Style::Frontier => {
            (240., 200., 50., 3.5)
        }
        _ if year < YearCe(-1000.0) => (120., 96., 24., 1.5),
        _ => (200., 160., 40., 2.5),
    }
}

/// The ground round a site that a farm's yard and field are tried on.
struct FarmGround<'a> {
    carry: &'a SiteCarry,
    basis: &'a crate::region::frame::FrameBasis,
    grid: &'a crate::region::grid::RegionGrid,
    site: &'a Site,
    length: f64,
    width: f64,
    village_height: f32,
}

impl FarmGround<'_> {
    /// The farm out from the village's `side` (0 east, then clockwise): its score (lowest
    /// best), the outermost wall's corner it starts at and its yaw. `None` where the ground
    /// there does not suit one.
    fn side(&self, layout: &Layout, side: usize) -> Option<(f32, [f64; 2], f64)> {
        let yaw = -(side as f64) * std::f64::consts::FRAC_PI_2;
        let (s, c) = yaw.sin_cos();
        let along = |[x, z]: [f64; 2]| x * c - z * s;
        let edge = layout
            .buildings
            .iter()
            .flat_map(|b| b.footprint.corners())
            .max_by(|a, b| along(*a).total_cmp(&along(*b)))?;
        let (heights, water) = self.survey(edge, yaw)?;
        let relief = heights[1] - heights[0];
        if relief > self.length as f32 * 0.10 || !self.route_is_dry(edge, yaw) {
            return None;
        }
        let alignment = self
            .site
            .setting
            .axis_yaw
            .map_or(0., |a| (a - yaw).cos().abs());
        // Prefer the low, level valley floor. On flat plains use a seeded
        // tie-break so every village does not grow eastwards.
        let rise = ((heights[0] + heights[1]) * 0.5 - self.village_height).clamp(-10., 10.);
        let tie = sites::seed_unit_at(self.site.seed, 72, side as u64) as f32;
        let score = relief + 0.3 * rise + tie - if water { 6. } else { 0. } - alignment as f32 * 2.;
        Some((score, edge, yaw))
    }

    /// The point `u` out and `v` across from `edge` along `yaw`, in the site's frame.
    fn at(edge: [f64; 2], yaw: f64, u: f64, v: f64) -> [f64; 2] {
        let (s, c) = yaw.sin_cos();
        [edge[0] + c * u + s * v, edge[1] - s * u + c * v]
    }

    /// The lowest and highest ground under the yard and field, and whether water lies beside
    /// the field; `None` where any probe falls off the region, on volcanic ground, under
    /// water or on ice.
    fn survey(&self, edge: [f64; 2], yaw: f64) -> Option<([f32; 2], bool)> {
        let grid = self.grid;
        let (s, c) = yaw.sin_cos();
        let mut heights = [f32::MAX, f32::MIN];
        let mut water = false;
        for u in [
            0.,
            15.,
            YARD_M,
            YARD_M + self.length * 0.5,
            YARD_M + self.length,
        ] {
            for v in [-1., 0., 1.] {
                let across = v * if u < YARD_M { 22. } else { self.width / 2. };
                let (x, z) = self
                    .carry
                    .point(self.basis, Self::at(edge, yaw, u, across))?;
                let h = blended_height_m(grid, x, z);
                if grid.volcanic_at(x, z).excluded()
                    || h < 1.5
                    || waterside(grid, x, z)
                    || blended_byte(grid, x, z, |f, i| f.surface()[i][2]) > 0.1
                {
                    return None;
                }
                heights = [heights[0].min(h), heights[1].max(h)];
                if u > YARD_M && v != 0. {
                    let (x, z) = (x + s * v * 90., z + c * v * 90.);
                    water |= blended_surface_m(grid, x, z) > 0.01 && waterside(grid, x, z);
                }
            }
        }
        Some((heights, water))
    }

    /// Checks the full route at the same spacing as the village paths.
    fn route_is_dry(&self, edge: [f64; 2], yaw: f64) -> bool {
        let run = YARD_M + self.length;
        let steps = (run / PATH_PROBE_M).ceil() as usize;
        (1..steps).all(|k| {
            let at = Self::at(edge, yaw, run * k as f64 / steps as f64, 0.);
            self.carry
                .point(self.basis, at)
                .is_some_and(|(x, z)| !waterside(self.grid, x, z))
        })
    }

    /// Lays the farm out from `edge` along `yaw`: its yard's `buildings`, its lane, its field
    /// and the village's tracks.
    fn lay(
        &self,
        layout: &mut Layout,
        buildings: Vec<Building>,
        (edge, yaw): ([f64; 2], f64),
        (strip, lane): (f64, f64),
    ) {
        let length = self.length;
        layout.buildings.extend(buildings);
        layout.paths.push(Path {
            points: vec![edge, Self::at(edge, yaw, YARD_M + length, 0.)],
            width_m: lane,
        });
        let farm = OrientedRect {
            centre: Self::at(edge, yaw, YARD_M + length / 2., 0.),
            half: [length / 2., self.width / 2.],
            yaw,
        };
        layout.fields.push(FieldPatch {
            area: farm,
            lane_m: lane,
            strip_m: strip,
        });
        tracks(self.carry, self.basis, self.grid, self.site, layout, &farm);
    }
}

pub use super::params::TRACK_LENGTH_M;

/// A field track's width (m): a cart or a herd's way, wider than a farm's own
/// footpath lane so it still reads from a few hundred metres up (the paint
/// fades a lane once a pixel spans about 2 m). Its rect is twice as wide: the
/// track's grass verges, where the painted fields stop (`terrain.wesl`) and the
/// crops and trees keep off ([`super::SettlementField::cultivated`]).
pub const TRACK_WIDTH_M: f64 = 4.;

/// The track probe spacing (m).
const TRACK_PROBE_M: f64 = 20.;

/// A track ends where the ground climbs more than this share of a probe step.
const TRACK_MAX_GRADE: f32 = 0.15;

/// A track shorter than this (m) is left out.
const TRACK_MIN_M: f64 = 150.;

/// How far a track turns at a time (rad), up to [`TRACK_TURNS`] times, away
/// from the farm's own field until it clears it.
const TRACK_TURN_RAD: f64 = 0.12;
const TRACK_TURNS: usize = 8;

/// Two to four field tracks out from the village (hamlets two), spread round
/// it away from the farm's own lane along `farm`'s axis: lane-only
/// [`FieldPatch`]es (`strip_m` 0) that start at the outermost wall on their
/// side. A track that would cross the farm's field, verges and all, turns
/// away from it until it clears it, or is left out. Each stops at water, the
/// sea, volcanic ground, a steep rise, the region's edge, or at the site's
/// [`Site::room_m`] from its centre (halfway to its nearest neighbour, so
/// neighbours' tracks never cross); a site with no room lays none.
#[allow(clippy::too_many_arguments)]
fn tracks(
    carry: &SiteCarry,
    basis: &crate::region::frame::FrameBasis,
    grid: &crate::region::grid::RegionGrid,
    site: &Site,
    layout: &mut Layout,
    farm: &OrientedRect,
) {
    // Room to its nearest neighbour's half of the way (Site::room_m); none, no tracks.
    let Some(room) = site.room_m else {
        return;
    };
    let width = TRACK_WIDTH_M;
    let farm_yaw = farm.yaw;
    let n = if site.tier == Tier::Hamlet {
        2
    } else {
        2 + (sites::seed_unit_at(site.seed, 73, 0) * 3.).floor().min(2.) as usize
    };
    let scale = if site.tier == Tier::Hamlet { 0.7 } else { 1. };
    let spread = std::f64::consts::TAU / n as f64;
    for k in 0..n {
        let jitter = (sites::seed_unit_at(site.seed, 74, k as u64) - 0.5) * 0.6 * spread;
        let aim = spread * (k as f64 + 0.5) + jitter;
        // Turning away from the farm's axis: the way the aim already leans from it.
        let away = if aim.sin() >= 0. { 1. } else { -1. };
        let [lo, hi] = TRACK_LENGTH_M;
        let want = scale * (lo + (hi - lo) * sites::seed_unit_at(site.seed, 75, k as u64));
        // The wall it starts at, along `yaw`, and whether it then clears the field.
        let start = |yaw: f64| {
            let (s, c) = yaw.sin_cos();
            let along = |[x, z]: [f64; 2]| x * c - z * s;
            let edge = layout
                .buildings
                .iter()
                .flat_map(|b| b.footprint.corners())
                .max_by(|a, b| along(*a).total_cmp(&along(*b)))?;
            let steps = (want / (TRACK_PROBE_M * 0.5)).ceil() as usize;
            let clear = (0..=steps).all(|i| {
                let u = want * i as f64 / steps as f64;
                !farm.contains(edge[0] + c * u, edge[1] - s * u, width + 2.)
            });
            clear.then_some((yaw, edge))
        };
        let Some((yaw, edge)) = (0..=TRACK_TURNS)
            .find_map(|t| start(farm_yaw + aim + away * TRACK_TURN_RAD * t as f64))
        else {
            continue;
        };
        let (s, c) = yaw.sin_cos();
        let at = |u: f64| [edge[0] + c * u, edge[1] - s * u];
        let mut length = 0.;
        let mut last = None;
        let mut u = 0.;
        while u < want {
            let next = (u + TRACK_PROBE_M).min(want);
            let [ex, ez] = at(next);
            if ex.hypot(ez) > room {
                break;
            }
            let Some((x, z)) = carry.point(basis, at(next)) else {
                break;
            };
            let h = blended_height_m(grid, x, z);
            if grid.volcanic_at(x, z).excluded()
                || h < 1.5
                || waterside(grid, x, z)
                || last.is_some_and(|l: f32| (h - l).abs() > TRACK_MAX_GRADE * (next - u) as f32)
            {
                break;
            }
            last = Some(h);
            length = next;
            u = next;
        }
        if length < TRACK_MIN_M {
            continue;
        }
        // The lane paints from YARD_M behind the rect: start the rect there so
        // the track meets the wall.
        let span = length - YARD_M;
        layout.fields.push(FieldPatch {
            area: OrientedRect {
                centre: at(YARD_M + span / 2.),
                half: [span / 2., width],
                yaw,
            },
            lane_m: width,
            strip_m: 0.,
        });
    }
}

/// The farm buildings beside `edge`, facing `yaw`, or `None` if any of them
/// would stand in water.
#[allow(clippy::too_many_arguments)]
fn farmyard(
    carry: &SiteCarry,
    basis: &crate::region::frame::FrameBasis,
    grid: &crate::region::grid::RegionGrid,
    site: &Site,
    modern: bool,
    pen: bool,
    edge: [f64; 2],
    yaw: f64,
) -> Option<Vec<Building>> {
    let (s, c) = yaw.sin_cos();
    let at = |u: f64, v: f64| [edge[0] + c * u + s * v, edge[1] - s * u + c * v];
    let mut buildings = Vec::with_capacity(3);
    let mut add = |design: Design, u, v, half, height_m| {
        buildings.push(Building {
            footprint: OrientedRect {
                centre: at(u, v),
                half,
                yaw,
            },
            height_m,
            form: design.form(),
            material: MATERIAL_REED,
        })
    };
    if modern
        || matches!(
            site.style,
            Style::Medieval
                | Style::Colonial
                | Style::Frontier
                | Style::Longhouses
                | Style::Stockade
        )
    {
        add(Design::Barn, 12., -10., [8., 5.], 8.);
    } else {
        add(Design::Granary, 12., -9., [3., 3.], 4.5);
    }
    if modern {
        add(Design::Silo, 23., -10., [2.5; 2], 15.);
    } else if !matches!(
        site.style,
        Style::Ring | Style::Homesteads | Style::Spheres | Style::Terraces
    ) {
        add(Design::Hayrick, 23., -9., [2.5; 2], 4.);
    }
    if pen {
        add(Design::Stockyard, 14., 12., [9., 7.], 1.6);
    }
    for b in &buildings {
        for p in b
            .footprint
            .corners()
            .into_iter()
            .chain([b.footprint.centre])
        {
            let (x, z) = carry.point(basis, p)?;
            if waterside(grid, x, z) {
                return None;
            }
        }
    }
    Some(buildings)
}

#[cfg(test)]
mod tests {
    use super::{Livestock::*, YearsBp, herded};
    #[test]
    fn livestock_table_is_well_formed() {
        let last = super::HERDING.regions.last().unwrap();
        assert!(last.areas[0].covers(-89., -179.) && last.areas[0].covers(89., 179.));
    }

    #[test]
    fn livestock_spread_from_the_near_east() {
        // Anatolia at 9.5 ka, but not yet Europe, China or the Cape.
        assert_eq!(herded(38., 33., YearsBp(9500.)), [Sheep, Goat, Cattle, Pig]);
        assert!(herded(48., 2., YearsBp(9500.)).is_empty());
        assert!(herded(48., 2., YearsBp(6000.)).contains(&Pig));
        assert!(herded(35., 110., YearsBp(6000.)).contains(&Pig));
        assert!(herded(35., 110., YearsBp(9500.)).is_empty());
        assert!(herded(-33., 25., YearsBp(3000.)).is_empty());
        assert!(herded(-33., 25., YearsBp(1000.)).contains(&Cattle));
        // Llamas in the Andes before contact; cattle, sheep and horses after it.
        assert_eq!(herded(-13.5, -72., YearsBp(1000.)), [Llama]);
        assert!(herded(40., -90., YearsBp(1000.)).is_empty());
        let ranch = herded(40., -90., YearsBp(97.));
        assert!(ranch.contains(&Cattle) && ranch.contains(&Horse));
        assert!(herded(-13.5, -72., YearsBp(97.)).contains(&Llama));
        // The Ohio valley's farms keep none until its settlers come (1790).
        for year in [1600, 1655, 1728, 1776] {
            assert!(
                herded(40., -83., YearsBp::of_year(year)).is_empty(),
                "{year}"
            );
        }
        assert!(herded(40., -83., YearsBp::of_year(1857)).contains(&Cattle));
        // Australia from 1800.
        assert!(herded(-33., 150., YearsBp(500.)).is_empty());
        assert!(herded(-33., 150., YearsBp(97.)).contains(&Sheep));
    }

    #[test]
    fn later_animals_arrive_on_their_dates() {
        // Horses from about 2200 BCE, chickens from the early Iron Age, in Europe.
        assert!(!herded(48., 2., YearsBp(4500.)).contains(&Horse));
        assert!(herded(48., 2., YearsBp(3500.)).contains(&Horse));
        assert!(!herded(48., 2., YearsBp(3500.)).contains(&Chicken));
        assert!(herded(48., 2., YearsBp(1000.)).contains(&Chicken));
        // Zebu and buffalo in South Asia, not humpless cattle.
        let india = herded(25., 80., YearsBp(1000.));
        assert!(india.contains(&Zebu) && india.contains(&Buffalo) && !india.contains(&Cattle));
        assert!(!herded(25., 80., YearsBp(6000.)).contains(&Buffalo));
        // Pigs leave the Near East after the Islamic conquests.
        assert!(herded(33., 44., YearsBp(2000.)).contains(&Pig));
        assert!(!herded(33., 44., YearsBp(500.)).contains(&Pig));
        // And the Maghreb and Libya, but not the Christian shores across the water.
        for (lat, lon) in [(34.06, -4.98), (35.68, 10.1), (32.89, 13.19), (36.75, 3.06)] {
            assert!(
                herded(lat, lon, YearsBp(2000.)).contains(&Pig),
                "{lat}, {lon}"
            );
            assert!(
                !herded(lat, lon, YearsBp(500.)).contains(&Pig),
                "{lat}, {lon}"
            );
        }
        for (lat, lon) in [
            (36.7, -4.4),
            (37.1, 15.1),
            (35.9, 14.4),
            (35.3, 24.5),
            (36.9, 22.0),
        ] {
            assert!(
                herded(lat, lon, YearsBp(100.)).contains(&Pig),
                "{lat}, {lon}"
            );
        }
        // Every kind is kept somewhere today.
        let places = [
            (48., 2.),
            (25., 80.),
            (30., 110.),
            (-13.5, -72.),
            (10., 10.),
        ];
        for kind in super::Livestock::ALL {
            assert!(
                places
                    .iter()
                    .any(|&(lat, lon)| herded(lat, lon, YearsBp(50.)).contains(&kind)),
                "{kind:?}"
            );
        }
    }

    #[test]
    fn gridded_herd_mix_preserves_taxonomy_and_history() {
        use super::{choose_livestock, herd_mix, keeps_livestock};
        let now = YearsBp(0.);

        assert!(herd_mix(31.5, -99.0, now).share(Cattle) >= 0.70);
        assert!(herd_mix(42.0, -93.5, now).share(Pig) >= 0.50);
        assert!(herd_mix(-34.0, 146.5, now).share(Sheep) >= 0.50);
        assert!(keeps_livestock(-34.0, 146.5, now, Sheep));
        assert!(!keeps_livestock(31.5, -99.0, now, Pig));

        // South Asia keeps Zebu + Buffalo and never taurine Cattle.
        let up = herd_mix(26.5, 80.5, now);
        assert!(up.share(Zebu) >= 0.20 && up.share(Buffalo) >= 0.40);
        assert_eq!(up.share(Cattle), 0.0);

        // East Africa splits bovine share between taurine Cattle and Zebu.
        let eth = herd_mix(9.0, 38.5, now);
        assert!(eth.share(Cattle) > 0.20 && eth.share(Zebu) > 0.20);
        assert!((eth.share(Cattle) - eth.share(Zebu)).abs() < 0.01);

        // Central Andes keeps ~33% Llama alongside gridded Spanish stock.
        let cusco = herd_mix(-13.5, -72.0, now);
        assert!(cusco.share(Llama) > 0.30 && cusco.share(Llama) < 0.36);
        assert!(cusco.share(Sheep) > 0.05 && cusco.share(Cattle) > 0.15);

        // Islamic Near East and Maghreb keep zero pigs in the modern grid.
        assert!(!herd_mix(33.0, 44.0, now).contains(Pig));
        assert!(!herd_mix(33.5, -5.5, now).contains(Pig));

        // Mongolia keeps horses, sheep, goats and cattle.
        let mn = herd_mix(47.5, 103.0, now);
        assert!(mn.share(Horse) >= 0.10 && mn.share(Sheep) >= 0.15 && mn.share(Goat) >= 0.10);

        // Polar exclusions and historical fallback remain intact.
        assert!(herd_mix(80.0, 0.0, now).is_empty());
        assert_eq!(choose_livestock(80.0, 0.0, now, 7), None);
        assert!(herd_mix(40.0, -83.0, YearsBp::of_year(1776)).is_empty());
        assert!(herd_mix(40.0, -83.0, YearsBp::of_year(1857)).contains(Cattle));
        assert_eq!(herd_mix(-13.5, -72.0, YearsBp(1000.)).share(Llama), 1.0);
        let pre_grid = herd_mix(31.5, -99.0, YearsBp::of_year(1950));
        assert!(pre_grid.contains(Cattle) && pre_grid.contains(Sheep) && pre_grid.contains(Horse));
        assert!(choose_livestock(31.5, -99.0, now, 123).is_some());
    }
}

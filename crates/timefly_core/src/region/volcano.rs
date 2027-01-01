//! Dated, region-scale volcanic landforms. Positions and dimensions are in the
//! era frame, metres above modern sea level. Only the recent terrain is edited.
mod basin;
mod features;
mod landscape;
use crate::ease::smoothstep;
pub use landscape::mark_landscapes;
mod relief;
use super::frame::{EARTH_RADIUS_M, RegionFrame};
use super::grid::RegionSpec;
use crate::deep_time::{CalendarYear, PRESENT_YEAR_CE, YearsBp};
use crate::geo::{RenderDir, geo_to_render, latlon_to_geo};
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize, PartialEq, Debug)]
#[serde(rename_all = "snake_case")]
enum Form {
    Cone,
    Cinder,
    #[cfg(test)]
    BreachNorth,
    Collapse,
    Caldera,
    Plain,
    Shield,
    Dome,
    Plateau,
    Rift,
    Terrain,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Collapse {
    bearing_deg: f64,
    half_width_m: f64,
    runout_m: f64,
    floor_m: f64,
    grade: f64,
}
impl Collapse {
    fn cut(&self, x: f64, z: f64, h: f64) -> f64 {
        let (sin, cos) = self.bearing_deg.to_radians().sin_cos();
        let along = x * sin - z * cos;
        let across = (x * cos + z * sin).abs();
        let cut = smoothstep(0., 600., along)
            * (1. - smoothstep(self.half_width_m * (360. / 970.), self.half_width_m, across));
        let run = 1. - smoothstep(self.runout_m, self.runout_m + 400., along);
        h - cut * (h - (self.floor_m - self.grade * along.max(0.))).max(0.) * run
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct State {
    collapse: Option<Collapse>,
    through_years_ago: f64,
    form: Form,
    rim_m: f64,
    radius_m: f64,
    depth_m: f64,
    lake_m: Option<f64>,
    aspect: Option<f64>,
    bearing_deg: Option<f64>,
    extent_m: Option<f64>,
    island_m: Option<f64>,
    island_radius_m: Option<f64>,
    inner_radius_m: Option<f64>,
    inner_depth_m: Option<f64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Site {
    id: String,
    name: String,
    #[cfg_attr(not(test), allow(dead_code))]
    gvp: Option<u32>,
    lat: f64,
    lon: f64,
    radius_m: f64,
    /// The edifice's own footprint when dated deposits reach past it (Plymouth
    /// beyond Soufrière Hills). Defaults to `radius_m`.
    edifice_m: Option<f64>,
    base_m: f64,
    states: Vec<State>,
    #[serde(default)]
    events: Vec<Eruption>,
    #[serde(default)]
    activity: Vec<Activity>,
    #[serde(default)]
    features: Vec<features::Feature>,
    #[serde(default)]
    landforms: Vec<basin::Landform>,
    #[serde(default)]
    vent_chains: Vec<features::Chain>,
    /// Dated ice caps, youngest first. The first whose `through_years_ago`
    /// covers the age applies.
    #[serde(default)]
    ice: Vec<IceCap>,
    /// Long runout landforms fade back into the valley past their own reach
    /// instead of the edifice base (lahars, avalanches, ignimbrite).
    #[serde(default)]
    runout: bool,
    #[cfg_attr(not(test), allow(dead_code))]
    reference_bed_m: Option<f64>,
    survey_year: Option<u16>,
    coast: Option<Coast>,
    sources: Vec<String>,
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Coast {
    Island,
    Pair,
    Isthmus,
    Mapped,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Eruption {
    id: String,
    changes_land: bool,
    years_ago: u32,
    text: String,
}

#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[serde(rename_all = "snake_case")]
pub enum ActivityKind {
    Plume,
    LavaLake,
    Fumarole,
    Sulfur,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Activity {
    kind: ActivityKind,
    from: CalendarYear,
    to: CalendarYear,
    /// Ash-grey rather than steam-white (D5).
    #[serde(default)]
    ash: bool,
    source: String,
    lat: Option<f64>,
    lon: Option<f64>,
    /// A lava lake's outer mesh radius ([`ActiveVent::lake_radius_m`]).
    lake_radius_m: Option<f32>,
}

pub struct ActiveVent {
    pub id: &'static str,
    pub kind: ActivityKind,
    pub ash: bool,
    pub x: f64,
    pub z: f64,
    pub radius: f32,
    /// A lava lake's outer mesh radius, from the catalogue. The irregular shoreline averages
    /// 87% of this distance. The source of spatter ([`radius`](Self::radius)) is independent
    /// of it.
    pub lake_radius_m: Option<f32>,
}

impl ActiveVent {
    pub fn emits_lava(&self) -> bool {
        matches!(self.kind, ActivityKind::Plume | ActivityKind::LavaLake)
    }
}

/// Years of the decade round a stop that the activity must fill (owner,
/// 2026-12-08: active for most of the decade, so short gaps don't hide it).
const ACTIVE_YEARS: f64 = 6.;

/// The decade centred on the stop; Present looks back ten years. Records of
/// one kind at one vent add up, so a lake that drained and refilled counts
/// both spells.
pub fn activity(spec: RegionSpec) -> Vec<ActiveVent> {
    let present = f64::from(PRESENT_YEAR_CE);
    let end = (present - spec.snapshot.0 + 5.).min(present);
    let frame = spec.frame();
    let mut active = Vec::new();
    for vent in VENTS.iter() {
        let Some(state) = vent.state(spec.snapshot) else {
            continue;
        };
        for (i, interval) in vent.site.activity.iter().enumerate() {
            let same = |o: &Activity| {
                o.kind == interval.kind && o.lat == interval.lat && o.lon == interval.lon
            };
            // Each vent and kind is decided once, at its first record.
            if vent.site.activity[..i].iter().any(same) {
                continue;
            }
            let erupting: f64 = vent
                .site
                .activity
                .iter()
                .filter(|o| same(o))
                .map(|o| (f64::from(o.to).min(end) - f64::from(o.from).max(end - 10.)).max(0.))
                .sum();
            if erupting < ACTIVE_YEARS {
                continue;
            }
            let dir = match (interval.lat, interval.lon) {
                (Some(lat), Some(lon)) => geo_to_render(latlon_to_geo(lat, lon)),
                _ => vent.frame.center,
            };
            if let Some((x, z)) = frame.dir_to_local(dir)
                && x.abs().max(z.abs()) < super::REGION_SIZE_M * 0.5
            {
                active.push(ActiveVent {
                    id: &vent.site.id,
                    kind: interval.kind,
                    ash: interval.ash,
                    x,
                    z,
                    radius: (state.radius_m as f32 * 0.18).clamp(15., 90.),
                    lake_radius_m: interval.lake_radius_m,
                });
            }
        }
    }
    active
}

/// Keep active vents free of trees even where the catalog has no mapped
/// flow polygon. Use the existing volcanic material so the terrain, plant
/// placement and collisions agree. Only touch the local crater neighbourhood.
fn mark_active_ground(grid: &mut super::grid::RegionGrid) {
    let field = &mut grid.inner;
    let step = field.spacing_m();
    let side = field.res() as usize;
    let index = |m: f64| {
        ((m + field.size_m * 0.5) / step)
            .round()
            .clamp(0., (side - 1) as f64) as usize
    };
    for v in activity(grid.spec).iter().filter(|v| v.emits_lava()) {
        // The vent radius is 18% of the crater radius, capped for large
        // calderas. Include half a cell for the nearest-sample plant mask.
        let radius = f64::from(v.radius) / 0.18 + 0.5 * step;
        let deposit = if v.ash { Deposit::Ash } else { Deposit::Lava };
        for row in index(v.z - radius)..=index(v.z + radius) {
            for col in index(v.x - radius)..=index(v.x + radius) {
                let (x, z) = field.local_of(row as u32, col as u32);
                let surface = &mut field.volcanic[row * side + col];
                let scrub = surface.treeless() && surface.plant_factor() > 0.;
                if (x - v.x).hypot(z - v.z) <= radius && (!surface.excluded() || scrub) {
                    *surface = deposit.pack(0., false, false);
                }
            }
        }
    }
}

/// Paired region-local footprints and linear water colours, in catalog order, plus the count of
/// any further tinted basins omitted because the shader holds four slots.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct LakeColours {
    pub rows: [[f32; 4]; 8],
    pub dropped: usize,
}

/// Paired region-local footprints and linear water colours, in catalog order.
/// The shader applies each tint to standing water within its basin only.
pub fn lake_colours(spec: RegionSpec) -> LakeColours {
    let frame = spec.frame();
    let mut rows = [[0.; 4]; 8];
    let mut dropped = 0usize;
    let mut pairs = rows.as_chunks_mut::<2>().0.iter_mut();
    for vent in VENTS.iter() {
        if vent.state(spec.snapshot).is_none() {
            continue;
        }
        for f in &vent.site.landforms {
            if !f.active(spec.snapshot) {
                continue;
            }
            let Some(c) = f
                .water_colours
                .iter()
                .find(|c| spec.snapshot.0 <= c.through_years_ago)
            else {
                continue;
            };
            let [x, z] = f.center_m;
            let Some((u, w)) = frame.dir_to_local(vent.frame.local_to_dir(x, z)) else {
                continue;
            };
            if u.abs().max(w.abs()) > super::REGION_SIZE_M / 2. + f.radius_m {
                continue;
            }
            let [r, g, b] = c.linear_rgb;
            // The shader has room for four tinted basins. Further ones keep
            // ordinary water rather than stopping the region.
            let Some(pair) = pairs.next() else {
                dropped += 1;
                continue;
            };
            *pair = [[u as f32, w as f32, f.radius_m as f32, 1.], [r, g, b, 1.]];
        }
    }
    LakeColours { rows, dropped }
}

struct Vent {
    site: Site,
    frame: RegionFrame,
    chord_sq: f64,
    survey: std::sync::OnceLock<relief::Survey>,
}

static VENTS: LazyLock<Vec<Vent>> = LazyLock::new(|| {
    let sites: Vec<Site> =
        serde_json::from_str(include_str!("../../../../data/volcanoes/volcanoes.json"))
            .expect("compiled volcano catalog");
    build_vents(sites)
});

fn build_vents(sites: Vec<Site>) -> Vec<Vent> {
    sites
        .into_iter()
        .map(|site| {
            assert!(
                !site.sources.is_empty() && !site.states.is_empty(),
                "missing provenance or states for {}",
                site.name
            );
            assert!(site.landforms.len() <= 64);
            for form in &site.landforms {
                form.validate();
            }
            for chain in &site.vent_chains {
                chain.validate(&site);
            }
            for feature in &site.features {
                feature.validate(&site);
            }
            for cap in &site.ice {
                cap.validate();
            }
            assert!(
                site.ice
                    .windows(2)
                    .all(|w| w[0].through_years_ago < w[1].through_years_ago)
            );
            for interval in &site.activity {
                assert!(
                    interval.from <= interval.to
                        && interval.source.starts_with("https://")
                        && interval.lat.is_some() == interval.lon.is_some()
                );
            }
            let center = geo_to_render(latlon_to_geo(site.lat, site.lon));
            let chord_sq = (site.radius_m / EARTH_RADIUS_M).powi(2);
            Vent {
                site,
                frame: RegionFrame { center },
                chord_sq,
                survey: Default::default(),
            }
        })
        .collect()
}

impl Vent {
    fn state(&self, age: YearsBp) -> Option<&State> {
        self.site
            .states
            .iter()
            .find(|s| age.0 <= s.through_years_ago)
    }
    fn contains(&self, dir: RenderDir) -> bool {
        (dir.0 - self.frame.center.0).length_squared() <= self.chord_sq
    }
}

// Bin by render-space Y (sine of latitude) with a conservative chord
// margin. No longitude seam and no full catalog scan for each terrain texel.
fn band(y: f64) -> usize {
    ((y + 1.) * 512.).clamp(0., 1023.) as usize
}
static BANDS: LazyLock<Vec<Vec<&'static Vent>>> = LazyLock::new(|| {
    let mut index = vec![Vec::new(); 1024];
    for v in VENTS.iter() {
        let y = v.frame.center.0.y;
        let margin = v.chord_sq.sqrt();
        for bucket in &mut index[band(y - margin)..=band(y + margin)] {
            bucket.push(v);
        }
    }
    index
});

fn nearby(dir: RenderDir) -> impl Iterator<Item = &'static Vent> {
    BANDS[band(dir.0.y)]
        .iter()
        .copied()
        .filter(move |v| v.contains(dir))
}

/// Whether a volcano here has ice of its own outline at `age`.
pub fn has_dated_ice(dir: RenderDir, age: YearsBp) -> bool {
    nearby(dir).any(|v| v.site.ice.iter().any(|c| age.0 <= c.through_years_ago))
}

/// Every named volcano's id and name, in catalog order.
pub fn named() -> impl Iterator<Item = (&'static str, &'static str)> {
    VENTS
        .iter()
        .map(|v| (v.site.id.as_str(), v.site.name.as_str()))
}

/// The ids of the named volcanoes a point stands on at `age`: within the edifice, once it had
/// formed.
pub fn standing_on(dir: RenderDir, age: YearsBp) -> impl Iterator<Item = &'static str> {
    nearby(dir)
        .filter(move |v| {
            let edifice = v.site.edifice_m.unwrap_or(v.site.radius_m) / EARTH_RADIUS_M;
            v.state(age).is_some_and(|s| s.form != Form::Plain)
                && (dir.0 - v.frame.center.0).length_squared() <= edifice.powi(2)
        })
        .map(|v| v.site.id.as_str())
}

/// One stop can contain several events at the same volcano.
pub(crate) fn eruptions(
    dir: RenderDir,
    age: YearsBp,
    older: YearsBp,
) -> impl Iterator<Item = (&'static str, &'static str, String)> {
    nearby(dir).flat_map(move |v| visible_events(&v.site, age, older))
}

/// At most one line per site and stop: events that share a stop (Pico's 1718
/// and 1720 flows) join in date order and key on the oldest.
fn visible_events(
    site: &Site,
    age: YearsBp,
    older: YearsBp,
) -> impl Iterator<Item = (&str, &str, String)> {
    let mut shown = site
        .events
        .iter()
        .filter(move |e| e.changes_land && (age.0..older.0).contains(&f64::from(e.years_ago)))
        .peekable();
    let first = shown.peek().map(|e| e.id.as_str());
    let text = shown
        .map(|e| e.text.as_str())
        .collect::<Vec<_>>()
        .join("; ");
    first
        .map(|id| (site.id.as_str(), id, format!("{} · {text}", site.name)))
        .into_iter()
}

/// A schematic cap in the site's tangent plane, or a mapped glacier
/// collection clipped to `outer_m`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct IceCap {
    through_years_ago: f64,
    outer_m: f64,
    #[serde(default)]
    inner_m: f64,
    /// Glacier outlines in `data/volcanoes/outlines/<name>.geojson`.
    glaciers: Option<String>,
    /// Bare craters inside the cap.
    #[serde(default)]
    holes: Vec<IceHole>,
    /// A breach with no ice, opening from the centre towards `bearing_deg`.
    notch: Option<IceNotch>,
    kind: String,
    source: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct IceHole {
    center_m: [f64; 2],
    radius_m: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct IceNotch {
    bearing_deg: f64,
    half_width_m: f64,
}

impl IceCap {
    fn validate(&self) {
        assert!(self.source.starts_with("https://"));
        assert!(matches!(self.kind.as_str(), "surveyed" | "schematic"));
        assert!(self.outer_m > self.inner_m && self.inner_m >= 0.);
        assert!(
            self.glaciers
                .as_deref()
                .is_none_or(|g| glaciers(g).is_some())
        );
    }

    fn covers(&self, dir: RenderDir, age: YearsBp, x: f64, z: f64) -> bool {
        let r = x.hypot(z);
        if r >= self.outer_m || r <= self.inner_m {
            return false;
        }
        if self
            .holes
            .iter()
            .any(|h| (x - h.center_m[0]).hypot(z - h.center_m[1]) <= h.radius_m)
        {
            return false;
        }
        if let Some(notch) = &self.notch {
            // Bearing 0 opens north (local -z), 90 east (+x).
            let (sin, cos) = notch.bearing_deg.to_radians().sin_cos();
            let along = x * sin - z * cos;
            let across = x * cos + z * sin;
            if along >= 0. && across.abs() <= notch.half_width_m {
                return false;
            }
        }
        self.glaciers
            .as_deref()
            .is_none_or(|g| glaciers(g).is_some_and(|c| c.contains(dir, age)))
    }
}

fn glaciers(name: &str) -> Option<&'static IceCollection> {
    match name {
        "kilimanjaro" => Some(&KILIMANJARO_ICE),
        "mount-kenya" => Some(&KENYA_ICE),
        _ => None,
    }
}

#[derive(Deserialize)]
struct IceCollection {
    features: Vec<IceOutline>,
}

#[derive(Deserialize)]
struct IceOutline {
    properties: IceMetadata,
    geometry: MultiPolygon,
}

#[derive(Deserialize)]
struct IceMetadata {
    through_years_ago: f64,
    source: String,
    licence: String,
    kind: String,
    observation: String,
}

#[derive(Deserialize)]
struct MultiPolygon {
    coordinates: Vec<Vec<Vec<[f64; 2]>>>,
}

impl IceCollection {
    fn contains(&self, dir: RenderDir, age: YearsBp) -> bool {
        let Some(outline) = self
            .features
            .iter()
            .find(|o| age.0 <= o.properties.through_years_ago)
        else {
            return false;
        };
        let (lat, lon) = crate::geo::geo_to_latlon(crate::geo::render_to_geo(dir));
        // Even-odd crossing includes holes independently of ring orientation.
        outline.geometry.coordinates.iter().any(|polygon| {
            let mut inside = false;
            for edge in polygon.iter().flat_map(|ring| ring.windows(2)) {
                let [ax, ay] = edge[0];
                let [bx, by] = edge[1];
                if (ay > lat) != (by > lat) && lon < ax + (lat - ay) * (bx - ax) / (by - ay) {
                    inside = !inside;
                }
            }
            inside
        })
    }
}

static KENYA_ICE: LazyLock<IceCollection> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/volcanoes/outlines/mount-kenya.geojson"
    ))
    .expect("Mount Kenya survey")
});
static KILIMANJARO_ICE: LazyLock<IceCollection> = LazyLock::new(|| {
    let ice: IceCollection = serde_json::from_str(include_str!(
        "../../../../data/volcanoes/outlines/kilimanjaro.geojson"
    ))
    .expect("compiled glacier outlines");
    for outline in &ice.features {
        let meta = &outline.properties;
        assert!(
            meta.source.starts_with("https://")
                && !meta.licence.is_empty()
                && !meta.observation.is_empty()
        );
        assert!(matches!(meta.kind.as_str(), "surveyed" | "schematic"));
    }
    assert!(
        ice.features
            .windows(2)
            .all(|w| w[0].properties.through_years_ago < w[1].properties.through_years_ago)
    );
    ice
});

/// Low three bits of the surface byte shared with terrain.wesl. The two above them hold the
/// deposit's age, or for ice how many quarters of the texel are free of it
/// ([`GlacierIce::surface`](super::glaciers::GlacierIce::surface)).
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
pub enum Deposit {
    Lava = 1,
    Ash,
    Avalanche,
    Lahar,
    Carbonatite,
    Sulfur,
    Ice,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VolcanicSurface(pub u8);

impl Deposit {
    pub fn pack(self, since: f64, wet: bool, buried: bool) -> VolcanicSurface {
        let recovery = if wet { since * 2. } else { since };
        let stage = if recovery < 50. {
            0
        } else if recovery < 500. {
            1
        } else {
            2
        };
        let excluded = buried || since < 30. || matches!(self, Self::Ice);
        VolcanicSurface(self as u8 | stage << 3 | u8::from(excluded) << 5 | u8::from(buried) << 6)
    }
}

impl VolcanicSurface {
    pub fn excluded(self) -> bool {
        self.0 & 32 != 0
    }

    pub fn plant_factor(self) -> f64 {
        if self.0 == 0 {
            return 1.;
        }
        if self.0 & 7 == Deposit::Ice as u8 {
            return 0.;
        }
        match (self.0 >> 3) & 3 {
            0 => 0.,
            1 => 0.2,
            _ => 1.,
        }
    }
}

pub struct Stamp {
    pub height: f64,
    pub sea: Option<bool>,
    pub lake: Option<f64>,
    pub deposit: Option<(Deposit, f64)>,
    pub buried: bool,
    pub small_crater: bool,
    pub owns_water: bool,
}

/// Use the vent's own tangent plane, never the region's grid or centre.
/// Retain normal drainage at the foot. Inside the rim and upper slopes the
/// selected state owns the bed and water, even with no continental pass.
pub fn stamp(
    dir: RenderDir,
    age: YearsBp,
    shift_at: impl Fn(RenderDir) -> f64,
    original: f64,
) -> Option<Stamp> {
    stamp_vents(nearby(dir), dir, age, shift_at, original)
}

fn stamp_vents<'a>(
    vents: impl Iterator<Item = &'a Vent>,
    dir: RenderDir,
    age: YearsBp,
    shift_at: impl Fn(RenderDir) -> f64,
    original: f64,
) -> Option<Stamp> {
    if age.0 > 631_000. {
        return None;
    }
    // Apply the broader shield first in Hawaii. The edge of each
    // subsequent footprint blends into the underlying model, so choosing
    // a different nearest vent can never introduce a height step.
    let mut result: Option<Stamp> = None;
    for v in vents {
        let ground = result.as_ref().map_or(original, |s| s.height);
        if let Some(mut next) = profile(v, dir, age, &shift_at, ground) {
            if let Some(prior) = result
                && !next.owns_water
            {
                next.owns_water = prior.owns_water;
                next.lake = prior.lake;
                next.sea = prior.sea;
            }
            result = Some(next);
        }
    }
    result
}

fn profile(
    v: &Vent,
    dir: RenderDir,
    age: YearsBp,
    shift_at: impl FnOnce(RenderDir) -> f64,
    original: f64,
) -> Option<Stamp> {
    if original <= 0. && v.site.coast.is_none() {
        return None;
    }
    let s = v.state(age)?;
    // Apply the same ICE-6G displacement as ETOPO. One value for the
    // whole edifice keeps a caldera lake level even across tile borders.
    let shift = shift_at(v.frame.center);
    let (x, z) = v.frame.dir_to_local(dir)?;
    let r = x.hypot(z);
    if r >= v.site.radius_m {
        return None;
    }
    let base = v.site.edifice();
    if r >= base {
        return beyond_edifice(v, dir, age, original);
    }
    let p = Point {
        dir,
        age,
        x,
        z,
        r,
        d: s.crater_distance(x, z, r),
    };
    let extent = s.extent_m.unwrap_or(base);
    let flank = ((p.d - s.radius_m) / (extent - s.radius_m)).clamp(0., 1.);
    let mut h = s.edifice_height(&p, flank, v.site.base_m);
    let mut lake = s.lake_m.filter(|_| p.d <= s.radius_m);
    if !v.site.landforms.is_empty() {
        (h, lake) = basin::apply(&v.site.landforms, age, x, z, h);
    }
    let (h, coast) = coast_height(v, &p, h, original - shift)?;
    if !coast && original <= 0. {
        return None;
    }
    let height = blended_height(v, s, &p, h + shift, original, coast);
    let mut stamp = Stamp {
        buried: false,
        height,
        sea: coast.then_some(height < 0.),
        lake: lake.map(|l| l + shift),
        deposit: deposit_at(v, s, &p, extent, height),
        small_crater: s.small() && r < 900.,
        owns_water: coast || (r <= base * 0.68 && s.form != Form::Plateau),
    };
    if v.site.runout {
        hold_runout(v, &p, extent, original, &mut stamp);
    }
    if s.form == Form::Terrain {
        survey_terrain(v, &p, original, &mut stamp);
    }
    features::deposits(&v.site, dir, age, &mut stamp);
    Some(stamp)
}

/// Where a sample sits in a vent's frame, and how far across its crater.
struct Point {
    dir: RenderDir,
    age: YearsBp,
    x: f64,
    z: f64,
    r: f64,
    /// Distance from the vent scaled across an elongated crater.
    d: f64,
}

/// Past the edifice only a dated deposit changes the ground, and it keeps the DEM's height:
/// the survey already holds today's deposit.
fn beyond_edifice(v: &Vent, dir: RenderDir, age: YearsBp, original: f64) -> Option<Stamp> {
    let mut stamp = Stamp {
        buried: false,
        height: original,
        sea: None,
        lake: None,
        deposit: None,
        small_crater: false,
        owns_water: false,
    };
    features::deposits(&v.site, dir, age, &mut stamp);
    (stamp.deposit.is_some() || stamp.buried).then_some(stamp)
}

/// The coast a site draws itself, if any: the height there and whether it owns the shore.
/// `ground` is the DEM height without the displacement added later.
fn coast_height(v: &Vent, p: &Point, h: f64, ground: f64) -> Option<(f64, bool)> {
    let (x, z, age) = (p.x, p.z, p.age);
    match v.site.coast {
        Some(Coast::Mapped) => Some((features::shore(&v.site, p.dir, age, h, ground)?, true)),
        Some(Coast::Pair) => {
            // The two remnants flank a vent joined by the 2015 cone.
            let radius = if age.0 <= 4. { 350. } else { 950. };
            let mut h = h;
            for side in [-1., 1.] {
                let ridge = (x - side * 1150.).hypot(z + side * 780.);
                h = h.max(114. - 220. * ridge / radius);
            }
            Some((h, true))
        }
        Some(Coast::Isthmus) => {
            // The 1914 lava crossed the strait east of Sakurajima.
            let neck =
                smoothstep(3100., 4100., x) * (1. - smoothstep(550., 1450., (z - 1050.).abs()));
            if neck <= 0. {
                return Some((h, false));
            }
            let target = if age.0 <= 112. {
                h.max(24.)
            } else {
                h.min(-28.)
            };
            Some((h + (target - h) * neck, true))
        }
        Some(_) => Some((h, true)),
        None => Some((h, false)),
    }
}

/// The modelled height `h` (displacement included) blended into the DEM toward the
/// edifice's edge.
fn blended_height(v: &Vent, s: &State, p: &Point, h: f64, original: f64, coast: bool) -> f64 {
    let blend = smoothstep(0.68, 1., p.r / v.site.edifice());
    let target = if s.form == Form::Plateau {
        // Keep Yellowstone's surveyed lake and resurgent relief.
        original + (h - original) * 0.18
    } else {
        h
    };
    let height = if v.site.coast == Some(Coast::Mapped) {
        // These coastal reconstructions supply an absolute local reference bed.
        relief::reconstruct(original, original, target, 1.)
    } else {
        target * (1. - blend) + original * blend
    };
    if coast || (s.lake_m.is_some() && p.d <= s.radius_m) {
        height
    } else {
        height.max(1.)
    }
}

/// Ice from a dated cap, else fresh ash or avalanche debris near the vent.
fn deposit_at(v: &Vent, s: &State, p: &Point, extent: f64, height: f64) -> Option<(Deposit, f64)> {
    if v.site
        .ice
        .iter()
        .find(|c| p.age.0 <= c.through_years_ago)
        .is_some_and(|c| c.covers(p.dir, p.age, p.x, p.z))
    {
        return Some((Deposit::Ice, 0.));
    }
    if p.r >= extent * 0.58 || height <= 0. {
        return None;
    }
    let years = s.through_years_ago - p.age.0;
    match s.form {
        Form::Cinder => Some((Deposit::Ash, years)),
        Form::Collapse if p.z < 0. => Some((Deposit::Avalanche, years)),
        _ => None,
    }
}

/// A long runout envelope must not replace the surrounding valley with the edifice base.
/// Preserve existing sites' legacy blend width.
fn hold_runout(v: &Vent, p: &Point, extent: f64, original: f64, stamp: &mut Stamp) {
    let outer = extent.max(
        v.site
            .landforms
            .iter()
            .filter(|f| f.active(p.age))
            .map(|f| f.center_m[0].hypot(f.center_m[1]) + f.extent_m)
            .fold(0., f64::max),
    );
    let weight = 1. - smoothstep(outer, outer + 400., p.r);
    stamp.height = original + (stamp.height - original) * weight;
    stamp.owns_water &= weight > 0.;
    if weight == 0. {
        stamp.lake = None;
    }
}

/// Swaps in the surveyed terrain deposit for a site modelled from a later survey.
fn survey_terrain(v: &Vent, p: &Point, original: f64, stamp: &mut Stamp) {
    let survey_year = v.site.survey_year.expect("terrain deposit source epoch");
    let survey_age = YearsBp::of_year(survey_year.into());
    let grid = v.survey.get_or_init(|| {
        relief::Survey::new(v.site.lat, v.site.radius_m, |u, w| {
            features::survey_delta(&v.site, v.frame.local_to_dir(u, w), survey_age)
        })
    });
    // Leave the correction active even at stops before the eruption.
    // The ordinary feature pass below adds the requested signed layers once.
    let fade = 1. - smoothstep(0.95, 1., p.r / v.site.edifice());
    stamp.height = relief::reconstruct(original, grid.at(p.x, p.z), 0., fade).max(1.);
    stamp.owns_water = false;
}

impl State {
    /// Distance from the vent, stretched across an elongated crater's short axis.
    fn crater_distance(&self, x: f64, z: f64, r: f64) -> f64 {
        let Some(aspect) = self.aspect else {
            return r;
        };
        let (sin, cos) = self.bearing_deg.unwrap_or(0.).to_radians().sin_cos();
        (x * sin - z * cos).hypot((x * cos + z * sin) * aspect)
    }

    /// The cone, caldera or dome surface before landforms and coast.
    fn edifice_height(&self, p: &Point, flank: f64, base_m: f64) -> f64 {
        let s = self;
        let (x, z, d) = (p.x, p.z, p.d);
        let gradient = match s.form {
            Form::Shield => flank * flank,
            Form::Dome => 1. - (1. - flank * flank).sqrt(),
            _ => flank,
        };
        let mut h = s.rim_m + (base_m - s.rim_m) * gradient;
        if d < s.radius_m {
            let t = d / s.radius_m;
            let wall = if matches!(s.form, Form::Caldera | Form::Plateau) {
                smoothstep(0.60, 1., t)
            } else {
                smoothstep(0.32, 1., t)
            };
            h = s.rim_m - s.depth_m * (1. - wall);
        } else if s.form == Form::Cone {
            // Radial erosion fades out at the summit and the foot.
            let angle = z.atan2(x);
            let groove = (17. * angle + 0.65 * (7. * angle).sin()).sin();
            h -= 55. * groove.powi(4) * 4. * flank * (1. - flank);
        }
        if let Some(scar) = &s.collapse {
            h = scar.cut(x, z, h);
        }
        // Retain the legacy calculation solely for the immutable 51-site fixture.
        #[cfg(test)]
        if s.form == Form::BreachNorth {
            let cut = smoothstep(0., 600., -z) * (1. - smoothstep(360., 970., x.abs()));
            h -= cut * (h - (s.rim_m - s.depth_m - 0.11 * (-z).max(0.))).max(0.);
        }
        s.nested_cone(p.r, h)
    }

    /// Resurgent islands and nested cones rise from the basin floor.
    fn nested_cone(&self, r: f64, h: f64) -> f64 {
        let (Some(radius), Some(top)) = (self.island_radius_m, self.island_m) else {
            return h;
        };
        if r >= radius {
            return h;
        }
        let rim = self.inner_radius_m.unwrap_or(0.);
        let t = ((r - rim) / (radius - rim)).clamp(0., 1.);
        let h = top + (h - top) * t;
        if r < rim {
            h - self.inner_depth_m.unwrap_or(0.) * (1. - smoothstep(0.32, 1., r / rim))
        } else {
            h
        }
    }
}

impl Site {
    fn edifice(&self) -> f64 {
        self.edifice_m.unwrap_or(self.radius_m)
    }
}

impl State {
    fn small(&self) -> bool {
        self.radius_m > 0. && self.radius_m <= 450. && self.lake_m.is_none()
    }
}

use super::ground_feature::{GroundFeature, GroundShape};

pub fn ground_features(
    spec: RegionSpec,
    floor: impl Fn(RenderDir) -> Option<f64>,
) -> Vec<GroundFeature> {
    let mut out = Vec::new();
    let frame = RegionFrame {
        center: spec.center,
    };
    for v in VENTS.iter() {
        if v.state(spec.snapshot).is_none() {
            continue;
        }
        // A negative fourth component marks a plug (-1) or dike (-2).
        // Cache the line direction in the receiving region's tangent frame.
        for form in v.site.landforms.iter().filter(|f| {
            f.active(spec.snapshot) && matches!(f.kind, basin::Shape::Dike | basin::Shape::Column)
        }) {
            let [u, w] = form.center_m;
            let dir = v.frame.local_to_dir(u, w);
            let Some((x, z)) = frame.dir_to_local(dir) else {
                continue;
            };
            if x.abs().max(z.abs()) > super::REGION_SIZE_M / 2. + form.extent_m + 400. {
                continue;
            }
            let Some(bed) = floor(dir) else { continue };
            if form.kind == basin::Shape::Column {
                let base =
                    floor(v.frame.local_to_dir(u + form.extent_m, w)).unwrap_or(v.site.base_m);
                out.push(GroundFeature {
                    centre: [x as f32, z as f32],
                    half_span_m: form.radius_m as f32,
                    elevation_m: bed as f32,
                    shape: GroundShape::Plug {
                        base_m: base as f32,
                        extent_m: form.extent_m as f32,
                    },
                });
            } else {
                let (sin, cos) = form.bearing_deg.to_radians().sin_cos();
                let Some((a, b)) =
                    frame.dir_to_local(v.frame.local_to_dir(u + sin * 100., w - cos * 100.))
                else {
                    continue;
                };
                let length = (a - x).hypot(b - z);
                out.push(GroundFeature {
                    centre: [x as f32, z as f32],
                    half_span_m: form.extent_m as f32,
                    elevation_m: bed as f32,
                    shape: GroundShape::Dike {
                        axis: [((a - x) / length) as f32, ((b - z) / length) as f32],
                        half_width_m: form.radius_m as f32,
                    },
                });
            }
        }
        for chain in v
            .site
            .vent_chains
            .iter()
            .filter(|c| spec.snapshot.0 <= c.from_years_ago)
        {
            for [u, w] in chain.vents() {
                let dir = v.frame.local_to_dir(u, w);
                let Some((x, z)) = frame.dir_to_local(dir) else {
                    continue;
                };
                if x.abs().max(z.abs()) > super::REGION_SIZE_M / 2. + chain.extent_m {
                    continue;
                }
                let Some(bed) = floor(dir) else { continue };
                out.push(GroundFeature {
                    centre: [x as f32, z as f32],
                    half_span_m: chain.radius_m as f32,
                    elevation_m: (bed + chain.height_m) as f32,
                    shape: GroundShape::Cone {
                        depth_m: chain.depth_m as f32,
                        slope: (chain.height_m / (chain.extent_m - chain.radius_m)) as f32,
                        extent_m: chain.extent_m as f32,
                    },
                });
            }
        }
        let Some(s) = v.state(spec.snapshot).filter(|s| s.small()) else {
            continue;
        };
        let Some((x, z)) = frame.dir_to_local(v.frame.center) else {
            continue;
        };
        if x.abs().max(z.abs()) > super::REGION_SIZE_M / 2. + 900. {
            continue;
        }
        let Some(bed) = floor(v.frame.center) else {
            continue;
        };
        let slope =
            (s.rim_m - v.site.base_m) / (s.extent_m.unwrap_or(v.site.edifice()) - s.radius_m);
        out.push(GroundFeature {
            centre: [x as f32, z as f32],
            half_span_m: s.radius_m as f32,
            elevation_m: (bed + s.depth_m) as f32,
            shape: GroundShape::Cone {
                depth_m: s.depth_m as f32,
                slope: slope as f32,
                extent_m: 0.,
            },
        });
    }
    // A lake is smaller than a field texel. Without a level basin the
    // interpolated walls meet at one point and swallow the glowing surface.
    // Use a zero-depth circular profile after the cone so flight and the GPU
    // agree on its bed. The shoulder blends back into the original wall.
    for vent in activity(spec) {
        let Some(radius) = vent.lake_radius_m else {
            continue;
        };
        let Some(bed) = floor(frame.local_to_dir(vent.x, vent.z)) else {
            continue;
        };
        out.push(GroundFeature {
            centre: [vent.x as f32, vent.z as f32],
            half_span_m: radius,
            elevation_m: bed as f32,
            shape: GroundShape::Cone {
                depth_m: 0.,
                slope: 0.,
                extent_m: radius + radius.max(65.),
            },
        });
    }
    out
}

/// Catalogued vents for the generator's volcano tests in the worldgen crate.
#[cfg(any(test, feature = "test-tables"))]
pub mod fixtures {
    use super::*;

    /// The frame of the catalogued vent with GVP number `gvp`.
    pub fn vent_frame(gvp: u32) -> RegionFrame {
        VENTS
            .iter()
            .find(|v| v.site.gvp == Some(gvp))
            .unwrap()
            .frame
    }

    /// The frame of the catalogued site `id`, and in its metres each chained vent and the point
    /// a chain radius east of it.
    pub fn site_vents(id: &str) -> (RegionFrame, Vec<[f64; 2]>) {
        let v = VENTS.iter().find(|v| v.site.id == id).unwrap();
        let points = v
            .site
            .vent_chains
            .iter()
            .flat_map(|chain| {
                chain
                    .vents()
                    .flat_map(move |[x, z]| [[x, z], [x + chain.radius_m, z]])
            })
            .collect();
        (v.frame, points)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(center: RenderDir, age: f64) -> RegionSpec {
        RegionSpec {
            inner_res: 33,
            apron_res: 17,
            ..RegionSpec::new(center, YearsBp(age), 7)
        }
    }

    fn vent(id: u32) -> &'static Vent {
        VENTS.iter().find(|v| v.site.gvp == Some(id)).unwrap()
    }

    /// Ages of the stops added after `volcano_the_51_sites_are_unchanged` pinned its hashes.
    const LATER_STOPS: [f64; 11] = [
        52., 76., 126., 169., 206., 298., 371., 426., 576., 676., 826.,
    ];

    #[test]
    fn volcano_the_51_sites_are_unchanged() {
        let stops = crate::deep_time::StopCatalog::shipped();
        let fixture = build_vents(
            serde_json::from_str(include_str!("../../tests/fixtures/volcanoes-51.json")).unwrap(),
        );
        let mut hash = 0xcbf29ce484222325u64;
        for v in &fixture {
            // The reference hashes predate the 1200, 1350, 1450, 1600, 1655, 1728, 1820, 1857,
            // 1900, 1950 and 1974 stops (LATER_STOPS): their probes are checked only by
            // the exact comparison below. A site's own state ages are always hashed.
            let ages = v
                .site
                .states
                .iter()
                .map(|s| (s.through_years_ago, true))
                .chain(
                    stops
                        .stops()
                        .iter()
                        .map(|s| s.age.0)
                        .filter(|&age| age < 26000.)
                        .map(|age| (age, !LATER_STOPS.contains(&age))),
                );
            for (age, hashed) in ages {
                let step = v.site.radius_m / 20.;
                for x in -20..=20 {
                    for z in -20..=20 {
                        let dir = v
                            .frame
                            .local_to_dir(f64::from(x) * step, f64::from(z) * step);
                        let sample = stamp_vents(
                            fixture.iter().filter(|v| v.contains(dir)),
                            dir,
                            YearsBp(age),
                            |_| 0.,
                            1500.,
                        );
                        let surface = |s: Stamp| (s.height, s.sea, s.lake);
                        let live = stamp(dir, YearsBp(age), |_| 0., 1500.);
                        let added = nearby(dir)
                            .filter(|n| {
                                matches!(
                                    n.site.id.as_str(),
                                    "bezymianny"
                                        | "tolbachik"
                                        | "nyamuragira"
                                        | "tongariro"
                                        | "iztaccihuatl"
                                )
                            })
                            .collect::<Vec<_>>();
                        // Only a named overlapping edifice can change this probe.
                        // Check the migrated sources and then the ordered composite.
                        let live = if added.is_empty() {
                            live
                        } else {
                            let original = stamp_vents(
                                nearby(dir).filter(|n| !added.iter().any(|a| std::ptr::eq(*a, *n))),
                                dir,
                                YearsBp(age),
                                |_| 0.,
                                1500.,
                            );
                            let mut expected = original.as_ref().map_or(1500., |s| s.height);
                            for extra in added {
                                if let Some(layer) =
                                    profile(extra, dir, YearsBp(age), |_| 0., expected)
                                {
                                    expected = layer.height;
                                }
                            }
                            assert_eq!(live.as_ref().map_or(1500., |s| s.height), expected);
                            original
                        };
                        // No stamp leaves the DEM in place, like a stamp of the
                        // original height with no water of its own.
                        assert_eq!(
                            live.map_or((1500., None, None), surface),
                            sample
                                .as_ref()
                                .map_or((1500., None, None), |s| (s.height, s.sea, s.lake)),
                            "{} at {age} BP, probe ({x}, {z})",
                            v.site.id
                        );
                        // Hash millimetres in addition to the exact comparison above.
                        let mm = |m: f64| (m * 1000.).round() as i64;
                        let values = sample.map_or([i64::MIN; 3], |s| {
                            [
                                mm(s.height),
                                s.sea.map_or(-1, i64::from),
                                s.lake.map_or(i64::MIN, mm),
                            ]
                        });
                        if !hashed {
                            continue;
                        }
                        for value in values {
                            hash = (hash ^ value as u64).wrapping_mul(0x100000001b3);
                        }
                    }
                }
            }
        }
        // The tangent projection uses platform trigonometry. Small differences
        // at profile boundaries change the hash even with millimetre rounding.
        // Both reference runs also compared every live sample to the fixture.
        match (std::env::consts::OS, std::env::consts::ARCH) {
            ("macos", "aarch64") => assert_eq!(hash, 12295483681661007741),
            ("linux", "x86_64") => assert_eq!(hash, 8215106320923384654),
            _ => {} // Other targets still check each live height and water flag.
        }
    }

    #[test]
    fn volcano_catalog_v2_validates() {
        let mut ids = std::collections::HashSet::new();
        for vent in VENTS.iter() {
            let site = &vent.site;
            for id in std::iter::once(&site.id).chain(site.events.iter().map(|e| &e.id)) {
                assert!(
                    !id.is_empty() && ids.insert(id),
                    "invalid or duplicate id {id}"
                );
                assert!(
                    id.bytes()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
                );
            }
        }
    }

    #[test]
    fn volcano_catalog_is_ordered_and_cited() {
        assert_eq!(VENTS.len(), 100);
        assert_eq!(VENTS.iter().filter(|v| v.site.coast.is_some()).count(), 15);
        for v in VENTS.iter() {
            let site = &v.site;
            if let Some(target) = site.reference_bed_m {
                let h = profile(v, v.frame.center, YearsBp(0.), |_| 0., 1500.)
                    .unwrap()
                    .height;
                assert!((h - target).abs() < 3., "{} {h} vs {target}", site.id);
            }
            assert!(site.sources.iter().all(|url| url.starts_with("https://")));
            for a in &site.activity {
                assert_eq!(
                    a.lake_radius_m.is_some(),
                    a.kind == ActivityKind::LavaLake,
                    "{}: every lava lake, and nothing else, has its radius",
                    site.id
                );
                // A vent's spells add up to one lake ([`activity`]).
                assert!(site.activity.iter().all(|b| b.kind != a.kind
                    || (b.lat, b.lon) != (a.lat, a.lon)
                    || b.lake_radius_m == a.lake_radius_m));
            }
            assert!(
                site.states
                    .windows(2)
                    .all(|p| p[0].through_years_ago < p[1].through_years_ago)
            );
            assert!(
                site.events
                    .windows(2)
                    .all(|e| e[0].years_ago > e[1].years_ago)
            );
            for s in &site.states {
                assert_eq!(s.form == Form::Collapse, s.collapse.is_some());
                assert_eq!(s.island_m.is_some(), s.island_radius_m.is_some());
                assert!(s.extent_m.unwrap_or(site.edifice()) > s.radius_m);
                assert!(s.aspect.unwrap_or(1.) >= 1.);
                assert!(s.inner_radius_m.unwrap_or(0.) < s.island_radius_m.unwrap_or(1.));
                assert!(
                    stamp(v.frame.center, YearsBp(s.through_years_ago), |_| 0., 1500.)
                        .unwrap()
                        .height
                        .is_finite()
                );
                assert!(s.radius_m < site.edifice() * 0.68 && s.depth_m >= 0.);
                assert!(site.edifice() <= site.radius_m);
                if let Some(l) = s.lake_m {
                    assert!(s.rim_m - s.depth_m < l && l < s.rim_m);
                }
            }
        }
    }

    fn sample(id: u32, age: f64, x: f64, z: f64) -> Stamp {
        let dir = vent(id).frame.local_to_dir(x, z);
        stamp(dir, YearsBp(age), |_| 0., 1600.).unwrap()
    }

    #[test]
    fn volcano_birth_breach_and_collapse_follow_existing_stops() {
        assert_eq!(sample(341060, 97., 200., 0.).height, 2385.);
        assert!((sample(341060, 0., 200., 0.).height - 2809.).abs() < 0.01);
        assert_eq!(sample(321050, 97., 0., 0.).height, 2950.);
        let north = sample(321050, 0., 0., -970.);
        let south = sample(321050, 0., 0., 970.);
        assert!(north.height < 1900. && (south.height - 2549.).abs() < 0.01);
        let past = sample(322160, 8000., 0., 0.);
        assert_eq!((past.height, past.lake), (3700., None));
        let today = sample(322160, 0., 0., 0.);
        assert_eq!((today.height, today.lake), (1289., Some(1883.)));
        assert!(sample(322160, 0., 0., 4100.).lake.is_none());
    }

    #[test]
    fn volcano_keeps_coasts_deep_time_and_the_foot_unchanged() {
        for v in VENTS.iter() {
            if v.site.coast.is_none() {
                assert!(stamp(v.frame.center, YearsBp(0.), |_| 0., -20.).is_none());
            }
            assert!(stamp(v.frame.center, YearsBp(1e6), |_| 0., 1500.).is_none());
            assert!(
                profile(
                    v,
                    v.frame.local_to_dir(v.site.radius_m + 1., 0.),
                    YearsBp(0.),
                    |_| 0.,
                    1500.
                )
                .is_none()
            );
            if v.site.coast == Some(Coast::Mapped) {
                assert!(
                    profile(
                        v,
                        v.frame.local_to_dir(v.site.radius_m - 0.1, 0.),
                        YearsBp(0.),
                        |_| 0.,
                        1500.
                    )
                    .is_none()
                );
                continue;
            }
            let foot = profile(
                v,
                v.frame.local_to_dir(v.site.edifice() - 0.1, 0.),
                YearsBp(0.),
                |_| 0.,
                1500.,
            )
            .unwrap();
            assert!((foot.height - 1500.).abs() < 0.01);
        }
    }

    // Fold every analytic record over the bed, as the shader and the CPU
    // ground reader do.
    fn analytic(craters: &[GroundFeature], x: f64, z: f64, bed: f32) -> f32 {
        craters
            .iter()
            .fold(bed, |h, c| c.height(x as f32, z as f32, h))
    }

    #[test]
    fn volcano_lake_beds_match_the_dated_pools_and_leave_the_outer_slope_alone() {
        for (id, year, expected) in [
            ("nyiragongo", 1929, 1),
            ("nyiragongo", 1991, 0),
            ("kilauea", 2013, 1),
            ("kilauea", 2026, 0),
            ("erta-ale", 1991, 1),
            ("ambrym", 2013, 2),
            ("ambrym", 2026, 0),
            ("erebus", 2026, 1),
            ("masaya", 2026, 1),
        ] {
            let site = VENTS.iter().find(|v| v.site.id == id).unwrap();
            let scene = spec(
                site.frame.local_to_dir(5400., -1300.),
                YearsBp::of_year(year).0,
            );
            let features = ground_features(scene, |_| Some(1000.));
            let pools: Vec<_> = features
                .iter()
                .filter(|f| {
                    matches!(f.shape,
                GroundShape::Cone {depth_m: 0., slope: 0., extent_m} if extent_m > 0.)
                })
                .collect();
            assert_eq!(pools.len(), expected, "{id} {year}");
            for v in activity(scene).iter().filter(|v| v.id == id) {
                let Some(radius) = v.lake_radius_m else {
                    continue;
                };
                let pool = pools
                    .iter()
                    .find(|f| f.centre == [v.x as f32, v.z as f32])
                    .unwrap();
                let [x, z] = pool.centre;
                for sign in [-1., 1.] {
                    assert_eq!(
                        analytic(&features, v.x + sign * f64::from(radius * 0.96), v.z, 1060.),
                        1000.
                    );
                    assert_eq!(pool.height(x, z + sign as f32 * 350., 1080.), 1080.);
                }
                if matches!(id, "nyiragongo" | "kilauea") {
                    assert!(radius > 120.);
                }
            }
        }
    }

    #[test]
    fn volcano_chain_across_a_region_boundary_agrees() {
        // One region holds Laki's fissure near its east edge, another at its
        // centre. Every cone's centre, rim and the saddle to its neighbour
        // reads the same from both.
        let v = VENTS.iter().find(|v| v.site.id == "laki").unwrap();
        let bed = |_| Some(650.);
        let near_edge = spec(v.frame.local_to_dir(-140_000., 0.), 97.);
        let centred = spec(v.frame.center, 97.);
        let (a, b) = (
            ground_features(near_edge, bed),
            ground_features(centred, bed),
        );
        assert_eq!(a.len(), b.len());
        let mut worst = 0_f32;
        for chain in &v.site.vent_chains {
            let vents: Vec<_> = chain.vents().collect();
            for (i, [x, z]) in vents.iter().copied().enumerate() {
                let next = vents.get(i + 1).copied().unwrap_or([x, z]);
                for [u, w] in [
                    [x, z],
                    [x + chain.radius_m, z],
                    [(x + next[0]) / 2., (z + next[1]) / 2.],
                ] {
                    let dir = v.frame.local_to_dir(u, w);
                    let (ax, az) = near_edge.frame().dir_to_local(dir).unwrap();
                    let (bx, bz) = centred.frame().dir_to_local(dir).unwrap();
                    assert!(ax.abs().max(az.abs()) > 120_000.);
                    let d = (analytic(&a, ax, az, 650.) - analytic(&b, bx, bz, 650.)).abs();
                    worst = worst.max(d);
                }
            }
        }
        // f32 region coordinates near the edge resolve about 8 mm.
        assert!(worst < 0.05, "worst disagreement {worst} m");
    }

    #[test]
    fn volcano_crater_rows_keep_their_gaps() {
        // Each cone in a row keeps its own rim: the ground between two
        // neighbours dips below both, and each crater floor below its rim.
        for id in ["laki", "tolbachik", "puy-de-dome"] {
            let v = VENTS.iter().find(|v| v.site.id == id).unwrap();
            let craters = ground_features(spec(v.frame.center, 0.), |_| Some(650.));
            for chain in &v.site.vent_chains {
                let vents: Vec<_> = chain.vents().collect();
                let at = |[x, z]: [f64; 2]| analytic(&craters, x, z, 650.);
                for pair in vents.windows(2) {
                    let rim = |[x, z]: [f64; 2]| {
                        let (dx, dz) = (pair[1][0] - pair[0][0], pair[1][1] - pair[0][1]);
                        let len = dx.hypot(dz);
                        // The rim on the far side, away from the neighbour.
                        at([x - dx / len * chain.radius_m, z - dz / len * chain.radius_m])
                    };
                    let saddle = at([
                        (pair[0][0] + pair[1][0]) / 2.,
                        (pair[0][1] + pair[1][1]) / 2.,
                    ]);
                    assert!(at(pair[0]) < rim(pair[0]), "{id} floor");
                    assert!(
                        saddle < rim(pair[0]).min(at(pair[1]) + chain.depth_m as f32),
                        "{id}: saddle {saddle} m between cones at {:?}",
                        pair
                    );
                }
            }
        }
    }

    #[test]
    fn volcano_landform_lakes_never_stand_on_a_spike() {
        // A crater lake narrower than a few inner texels (293 m) is drawn by blending its
        // texel with the ground beside it, so that ground must stand near the lake's level.
        // Tongariro's Blue Lake once rose alone 640 m above a flattened massif, and its water
        // spread into the air around the cone (bug shot, 2026-12-08).
        let texel = crate::region::REGION_SIZE_M / f64::from(crate::region::REGION_RES - 1);
        for v in VENTS.iter() {
            for f in v.site.landforms.iter() {
                let Some(level) = f.lake_m else { continue };
                let age = YearsBp(f.until_years_ago.map_or(0., |u| u + 1.));
                for k in 0..16 {
                    let a = f64::from(k) * std::f64::consts::TAU / 16.;
                    let d = f.extent_m + texel;
                    let (x, z) = (f.center_m[0] + d * a.cos(), f.center_m[1] + d * a.sin());
                    if x.hypot(z) >= v.site.edifice() * 0.68 {
                        continue;
                    }
                    let h = profile(v, v.frame.local_to_dir(x, z), age, |_| 0., level)
                        .map_or(level, |s| s.height);
                    assert!(
                        h > level - 300.,
                        "{}: ground {h:.0} m a texel past a {level} m lake",
                        v.site.id
                    );
                }
            }
        }
    }

    #[test]
    fn volcano_calderas_keep_their_islands_and_dated_lakes() {
        let taal = sample(273070, 0., 0., 0.);
        assert!(taal.height > taal.lake.unwrap());
        let basin = sample(273070, 0., 3400., 0.);
        assert!(basin.height < basin.lake.unwrap());
        assert_eq!(sample(273083, 97., 0., 0.).lake, None);
        let first_lake = sample(273083, 35., 0., 0.);
        assert_eq!(first_lake.lake.unwrap() - first_lake.height, 15.);
        assert_eq!(sample(273083, 0., 0., 0.).lake, Some(830.));
        assert_eq!(sample(261090, 100000., 0., 0.).lake, None);
        assert_eq!(sample(261090, 50000., 0., 0.).lake, Some(905.));
        assert!(sample(264040, 500., 380., 0.).height > 3900.);
        assert!(sample(264040, 100., 0., 0.).height < 1800.);
        assert!(sample(332010, 0., 0., 0.).height < sample(332010, 100., 0., 0.).height);
        assert!(sample(263310, 0., 350., 0.).height > sample(263310, 0., 0., 0.).height);
    }

    #[test]
    fn volcano_shared_gvp_numbers_keep_both_sites_captions() {
        let mut sites: Vec<Site> =
            serde_json::from_str(include_str!("../../../../data/volcanoes/volcanoes.json"))
                .unwrap();
        let surtsey = sites.iter_mut().find(|s| s.id == "surtsey").unwrap();
        let mut eldfell: Site = serde_json::from_value(serde_json::json!({
            "id":"eldfell","name":"Eldfell","gvp":372010,"lat":63.43,"lon":-20.25,
            "radius_m":1000,"base_m":0,"states":[],"sources":[]
        }))
        .unwrap();
        eldfell.events.push(Eruption {
            id: "eldfell-1973".into(),
            years_ago: 53,
            changes_land: true,
            text: "formed".into(),
        });
        assert_eq!(surtsey.gvp, eldfell.gvp);
        let ids: Vec<_> = [&*surtsey, &eldfell]
            .into_iter()
            .flat_map(|s| visible_events(s, YearsBp(35.), YearsBp(97.)))
            .map(|e| e.0)
            .collect();
        assert_eq!(ids, ["surtsey", "eldfell"]);
        assert_eq!(
            eruptions(vent(283030).frame.center, YearsBp(250.), YearsBp(500.)).count(),
            0
        );
    }

    #[test]
    fn volcano_visible_events_are_queued_at_exactly_one_stop() {
        let catalog = crate::deep_time::StopCatalog::shipped();
        for v in VENTS.iter() {
            let seen: Vec<_> = catalog
                .stops()
                .iter()
                .flat_map(|stop| eruptions(v.frame.center, stop.age, catalog.next(stop.age)))
                .filter(|e| e.0 == v.site.id)
                .collect();
            let stops_with_events = catalog
                .stops()
                .iter()
                .filter(|stop| {
                    let older = catalog.next(stop.age).0;
                    v.site.events.iter().any(|e| {
                        e.changes_land && (stop.age.0..older).contains(&f64::from(e.years_ago))
                    })
                })
                .count();
            assert_eq!(seen.len(), stops_with_events, "{}", v.site.name);
            for e in &v.site.events {
                assert_eq!(
                    seen.iter().filter(|row| row.2.contains(&e.text)).count(),
                    usize::from(e.changes_land),
                    "{}",
                    e.id
                );
            }
        }
    }

    #[test]
    fn volcano_plug_wall_fades_out_without_a_step() {
        // Shiprock's column: the wall's fade ends past the usual 400 m margin.
        let plug = GroundFeature {
            centre: [0., 0.],
            half_span_m: 112.,
            elevation_m: 1980.,
            shape: GroundShape::Plug {
                base_m: 1500.,
                extent_m: 412.,
            },
        };
        let mut last = plug.height(0., 0., 1520.);
        for step in 1..=1600 {
            let d = step as f32 * 0.5;
            let h = plug.height(d, 0., 1520.);
            assert!((h - last).abs() < 2., "step of {} m at {d} m", h - last);
            last = h;
        }
        assert_eq!(plug.height(672., 0., 1520.), 1520.);
        assert!(plug.near(0., 600., 0.));
    }

    #[test]
    fn volcano_one_caption_line_per_site_and_stop() {
        let pico = VENTS.iter().find(|v| v.site.id == "pico").unwrap();
        let rows: Vec<_> = eruptions(pico.frame.center, YearsBp(250.), YearsBp(500.)).collect();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].1, "pico-1718");
        assert!(rows[0].2.contains("1718") && rows[0].2.contains("1720"));
    }

    #[test]
    fn volcano_plymouth_is_buried_past_the_edifice() {
        let v = VENTS
            .iter()
            .find(|v| v.site.id == "soufriere-hills")
            .unwrap();
        let plymouth = geo_to_render(latlon_to_geo(16.7064, -62.2140));
        let today = profile(v, plymouth, YearsBp(0.), |_| 0., 20.).unwrap();
        assert!(today.buried && today.height == 20.);
        assert!(profile(v, plymouth, YearsBp(35.), |_| 0., 20.).is_none());
        // Land just past the edifice, outside the town, keeps the DEM.
        assert!(profile(v, v.frame.local_to_dir(4000., 0.), YearsBp(0.), |_| 0., 20.).is_none());
    }
}

#[test]
fn volcano_surface_age_separates_placement_from_plant_recovery() {
    for age in [0, 24, 25, 29, 30, 49, 50, 249, 250, 499, 500] {
        for wet in [false, true] {
            let material = Deposit::Lava.pack(age as f64, wet, false);
            assert_eq!(material.excluded(), age < 30);
            let effective = if wet { age * 2 } else { age };
            assert_eq!(
                material.plant_factor(),
                if effective < 50 {
                    0.
                } else if effective < 500 {
                    0.2
                } else {
                    1.
                }
            );
            assert!(Deposit::Ash.pack(age as f64, wet, true).excluded());
        }
    }
}

#[test]
fn volcano_schematic_ice_caps_follow_the_catalog() {
    let ice = |id: &str, years: u32, x: f64, z: f64| {
        let v = VENTS.iter().find(|v| v.site.id == id).unwrap();
        profile(
            v,
            v.frame.local_to_dir(x, z),
            YearsBp(years.into()),
            |_| 0.,
            1500.,
        )
        .is_some_and(|s| matches!(s.deposit, Some((Deposit::Ice, _))))
    };
    // Redoubt's crater breaches north (local -z): no ice in the notch.
    assert!(!ice("redoubt", 0, 0., -1500.));
    assert!(ice("redoubt", 0, 0., 1500.));
    assert!(ice("redoubt", 0, 1000., -1500.));
    // Mount Baker's Sherman Crater lies south of the summit.
    assert!(!ice("mount-baker", 0, 260., 810.));
    assert!(ice("mount-baker", 0, -260., -810.));
    // Ruiz shrinks across the recent stops and keeps a cap before 1929.
    assert!(!ice("nevado-del-ruiz", 0, 300., 0.));
    assert!(ice("nevado-del-ruiz", 0, 1500., 0.));
    assert!(!ice("nevado-del-ruiz", 0, 1700., 0.));
    assert!(ice("nevado-del-ruiz", 35, 1700., 0.));
    assert!(ice("nevado-del-ruiz", 97, 2200., 0.));
    assert!(ice("nevado-del-ruiz", 250, 2200., 0.));
    for v in VENTS.iter() {
        assert_eq!(
            v.site.runout,
            matches!(
                v.site.id.as_str(),
                "nevado-del-ruiz" | "tolbachik" | "bandai" | "novarupta-katmai"
            )
        );
    }
}

#[test]
fn volcano_kilimanjaro_ice_retreats_at_surveyed_stops() {
    let ice = |lon, lat, age| {
        let dir = geo_to_render(latlon_to_geo(lat, lon));
        matches!(
            stamp(dir, YearsBp(age), |_| 0., 4800.).unwrap().deposit,
            Some((Deposit::Ice, _))
        )
    };
    assert!(ice(37.349638, -3.057952, 0.));
    assert!(ice(37.339433, -3.061081, 35.));
    assert!(!ice(37.339433, -3.061081, 0.));
    assert!(ice(37.348244, -3.069212, 97.));
    assert!(!ice(37.348244, -3.069212, 35.));
    assert!(!ice(37.348244, -3.069212, 250.));
}

#[test]
fn volcano_active_ground_tracks_the_dated_vent_and_preserves_ice() {
    use super::grid::{Field, RegionGrid};
    for (lat, lon, age, active) in [
        (19.408, -155.283, 0., true),
        (19.408, -155.283, 97., false),
        (38.789, 15.213, 1000., true),
        (38.789, 15.213, 2000., false),
        (-1.52, 29.25, 97., true),
        (32.884, 131.104, 0., false),
    ] {
        let mut field = Field::dry(9, 2400., vec![500.; 81], vec![[0; 4]; 81]);
        let ice = Deposit::Ice.pack(0., false, false);
        field.volcanic[41] = ice;
        let mut grid = RegionGrid {
            spec: RegionSpec::new(geo_to_render(latlon_to_geo(lat, lon)), YearsBp(age), 7),
            inner: field.clone(),
            apron: field,
            boulders: Vec::new(),
        };
        mark_active_ground(&mut grid);
        assert_eq!(grid.volcanic_at(0., 0.).excluded(), active);
        assert_eq!(grid.volcanic_at(300., 0.), ice);
        assert!(!grid.volcanic_at(1200., 0.).excluded());
    }
}

#[test]
fn volcano_activity_needs_most_of_the_decade_inside_the_region() {
    let has = |id: &str, age, kind| {
        let v = VENTS.iter().find(|v| v.site.id == id).unwrap();
        activity(RegionSpec::new(v.frame.center, YearsBp(age), 7))
            .iter()
            .any(|a| a.id == id && a.kind == kind)
    };
    assert!(has("stromboli", 97., ActivityKind::Plume));
    assert!(!has("kilauea", 97., ActivityKind::LavaLake));
    assert!(has("erebus", 35., ActivityKind::LavaLake));
    assert!(!has("erebus", 97., ActivityKind::LavaLake));
    // The lake drained in 2021 and refilled: both spells count.
    assert!(has("nyiragongo", 0., ActivityKind::LavaLake));
    assert!(has("nyiragongo", 97., ActivityKind::LavaLake));
    assert!(!has("nyiragongo", 35., ActivityKind::LavaLake));
    // Halemaʻumaʻu: 2016–18 and 2020–25 make seven of the last ten years.
    assert!(has("kilauea", 0., ActivityKind::Plume));
    assert!(has("masaya", 0., ActivityKind::LavaLake));
    // Ambrym's lakes ended in 2018: two of the last ten years.
    assert!(!has("ambrym", 0., ActivityKind::LavaLake));
    assert!(has("popocatepetl", 0., ActivityKind::Plume));
    assert!(has("santa-maria", 97., ActivityKind::Plume));
    let remote = RegionSpec::new(geo_to_render(latlon_to_geo(0., 0.)), YearsBp(0.), 7);
    assert!(activity(remote).is_empty());
}

#[test]
fn volcano_only_authorized_shores_change_and_restore() {
    let v = VENTS.iter().find(|v| v.site.id == "eldfell").unwrap();
    let probe = |x, z, years| profile(v, v.frame.local_to_dir(x, z), YearsBp(years), |_| 0., -60.);
    assert!(probe(-1200., 0., 0.).is_none());
    let harbour = |age| {
        let h = probe(525., -850., age).unwrap();
        (h.height, h.sea)
    };
    assert_eq!(harbour(97.), (-18., Some(true)));
    assert_eq!(harbour(35.), (36., Some(false)));
    assert_eq!(harbour(97.), (-18., Some(true)));
}

#[cfg(test)]
mod composites {
    use super::*;
    fn at(id: &str, bp: f64, x: f64, z: f64) -> Stamp {
        let v = VENTS.iter().find(|v| v.site.id == id).unwrap();
        profile(v, v.frame.local_to_dir(x, z), YearsBp(bp), |_| 0., 1300.).unwrap()
    }

    #[test]
    fn batur_has_two_rims_a_lake_and_a_dry_cone() {
        let b = |x, z| at("batur", 0., x, z);
        assert!(b(220., 0.).height > 1700.);
        assert!((b(0., 0.).height - 1622.).abs() < 0.01);
        assert!(b(0., 0.).lake.is_none());
        assert!(b(0., 6800.).height > b(0., 5450.).height);
        assert!(b(0., 4250.).height > b(0., 3100.).height);
        let floor = b(2200., 1000.);
        assert_eq!(floor.lake, Some(1031.));
        assert!(floor.height < 1031.);
    }

    #[test]
    fn rinjani_before_1257_is_a_peak() {
        assert!(at("rinjani", 1000., 0., 0.).height > 3900.);
        assert_eq!(at("rinjani", 500., 0., 0.).lake, Some(2008.));
        assert!(at("rinjani", 35., 1200., -650.).height > at("rinjani", 97., 1200., -650.).height);
        assert!(at("rinjani", 0., 1800., -450.).height > at("rinjani", 35., 1800., -450.).height);
    }

    #[test]
    fn paektu_before_946() {
        assert!(at("paektu", 1500., 0., 0.).lake.is_none());
        assert_eq!(at("paektu", 1000., 0., 0.).lake, Some(2189.));
    }
}

#[test]
fn volcano_laki_absent_in_1776_present_in_1929() {
    let v = VENTS.iter().find(|v| v.site.id == "laki").unwrap();
    let chain = |age| {
        ground_features(RegionSpec::new(v.frame.center, YearsBp(age), 7), |_| {
            Some(650.)
        })
    };
    let prior = chain(250.);
    let after = chain(97.);
    assert!(after.len() >= prior.len() + 100);
    for vent in after
        .iter()
        .filter(|c| matches!(c.shape, GroundShape::Cone { extent_m, .. } if extent_m > 0.))
    {
        let [x, z] = vent.centre;
        let r = vent.half_span_m;
        assert!(vent.height(x + r, z, 650.) > vent.height(x, z, 650.));
        let GroundShape::Cone { extent_m, .. } = vent.shape else {
            unreachable!()
        };
        assert_eq!(vent.height(x + extent_m + 1., z, 650.), 650.);
    }
}

#[test]
fn volcano_younger_flows_layer_over_older() {
    let v = VENTS
        .iter()
        .find(|v| v.site.id == "piton-de-la-fournaise")
        .unwrap();
    let p = |age| {
        profile(
            v,
            v.frame.local_to_dir(5500., 1450.),
            YearsBp(age),
            |_| 0.,
            800.,
        )
        .unwrap()
    };
    assert!(p(0.).height > p(35.).height);
    assert_eq!(p(0.).deposit.unwrap().1, 19.);
    assert!(p(97.).deposit.is_none());
}

#[test]
fn volcano_novarupta_and_katmai_change_at_separate_places() {
    let v = VENTS
        .iter()
        .find(|v| v.site.id == "novarupta-katmai")
        .unwrap();
    let sample =
        |x, z, age| profile(v, v.frame.local_to_dir(x, z), YearsBp(age), |_| 0., 1300.).unwrap();
    assert!(sample(0., 0., 97.).height > sample(0., 0., 250.).height);
    assert!(sample(10500., -1000., 97.).height < sample(10500., -1000., 250.).height);
    for (age, level) in [
        (250., None),
        (97., Some(1030.)),
        (35., Some(1255.)),
        (0., Some(1280.)),
    ] {
        assert_eq!(sample(10500., -1000., age).lake, level);
    }
}

#[test]
fn volcano_bandai_loses_its_north_flank_and_gains_lakes() {
    let v = VENTS.iter().find(|v| v.site.id == "bandai").unwrap();
    let p =
        |x, z, age| profile(v, v.frame.local_to_dir(x, z), YearsBp(age), |_| 0., 1400.).unwrap();
    assert!(p(0., -1080., 97.).height + 200. < p(0., -1080., 250.).height);
    for (x, z) in [(-1800., -8700.), (1900., -7900.), (5300., -5700.)] {
        assert!(p(x, z, 250.).lake.is_none());
        assert!(p(x, z, 97.).lake.is_some());
    }
}

#[test]
fn volcano_deception_is_open_to_the_sea_through_its_entrance() {
    let v = VENTS
        .iter()
        .find(|v| v.site.id == "deception-island")
        .unwrap();
    let at = |lat: f64, lon: f64, age| {
        let dir = geo_to_render(latlon_to_geo(lat, lon));
        profile(v, dir, YearsBp(age), |_| 0., -160.).unwrap()
    };
    // Port Foster's centre, Neptune's Bellows between the SCAR coast's two
    // arms, then the open sea to the south-east.
    let route = [
        (-62.96, -60.638),
        (-62.9923, -60.5735),
        (-62.9949, -60.5634),
        (-63.0, -60.545),
    ];
    for leg in route.windows(2) {
        let [(a, b), (c, d)] = [leg[0], leg[1]];
        for k in 0..=40 {
            let t = f64::from(k) / 40.;
            let s = at(a + (c - a) * t, b + (d - b) * t, 0.);
            assert_eq!(
                s.sea,
                Some(true),
                "land at step {k} of {leg:?}: {}",
                s.height
            );
        }
    }
    // The arms either side of the entrance stand above the sea.
    assert_eq!(at(-62.9921, -60.5609, 0.).sea, Some(false));
    assert_eq!(at(-62.99839, -60.56637, 0.).sea, Some(false));
    // Port Foster is a deep flooded caldera; Mount Pond's block stands high.
    assert!((at(-62.96, -60.638, 0.).height + 160.).abs() < 1.);
    assert!(at(-62.93, -60.56, 0.).height > 400.);
    // The 1967–70 eruptions built land in Telefon Bay.
    assert_eq!(at(-62.9263, -60.6795, 97.).sea, Some(true));
    assert_eq!(at(-62.9263, -60.6795, 35.).sea, Some(false));
}

#[test]
fn volcano_deception_fades_into_the_survey_past_its_coast() {
    let v = VENTS
        .iter()
        .find(|v| v.site.id == "deception-island")
        .unwrap();
    // West of the island the sea bed meets the DEM without a step.
    let height = |lon: f64| {
        let dir = geo_to_render(latlon_to_geo(-62.96, lon));
        profile(v, dir, YearsBp(0.), |_| 0., -300.).map(|s| s.height)
    };
    let mut last = height(-60.76).unwrap();
    for k in 1..=200 {
        let lon = -60.76 - f64::from(k) * 0.0006;
        let Some(h) = height(lon) else {
            assert!((last + 300.).abs() < 0.5, "step to the DEM from {last}");
            return;
        };
        assert!((h - last).abs() < 20., "{lon}: {last} then {h}");
        last = h;
    }
    panic!("the stamp never handed back to the DEM");
}

#[test]
fn volcano_a_collapse_facing_east_differs_from_west() {
    let scar = |bearing_deg| Collapse {
        bearing_deg,
        half_width_m: 1000.,
        runout_m: 2600.,
        floor_m: 1400.,
        grade: 0.1,
    };
    assert_eq!(scar(90.).cut(900., 0., 2100.), 1310.);
    assert_eq!(scar(270.).cut(900., 0., 2100.), 2100.);
    assert_eq!(scar(90.).cut(3200., 0., 2100.), 2100.);
}

#[test]
fn volcano_second_tier_changes_at_the_documented_stops() {
    for (id, x, z, older, younger) in [
        ("capelinhos", 0., 0., 97., 35.),
        ("nishinoshima", 650., 0., 35., 0.),
        ("rabaul", -2900., 1300., 250., 97.),
        ("unzen", 0., 0., 35., 0.),
        ("bezymianny", 0., 0., 35., 0.),
        ("santa-maria", -1700., 1900., 250., 97.),
        ("anak-ranakah", 0., 0., 97., 35.),
        ("tolbachik", 2200., 6700., 35., 0.),
        ("arenal", -1600., 0., 97., 35.),
        ("nevado-del-ruiz", 48000., -7400., 97., 35.),
    ] {
        let v = VENTS.iter().find(|v| v.site.id == id).unwrap();
        let p = |age| profile(v, v.frame.local_to_dir(x, z), YearsBp(age), |_| 0., 1300.).unwrap();
        assert!((p(older).height - p(younger).height).abs() > 1., "{id}");
        if id == "nevado-del-ruiz" {
            assert!(!p(older).buried && p(younger).buried);
        }
    }
}

#[test]
fn volcano_third_tier_stop_pairs() {
    let sample = |id: &str, age, x, z| {
        let v = VENTS.iter().find(|v| v.site.id == id).unwrap();
        profile(v, v.frame.local_to_dir(x, z), YearsBp(age), |_| 0., 1650.).unwrap()
    };
    assert_eq!(sample("quilotoa", 1000., 0., 0.).lake, None);
    assert_eq!(sample("quilotoa", 500., 0., 0.).lake, Some(3500.));
    assert!(!sample("fogo", 35., -1771., -2212.).buried);
    assert!(sample("fogo", 0., -1771., -2212.).buried);
    assert!(sample("pico", 250., -1300., -2700.).deposit.is_some());
    assert!(sample("pico", 500., -1300., -2700.).deposit.is_none());
    assert_eq!(sample("maug", 0., 0., 0.).sea, Some(true));
    assert_eq!(sample("maug", 0., 1100., 0.).sea, Some(false));
    for x in [-570., 0., 470.] {
        assert!(sample("kelimutu", 0., x, 0.).lake.is_some());
    }
}

#[test]
fn volcano_plugs_and_dikes_retain_subgrid_relief() {
    for (id, expected) in [("devils-tower", 1558.), ("shiprock", 2188.)] {
        let v = VENTS.iter().find(|v| v.site.id == id).unwrap();
        let shapes = ground_features(RegionSpec::new(v.frame.center, YearsBp(0.), 7), |dir| {
            profile(v, dir, YearsBp(0.), |_| 0., 1500.).map(|s| s.height)
        });
        let read = |x, z| shapes.iter().fold(1500., |h, s| s.height(x, z, h));
        assert!((read(0., 0.) - expected).abs() < 0.5);
        if id == "shiprock" {
            assert!(read(0., 2700.) > read(85., 2700.) + 20.);
            assert_eq!(read(0., 5000.), 1500.);
        } else {
            assert_eq!(read(70., 0.), expected);
            assert!(read(140., 0.) < 1310.);
        }
    }
}

#[test]
fn volcano_colours_follow_the_dated_lakes() {
    let center = VENTS
        .iter()
        .find(|v| v.site.id == "kelimutu")
        .unwrap()
        .frame
        .center;
    let palette = |age| lake_colours(RegionSpec::new(center, YearsBp(age), 7)).rows;
    assert_ne!(palette(0.)[1], palette(35.)[1]);
    assert_ne!(palette(0.)[1], palette(0.)[3]);
    assert_ne!(palette(0.)[3], palette(0.)[5]);
    assert_eq!(palette(97.), [[0.; 4]; 8]);
}

#[test]
fn volcano_laki_subtracts_the_survey_once_at_both_stops() {
    let v = VENTS.iter().find(|v| v.site.id == "laki").unwrap();
    let at = |age| {
        profile(
            v,
            v.frame.local_to_dir(-11100., 21300.),
            YearsBp(age),
            |_| 0.,
            612.,
        )
        .unwrap()
    };
    let before = at(250.);
    let after = at(97.);
    assert!((before.height - 600.).abs() < 0.5, "{}", before.height);
    assert!((after.height - before.height - 12.).abs() < 0.001);
    assert!(before.deposit.is_none());
}

/// The mapped dikes and plugs stand on a region's own axes and ground, wherever in the
/// region their volcano lies, and leave one that no part of them reaches.
#[test]
fn dikes_and_plugs_stand_in_the_regions_frame() {
    let (mut dikes, mut plugs) = (0, 0);
    let stands = |f: &basin::Landform| matches!(f.kind, basin::Shape::Dike | basin::Shape::Column);
    for v in VENTS.iter() {
        for form in &v.site.landforms {
            if !stands(form) {
                continue;
            }
            let age = YearsBp(form.until_years_ago.unwrap_or(0.0) + 1.0).0;
            if !form.active(YearsBp(age)) || v.state(YearsBp(age)).is_none() {
                continue;
            }
            let [u, w] = form.center_m;
            let at = v.frame.local_to_dir(u, w);
            // The ground: 1,000 m at the form's middle, rising 1 m in 10 east of it there.
            let ground = |dir: RenderDir| {
                let (x, _) = v.frame.dir_to_local(dir)?;
                Some(1_000.0 + (x - u) / 10.0)
            };
            let near = |east: f64, south: f64| {
                let spec =
                    RegionSpec::new(v.frame.local_to_dir(u - east, w - south), YearsBp(age), 7);
                let basis = spec.frame().basis();
                let (x, z) = basis.dir_to_local(at).unwrap();
                let found = ground_features(spec, ground).into_iter().find(|g| {
                    matches!(g.shape, GroundShape::Dike { .. } | GroundShape::Plug { .. })
                        && (f64::from(g.centre[0]) - x).hypot(f64::from(g.centre[1]) - z) < 0.1
                });
                (basis, found)
            };
            for (east, south) in [(0.0, 0.0), (120_000.0, -90_000.0)] {
                let (basis, found) = near(east, south);
                let g = found.expect("in the region");
                assert!((g.elevation_m - 1_000.0).abs() < 0.1, "{g:?}");
                match g.shape {
                    GroundShape::Dike { axis, half_width_m } => {
                        assert_eq!(f64::from(g.half_span_m), form.extent_m);
                        assert_eq!(f64::from(half_width_m), form.radius_m);
                        // A kilometre along its bearing from the middle.
                        let (s, c) = form.bearing_deg.to_radians().sin_cos();
                        let far = v.frame.local_to_dir(u + 1_000.0 * s, w - 1_000.0 * c);
                        let (a, b) = basis.dir_to_local(far).unwrap();
                        let (a, b) = (a - f64::from(g.centre[0]), b - f64::from(g.centre[1]));
                        let len = a.hypot(b);
                        let off =
                            (f64::from(axis[0]) - a / len).hypot(f64::from(axis[1]) - b / len);
                        assert!(off < 1e-3, "{axis:?} for {a} {b}");
                        dikes += 1;
                    }
                    GroundShape::Plug { base_m, extent_m } => {
                        assert_eq!(f64::from(extent_m), form.extent_m);
                        let want = 1_000.0 + form.extent_m / 10.0;
                        assert!((f64::from(base_m) - want).abs() < 0.1, "{base_m}");
                        plugs += 1;
                    }
                    _ => unreachable!(),
                }
            }
            let half = crate::region::REGION_SIZE_M / 2.0;
            assert!(near(half + form.extent_m + 300.0, 0.0).1.is_some());
            assert!(near(0.0, half + form.extent_m + 1_500.0).1.is_none());
        }
    }
    assert!(dikes >= 2 && plugs >= 2, "{dikes} {plugs}");
    // A volcano's other landforms (lakes, flows, islands) are not taken for either.
    for v in VENTS.iter() {
        let spec = RegionSpec::new(v.frame.local_to_dir(0.0, 0.0), YearsBp(0.0), 7);
        let basis = spec.frame().basis();
        let forms = VENTS
            .iter()
            .flat_map(|v| v.site.landforms.iter().map(move |f| (v, f)));
        let mapped: Vec<(f64, f64)> = forms
            .filter(|(_, f)| stands(f))
            .filter_map(|(v, f)| {
                let [u, w] = f.center_m;
                basis.dir_to_local(v.frame.local_to_dir(u, w))
            })
            .collect();
        for g in ground_features(spec, |_| Some(0.0)) {
            if !matches!(g.shape, GroundShape::Dike { .. } | GroundShape::Plug { .. }) {
                continue;
            }
            let [x, z] = g.centre.map(f64::from);
            assert!(
                mapped.iter().any(|p| (x - p.0).hypot(z - p.1) < 0.1),
                "{}: {g:?}",
                v.site.name
            );
        }
    }
}

//! Dated, region-scale volcanic landforms. Positions and dimensions are in the
//! era frame, metres above modern sea level. Only the recent terrain is edited.
mod basin;
mod features;
mod relief;
use super::frame::{EARTH_RADIUS_M, RegionFrame};
use super::grid::RegionSpec;
use crate::deep_time::YearsBp;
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
        let cut = ramp(0., 600., along)
            * (1. - ramp(self.half_width_m * (360. / 970.), self.half_width_m, across));
        let run = 1. - ramp(self.runout_m, self.runout_m + 400., along);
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

#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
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
    from: i32,
    to: i32,
    /// Ash-grey rather than steam-white (D5).
    #[serde(default)]
    ash: bool,
    source: String,
    lat: Option<f64>,
    lon: Option<f64>,
}

pub struct ActiveVent {
    pub id: &'static str,
    pub kind: ActivityKind,
    pub ash: bool,
    pub x: f64,
    pub z: f64,
    pub radius: f32,
}

/// Years of the decade round a stop that the activity must fill (owner,
/// 2026-12-08: active for most of the decade, so short gaps don't hide it).
const ACTIVE_YEARS: f64 = 6.;

/// The decade centred on the stop; Present looks back ten years. Records of
/// one kind at one vent add up, so a lake that drained and refilled counts
/// both spells.
pub fn activity(spec: RegionSpec) -> Vec<ActiveVent> {
    let end = (2026. - spec.snapshot.0 + 5.).min(2026.);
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
            let years: f64 = vent
                .site
                .activity
                .iter()
                .filter(|o| same(o))
                .map(|o| (f64::from(o.to).min(end) - f64::from(o.from).max(end - 10.)).max(0.))
                .sum();
            if years < ACTIVE_YEARS {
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
                });
            }
        }
    }
    active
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

fn ramp(lo: f64, hi: f64, x: f64) -> f64 {
    let t = ((x - lo) / (hi - lo)).clamp(0., 1.);
    t * t * (3. - 2. * t)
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

/// Low three bits of the surface byte shared with terrain.wesl.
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
    pub(crate) fn pack(self, years: f64, wet: bool, buried: bool) -> VolcanicSurface {
        let recovery = if wet { years * 2. } else { years };
        let stage = if recovery < 50. {
            0
        } else if recovery < 500. {
            1
        } else {
            2
        };
        let excluded = buried || years < 30. || matches!(self, Self::Ice);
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

pub(crate) struct Stamp {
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
pub(crate) fn stamp(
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
        // Past the edifice only a dated deposit changes the ground, and it
        // keeps the DEM's height: the survey already holds today's deposit.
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
        return (stamp.deposit.is_some() || stamp.buried).then_some(stamp);
    }
    let d = if let Some(aspect) = s.aspect {
        let (sin, cos) = s.bearing_deg.unwrap_or(0.).to_radians().sin_cos();
        (x * sin - z * cos).hypot((x * cos + z * sin) * aspect)
    } else {
        r
    };
    let extent = s.extent_m.unwrap_or(base);
    let flank = ((d - s.radius_m) / (extent - s.radius_m)).clamp(0., 1.);
    let gradient = match s.form {
        Form::Shield => flank * flank,
        Form::Dome => 1. - (1. - flank * flank).sqrt(),
        _ => flank,
    };
    let mut h = s.rim_m + (v.site.base_m - s.rim_m) * gradient;
    if d < s.radius_m {
        let t = d / s.radius_m;
        let wall = if matches!(s.form, Form::Caldera | Form::Plateau) {
            ramp(0.60, 1., t)
        } else {
            ramp(0.32, 1., t)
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
        let cut = ramp(0., 600., -z) * (1. - ramp(360., 970., x.abs()));
        h -= cut * (h - (s.rim_m - s.depth_m - 0.11 * (-z).max(0.))).max(0.);
    }
    // Resurgent islands and nested cones rise from the basin floor.
    if let (Some(radius), Some(top)) = (s.island_radius_m, s.island_m)
        && r < radius
    {
        let rim = s.inner_radius_m.unwrap_or(0.);
        let t = ((r - rim) / (radius - rim)).clamp(0., 1.);
        h = top + (h - top) * t;
        if r < rim {
            h -= s.inner_depth_m.unwrap_or(0.) * (1. - ramp(0.32, 1., r / rim));
        }
    }
    let mut lake = s.lake_m.filter(|_| d <= s.radius_m);
    if !v.site.landforms.is_empty() {
        (h, lake) = basin::apply(&v.site.landforms, age, x, z, h);
    }
    let mut coast = v.site.coast.is_some();
    match v.site.coast {
        Some(Coast::Mapped) => {
            // The DEM already carries the displacement added to `h` below.
            h = features::shore(&v.site, dir, age, h, original - shift)?;
        }
        Some(Coast::Pair) => {
            // The two remnants flank a vent joined by the 2015 cone.
            let radius = if age.0 <= 4. { 350. } else { 950. };
            for side in [-1., 1.] {
                let ridge = (x - side * 1150.).hypot(z + side * 780.);
                h = h.max(114. - 220. * ridge / radius);
            }
        }
        Some(Coast::Isthmus) => {
            // The 1914 lava crossed the strait east of Sakurajima.
            let neck = ramp(3100., 4100., x) * (1. - ramp(550., 1450., (z - 1050.).abs()));
            if neck > 0. {
                let target = if age.0 <= 112. {
                    h.max(24.)
                } else {
                    h.min(-28.)
                };
                h += (target - h) * neck;
            } else {
                coast = false;
            }
        }
        _ => {}
    }
    if !coast && original <= 0. {
        return None;
    }
    let blend = ramp(0.68, 1., r / base);
    let target = if s.form == Form::Plateau {
        // Keep Yellowstone's surveyed lake and resurgent relief.
        original + (h + shift - original) * 0.18
    } else {
        h + shift
    };
    let height = if v.site.coast == Some(Coast::Mapped) {
        // These coastal reconstructions supply an absolute local reference bed.
        relief::reconstruct(original, original, target, 1.)
    } else {
        target * (1. - blend) + original * blend
    };
    let height = if coast || (s.lake_m.is_some() && d <= s.radius_m) {
        height
    } else {
        height.max(1.)
    };
    let mut stamp = Stamp {
        buried: false,
        height,
        sea: coast.then_some(height < 0.),
        lake: lake.map(|l| l + shift),
        deposit: if v
            .site
            .ice
            .iter()
            .find(|c| age.0 <= c.through_years_ago)
            .is_some_and(|c| c.covers(dir, age, x, z))
        {
            Some((Deposit::Ice, 0.))
        } else if r < extent * 0.58 && height > 0. {
            let years = s.through_years_ago - age.0;
            match s.form {
                Form::Cinder => Some((Deposit::Ash, years)),
                Form::Collapse if z < 0. => Some((Deposit::Avalanche, years)),
                _ => None,
            }
        } else {
            None
        },
        small_crater: s.small() && r < 900.,
        owns_water: coast || (r <= base * 0.68 && s.form != Form::Plateau),
    };
    // A long runout envelope must not replace the surrounding valley with the
    // edifice base. Preserve existing sites' legacy blend width.
    if v.site.runout {
        let outer = extent.max(
            v.site
                .landforms
                .iter()
                .filter(|f| f.active(age))
                .map(|f| f.center_m[0].hypot(f.center_m[1]) + f.extent_m)
                .fold(0., f64::max),
        );
        let weight = 1. - ramp(outer, outer + 400., r);
        stamp.height = original + (stamp.height - original) * weight;
        stamp.owns_water &= weight > 0.;
        if weight == 0. {
            stamp.lake = None;
        }
    }
    if s.form == Form::Terrain {
        let survey_age =
            2026. - f64::from(v.site.survey_year.expect("terrain deposit source epoch"));
        let grid = v.survey.get_or_init(|| {
            relief::Survey::new(v.site.lat, v.site.radius_m, |u, w| {
                features::survey_delta(&v.site, v.frame.local_to_dir(u, w), survey_age)
            })
        });
        // Leave the correction active even at stops before the eruption.
        // The ordinary feature pass below adds the requested signed layers once.
        stamp.height =
            relief::reconstruct(original, grid.at(x, z), 0., 1. - ramp(0.95, 1., r / base)).max(1.);
        stamp.owns_water = false;
    }
    features::deposits(&v.site, dir, age, &mut stamp);
    Some(stamp)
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

/// Fine crater parameters for the CPU and WESL ground readers.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Crater {
    pub center_radius_rim: [f32; 4],
    pub depth_slope: [f32; 4],
}

/// The kind code of a landmark pad (landmark plan D4, Task 3) in [`Crater::depth_slope`]`[3]`.
pub const PAD_KIND: f32 = -3.;
/// The kind code of a relief knob ([`Crater::knob`]) in [`Crater::depth_slope`]`[3]`.
pub const KNOB_KIND: f32 = -4.;
/// The kind code of a gorge segment ([`Crater::gorge`]) in [`Crater::depth_slope`]`[3]`.
pub const GORGE_KIND: f32 = -5.;
/// The kind code of a gorge's water ([`Crater::gorge_water`]) in [`Crater::depth_slope`]`[3]`.
pub const GORGE_WATER_KIND: f32 = -6.;
/// How far (m) above its floor a gorge segment's walls reach before it lets the ground be:
/// deeper than the canyons the game cuts are drawn over the land round them.
pub const GORGE_RELIEF_M: f32 = 600.;
/// A gorge's walls' slope (m up per m out): about 51 degrees, the mean of Black Canyon's walls
/// below the Hoover Dam's crest (180 m up over 140 m out from the river's edge, 2026-12-11
/// Copernicus GLO-30 survey). One slope for every gorge, so a segment's record has room for
/// its floor's grade.
pub const GORGE_WALL_SLOPE: f32 = 1.25;
/// A gorge's water runs where its level falls more than this (m per m) along it, and stands
/// (a lake) where it falls less.
pub const GORGE_RUNNING_GRADE: f32 = 1e-5;

/// How fast (m/s) a gorge's water runs down a level falling `grade` (m per m): none on a lake;
/// on a river about 0.8 m/s plus 60 times the grade's root (about 2.1 m/s on the Colorado's
/// 0.5 m per km through Black Canyon before the dams), up to 7 m/s, white water, down a chute.
pub fn gorge_flow_mps(grade: f32) -> f32 {
    if grade <= GORGE_RUNNING_GRADE {
        return 0.;
    }
    (0.8 + 60. * grade.sqrt()).min(7.)
}

impl Crater {
    /// A landmark's pad (landmark plan D4): the rectangle `half` metres either side of `centre`
    /// along its length axis (turned `yaw` radians from the region's `+x` toward `+z`) and
    /// across it, flat at `height`, blending into the land over `shoulder` metres outside it.
    /// Rides in the same records, bins and shader loop as the craters, so the CPU ground and
    /// the drawn mesh agree on it.
    pub fn pad(centre: [f32; 2], half: [f32; 2], yaw: f32, height: f32, shoulder: f32) -> Crater {
        Crater {
            center_radius_rim: [centre[0], centre[1], half[0], height],
            depth_slope: [yaw, shoulder.max(1.), half[1], PAD_KIND],
        }
    }

    /// A rounded knob of rock (a landmark's relief, [`crate::landmarks::table::Relief`]): the
    /// ground rises toward `top` metres, reached at `centre`, by the weight `(1 − (d/r)²)²` out
    /// to `radius`. It only ever raises the ground, so neighbouring knobs overlap into a ridge
    /// and the land beyond the radius is untouched. Read with the craters (not the pads), so the
    /// light sees it.
    pub fn knob(centre: [f32; 2], radius: f32, top: f32) -> Crater {
        Crater {
            center_radius_rim: [centre[0], centre[1], radius, top],
            depth_slope: [0., 0., 0., KNOB_KIND],
        }
    }

    /// One straight piece of a gorge cut into the ground (a dam's canyon, which the terrain
    /// grid's texels are too coarse to hold): from `a` to `b`, the ground is lowered to the
    /// floor, `floor[0]` m at `a` and `floor[1]` m at `b` (linear between), within `floor_half`
    /// metres of the segment, and rises from there at [`GORGE_WALL_SLOPE`] until it meets the
    /// land. It only ever lowers the ground, so the pieces of one gorge, sharing their ends'
    /// floors, overlap into one continuous canyon. Read with the craters (not the pads), so the
    /// light sees its walls.
    pub fn gorge(a: [f32; 2], b: [f32; 2], floor: [f32; 2], floor_half: f32) -> Crater {
        Self::segment(a, b, floor, floor_half.max(0.), GORGE_KIND)
    }

    /// The water in a gorge segment ([`Crater::gorge`], same `a` and `b`): within `half` m of
    /// the segment the water stands at `level[0]` m at `a` to `level[1]` m at `b` (linear
    /// between), over whatever ground is drawn there, in place of the fields' water, which the
    /// texels drew over the land before the gorge was cut. Running water where the level falls
    /// downstream (toward `b`), standing water where it is level. It leaves the ground alone.
    pub fn gorge_water(a: [f32; 2], b: [f32; 2], level: [f32; 2], half: f32) -> Crater {
        Self::segment(a, b, level, half.max(0.), GORGE_WATER_KIND)
    }

    /// `[mid x, mid z, half length, value at the middle]`, `[yaw, half width, grade, kind]`.
    fn segment(a: [f32; 2], b: [f32; 2], value: [f32; 2], half: f32, kind: f32) -> Crater {
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let r = (dx.hypot(dz) / 2.).max(1.);
        Crater {
            center_radius_rim: [
                (a[0] + b[0]) / 2.,
                (a[1] + b[1]) / 2.,
                r,
                (value[0] + value[1]) / 2.,
            ],
            depth_slope: [dz.atan2(dx), half, (value[1] - value[0]) / (2. * r), kind],
        }
    }

    /// For a gorge segment or its water: how far (m) `(x, z)` lies out from the segment, and the
    /// floor or level there (the value at the nearest point of the segment).
    pub fn along_segment(&self, x: f32, z: f32) -> (f32, f32) {
        let [cx, cz, r, mid] = self.center_radius_rim;
        let [yaw, _, grade, _] = self.depth_slope;
        let (sin, cos) = yaw.sin_cos();
        let (dx, dz) = (x - cx, z - cz);
        let along = (dx * cos + dz * sin).clamp(-r, r);
        let out = (dx - cos * along).hypot(dz - sin * along);
        (out, mid + grade * along)
    }

    /// The gorge water at `(x, z)` among `records`: the level (m) and flow (m/s, region
    /// `(+x, +z)`) of the water record ([`Crater::gorge_water`]) whose segment lies nearest
    /// within its half width, if any. Mirrored by gorge_water in terrain_cdlod.wesl.
    pub fn gorge_water_at(records: &[Crater], x: f32, z: f32) -> Option<(f32, [f32; 2])> {
        records
            .iter()
            .filter(|c| c.depth_slope[3] == GORGE_WATER_KIND)
            .filter_map(|c| {
                let (out, level) = c.along_segment(x, z);
                (out < c.depth_slope[1]).then_some((out, level, c))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, level, c)| {
                let [yaw, _, grade, _] = c.depth_slope;
                // Downhill along the segment: toward `b` where the level falls toward it.
                let speed = -gorge_flow_mps(grade.abs()) * grade.signum();
                let (sin, cos) = yaw.sin_cos();
                (level, [cos * speed, sin * speed])
            })
    }

    /// Whether this record is a gorge's water ([`Crater::gorge_water`]), which leaves the
    /// ground alone.
    pub fn is_gorge_water(&self) -> bool {
        self.depth_slope[3] == GORGE_WATER_KIND
    }

    /// Whether this record is a landmark's pad ([`Crater::pad`]).
    pub fn is_pad(&self) -> bool {
        self.depth_slope[3] == PAD_KIND
    }

    /// Distance from the centre past which the record leaves the ground alone.
    /// A plug's wall fades out 260 m past its extent, which can lie beyond
    /// the usual 400 m margin (Shiprock); a pad reaches its corners and shoulder. Mirrored in
    /// terrain_cdlod.wesl.
    pub fn reach(&self) -> f32 {
        let r = self.center_radius_rim[2];
        match self.depth_slope[3] {
            -1. => (r + 400.).max(self.depth_slope[2] + 260.),
            PAD_KIND => r.hypot(self.depth_slope[2]) + self.depth_slope[1],
            KNOB_KIND => r,
            GORGE_KIND => r + self.depth_slope[1] + GORGE_RELIEF_M / GORGE_WALL_SLOPE,
            GORGE_WATER_KIND => r + self.depth_slope[1],
            _ => r + 400.,
        }
    }

    pub(crate) fn near(&self, x: f64, z: f64, margin: f64) -> bool {
        let [cx, cz, r, _] = self.center_radius_rim;
        r > 0.
            && (x - f64::from(cx)).abs().max((z - f64::from(cz)).abs())
                <= f64::from(self.reach()) + margin
    }

    pub(crate) fn for_region(
        spec: RegionSpec,
        floor: impl Fn(RenderDir) -> Option<f64>,
    ) -> Vec<Self> {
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
                f.active(spec.snapshot)
                    && matches!(f.kind, basin::Shape::Dike | basin::Shape::Column)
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
                    out.push(Self {
                        center_radius_rim: [x as f32, z as f32, form.radius_m as f32, bed as f32],
                        depth_slope: [base as f32, 0., form.extent_m as f32, -1.],
                    });
                } else {
                    let (sin, cos) = form.bearing_deg.to_radians().sin_cos();
                    let Some((a, b)) =
                        frame.dir_to_local(v.frame.local_to_dir(u + sin * 100., w - cos * 100.))
                    else {
                        continue;
                    };
                    let length = (a - x).hypot(b - z);
                    out.push(Self {
                        center_radius_rim: [x as f32, z as f32, form.extent_m as f32, bed as f32],
                        depth_slope: [
                            ((a - x) / length) as f32,
                            ((b - z) / length) as f32,
                            form.radius_m as f32,
                            -2.,
                        ],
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
                    out.push(Self {
                        center_radius_rim: [
                            x as f32,
                            z as f32,
                            chain.radius_m as f32,
                            (bed + chain.height_m) as f32,
                        ],
                        depth_slope: [
                            chain.depth_m as f32,
                            (chain.height_m / (chain.extent_m - chain.radius_m)) as f32,
                            chain.extent_m as f32,
                            0.,
                        ],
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
            out.push(Self {
                center_radius_rim: [
                    x as f32,
                    z as f32,
                    s.radius_m as f32,
                    (bed + s.depth_m) as f32,
                ],
                depth_slope: [s.depth_m as f32, slope as f32, 0., 0.],
            });
        }
        out
    }

    /// Mirrored by crater_height in terrain_cdlod.wesl.
    pub fn height(self, x: f32, z: f32, h: f32) -> f32 {
        let [cx, cz, r, rim] = self.center_radius_rim;
        if r == 0. {
            return h;
        }
        let d = ((x - cx).powi(2) + (z - cz).powi(2)).sqrt();
        if d >= self.reach() {
            return h;
        }
        let [depth, slope, edge, kind] = self.depth_slope;
        if kind == KNOB_KIND {
            let u = d / r;
            let w = (1. - u * u) * (1. - u * u);
            return h + (rim - h).max(0.) * w;
        }
        if kind == GORGE_WATER_KIND {
            return h;
        }
        if kind == GORGE_KIND {
            // slope: the floor's half width.
            let (out, floor) = self.along_segment(x, z);
            return h.min(floor + GORGE_WALL_SLOPE * (out - slope).max(0.));
        }
        if kind == PAD_KIND {
            // depth: the yaw; slope: the shoulder; edge: the half width.
            let (sin, cos) = depth.sin_cos();
            let (dx, dz) = (x - cx, z - cz);
            let u = (dx * cos + dz * sin).abs() - r;
            let v = (dz * cos - dx * sin).abs() - edge;
            let out = u.max(0.).hypot(v.max(0.));
            if out >= slope {
                return h;
            }
            let t = out / slope;
            return rim + (h - rim) * (t * t * (3. - 2. * t));
        }
        if kind == -2. {
            let dx = x - cx;
            let dz = z - cz;
            let along = (dx * depth + dz * slope).clamp(-r, r);
            let distance = ((dx - depth * along).powi(2) + (dz - slope * along).powi(2)).sqrt();
            if distance >= edge {
                return h;
            }
            let t = distance / edge;
            return rim + (h - rim) * (t * t * (3. - 2. * t));
        }
        if kind == -1. {
            let t = ((d - r) / (edge - r)).clamp(0., 1.);
            let wall = rim + (depth - rim) * (t * t * (3. - 2. * t));
            let fade = ((d - edge) / 260.).clamp(0., 1.);
            return wall + (h - wall) * (fade * fade * (3. - 2. * fade));
        }
        let t = ((d / r - 0.32) / 0.68).clamp(0., 1.);
        let profile = rim - depth * (1. - t * t * (3. - 2. * t)) - slope * (d - r).max(0.);
        let reach = self.depth_slope[2];
        let a = if reach > 0. {
            if d >= reach {
                return h;
            }
            ((d - r) / (reach - r)).clamp(0., 1.)
        } else {
            ((d - r - 100.) / 300.).clamp(0., 1.)
        };
        profile + (h - profile) * (a * a * (3. - 2. * a))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrain::{LodSettings, blended_surface_m, drawn_ground_m, nearby_height_bound_m};
    use crate::worldgen::generate::{FieldKind, RegionGenerator, RegionGrid, Texel};
    use crate::worldgen::testkit::FnField;

    fn vent(id: u32) -> &'static Vent {
        VENTS.iter().find(|v| v.site.gvp == Some(id)).unwrap()
    }

    #[test]
    fn volcano_the_51_sites_are_unchanged() {
        let stops = crate::deep_time::StopCatalog::shipped();
        let fixture = build_vents(
            serde_json::from_str(include_str!("../../tests/fixtures/volcanoes-51.json")).unwrap(),
        );
        let mut hash = 0xcbf29ce484222325u64;
        for v in &fixture {
            let ages = v.site.states.iter().map(|s| s.through_years_ago).chain(
                stops
                    .stops()
                    .iter()
                    .map(|s| s.age.0)
                    .filter(|&age| age < 26000.),
            );
            for age in ages {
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
                                    "bezymianny" | "tolbachik" | "nyamuragira" | "tongariro"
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
        assert_eq!(VENTS.len(), 99);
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

    fn terrain() -> FnField<impl Fn(RenderDir) -> f64 + Sync> {
        FnField {
            f: |_| 1700.,
            spacing_m: 18000.,
            koppen: None,
        }
    }

    fn spec(center: RenderDir, age: f64) -> RegionSpec {
        RegionSpec {
            inner_res: 33,
            apron_res: 17,
            ..RegionSpec::new(center, YearsBp(age), 7)
        }
    }

    #[test]
    fn volcano_summit_detail_does_not_lift_ocean() {
        let ocean = FnField {
            f: |_| -200.,
            spacing_m: 18000.,
            koppen: None,
        };
        let g = RegionGenerator::new(spec(vent(283030).frame.center, 0.), &ocean, None).finish();
        assert_eq!(g.craters(), &[]);
        assert!(blended_surface_m(&g, 0., 0.) <= 0.);
    }

    #[test]
    fn volcano_overlaps_agree_and_the_lake_disappears() {
        let v = vent(322160);
        let field = terrain();
        let at = |offset, age| -> Texel {
            RegionGenerator::new(spec(v.frame.local_to_dir(offset, 0.), age), &field, None)
                .sample_texel_in(FieldKind::Inner, v.frame.center)
        };
        let lake = at(0., 0.);
        assert_eq!(lake, at(60000., 0.));
        assert_eq!((lake.h, lake.water_level_m), (1289., 1883.));
        let cone = at(0., 8000.);
        assert_eq!(cone.h, 3700.);
        assert!(cone.water_level_m < cone.h);
    }

    #[test]
    fn volcano_ten_sites_agree_across_shifted_regions() {
        let field = terrain();
        for id in [
            "batur",
            "rinjani",
            "paektu",
            "bandai",
            "laki",
            "deception-island",
            "rangitoto",
            "eldfell",
            "kelimutu",
            "novarupta-katmai",
        ] {
            let v = VENTS.iter().find(|v| v.site.id == id).unwrap();
            for age in [0., 250.] {
                let a = RegionGenerator::new(
                    spec(v.frame.local_to_dir(-25000., 0.), age),
                    &field,
                    None,
                );
                let b =
                    RegionGenerator::new(spec(v.frame.local_to_dir(25000., 0.), age), &field, None);
                let compare = |x, z| {
                    let dir = v.frame.local_to_dir(x, z);
                    let left = a.sample_texel_in(FieldKind::Inner, dir);
                    let right = b.sample_texel_in(FieldKind::Inner, dir);
                    assert_eq!(left, right, "{id} age {age} at {x},{z}");
                    assert_eq!(left.h.to_bits(), right.h.to_bits());
                    assert_eq!(left.water_level_m.to_bits(), right.water_level_m.to_bits());
                };
                for i in -40..=40 {
                    let d = f64::from(i) * 125.;
                    compare(d, 0.);
                    compare(0., d);
                }
                for chain in &v.site.vent_chains {
                    for [x, z] in chain.vents() {
                        compare(x, z);
                        compare(x + chain.radius_m, z);
                    }
                }
            }
        }
    }

    // Fold every analytic record over the bed, as the shader and the CPU
    // ground reader do.
    fn analytic(craters: &[Crater], x: f64, z: f64, bed: f32) -> f32 {
        craters
            .iter()
            .fold(bed, |h, c| c.height(x as f32, z as f32, h))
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
            Crater::for_region(near_edge, bed),
            Crater::for_region(centred, bed),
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
            let craters = Crater::for_region(spec(v.frame.center, 0.), |_| Some(650.));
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

    fn grid(id: u32, age: f64) -> RegionGrid {
        RegionGenerator::new(spec(vent(id).frame.center, age), &terrain(), None).finish()
    }

    #[test]
    fn volcano_flight_reaches_floor_between_texels_and_skims_lake() {
        let settings = LodSettings::region();
        for (id, rim, radius, depth) in [(283030, 3776., 250., 250.), (341060, 2809., 200., 100.)] {
            let g = grid(id, 0.);
            let ground = |x| drawn_ground_m(&g, &settings, x, 0., 0);
            assert!((ground(radius) - rim).abs() < 3.);
            assert!((ground(0.) - (rim - depth)).abs() < 3.);
            assert!((blended_surface_m(&g, 0., 0.) - (rim - depth)).abs() < 1.);
            assert!(nearby_height_bound_m(&g, radius, 0., 10.) >= rim);
        }
        assert_eq!(grid(341060, 100.).craters(), &[]);
        assert_eq!(blended_surface_m(&grid(322160, 0.), 0., 0.), 1883.);
    }

    #[test]
    fn volcano_coast_changes_are_dated_and_use_ocean_water() {
        for (id, age, land) in [
            (372010, 0., true),
            (372010, 100., false),
            (262000, 0., true),
            (262000, 97., false),
            (262000, 35., true),
            (262000, 500., true),
            (243040, 0., false),
            (243040, 8., true),
            (243040, 100., false),
            (212040, 0., true),
            (212040, 2500., false),
            (212040, 4000., true),
        ] {
            let center = vent(id).frame.center;
            let ocean = FnField {
                f: |_| -130.,
                spacing_m: 18000.,
                koppen: None,
            };
            let texel = RegionGenerator::new(spec(center, age), &ocean, None)
                .sample_texel_in(FieldKind::Inner, center);
            assert_eq!(texel.h > 0., land, "{id} at {age}");
            assert_eq!(texel.water_level_m, 0.);
        }
        assert_eq!(sample(282080, 100., 4550., 1050.).sea, Some(false));
        assert_eq!(sample(282080, 500., 4550., 1050.).sea, Some(true));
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
    fn volcano_both_nearby_summits_draw() {
        let a = vent(352050).frame.center;
        let b = vent(352071).frame.center;
        let frame = RegionFrame {
            center: RenderDir((a.0 + b.0).normalize()),
        };
        let g = RegionGenerator::new(spec(frame.center, 0.), &terrain(), None).finish();
        for (center, bed) in [(a, 5661.), (b, 6226.)] {
            let (x, z) = frame.dir_to_local(center).unwrap();
            assert!((drawn_ground_m(&g, &LodSettings::region(), x, z, 0) - bed).abs() < 3.);
        }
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
        let plug = Crater {
            center_radius_rim: [0., 0., 112., 1980.],
            depth_slope: [1500., 0., 412., -1.],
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

    #[test]
    fn volcano_overlapping_shields_are_continuous_and_region_independent() {
        let a = vent(332020).frame;
        let b = vent(332030).frame;
        let (x, z) = a.dir_to_local(b.center).unwrap();
        let at = |t| a.local_to_dir(x * t, z * t);
        let field = terrain();
        let left = RegionGenerator::new(spec(a.center, 0.), &field, None);
        let right = RegionGenerator::new(spec(b.center, 0.), &field, None);
        let mut last: Option<f32> = None;
        for i in 0..=1000 {
            let dir = at(i as f64 / 1000.);
            let h = left.sample_point(dir).0;
            assert_eq!(h, right.sample_point(dir).0);
            if let Some(prev) = last {
                assert!((h - prev).abs() < 45., "{i} {h} {prev}");
            }
            last = Some(h);
        }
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
    let ice = |id: &str, age: f64, x: f64, z: f64| {
        let v = VENTS.iter().find(|v| v.site.id == id).unwrap();
        profile(v, v.frame.local_to_dir(x, z), YearsBp(age), |_| 0., 1500.)
            .is_some_and(|s| matches!(s.deposit, Some((Deposit::Ice, _))))
    };
    // Redoubt's crater breaches north (local -z): no ice in the notch.
    assert!(!ice("redoubt", 0., 0., -1500.));
    assert!(ice("redoubt", 0., 0., 1500.));
    assert!(ice("redoubt", 0., 1000., -1500.));
    // Mount Baker's Sherman Crater lies south of the summit.
    assert!(!ice("mount-baker", 0., 260., 810.));
    assert!(ice("mount-baker", 0., -260., -810.));
    // Ruiz shrinks across the recent stops and keeps a cap before 1929.
    assert!(!ice("nevado-del-ruiz", 0., 300., 0.));
    assert!(ice("nevado-del-ruiz", 0., 1500., 0.));
    assert!(!ice("nevado-del-ruiz", 0., 1700., 0.));
    assert!(ice("nevado-del-ruiz", 35., 1700., 0.));
    assert!(ice("nevado-del-ruiz", 97., 2200., 0.));
    assert!(ice("nevado-del-ruiz", 250., 2200., 0.));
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
        Crater::for_region(RegionSpec::new(v.frame.center, YearsBp(age), 7), |_| {
            Some(650.)
        })
    };
    let prior = chain(250.);
    let after = chain(97.);
    assert!(after.len() >= prior.len() + 100);
    for vent in after.iter().filter(|c| c.depth_slope[2] > 0.) {
        let [x, z, r, _] = vent.center_radius_rim;
        assert!(vent.height(x + r, z, 650.) > vent.height(x, z, 650.));
        assert_eq!(vent.height(x + vent.depth_slope[2] + 1., z, 650.), 650.);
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
        let shapes = Crater::for_region(RegionSpec::new(v.frame.center, YearsBp(0.), 7), |dir| {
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

#[cfg(test)]
mod pads {
    use super::*;

    #[test]
    fn a_gorge_cuts_a_floor_and_walls_into_the_ground_and_never_raises_it() {
        // A segment from (0, 0) to (400, 300): 500 m long, its floor from 200 m down to 190 m,
        // 40 m either side of its line, the walls rising GORGE_WALL_SLOPE per metre out.
        let g = Crater::gorge([0., 0.], [400., 300.], [200., 190.], 40.);
        assert!(!g.is_pad());
        assert_eq!(g.reach(), 250. + 40. + GORGE_RELIEF_M / GORGE_WALL_SLOPE);
        // On the line and within the floor: the floor, linear along the segment.
        assert!((g.height(200., 150., 500.) - 195.).abs() < 1e-3);
        assert!((g.height(0., 0., 500.) - 200.).abs() < 1e-3);
        assert!((g.height(400., 300., 500.) - 190.).abs() < 1e-3);
        let (nx, nz) = (-0.6f32, 0.8f32);
        assert!((g.height(200. + 30. * nx, 150. + 30. * nz, 500.) - 195.).abs() < 1e-3);
        // Out across the wall: GORGE_WALL_SLOPE up for every metre past the floor's edge.
        let wall = g.height(200. + 100. * nx, 150. + 100. * nz, 500.);
        assert!(
            (wall - (195. + 60. * GORGE_WALL_SLOPE)).abs() < 0.01,
            "{wall}"
        );
        // Past the wall's top the land is untouched, and past the ends the cut rounds off.
        assert_eq!(g.height(200. + 400. * nx, 150. + 400. * nz, 500.), 500.);
        let beyond = g.height(400. + 0.8 * 100., 300. + 0.6 * 100., 500.);
        assert!(
            (beyond - (190. + 60. * GORGE_WALL_SLOPE)).abs() < 0.01,
            "{beyond}"
        );
        // Ground already below the cut stays as it was.
        assert_eq!(g.height(200., 150., 150.), 150.);
        // The next piece shares the joint's floor: one continuous canyon.
        let next = Crater::gorge([400., 300.], [800., 300.], [190., 188.], 40.);
        let joint = next.height(400., 300., g.height(400., 300., 500.));
        assert!((joint - 190.).abs() < 1e-3, "{joint}");
    }

    #[test]
    fn gorge_water_stands_in_its_band_at_its_level_and_leaves_the_ground_alone() {
        let a = Crater::gorge_water([0., 0.], [1000., 0.], [200., 199.], 300.);
        let b = Crater::gorge_water([1000., 0.], [1000., 1000.], [339., 339.], 300.);
        assert_eq!(a.height(500., 0., 400.), 400.);
        assert_eq!(a.reach(), 500. + 300.);
        let recs = [a, b];
        // A river running toward +x, 1 m per km: about 2.7 m/s.
        let (level, flow) = Crater::gorge_water_at(&recs, 500., 100.).unwrap();
        assert!((level - 199.5).abs() < 1e-3, "{level}");
        assert!(
            flow[0] > 2. && flow[0] < 3. && flow[1].abs() < 1e-3,
            "{flow:?}"
        );
        // Nearest segment wins: past the corner, b's lake, standing.
        let (level, flow) = Crater::gorge_water_at(&recs, 1100., 600.).unwrap();
        assert_eq!((level, flow), (339., [0., 0.]));
        assert!(Crater::gorge_water_at(&recs, 500., 301.).is_none());
    }

    #[test]
    fn a_knob_raises_the_ground_toward_its_top_and_never_lowers_it() {
        let knob = Crater::knob([100., -50.], 200., 1700.);
        assert!(!knob.is_pad());
        assert_eq!(knob.reach(), 200.);
        // At its centre the ground reaches the top; half way out, (1 - 0.25)^2 of the rise.
        assert!((knob.height(100., -50., 1500.) - 1700.).abs() < 1e-3);
        let half = knob.height(200., -50., 1500.);
        assert!((half - (1500. + 200. * 0.5625)).abs() < 1e-2, "{half}");
        // Rising toward the centre, untouched at and past the radius.
        assert!(knob.height(250., -50., 1500.) < half);
        assert_eq!(knob.height(300., -50., 1500.), 1500.);
        assert_eq!(knob.height(100., 160., 1500.), 1500.);
        // Ground already above the top stays as it was.
        assert_eq!(knob.height(100., -50., 1800.), 1800.);
        // A second knob on the first's flank only adds: a ridge, never a notch.
        let next = Crater::knob([250., -50.], 150., 1650.);
        let ridge = next.height(180., -50., knob.height(180., -50., 1500.));
        assert!(ridge >= knob.height(180., -50., 1500.));
    }

    #[test]
    fn a_pad_is_flat_inside_and_blends_over_its_shoulder() {
        // 200 × 100 m, its length turned 30° from +x toward +z, flat at 20 m, 30 m shoulder.
        let yaw = 30f32.to_radians();
        let pad = Crater::pad([500., -200.], [100., 50.], yaw, 20., 30.);
        let (sin, cos) = yaw.sin_cos();
        let at = |along: f32, across: f32| {
            let x = 500. + along * cos - across * sin;
            let z = -200. + along * sin + across * cos;
            pad.height(x, z, 50.)
        };
        for (along, across) in [(0., 0.), (99., 0.), (-99., 49.), (60., -49.)] {
            assert!((at(along, across) - 20.).abs() < 1e-3, "{along} {across}");
        }
        // Half way across the shoulder, half way between: smoothstep(0.5) = 0.5.
        assert!((at(115., 0.) - 35.).abs() < 1e-3);
        assert!((at(0., 65.) - 35.).abs() < 1e-3);
        // Rising with distance out to the shoulder, untouched past it.
        assert!(at(0., 55.) < at(0., 70.));
        assert_eq!(at(131., 0.), 50.);
        assert_eq!(at(0., 81.), 50.);
        // The corners reach out diagonally, and the reach covers them.
        assert!(at(110., 60.) < 50.);
        assert!(pad.reach() >= 100f32.hypot(50.) + 30.);
        assert!(pad.near(500. + 130., -200., 0.));
    }
}

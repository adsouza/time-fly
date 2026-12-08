//! Resolve dated outlines once, outside the terrain sampling loop.
use super::*;
use std::collections::HashMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Feature {
    pub kind: Kind,
    pub from_years_ago: f64,
    pub until_years_ago: Option<f64>,
    pub outline: String,
    pub thickness_m: Option<f64>,
    pub class: Option<Deposit>,
    #[serde(default)]
    pub buried: bool,
    pub before_m: Option<f64>,
    pub after_m: Option<f64>,
}

#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub(super) enum Kind {
    Shore,
    Flow,
    Deposit,
}

#[derive(Deserialize)]
struct Collection {
    features: Vec<Outline>,
}
#[derive(Deserialize)]
struct Outline {
    id: String,
    properties: Metadata,
    geometry: Polygon,
}
#[derive(Deserialize)]
struct Metadata {
    kind: String,
    licence: String,
    source: String,
    from_years_ago: f64,
}
#[derive(Deserialize)]
struct Polygon {
    coordinates: Vec<Vec<[f64; 2]>>,
}

static OUTLINES: LazyLock<HashMap<String, Outline>> = LazyLock::new(|| {
    let mut map = HashMap::new();
    macro_rules! load {
        ($($name:literal),*) => {$(
            let data:Collection=serde_json::from_str(include_str!(concat!("../../../../../data/volcanoes/outlines/",$name,".geojson"))).unwrap();
            for entry in data.features {
                let meta=&entry.properties;
                assert!(meta.source.starts_with("https://") && !meta.licence.is_empty() && matches!(meta.kind.as_str(),"schematic"|"surveyed"));
                assert!(!entry.geometry.coordinates.is_empty() && entry.geometry.coordinates.iter().all(|ring|ring.len()>=4 && ring.first()==ring.last()));
                assert!(map.insert(format!("{}#{}",$name,entry.id),entry).is_none());
            }
        )*};
    }
    load!(
        "eldfell",
        "rangitoto",
        "laki",
        "piton-de-la-fournaise",
        "novarupta-katmai",
        "batur",
        "bandai",
        "deception-island",
        "rabaul",
        "capelinhos",
        "nishinoshima",
        "arenal",
        "tolbachik",
        "nevado-del-ruiz",
        "whakaari",
        "maug",
        "cleveland",
        "sarychev",
        "pico",
        "fogo",
        "nyamuragira",
        "soufriere-hills"
    );
    map
});

impl Feature {
    pub fn validate(&self, site: &Site) {
        assert!(self.from_years_ago > self.until_years_ago.unwrap_or(-1.));
        assert_eq!(
            self.from_years_ago,
            OUTLINES[&self.outline].properties.from_years_ago
        );
        assert!(self.kind != Kind::Shore || site.coast.is_some());
        assert_eq!(self.before_m.is_some(), self.after_m.is_some());
    }

    pub(super) fn contains(&self, lon: f64, lat: f64) -> bool {
        let mut inside = false;
        for edge in OUTLINES[&self.outline]
            .geometry
            .coordinates
            .iter()
            .flat_map(|ring| ring.windows(2))
        {
            let [ax, ay] = edge[0];
            let [bx, by] = edge[1];
            if (ay > lat) != (by > lat) && lon < ax + (lat - ay) * (bx - ax) / (by - ay) {
                inside = !inside;
            }
        }
        inside
    }
}

/// The local reference surface replaces the DEM only within the mapped area.
/// An earlier bed is explicit even when the younger feature has not formed.
pub(super) fn shore(site: &Site, dir: RenderDir, age: YearsBp, profile: f64) -> Option<f64> {
    let (lat, lon) = crate::geo::geo_to_latlon(crate::geo::render_to_geo(dir));
    let mut bed = None;
    for f in &site.features {
        if f.kind != Kind::Shore || !f.contains(lon, lat) {
            continue;
        }
        if age.0 <= f.from_years_ago && age.0 > f.until_years_ago.unwrap_or(-1.) {
            bed = Some(f.after_m.unwrap_or(profile));
        } else if let Some(earlier) = f.before_m {
            bed = Some(earlier);
        }
    }
    bed
}

/// Compact schematic row, split into segments at real gaps and bends. The
/// support of each small cone ends before the next vent's rim.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Chain {
    pub from_years_ago: f64,
    pub start_m: [f64; 2],
    pub end_m: [f64; 2],
    pub count: u16,
    pub radius_m: f64,
    pub height_m: f64,
    pub depth_m: f64,
    pub extent_m: f64,
}
impl Chain {
    pub fn validate(&self, site: &Site) {
        assert!(
            self.count > 0
                && self.radius_m > 0.
                && self.extent_m > self.radius_m
                && self.extent_m <= self.radius_m + 400.
        );
        assert!(self.depth_m > 0. && self.height_m >= self.depth_m);
        for [x, z] in [self.start_m, self.end_m] {
            assert!(x.hypot(z) + self.extent_m < site.radius_m);
        }
    }
    pub fn vents(&self) -> impl Iterator<Item = [f64; 2]> + '_ {
        (0..self.count).map(move |i| {
            let t = f64::from(i) / f64::from((self.count - 1).max(1));
            std::array::from_fn(|k| self.start_m[k] + t * (self.end_m[k] - self.start_m[k]))
        })
    }
}

/// Composite deposits over the dated edifice. For terrain-only sites use
/// source epoch subtraction separately from the current exposed material.
pub(super) fn deposits(site: &Site, dir: RenderDir, age: YearsBp, stamp: &mut Stamp) {
    if site.features.is_empty() {
        return;
    }
    let (lat, lon) = crate::geo::geo_to_latlon(crate::geo::render_to_geo(dir));
    let mut youngest = f64::INFINITY;
    for f in &site.features {
        if f.kind == Kind::Shore || !f.contains(lon, lat) {
            continue;
        }
        let active = age.0 <= f.from_years_ago && age.0 > f.until_years_ago.unwrap_or(-1.);
        let thickness = f.thickness_m.unwrap_or_default();
        if active {
            stamp.height += thickness;
            if f.from_years_ago <= youngest {
                stamp.deposit = Some((f.class.unwrap_or(Deposit::Lava), f.from_years_ago - age.0));
                youngest = f.from_years_ago;
            }
            stamp.buried |= f.buried;
        }
    }
    if stamp.lake.is_some_and(|l| stamp.height >= l) {
        stamp.lake = None;
    }
}

/// Net deposit thickness at the survey date, before any target-age filtering.
pub(super) fn survey_delta(site: &Site, dir: RenderDir, age: f64) -> f64 {
    let (lat, lon) = crate::geo::geo_to_latlon(crate::geo::render_to_geo(dir));
    site.features
        .iter()
        .filter(|f| {
            f.kind != Kind::Shore
                && age <= f.from_years_ago
                && age > f.until_years_ago.unwrap_or(-1.)
                && f.contains(lon, lat)
        })
        .filter_map(|f| f.thickness_m)
        .sum()
}

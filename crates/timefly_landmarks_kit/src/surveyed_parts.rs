//! Generic OSM surveyed building-parts loader for domed monuments and palaces
//! (`data/landmarks/sites/<name>.json`).

use std::collections::BTreeMap;

use crate::models::{Lod, Model};
use crate::parts::{face, lathe, outline_colliders, prism, round_colliders};
use crate::prelude::*;
use serde::Deserialize;
use timefly_core::deep_time::CalendarYear;

/// The surveyed sites, by name.
pub const SITES: &[(&str, timefly_core::packed::Text)] = &[
    ("hagia-sophia", || {
        include_str!("../../../data/landmarks/sites/hagia-sophia.json")
    }),
    ("luetzerath", || {
        include_str!("../../../data/landmarks/sites/luetzerath.json")
    }),
    ("westminster", || {
        timefly_core::packed::text("landmarks/sites/westminster.json")
    }),
    ("st-pauls", || {
        timefly_core::packed::text("landmarks/sites/st-pauls.json")
    }),
];

/// The domes' lead, the minarets' stone, the red brick, and the finials' gilt.
pub const LEAD: [u8; 3] = [122, 130, 134];
pub const STONE: [u8; 3] = [216, 210, 196];
pub const BRICK: [u8; 3] = [150, 84, 62];
pub const GILT: [u8; 3] = [212, 172, 80];
/// A wall foot's reach (m) below the graded ground.
const FOOTING_M: f32 = 1.0;
/// Parts smaller than this (m²) and shorter than [`FAR_MIN_HEIGHT_M`] are left out far off.
pub const FAR_MIN_M2: f32 = 60.0;
/// Tall narrow structures (minarets, spires, towers) stay drawn far off regardless of area.
pub const FAR_MIN_HEIGHT_M: f32 = 25.0;
/// The sides of a dome or a cone.
const SIDES: usize = 24;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Roof {
    Flat,
    Dome,
    Cone,
    Gable,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Finish {
    Walls,
    Lead,
    Stone,
    Brick,
    Gilt,
}

/// What the code draws on a site beside its surveyed parts, for the years the site's file gives.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "kebab-case")]
pub enum Feature {
    // Hagia Sophia's churches before the basilica.
    FirstChurch,
    FirstChurchRuins,
    SecondChurch,
    /// Justinian's building site.
    BasilicaWorks,
    Basilica,
    // The basilica's dome, and the times it fell.
    /// The first, shallower dome.
    LowDome,
    EastDomeFallen,
    WestDomeFallen,
    // Its uses.
    Church,
    /// The mosque before it was a museum: crimson carpets and plastered mosaics.
    OttomanMosque,
    Museum,
    // What was added to it.
    FossatiStripes,
    LatinBelfry,
    GreatButtresses,
    WoodenMinaret,
    SoutheastMinaret,
    NortheastMinaret,
    Madrasa,
    /// Sinan's buttresses and his two western minarets.
    SinanWorks,
    PrincesTomb,
    BaptisteryTomb,
    AblutionFountain,
    ClockHouse,
    Medallions,
    PropylaeumRuins,
    // St Paul's.
    /// Wren's cathedral with its dome up, hollow up close.
    WrenInterior,
    ThornhillPaintings,
    OrganScreen,
    QuireMosaics,
    Baldacchino,
    SootyStone,
    CleanedStone,
    // The Palace of Westminster.
    ClockTower,
    VictoriaTower,
}

/// From a year on, until another.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Span {
    #[serde(default)]
    pub from: Option<i32>,
    #[serde(default)]
    pub until: Option<i32>,
}

/// Whether `year` lies from `from` until before `until`.
fn holds(from: Option<i32>, until: Option<i32>, year: CalendarYear) -> bool {
    from.is_none_or(|f| CalendarYear(f) <= year) && until.is_none_or(|u| year < CalendarYear(u))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub outline_m: Vec<[f32; 2]>,
    #[serde(default)]
    pub base_m: f32,
    pub top_m: f32,
    pub roof: Roof,
    #[serde(default)]
    pub roof_m: f32,
    pub finish: Finish,
    #[serde(default)]
    pub from: Option<i32>,
    #[serde(default)]
    pub until: Option<i32>,
}

/// The walls' colour from a year on.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Walls {
    pub from: i32,
    pub rgb: [u8; 3],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Site {
    pub walls: Vec<Walls>,
    pub parts: Vec<Part>,
    #[serde(default)]
    pub features: BTreeMap<Feature, Vec<Span>>,
}

/// A site in one year.
#[derive(Clone, Copy)]
pub struct Era<'a> {
    site: &'a Site,
    year: CalendarYear,
}

impl<'a> Era<'a> {
    /// Whether `feature` is there.
    pub fn has(self, feature: Feature) -> bool {
        self.site
            .features
            .get(&feature)
            .is_some_and(|spans| spans.iter().any(|s| holds(s.from, s.until, self.year)))
    }

    /// The walls' colour.
    pub fn walls(self) -> [u8; 3] {
        let walls = &self.site.walls;
        let now = walls
            .iter()
            .rev()
            .find(|w| CalendarYear(w.from) <= self.year);
        now.unwrap_or(&walls[0]).rgb
    }

    /// The parts that stand, with their places in the site's file.
    pub fn parts(self) -> impl Iterator<Item = (usize, &'a Part)> {
        let parts = self.site.parts.iter().enumerate();
        parts.filter(move |(_, p)| p.stands(self.year))
    }
}

impl Site {
    pub fn at(&self, year: CalendarYear) -> Era<'_> {
        Era { site: self, year }
    }

    pub fn named(name: &str) -> Option<Self> {
        let (_, text) = SITES.iter().find(|(n, _)| *n == name)?;
        let s: Site = serde_json::from_str(text()).ok()?;
        let ok = !s.walls.is_empty()
            && s.walls.windows(2).all(|w| w[1].from > w[0].from)
            && s.parts.iter().all(|p| {
                p.outline_m.len() >= 3
                    && p.outline_m.iter().flatten().all(|v| v.is_finite())
                    && p.top_m > p.base_m
                    && (0.0..=p.top_m - p.base_m).contains(&p.roof_m)
                    && (p.roof == Roof::Flat || p.roof_m > 0.0)
                    && (p.roof != Roof::Gable || p.outline_m.len() == 4)
            });
        ok.then_some(s)
    }
}

impl Part {
    pub fn stands(&self, year: CalendarYear) -> bool {
        holds(self.from, self.until, year)
    }

    pub fn outline(&self) -> Vec<Vec2> {
        self.outline_m
            .iter()
            .map(|p| Vec2::new(p[0], p[1]))
            .collect()
    }

    pub fn area(&self) -> f32 {
        let p = self.outline();
        (0..p.len())
            .map(|i| p[i].perp_dot(p[(i + 1) % p.len()]))
            .sum::<f32>()
            .abs()
            / 2.0
    }
}

/// The part's walls up to its eaves, then its dome or cone over the outline's centre and mean
/// radius.
pub fn part(m: &mut Model, p: &Part, colour: [u8; 3], lod: Lod) {
    let outline = p.outline();
    let eaves = p.top_m - p.roof_m;
    let foot = if p.base_m <= 0.0 {
        -FOOTING_M
    } else {
        p.base_m
    };
    prism(m.part(colour), &outline, foot, eaves, p.base_m > 0.0);
    let c = outline.iter().copied().sum::<Vec2>() / outline.len() as f32;
    let r = outline.iter().map(|q| q.distance(c)).sum::<f32>() / outline.len() as f32;
    let sides = if lod == Lod::Far { SIDES / 3 } else { SIDES };
    outline_colliders(m, &outline, p.base_m, eaves);
    match p.roof {
        Roof::Flat => {}
        Roof::Dome => {
            let h = p.roof_m;
            let profile: Vec<(f32, f32)> = (0..=6)
                .map(|k| {
                    let t = std::f32::consts::FRAC_PI_2 * k as f32 / 6.0;
                    (r * t.cos(), eaves + h * t.sin())
                })
                .collect();
            lathe(m.part(LEAD), c, &profile, sides, 0.0);
            round_colliders(m, c, &profile);
        }
        Roof::Cone => {
            let profile = [
                (r, eaves),
                (r / 2.0, eaves + p.roof_m / 2.0),
                (0.0, p.top_m),
            ];
            lathe(m.part(LEAD), c, &profile, sides, 0.0);
            round_colliders(m, c, &profile);
        }
        Roof::Gable => gable(m, &outline, eaves, p.top_m, colour),
    }
}

/// A gabled roof over a four-cornered outline from `eaves` to its ridge at `top`, the ridge
/// running along the longer sides between the shorter sides' midpoints, the gable ends in the
/// walls' `colour`.
fn gable(m: &mut Model, q: &[Vec2], eaves: f32, top: f32, colour: [u8; 3]) {
    let [a, b, c, d] = if q[0].distance(q[1]) >= q[1].distance(q[2]) {
        [q[0], q[1], q[2], q[3]]
    } else {
        [q[1], q[2], q[3], q[0]]
    };
    let mid = (a + b + c + d) / 4.0;
    let (r1, r2) = ((d + a) / 2.0, (b + c) / 2.0);
    let at = |p: Vec2, y: f32| Vec3::new(p.x, y, p.y);
    let out = |p: Vec2, up: f32| {
        let o = (p - mid).normalize_or_zero();
        Vec3::new(o.x, up, o.y)
    };
    let roof = m.part(LEAD);
    face(
        roof,
        &[at(a, eaves), at(b, eaves), at(r2, top), at(r1, top)],
        out((a + b) / 2.0, 1.0),
    );
    face(
        roof,
        &[at(c, eaves), at(d, eaves), at(r1, top), at(r2, top)],
        out((c + d) / 2.0, 1.0),
    );
    for (lo, hi, inset) in [(0.0, 0.5, 0.25), (0.5, 1.0, 0.75)] {
        let ring = [
            a.lerp(r1, inset),
            b.lerp(r2, inset),
            c.lerp(r2, inset),
            d.lerp(r1, inset),
        ];
        let rise = top - eaves;
        outline_colliders(m, &ring, eaves + lo * rise, eaves + hi * rise);
    }
    let ends = m.part(colour);
    face(
        ends,
        &[at(b, eaves), at(c, eaves), at(r2, top)],
        out(r2, 0.0),
    );
    face(
        ends,
        &[at(d, eaves), at(a, eaves), at(r1, top)],
        out(r1, 0.0),
    );
}

/// Generic surveyed-parts build without site-specific interior overrides (for `luetzerath`,
/// `westminster`, etc.).
pub fn surveyed(era: Era, lod: Lod) -> Option<Model> {
    let walls = era.walls();
    let mut m = Model::default();
    for (_, p) in era.parts() {
        if lod == Lod::Far && p.area() < FAR_MIN_M2 && (p.top_m - p.base_m) < FAR_MIN_HEIGHT_M {
            continue;
        }
        let colour = match p.finish {
            Finish::Walls => walls,
            Finish::Lead => LEAD,
            Finish::Stone => STONE,
            Finish::Brick => BRICK,
            Finish::Gilt => GILT,
        };
        part(&mut m, p, colour, lod);
    }
    (!m.colliders.is_empty()).then_some(m)
}

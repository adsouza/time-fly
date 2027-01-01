//! Landmarks (M6, spec §12.3, plan `2026-12-08-landmarks.md`): large human-made features that
//! stand in a region's close-up detail at the stops where they stood, in the stage they were in.
//!
//! This module decides, purely, which landmarks reach a region, in what stage, and where their
//! footprints lie in the region frame (plan D1, D2). The shell draws them.

pub mod armories;
pub mod canals;
pub mod castles;
pub mod channels;
pub mod city_buildings;
pub mod dam_walls;
pub mod enclosure;
pub mod hills;
pub mod lighthouses;
pub mod lines;
pub mod marks;
pub mod monasteries;
pub mod narrow_land;
pub mod oil_rigs;
pub mod params;
pub mod park_ground;
pub mod park_mall;
pub mod park_trees;
pub mod pools;
pub mod power_plants;
pub mod roof_park;
pub mod stadiums;
pub mod surveyed_mound;
pub mod table;
pub mod types;
pub mod vista_rock;
pub mod waterways;
pub mod wrecks;

pub use table::{
    Entry, Footprint, Ground, GroundKind, Kind, Precinct, PrecinctGround, Stage, State, Table,
    TableError,
};

use crate::deep_time::YearsBp;
use crate::geo::{EARTH_RADIUS_KM, GeoDir, geo_to_render, latlon_to_geo};
use crate::region::REGION_SIZE_M;
use crate::region::grid::RegionSpec;
use bevy_math::{DVec2, Vec3};

/// Deck centreline of the Øresund Bridge, shared by the motorway mesh and the railway beneath it.
pub fn oresund_road(x: f32) -> Vec3 {
    let d = (x.abs() - 546.).max(0.);
    let bend = if x > 0. { -0.000022 } else { -0.000025 };
    let run = if x > 0. { 3724. } else { 2994. };
    Vec3::new(x, 67. - 54. * d / run, x * x * bend)
}

/// The height (m) of the rails on Montreal's Victoria Bridge, which climb 1 in 130 from either bank
/// to clear 60 feet of water in the middle. Shared by its trusses and the railway.
pub fn victoria_rail(x: f32) -> f32 {
    19.4 - (x.abs() - 50.).max(0.) / 130.
}

/// The middle deck of Montreal's Champlain Bridge of 2019 between its approaches: `[x, z, height]`
/// (m) at each bend. Shared by its three decks and the trains between the roads.
pub const CHAMPLAIN_DECK: [[f32; 3]; 11] = [
    [-1557., -28., 11.],
    [-1290., -48., 14.5],
    [-1128., -57., 17.],
    [-803., -70., 22.],
    [-479., -76., 27.],
    [-185., -76., 31.5],
    [100., -69., 36.],
    [594., -56.5, 42.],
    [834., -47., 42.5],
    [1138., -33., 32.5],
    [1529., -10.5, 16.],
];

/// The point of [`CHAMPLAIN_DECK`] at `x`, or none on the approaches.
pub fn champlain_deck(x: f32) -> Option<Vec3> {
    let on = |w: &&[[f32; 3]; 2]| (w[0][0]..=w[1][0]).contains(&x);
    let [a, b] = CHAMPLAIN_DECK.array_windows().find(on)?;
    let t = (x - a[0]) / (b[0] - a[0]);
    Some(Vec3::new(
        x,
        a[2] + (b[2] - a[2]) * t,
        a[1] + (b[1] - a[1]) * t,
    ))
}

/// Half the length (m) of the railway bridge at Lachine, and its level rails' height over the river.
pub const SAINT_LAURENT_HALF_M: f32 = 557.;
pub const SAINT_LAURENT_RAIL_M: f32 = 17.;

/// Dated architectural plans used by the shell's precinct generator.
pub fn historic_precincts_json() -> &'static str {
    crate::packed::packed_text!("landmarks/sites/historic-precincts.json")
}

/// Mapped shorelines, fortifications and street plans drawn by the landscape generator.
pub fn landscape_sites_json() -> &'static str {
    crate::packed::packed_text!("landmarks/sites/landscapes.json")
}

/// The stage `entry` is in at game age `age`: the last stage that started by then, or `None`
/// before the first. A `destroyed` stage is returned like any other; the shell decides what it
/// draws (Bamiyan's empty niches).
pub fn stage_at(entry: &Entry, age: YearsBp) -> Option<&Stage> {
    let year = age.year();
    entry.stages.iter().take_while(|s| s.from <= year).last()
}

/// The stage with a visible structure or remains at this footprint and age.
pub fn standing_at(entry: &Entry, age: YearsBp) -> Option<&Stage> {
    stage_at(entry, age).filter(|s| s.state.has_footprint())
}

/// One landmark resolved for a region and age.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    pub entry: &'static Entry,
    pub stage: &'static Stage,
    /// The footprint's centre in region-local metres (`+x` east, `-z` north).
    pub centre: DVec2,
    /// The unit direction of the footprint's length axis in the region frame.
    pub axis: DVec2,
    /// Half the footprint's length and width (m).
    pub half: DVec2,
    /// The entry's precinct in the region frame, if it has one.
    pub precinct: Option<Area>,
    /// Where the modern survey's outlines are its excavated ruins, if it has such ground.
    pub ruins: Option<Area>,
}

/// A rectangle in the region frame: its centre, unit length axis and half sizes (m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub centre: DVec2,
    pub axis: DVec2,
    pub half: DVec2,
}

/// Whether the triangle `t` overlaps a rectangle, as [`rects_overlap`] takes it.
pub fn triangle_meets_rect(t: [DVec2; 3], (centre, axis, half): (DVec2, DVec2, DVec2)) -> bool {
    let t = t.map(|p| DVec2::new((p - centre).dot(axis), (p - centre).dot(axis.perp())));
    let sides = [t[1] - t[0], t[2] - t[1], t[0] - t[2]].map(DVec2::perp);
    [DVec2::X, DVec2::Y].into_iter().chain(sides).all(|n| {
        let along = t.map(|p| p.dot(n));
        let reach = half.dot(n.abs());
        let lo = along.into_iter().fold(f64::INFINITY, f64::min);
        let hi = along.into_iter().fold(f64::NEG_INFINITY, f64::max);
        lo < reach && hi > -reach
    })
}

/// Whether two rectangles, each `(centre, unit axis of its first side, half sizes)`, overlap
/// (separating axes).
pub fn rects_overlap(a: (DVec2, DVec2, DVec2), b: (DVec2, DVec2, DVec2)) -> bool {
    let d = b.0 - a.0;
    let reach = |(_, axis, half): (DVec2, DVec2, DVec2), n: DVec2| {
        half.x * axis.dot(n).abs() + half.y * axis.perp().dot(n).abs()
    };
    [a.1, a.1.perp(), b.1, b.1.perp()]
        .into_iter()
        .all(|n| d.dot(n).abs() <= reach(a, n) + reach(b, n))
}

impl Area {
    /// Whether region-local `p` lies inside.
    pub fn contains(&self, p: DVec2) -> bool {
        let d = p - self.centre;
        d.dot(self.axis).abs() <= self.half.x && d.dot(self.axis.perp()).abs() <= self.half.y
    }

    /// Whether region-local `p` lies in the circle a square holds.
    pub fn rounds(&self, p: DVec2) -> bool {
        p.distance(self.centre) <= self.half.x
    }

    /// Rectangles that together make the twelve-sided figure in that circle, for the paint,
    /// which knows only rectangles: each spans two opposite sides.
    pub fn spokes(&self) -> [Area; 6] {
        let (sin, cos) = (std::f64::consts::FRAC_PI_6 / 2.0).sin_cos();
        std::array::from_fn(|k| Area {
            axis: DVec2::from_angle(std::f64::consts::FRAC_PI_6 * k as f64).rotate(self.axis),
            half: self.half.x * DVec2::new(cos, sin),
            ..*self
        })
    }
}

impl Placed {
    /// Whether the precinct, if any, is left wild ([`table::PrecinctGround::Wild`]): no house
    /// or field there, but the land's own trees.
    pub fn wild_precinct(&self) -> bool {
        self.entry
            .precinct
            .as_ref()
            .is_some_and(|p| p.ground == table::PrecinctGround::Wild)
    }

    /// The ground the landmark takes in this stage and its height (m) above the sea, where the
    /// entry gives it ([`table::Ground::inland_until`]).
    pub fn ground(&self) -> (table::GroundKind, Option<f64>) {
        let g = &self.entry.ground;
        match g.inland_until {
            Some(year) if self.stage.from < year => (table::GroundKind::Pad, None),
            _ => (g.kind, g.height_m),
        }
    }

    /// The precinct's open ground, as rectangles: none where it is wild or there is no precinct.
    pub fn open_ground(&self) -> Vec<Area> {
        use table::PrecinctGround as G;
        let (Some(area), Some(p)) = (self.precinct, &self.entry.precinct) else {
            return Vec::new();
        };
        match p.ground {
            G::Open => vec![area],
            G::Meadow => area.spokes().to_vec(),
            G::Wild => Vec::new(),
        }
    }

    /// Whether region-local `p` lies on the precinct's open ground, where no tree stands.
    pub fn treeless(&self, p: DVec2) -> bool {
        use table::PrecinctGround as G;
        let (Some(area), Some(precinct)) = (self.precinct, &self.entry.precinct) else {
            return false;
        };
        match precinct.ground {
            G::Open => area.contains(p),
            G::Meadow => area.rounds(p),
            G::Wild => false,
        }
    }

    /// North at the anchor, as a unit direction in the region frame: the length axis turned
    /// back by the entry's yaw.
    pub fn north(&self) -> DVec2 {
        let (sin, cos) = self.entry.yaw_deg.to_radians().sin_cos();
        (self.axis * cos - self.axis.perp() * sin).normalize()
    }

    /// A footprint-relative point `(along, across)` metres in region-local metres.
    pub fn point(&self, along: f64, across: f64) -> DVec2 {
        self.centre + self.axis * along + self.axis.perp() * across
    }

    /// Half the cleared ground's length and width (m): [`table::Footprint::cleared`].
    pub fn clear_half(&self) -> DVec2 {
        DVec2::from(self.entry.footprint.cleared()) / 2.0
    }

    /// The active stage's surveyed spots or the footprint's default.
    pub fn cleared_spots(&self) -> Option<&[[f64; 3]]> {
        self.stage
            .spots_m
            .as_deref()
            .or(self.entry.footprint.spots_m.as_deref())
    }

    /// Whether region-local `p` lies on the cleared ground, widened by `margin` metres: within
    /// a cleared spot ([`table::Footprint::spots_m`]) where the entry lists them, else on the
    /// cleared rectangle.
    pub fn in_clearing(&self, p: DVec2, margin: f64) -> bool {
        let d = p - self.centre;
        let local = DVec2::new(d.dot(self.axis), d.dot(self.axis.perp()));
        if let Some([a, b, _]) = self.stage.pit_m() {
            let uv = local / DVec2::new(a + margin, b + margin);
            // Garzweiler's outer stripping front is surveyed as radii on the same ellipse.
            let mut edge = 1.0;
            if let params::Params::OpenPit(pit) = &self.stage.params
                && let Some(rays) = &pit.work_radii
                && !rays.is_empty()
            {
                let t = uv.y.atan2(uv.x).rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU
                    * rays.len() as f64;
                let i = t.floor() as usize;
                let at = |i: usize| f64::from(rays[i % rays.len()]);
                edge = at(i) + (at(i + 1) - at(i)) * t.fract();
            }
            let within = uv.length_squared() <= edge * edge;
            // What stands on the rim clears its own spots.
            if within || self.cleared_spots().is_none() {
                return within;
            }
        }
        if let Some(spots) = self.cleared_spots() {
            return local.x.abs() <= self.half.x + margin
                && local.y.abs() <= self.half.y + margin
                && spots
                    .iter()
                    .any(|&[a, c, r]| local.distance(DVec2::new(a, c)) <= r + margin);
        }
        let half = self.clear_half();
        local.x.abs() <= half.x + margin && local.y.abs() <= half.y + margin
    }

    /// The region-local squares (centre, axis, half sizes) a building must keep off, widened
    /// by `margin`: each cleared spot's, where the entry lists them, else the footprint.
    pub fn keep_off(&self, margin: f64) -> Vec<(DVec2, DVec2, DVec2)> {
        match self.cleared_spots() {
            Some(spots) => spots
                .iter()
                .map(|&[a, c, r]| (self.point(a, c), self.axis, DVec2::splat(r + margin)))
                .collect(),
            None => vec![(self.centre, self.axis, self.half + DVec2::splat(margin))],
        }
    }

    /// Whether region-local `p` lies inside the footprint, widened by `margin` metres.
    pub fn contains(&self, p: DVec2, margin: f64) -> bool {
        let d = p - self.centre;
        d.dot(self.axis).abs() <= self.half.x + margin
            && d.dot(self.axis.perp()).abs() <= self.half.y + margin
    }
}

/// The landmarks of `table` that reach the region at its age, sorted by ID (plan D2).
pub fn for_region_in(table: &'static Table, spec: &RegionSpec) -> Vec<Placed> {
    sites_in(table, spec, standing_at)
}

/// Project dated sites into the region. Terrain can also need the location
/// of a lost span, without giving it a visible or collidable footprint.
pub fn sites_in(
    table: &'static Table,
    spec: &RegionSpec,
    select: fn(&Entry, YearsBp) -> Option<&Stage>,
) -> Vec<Placed> {
    let basis = spec.frame().basis();
    let half_region = REGION_SIZE_M / 2.0;
    let mut out = Vec::new();
    for entry in &table.entries {
        let Some(stage) = select(entry, spec.snapshot) else {
            continue;
        };
        let [lat, lon] = entry.anchor;
        let local = |lat: f64, lon: f64| {
            basis
                .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
                .map(|(x, z)| DVec2::new(x, z))
        };
        let Some(centre) = local(lat, lon) else {
            continue;
        };
        if centre.abs().max_element() > half_region + entry.reach_m() {
            continue;
        }
        // A rectangle centred at `[lat, lon]`, its length `yaw` degrees clockwise from north.
        let area = |[lat, lon]: [f64; 2], [l, w]: [f64; 2], yaw: f64| {
            let centre = local(lat, lon)?;
            // North at the anchor, in the region frame: a point 100 m north of it.
            let north = (local(lat + 100.0 / 111_195.0, lon)? - centre).normalize();
            // Clockwise from north seen from above: north is -z, east is +x.
            let (sin, cos) = yaw.to_radians().sin_cos();
            let east = DVec2::new(-north.y, north.x);
            Some(Area {
                centre,
                axis: (north * cos + east * sin).normalize(),
                half: DVec2::new(l / 2.0, w / 2.0),
            })
        };
        let Some(footprint) = area(entry.anchor, entry.footprint.rect, entry.yaw_deg) else {
            continue;
        };
        let precinct = entry
            .precinct
            .as_ref()
            .and_then(|p| area(p.anchor, p.rect, p.yaw_deg));
        let ruins = entry
            .ruins
            .as_ref()
            .and_then(|r| area(r.anchor, r.rect, r.yaw_deg));
        out.push(Placed {
            entry,
            stage,
            centre: footprint.centre,
            axis: footprint.axis,
            half: footprint.half,
            precinct,
            ruins,
        });
    }
    out.sort_by(|a, b| a.entry.id.cmp(&b.entry.id));
    out
}

/// The shipped landmarks that reach the region at its age (plan D2), with the generic
/// stadiums standing there then ([`stadiums`]; one pulled down or built over is left out) and
/// the strips of land too narrow for the terrain to draw ([`narrow_land`]) and the walls of the
/// canyon reservoirs filled by then ([`dam_walls`]), the lights burning on the coasts of England
/// and Wales ([`lighthouses`]), the Cistercian abbeys standing then ([`monasteries`]), the
/// castle-like armories of the United States ([`armories`]), the power plants running then
/// ([`power_plants`]), the castles, fortresses, palaces and ruins of Castles of the World
/// ([`castles`]) and the city buildings with a model of their own ([`city_buildings`]).
pub fn for_region(spec: &RegionSpec) -> Vec<Placed> {
    let mut out = for_region_in(table::shipped(), spec);
    out.extend(for_region_in(narrow_land::shipped(), spec));
    out.extend(for_region_in(dam_walls::shipped(), spec));
    out.extend(for_region_in(lighthouses::shipped(), spec));
    out.extend(for_region_in(oil_rigs::shipped(), spec));
    out.extend(for_region_in(city_buildings::shipped(), spec));
    for table in [
        stadiums::shipped(),
        monasteries::shipped(),
        armories::shipped(),
        power_plants::shipped(),
        castles::shipped(),
    ] {
        let standing = for_region_in(table, spec);
        out.extend(
            standing
                .into_iter()
                .filter(|p| p.stage.state != State::Destroyed),
        );
    }
    out.sort_by(|a, b| a.entry.id.cmp(&b.entry.id));
    out
}

/// Where steam rises from the landmarks of the region, with the id of each one's entry.
pub fn steam(spec: &RegionSpec) -> Vec<(&'static str, DVec2)> {
    for_region_in(table::shipped(), spec)
        .iter()
        .flat_map(|p| {
            let at = |&[along, across]: &[f64; 2]| (p.entry.id.as_str(), p.point(along, across));
            p.stage.steam_m.iter().map(at)
        })
        .collect()
}

/// The fewest metres beyond its footprint a landmark captions from (plan D7): the Sphinx's own
/// shoulder.
pub const CAPTION_RADIUS_MIN_M: f64 = 400.0;
/// The most: a long dam or a city of canals still captions only from nearby.
pub const CAPTION_RADIUS_MAX_M: f64 = 5_000.0;
/// The caption margin as a multiple of the footprint's half width plus its shoulder. The width,
/// not the length: a long bridge captions near its deck, not across the city round its middle.
const CAPTION_WIDTH_FACTOR: f64 = 4.0;
/// The caption margin as a multiple of a stage's top ([`Stage::top_m`]): a tower is seen
/// from farther than its footprint suggests.
const CAPTION_HEIGHT_FACTOR: f64 = 3.0;

/// How far beyond its footprint (m) `entry` captions in `stage` (plan D7): scaled by its width
/// and, for a tall stage, its height, and never short of the end of its underground halls.
pub fn caption_radius_m(entry: &Entry, stage: &Stage) -> f64 {
    let [l, w] = entry.footprint.rect;
    let width = CAPTION_WIDTH_FACTOR * (0.5 * l.min(w) + entry.ground.shoulder_m);
    let height = CAPTION_HEIGHT_FACTOR * stage.top_m.unwrap_or(0.0);
    width
        .max(height)
        .max(entry.ground.halls_m)
        .clamp(CAPTION_RADIUS_MIN_M, CAPTION_RADIUS_MAX_M)
}

/// Metres from `geo` to `entry`'s footprint rectangle along the ground, 0 inside it.
pub fn footprint_distance_m(entry: &Entry, geo: GeoDir) -> f64 {
    let [lat, lon] = entry.anchor;
    let a = latlon_to_geo(lat, lon).0;
    let cos = a.dot(geo.0);
    if cos <= 0.0 {
        return f64::INFINITY;
    }
    // North and east at the anchor, from points a little that way.
    let tangent = |p: GeoDir| (p.0 - a * a.dot(p.0)).normalize();
    let north = tangent(latlon_to_geo(lat + 0.01, lon));
    let east = tangent(latlon_to_geo(lat, lon + 0.01));
    let east = (east - north * north.dot(east)).normalize();
    // On the plane touching the globe at the anchor; a few kilometres out the error is
    // centimetres.
    let d = (geo.0 / cos - a) * EARTH_RADIUS_KM * 1_000.0;
    let (n, e) = (d.dot(north), d.dot(east));
    // The length axis is `yaw_deg` clockwise from north.
    let (sin, cos) = entry.yaw_deg.to_radians().sin_cos();
    let along = n * cos + e * sin;
    let across = e * cos - n * sin;
    let [l, w] = entry.footprint.rect;
    let out_along = (along.abs() - l / 2.0).max(0.0);
    let out_across = (across.abs() - w / 2.0).max(0.0);
    out_along.hypot(out_across)
}

/// The caption line for `entry` in `stage` (ruling L3): the name and the stage shown, *Great
/// Pyramid of Khufu · built around 2560 BCE*.
pub fn caption_text(entry: &Entry, stage: &Stage) -> String {
    format!("{} · {}", entry.name, stage.caption)
}

/// One landmark the ground point is within captioning reach of.
#[derive(Clone, Debug, PartialEq)]
pub struct Near {
    pub entry: &'static Entry,
    /// The index of the stage in force in `entry.stages`.
    pub stage: usize,
    /// Metres from the ground point to the footprint, 0 inside it
    /// ([`footprint_distance_m`]).
    pub distance_m: f64,
}

/// The landmarks of `table` standing at `age` whose caption reach holds `geo`, nearest
/// footprint first (ties by the nearer anchor, then ID). Parts of another landmark's scene
/// ([`Entry::part_of`]) don't caption.
pub fn near_in(table: &'static Table, geo: GeoDir, age: YearsBp) -> Vec<Near> {
    let anchor_m = |entry: &Entry| {
        let [lat, lon] = entry.anchor;
        let cos = latlon_to_geo(lat, lon).0.dot(geo.0).clamp(-1.0, 1.0);
        cos.acos() * EARTH_RADIUS_KM * 1_000.0
    };
    let mut out: Vec<(Near, f64)> = table
        .entries
        .iter()
        .filter(|entry| entry.part_of.is_none())
        .filter_map(|entry| {
            let stage = standing_at(entry, age)?;
            let index = entry.stages.iter().position(|s| std::ptr::eq(s, stage))?;
            let distance_m = footprint_distance_m(entry, geo);
            (distance_m <= caption_radius_m(entry, stage)).then(|| {
                let near = Near {
                    entry,
                    stage: index,
                    distance_m,
                };
                (near, anchor_m(entry))
            })
        })
        .collect();
    out.sort_by(|(a, a_anchor), (b, b_anchor)| {
        a.distance_m
            .total_cmp(&b.distance_m)
            .then(a_anchor.total_cmp(b_anchor))
            .then_with(|| a.entry.id.cmp(&b.entry.id))
    });
    out.into_iter().map(|(near, _)| near).collect()
}

/// The shipped landmarks within captioning reach of `geo` at `age`, nearest first (plan D7).
pub fn near(geo: GeoDir, age: YearsBp) -> Vec<Near> {
    near_in(table::shipped(), geo, age)
}

#[cfg(test)]
mod tests;

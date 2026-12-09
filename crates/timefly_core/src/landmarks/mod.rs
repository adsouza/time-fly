//! Landmarks (M6, spec §12.3, plan `2026-12-08-landmarks.md`): large human-made features that
//! stand in a region's close-up detail at the stops where they stood, in the stage they were in.
//!
//! This module decides, purely, which landmarks reach a region, in what stage, and where their
//! footprints lie in the region frame (plan D1, D2). The shell draws them.

pub mod canals;
pub mod lines;
pub mod marks;
pub mod stadiums;
pub mod table;

pub use table::{
    Entry, Footprint, Ground, GroundKind, Kind, Precinct, Stage, State, Table, TableError,
};

use crate::deep_time::YearsBp;
use crate::geo::{EARTH_RADIUS_KM, GeoDir, geo_to_render, latlon_to_geo};
use crate::region::REGION_SIZE_M;
use crate::region::grid::RegionSpec;
use bevy_math::DVec2;

/// The stage `entry` is in at game age `age`: the last stage that started by then, or `None`
/// before the first. A `destroyed` stage is returned like any other; the shell decides what it
/// draws (Bamiyan's empty niches).
pub fn stage_at(entry: &Entry, age: YearsBp) -> Option<&Stage> {
    let year = age.calendar_year();
    entry
        .stages
        .iter()
        .take_while(|s| s.start_year() <= year)
        .last()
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
}

/// A rectangle in the region frame: its centre, unit length axis and half sizes (m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub centre: DVec2,
    pub axis: DVec2,
    pub half: DVec2,
}

impl Area {
    /// Whether region-local `p` lies inside.
    pub fn contains(&self, p: DVec2) -> bool {
        let d = p - self.centre;
        d.dot(self.axis).abs() <= self.half.x && d.dot(self.axis.perp()).abs() <= self.half.y
    }
}

impl Placed {
    /// A footprint-relative point `(along, across)` metres in region-local metres.
    pub fn point(&self, along: f64, across: f64) -> DVec2 {
        self.centre + self.axis * along + self.axis.perp() * across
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
    let basis = spec.frame().basis();
    let half_region = REGION_SIZE_M / 2.0;
    let mut out = Vec::new();
    for entry in &table.entries {
        let Some(stage) = stage_at(entry, spec.snapshot) else {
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
        out.push(Placed {
            entry,
            stage,
            centre: footprint.centre,
            axis: footprint.axis,
            half: footprint.half,
            precinct,
        });
    }
    out.sort_by(|a, b| a.entry.id.cmp(&b.entry.id));
    out
}

/// The shipped landmarks that reach the region at its age (plan D2), with the generic
/// stadiums standing there then ([`stadiums`]; one pulled down or built over is left out).
pub fn for_region(spec: &RegionSpec) -> Vec<Placed> {
    let mut out = for_region_in(table::shipped(), spec);
    out.extend(
        for_region_in(stadiums::shipped(), spec)
            .into_iter()
            .filter(|p| p.stage.state != State::Destroyed),
    );
    out.sort_by(|a, b| a.entry.id.cmp(&b.entry.id));
    out
}

/// The fewest metres a landmark captions from (plan D7): the Sphinx's own shoulder.
pub const CAPTION_RADIUS_MIN_M: f64 = 400.0;
/// The most: a long dam or a city of canals still captions only from nearby.
pub const CAPTION_RADIUS_MAX_M: f64 = 5_000.0;
/// The caption radius as a multiple of the footprint's reach.
const CAPTION_REACH_FACTOR: f64 = 4.0;

/// How far from its anchor (m) a landmark captions (plan D7): scaled by its size.
pub fn caption_radius_m(entry: &Entry) -> f64 {
    (CAPTION_REACH_FACTOR * entry.reach_m()).clamp(CAPTION_RADIUS_MIN_M, CAPTION_RADIUS_MAX_M)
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
    /// Metres from the ground point to the anchor, along the surface.
    pub distance_m: f64,
}

/// The landmarks of `table` standing at `age` whose caption radius holds `geo`, nearest first
/// (ties by ID). Parts of another landmark's scene ([`Entry::part_of`]) don't caption.
pub fn near_in(table: &'static Table, geo: GeoDir, age: YearsBp) -> Vec<Near> {
    let mut out: Vec<Near> = table
        .entries
        .iter()
        .filter(|entry| entry.part_of.is_none())
        .filter_map(|entry| {
            let stage = stage_at(entry, age)?;
            let index = entry.stages.iter().position(|s| std::ptr::eq(s, stage))?;
            let [lat, lon] = entry.anchor;
            let cos = latlon_to_geo(lat, lon).0.dot(geo.0).clamp(-1.0, 1.0);
            let distance_m = cos.acos() * EARTH_RADIUS_KM * 1_000.0;
            (distance_m <= caption_radius_m(entry)).then_some(Near {
                entry,
                stage: index,
                distance_m,
            })
        })
        .collect();
    out.sort_by(|a, b| {
        a.distance_m
            .total_cmp(&b.distance_m)
            .then_with(|| a.entry.id.cmp(&b.entry.id))
    });
    out
}

/// The shipped landmarks within captioning reach of `geo` at `age`, nearest first (plan D7).
pub fn near(geo: GeoDir, age: YearsBp) -> Vec<Near> {
    near_in(table::shipped(), geo, age)
}

#[cfg(test)]
mod tests;

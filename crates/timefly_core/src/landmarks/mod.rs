//! Landmarks (M6, spec §12.3, plan `2026-12-08-landmarks.md`): large human-made features that
//! stand in a region's close-up detail at the stops where they stood, in the stage they were in.
//!
//! This module decides, purely, which landmarks reach a region, in what stage, and where their
//! footprints lie in the region frame (plan D1, D2). The shell draws them.

pub mod table;

pub use table::{Entry, Footprint, Ground, GroundKind, Kind, Stage, State, Table, TableError};

use crate::deep_time::YearsBp;
use crate::geo::{geo_to_render, latlon_to_geo};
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
        // North at the anchor, in the region frame: a point 100 m north of it.
        let Some(north_of) = local(lat + 100.0 / 111_195.0, lon) else {
            continue;
        };
        let north = (north_of - centre).normalize();
        // Clockwise from north seen from above: north is -z, east is +x.
        let (sin, cos) = entry.yaw_deg.to_radians().sin_cos();
        let east = DVec2::new(-north.y, north.x);
        let axis = (north * cos + east * sin).normalize();
        let [l, w] = entry.footprint.rect;
        out.push(Placed {
            entry,
            stage,
            centre,
            axis,
            half: DVec2::new(l / 2.0, w / 2.0),
        });
    }
    out.sort_by(|a, b| a.entry.id.cmp(&b.entry.id));
    out
}

/// The shipped landmarks that reach the region at its age (plan D2).
pub fn for_region(spec: &RegionSpec) -> Vec<Placed> {
    for_region_in(table::shipped(), spec)
}

#[cfg(test)]
mod tests;

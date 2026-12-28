//! Fixtures for the settlement layout's tests, here and in the shell (feature
//! `test-support`): a flat region at a place, and a surveyed road's colliders.

use std::collections::HashMap;
use std::sync::Arc;

use bevy_math::DVec2;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::LodSettings;
use timefly_core::{
    deep_time::{CalendarYear, YearsBp},
    geo::{geo_to_render, latlon_to_geo},
    region::grid::{Field, RegionSpec},
};

use crate::roads::freeway::{Column, Span};
use crate::tiles::{SettlementSource, SettlementTileKey};
use bevy_math::Vec3;

/// A settlement source over a flat region at `lat`, `lon`, its ground `height` m (under water
/// at sea level when negative), today.
pub fn flat_source_at(lat: f64, lon: f64, height: f32) -> SettlementSource {
    flat_source_in(lat, lon, height, CalendarYear::PRESENT)
}

/// [`flat_source_at`] in calendar `year`.
pub fn flat_source_in(lat: f64, lon: f64, height: f32, year: CalendarYear) -> SettlementSource {
    let centre = geo_to_render(latlon_to_geo(lat, lon));
    let field = || {
        let mut field = Field::dry(3, 30_000., vec![height; 9], vec![[0; 4]; 9]);
        if height < 0. {
            field.water_level_m_mut().fill(0.);
        }
        field
    };
    SettlementSource::of(
        Arc::new(RegionGrid {
            spec: RegionSpec {
                inner_res: 3,
                apron_res: 3,
                ..RegionSpec::new(centre, YearsBp::of_year(year.0), 1)
            },
            inner: field(),
            apron: field(),
            boulders: Vec::new(),
        }),
        LodSettings::region(),
        Default::default(),
        None,
    )
}

/// The colliders of the surveyed road `rows` (JSON road rows) projected over `source`'s tile
/// `ix`, with their columns.
pub fn road_obstacles(source: &SettlementSource, ix: i64, rows: &[&str]) -> Vec<Obstacle> {
    use crate::{roads, survey::Survey};
    let mut survey = Survey::default();
    let mut network = roads::Network::default();
    let key = SettlementTileKey { ix, iz: 0 };
    for row in rows {
        let road: roads::Road = serde_json::from_str(row).unwrap();
        road.project(source, key, &mut survey, &mut network, false, None);
    }
    while network.pending() {
        network.step(source, key, &mut survey);
    }
    survey.finish_roof_paint();
    let mut obstacles = Vec::new();
    let mut meshes = HashMap::new();
    for (&(x, z), chunk) in survey.chunks.iter() {
        let origin = DVec2::new(x as f64, z as f64) * crate::survey::CHUNK_M;
        for span in &chunk.freeways {
            if let Some(support) = span.draw(
                origin,
                &mut meshes,
                &mut timefly_geom::Builder::default(),
                &mut obstacles,
            ) {
                support.draw(
                    origin,
                    &mut timefly_geom::Builder::default(),
                    &mut obstacles,
                );
            }
        }
    }
    obstacles
}

/// A 10 m elevated four-lane span 13 m up, on one column, running along z.
pub fn elevated_span() -> Span {
    Span {
        corners: [
            Vec3::new(-5., 13., -8.),
            Vec3::new(5., 13., -8.),
            Vec3::new(5., 13., 8.),
            Vec3::new(-5., 13., 8.),
        ],
        station: 0.,
        length: 10.,
        lanes: 4,
        colour: [70, 74, 78],
        two_way: false,
        deck: true,
        parapets: true,
        openings: Vec::new(),
        lifts: [12.8; 2],
        column: Some(Column {
            top: Vec3::Y * 13.,
            floor: 0.,
            lift: 12.8,
        }),
    }
}

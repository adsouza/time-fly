//! The names of a region's cities, laid over the view while the HUD's minimap shows and the
//! camera is over the fly looking straight down from more than 8 km up, when the ground reads as a
//! map (owner's asks, 2026-12-31). The names and their choice are the globe's; only where they go
//! is found here.

use std::sync::{Arc, Weak};

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;
use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::region::grid::RegionGrid;
use timefly_core::settlement::city_names::NamedCity;

use super::{Borders, LABELS, LabelView, PoliticalMap, Source};
use crate::application::position::{Altitude, FlyAltitude, FlyPlace, ShotWorld};
use crate::application::view::{CloudDensity, DrawnRegion, RegionCamera};
use crate::render_origin::RenderOrigin;
use crate::ui_bridge::Minimap;

/// How far off straight down (degrees) the camera may look and still show the names: what is left
/// of its glide as it swings over the fly.
const STRAIGHT_DOWN_WITHIN_DEG: f32 = 2.0;
/// The names show only from higher than this over the ground (m): below it the buildings
/// themselves show where a city is (owner, 2026-12-31).
const SHOWN_ABOVE_AGL_M: f32 = 8_000.0;
/// The names go once a cloud this dense is in the way.
const CLOUDED_FROM: f32 = 0.5;

/// The cities of the region on screen in its year, biggest first, with where each is
/// (region-local metres).
#[derive(Resource, Default)]
pub(super) struct RegionCities {
    /// The region they were found for.
    grid: Weak<RegionGrid>,
    /// Counts the regions they were found for.
    count: u32,
    cities: Vec<(NamedCity, Vec3)>,
}

/// What decides whether and where a region's names show.
#[derive(SystemParam)]
pub(super) struct RegionLabels<'w, 's> {
    region: Option<Res<'w, DrawnRegion>>,
    origin: Option<Res<'w, RenderOrigin>>,
    cloud: Option<Res<'w, CloudDensity>>,
    altitude: Option<Res<'w, FlyAltitude>>,
    minimap: Query<'w, 's, (&'static ComputedNode, &'static UiGlobalTransform), With<Minimap>>,
    /// The camera is a root entity, so its `Transform` is where it is this frame, against this
    /// frame's render origin; its `GlobalTransform` may still be the last frame's.
    camera: Query<'w, 's, (&'static Camera, &'static Transform), With<RegionCamera>>,
}

impl RegionLabels<'_, '_> {
    /// The minimap's box (logical pixels) while it shows.
    pub(super) fn minimap(&self) -> Option<Rect> {
        let (node, at) = self.minimap.single().ok()?;
        let to_logical = node.inverse_scale_factor();
        (!node.is_empty())
            .then(|| Rect::from_center_size(at.translation * to_logical, node.size() * to_logical))
    }

    /// The view of a region in the present geography from high up and straight above, with the
    /// minimap up.
    pub(super) fn view<'a>(
        &'a self,
        place: &FlyPlace,
        found: &'a RegionCities,
    ) -> Option<LabelView<'a>> {
        let map = self.minimap()?;
        let in_region = place
            .0
            .is_some_and(|p| p.world == ShotWorld::Region && !p.in_a_past_frame());
        let high = matches!(
            self.altitude.as_ref()?.0,
            Some(Altitude::Metres { agl_m, .. }) if agl_m > SHOWN_ABOVE_AGL_M
        );
        let clouded = self.cloud.as_ref().is_some_and(|c| c.0 >= CLOUDED_FROM);
        let (camera, pose) = self.camera.single().ok()?;
        if !in_region || !high || clouded || !camera.is_active || !looks_straight_down(pose) {
            return None;
        }
        let grid = &self.region.as_ref()?.grid;
        (found.grid.as_ptr() == Arc::as_ptr(grid)).then_some(())?;
        Some(LabelView {
            camera,
            pose: GlobalTransform::from(*pose),
            size: camera.logical_viewport_size()?,
            limit: LABELS,
            source: Source::Region(found.count),
            cities: &found.cities,
            origin: Some(
                self.origin
                    .as_ref()
                    .map_or_else(RenderOrigin::default, |o| **o),
            ),
            // The readouts stand in one column with the map, over it.
            hud: Some(Rect {
                min: Vec2::new(map.min.x, 0.0),
                max: map.max,
            }),
        })
    }
}

fn looks_straight_down(pose: &Transform) -> bool {
    pose.forward().y <= -STRAIGHT_DOWN_WITHIN_DEG.to_radians().cos()
}

/// Finds the drawn region's cities once for each region, while the minimap shows.
pub(super) fn find_region_cities(
    region: RegionLabels,
    map: Res<PoliticalMap>,
    surveys: Res<Assets<Borders>>,
    mut found: ResMut<RegionCities>,
) {
    let Some(grid) = region
        .minimap()
        .and(region.region.as_ref())
        .map(|r| &r.grid)
        .filter(|grid| found.grid.as_ptr() != Arc::as_ptr(grid))
    else {
        return;
    };
    let Some(survey) = map.globe.as_ref().and_then(|h| surveys.get(h)) else {
        return;
    };
    *found = RegionCities {
        grid: Arc::downgrade(grid),
        count: found.count.wrapping_add(1),
        cities: cities_in(survey, grid),
    };
}

/// The cities on the region's `grid` or the apron round it in its year, each at the ground's
/// height or the sea's.
fn cities_in(survey: &Borders, grid: &RegionGrid) -> Vec<(NamedCity, Vec3)> {
    let frame = grid.spec.frame().basis();
    let cities = survey
        .names
        .at(&survey.survey, grid.spec.snapshot.date(), true);
    cities
        .into_iter()
        .filter_map(|city| {
            let dir = geo_to_render(latlon_to_geo(city.lat, city.lon));
            let (x, z) = frame.dir_to_local(dir)?;
            let ground_m = grid
                .inner
                .height_at(x, z)
                .or_else(|| grid.apron.height_at(x, z))?;
            Some((city, Vec3::new(x as f32, ground_m.max(0.0), z as f32)))
        })
        .collect()
}

#[cfg(test)]
mod tests;

//! Which years a nymph may travel to from where it swims ([`read_years`]), and where its water is
//! then ([`Below`]): the same river, lake or canal, or the nearest sea.

use bevy::math::DVec2;
use bevy::prelude::*;
use timefly_core::deep_time::YearsBp;
use timefly_core::flight::dive::Water;
use timefly_core::flight::years_here::YearsHere;
use timefly_core::geo::RenderDir;
use timefly_core::hydrology::open_sea::{SeaMap, shipped_sea};
use timefly_core::hydrology::same_water::{Body, SameWater, covered_stops, shipped_same_water};
use timefly_core::landmarks::canals::{holds_water, reach_at};
use timefly_core::region::grid::RegionSpec;

use crate::application::dive::DiveState;
use crate::application::view::{Canals, DrawnRegion, OpenYears};
use crate::fly_camera::FlyState;

// The tables hold the waters that are deep enough to dive in.
const _: () = assert!(
    timefly_core::hydrology::same_water::HOLDS_NYMPH_M
        == timefly_core::flight::dive::DIVE_MIN_DEPTH_M
);

/// The water is looked up afresh once the nymph has swum this far (m).
const READ_EVERY_M: f64 = 400.0;

/// The tables of where water is at every stop: the shipped ones unless a test gives its own.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct WaterTables {
    pub same: Option<&'static SameWater>,
    pub sea: Option<&'static SeaMap>,
}

impl WaterTables {
    fn same(&self) -> &'static SameWater {
        self.same.unwrap_or_else(shipped_same_water)
    }

    pub(super) fn sea(&self) -> &'static SeaMap {
        self.sea.unwrap_or_else(shipped_sea)
    }
}

/// What the years open to the nymph were last read for.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct ReadFor {
    spec: RegionSpec,
    at: DVec2,
    /// Its kind of water, without its width.
    kind: std::mem::Discriminant<Water>,
    reach: Option<String>,
    /// Whether it is in a park's pool.
    pool: bool,
}

/// Reads which years are open to the nymph from the water it is in; every one in the air.
pub(super) fn read_years(
    dive: Option<Res<DiveState>>,
    region: Option<Res<DrawnRegion>>,
    canals: Option<Res<Canals>>,
    fly: Res<FlyState>,
    tables: Res<WaterTables>,
    mut years: ResMut<OpenYears>,
    mut last: Local<Option<ReadFor>>,
) {
    let water = dive.as_ref().and_then(|d| d.view());
    let Some((water, region)) = water.zip(region) else {
        *last = None;
        years.set_if_neq(OpenYears::default());
        return;
    };
    if dive.is_some_and(|d| d.travel_s.is_some()) {
        // On its way: what was open where it set out stays so until it is there.
        return;
    }
    let at = DVec2::new(fly.pos_m.x, fly.pos_m.z);
    let pieces = canals.as_deref().map_or(&[][..], |c| &c.pieces);
    let pool = canals.as_deref().and_then(|c| c.channels.pool(at));
    let now = ReadFor {
        spec: region.grid.spec,
        at,
        kind: std::mem::discriminant(&water.kind),
        reach: reach_at(pieces, at).map(str::to_owned),
        pool: pool.is_some(),
    };
    let known = last.as_ref().is_some_and(|l| {
        (l.spec, l.kind, &l.reach, l.pool) == (now.spec, now.kind, &now.reach, now.pool)
            && l.at.distance(at) < READ_EVERY_M
    });
    if known {
        return;
    }
    let here = now.spec.frame().local_to_dir(at.x, at.y);
    let stop = now.spec.snapshot;
    let elsewhen = |body| YearsHere::only(tables.same().elsewhen(body, here, stop));
    years.set_if_neq(OpenYears(match (&now.reach, water.kind) {
        (Some(reach), _) => {
            YearsHere::only(years_of(here, stop, |to| holds_water(reach, to.year())))
        }
        (None, Water::Lake) if let Some(pool) = pool => {
            YearsHere::only(years_of(here, stop, |to| pool.stands(to)))
        }
        (None, Water::River { .. }) => elsewhen(Body::River),
        (None, Water::Lake) => elsewhen(Body::Lake),
        (None, Water::Canal) => YearsHere::Shut,
        (None, Water::Sea) => YearsHere::Every,
    }));
    *last = Some(now);
}

/// The stops at which a water that people dug `holds` water: it never moves.
fn years_of(
    here: RenderDir,
    now: YearsBp,
    holds: impl Fn(YearsBp) -> bool,
) -> Vec<(YearsBp, Option<RenderDir>)> {
    covered_stops()
        .into_iter()
        .map(|stop| (stop, (stop == now || holds(stop)).then_some(here)))
        .collect()
}

/// What a time change needs to know of a nymph's water.
#[derive(Clone, Copy)]
pub(super) struct Below<'a> {
    pub years: &'a YearsHere,
    pub tables: &'a WaterTables,
}

impl Below<'_> {
    /// Where to build the region at the stop `to` for the nymph: where its own water is then; in
    /// the sea, the nearest sea to where `crust` has carried its place `from`.
    pub fn carried(
        &self,
        from: RenderDir,
        to: YearsBp,
        crust: impl FnOnce() -> Option<RenderDir>,
    ) -> Option<RenderDir> {
        match self.years {
            YearsHere::Every => {
                let at = crust().unwrap_or(from);
                Some(self.tables.sea().near(at, to).unwrap_or(at))
            }
            years => years.place(to),
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use timefly_core::flight::dive::{Column, Dive};
    use timefly_core::landmarks::canals::{State, for_region, shipped_courses};
    use timefly_core::landmarks::channels::Channels;
    use timefly_core::terrain::LodSettings;

    use super::*;
    use crate::application::dive::WaterHere;
    use crate::terrain::tests::scene::region;

    /// Every canal of Amsterdam opens the years it held water in, today's among them, and none
    /// before the first was dug.
    #[test]
    fn a_canal_offers_the_years_since_it_was_dug() {
        let grid = region(52.3745, 4.8845, 2026, |_, _| 1.0);
        let pieces = for_region(shipped_courses(), &grid.spec);
        let mut offered = 0;
        for piece in pieces.iter().filter(|p| p.look.state == State::Water) {
            let at = piece.points[piece.points.len() / 2];
            let mut world = World::new();
            let camera = world.spawn_empty().id();
            world.insert_resource(DrawnRegion {
                grid: grid.clone(),
                camera,
                settings: LodSettings::region(),
                holds_cloud: false,
            });
            world.insert_resource(Canals {
                channels: Channels::new(&pieces),
                pieces: pieces.clone(),
            });
            let column = Column {
                bed_m: -2.5,
                level_m: 0.0,
            };
            world.insert_resource(DiveState {
                dive: Dive::Under { held_s: 0.0 },
                water: Some(WaterHere::new(column, Water::Canal, -1.0)),
                ..default()
            });
            world.insert_resource(FlyState {
                pos_m: bevy::math::DVec3::new(at.x, -1.0, at.y),
                ..default()
            });
            world.init_resource::<WaterTables>();
            world.init_resource::<OpenYears>();
            world.run_system_once(read_years).unwrap();
            let open = &world.resource::<OpenYears>().0;
            assert!(open.open(grid.spec.snapshot), "{}: {open:?}", piece.reach);
            assert!(!open.open(YearsBp(1_000.0)), "{}: {open:?}", piece.reach);
            offered += usize::from(open.open(YearsBp(250.0)));
        }
        assert!(offered > 5, "{offered} canals go back to 1776");
    }
}

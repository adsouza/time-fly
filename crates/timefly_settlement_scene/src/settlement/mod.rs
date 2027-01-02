//! Settlements in region worlds (M5 plan D7, Task 12): the sites and layouts of
//! [`timefly_core::settlement`], streamed in tiles around the camera and drawn with the kit of
//! the culture that built them.
//!
//! - [`kits`]: the kit families (`data/culture/kits.json`): each culture's materials and forms,
//!   with their references.
//! - [`textures`]: the kit textures, generated in code (O16): a colour and a
//!   normal-and-roughness layer per surface, with mips, in two texture arrays.
//! - [`meshes`]: the building forms, generated in code as unit solids, and the block tier's box.
//! - [`material`]: the settlement material and shader (`settlement.wesl`), one per kit (R8).
//! - [`tiles`]: the settlement tiles streamed around the camera (placement itself is the core's,
//!   pure), and the reservation they hand the plants.
//! - [`pools`]: each placed tile's buildings drawn in two tiers, the caps, and the colliders.
//!
//! The far tier (beyond the block range) is the block tier itself, one instanced box (ruling
//! R8), so there is no merged far mesh. [`SettlementPlugin`] is all of it;
//! [`add_headless_settlement_systems`] the same without the renderer, for tests.

use crate::scene::RoadMeshSystems;
use crate::scene::{PlantTileSystems, PlantViewSystems};
pub use timefly_settlement::finishes;
mod ads;
mod baseball;
pub mod buses;
pub mod campfires;
mod chimney_smoke;
mod courts;
mod covers;
mod crowds;
pub mod cyclists;
mod darks;
pub mod docks;
pub mod farm_work;
mod golf;
pub mod homes;
mod kiosks;
mod kites;
pub use timefly_settlement::kits;
mod livestock;
mod mapped_roofs;
mod marina;
mod newspapers;
mod oilfields;
mod patterns;
mod players;
pub mod playgrounds;
mod prints;
/// Every farm animal in each coat and pose (the `animal_sheet` example).
pub use livestock::sheet as livestock_sheet;
mod markers;
pub mod material;
pub use timefly_settlement::meshes;
pub mod pools;
pub mod power;
mod road_surfaces;
pub mod roads;
pub mod scooters;
mod shop_paint;
mod shop_signs;
pub mod shops;
pub mod skateboards;
mod soccer;
pub mod solar;
mod stepped;
mod street_detail;
mod street_signs;
mod subway_stairs;
pub mod survey;
pub mod textures;
pub mod tiles;
pub mod trucks;
pub mod wind;

#[cfg(test)]
mod layout_tests;
#[cfg(test)]
#[path = "tests/scene.rs"]
pub(crate) mod scene_tests;
#[cfg(test)]
mod tests;

use bevy::prelude::*;

use crate::diagnostics::aspects::DiagnosticsAppExt;
use crate::region::RegionSnapshotChanged;
use crate::render_origin::RenderOriginSystems;

pub use crowds::{LoneBuildingCrowd, building_crowd_layout};
pub use pools::{SettlementAssets, SettlementBuilding, SettlementTileEntity};
pub use tiles::{SettlementSettings, SettlementTileSystems, SettlementTiles, SettlementsReady};

pub use timefly_settlement::reach::{
    BUILDING_FULL_RANGE_M, CITY_BAND_M, CITY_NEAR_RANGE_M, TIER_BAND_M,
};
pub use timefly_settlement::street_trees::StreetTree;

/// Settlements: the material, the assets and the streaming.
pub struct SettlementPlugin;

impl Plugin for SettlementPlugin {
    #[tracing::instrument(name = "SettlementPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        // The paved roads' asphalt is the landmarks' (`landmarks::surface`).
        crate::landmarks::surface::register(app);
        app.init_asset::<survey::Pack>()
            .init_asset_loader::<survey::Loader>()
            .add_systems(
                PostUpdate,
                (
                    survey::draw.in_set(RoadMeshSystems),
                    roads::columns::refresh.after(RoadMeshSystems),
                    mapped_roofs::paint,
                    golf::paint,
                )
                    .after(SettlementTileSystems)
                    .before(RenderOriginSystems),
            )
            .add_plugins((
                material::SettlementMaterialPlugin,
                markers::SettlementMarkersPlugin,
                crowds::SettlementCrowdDrawPlugin,
                power::WiresPlugin,
            ))
            .init_resource::<crate::scene::RegionAssetTurn>()
            .add_systems(Update, warm_settlement_tables_later.run_if(may_warm_tables))
            .add_systems(
                Startup,
                (
                    kites::load.after(pools::load_settlement_assets),
                    livestock::load,
                )
                    .run_if(not(resource_exists::<crate::scene::GlobeRenderStatus>)),
            )
            .add_systems(
                Update,
                (
                    kites::load
                        .run_if(resource_exists::<SettlementAssets>)
                        .run_if(not(resource_exists::<kites::KiteAssets>)),
                    livestock::load.run_if(not(resource_exists::<livestock::LivestockAssets>)),
                )
                    .run_if(resource_exists::<crate::scene::GlobeRenderStatus>)
                    .run_if(crate::scene::region_assets_due),
            )
            .add_systems(
                PostUpdate,
                (
                    kites::fly,
                    playgrounds::draw,
                    playgrounds::spray_water,
                    chimney_smoke::draw,
                    oilfields::draw,
                    wind::draw,
                    solar::draw,
                    power::draw,
                    courts::draw,
                    courts::players::come_and_go,
                    (baseball::draw, baseball::open, baseball::come_and_go).chain(),
                    (soccer::draw, soccer::come_and_go).chain(),
                    ads::billboards::draw,
                    kiosks::change,
                    marina::draw,
                    street_detail::draw,
                )
                    .after(SettlementTileSystems)
                    .before(RenderOriginSystems),
            )
            .add_plugins((
                homes::HomesPlugin,
                shops::ShopsPlugin,
                campfires::CampfiresPlugin,
            ))
            .init_resource::<buses::Buses>()
            .init_resource::<cyclists::Cyclists>()
            .init_resource::<scooters::Scooters>()
            .init_resource::<skateboards::Skateboards>()
            .init_resource::<trucks::Trucks>()
            .init_resource::<trucks::look::Looks>()
            .init_resource::<docks::Docks>()
            .init_resource::<farm_work::FarmWork>()
            .init_resource::<wind::WindDrawn>()
            .init_resource::<solar::SolarDrawn>()
            .init_resource::<power::PowerDrawn>()
            .add_systems(
                Update,
                (
                    buses::drive,
                    buses::spin,
                    cyclists::ride,
                    scooters::ride,
                    skateboards::ride,
                    trucks::drive,
                    docks::work,
                    farm_work::drive,
                )
                    .after(crate::terrain::TerrainSceneSystems)
                    .before(crate::scene::obstacles::ObstacleSystems),
            )
            .init_resource::<kiosks::KioskScreens>()
            .add_systems(
                Update,
                (
                    ads::print_sheet,
                    courts::players::sound,
                    baseball::sound,
                    soccer::sound,
                    prints::lay,
                ),
            )
            .add_systems(
                PostUpdate,
                (
                    livestock::swish_tails,
                    livestock::peck_heads,
                    wind::turn,
                    courts::players::play,
                    baseball::play,
                    soccer::play,
                )
                    .before(bevy::transform::TransformSystems::Propagate),
            );
        add_settlement_systems(app);
    }
}

/// Works out the tables settlement placement reads once (the kits, the documented sites, and
/// each culture region's profile: about 240 ms in the cloud, M5 Task 18), so that the first
/// tile placed does not pay for them: a frame's worth on the web, where placement runs on the
/// main thread for [`tiles::WEB_SETTLEMENT_BUDGET_MS`] a frame.
pub fn warm_settlement_tables() {
    TABLES.into_iter().for_each(|(_, warm)| warm());
}

/// What [`warm_settlement_tables`] works out, a part at a time.
const TABLES: [(&str, fn()); 4] = [
    ("settlement_table_kits", || {
        kits::shipped_kits();
    }),
    ("settlement_table_sites", || {
        timefly_core::settlement::shipped_sites();
    }),
    ("settlement_table_regions", || {
        timefly_core::culture::regions::Regions::shipped();
    }),
    ("settlement_table_profiles", || {
        timefly_core::settlement::coverage::shipped_profiles();
    }),
];

fn should_warm_tables(on_web: bool, worker_active: bool, on_globe: bool, packed_in: bool) -> bool {
    !on_web || (!worker_active && on_globe && packed_in)
}

/// At once, natively. On the web not before the globe is up, and skipped while the region worker
/// is active (it parses the settlement tables itself).
fn may_warm_tables(status: Option<Res<crate::scene::GlobeRenderStatus>>) -> bool {
    use crate::scene::GlobeRenderStatus::Interactive;
    let on_globe = status.is_some_and(|status| matches!(*status, Interactive { .. }));
    let worker_active = cfg!(target_arch = "wasm32") && crate::region::worker::active();
    should_warm_tables(
        cfg!(target_arch = "wasm32"),
        worker_active,
        on_globe,
        timefly_core::packed::all_in(),
    )
}

/// [`warm_settlement_tables`] once: natively on a thread of its own, on the web (no threads) a part
/// a frame.
fn warm_settlement_tables_later(mut done: Local<usize>) {
    if cfg!(target_arch = "wasm32") {
        if let Some((name, warm)) = TABLES.get(*done) {
            let timer = crate::scene::AssetLoadTimer::start();
            warm();
            timer.finish(name);
        }
        *done += 1;
    } else if *done == 0 {
        std::thread::spawn(warm_settlement_tables);
        *done = 1;
    }
}

/// Everything but the renderer (headless tests): the app needs `Assets<Mesh>`, `Assets<Image>`
/// and `Assets<SettlementMaterial>`, and a [`crate::scene::PlantView`] the test writes.
pub fn add_headless_settlement_systems(app: &mut App) {
    add_settlement_systems(app);
    app.world_mut()
        .resource_mut::<SettlementSettings>()
        .block_crowds = false;
}

fn add_settlement_systems(app: &mut App) {
    crate::clock::add_load_clock(app);
    crowds::add_building_crowd_systems(app);
    app.add_message::<RegionSnapshotChanged>()
        .init_resource::<SettlementSettings>()
        .init_resource::<SettlementTiles>()
        .init_resource::<crate::scene::DrawnSettlements>()
        .init_resource::<crate::scene::BuildingConstruction>()
        .init_resource::<crate::scene::NearbySettlement>()
        .init_resource::<pools::CapState>()
        .init_resource::<crate::scene::obstacles::BoxObstacles>()
        .init_resource::<crate::scene::RegionAssetTurn>()
        .add_domain_event::<SettlementsReady>()
        .add_systems(
            Startup,
            pools::load_settlement_assets
                .run_if(not(resource_exists::<crate::scene::GlobeRenderStatus>)),
        )
        .add_systems(
            Update,
            pools::load_settlement_assets
                .run_if(resource_exists::<crate::scene::GlobeRenderStatus>)
                .run_if(not(resource_exists::<SettlementAssets>))
                .run_if(crate::scene::region_assets_due),
        )
        .configure_sets(
            PostUpdate,
            SettlementTileSystems
                .after(PlantViewSystems)
                .before(PlantTileSystems)
                .before(RenderOriginSystems),
        )
        .add_systems(
            PostUpdate,
            (
                tiles::stream_settlement_tiles,
                pools::install_settlement_tiles,
                pools::apply_caps,
                pools::detail_street_blocks,
                pools::fade_blocks_at_cap,
                pools::publish_drawn,
            )
                .chain()
                .in_set(SettlementTileSystems),
        )
        .add_systems(
            PostUpdate,
            tiles::paint_clearings
                .after(SettlementTileSystems)
                .before(PlantTileSystems),
        );
}

#[cfg(test)]
mod warm_tests {
    use super::should_warm_tables;

    #[test]
    fn skips_main_thread_warming_on_web_when_worker_is_active() {
        assert!(should_warm_tables(false, true, false, false));
        assert!(!should_warm_tables(true, true, true, true));
        assert!(!should_warm_tables(true, false, false, true));
        assert!(!should_warm_tables(true, false, true, false));
        assert!(should_warm_tables(true, false, true, true));
    }
}

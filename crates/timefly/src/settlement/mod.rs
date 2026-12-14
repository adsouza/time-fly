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

mod finishes;
mod industry;
pub(crate) use industry::SHORE_HEIGHT_M;
mod kites;
pub mod kits;
mod livestock;
mod mapped_roofs;
pub mod playgrounds;
/// Every farm animal in each coat and pose (the `animal_sheet` example).
pub use livestock::sheet as livestock_sheet;
mod frontages;
mod markers;
pub mod material;
pub mod meshes;
pub mod pools;
mod roads;
mod suburbs;
mod survey;
pub(crate) use survey::RoadDecks;
pub mod textures;
pub mod tiles;

#[cfg(test)]
mod tests;

use bevy::prelude::*;

use crate::diagnostics::aspects::DiagnosticsAppExt;
use crate::plants::tiles::{PlantTileSystems, sync_plant_view};
use crate::region::RegionSnapshotChanged;
use crate::render_origin::RenderOriginSystems;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct RoadMeshSystems;

pub use pools::{SettlementAssets, SettlementBuilding, SettlementTileEntity};
pub use tiles::{SettlementSettings, SettlementTileSystems, SettlementTiles, SettlementsReady};

/// Buildings draw their full form within this distance (m; plan constants).
pub const BUILDING_FULL_RANGE_M: f32 = 600.0;
/// Buildings draw as blocks out to this distance (m; plan constants).
pub const BUILDING_BLOCK_RANGE_M: f32 = 12_000.0;
/// The full and block tiers crossfade over this band (m), centred on the full range.
pub const TIER_BAND_M: f32 = 40.0;
/// A city district's houses give way to its street blocks' boxes here (m; city fabric, the
/// middle band): the houses draw inside it, the boxes beyond, out to the block range. At 1.5 km
/// London's 1776 houses alone (about 2,800 a km²) filled the 20,000-building cap.
pub const CITY_NEAR_RANGE_M: f32 = 1_000.0;
/// The houses and the block boxes crossfade over this band (m), centred on the near range.
pub const CITY_BAND_M: f32 = 100.0;

/// Settlements: the material, the assets and the streaming.
pub struct SettlementPlugin;

impl Plugin for SettlementPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset::<survey::Pack>()
            .init_asset_loader::<survey::Loader>()
            .add_systems(
                PostUpdate,
                (
                    survey::draw.in_set(RoadMeshSystems),
                    roads::columns::refresh.after(RoadMeshSystems),
                    mapped_roofs::paint,
                )
                    .after(SettlementTileSystems)
                    .before(RenderOriginSystems),
            )
            .add_plugins((
                material::SettlementMaterialPlugin,
                markers::SettlementMarkersPlugin,
            ))
            .add_systems(
                Startup,
                (
                    start_warming_settlement_tables,
                    kites::load.after(pools::load_settlement_assets),
                    livestock::load,
                ),
            )
            .add_systems(
                PostUpdate,
                (kites::fly, playgrounds::draw)
                    .after(SettlementTileSystems)
                    .before(RenderOriginSystems),
            )
            .add_systems(
                PostUpdate,
                (livestock::swish_tails, livestock::peck_heads)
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
    kits::shipped_kits();
    timefly_core::settlement::shipped_sites();
    timefly_core::settlement::coverage::shipped_profiles();
}

/// [`warm_settlement_tables`] at startup: natively on a thread of its own, on the web (no
/// threads) while the globe loads.
fn start_warming_settlement_tables() {
    #[cfg(target_arch = "wasm32")]
    warm_settlement_tables();
    #[cfg(not(target_arch = "wasm32"))]
    std::thread::spawn(warm_settlement_tables);
}

/// Everything but the renderer (headless tests): the app needs `Assets<Mesh>`, `Assets<Image>`
/// and `Assets<SettlementMaterial>`, and a [`crate::plants::PlantView`] the test writes.
pub fn add_headless_settlement_systems(app: &mut App) {
    add_settlement_systems(app);
}

fn add_settlement_systems(app: &mut App) {
    crate::clock::add_load_clock(app);
    app.add_message::<RegionSnapshotChanged>()
        .init_resource::<SettlementSettings>()
        .init_resource::<SettlementTiles>()
        .init_resource::<pools::CapState>()
        .init_resource::<crate::plants::obstacles::BoxObstacles>()
        .add_domain_event::<SettlementsReady>()
        .add_systems(Startup, pools::load_settlement_assets)
        .configure_sets(
            PostUpdate,
            SettlementTileSystems
                .after(sync_plant_view)
                .before(PlantTileSystems)
                .before(RenderOriginSystems),
        )
        .add_systems(
            PostUpdate,
            (
                tiles::stream_settlement_tiles,
                pools::install_settlement_tiles,
                pools::apply_caps,
                pools::fade_blocks_at_cap,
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

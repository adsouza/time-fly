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

pub mod kits;
pub mod material;
pub mod meshes;
pub mod pools;
pub mod textures;
pub mod tiles;

#[cfg(test)]
mod tests;

use bevy::prelude::*;

use crate::diagnostics::aspects::DiagnosticsAppExt;
use crate::plants::tiles::{PlantTileSystems, sync_plant_view};
use crate::region::RegionSnapshotChanged;
use crate::render_origin::RenderOriginSystems;

pub use pools::{SettlementAssets, SettlementBuilding, SettlementTileEntity};
pub use tiles::{SettlementSettings, SettlementTileSystems, SettlementTiles, SettlementsReady};

/// Buildings draw their full form within this distance (m; plan constants).
pub const BUILDING_FULL_RANGE_M: f32 = 600.0;
/// Buildings draw as blocks out to this distance (m; plan constants).
pub const BUILDING_BLOCK_RANGE_M: f32 = 12_000.0;
/// The full and block tiers crossfade over this band (m), centred on the full range.
pub const TIER_BAND_M: f32 = 40.0;

/// Settlements: the material, the assets and the streaming.
pub struct SettlementPlugin;

impl Plugin for SettlementPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(material::SettlementMaterialPlugin);
        add_settlement_systems(app);
    }
}

/// Everything but the renderer (headless tests): the app needs `Assets<Mesh>`, `Assets<Image>`
/// and `Assets<SettlementMaterial>`, and a [`crate::plants::PlantView`] the test writes.
pub fn add_headless_settlement_systems(app: &mut App) {
    add_settlement_systems(app);
}

fn add_settlement_systems(app: &mut App) {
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
            )
                .chain()
                .in_set(SettlementTileSystems),
        );
}

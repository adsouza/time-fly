//! Streaming settlement tiles around the fly (M5 plan D7, Task 12): the shell over
//! [`timefly_core::settlement`].
//!
//! - **What is needed.** Square tiles of [`SETTLEMENT_TILE_M`] on a grid from the region's
//!   centre, every one whose nearest point is within [`BUILDING_BLOCK_RANGE_M`] of the camera
//!   along the ground ([`needed_settlement_tiles`]), nearest first.
//! - **Placing** ([`place_settlement_tile`], pure): the tile's sites ([`sites_in`]), each laid out
//!   ([`layout`]) and turned into the region's frame ([`SettlementField`]), each building seated
//!   on the drawn ground (the lowest of its centre and corners, less [`BUILDING_EMBED_M`]).
//!   Natively one [`AsyncComputeTaskPool`] task per tile, at most [`MAX_SETTLEMENT_TILES_IN_FLIGHT`]
//!   at once. On the web the region worker places them ([`timefly_settlement::remote`]), at most
//!   [`MAX_AWAITED`] asked for at once; without it they are placed on the main thread while the
//!   frame's budget lasts ([`paced_budget`] of [`WEB_SETTLEMENT_BUDGET_MS`]), a step of a job at
//!   a time and those without a town first where the nearest town is far off ([`super::stepped`]).
//! - **Stale results.** Every placement carries the generation it was started in; clearing
//!   (a new grid, a snapshot change, leaving the region) starts a new generation, and a result of
//!   another generation is dropped ([`SettlementTiles::accepts`]).
//! - **Drawing** ([`super::pools`]): a placed tile gets one entity anchored at its corner and, under
//!   it, each building twice: its form's full mesh out to [`BUILDING_FULL_RANGE_M`] and the block
//!   tier's box from there to [`BUILDING_BLOCK_RANGE_M`], crossfading over [`TIER_BAND_M`]. A
//!   recorded city's district ([`Band`]) draws its houses out to [`CITY_NEAR_RANGE_M`] only, and
//!   one box per street block ([`Layout::masses`]) from there out, crossfading over
//!   [`CITY_BAND_M`].
//! - **Reservation.** Plants keep off footprints and paths: a plant tile is placed with the
//!   [`SettlementField`] of every settlement tile whose sites can reach it
//!   ([`SettlementTiles::field_for`]), and waits until those are placed.
//! - **Clearing.** A new grid, a [`RegionSnapshotChanged`] or no region despawns every tile, so
//!   no building of the old region or era survives; tiles no longer needed are despawned.
//! - **Reporting.** [`SettlementsReady`] once each time every needed tile is placed after a change.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use bevy::math::DVec2;
use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};

use crate::landuse::LandUse;
use timefly_core::region::grid::RegionGrid;
use timefly_core::settlement::city::footprint;
use timefly_core::settlement::{SettlementField, SiteOrigin};

use super::stepped::{Placed, StepClock, Stepped, Wanted, reaches_trees};
use super::{BUILDING_FULL_RANGE_M, CITY_BAND_M, TIER_BAND_M};
use crate::region::RegionSnapshotChanged;
use crate::scene::PlantView;
use crate::scene::{BUILDING_BLOCK_RANGE_M, SETTLEMENT_TILE_M};
use crate::terrain::clearings::{CLEARING_BUCKET_M, TerrainClearings};
use crate::work::paced_budget;
use timefly_settlement::remote::{FrameKeys, MAX_AWAITED, SourceParts};
use timefly_settlement::street_detail::Piece;
use timefly_settlement::street_trees::StreetTree;
use timefly_settlement::survey::CHUNK_M;
pub use timefly_settlement::tiles::*;

/// How settlements are placed.
#[derive(Resource, Clone, Debug, PartialEq)]
pub struct SettlementSettings {
    /// Natively async tasks; on the web (or in tests) time-boxed placement on the main thread.
    pub budgeted: Option<Duration>,
    /// The most full meshes drawn, preferring mapped buildings and then distance.
    pub full_cap: usize,
    /// The most blocks drawn, ranked by apparent size with a mapped preference.
    pub block_cap: usize,
    /// Draw block-tier buildings via instanced vertex-buffer crowds instead of one entity each.
    pub block_crowds: bool,
}

impl SettlementSettings {
    /// Platform-appropriate settlement caps and placement mode. WebGL2 uses tighter full-tier
    /// caps so nearby buildings stay within mobile/ANGLE draw-call and buffer budgets while
    /// instanced block crowds carry the skyline.
    pub fn for_platform(web: bool, webgl: bool, mobile: bool) -> Self {
        let (full_cap, block_cap) = match (web, webgl, mobile) {
            (_, true, true) => (200, 3_500),
            (_, true, false) => (500, 6_000),
            (true, false, _) => (3_000, 10_000),
            // From 900 m over a big city some 55,000 blocks are in range: with fewer, the near
            // suburbs take them all and the far side of the city isn't drawn.
            (false, false, _) => (6_000, 60_000),
        };
        SettlementSettings {
            budgeted: web.then(|| Duration::from_secs_f64(WEB_SETTLEMENT_BUDGET_MS / 1000.0)),
            full_cap,
            block_cap,
            block_crowds: true,
        }
    }
}

impl Default for SettlementSettings {
    fn default() -> Self {
        SettlementSettings::for_platform(
            cfg!(target_arch = "wasm32"),
            cfg!(all(feature = "webgl", target_arch = "wasm32")),
            crate::region::worker::on_mobile(),
        )
    }
}

/// Domain event: every needed settlement tile is placed after a change, drawing `buildings`.
#[derive(Message, Copy, Clone, Debug, PartialEq, Eq)]
pub struct SettlementsReady {
    pub tiles: u32,
    pub buildings: u32,
}

/// A placed tile and its entity.
pub struct ShownTile {
    pub key: SettlementTileKey,
    /// Maximum building height (m) in this tile, for coarse frustum culling.
    pub max_height_m: f32,
    /// Full-detail buildings with a kite launch point in unit mesh space.
    pub kite_roofs: std::collections::BTreeMap<usize, Vec3>,
    /// Stockyards and the livestock each keeps.
    pub pens: std::collections::BTreeMap<usize, timefly_core::settlement::farms::Livestock>,
    pub layout: Arc<TileLayout>,
    /// Its reservation field (its sites' footprints and paths).
    pub field: Arc<SettlementField>,
    /// Its buildings laid out for the caps ([`super::pools`]).
    pub(super) ranking: timefly_settlement::ranking::Ranking,
    /// Its buildings' colliders, one chunk of [`crate::scene::obstacles::BoxObstacles`].
    pub obstacles: Arc<[timefly_core::flight::obstacles::Obstacle]>,
    pub entity: Entity,
    /// Each building's full and block entities, in the layout's order: only while drawn in that
    /// tier (`super::pools::apply_caps`). Under `block_crowds`, active block slots hold
    /// `Entity::PLACEHOLDER`.
    pub full: Vec<Option<Entity>>,
    pub block: Vec<Option<Entity>>,
    /// Per-building hidden flag when drawn via block crowds (`Entity::PLACEHOLDER`).
    pub block_hidden: Vec<bool>,
    /// Both tiers count, including entities hidden within the keep margin.
    pub(super) occupied_slots: usize,
}

impl ShownTile {
    /// Its street trees within `rect` ([`timefly_settlement::street_trees`]).
    pub fn street_trees(
        &self,
        rect: &timefly_core::vegetation::lattice::TileRect,
    ) -> impl Iterator<Item = &StreetTree> + use<'_> {
        let lo = DVec2::from(rect.min_m);
        let hi = lo + rect.size_m;
        let [c0, c1] = [lo, hi].map(|p| (p / CHUNK_M).floor().as_ivec2());
        (c0.x..=c1.x)
            .flat_map(move |x| (c0.y..=c1.y).map(move |z| (x, z)))
            .filter_map(|cell| self.layout.survey.chunks.get(&cell))
            .flat_map(|c| &c.street)
            .filter_map(move |piece| match piece {
                Piece::StreetTree(t) => {
                    let p = DVec2::new(f64::from(t.at.x), f64::from(t.at.z));
                    (p.cmpge(lo).all() && p.cmplt(hi).all()).then_some(t)
                }
                _ => None,
            })
    }
}

impl ShownTile {
    pub(super) fn drawing(&self) -> bool {
        self.layout.buildings.is_empty() || self.occupied_slots != 0
    }

    /// `layout` at `key`, of no buildings.
    #[cfg(test)]
    pub(super) fn bare(world: &mut World, key: SettlementTileKey, layout: TileLayout) -> Self {
        Self {
            key,
            max_height_m: 0.0,
            kite_roofs: default(),
            pens: default(),
            layout: Arc::new(layout),
            field: default(),
            ranking: default(),
            obstacles: Arc::from([]),
            entity: world.spawn_empty().id(),
            full: Vec::new(),
            block: Vec::new(),
            block_hidden: Vec::new(),
            occupied_slots: 0,
        }
    }
}

/// The streamed settlement tiles (module docs).
#[derive(Resource, Default)]
pub struct SettlementTiles {
    pub(super) grid: Option<Arc<RegionGrid>>,
    /// Bumped by every clear: a placement of another generation is stale.
    pub generation: u64,
    pub shown: HashMap<SettlementTileKey, ShownTile>,
    /// Bumped whenever a tile joins or leaves `shown`: the caps re-rank on a change of it, not
    /// on Bevy's change flag, which the streaming systems raise every frame they look at the
    /// tiles.
    pub(super) shown_revision: u64,
    placing: HashMap<SettlementTileKey, Task<(u64, TileLayout)>>,
    /// The tiles asked of the web's worker.
    remote: Remote,
    /// Placed but not yet drawn (time-boxed, or a task's result before the install).
    pub(super) ready: Vec<(u64, SettlementTileKey, TileLayout)>,
    /// The tiles being placed a step at a time (time-boxed placement).
    stepped: Stepped,
    /// How long the last frame's time-boxed placement took.
    pub frame_placing: Duration,
    /// The longest time-boxed step of late, decaying by [`STEP_ESTIMATE_DECAY`] a frame.
    longest_step: Duration,
    awaiting: Option<timefly_core::region::grid::RegionSpec>,
    source: Option<SettlementSource>,
    /// [`SettlementTiles::field_for`]'s fields by the settlement tiles they read and whether
    /// they carry the works ([`FieldKey`]), until one of those tiles changes.
    fields: std::sync::Mutex<HashMap<FieldKey, Arc<SettlementField>>>,
    /// Whether the needed tiles have all been placed since the last change.
    settled: bool,
    pub(super) dirty: bool,
    /// The grid or membership of the drawn set changed since publication.
    pub(super) draw_dirty: bool,
    /// Total settlement tiles currently needed around the camera.
    pub(super) needed_tiles: u32,
    /// Needed tiles already shown at their wanted detail level.
    pub(super) placed_tiles: u32,
    /// `(settled, total)` survey pack bundles currently tracked for active tiles.
    pub(super) survey_packs: (u32, u32),
}

/// Progress counters from the latest `apply_caps` pass for [`crate::scene::BuildingConstruction`].
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct SpawnStatus {
    pub(super) spawned_full: u32,
    pub(super) remaining_full: u32,
    pub(super) spawned_blocks: u32,
    pub(super) remaining_blocks: u32,
}

impl SpawnStatus {
    pub(super) const fn pending(self) -> bool {
        self.remaining_full > 0 || self.remaining_blocks > 0
    }
}

#[derive(Copy, Clone, Debug, Default)]
struct ConstructionInputs {
    has_grid: bool,
    assets_loaded: bool,
    settled: bool,
    ready_has_buildings: bool,
    shown_has_buildings: bool,
    inflight: bool,
    placed_tiles: u32,
    needed_tiles: u32,
    survey_packs: (u32, u32),
    spawns: SpawnStatus,
}

fn choose_construction_stage(
    input: ConstructionInputs,
) -> Option<crate::scene::BuildingConstructionStage> {
    use crate::scene::BuildingConstructionStage as Stage;

    if !input.has_grid {
        return None;
    }
    if !input.assets_loaded && (input.shown_has_buildings || input.ready_has_buildings) {
        Some(Stage::LoadingModels)
    } else if input.spawns.remaining_full > 0 {
        Some(Stage::SpawningBuildings {
            done: input.spawns.spawned_full,
            total: input
                .spawns
                .spawned_full
                .saturating_add(input.spawns.remaining_full),
        })
    } else if input.spawns.remaining_blocks > 0 {
        Some(Stage::PopulatingSkyline {
            done: input.spawns.spawned_blocks,
            total: input
                .spawns
                .spawned_blocks
                .saturating_add(input.spawns.remaining_blocks),
        })
    } else if input.ready_has_buildings {
        Some(Stage::InstallingTiles {
            done: input.placed_tiles.min(input.needed_tiles),
            total: input.needed_tiles,
        })
    } else if !input.settled && input.shown_has_buildings {
        let (packs_done, packs_total) = input.survey_packs;
        if input.inflight {
            Some(Stage::PlacingTiles {
                done: input.placed_tiles.min(input.needed_tiles),
                total: input.needed_tiles,
            })
        } else if packs_done < packs_total {
            Some(Stage::LoadingSurveys {
                done: packs_done,
                total: packs_total,
            })
        } else {
            None
        }
    } else {
        None
    }
}

impl SettlementTiles {
    /// Whether settlement tiles or throttled building spawns are actively constructing buildings
    /// in the current region, and the current granular phase (empty regions with no buildings
    /// return `BuildingConstruction::default()`).
    pub(super) fn construction_status(
        &self,
        assets_loaded: bool,
        spawns: SpawnStatus,
    ) -> crate::scene::BuildingConstruction {
        let ready_has_buildings = self
            .ready
            .iter()
            .any(|(_, _, layout)| !layout.buildings.is_empty());
        let shown_has_buildings = self
            .shown
            .values()
            .any(|tile| !tile.layout.buildings.is_empty());
        let inflight =
            !self.placing.is_empty() || !self.remote.asked.is_empty() || !self.stepped.is_empty();
        let stage = choose_construction_stage(ConstructionInputs {
            has_grid: self.grid.is_some(),
            assets_loaded,
            settled: self.settled,
            ready_has_buildings,
            shown_has_buildings,
            inflight,
            placed_tiles: self.placed_tiles,
            needed_tiles: self.needed_tiles,
            survey_packs: self.survey_packs,
            spawns,
        });
        crate::scene::BuildingConstruction {
            active: stage.is_some(),
            stage,
        }
    }
    /// Follows the region: drops the tiles when the snapshot changes or a new grid arrives
    /// (reading the new grid's land-use steps and the Great Wall's course into a fresh source),
    /// and waits (false) while the changed snapshot's grid is not yet the view's.
    fn follow(
        &mut self,
        view: &PlantView,
        changed_to: Option<timefly_core::region::grid::RegionSpec>,
        landuse: Option<&LandUse>,
        wall: &crate::landmarks::wall_scene::WallData,
        commands: &mut Commands,
    ) -> bool {
        if let Some(spec) = changed_to
            && self.grid.as_ref().is_none_or(|g| g.spec != spec)
        {
            info!(
                tiles = self.shown.len(),
                "settlement tiles cleared: a snapshot change"
            );
            self.clear(commands);
            self.awaiting = (view.grid.spec != spec).then_some(spec);
        }
        if self.awaiting.is_some_and(|spec| view.grid.spec != spec) {
            return false;
        }
        self.awaiting = None;
        if !self
            .grid
            .as_ref()
            .is_some_and(|g| Arc::ptr_eq(g, &view.grid))
        {
            if self.grid.is_some() {
                info!(
                    tiles = self.shown.len(),
                    "settlement tiles cleared: a new region grid"
                );
            }
            self.clear(commands);
            self.grid = Some(view.grid.clone());
            // The region waited for the steps its age reads, so they are loaded now unless they
            // failed (then the settlements, like the region, read no HYDE).
            let age = view.grid.spec.snapshot;
            let steps = landuse.map_or_else(Default::default, |l| l.steps_for(age));
            // The Great Wall keeps houses off its course once it has loaded (it loads at start).
            let wall_sections = wall.sections();
            self.source = Some(SettlementSource::of(
                view.grid.clone(),
                view.settings,
                steps,
                wall_sections,
            ));
        }
        true
    }

    /// Despawns the shown tiles not in `keep` and drops their placements.
    fn evict(
        &mut self,
        keep: &std::collections::HashSet<SettlementTileKey>,
        commands: &mut Commands,
    ) {
        let evicted: Vec<SettlementTileKey> = self
            .shown
            .keys()
            .filter(|k| !keep.contains(k))
            .copied()
            .collect();
        for k in evicted {
            if let Some(t) = self.shown.remove(&k) {
                self.shown_revision += 1;
                self.draw_dirty |= t.drawing();
                self.forget_fields_reading(k);
                commands.entity(t.entity).despawn();
                self.dirty = true;
            }
        }
        self.placing.retain(|k, _| keep.contains(k));
        self.remote.asked.retain(|k, _| keep.contains(k));
        self.ready.retain(|(_, k, _)| keep.contains(k));
    }

    /// Drops close-range geometry on already-shown tiles that moved past the keep thresholds.
    fn downgrade_far_tiles(&mut self, camera: DVec2) {
        for (&key, tile) in &mut self.shown {
            let dist = key.distance_m(camera);
            let detail = tile.layout.survey.detail;
            if dist > CHUNK_KEEP_M && detail >= TileDetail::Chunks {
                let layout = Arc::make_mut(&mut tile.layout);
                layout.survey.chunks = Default::default();
                layout.survey.detail = TileDetail::Far;
            } else if dist > STREET_KEEP_M && detail == TileDetail::Street {
                let layout = Arc::make_mut(&mut tile.layout);
                let chunks = Arc::make_mut(&mut layout.survey.chunks);
                for chunk in chunks.values_mut() {
                    chunk.street = Vec::new();
                }
                layout.survey.detail = TileDetail::Chunks;
            }
        }
    }

    /// Whether a result of `generation` belongs to the current one.
    pub fn accepts(&self, generation: u64) -> bool {
        generation == self.generation
    }

    /// Whether every needed tile has been placed and drawn since the last change.
    pub fn settled(&self) -> bool {
        self.settled
    }

    /// Whether tile `key`'s buildings have started to draw for `grid`: it is shown, placed from
    /// `grid`, and has spawned a building (or has none to wait for). On the web a town's tiles
    /// are placed a millisecond a frame, so its land-use colour shows seconds before its houses;
    /// the town's ambient murmur waits for this (`crate::audio::beds`).
    pub fn drawing(&self, grid: &Arc<RegionGrid>, key: SettlementTileKey) -> bool {
        self.grid.as_ref().is_some_and(|g| Arc::ptr_eq(g, grid))
            && self.shown.get(&key).is_some_and(ShownTile::drawing)
    }

    /// The region grid the tiles are placed from.
    pub fn grid(&self) -> Option<&Arc<RegionGrid>> {
        self.grid.as_ref()
    }

    /// What the tiles are placed from.
    pub fn source(&self) -> Option<&SettlementSource> {
        self.source.as_ref()
    }

    /// The shown tiles over `rect` whose streets are laid in detail.
    pub fn streets_over(
        &self,
        rect: &timefly_core::vegetation::lattice::TileRect,
    ) -> impl Iterator<Item = &ShownTile> {
        let lo = DVec2::from(rect.min_m);
        let [k0, k1] = [lo, lo + rect.size_m].map(|p| {
            let k = (p / SETTLEMENT_TILE_M).floor();
            SettlementTileKey {
                ix: k.x as i64,
                iz: k.y as i64,
            }
        });
        tiles_in(k0, k1)
            .filter_map(|key| self.shown.get(&key))
            .filter(|t| t.layout.survey.detail.street())
    }

    /// The street pieces in the squares ([`CHUNK_M`]) within `reach` (m) of `at`, whichever tile
    /// laid them: a street may run far past its own tile's edge.
    pub fn street_near(&self, at: DVec2, reach: f64) -> impl Iterator<Item = &Piece> {
        let [lo, hi] = [-reach, reach].map(|r| ((at + r) / CHUNK_M).floor().as_ivec2());
        let cells = (lo.x..=hi.x).flat_map(move |x| (lo.y..=hi.y).map(move |z| (x, z)));
        cells
            .flat_map(|cell| {
                let laid = self.shown.values();
                laid.filter_map(move |t| t.layout.survey.chunks.get(&cell))
            })
            .flat_map(|c| &c.street)
    }

    /// The tiles shown.
    pub fn shown(&self) -> impl Iterator<Item = (&SettlementTileKey, &ShownTile)> {
        self.shown.iter()
    }

    /// Name the closest documented settlement under the fly, or the city whose built cells it crosses.
    pub fn settlement_name_near(
        &self,
        place: &crate::application::position::Place,
    ) -> Option<&str> {
        use timefly_core::geo::{geo_to_render, latlon_to_geo};
        use timefly_core::settlement::sites::angle_m;
        let source = self.source.as_ref()?;
        let age = source.grid.spec.snapshot;
        if age.0 != place.era_years {
            return None;
        }
        let here = geo_to_render(latlon_to_geo(place.lat_deg, place.lon_deg));
        self.shown
            .values()
            .flat_map(|tile| &tile.layout.sites)
            .filter_map(|(site, _)| {
                let SiteOrigin::Documented(index) = site.origin else {
                    return None;
                };
                let record = &source.documented[index];
                let distance = angle_m(here.0, site.centre.0);
                (distance <= record.radius_m() + 100.).then_some((distance, index, record))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
            .map(|(_, _, r)| r.name_at(age))
            .or_else(|| {
                source
                    .city_footprints
                    .iter()
                    .find(|city| footprint::covers(std::slice::from_ref(city), here, 0.0))
                    .map(|city| city.name.as_str())
            })
    }

    /// The reservation for plant tile `rect` (region-local) on `grid`: the sites of every shown
    /// tile within [`SITE_REACH_M`] of it, or `None` while one of those tiles is not yet placed,
    /// or while the settlements are not yet placed from `grid` itself (after a snapshot change
    /// they wait for the new grid, and plants placed meanwhile would keep off nothing: the Fiji
    /// render's trees stood among the houses).
    ///
    /// The field depends only on the settlement tiles that reach `rect` and on whether the works
    /// touch it, and thousands of plant tiles share those (a 4 km settlement tile holds 62,500
    /// ground tiles), so it is built once per [`FieldKey`] and kept until one of its tiles
    /// changes. Building it for each plant tile cloned every site of a city's tiles each time and
    /// stalled the frame for hundreds of milliseconds while a city loaded (checkpoint B,
    /// 2026-12-10: 372 ms at Paris in 1929).
    pub fn field_for(
        &self,
        rect: timefly_core::vegetation::lattice::TileRect,
        grid: &Arc<RegionGrid>,
    ) -> Option<Option<Arc<SettlementField>>> {
        let source = self
            .source
            .as_ref()
            .filter(|s| Arc::ptr_eq(&s.grid, grid))?;
        let (k0, k1) = reaching_range(rect);
        let mut any_sites = false;
        for key in tiles_in(k0, k1) {
            let layout = &self.shown.get(&key)?.layout;
            any_sites |= !layout.sites.is_empty() || layout.survey.reservations().next().is_some();
        }
        let lo = DVec2::from(rect.min_m);
        let works = source.works.touches(lo - 20.0, lo + rect.size_m + 20.0);
        if !any_sites && !works {
            return Some(None);
        }
        let key = FieldKey { k0, k1, works };
        let mut fields = self
            .fields
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(field) = fields.get(&key) {
            return Some(Some(field.clone()));
        }
        let mut sites = Vec::new();
        for k in tiles_in(k0, k1) {
            sites.extend(self.shown.get(&k)?.layout.sites.iter().cloned());
        }
        let basis = source.grid.spec.frame().basis();
        let surveys = tiles_in(k0, k1)
            .filter_map(|k| self.shown.get(&k))
            .flat_map(|tile| tile.layout.survey.reservations().cloned())
            .collect();
        let mapped = tiles_in(k0, k1)
            .filter_map(|k| self.shown.get(&k))
            .flat_map(|tile| tile.layout.mapped_playgrounds.iter());
        let windy = tiles_in(k0, k1)
            .filter_map(|k| self.shown.get(&k))
            .flat_map(|tile| tile.layout.survey.wind.iter())
            .filter_map(timefly_settlement::wind::Placed::open_round);
        let under_lines = tiles_in(k0, k1)
            .filter_map(|k| self.shown.get(&k))
            .flat_map(|tile| tile.layout.survey.under_lines.iter().copied());
        let grounds = tiles_in(k0, k1)
            .filter_map(|k| self.shown.get(&k))
            .flat_map(|tile| tile.layout.mapped_grounds.iter());
        let field = SettlementField::new(&basis, &sites)
            .with_land_cover(source.grid.surveyed_land())
            .with_surveys(surveys)
            .with_playgrounds(mapped)
            .with_grounds(grounds)
            .with_windy(windy.chain(under_lines));
        let field = Arc::new(if works {
            field.with_works(source.works.clone())
        } else {
            field
        });
        fields.insert(key, field.clone());
        Some(Some(field))
    }

    /// Forgets the kept fields ([`SettlementTiles::field_for`]) that read tile `key`: it was
    /// shown or taken away.
    pub(super) fn forget_fields_reading(&mut self, key: SettlementTileKey) {
        self.fields
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .retain(|k, _| !k.reads(key));
    }

    /// Whether [`SettlementTiles::field_for`] would answer for `rect` (every settlement tile that
    /// can reach it is placed, for `grid`), without building the field.
    pub fn placed_for(
        &self,
        rect: timefly_core::vegetation::lattice::TileRect,
        grid: &Arc<RegionGrid>,
    ) -> bool {
        self.source
            .as_ref()
            .is_some_and(|s| Arc::ptr_eq(&s.grid, grid))
            && reaching_tiles(rect).all(|key| self.shown.contains_key(&key))
    }

    /// Despawns every tile and starts a new generation.
    pub(super) fn clear(&mut self, commands: &mut Commands) {
        self.remote = Remote::default();
        for (_, t) in self.shown.drain() {
            commands.entity(t.entity).despawn();
        }
        self.shown_revision += 1;
        self.placing.clear();
        self.ready.clear();
        self.stepped.clear();
        self.generation += 1;
        self.draw_dirty = true;
        self.grid = None;
        self.source = None;
        self.fields
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clear();
        self.settled = false;
        self.dirty = true;
        self.needed_tiles = 0;
        self.placed_tiles = 0;
        self.survey_packs = (0, 0);
    }
}

/// On WebGL2, coalesce clearing uploads while settlement tiles stream in so each arriving tile
/// does not re-upload `CLEARING_SLOTS` and spoil overlapping ground tiles every frame.
const CLEARINGS_COALESCE_TILES: u64 = 8;

fn should_flush_clearings(
    last: Option<(u64, u64, [f64; 2])>,
    now: (u64, u64, [f64; 2]),
    settled: bool,
    coalesce: bool,
) -> bool {
    if last == Some(now) {
        return false;
    }
    if !coalesce || settled {
        return true;
    }
    let Some((last_gen, last_rev, last_centre)) = last else {
        return true;
    };
    last_gen != now.0
        || last_centre != now.2
        || last_rev == 0
        || now.1.saturating_sub(last_rev) >= CLEARINGS_COALESCE_TILES
}

/// Hands the shown tiles' clearings to the terrain's paint ([`TerrainClearings`]), so no field
/// parcel or painted forest runs under a settlement (as no tree stands in its clearing), with
/// the paint's window round the camera, snapped to its buckets. Rebuilt only when the shown
/// tiles, their generation or the window change.
pub(super) fn paint_clearings(
    tiles: Res<SettlementTiles>,
    view: Option<Res<PlantView>>,
    clearings: Option<ResMut<TerrainClearings>>,
    mut last: Local<Option<(u64, u64, [f64; 2])>>,
) {
    let Some(mut clearings) = clearings else {
        return;
    };
    let Some(view) = view else {
        *last = None;
        clearings.set(Vec::new(), [0.0; 2]);
        return;
    };
    let side = f64::from(CLEARING_BUCKET_M);
    let centre = [view.camera_local_m.x, view.camera_local_m.z].map(|c| (c / side).round() * side);
    let signature = (tiles.generation, tiles.shown_revision, centre);
    if !should_flush_clearings(
        *last,
        signature,
        tiles.settled(),
        cfg!(all(feature = "webgl", target_arch = "wasm32")),
    ) {
        return;
    }
    let mut keys: Vec<SettlementTileKey> = tiles.shown.keys().copied().collect();
    keys.sort_unstable();
    // Landmarks first: their footprints and shoulders carry no field or painted canopy either.
    // Their wide edges wander, where a village's stays near its houses. A wild precinct is no
    // clearing: the works grade took its fields out of the land use, and its forest stays.
    // Those that are mown lawn come first, then the paved, as the paint is told only how many.
    let landmark_rects = |lawn: bool, paved: bool| {
        let landmarks = tiles.source.iter().flat_map(|s| s.works.landmarks());
        landmarks
            .filter(move |l| [l.entry.ground.lawn, l.entry.ground.paved] == [lawn, paved])
            .flat_map(|l| {
                let open = l.open_ground();
                landmark_clearings(l)
                    .into_iter()
                    .chain(open.iter().map(area_clearing).collect::<Vec<_>>())
            })
    };
    let mut rects: Vec<_> = landmark_rects(true, false).collect();
    let lawns = rects.len();
    rects.extend(landmark_rects(false, true));
    let grounds = [lawns, rects.len() - lawns];
    rects.extend(
        landmark_rects(false, false).chain(
            tiles
                .source
                .iter()
                .flat_map(|s| s.works.open_areas().map(area_clearing)),
        ),
    );
    let wandering = rects.len();
    // The Great Wall's verge near the camera: the ground its crops and houses keep off
    // (`WALL_RESERVE_M`) carries no field paint either, so no ploughed strip or lane runs on
    // under the wall (Tony, 2026-12-08). Farther off the strip is under a few pixels, and the
    // paint's rect budget is shared with the villages.
    rects.extend(
        tiles
            .source
            .iter()
            .flat_map(|s| wall_verges(&s.works, &s.grid, centre)),
    );
    // A skyline's open ground (Central Park) is grass, not the land use's fields, which no
    // building hides there.
    rects.extend(tiles.source.iter().flat_map(|s| {
        timefly_core::settlement::city::skyline::open_ground(
            &s.grid.spec.frame().basis(),
            s.grid.spec.snapshot,
        )
    }));
    let verges = rects.len() - wandering;
    // The city districts' paved ground, which the paint lays under their houses.
    let paved: Vec<u32> = keys
        .iter()
        .flat_map(|k| tiles.shown[k].field.paved().iter())
        .filter(|(r, _)| (r.centre[0] - centre[0]).hypot(r.centre[1] - centre[1]) < PAVED_RANGE_M)
        .map(|&(r, code)| {
            rects.push(r);
            code
        })
        .collect();
    // The ringed temple cities' rings, one square each on its temple, however many tiles its
    // districts lie in.
    let mut rings = Vec::new();
    for k in &keys {
        for &r in tiles.shown[k].field.rings() {
            timefly_core::settlement::field::add_ring(&mut rings, r);
        }
    }
    let ring_count = rings.len();
    rects.extend(rings);
    // The bazaar streets, one rect each, however many districts they cross.
    let mut bazaars = Vec::new();
    for k in &keys {
        for &r in tiles.shown[k].field.bazaars() {
            timefly_core::settlement::field::add_ring(&mut bazaars, r);
        }
    }
    let bazaar_count = bazaars.len();
    rects.extend(bazaars);
    // The villages' and towns' clearings, each the outline round its houses.
    let mut outlines = vec![None; rects.len()];
    for k in &keys {
        for (r, o) in tiles.shown[k].field.painted_land() {
            rects.push(*r);
            outlines.push(o.copied());
        }
    }
    let farms = keys
        .iter()
        .flat_map(|k| tiles.shown[k].field.farms().iter().copied())
        .collect();
    clearings.set_land(
        rects,
        outlines,
        wandering,
        grounds,
        verges,
        paved,
        [ring_count, bazaar_count],
        farms,
        centre,
    );
    *last = Some(signature);
}

/// The streaming's set (in `PostUpdate`, before the anchors are placed).
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SettlementTileSystems;

/// Lists, places and evicts the settlement tiles (module docs); [`super::pools`] draws them.
pub(super) fn stream_settlement_tiles(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    (settings, time): (Res<SettlementSettings>, Res<Time<Real>>),
    mut tiles: ResMut<SettlementTiles>,
    mut snapshots: MessageReader<RegionSnapshotChanged>,
    mut ready: MessageWriter<SettlementsReady>,
    (landuse, wall, mut packs, rails): (
        Option<Res<LandUse>>,
        crate::landmarks::wall_scene::WallData,
        super::survey::SurveyPacks,
        Option<Res<crate::railways::RailReservations>>,
    ),
) {
    let changed_to = snapshots.read().last().map(|m| m.spec);
    let tiles = &mut *tiles;
    let Some(view) = view else {
        tiles.awaiting = None;
        packs.clear();
        if tiles.grid.is_some() {
            info!(
                tiles = tiles.shown.len(),
                "settlement tiles cleared: no region"
            );
            tiles.clear(&mut commands);
        }
        return;
    };
    if !tiles.follow(&view, changed_to, landuse.as_deref(), &wall, &mut commands) {
        return;
    }
    let Some(mut source) = tiles.source.clone() else {
        return;
    };
    if let Some(rails) = rails
        && waits_for_rails(
            view.grid.spec.snapshot.year(),
            source
                .works
                .landmarks()
                .any(crate::railways::carries_tracks),
        )
    {
        // Wait for the same tile resolution as the tree stream so new
        // procedural houses cannot be cached across a surveyed right of way.
        let Some(field) = rails.for_grid(&view.grid) else {
            return;
        };
        source.rails = Some(field);
    }
    let camera = DVec2::new(view.camera_local_m.x, view.camera_local_m.z);
    let needed = needed_settlement_tiles(camera, f64::from(BUILDING_BLOCK_RANGE_M));
    // Evict what is no longer needed (and its placement).
    let keep: std::collections::HashSet<SettlementTileKey> = needed.iter().map(|n| n.0).collect();
    packs.retain(tiles.generation, &keep);
    tiles.evict(&keep, &mut commands);
    tiles.downgrade_far_tiles(camera);

    // Finished tasks.
    let mut finished = Vec::new();
    for (k, task) in tiles.placing.iter_mut() {
        if let Some(result) = block_on(poll_once(task)) {
            finished.push((*k, result));
        }
    }
    for (k, (g, layout)) in finished {
        tiles.placing.remove(&k);
        tiles.ready.push((g, k, layout));
    }

    // Start or step placements, nearest first.
    match settings.budgeted {
        Some(_) if step_remote(tiles, &mut packs, &source, &needed) => {}
        Some(budget) => {
            let budget = paced(tiles, &needed, budget, time.delta());
            step_budgeted(tiles, &mut packs, &source, &needed, camera, budget);
        }
        None => start_tasks(tiles, &mut packs, &source, &needed),
    }
    let active = active_tile_details(tiles, &needed);
    packs.release_idle(&active);
    tiles.needed_tiles = needed.len() as u32;
    tiles.placed_tiles = needed.len().saturating_sub(active.len()) as u32;
    tiles.survey_packs = packs.pack_counts();

    // Report once every needed tile is placed at its wanted detail after a change.
    let all = active.is_empty()
        && tiles.ready.is_empty()
        && tiles.placing.is_empty()
        && tiles.remote.asked.is_empty()
        && tiles.stepped.is_empty();
    if tiles.dirty {
        tiles.settled = false;
        tiles.dirty = false;
    }
    if all && !tiles.settled {
        tiles.settled = true;
        let buildings = tiles
            .shown
            .values()
            .map(|t| t.layout.buildings.len())
            .sum::<usize>();
        ready.write(SettlementsReady {
            tiles: tiles.shown.len() as u32,
            buildings: buildings as u32,
        });
    }
}

/// Report skipped frames at the same boundary in both execution modes.
fn finish_tile(job: TileJob) -> TileLayout {
    warn_skipped(&job.inputs.failures);
    job.finish()
}

fn warn_skipped(failures: &[timefly_settlement::survey::FrameFailure]) {
    for failure in failures {
        warn!(pack = %failure.pack, frame = failure.index, error = %failure.reason, "skipping invalid survey frame");
    }
}

/// The frame's budget, when the last frame took `frame`: on the web a share of it.
fn paced(
    tiles: &SettlementTiles,
    needed: &[(SettlementTileKey, f64)],
    budget: Duration,
    frame: Duration,
) -> Duration {
    if cfg!(target_arch = "wasm32") {
        paced_budget(budget, frame, holds_plants_up(tiles, needed))
    } else {
        budget
    }
}

/// Whether trees in sight wait for a settlement tile ([`SettlementTiles::field_for`]).
pub(super) fn holds_plants_up(
    tiles: &SettlementTiles,
    needed: &[(SettlementTileKey, f64)],
) -> bool {
    needed
        .iter()
        .any(|(k, d)| reaches_trees(*d) && !tiles.shown.contains_key(k))
}

/// Lists tiles that are pending, pack-waiting, placing, or upgrading to a higher detail level.
fn active_tile_details(
    tiles: &SettlementTiles,
    needed: &[(SettlementTileKey, f64)],
) -> Vec<(SettlementTileKey, TileDetail)> {
    needed
        .iter()
        .filter_map(|(k, d)| {
            let wanted = wanted_detail(*d);
            tiles
                .shown
                .get(k)
                .is_none_or(|t| t.layout.survey.detail < wanted)
                .then_some((*k, wanted))
        })
        .collect()
}

/// A tile no step or task has started on, and not yet shown at `wanted` detail.
fn pending(tiles: &SettlementTiles, k: &SettlementTileKey, wanted: TileDetail) -> bool {
    tiles
        .shown
        .get(k)
        .is_none_or(|t| t.layout.survey.detail < wanted)
        && !tiles.placing.contains_key(k)
        && !tiles.remote.asked.contains_key(k)
        && !tiles
            .ready
            .iter()
            .any(|(_, r, layout)| r == k && layout.survey.detail >= wanted)
}

/// The tiles asked of the web's worker ([`crate::region::worker`]), which places them on a thread
/// of its own where the page has a millisecond a frame for them.
#[derive(Default)]
struct Remote {
    /// The settlements' id there, once they are sent.
    settlements: Option<u32>,
    frames: FrameKeys,
    asked: HashMap<SettlementTileKey, crate::region::worker::TileRun>,
    /// The worker can't place this region's tiles: the page does.
    refused: bool,
}

impl Remote {
    /// The settlements' id in the worker, sending them first where it has not got them.
    fn settle(&mut self, source: &SettlementSource) -> Option<u32> {
        if self.settlements.is_some() {
            return self.settlements;
        }
        if source.loaded_walls {
            return None;
        }
        self.settlements =
            crate::region::worker::settle(&source.grid.spec, &source.landuse, || {
                SourceParts::of(source).to_bytes()
            });
        self.settlements
    }
}

/// Takes in the tiles the worker has placed, one a frame, and asks it for the nearest pending
/// ones. False where there is no worker for them, or it could not place one: then the page
/// places the region's tiles itself.
fn step_remote(
    tiles: &mut SettlementTiles,
    packs: &mut super::survey::SurveyPacks,
    source: &SettlementSource,
    needed: &[(SettlementTileKey, f64)],
) -> bool {
    if tiles.remote.refused {
        return false;
    }
    let Some(settlements) = tiles.remote.settle(source) else {
        return false;
    };
    // Whatever the page had begun before the worker could take over.
    tiles.stepped.clear();
    let back = tiles
        .remote
        .asked
        .iter_mut()
        .find_map(|(k, run)| Some((*k, run.poll()?)));
    if let Some((key, tile)) = back {
        tiles.remote.asked.remove(&key);
        let read = tile.map_err(|e| e.to_string()).and_then(|(bytes, ms)| {
            let (layout, failures) =
                timefly_settlement::remote::read_tile(&bytes).map_err(|e| e.to_string())?;
            Ok((layout, failures, ms))
        });
        match read {
            Ok((layout, failures, ms)) => {
                warn_skipped(&failures);
                debug!(?key, ms, "settlement tile placed by the worker");
                tiles.ready.push((tiles.generation, key, layout));
            }
            Err(error) => {
                warn!(
                    ?key,
                    error, "the worker could not place a settlement tile: placing here"
                );
                tiles.remote = Remote {
                    refused: true,
                    ..Default::default()
                };
                return false;
            }
        }
    }
    for (k, d) in needed {
        if tiles.remote.asked.len() >= MAX_AWAITED {
            break;
        }
        let wanted = wanted_detail(*d);
        if !pending(tiles, k, wanted) {
            continue;
        }
        let Some(inputs) = packs.frames_for(source, *k, wanted) else {
            continue;
        };
        let request = tiles
            .remote
            .frames
            .request(*k, wanted, &inputs, source.rails.as_deref())
            .to_bytes();
        if let Some(run) = crate::region::worker::TileRun::ask(settlements, request) {
            tiles.remote.asked.insert(*k, run);
        }
    }
    true
}

/// Steps the pending tiles' jobs while `budget` lasts, in the order [`super::stepped`] says.
fn step_budgeted(
    tiles: &mut SettlementTiles,
    packs: &mut super::survey::SurveyPacks,
    source: &SettlementSource,
    needed: &[(SettlementTileKey, f64)],
    camera: DVec2,
    budget: Duration,
) {
    let mut waiting: Vec<Wanted> = needed
        .iter()
        .map(|&(k, d)| (k, d, wanted_detail(d)))
        .filter(|(k, _, wanted)| pending(tiles, k, *wanted))
        .collect();
    // Out of range, or shown at the detail it wants after all.
    tiles.stepped.keep_only(&waiting);
    let mut start = |(key, _, detail): Wanted| {
        let inputs = packs.for_tile(source, key, detail)?;
        let mut job = TileJob::with_detail(source, key, detail);
        job.inputs = inputs;
        Some(job)
    };
    let mut clock = StepClock::new(budget, tiles.longest_step);
    let near: Vec<Wanted> = waiting
        .iter()
        .filter(|(k, d, _)| reaches_trees(*d) && !tiles.shown.contains_key(k))
        .copied()
        .collect();
    if tiles
        .stepped
        .look_through(&near, source, &mut clock, &mut start)
    {
        tiles.stepped.order(&mut waiting, camera);
        for tile in waiting {
            match tiles
                .stepped
                .place(tile, source, &mut clock, || start(tile))
            {
                Placed::Done(job) => {
                    tiles
                        .ready
                        .push((tiles.generation, tile.0, finish_tile(*job)));
                }
                Placed::Waits => {}
                Placed::Spent => break,
            }
        }
    }
    tiles.frame_placing = clock.spent();
    tiles.longest_step = clock.longest;
}

/// Starts a placement task for each pending needed tile, nearest first, up to
/// [`MAX_SETTLEMENT_TILES_IN_FLIGHT`].
fn start_tasks(
    tiles: &mut SettlementTiles,
    packs: &mut super::survey::SurveyPacks,
    source: &SettlementSource,
    needed: &[(SettlementTileKey, f64)],
) {
    let generation = tiles.generation;
    for (k, d) in needed {
        if tiles.placing.len() >= MAX_SETTLEMENT_TILES_IN_FLIGHT {
            break;
        }
        let wanted = wanted_detail(*d);
        if pending(tiles, k, wanted) {
            let Some(inputs) = packs.for_tile(source, *k, wanted) else {
                continue;
            };
            let source = source.clone();
            let key = *k;
            let task = AsyncComputeTaskPool::get().spawn(async move {
                let mut job = TileJob::with_detail(&source, key, wanted);
                job.inputs = inputs;
                // Yield between steps: a task dropped when its region is left (or its tile
                // evicted) then stops at its next step instead of running to the end.
                while !job.step(&source) {
                    bevy::tasks::futures_lite::future::yield_now().await;
                }
                (generation, finish_tile(job))
            });
            tiles.placing.insert(key, task);
        }
    }
}

/// The full tier's range and the block tier's for a building of `band`, with transition
/// distances scaled by `lod_scale` while keeping [`BUILDING_BLOCK_RANGE_M`] and its outer fade
/// band unchanged. On WebGL2 ([`crate::scene::SUDDEN_LODS`]) switches abruptly with empty fade
/// margins so Bevy omits `VISIBILITY_RANGE_DITHER` (`discard`) and preserves TBDR hidden-surface
/// removal.
pub fn tier_ranges_scaled(
    band: Band,
    lod_scale: f32,
) -> (
    bevy::camera::visibility::VisibilityRange,
    bevy::camera::visibility::VisibilityRange,
) {
    tier_ranges_scaled_for(band, lod_scale, crate::scene::SUDDEN_LODS)
}

fn tier_ranges_scaled_for(
    band: Band,
    lod_scale: f32,
    sudden: bool,
) -> (
    bevy::camera::visibility::VisibilityRange,
    bevy::camera::visibility::VisibilityRange,
) {
    use bevy::camera::visibility::VisibilityRange;
    let s = lod_scale.clamp(crate::scene::MODEL_LOD_MIN, 1.0);
    let f = BUILDING_FULL_RANGE_M * s;
    let (start, end) = band.block_reach_scaled(s);
    if sudden {
        return (
            VisibilityRange::abrupt(0.0, f),
            VisibilityRange::abrupt(start, end),
        );
    }
    let half = (TIER_BAND_M * s) / 2.0;
    let city = (CITY_BAND_M * s) / 2.0;
    let start_margin = if start == f {
        f - half..f + half
    } else {
        start - city..start + city
    };
    let end_margin = if end == BUILDING_BLOCK_RANGE_M {
        end - 2.0 * TIER_BAND_M..end
    } else {
        end - city..end + city
    };
    (
        VisibilityRange {
            start_margin: 0.0..0.0,
            end_margin: f - half..f + half,
            use_aabb: false,
        },
        VisibilityRange {
            start_margin,
            end_margin,
            use_aabb: false,
        },
    )
}

/// The full tier's range and the block tier's for a building of `band`: they share the band at
/// [`BUILDING_FULL_RANGE_M`], so one fades in as the other fades out, with no gap. A city
/// district's houses and its block boxes share the band at [`CITY_NEAR_RANGE_M`] the same way.
pub fn tier_ranges(
    band: Band,
) -> (
    bevy::camera::visibility::VisibilityRange,
    bevy::camera::visibility::VisibilityRange,
) {
    tier_ranges_scaled(band, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clearings_coalesce_during_webgl_streaming_and_flush_on_boundaries() {
        let c0 = [0.0, 0.0];
        let c1 = [2_000.0, 0.0];
        // Unchanged signature never flushes.
        assert!(!should_flush_clearings(
            Some((1, 2, c0)),
            (1, 2, c0),
            false,
            true
        ));
        assert!(!should_flush_clearings(
            Some((1, 2, c0)),
            (1, 2, c0),
            true,
            false
        ));
        // Without coalescing every change flushes immediately.
        assert!(should_flush_clearings(
            Some((1, 1, c0)),
            (1, 2, c0),
            false,
            false
        ));
        // First flush (None or last_rev == 0) always runs immediately.
        assert!(should_flush_clearings(None, (1, 1, c0), false, true));
        assert!(should_flush_clearings(
            Some((1, 0, c0)),
            (1, 1, c0),
            false,
            true
        ));
        // Intermediate tiles coalesce until CLEARINGS_COALESCE_TILES arrive.
        for rev in 2..CLEARINGS_COALESCE_TILES + 1 {
            let want = rev == CLEARINGS_COALESCE_TILES + 1;
            assert_eq!(
                should_flush_clearings(Some((1, 1, c0)), (1, rev, c0), false, true),
                want,
                "rev={rev}"
            );
        }
        // Settled, generation change, or camera bucket move always flush immediately.
        assert!(should_flush_clearings(
            Some((1, 1, c0)),
            (1, 2, c0),
            true,
            true
        ));
        assert!(should_flush_clearings(
            Some((1, 1, c0)),
            (2, 2, c0),
            false,
            true
        ));
        assert!(should_flush_clearings(
            Some((1, 1, c0)),
            (1, 2, c1),
            false,
            true
        ));
    }

    #[test]
    fn construction_stage_reports_each_phase_and_skips_empty_regions() {
        use crate::scene::BuildingConstructionStage as Stage;

        let base = ConstructionInputs {
            has_grid: true,
            assets_loaded: true,
            needed_tiles: 25,
            placed_tiles: 6,
            ..default()
        };
        // No grid or empty region with no buildings stays inactive.
        assert_eq!(
            choose_construction_stage(ConstructionInputs::default()),
            None
        );
        assert_eq!(
            choose_construction_stage(ConstructionInputs {
                inflight: true,
                survey_packs: (1, 4),
                ..base
            }),
            None
        );
        // Missing settlement models while buildings wait.
        assert_eq!(
            choose_construction_stage(ConstructionInputs {
                assets_loaded: false,
                shown_has_buildings: true,
                ..base
            }),
            Some(Stage::LoadingModels)
        );
        // Full building spawns take precedence over block skyline spawns and tile queues.
        assert_eq!(
            choose_construction_stage(ConstructionInputs {
                ready_has_buildings: true,
                spawns: SpawnStatus {
                    spawned_full: 64,
                    remaining_full: 136,
                    spawned_blocks: 500,
                    remaining_blocks: 200,
                },
                ..base
            }),
            Some(Stage::SpawningBuildings {
                done: 64,
                total: 200,
            })
        );
        // Block skyline spawns report when full buildings are caught up.
        assert_eq!(
            choose_construction_stage(ConstructionInputs {
                spawns: SpawnStatus {
                    spawned_full: 200,
                    remaining_full: 0,
                    spawned_blocks: 1_500,
                    remaining_blocks: 2_000,
                },
                ..base
            }),
            Some(Stage::PopulatingSkyline {
                done: 1_500,
                total: 3_500,
            })
        );
        // Ready tiles waiting for rate-limited installation.
        assert_eq!(
            choose_construction_stage(ConstructionInputs {
                ready_has_buildings: true,
                ..base
            }),
            Some(Stage::InstallingTiles { done: 6, total: 25 })
        );
        // In-flight tile placement with buildings already shown.
        assert_eq!(
            choose_construction_stage(ConstructionInputs {
                shown_has_buildings: true,
                inflight: true,
                ..base
            }),
            Some(Stage::PlacingTiles { done: 6, total: 25 })
        );
        // Waiting on survey pack downloads while no tile job is in flight.
        assert_eq!(
            choose_construction_stage(ConstructionInputs {
                shown_has_buildings: true,
                survey_packs: (2, 5),
                ..base
            }),
            Some(Stage::LoadingSurveys { done: 2, total: 5 })
        );
        // Settled region reports None even if survey_packs counts are non-empty.
        assert_eq!(
            choose_construction_stage(ConstructionInputs {
                settled: true,
                shown_has_buildings: true,
                inflight: true,
                ..base
            }),
            None
        );
    }

    #[test]
    fn sudden_tier_ranges_have_empty_margins_and_no_gap() {
        let (full, block) = tier_ranges_scaled_for(Band::Any, 1.0, true);
        assert_eq!(full.start_margin, 0.0..0.0);
        assert_eq!(full.end_margin.start, full.end_margin.end);
        assert_eq!(full.end_margin.start, BUILDING_FULL_RANGE_M);
        assert_eq!(block.start_margin.start, block.start_margin.end);
        assert_eq!(block.start_margin.start, BUILDING_FULL_RANGE_M);
        assert_eq!(block.end_margin.start, block.end_margin.end);
        assert_eq!(block.end_margin.end, BUILDING_BLOCK_RANGE_M);
    }
}

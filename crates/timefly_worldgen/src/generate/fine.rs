//! The fine ground (water-fit Task 2): the terrain before any lake or river, `h0` of the inner
//! field ([`Sampler::terrain`]), at the nodes of a cube grid about [`FINE_GROUND_M`] apart.
//!
//! Water is planned on the coarse lattice (10 km apart in recent eras, 51 km at 66 Ma) and drawn
//! on 293 m texels, and nothing makes the two agree. The lake fill and the river reads that fit
//! the water to the ground (Tasks 3 and 4) read the ground here. Their results must not depend
//! on which region asked:
//!
//! - **The grid is tied to the cube, never to a region's window.** A node is a texel centre of
//!   an `n × n` cube face, `n` fixed, so a node's height is a function of the node, the era's
//!   field, the seed and the inner resolution, the same terms every texel already depends on.
//! - **Reads stay within the region's reach.** A region serves only nodes within
//!   [`river_read_reach_m`] of its inner square, the reach its rivers already read and its tiles
//!   are loaded for (`river_tile_margin_m`). Past it a node may fall back to the overview, so it
//!   reads as unknown (`None`) instead.
//! - **Heights are shared per era.** They are kept in blocks of [`FINE_BLOCK`] × [`FINE_BLOCK`]
//!   nodes, in the era pass's [`FineCache`], so overlapping regions of an era compute a block
//!   once. A block is shared only when every node of it lies within the reach of the region that
//!   computed it, and only between regions of the same [`FineKey`], so a shared block holds the
//!   bits any region would compute. Scattered reads (river banks, spread along every river within
//!   the fine floor's window) take a node alone where its block is not at hand
//!   ([`FineGround::height_sparse`]): the same bits, without a block per bank.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

use timefly_core::cube::{CubeFace, bilinear_taps, dir_to_texel, texel_beyond, texel_center_dir};
use timefly_core::geo::RenderDir;
use timefly_core::hydrology::params::SUBPOINT_M;
use timefly_core::region::REGION_SIZE_M;
use timefly_core::region::coarse::CoarseField;
use timefly_core::region::frame::{EARTH_RADIUS_M, FrameBasis};

use super::lakefit::LakeFit;
use super::rivers::river_read_reach_m;
use super::{FieldKind, Sampler};

/// The fine grid's spacing at a face centre (m). About an inner texel (293 m); toward a face's
/// corners the nodes close to about half of it.
pub const FINE_GROUND_M: f64 = 300.0;
/// Nodes per side of a block: the unit computed and shared.
pub const FINE_BLOCK: u32 = 32;
/// Blocks an era's cache keeps (4 KiB each), the oldest dropped first: 16 MiB, about 15 regions'
/// worth of river banks.
pub const FINE_CACHE_BLOCKS: usize = 4096;

/// A node of the fine grid: a texel of an `n × n` cube face ([`FineGrid`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct FineNode {
    pub face: CubeFace,
    pub col: u32,
    pub row: u32,
}

/// The fine grid: texel centres of a cube map whose face-centre texel spans [`FINE_GROUND_M`].
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct FineGrid {
    pub n: u32,
}

impl Default for FineGrid {
    fn default() -> FineGrid {
        FineGrid::new()
    }
}

impl FineGrid {
    pub fn new() -> FineGrid {
        FineGrid {
            n: (2.0 * EARTH_RADIUS_M / FINE_GROUND_M).ceil() as u32,
        }
    }

    /// The node's direction.
    pub fn dir(&self, node: FineNode) -> RenderDir {
        texel_center_dir(node.face, node.col, node.row, self.n)
    }

    /// The node whose cell holds `dir`.
    pub fn nearest(&self, dir: RenderDir) -> FineNode {
        let (face, col, row) = dir_to_texel(dir, self.n);
        FineNode { face, col, row }
    }

    /// The four nodes a bilinear read at `dir` blends, with their weights, across face seams by
    /// the cube's shared rule ([`bilinear_taps`]).
    pub fn taps(&self, dir: RenderDir) -> [(FineNode, f64); 4] {
        bilinear_taps(dir, self.n).map(|((face, col, row), w)| (FineNode { face, col, row }, w))
    }

    /// The node `(dc, dr)` steps from `node` along its face's grid, carried onto the
    /// neighbouring face past an edge ([`texel_beyond`]): what a fill over the grid walks.
    pub fn step(&self, node: FineNode, dc: i64, dr: i64) -> FineNode {
        let (c, r) = (i64::from(node.col) + dc, i64::from(node.row) + dr);
        let n = i64::from(self.n);
        if (0..n).contains(&c) && (0..n).contains(&r) {
            FineNode {
                face: node.face,
                col: c as u32,
                row: r as u32,
            }
        } else {
            let (face, col, row) = texel_beyond(node.face, c, r, self.n);
            FineNode { face, col, row }
        }
    }

    /// The four nodes beside `node`: west, east, north, south on its face's grid.
    pub fn neighbours(&self, node: FineNode) -> [FineNode; 4] {
        [(-1, 0), (1, 0), (0, -1), (0, 1)].map(|(dc, dr)| self.step(node, dc, dr))
    }

    fn block_of(&self, node: FineNode) -> BlockId {
        BlockId {
            face: node.face,
            bc: node.col / FINE_BLOCK,
            br: node.row / FINE_BLOCK,
        }
    }

    /// Block `id`'s nodes in row order (a block at a face's far edge is cut short).
    fn block_nodes(&self, id: BlockId) -> impl Iterator<Item = FineNode> + '_ {
        let (c0, r0) = (id.bc * FINE_BLOCK, id.br * FINE_BLOCK);
        let (c1, r1) = ((c0 + FINE_BLOCK).min(self.n), (r0 + FINE_BLOCK).min(self.n));
        (r0..r1).flat_map(move |row| {
            (c0..c1).map(move |col| FineNode {
                face: id.face,
                col,
                row,
            })
        })
    }
}

/// A block of [`FINE_BLOCK`] × [`FINE_BLOCK`] nodes.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
struct BlockId {
    face: CubeFace,
    bc: u32,
    br: u32,
}

impl BlockId {
    fn index_of(&self, node: FineNode, n: u32) -> usize {
        let width = FINE_BLOCK.min(n - self.bc * FINE_BLOCK);
        ((node.row - self.br * FINE_BLOCK) * width + (node.col - self.bc * FINE_BLOCK)) as usize
    }
}

/// What, besides the era, a fine height depends on: the snapshot, the detail seed, the inner
/// resolution (its lattice and octaves) and the field's source spacing (which a field missing
/// tiles reports coarser). Regions of one key compute the same bits at a node.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct FineKey {
    pub snapshot_bits: u64,
    pub seed: u32,
    pub inner_res: u32,
    pub spacing_bits: u64,
}

/// Most lake fits kept in a [`FineCache`] (a few hundred KiB).
const FINE_CACHE_LAKES: usize = 4096;

/// An era's fine heights, shared by its regions (the era pass carries one). Thread-safe; entries
/// are keyed by [`FineKey`] so regions with different keys do not wipe each other, while total
/// memory stays bounded by [`FINE_CACHE_BLOCKS`] and [`FINE_CACHE_LAKES`]. A clone starts empty,
/// and every cache equals every other: it holds nothing a region could not compute.
#[derive(Default)]
pub struct FineCache {
    state: Mutex<CacheState>,
}

#[derive(Default)]
struct CacheState {
    blocks: HashMap<(FineKey, BlockId), Arc<[f32]>>,
    order: VecDeque<(FineKey, BlockId)>,
    /// Each checked lake's fit ([`super::lakefit`]), by key and lake.
    lakes: HashMap<(FineKey, u16), LakeFit>,
    lake_order: VecDeque<(FineKey, u16)>,
}

impl FineCache {
    fn lock(&self) -> std::sync::MutexGuard<'_, CacheState> {
        // A panic elsewhere cannot leave a half-written block: inserts are whole.
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn get(&self, key: &FineKey, id: BlockId) -> Option<Arc<[f32]>> {
        self.lock().blocks.get(&(*key, id)).cloned()
    }

    /// A lake's fit, if a region of `key` has checked it.
    pub(super) fn lake(&self, key: &FineKey, lake: u16) -> Option<LakeFit> {
        self.lock().lakes.get(&(*key, lake)).copied()
    }

    /// Keeps a lake's fit for the era's other regions of `key`.
    pub(super) fn put_lake(&self, key: FineKey, lake: u16, fit: LakeFit) {
        let mut state = self.lock();
        let entry = (key, lake);
        if state.lakes.insert(entry, fit).is_none() {
            state.lake_order.push_back(entry);
            while state.lake_order.len() > FINE_CACHE_LAKES {
                if let Some(old) = state.lake_order.pop_front() {
                    state.lakes.remove(&old);
                }
            }
        }
    }

    /// Lake fits held.
    pub fn lakes(&self) -> usize {
        self.lock().lakes.len()
    }

    fn put(&self, key: FineKey, id: BlockId, heights: Arc<[f32]>) {
        let mut state = self.lock();
        let entry = (key, id);
        if state.blocks.insert(entry, heights).is_none() {
            state.order.push_back(entry);
            while state.order.len() > FINE_CACHE_BLOCKS {
                if let Some(old) = state.order.pop_front() {
                    state.blocks.remove(&old);
                }
            }
        }
    }

    /// Blocks held.
    pub fn blocks(&self) -> usize {
        self.lock().blocks.len()
    }
}

/// The era's fine heights, shared by its regions: generation's memo in the era
/// ([`EraMemo`](timefly_core::hydrology::EraMemo)).
pub fn fine_cache(hydro: &timefly_core::hydrology::EraHydrology) -> &FineCache {
    hydro.memo().get_or_default::<FineCache>()
}

impl Clone for FineCache {
    fn clone(&self) -> FineCache {
        FineCache::default()
    }
}

impl PartialEq for FineCache {
    fn eq(&self, _: &FineCache) -> bool {
        true
    }
}

impl std::fmt::Debug for FineCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "FineCache({} blocks)", self.blocks())
    }
}

/// A region's view of the fine ground: the nodes within its reach, read through the era's
/// cache, with the blocks it computed but may not share kept for itself.
pub struct FineGround<'c> {
    grid: FineGrid,
    key: FineKey,
    cache: Option<&'c FineCache>,
    basis: FrameBasis,
    /// Half the side of the square the region serves (m, frame-local): the inner square's half
    /// plus the reach.
    half_m: f64,
    own: HashMap<BlockId, Arc<[f32]>>,
    computed: u64,
}

impl<'c> FineGround<'c> {
    /// The fine ground of the region with frame `basis`, reaching `reach_m` past its inner
    /// square.
    pub(super) fn new(
        key: FineKey,
        cache: Option<&'c FineCache>,
        basis: FrameBasis,
        reach_m: f64,
    ) -> FineGround<'c> {
        FineGround {
            grid: FineGrid::new(),
            key,
            cache,
            basis,
            half_m: REGION_SIZE_M / 2.0 + reach_m,
            own: HashMap::new(),
            computed: 0,
        }
    }

    /// How far past its inner square a region with this lattice reads the fine ground: as far
    /// as its rivers read the terrain.
    pub fn reach_m(lattice: &timefly_core::hydrology::CubeLattice) -> f64 {
        river_read_reach_m(lattice, SUBPOINT_M)
    }

    pub fn grid(&self) -> FineGrid {
        self.grid
    }

    /// Blocks this region computed itself (the rest came from the cache).
    pub fn blocks_computed(&self) -> u64 {
        self.computed
    }

    /// Whether `node` lies within the region's reach.
    pub fn reaches(&self, node: FineNode) -> bool {
        self.within(self.grid.dir(node))
    }

    fn within(&self, dir: RenderDir) -> bool {
        self.basis
            .dir_to_local(dir)
            .is_some_and(|(x, z)| x.abs() <= self.half_m && z.abs() <= self.half_m)
    }

    /// The ground at `node` (m), or `None` past the region's reach.
    pub(super) fn height<F: CoarseField>(
        &mut self,
        sampler: &Sampler<'_, F>,
        node: FineNode,
    ) -> Option<f32> {
        if !self.reaches(node) {
            return None;
        }
        let id = self.grid.block_of(node);
        let block = self.block(sampler, id);
        Some(block[id.index_of(node, self.grid.n)])
    }

    /// The ground at `node` (m), or `None` past the region's reach, for scattered reads (a
    /// river's banks): from a block already computed (the region's own, or the era's cache), else
    /// at the node alone, the bits its block would hold, without computing the rest of the block.
    pub(super) fn height_sparse<F: CoarseField>(
        &mut self,
        sampler: &Sampler<'_, F>,
        node: FineNode,
    ) -> Option<f32> {
        if !self.reaches(node) {
            return None;
        }
        let id = self.grid.block_of(node);
        let block = match self.own.get(&id) {
            Some(b) => b.clone(),
            None => match self.cache.and_then(|c| c.get(&self.key, id)) {
                Some(b) => {
                    self.own.insert(id, b.clone());
                    b
                }
                None => return Some(fine_height(sampler, self.grid.dir(node))),
            },
        };
        Some(block[id.index_of(node, self.grid.n)])
    }

    /// The ground at `node` (m) wherever it is: through the blocks within the region's reach,
    /// read directly past it. Past the reach the caller must have the field's tiles there (a
    /// lake's check loads the tiles under the whole lake, [`super::lakefit`]).
    pub(super) fn height_anywhere<F: CoarseField>(
        &mut self,
        sampler: &Sampler<'_, F>,
        node: FineNode,
    ) -> f32 {
        match self.height(sampler, node) {
            Some(h) => h,
            None => fine_height(sampler, self.grid.dir(node)),
        }
    }

    /// The key the region's heights are computed under.
    pub(super) fn key(&self) -> FineKey {
        self.key
    }

    /// The era's cache, if the region reads through it.
    pub(super) fn cache(&self) -> Option<&'c FineCache> {
        self.cache
    }

    fn block<F: CoarseField>(&mut self, sampler: &Sampler<'_, F>, id: BlockId) -> Arc<[f32]> {
        if let Some(b) = self.own.get(&id) {
            return b.clone();
        }
        if let Some(b) = self.cache.and_then(|c| c.get(&self.key, id)) {
            self.own.insert(id, b.clone());
            return b;
        }
        let grid = self.grid;
        let mut whole = true;
        let heights: Arc<[f32]> = grid
            .block_nodes(id)
            .map(|node| {
                let dir = grid.dir(node);
                whole &= self.within(dir);
                fine_height(sampler, dir)
            })
            .collect();
        self.computed += 1;
        if whole && let Some(cache) = self.cache {
            cache.put(self.key, id, heights.clone());
        }
        self.own.insert(id, heights.clone());
        heights
    }
}

/// The fine ground at a direction: the inner field's terrain before any lake or river.
fn fine_height<F: CoarseField>(sampler: &Sampler<'_, F>, dir: RenderDir) -> f32 {
    sampler.terrain(FieldKind::Inner, dir).h as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_grid_is_about_300_m_at_a_face_centre() {
        let g = FineGrid::new();
        let a = g.dir(FineNode {
            face: CubeFace::PosZ,
            col: g.n / 2,
            row: g.n / 2,
        });
        let b = g.dir(FineNode {
            face: CubeFace::PosZ,
            col: g.n / 2 + 1,
            row: g.n / 2,
        });
        let m = a.0.angle_between(b.0) * EARTH_RADIUS_M;
        assert!((m - FINE_GROUND_M).abs() < 1.0, "{m} m");
    }

    #[test]
    fn a_node_is_its_own_nearest_and_steps_cross_face_seams() {
        let g = FineGrid::new();
        for face in CubeFace::ALL {
            for (col, row) in [
                (0, 0),
                (g.n - 1, 0),
                (0, g.n - 1),
                (g.n - 1, g.n - 1),
                (7, 9),
            ] {
                let node = FineNode { face, col, row };
                assert_eq!(g.nearest(g.dir(node)), node);
                for nb in g.neighbours(node) {
                    assert_ne!(nb, node);
                    let m = g.dir(node).0.angle_between(g.dir(nb).0) * EARTH_RADIUS_M;
                    assert!(m < 1.5 * FINE_GROUND_M, "{node:?} → {nb:?}: {m} m");
                }
            }
        }
    }

    #[test]
    fn block_indices_cover_a_block_once_even_at_a_face_edge() {
        let g = FineGrid::new();
        let last = (g.n - 1) / FINE_BLOCK;
        for id in [
            BlockId {
                face: CubeFace::NegY,
                bc: 3,
                br: 5,
            },
            BlockId {
                face: CubeFace::NegY,
                bc: last,
                br: last,
            },
        ] {
            let mut seen: Vec<usize> = g.block_nodes(id).map(|v| id.index_of(v, g.n)).collect();
            let count = seen.len();
            seen.sort_unstable();
            seen.dedup();
            assert_eq!(seen.len(), count);
            assert_eq!(seen, (0..count).collect::<Vec<_>>());
            assert!(g.block_nodes(id).all(|v| g.block_of(v) == id));
        }
    }

    #[test]
    fn a_cache_isolates_keys_and_drops_its_oldest_blocks() {
        let cache = FineCache::default();
        let key = FineKey {
            snapshot_bits: 0,
            seed: 1,
            inner_res: 1025,
            spacing_bits: 1852f64.to_bits(),
        };
        let other = FineKey { seed: 2, ..key };
        let id = |bc| BlockId {
            face: CubeFace::PosX,
            bc,
            br: 0,
        };
        // Alternating keys coexist without wiping each other's blocks.
        cache.put(key, id(7), Arc::from(vec![7.0]));
        cache.put(other, id(7), Arc::from(vec![17.0]));
        assert_eq!(cache.blocks(), 2);
        assert_eq!(cache.get(&key, id(7)).as_deref(), Some(&[7.0][..]));
        assert_eq!(cache.get(&other, id(7)).as_deref(), Some(&[17.0][..]));
        // Filling past FINE_CACHE_BLOCKS drops oldest entries across keys.
        for bc in 0..FINE_CACHE_BLOCKS as u32 {
            cache.put(key, id(100 + bc), Arc::from(vec![bc as f32]));
        }
        assert_eq!(cache.blocks(), FINE_CACHE_BLOCKS);
        assert!(cache.get(&key, id(7)).is_none());
        assert!(cache.get(&other, id(7)).is_none());
        assert_eq!(cache.get(&key, id(100)).as_deref(), Some(&[0.0][..]));
        assert!(cache.get(&other, id(100)).is_none());
    }
}

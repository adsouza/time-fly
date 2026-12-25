//! Where an era's lakes are, roughly: a bit per block of lattice nodes that has a lake's node in
//! or near it. A region asks for the lakes round each of its million points, and most points have
//! none within tens of kilometres: one bit answers those, in place of a search through the
//! era's lake nodes for each node round the point.

use super::lakes::LakeNode;
use super::lattice::CubeLattice;

/// How many columns and rows of nodes round a node [`LakeBlocks::near`] answers for.
pub const LAKE_NEAR_STEPS: u32 = 4;
/// A block's side in nodes.
const BLOCK: u32 = 4;

/// A bit per [`BLOCK`] × [`BLOCK`] nodes of each face: whether a lake has a node within
/// [`LAKE_NEAR_STEPS`] of any of them, on the same face.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct LakeBlocks(Vec<u64>);

fn across(lattice: CubeLattice) -> u32 {
    lattice.n.div_ceil(BLOCK)
}

/// The block at `(col, row)` in blocks of face `face`.
fn index(across: u32, face: u32, col: u32, row: u32) -> usize {
    ((face * across + row) * across + col) as usize
}

impl LakeBlocks {
    pub fn of(lattice: CubeLattice, nodes: &[LakeNode]) -> LakeBlocks {
        let across = across(lattice);
        let mut bits = vec![0; index(across, 6, 0, 0).div_ceil(64)];
        for n in nodes {
            let (face, col, row) = lattice.face_col_row(n.node);
            let reach = |x: u32| {
                let last = (x + LAKE_NEAR_STEPS).min(lattice.n - 1);
                x.saturating_sub(LAKE_NEAR_STEPS) / BLOCK..=last / BLOCK
            };
            for r in reach(row) {
                for c in reach(col) {
                    let k = index(across, face as u32, c, r);
                    bits[k / 64] |= 1 << (k % 64);
                }
            }
        }
        LakeBlocks(bits)
    }

    /// Whether a lake may have a node within [`LAKE_NEAR_STEPS`] columns and rows of `node`.
    /// Always so near a face's edge, where those lie on another face.
    pub fn near(&self, lattice: CubeLattice, node: u32) -> bool {
        let (face, col, row) = lattice.face_col_row(node);
        let edge = |x: u32| x < LAKE_NEAR_STEPS || x + LAKE_NEAR_STEPS >= lattice.n;
        if edge(col) || edge(row) {
            return true;
        }
        let k = index(across(lattice), face as u32, col / BLOCK, row / BLOCK);
        self.0[k / 64] >> (k % 64) & 1 == 1
    }

    /// The bytes held, by capacity.
    pub fn bytes(&self) -> usize {
        8 * self.0.capacity()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No lake node is ever nearer than the blocks say.
    #[test]
    fn a_block_without_lakes_has_none_near() {
        let lattice = CubeLattice { n: 90 };
        let lake: Vec<LakeNode> = [(1, 40, 41), (1, 41, 41), (4, 0, 89), (5, 60, 12)]
            .map(|(face, col, row)| LakeNode {
                node: face * 90 * 90 + row * 90 + col,
                lake: 0,
                shore_steps: 1,
            })
            .to_vec();
        let blocks = LakeBlocks::of(lattice, &lake);
        let mut far = 0;
        for node in 0..6 * 90 * 90 {
            if blocks.near(lattice, node) {
                continue;
            }
            far += 1;
            let (face, col, row) = lattice.face_col_row(node);
            for n in &lake {
                let (f, c, r) = lattice.face_col_row(n.node);
                let apart = c.abs_diff(col).max(r.abs_diff(row));
                assert!(
                    f != face || apart > LAKE_NEAR_STEPS,
                    "{node} and {}",
                    n.node
                );
            }
        }
        // All but the faces' edges and the blocks round the two lakes away from them.
        assert!(far > 6 * 82 * 82 - 2 * 20 * 20, "{far}");
        assert!(blocks.near(lattice, lake[0].node));
    }
}

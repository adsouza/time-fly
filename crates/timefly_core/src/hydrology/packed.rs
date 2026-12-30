//! An era's pass as the site ships it ([`EraHydrology::pack`], [`EraHydrology::unpack`]): what
//! [`EraHydrology::to_bytes`] writes, laid out so that zstd makes it 2.5 times smaller (2026-12-30:
//! 3.6 MB a stop became 1.4).
//!
//! - Every column stands by itself, its numbers split into their first bytes, their second ones and
//!   so on: neighbours in a column are alike, and most of their upper bytes are the same.
//! - A node is written as its distance from the one before, and a river's receiver as its distance
//!   from the node.
//! - What the graph's build derives from its nodes (the lists upstream, the buckets, the beds below)
//!   is left out and derived again.
//! - An anchor is written as its offset from its node in steps of [`ANCHOR_STEP_M`]. As three `f64`s
//!   the anchors were 44% of a file. So a river may lie up to 7 mm from where the pass drew it. All
//!   else reads back as it was.

use bevy_math::DVec3;

use super::graph::GraphBuild;
use super::lake_blocks::LakeBlocks;
use super::lakes::LakeNode;
use super::{CubeLattice, Down, EraHydrology, RiverNode};
use crate::deep_time::YearsBp;
use crate::region::frame::EARTH_RADIUS_M;
use crate::region::grid_codec::{GridDecodeError, Reader, Writer};
use crate::work::Checkpoint;

const MAGIC: &[u8; 4] = b"TFEP";
const VERSION: u32 = 1;

/// How finely an anchor's place is written.
pub const ANCHOR_STEP_M: f64 = 0.01;
/// Units of the graph's build between checkpoints: well under 1 ms of a desktop core.
const BUILD_STEP: u32 = 4_096;

/// Each number's lowest byte, then each one's next, up to the highest.
fn write_planes<const N: usize>(w: &mut Writer, v: impl ExactSizeIterator<Item = [u8; N]> + Clone) {
    w.len(v.len());
    for plane in 0..N {
        w.0.extend(v.clone().map(|bytes| bytes[plane]));
    }
}

fn read_planes<const N: usize>(r: &mut Reader) -> Result<Vec<[u8; N]>, GridDecodeError> {
    let n = r.len(N)?;
    let mut out = vec![[0; N]; n];
    for plane in 0..N {
        for (bytes, &b) in out.iter_mut().zip(r.take(n)?) {
            bytes[plane] = b;
        }
    }
    Ok(out)
}

/// Differences near zero, either way, as small numbers.
fn write_steps(w: &mut Writer, v: impl ExactSizeIterator<Item = i32> + Clone) {
    write_planes(w, v.map(|d| ((d << 1) ^ (d >> 31)).to_le_bytes()));
}

fn read_steps(r: &mut Reader) -> Result<impl ExactSizeIterator<Item = i32>, GridDecodeError> {
    let v = read_planes::<4>(r)?.into_iter().map(u32::from_le_bytes);
    Ok(v.map(|z| (z >> 1) as i32 ^ -((z & 1) as i32)))
}

/// Nodes in ascending order, each as its distance from the one before.
fn write_nodes(w: &mut Writer, v: impl Iterator<Item = u32>) {
    let mut before = 0;
    let steps: Vec<_> = v
        .map(|v| v.wrapping_sub(std::mem::replace(&mut before, v)) as i32)
        .collect();
    write_steps(w, steps.iter().copied());
}

fn read_nodes(r: &mut Reader) -> Result<Vec<u32>, GridDecodeError> {
    let steps = read_steps(r)?;
    Ok(steps
        .scan(0u32, |at, d| {
            *at = at.wrapping_add(d as u32);
            Some(*at)
        })
        .collect())
}

fn write_f32s(w: &mut Writer, v: impl ExactSizeIterator<Item = f32> + Clone) {
    write_planes(w, v.map(f32::to_le_bytes));
}

fn write_u16s(w: &mut Writer, v: impl ExactSizeIterator<Item = u16> + Clone) {
    write_planes(w, v.map(u16::to_le_bytes));
}

fn read_u16s(r: &mut Reader) -> Result<Vec<u16>, GridDecodeError> {
    Ok(read_planes(r)?
        .into_iter()
        .map(u16::from_le_bytes)
        .collect())
}

/// `v`, if it has an item for each of `n`.
fn each<T>(v: Vec<T>, n: usize) -> Result<Vec<T>, GridDecodeError> {
    if v.len() == n {
        Ok(v)
    } else {
        Err(GridDecodeError::Invalid("column length"))
    }
}

/// The node's own direction and two at right angles to it, in which its anchor's offset is written.
fn anchor_axes(lattice: &CubeLattice, node: u32) -> [DVec3; 3] {
    let up = lattice.dir(node).0;
    let (a, b) = up.any_orthonormal_pair();
    [up, a, b]
}

/// The steps from `node` to `anchor` on the plane that touches the globe at the node.
fn anchor_steps(lattice: &CubeLattice, node: u32, anchor: DVec3) -> [i32; 2] {
    let [up, a, b] = anchor_axes(lattice, node);
    let scale = EARTH_RADIUS_M / ANCHOR_STEP_M / anchor.dot(up);
    [a, b].map(|axis| (anchor.dot(axis) * scale).round() as i32)
}

fn anchor_at(lattice: &CubeLattice, node: u32, [x, y]: [i32; 2]) -> DVec3 {
    let [up, a, b] = anchor_axes(lattice, node);
    let step = ANCHOR_STEP_M / EARTH_RADIUS_M;
    (up + (a * f64::from(x) + b * f64::from(y)) * step).normalize()
}

fn write_rivers(w: &mut Writer, nodes: &[RiverNode]) {
    write_nodes(w, nodes.iter().map(|n| n.node));
    let tag = |n: &RiverNode| match n.down {
        Down::River(_) => 0u8,
        Down::Ocean(_) => 1,
        Down::Lake(..) => 2,
        Down::Ice(_) => 3,
        Down::Sink(_) => 4,
    };
    w.0.extend(nodes.iter().map(tag));
    let receiver = |n: &RiverNode| {
        let to = match n.down {
            Down::River(i) => nodes[i as usize].node,
            Down::Ocean(v) | Down::Lake(_, v) | Down::Ice(v) | Down::Sink(v) => v,
        };
        to.wrapping_sub(n.node) as i32
    };
    write_steps(w, nodes.iter().map(receiver));
    let lakes: Vec<_> = nodes
        .iter()
        .filter_map(|n| match n.down {
            Down::Lake(lake, _) => Some(lake),
            _ => None,
        })
        .collect();
    write_u16s(w, lakes.iter().copied());
    write_f32s(w, nodes.iter().map(|n| n.area_km2));
    write_f32s(w, nodes.iter().map(|n| n.discharge_m3s));
    write_f32s(w, nodes.iter().map(|n| n.bed_m));
}

fn read_rivers(r: &mut Reader) -> Result<Vec<RiverNode>, GridDecodeError> {
    let ids = read_nodes(r)?;
    let n = ids.len();
    if !ids.is_sorted() {
        return Err(GridDecodeError::Invalid("river order"));
    }
    let tags = r.take(n)?;
    let receivers = each(read_steps(r)?.collect(), n)?;
    let mut lakes = read_u16s(r)?.into_iter();
    let mut column = || each(read_planes(r)?, n);
    let [area, discharge, bed] = [column()?, column()?, column()?];
    let mut nodes = Vec::with_capacity(n);
    for (i, &node) in ids.iter().enumerate() {
        let to = node.wrapping_add(receivers[i] as u32);
        let down = match tags[i] {
            // A delta's arms repeat their head's node: a river runs into the first of them.
            0 => match ids.partition_point(|&v| v < to) {
                t if ids.get(t) == Some(&to) => Down::River(t as u32),
                _ => return Err(GridDecodeError::Invalid("river receiver")),
            },
            1 => Down::Ocean(to),
            2 => Down::Lake(
                lakes.next().ok_or(GridDecodeError::Invalid("river lake"))?,
                to,
            ),
            3 => Down::Ice(to),
            4 => Down::Sink(to),
            _ => return Err(GridDecodeError::Invalid("river down")),
        };
        nodes.push(RiverNode {
            node,
            down,
            area_km2: f32::from_le_bytes(area[i]),
            discharge_m3s: f32::from_le_bytes(discharge[i]),
            bed_m: f32::from_le_bytes(bed[i]),
        });
    }
    Ok(nodes)
}

impl EraHydrology {
    /// The era as the site ships it, before zstd ([module docs](self)).
    pub fn pack(&self) -> Vec<u8> {
        let mut w = Writer(Vec::with_capacity(self.bytes() / 2));
        w.0.extend_from_slice(MAGIC);
        w.u32(VERSION);
        w.f64(self.age.0);
        w.u32(self.lattice.n);
        self.write_lakes(&mut w);
        write_rivers(&mut w, self.rivers.nodes());
        write_u16s(&mut w, self.coast.iter().copied());
        w.u64s(&self.ocean);
        write_nodes(&mut w, self.lake_nodes.iter().map(|n| n.node));
        write_u16s(&mut w, self.lake_nodes.iter().map(|n| n.lake));
        write_u16s(&mut w, self.lake_nodes.iter().map(|n| n.shore_steps));
        write_nodes(&mut w, self.anchors.iter().map(|a| a.0));
        let steps: Vec<_> = self
            .anchors
            .iter()
            .map(|&(node, a)| anchor_steps(&self.lattice, node, DVec3::from_array(a)))
            .collect();
        write_steps(&mut w, steps.iter().map(|s| s[0]));
        write_steps(&mut w, steps.iter().map(|s| s[1]));
        self.write_course_edits(&mut w);
        w.0
    }

    /// The era from [`EraHydrology::pack`]'s bytes.
    pub fn unpack(bytes: &[u8]) -> Result<EraHydrology, GridDecodeError> {
        futures_lite::future::block_on(Self::unpack_sliced(bytes, &mut ()))
    }

    /// [`EraHydrology::unpack`] in short steps.
    pub async fn unpack_sliced(
        bytes: &[u8],
        checkpoint: &mut impl Checkpoint,
    ) -> Result<EraHydrology, GridDecodeError> {
        let r = &mut Reader::new(bytes);
        if r.take(4)? != MAGIC || r.u32()? != VERSION {
            return Err(GridDecodeError::Header);
        }
        let age = YearsBp(r.f64()?);
        let mut era = EraHydrology::empty(CubeLattice { n: r.u32()? });
        era.age = age;
        let cells = era.cells()?;
        era.read_lakes(r)?;
        let nodes = read_rivers(r)?;
        checkpoint.checkpoint().await;
        era.coast = read_u16s(r)?;
        era.ocean = r.u64s()?;
        let ids = read_nodes(r)?;
        let lakes = each(read_u16s(r)?, ids.len())?;
        let shores = each(read_u16s(r)?, ids.len())?;
        let shores = lakes.into_iter().zip(shores);
        let lake_node = |(node, (lake, shore_steps))| LakeNode {
            node,
            lake,
            shore_steps,
        };
        era.lake_nodes = ids.into_iter().zip(shores).map(lake_node).collect();
        checkpoint.checkpoint().await;
        let ids = read_nodes(r)?;
        let x = each(read_steps(r)?.collect(), ids.len())?;
        let y = each(read_steps(r)?.collect(), ids.len())?;
        // Before a node's place is asked for.
        if ids.iter().any(|&v| v >= cells) || nodes.iter().any(|n| n.node >= cells) {
            return Err(GridDecodeError::Invalid("hydrology node"));
        }
        let anchor = |(i, &node): (usize, &u32)| {
            let at = anchor_at(&era.lattice, node, [x[i], y[i]]);
            (node, at.to_array())
        };
        era.anchors = ids.iter().enumerate().map(anchor).collect();
        era.read_course_edits(r)?;
        if r.rest() > 0 {
            return Err(GridDecodeError::Trailing(r.rest()));
        }
        checkpoint.checkpoint().await;
        let lakes = era.lakes.len();
        let lost = |n: &RiverNode| matches!(n.down, Down::Lake(lake, _) if lake as usize >= lakes);
        if nodes.iter().any(lost) {
            return Err(GridDecodeError::Invalid("river lake"));
        }
        let mut build = GraphBuild::of_nodes(nodes);
        while !build.derive(&era.lattice, &era.lakes, BUILD_STEP) {
            checkpoint.checkpoint().await;
        }
        era.rivers = build.finish();
        era.validate_wire()?;
        era.lake_blocks = LakeBlocks::of(era.lattice, &era.lake_nodes);
        Ok(era)
    }

    /// Whether `read` is this era as [`EraHydrology::unpack`] gives it back: the same but for its
    /// anchors, which lie within [`ANCHOR_STEP_M`] of this one's.
    pub fn reads_back_as(&self, read: &EraHydrology) -> bool {
        let near = |(&(node, a), &(same, b)): (&(u32, _), &(u32, _))| {
            let off = DVec3::from_array(a).distance(DVec3::from_array(b));
            node == same && off * EARTH_RADIUS_M <= ANCHOR_STEP_M
        };
        let mut same_anchors = read.clone();
        same_anchors.anchors.clone_from(&self.anchors);
        self.anchors.len() == read.anchors.len()
            && self.anchors.iter().zip(&read.anchors).all(near)
            && same_anchors == *self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hydrology::lakes::{Lake, LakeKind};
    use crate::testkit::{RiverChain, river_hydro};

    const LATTICE: CubeLattice = CubeLattice { n: 40 };

    /// Two rivers, one into a lake and one into the sea, with an anchor off each kind of node.
    fn era() -> EraHydrology {
        let across = |row: u32, cols: std::ops::Range<u32>| -> Vec<u32> {
            cols.map(|c| LATTICE.node(crate::cube::CubeFace::PosZ, c, row))
                .collect()
        };
        let chain = |mut nodes: Vec<u32>, end: fn(u32) -> Down| {
            let last = nodes.pop().unwrap();
            RiverChain {
                q: (0..nodes.len()).map(|k| 900.0 + 1.7 * k as f32).collect(),
                bed: (0..nodes.len()).map(|k| 80.0 - 3.1 * k as f32).collect(),
                end: end(last),
                nodes,
            }
        };
        let lake = Lake {
            level_m: 21.5,
            spill_m: 30.25,
            kind: LakeKind::Terminal,
            inflow_m3s: 910.5,
            evaporation_m3s: 910.25,
            outflow_m3s: 0.25,
            area_km2: 5_012.75,
            exit: 7,
            surplus_m3s: -0.5,
        };
        let mut east = across(12, 5..30);
        let west = across(20, 3..35);
        // The other way round: receivers lie before their nodes too.
        east.reverse();
        let anchored: Vec<_> = west.iter().step_by(3).chain(&east[1..4]).copied().collect();
        let chains = [chain(east, |v| Down::Lake(0, v)), chain(west, Down::Ocean)];
        let mut era = river_hydro(LATTICE, &chains, vec![lake]);
        era.age = YearsBp(3_955.0);
        era.data_lakes = true;
        era.unplaced_lake_levels.push("Tuz Gölü".into());
        let cells = era.cells().unwrap();
        era.coast = (0..cells).map(|v| (v % 700) as u16).collect();
        era.ocean[3] = 0xdead_beef_0000_0001;
        era.lake_nodes = (0..5)
            .map(|k| LakeNode {
                node: 40 + 3 * k,
                lake: 0,
                shore_steps: k as u16,
            })
            .collect();
        era.lake_blocks = LakeBlocks::of(LATTICE, &era.lake_nodes);
        era.anchors = anchored
            .iter()
            .enumerate()
            .map(|(k, &node)| {
                let [up, a, b] = anchor_axes(&LATTICE, node);
                let (sin, cos) = (k as f64).sin_cos();
                let at = up + (a * cos + b * sin) * (k as f64 * 1.3e-3);
                (node, at.normalize().to_array())
            })
            .collect();
        era.anchors.sort_by_key(|a| a.0);
        era.basin_routed = vec![5, 9];
        era.course_cycle_cuts = vec![(5, 6), (9, 8)];
        era
    }

    #[test]
    fn an_era_reads_back_but_for_its_anchors_last_millimetres() {
        let era = era();
        let read = EraHydrology::unpack(&era.pack()).unwrap();
        assert!(era.reads_back_as(&read));
        assert_ne!(read.anchors, era.anchors, "no anchor needed rounding");
        // What is read is written as it is.
        assert_eq!(EraHydrology::unpack(&read.pack()).unwrap(), read);

        let mut other = read.clone();
        other.anchors[2].1[0] += 1e-8;
        assert!(!era.reads_back_as(&other), "6 cm off");
        let mut other = read;
        other.basin_routed.pop();
        assert!(!era.reads_back_as(&other));
    }

    /// The graph's lists are the build's own, with a delta's arms at one node as well.
    #[test]
    fn the_lists_left_out_are_derived_as_the_build_made_them() {
        let era = era();
        let mut nodes = era.rivers.nodes().to_vec();
        let head = nodes.iter().position(|n| matches!(n.down, Down::River(_)));
        let head = head.unwrap();
        // An arm after its head moves every later node up by one.
        let arm = RiverNode {
            down: Down::Ocean(nodes[head].node + 1),
            ..nodes[head]
        };
        nodes.insert(head + 1, arm);
        for n in &mut nodes {
            if let Down::River(t) = &mut n.down
                && *t as usize > head
            {
                *t += 1;
            }
        }
        let mut w = Writer(Vec::new());
        write_rivers(&mut w, &nodes);
        let read = read_rivers(&mut Reader::new(&w.0)).unwrap();
        assert_eq!(read, nodes);

        let mut build = GraphBuild::of_nodes(era.rivers.nodes().to_vec());
        while !build.derive(&LATTICE, &era.lakes, 7) {}
        assert_eq!(build.finish(), era.rivers);
    }

    #[test]
    fn broken_bytes_are_refused() {
        let good = era().pack();
        assert!(EraHydrology::unpack(&good[..good.len() - 1]).is_err());
        assert!(EraHydrology::unpack(&[&good[..], &[0]].concat()).is_err());
        assert!(EraHydrology::unpack(&era().to_bytes()).is_err());
        let refused = |corrupt: fn(&mut EraHydrology)| {
            let mut bad = era();
            corrupt(&mut bad);
            EraHydrology::unpack(&bad.pack()).is_err()
        };
        assert!(refused(|e| e.lakes.clear()));
        assert!(refused(|e| e.ocean.clear()));
        assert!(refused(|e| e.coast.push(1)));
        assert!(refused(|e| e.lake_nodes[0].lake = 9));
        assert!(refused(|e| e.basin_routed.push(u32::MAX)));
        // No byte may make the reader panic.
        for at in (0..good.len()).step_by(3) {
            let mut bad = good.clone();
            bad[at] ^= 0x55;
            let _ = EraHydrology::unpack(&bad);
        }
    }
}

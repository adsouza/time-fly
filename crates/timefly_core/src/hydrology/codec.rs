//! An era's pass as bytes and back ([`EraHydrology::to_bytes`], [`EraHydrology::from_bytes`]):
//! how the web's region worker, which runs the era's pass at full speed on a thread of its own,
//! hands the result to the page, which then needs no pass of its own (2026-12-15: the page's
//! time-boxed copy took 6–9 s of 3–12 ms slices and ~170 MB of peak memory).
//!
//! Like the region's bytes ([`crate::region::grid_codec`]), the format is internal to one build:
//! every list is written whole, little-endian, and the era read back equals the era written.
//! The memos ([`super::EraMemo`], the inlet cache) start empty, as any clone's do.

use super::lake_blocks::LakeBlocks;
use super::lakes::{Lake, LakeKind, LakeNode};
use super::{CubeLattice, EraHydrology, RiverGraph};
use crate::deep_time::YearsBp;
use crate::region::grid_codec::{GridDecodeError, Reader, Writer};

const MAGIC: &[u8; 4] = b"TFEH";
const VERSION: u32 = 2;

fn kind_tag(k: LakeKind) -> u8 {
    match k {
        LakeKind::Open => 0,
        LakeKind::Terminal => 1,
        LakeKind::Data => 2,
    }
}

impl EraHydrology {
    /// The era as bytes ([module docs](self)).
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = Writer(Vec::with_capacity(self.bytes()));
        self.write(&mut w);
        w.0
    }

    /// Writes the era into `w`.
    pub fn write(&self, w: &mut Writer) {
        w.0.extend_from_slice(MAGIC);
        w.u32(VERSION);
        w.f64(self.age.0);
        w.u32(self.lattice.n);
        self.write_lakes(w);
        self.rivers.write(w);
        w.len(self.coast.len());
        for c in &self.coast {
            w.0.extend_from_slice(&c.to_le_bytes());
        }
        w.u64s(&self.ocean);
        w.len(self.lake_nodes.len());
        for n in &self.lake_nodes {
            w.u32(n.node);
            w.0.extend_from_slice(&n.lake.to_le_bytes());
            w.0.extend_from_slice(&n.shore_steps.to_le_bytes());
        }
        w.len(self.anchors.len());
        for (node, a) in &self.anchors {
            w.u32(*node);
            for x in a {
                w.f64(*x);
            }
        }
        self.write_course_edits(w);
    }

    /// The lakes, and what was looked for among the data's.
    pub(super) fn write_lakes(&self, w: &mut Writer) {
        w.len(self.lakes.len());
        for l in &self.lakes {
            w.f32(l.level_m);
            w.f32(l.spill_m);
            w.u8(kind_tag(l.kind));
            w.f64(l.inflow_m3s);
            w.f64(l.evaporation_m3s);
            w.f64(l.outflow_m3s);
            w.f64(l.area_km2);
            w.u32(l.exit);
            w.f64(l.surplus_m3s);
        }
        w.u8(u8::from(self.data_lakes));
        w.len(self.unplaced_lake_levels.len());
        for name in &self.unplaced_lake_levels {
            w.str(name);
        }
    }

    pub(super) fn read_lakes(&mut self, r: &mut Reader) -> Result<(), GridDecodeError> {
        self.lakes = read_list(r, 57, read_lake)?;
        self.data_lakes = read_flag(r, "data lakes")?;
        self.unplaced_lake_levels = read_list(r, 4, read_string)?;
        Ok(())
    }

    /// Where the pass departed from today's courses.
    pub(super) fn write_course_edits(&self, w: &mut Writer) {
        w.u32s(&self.basin_routed);
        w.len(self.course_cycle_cuts.len());
        for (a, b) in &self.course_cycle_cuts {
            w.u32(*a);
            w.u32(*b);
        }
    }

    pub(super) fn read_course_edits(&mut self, r: &mut Reader) -> Result<(), GridDecodeError> {
        self.basin_routed = r.u32s()?;
        self.course_cycle_cuts = read_list(r, 8, read_cut)?;
        Ok(())
    }

    /// The era from [`EraHydrology::to_bytes`]'s bytes.
    pub fn from_bytes(bytes: &[u8]) -> Result<EraHydrology, GridDecodeError> {
        let mut r = Reader::new(bytes);
        let era = EraHydrology::read(&mut r)?;
        match r.rest() {
            0 => Ok(era),
            n => Err(GridDecodeError::Trailing(n)),
        }
    }

    /// Reads an era written by [`EraHydrology::write`].
    pub fn read(r: &mut Reader) -> Result<EraHydrology, GridDecodeError> {
        if r.take(4)? != MAGIC || r.u32()? != VERSION {
            return Err(GridDecodeError::Header);
        }
        let age = YearsBp(r.f64()?);
        let lattice = CubeLattice { n: r.u32()? };
        let mut era = EraHydrology::empty(lattice);
        era.age = age;
        era.read_lakes(r)?;
        era.rivers = RiverGraph::read(r)?;
        let n = r.len(2)?;
        era.coast = read_u16s(r.take(n * 2)?);
        era.ocean = r.u64s()?;
        era.lake_nodes = read_list(r, 8, read_lake_node)?;
        era.anchors = read_list(r, 28, read_anchor)?;
        era.read_course_edits(r)?;
        era.validate_wire()?;
        era.lake_blocks = LakeBlocks::of(lattice, &era.lake_nodes);
        Ok(era)
    }

    /// An era to read into, with nothing in it yet.
    pub(super) fn empty(lattice: CubeLattice) -> EraHydrology {
        EraHydrology {
            age: YearsBp(0.0),
            lattice,
            lakes: Vec::new(),
            rivers: RiverGraph::default(),
            data_lakes: false,
            unplaced_lake_levels: Vec::new(),
            coast: Vec::new(),
            ocean: Vec::new(),
            // Once the nodes are known to be the lattice's.
            lake_blocks: LakeBlocks::default(),
            lake_nodes: Vec::new(),
            anchors: Vec::new(),
            basin_routed: Vec::new(),
            course_cycle_cuts: Vec::new(),
            memo: Default::default(),
            inlets: Default::default(),
        }
    }

    /// How many nodes the lattice has.
    pub(super) fn cells(&self) -> Result<u32, GridDecodeError> {
        let n = self.lattice.n;
        n.checked_mul(n)
            .and_then(|size| size.checked_mul(6))
            .filter(|&size| size > 0)
            .ok_or(GridDecodeError::Invalid("lattice dimensions"))
    }

    pub(super) fn validate_wire(&self) -> Result<(), GridDecodeError> {
        let cells = self.cells()?;
        if !self.age.0.is_finite()
            || (!self.coast.is_empty() && self.coast.len() != cells as usize)
            || self.ocean.len() != cells.div_ceil(64) as usize
        {
            return Err(GridDecodeError::Invalid("hydrology layers"));
        }
        if !self
            .rivers
            .valid_indices(self.lattice, cells, self.lakes.len())
        {
            return Err(GridDecodeError::Invalid("river graph"));
        }
        if self.lakes.iter().any(|lake| lake.exit >= cells)
            || self
                .lake_nodes
                .iter()
                .any(|p| p.node >= cells || p.lake as usize >= self.lakes.len())
            || self.anchors.iter().any(|&(v, _)| v >= cells)
            || self.basin_routed.iter().any(|&v| v >= cells)
            || self
                .course_cycle_cuts
                .iter()
                .any(|&(a, b)| a >= cells || b >= cells)
        {
            return Err(GridDecodeError::Invalid("hydrology node"));
        }
        Ok(())
    }
}

/// A count, then that many items of at least `each` bytes, each read by `item`.
fn read_list<T>(
    r: &mut Reader,
    each: usize,
    item: fn(&mut Reader) -> Result<T, GridDecodeError>,
) -> Result<Vec<T>, GridDecodeError> {
    let n = r.len(each)?;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        out.push(item(r)?);
    }
    Ok(out)
}

fn read_flag(r: &mut Reader, what: &'static str) -> Result<bool, GridDecodeError> {
    match r.u8()? {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(GridDecodeError::Invalid(what)),
    }
}

fn read_u16s(bytes: &[u8]) -> Vec<u16> {
    bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| u16::from_le_bytes(*c))
        .collect()
}

fn read_lake(r: &mut Reader) -> Result<Lake, GridDecodeError> {
    Ok(Lake {
        level_m: r.f32()?,
        spill_m: r.f32()?,
        kind: match r.u8()? {
            0 => LakeKind::Open,
            1 => LakeKind::Terminal,
            2 => LakeKind::Data,
            _ => return Err(GridDecodeError::Invalid("lake kind")),
        },
        inflow_m3s: r.f64()?,
        evaporation_m3s: r.f64()?,
        outflow_m3s: r.f64()?,
        area_km2: r.f64()?,
        exit: r.u32()?,
        surplus_m3s: r.f64()?,
    })
}

fn read_lake_node(r: &mut Reader) -> Result<LakeNode, GridDecodeError> {
    let node = r.u32()?;
    let [lake, shore_steps] = read_u16s(r.take(4)?).try_into().expect("two u16s");
    Ok(LakeNode {
        node,
        lake,
        shore_steps,
    })
}

fn read_anchor(r: &mut Reader) -> Result<(u32, [f64; 3]), GridDecodeError> {
    Ok((r.u32()?, [r.f64()?, r.f64()?, r.f64()?]))
}

fn read_cut(r: &mut Reader) -> Result<(u32, u32), GridDecodeError> {
    Ok((r.u32()?, r.u32()?))
}

fn read_string(r: &mut Reader) -> Result<String, GridDecodeError> {
    r.string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn malformed_lattice_layers_and_references_are_rejected() {
        let lattice = CubeLattice { n: 2 };
        let rivers = RiverGraph::build(
            &lattice,
            vec![],
            |_| unreachable!(),
            |_| unreachable!(),
            &[],
        );
        let era = EraHydrology::with_rivers(lattice, vec![], rivers);
        assert_eq!(EraHydrology::from_bytes(&era.to_bytes()).unwrap(), era);
        for corrupt in [
            (|e: &mut EraHydrology| e.coast.push(1)) as fn(&mut EraHydrology),
            |e| e.ocean.clear(),
            |e| e.lattice.n = u32::MAX,
            |e| e.lattice.n = 0,
            |e| e.anchors.push((24, [0.; 3])),
            |e| {
                e.lake_nodes.push(LakeNode {
                    node: 1,
                    lake: 0,
                    shore_steps: 1,
                })
            },
        ] {
            let mut bad = era.clone();
            corrupt(&mut bad);
            assert!(EraHydrology::from_bytes(&bad.to_bytes()).is_err());
        }
    }
}

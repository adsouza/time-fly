//! An era's pass as bytes and back ([`EraHydrology::to_bytes`], [`EraHydrology::from_bytes`]):
//! how the web's region worker, which runs the era's pass at full speed on a thread of its own,
//! hands the result to the page, which then needs no pass of its own (2026-12-15: the page's
//! time-boxed copy took 6–9 s of 3–12 ms slices and ~170 MB of peak memory).
//!
//! Like the region's bytes ([`crate::region::grid_codec`]), the format is internal to one build:
//! every list is written whole, little-endian, and the era read back equals the era written.
//! The memos ([`super::EraMemo`], the inlet cache) start empty, as any clone's do.

use super::lakes::{Lake, LakeKind, LakeNode};
use super::{CubeLattice, EraHydrology, RiverGraph};
use crate::deep_time::YearsBp;
use crate::region::grid_codec::{GridDecodeError, Reader, Writer};

const MAGIC: &[u8; 4] = b"TFEH";
const VERSION: u32 = 1;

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
        self.rivers.write(w);
        w.u8(u8::from(self.data_lakes));
        w.len(self.unplaced_lake_levels.len());
        for name in &self.unplaced_lake_levels {
            w.str(name);
        }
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
        w.u32s(&self.basin_routed);
        w.len(self.course_cycle_cuts.len());
        for (a, b) in &self.course_cycle_cuts {
            w.u32(*a);
            w.u32(*b);
        }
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
        let n = r.len(57)?;
        let mut lakes = Vec::with_capacity(n);
        for _ in 0..n {
            lakes.push(Lake {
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
            });
        }
        let rivers = RiverGraph::read(r)?;
        let data_lakes = match r.u8()? {
            0 => false,
            1 => true,
            _ => return Err(GridDecodeError::Invalid("data lakes")),
        };
        let n = r.len(4)?;
        let mut unplaced_lake_levels = Vec::with_capacity(n);
        for _ in 0..n {
            unplaced_lake_levels.push(r.string()?);
        }
        let n = r.len(2)?;
        let coast = r
            .take(n * 2)?
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .collect();
        let ocean = r.u64s()?;
        let n = r.len(8)?;
        let mut lake_nodes = Vec::with_capacity(n);
        for _ in 0..n {
            let node = r.u32()?;
            let [lake, shore_steps] = r
                .take(4)?
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| u16::from_le_bytes(*c))
                .collect::<Vec<_>>()
                .try_into()
                .expect("two u16s");
            lake_nodes.push(LakeNode {
                node,
                lake,
                shore_steps,
            });
        }
        let n = r.len(28)?;
        let mut anchors = Vec::with_capacity(n);
        for _ in 0..n {
            anchors.push((r.u32()?, [r.f64()?, r.f64()?, r.f64()?]));
        }
        let basin_routed = r.u32s()?;
        let n = r.len(8)?;
        let mut course_cycle_cuts = Vec::with_capacity(n);
        for _ in 0..n {
            course_cycle_cuts.push((r.u32()?, r.u32()?));
        }
        Ok(EraHydrology {
            age,
            lattice,
            lakes,
            rivers,
            data_lakes,
            unplaced_lake_levels,
            coast,
            ocean,
            lake_nodes,
            anchors,
            basin_routed,
            course_cycle_cuts,
            memo: Default::default(),
            inlets: Default::default(),
        })
    }
}

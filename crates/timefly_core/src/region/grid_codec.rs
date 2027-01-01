//! A generated region as bytes and back ([`RegionGrid::to_bytes`], [`RegionGrid::from_bytes`]):
//! how the web's generation worker hands a finished region to the main thread. Every layer and
//! list is written whole, little-endian, so the grid read back equals the grid written.
//!
//! The format is internal to one build: the worker and the game always come from the same
//! commit, and a version mismatch is refused rather than read.

use bevy_math::DVec3;

use super::falls_ground::FallsGround;
use super::fine_shore::FineShore;
use super::grid::{Boulder, Field, RegionGrid, RegionSpec};
use super::ground_feature::{GroundFeature, GroundShape, Segment};
use super::land_cover::Survey;
use super::river_joins::RiverJoins;
use super::strata::StrataZone;
use super::volcano::VolcanicSurface;
use crate::deep_time::YearsBp;
use crate::geo::RenderDir;

const MAGIC: &[u8; 4] = b"TFRG";
const VERSION: u32 = 7;

/// Why bytes could not be read as a region.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GridDecodeError {
    /// Not a region at all, or one written by another format version.
    Header,
    /// The bytes ended before the region did.
    Truncated,
    /// A tag or count that no region writes.
    Invalid(&'static str),
    /// Bytes were left over after the region.
    Trailing(usize),
}

impl std::fmt::Display for GridDecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Header => f.write_str("not a region of this format version"),
            Self::Truncated => f.write_str("the region's bytes end early"),
            Self::Invalid(what) => write!(f, "invalid {what} in the region's bytes"),
            Self::Trailing(n) => write!(f, "{n} bytes left over after the region"),
        }
    }
}

impl std::error::Error for GridDecodeError {}

/// Little-endian writing.
pub struct Writer(pub Vec<u8>);

impl Writer {
    pub fn u8(&mut self, v: u8) {
        self.0.push(v);
    }
    pub fn u32(&mut self, v: u32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    pub fn f32(&mut self, v: f32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    pub fn u64(&mut self, v: u64) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    pub fn f64(&mut self, v: f64) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    pub fn len(&mut self, n: usize) {
        self.u32(u32::try_from(n).expect("a region list fits in u32"));
    }
    pub fn str(&mut self, s: &str) {
        self.len(s.len());
        self.0.extend_from_slice(s.as_bytes());
    }
    fn dvec3(&mut self, v: DVec3) {
        self.f64(v.x);
        self.f64(v.y);
        self.f64(v.z);
    }
    pub(crate) fn f32s(&mut self, v: &[f32]) {
        self.len(v.len());
        self.0.reserve(v.len() * 4);
        for x in v {
            self.0.extend_from_slice(&x.to_le_bytes());
        }
    }
    pub fn bytes(&mut self, v: &[u8]) {
        self.len(v.len());
        self.0.extend_from_slice(v);
    }
    fn quads(&mut self, v: &[[u8; 4]]) {
        self.len(v.len());
        self.0.reserve(v.len() * 4);
        for q in v {
            self.0.extend_from_slice(q);
        }
    }
    pub(crate) fn u16s<const N: usize>(&mut self, v: &[[u16; N]]) {
        self.len(v.len());
        self.0.reserve(v.len() * 2 * N);
        for q in v {
            for x in q {
                self.0.extend_from_slice(&x.to_le_bytes());
            }
        }
    }
    pub(crate) fn u32s(&mut self, v: &[u32]) {
        self.len(v.len());
        self.0.reserve(v.len() * 4);
        for x in v {
            self.0.extend_from_slice(&x.to_le_bytes());
        }
    }
    pub(crate) fn u64s(&mut self, v: &[u64]) {
        self.len(v.len());
        self.0.reserve(v.len() * 8);
        for x in v {
            self.0.extend_from_slice(&x.to_le_bytes());
        }
    }
}

/// Little-endian reading, refusing to run past the end.
pub struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, at: 0 }
    }
    pub fn take(&mut self, n: usize) -> Result<&'a [u8], GridDecodeError> {
        let end = self.at.checked_add(n).ok_or(GridDecodeError::Truncated)?;
        let s = self
            .bytes
            .get(self.at..end)
            .ok_or(GridDecodeError::Truncated)?;
        self.at = end;
        Ok(s)
    }
    fn array<const N: usize>(&mut self) -> Result<[u8; N], GridDecodeError> {
        Ok(self.take(N)?.try_into().expect("took N bytes"))
    }
    pub fn u8(&mut self) -> Result<u8, GridDecodeError> {
        Ok(self.take(1)?[0])
    }
    pub fn u32(&mut self) -> Result<u32, GridDecodeError> {
        Ok(u32::from_le_bytes(self.array()?))
    }
    pub fn f32(&mut self) -> Result<f32, GridDecodeError> {
        Ok(f32::from_le_bytes(self.array()?))
    }
    /// `N` floats in a row.
    pub fn floats<const N: usize>(&mut self) -> Result<[f32; N], GridDecodeError> {
        let mut out = [0.0; N];
        for v in &mut out {
            *v = self.f32()?;
        }
        Ok(out)
    }
    pub fn u64(&mut self) -> Result<u64, GridDecodeError> {
        Ok(u64::from_le_bytes(self.array()?))
    }
    pub fn f64(&mut self) -> Result<f64, GridDecodeError> {
        Ok(f64::from_le_bytes(self.array()?))
    }
    /// A list's length, checked against what is left at `each` bytes an entry.
    pub fn len(&mut self, each: usize) -> Result<usize, GridDecodeError> {
        let n = self.u32()? as usize;
        if n.saturating_mul(each) > self.bytes.len() - self.at {
            return Err(GridDecodeError::Truncated);
        }
        Ok(n)
    }
    pub fn string(&mut self) -> Result<String, GridDecodeError> {
        let n = self.len(1)?;
        String::from_utf8(self.take(n)?.to_vec()).map_err(|_| GridDecodeError::Invalid("text"))
    }
    fn dvec3(&mut self) -> Result<DVec3, GridDecodeError> {
        Ok(DVec3::new(self.f64()?, self.f64()?, self.f64()?))
    }
    pub(crate) fn f32s(&mut self) -> Result<Vec<f32>, GridDecodeError> {
        let n = self.len(4)?;
        Ok(self
            .take(n * 4)?
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| f32::from_le_bytes(*c))
            .collect())
    }
    pub fn bytes(&mut self) -> Result<Vec<u8>, GridDecodeError> {
        let n = self.len(1)?;
        Ok(self.take(n)?.to_vec())
    }
    fn quads(&mut self) -> Result<Vec<[u8; 4]>, GridDecodeError> {
        let n = self.len(4)?;
        Ok(self.take(n * 4)?.as_chunks::<4>().0.to_vec())
    }
    pub(crate) fn u16s<const N: usize>(&mut self) -> Result<Vec<[u16; N]>, GridDecodeError> {
        let n = self.len(2 * N)?;
        Ok(self
            .take(n * 2 * N)?
            .chunks_exact(2 * N)
            .map(|c| std::array::from_fn(|i| u16::from_le_bytes([c[2 * i], c[2 * i + 1]])))
            .collect())
    }
    pub(crate) fn u32s(&mut self) -> Result<Vec<u32>, GridDecodeError> {
        let n = self.len(4)?;
        Ok(self
            .take(n * 4)?
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| u32::from_le_bytes(*c))
            .collect())
    }
    pub(crate) fn u64s(&mut self) -> Result<Vec<u64>, GridDecodeError> {
        let n = self.len(8)?;
        Ok(self
            .take(n * 8)?
            .as_chunks::<8>()
            .0
            .iter()
            .map(|c| u64::from_le_bytes(*c))
            .collect())
    }
    pub fn rest(&self) -> usize {
        self.bytes.len() - self.at
    }
}

pub fn write_spec(w: &mut Writer, s: &RegionSpec) {
    w.dvec3(s.center.0);
    w.f64(s.snapshot.0);
    w.u32(s.seed);
    w.u32(s.inner_res);
    w.u32(s.apron_res);
    w.f64(s.sea_level_anomaly_m);
}

pub fn read_spec(r: &mut Reader) -> Result<RegionSpec, GridDecodeError> {
    Ok(RegionSpec {
        center: RenderDir(r.dvec3()?),
        snapshot: YearsBp(r.f64()?),
        seed: r.u32()?,
        inner_res: r.u32()?,
        apron_res: r.u32()?,
        sea_level_anomaly_m: r.f64()?,
    })
}

fn write_segment(w: &mut Writer, s: Segment) {
    w.f32(s.yaw_rad);
    w.f32(s.half_width_m);
    w.f32(s.grade);
}

fn read_segment(r: &mut Reader) -> Result<Segment, GridDecodeError> {
    Ok(Segment {
        yaw_rad: r.f32()?,
        half_width_m: r.f32()?,
        grade: r.f32()?,
    })
}

fn write_feature(w: &mut Writer, f: &GroundFeature) {
    w.f32(f.centre[0]);
    w.f32(f.centre[1]);
    w.f32(f.half_span_m);
    w.f32(f.elevation_m);
    match f.shape {
        GroundShape::Cone {
            depth_m,
            slope,
            extent_m,
        } => {
            w.u8(0);
            w.f32(depth_m);
            w.f32(slope);
            w.f32(extent_m);
        }
        GroundShape::Plug { base_m, extent_m } => {
            w.u8(1);
            w.f32(base_m);
            w.f32(extent_m);
        }
        GroundShape::Dike { axis, half_width_m } => {
            w.u8(2);
            w.f32(axis[0]);
            w.f32(axis[1]);
            w.f32(half_width_m);
        }
        GroundShape::Knob => w.u8(3),
        GroundShape::Pit {
            yaw_rad,
            depth_m,
            half_width_m,
        } => {
            w.u8(4);
            w.f32(yaw_rad);
            w.f32(depth_m);
            w.f32(half_width_m);
        }
        GroundShape::Pad {
            yaw_rad,
            shoulder_m,
            half_width_m,
        } => {
            w.u8(5);
            w.f32(yaw_rad);
            w.f32(shoulder_m);
            w.f32(half_width_m);
        }
        GroundShape::Level {
            yaw_rad,
            shoulder_m,
            half_width_m,
        } => {
            w.u8(10);
            w.f32(yaw_rad);
            w.f32(shoulder_m);
            w.f32(half_width_m);
        }
        GroundShape::Bank {
            yaw_rad,
            shoulder_m,
            half_width_m,
        } => {
            w.u8(6);
            w.f32(yaw_rad);
            w.f32(shoulder_m);
            w.f32(half_width_m);
        }
        GroundShape::Bed {
            yaw_rad,
            shoulder_m,
            half_width_m,
        } => {
            w.u8(7);
            w.f32(yaw_rad);
            w.f32(shoulder_m);
            w.f32(half_width_m);
        }
        GroundShape::Gorge(s) => {
            w.u8(8);
            write_segment(w, s);
        }
        GroundShape::GorgeWater(s) => {
            w.u8(9);
            write_segment(w, s);
        }
    }
}

fn read_feature(r: &mut Reader) -> Result<GroundFeature, GridDecodeError> {
    let [x, z, half_span_m, elevation_m] = r.floats()?;
    Ok(GroundFeature {
        centre: [x, z],
        half_span_m,
        elevation_m,
        shape: read_shape(r)?,
    })
}

/// A ground shape as [`write_feature`] tags it.
fn read_shape(r: &mut Reader) -> Result<GroundShape, GridDecodeError> {
    Ok(match r.u8()? {
        0 => {
            let [depth_m, slope, extent_m] = r.floats()?;
            GroundShape::Cone {
                depth_m,
                slope,
                extent_m,
            }
        }
        1 => {
            let [base_m, extent_m] = r.floats()?;
            GroundShape::Plug { base_m, extent_m }
        }
        2 => {
            let [ax, az, half_width_m] = r.floats()?;
            GroundShape::Dike {
                axis: [ax, az],
                half_width_m,
            }
        }
        3 => GroundShape::Knob,
        4 => {
            let [yaw_rad, depth_m, half_width_m] = r.floats()?;
            GroundShape::Pit {
                yaw_rad,
                depth_m,
                half_width_m,
            }
        }
        5 => {
            let [yaw_rad, shoulder_m, half_width_m] = r.floats()?;
            GroundShape::Pad {
                yaw_rad,
                shoulder_m,
                half_width_m,
            }
        }
        6 => {
            let [yaw_rad, shoulder_m, half_width_m] = r.floats()?;
            GroundShape::Bank {
                yaw_rad,
                shoulder_m,
                half_width_m,
            }
        }
        7 => {
            let [yaw_rad, shoulder_m, half_width_m] = r.floats()?;
            GroundShape::Bed {
                yaw_rad,
                shoulder_m,
                half_width_m,
            }
        }
        8 => GroundShape::Gorge(read_segment(r)?),
        9 => GroundShape::GorgeWater(read_segment(r)?),
        10 => {
            let [yaw_rad, shoulder_m, half_width_m] = r.floats()?;
            GroundShape::Level {
                yaw_rad,
                shoulder_m,
                half_width_m,
            }
        }
        _ => return Err(GridDecodeError::Invalid("ground shape")),
    })
}

fn write_field(w: &mut Writer, f: &Field) {
    w.u32(f.res);
    w.f64(f.size_m);
    w.len(f.ground_features.len());
    for g in &f.ground_features {
        write_feature(w, g);
    }
    w.len(f.level_ground.pads().len());
    for g in f.level_ground.pads() {
        write_feature(w, g);
    }
    w.len(f.strata.len());
    for z in &f.strata {
        z.write(w);
    }
    f.shore.write(w);
    f.falls.write(w);
    write_joins(w, &f.river_joins);
    w.f32s(&f.elevation_m);
    // `VolcanicSurface` is `repr(transparent)` over its byte.
    let volcanic: Vec<u8> = f.volcanic.iter().map(|v| v.0).collect();
    w.bytes(&volcanic);
    w.quads(&f.surface);
    w.quads(&f.ecology);
    w.quads(&f.landuse);
    w.quads(&f.forest);
    let survey = f.surveyed_land.rows();
    w.len(survey.len());
    for row in survey {
        for x in row {
            w.f32(*x);
        }
    }
    w.f32s(&f.water_level_m);
    w.u16s(&f.river);
    w.u64s(&f.river_mask);
    w.u32s(&f.river_starts);
    w.u16s(&f.river_geometry);
}

fn read_features(r: &mut Reader) -> Result<Vec<GroundFeature>, GridDecodeError> {
    let n = r.len(17)?;
    (0..n).map(|_| read_feature(r)).collect()
}

fn write_joins(w: &mut Writer, joins: &RiverJoins) {
    for v in joins.first.into_iter().chain(joins.size) {
        w.u32(v);
    }
    w.u32s(&joins.blocks);
    w.u32s(&joins.cells);
    w.f32s(joins.pieces.as_flattened());
}

fn read_joins(r: &mut Reader) -> Result<RiverJoins, GridDecodeError> {
    let first = [r.u32()?, r.u32()?];
    let size = [r.u32()?, r.u32()?];
    let (blocks, cells, flat) = (r.u32s()?, r.u32s()?, r.f32s()?);
    let (pieces, []) = flat.as_chunks::<4>() else {
        return Err(GridDecodeError::Invalid("river joins"));
    };
    let joins = RiverJoins {
        first,
        size,
        blocks,
        cells,
        pieces: pieces.to_vec(),
    };
    joins.validate().map_err(GridDecodeError::Invalid)?;
    Ok(joins)
}

fn read_field(r: &mut Reader) -> Result<Field, GridDecodeError> {
    let res = r.u32()?;
    let size_m = r.f64()?;
    let ground_features = read_features(r)?;
    let level = read_features(r)?;
    let n = r.len(1)?;
    let strata = (0..n)
        .map(|_| StrataZone::read(r))
        .collect::<Result<_, _>>()?;
    let shore = FineShore::read(r)?;
    let falls = FallsGround::read(r)?;
    let river_joins = read_joins(r)?;
    let elevation_m = r.f32s()?;
    let volcanic = r.bytes()?.into_iter().map(VolcanicSurface).collect();
    let surface = r.quads()?;
    let ecology = r.quads()?;
    let landuse = r.quads()?;
    let forest = r.quads()?;
    let n = r.len(16)?;
    let rows = (0..n)
        .map(|_| Ok([r.f32()?, r.f32()?, r.f32()?, r.f32()?]))
        .collect::<Result<Vec<_>, GridDecodeError>>()?;
    let surveyed_land = Survey::decode(rows).map_err(GridDecodeError::Invalid)?;
    let field = Field {
        revision: Default::default(),
        ground_features,
        level_ground: super::level_ground::LevelGround::new(level),
        strata,
        shore,
        falls,
        river_joins,
        res,
        size_m,
        elevation_m,
        volcanic,
        surface,
        ecology,
        landuse,
        forest,
        surveyed_land,
        water_level_m: r.f32s()?,
        river: r.u16s()?,
        river_mask: r.u64s()?,
        river_starts: r.u32s()?,
        river_geometry: r.u16s()?,
    };
    field.validate_shape().map_err(GridDecodeError::Invalid)?;
    Ok(field)
}

fn write_boulder(w: &mut Writer, b: &Boulder) {
    w.dvec3(b.dir);
    w.f32(b.base_m);
    w.f32(b.radius_m);
    w.u32(b.seed);
    w.f32(b.wet);
    w.f32(b.level_m);
    w.f32(b.flow_mps[0]);
    w.f32(b.flow_mps[1]);
    w.u8(u8::from(b.collar));
    w.f32(b.wake_radii);
}

fn read_boulder(r: &mut Reader) -> Result<Boulder, GridDecodeError> {
    Ok(Boulder {
        dir: r.dvec3()?,
        base_m: r.f32()?,
        radius_m: r.f32()?,
        seed: r.u32()?,
        wet: r.f32()?,
        level_m: r.f32()?,
        flow_mps: [r.f32()?, r.f32()?],
        collar: match r.u8()? {
            0 => false,
            1 => true,
            _ => return Err(GridDecodeError::Invalid("boulder collar")),
        },
        wake_radii: r.f32()?,
    })
}

impl RegionGrid {
    /// The region as bytes, for [`from_bytes`](Self::from_bytes) in another instance of the
    /// same build.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = Writer(Vec::with_capacity(self.bytes() + 4096));
        self.write(&mut w);
        w.0
    }

    /// Appends [`to_bytes`](Self::to_bytes)'s bytes, length first, without a copy of its own.
    pub fn write_sized(&self, w: &mut Writer) {
        w.0.reserve(self.bytes() + 4096);
        let at = w.0.len();
        w.u32(0);
        self.write(w);
        let n = u32::try_from(w.0.len() - at - 4).expect("a region fits in u32");
        w.0[at..at + 4].copy_from_slice(&n.to_le_bytes());
    }

    fn write(&self, w: &mut Writer) {
        w.0.extend_from_slice(MAGIC);
        w.u32(VERSION);
        write_spec(w, &self.spec);
        write_field(w, &self.inner);
        write_field(w, &self.apron);
        w.len(self.boulders.len());
        for b in &self.boulders {
            write_boulder(w, b);
        }
    }

    /// The region [`to_bytes`](Self::to_bytes) wrote.
    pub fn from_bytes(bytes: &[u8]) -> Result<RegionGrid, GridDecodeError> {
        let mut r = Reader::new(bytes);
        if r.take(4).ok() != Some(MAGIC.as_slice()) || r.u32().ok() != Some(VERSION) {
            return Err(GridDecodeError::Header);
        }
        let spec = read_spec(&mut r)?;
        let inner = read_field(&mut r)?;
        let apron = read_field(&mut r)?;
        if inner.res != spec.inner_res || apron.res != spec.apron_res {
            return Err(GridDecodeError::Invalid("field resolution"));
        }
        let n = r.len(53)?;
        let boulders = (0..n)
            .map(|_| read_boulder(&mut r))
            .collect::<Result<_, _>>()?;
        match r.rest() {
            0 => Ok(RegionGrid {
                spec,
                inner,
                apron,
                boulders,
            }),
            n => Err(GridDecodeError::Trailing(n)),
        }
    }
}

#[cfg(any(test, feature = "test-tables"))]
pub mod fixtures {
    //! Grids with every field set, for byte round trips here and in the worldgen crate.
    use super::*;
    use crate::geo::{geo_to_render, latlon_to_geo};

    pub fn field(res: u32, size_m: f64, seed: u32) -> Field {
        let n = (res * res) as usize;
        let f = |i: usize| ((i as u32).wrapping_mul(2_654_435_761) ^ seed) as f32 * 1e-6;
        let mut field = Field::dry(
            res,
            size_m,
            (0..n).map(f).collect(),
            (0..n)
                .map(|i| [i as u8, (i >> 8) as u8, seed as u8, 7])
                .collect(),
        );
        field.ecology = (0..n).map(|i| [1, i as u8, 3, 4]).collect();
        field.landuse = (0..n).map(|i| [i as u8, 0, 255, 9]).collect();
        field.forest = (0..n).map(|i| [7, i as u8, 2, 3]).collect();
        field.volcanic = (0..n).map(|i| VolcanicSurface((i % 97) as u8)).collect();
        field.river = (0..n).map(|i| [i as u16, 1, 2, u16::MAX]).collect();
        field.ground_features = vec![
            GroundFeature {
                centre: [1.0, -2.0],
                half_span_m: 30.0,
                elevation_m: 512.5,
                shape: GroundShape::Cone {
                    depth_m: 3.0,
                    slope: 0.4,
                    extent_m: 90.0,
                },
            },
            GroundFeature {
                centre: [0.0, 0.0],
                half_span_m: 1.0,
                elevation_m: -1.0,
                shape: GroundShape::GorgeWater(Segment {
                    yaw_rad: 0.3,
                    half_width_m: 12.0,
                    grade: -0.01,
                }),
            },
            GroundFeature {
                centre: [9.0, 9.0],
                half_span_m: 2.0,
                elevation_m: 4.0,
                shape: GroundShape::Knob,
            },
        ];
        let court = GroundFeature::level([3.0, -4.0], [18.0, 17.0], 0.3, 21.0, 2.0);
        field.level_ground = super::super::level_ground::LevelGround::new(vec![court]);
        field.surveyed_land = Survey::from_rows(vec![[1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 8.0]]);
        field
    }

    /// A Fuji grid with every field set, for byte round trips.
    pub fn grid() -> RegionGrid {
        let spec = RegionSpec {
            inner_res: 33,
            apron_res: 17,
            sea_level_anomaly_m: -42.5,
            ..RegionSpec::new(
                geo_to_render(latlon_to_geo(35.36, 138.73)),
                YearsBp(169.0),
                7,
            )
        };
        let mut inner = field(33, 300_000.0, 1);
        inner.strata = crate::region::strata::test_zones();
        inner.shore = crate::region::fine_shore::test_shore(3, 4);
        inner.river_joins = crate::region::river_joins::test_joins(5, 9);
        inner.falls = crate::region::falls_ground::test_falls(120.0, -80.0);
        RegionGrid {
            spec,
            inner,
            apron: field(17, 2_400_000.0, 2),
            boulders: vec![Boulder {
                dir: DVec3::new(0.1, 0.2, 0.97).normalize(),
                base_m: 3.0,
                radius_m: 1.5,
                seed: 99,
                wet: 0.5,
                level_m: 3.5,
                flow_mps: [0.25, -1.0],
                collar: true,
                wake_radii: 2.0,
            }],
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::fixtures::grid;
    use super::*;

    #[test]
    fn a_region_reads_back_as_written() {
        let g = grid();
        let bytes = g.to_bytes();
        assert_eq!(RegionGrid::from_bytes(&bytes), Ok(g));
    }

    #[test]
    fn river_joins_round_trip_and_damaged_ones_are_refused() {
        let round = |joins: &RiverJoins| {
            let mut w = Writer(Vec::new());
            write_joins(&mut w, joins);
            read_joins(&mut Reader::new(&w.0))
        };
        let joins = crate::region::river_joins::test_joins(5, 9);
        assert_eq!(round(&joins).unwrap(), joins);
        let mut lost = joins.clone();
        lost.cells[0] = 1000;
        assert!(round(&lost).is_err());
        let mut endless = joins;
        endless.pieces.last_mut().unwrap()[2] = 0.0;
        assert!(round(&endless).is_err());
    }

    #[test]
    fn dense_and_compact_fields_must_match_the_spec() {
        let mut g = grid();
        g.inner.free_rivers();
        assert_eq!(RegionGrid::from_bytes(&g.to_bytes()).unwrap(), g);
        let invalid = |g: &RegionGrid| {
            assert!(matches!(
                RegionGrid::from_bytes(&g.to_bytes()),
                Err(GridDecodeError::Invalid(_))
            ))
        };
        g.spec.inner_res += 1;
        invalid(&g);
        g.spec.inner_res -= 1;
        g.apron.river_mask.push(0);
        invalid(&g);
        g.apron.river_mask.clear();
        g.inner.ecology.pop();
        invalid(&g);
    }

    #[test]
    fn surveyed_land_is_validated_before_traversal() {
        let mut g = grid();
        let bounds = [0., 0., 1., 1.];
        let escape = |n| [0., 0., 0., n];
        let tri = [[0., 0., 1., 0.], [0., 1., 1., 1.]];
        let mut rows = vec![bounds, escape(6.), bounds, escape(4.), tri[0], tri[1]];
        g.inner.surveyed_land = Survey::from_rows(rows.clone());
        assert_eq!(RegionGrid::from_bytes(&g.to_bytes()).unwrap(), g);
        for skip in [0., -2., 2.5, 3., 6., f32::NAN, f32::INFINITY] {
            rows[3] = escape(skip);
            g.inner.surveyed_land = Survey::from_rows(rows.clone());
            assert!(matches!(
                RegionGrid::from_bytes(&g.to_bytes()),
                Err(GridDecodeError::Invalid(_))
            ));
        }
        for invalid in [
            vec![bounds],
            vec![bounds, escape(4.), bounds, escape(4.), tri[0], tri[1]],
        ] {
            g.inner.surveyed_land = Survey::from_rows(invalid);
            assert!(matches!(
                RegionGrid::from_bytes(&g.to_bytes()),
                Err(GridDecodeError::Invalid(_))
            ));
        }
    }

    #[test]
    fn bad_bytes_are_refused_not_read() {
        let bytes = grid().to_bytes();
        assert_eq!(
            RegionGrid::from_bytes(&bytes[..bytes.len() - 1]),
            Err(GridDecodeError::Truncated)
        );
        let mut longer = bytes.clone();
        longer.push(0);
        assert_eq!(
            RegionGrid::from_bytes(&longer),
            Err(GridDecodeError::Trailing(1))
        );
        let mut other = bytes.clone();
        other[4] = VERSION as u8 + 1;
        assert_eq!(RegionGrid::from_bytes(&other), Err(GridDecodeError::Header));
        assert_eq!(RegionGrid::from_bytes(&[]), Err(GridDecodeError::Header));
    }

    #[test]
    fn every_ground_shape_reads_back_and_an_unknown_one_is_refused() {
        let segment = Segment {
            yaw_rad: 0.5,
            half_width_m: 7.0,
            grade: 0.02,
        };
        let shapes = [
            GroundShape::Cone {
                depth_m: 3.0,
                slope: 0.4,
                extent_m: 90.0,
            },
            GroundShape::Plug {
                base_m: 4.0,
                extent_m: 20.0,
            },
            GroundShape::Dike {
                axis: [0.6, 0.8],
                half_width_m: 5.0,
            },
            GroundShape::Knob,
            GroundShape::Pit {
                yaw_rad: 1.0,
                depth_m: 2.0,
                half_width_m: 3.0,
            },
            GroundShape::Pad {
                yaw_rad: 1.5,
                shoulder_m: 2.5,
                half_width_m: 3.5,
            },
            GroundShape::Bank {
                yaw_rad: -1.5,
                shoulder_m: 4.5,
                half_width_m: 5.5,
            },
            GroundShape::Bed {
                yaw_rad: 0.25,
                shoulder_m: 6.5,
                half_width_m: 7.5,
            },
            GroundShape::Gorge(segment),
            GroundShape::GorgeWater(segment),
            GroundShape::Level {
                yaw_rad: 0.75,
                shoulder_m: 1.5,
                half_width_m: 17.5,
            },
        ];
        for (k, shape) in shapes.into_iter().enumerate() {
            let feature = GroundFeature {
                centre: [k as f32, -1.0],
                half_span_m: 10.0,
                elevation_m: 100.0 + k as f32,
                shape,
            };
            let mut w = Writer(Vec::new());
            write_feature(&mut w, &feature);
            assert_eq!(read_feature(&mut Reader::new(&w.0)), Ok(feature));
            // Every shape's fields are read in full: one byte short is refused.
            assert_eq!(
                read_feature(&mut Reader::new(&w.0[..w.0.len() - 1])),
                Err(GridDecodeError::Truncated)
            );
        }
        let mut w = Writer(Vec::new());
        for v in [0.0, 0.0, 1.0, 1.0] {
            w.f32(v);
        }
        w.u8(11);
        assert_eq!(
            read_feature(&mut Reader::new(&w.0)),
            Err(GridDecodeError::Invalid("ground shape"))
        );
    }
}

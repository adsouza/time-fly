//! A generated region as bytes and back ([`RegionGrid::to_bytes`], [`RegionGrid::from_bytes`]):
//! how the web's generation worker hands a finished region to the main thread. Every layer and
//! list is written whole, little-endian, so the grid read back equals the grid written.
//!
//! The format is internal to one build: the worker and the game always come from the same
//! commit, and a version mismatch is refused rather than read.

pub use super::codec_io::{GridDecodeError, Reader, Writer};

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
    // `VolcanicSurface` wraps its single byte; write directly without a temporary Vec<u8>.
    w.len(f.volcanic.len());
    w.0.reserve(f.volcanic.len());
    w.0.extend(f.volcanic.iter().map(|v| v.0));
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

/// Flush threshold for [`ChunkedWriter`]. Keeps peak serialization buffer small when streaming a
/// finished region straight to disk.
const STREAM_CHUNK_BYTES: usize = 256 * 1024;
const STREAM_SLICE_ITEMS: usize = 16_384;

/// A bounded-memory writer that flushes contiguous chunks with their byte offsets to `emit`.
pub struct ChunkedWriter<'a> {
    buf: Vec<u8>,
    flushed: usize,
    ok: bool,
    emit: &'a mut dyn FnMut(usize, &[u8]) -> bool,
}

impl<'a> ChunkedWriter<'a> {
    pub fn new(emit: &'a mut dyn FnMut(usize, &[u8]) -> bool) -> Self {
        Self {
            buf: Vec::with_capacity(STREAM_CHUNK_BYTES + 4096),
            flushed: 0,
            ok: true,
            emit,
        }
    }

    pub fn pos(&self) -> usize {
        self.flushed + self.buf.len()
    }

    pub fn write_with(&mut self, f: impl FnOnce(&mut Writer)) {
        if !self.ok {
            return;
        }
        let mut w = Writer(std::mem::take(&mut self.buf));
        f(&mut w);
        self.buf = w.0;
        if self.buf.len() >= STREAM_CHUNK_BYTES {
            self.flush();
        }
    }

    fn flush(&mut self) {
        if !self.ok || self.buf.is_empty() {
            return;
        }
        self.ok = (self.emit)(self.flushed, &self.buf);
        self.flushed += self.buf.len();
        self.buf.clear();
    }

    pub fn finish(mut self) -> Option<usize> {
        self.flush();
        self.ok.then_some(self.flushed)
    }
}

fn write_chunked<T>(
    out: &mut ChunkedWriter<'_>,
    items: &[T],
    per_chunk: usize,
    mut write_item: impl FnMut(&mut Writer, &T),
) {
    out.write_with(|w| w.len(items.len()));
    for chunk in items.chunks(per_chunk) {
        out.write_with(|w| {
            for item in chunk {
                write_item(w, item);
            }
        });
    }
}

fn write_field_stream(out: &mut ChunkedWriter<'_>, f: &Field) {
    out.write_with(|w| {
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
    });
    write_chunked(out, &f.elevation_m, STREAM_SLICE_ITEMS, |w, x| w.f32(*x));
    write_chunked(out, &f.volcanic, STREAM_SLICE_ITEMS * 4, |w, v| w.u8(v.0));
    write_chunked(out, &f.surface, STREAM_SLICE_ITEMS, |w, q| {
        w.0.extend_from_slice(q)
    });
    write_chunked(out, &f.ecology, STREAM_SLICE_ITEMS, |w, q| {
        w.0.extend_from_slice(q)
    });
    write_chunked(out, &f.landuse, STREAM_SLICE_ITEMS, |w, q| {
        w.0.extend_from_slice(q)
    });
    write_chunked(out, &f.forest, STREAM_SLICE_ITEMS, |w, q| {
        w.0.extend_from_slice(q)
    });
    write_chunked(out, f.surveyed_land.rows(), 4_096, |w, row| {
        for x in row {
            w.f32(*x);
        }
    });
    write_chunked(out, &f.water_level_m, STREAM_SLICE_ITEMS, |w, x| w.f32(*x));
    write_chunked(out, &f.river, STREAM_SLICE_ITEMS / 2, |w, q| {
        for x in q {
            w.0.extend_from_slice(&x.to_le_bytes());
        }
    });
    write_chunked(out, &f.river_mask, STREAM_SLICE_ITEMS / 2, |w, x| w.u64(*x));
    write_chunked(out, &f.river_starts, STREAM_SLICE_ITEMS, |w, x| w.u32(*x));
    write_chunked(out, &f.river_geometry, STREAM_SLICE_ITEMS, |w, q| {
        for x in q {
            w.0.extend_from_slice(&x.to_le_bytes());
        }
    });
}

fn read_vec<T>(
    r: &mut Reader,
    each: usize,
    mut read: impl FnMut(&mut Reader) -> Result<T, GridDecodeError>,
) -> Result<Vec<T>, GridDecodeError> {
    let n = r.len(each)?;
    (0..n).map(|_| read(r)).collect()
}

struct RiverLayers {
    water_level_m: Vec<f32>,
    river: Vec<[u16; 4]>,
    river_mask: Vec<u64>,
    river_starts: Vec<u32>,
    river_geometry: Vec<[u16; 2]>,
}

fn read_rivers(r: &mut Reader) -> Result<RiverLayers, GridDecodeError> {
    Ok(RiverLayers {
        water_level_m: r.f32s()?,
        river: r.u16s()?,
        river_mask: r.u64s()?,
        river_starts: r.u32s()?,
        river_geometry: r.u16s()?,
    })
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
    let ground_features = read_vec(r, 17, read_feature)?;
    let level = read_vec(r, 17, read_feature)?;
    let strata = read_vec(r, 1, StrataZone::read)?;
    let shore = FineShore::read(r)?;
    let falls = FallsGround::read(r)?;
    let river_joins = read_joins(r)?;
    let elevation_m = r.f32s()?;
    let volcanic = r.bytes()?.into_iter().map(VolcanicSurface).collect();
    let surface = r.quads()?;
    let ecology = r.quads()?;
    let landuse = r.quads()?;
    let forest = r.quads()?;
    let rows = read_vec(r, 16, |r| r.floats::<4>())?;
    let surveyed_land = Survey::decode(rows).map_err(GridDecodeError::Invalid)?;
    let rivers = read_rivers(r)?;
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
        water_level_m: rivers.water_level_m,
        river: rivers.river,
        river_mask: rivers.river_mask,
        river_starts: rivers.river_starts,
        river_geometry: rivers.river_geometry,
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

    /// Writes the exact same bytes as [`Self::to_bytes`] through a bounded-memory chunked writer.
    pub fn write_stream(&self, out: &mut ChunkedWriter<'_>) {
        out.write_with(|w| {
            w.0.extend_from_slice(MAGIC);
            w.u32(VERSION);
            write_spec(w, &self.spec);
        });
        write_field_stream(out, &self.inner);
        write_field_stream(out, &self.apron);
        write_chunked(out, &self.boulders, STREAM_SLICE_ITEMS / 4, write_boulder);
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
                dir: bevy_math::DVec3::new(0.1, 0.2, 0.97).normalize(),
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

    #[test]
    fn read_field_refuses_truncated_input_across_sections() {
        let field = fixtures::field(5, 100.0, 1);
        let mut w = Writer(Vec::new());
        write_field(&mut w, &field);
        assert!(read_field(&mut Reader::new(&w.0)).is_ok());
        for cut in [1, 8, 24, w.0.len() / 2, w.0.len() - 1] {
            assert_eq!(
                read_field(&mut Reader::new(&w.0[..cut])),
                Err(GridDecodeError::Truncated),
                "cut {cut} of {}",
                w.0.len()
            );
        }
    }
}

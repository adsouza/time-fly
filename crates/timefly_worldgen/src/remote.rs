//! The messages between the game and the web's region worker: the worker gets the globe's
//! timeline and plates and the data tables once ([`Setup`]), each input grid once under a key
//! ([`ToWorker::Grids`]), an era's pass inputs once per era ([`PassRequest`]) and then regions
//! by keys ([`GenerateRequest`]); it answers with the region's bytes ([`FromWorker::Done`]).
//!
//! Every message is one little-endian byte string, so it crosses as a transferred buffer. The
//! worker builds the same [`GenInputs`] and [`HydroInputs`] the game would, from the same grids,
//! so its regions equal the game's.

use std::collections::HashMap;
use std::sync::Arc;

use crate::pass::HydroInputs;
use crate::run::{GenInputs, PrepTimes, RegionRun};
use timefly_core::deep_time::YearsBp;
use timefly_core::formats::{DType, Grid, GridKind};
use timefly_core::geodynamics::CrustModel;
use timefly_core::hydrology::climate::{ClimateTable, RegionClimate};
use timefly_core::hydrology::{EraHydrology, LatticeSizes};
use timefly_core::landuse::LandUseSteps;
use timefly_core::region::biome::Climate;
use timefly_core::region::grid::{RegionGrid, RegionSpec};
use timefly_core::region::grid_codec::{GridDecodeError, Reader, Writer, read_spec, write_spec};
use timefly_core::region::tiles::TileSet;
use timefly_core::surface::{FrameMeta, FrameSource, Timeline};
use timefly_core::work::Doing;

const MAGIC: &[u8; 4] = b"TFWK";
const VERSION: u32 = 6;

/// A grid's key: the game gives each grid it sends one, and drops it when it no longer holds
/// the grid.
pub type GridKey = u32;

/// What the worker needs before anything else: the globe's timeline and plates (as the
/// manifest's frames, sea level curve and plate files) and the fetched data tables.
#[derive(Clone, Debug, PartialEq)]
pub struct Setup {
    pub frames: Vec<FrameMeta>,
    pub sea_level: Vec<(f64, f64)>,
    /// The `.tfplates` file's bytes.
    pub footprints: Vec<u8>,
    /// The `.tfrot` file's bytes.
    pub rotations: Vec<u8>,
    /// Every fetched table, by its path under `data/`.
    pub tables: Vec<(String, Vec<u8>)>,
}

/// An era's pass inputs ([`HydroInputs`]) by key.
#[derive(Clone, Debug, PartialEq)]
pub struct PassRequest {
    pub id: u32,
    pub age: YearsBp,
    pub sizes: LatticeSizes,
    pub overview: Option<GridKey>,
    pub frames: Vec<Option<GridKey>>,
    pub climate: Option<([GridKey; 2], f64)>,
    pub climate_today: Option<GridKey>,
    pub table: ClimateTable,
    /// Whether the game wants the era back ([`FromWorker::PassDone`]'s `era`): it runs no pass
    /// of its own then.
    pub send_back: bool,
    /// The pass as the site ships it ([`HydroInputs::ready`]).
    pub ready: Option<Arc<[u8]>>,
}

/// A region's climate ([`RegionClimate`]) by key.
#[derive(Clone, Debug, PartialEq)]
pub struct ClimateKeys {
    pub today: GridKey,
    pub bracket: [GridKey; 2],
    pub older_weight: f64,
}

/// A region's land-use steps ([`LandUseSteps`]) by key.
#[derive(Clone, Debug, PartialEq)]
pub struct LandUseKeys {
    pub ages: Vec<YearsBp>,
    pub grids: Vec<Option<GridKey>>,
    pub density_scale: f32,
}

/// A region's inputs ([`GenInputs`]) by key. `pass_id` names the pass ([`PassRequest::id`]) the
/// region refines, if it has one.
#[derive(Clone, Debug, PartialEq)]
pub struct GenerateRequest {
    pub id: u32,
    pub spec: RegionSpec,
    /// Units per prep step between the worker's checkpoints.
    pub prep_step: u32,
    pub tiles: Vec<((u8, u8), GridKey)>,
    pub overview: Option<GridKey>,
    pub frames: Vec<Option<GridKey>>,
    pub fallback: bool,
    pub pass_id: Option<u32>,
    pub climate: Option<ClimateKeys>,
    pub landuse: Option<LandUseKeys>,
    /// Whether the worker keeps the region on disk under its id ([`FromWorker::Kept`]), for a
    /// [`ToWorker::Want`] later.
    pub keep: bool,
    /// Whether the game wants the region as soon as it is made. One it doesn't is made ahead of
    /// need: settlement tiles go before it.
    pub send: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ToWorker {
    Setup(Setup),
    /// Grids to keep under their keys, and keys to forget.
    Grids {
        put: Vec<(GridKey, Arc<Grid>)>,
        drop: Vec<GridKey>,
    },
    Pass(PassRequest),
    Generate(GenerateRequest),
    Cancel {
        id: u32,
    },
    /// The game wants region `id` after all: once it is made, or from disk.
    Want {
        id: u32,
    },
    /// Region `id` need not be kept on disk any more.
    Forget {
        id: u32,
    },
    /// The settlements of the region the worker made as `region`, whose tiles the game asks for
    /// next as `id`'s: their land use by key, and the rest as `timefly_settlement::remote` writes
    /// it, which this crate does not read. They replace the last region's.
    Settlements {
        id: u32,
        region: u32,
        landuse: LandUseKeys,
        parts: Vec<u8>,
    },
    /// One tile of the settlements sent as `settlements`, as `timefly_settlement::remote` writes
    /// it. Regions and passes go first.
    Tile {
        id: u32,
        settlements: u32,
        request: Vec<u8>,
    },
    /// One fetched table, sent before the [`ToWorker::Setup`] that installs them, so neither
    /// side holds a second copy of all of them at once.
    Table {
        path: String,
        bytes: Vec<u8>,
    },
}

#[derive(Debug)]
pub enum FromWorker {
    /// The setup is in: requests may follow.
    Ready,
    SetupFailed(String),
    PassDone {
        id: u32,
        age: YearsBp,
        error: Option<String>,
        /// The pass's compute in the worker.
        ms: f64,
        /// The era itself, when the game asked for it ([`PassRequest::send_back`]).
        era: Option<Arc<EraHydrology>>,
    },
    Done {
        id: u32,
        run: Box<RegionRun>,
        /// The run's compute in the worker.
        ms: f64,
    },
    /// The region could not be made there (a missing grid or pass, or a generation error):
    /// the game runs it itself.
    Failed {
        id: u32,
        error: String,
    },
    /// It can keep this many regions on disk ([`GenerateRequest::keep`]).
    Shelf {
        slots: u32,
    },
    /// Region `id` is made and kept on disk. If the game wants it, it follows.
    Kept {
        id: u32,
        /// The run's compute in the worker.
        ms: f64,
    },
    /// What it does for a pass or a region it is still at.
    Progress {
        id: u32,
        doing: Doing,
    },
    /// A settlement tile, as `timefly_settlement::remote` writes it.
    Tile {
        id: u32,
        /// The tile's compute in the worker.
        ms: f64,
        tile: Vec<u8>,
    },
    /// The tile could not be placed there: the game places it itself.
    TileFailed {
        id: u32,
        error: String,
    },
    /// The worker's memory, sent when its wasm memory grows or it finishes a pass or region
    /// (for reports): `bytes` of wasm memory, `live` bytes allocated now, the `peak` allocated
    /// since the last report, and what it did `after` which it reports.
    Memory {
        bytes: u64,
        live: u64,
        peak: u64,
        after: String,
    },
}

/// Why the worker could not build a request's inputs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InputError {
    MissingGrid(GridKey),
    MissingPass(u32),
    BadGrid(&'static str),
    NotSetUp,
}

impl std::fmt::Display for InputError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InputError::MissingGrid(k) => write!(f, "grid {k} was never sent"),
            InputError::MissingPass(id) => {
                write!(f, "no pass with id {id}")
            }
            InputError::BadGrid(what) => write!(f, "a sent grid does not fit as {what}"),
            InputError::NotSetUp => f.write_str("the worker has no setup"),
        }
    }
}

impl std::error::Error for InputError {}

fn header(w: &mut Writer, tag: u8) {
    w.0.extend_from_slice(MAGIC);
    w.u32(VERSION);
    w.u8(tag);
}

/// A message that is all `id`, or starts with it.
fn write_id(w: &mut Writer, tag: u8, id: u32) {
    header(w, tag);
    w.u32(id);
}

fn open(bytes: &[u8]) -> Result<(Reader<'_>, u8), GridDecodeError> {
    if bytes.len() < 9 || &bytes[..4] != MAGIC {
        return Err(GridDecodeError::Header);
    }
    let mut r = Reader::new(&bytes[4..]);
    if r.u32()? != VERSION {
        return Err(GridDecodeError::Header);
    }
    let tag = r.u8()?;
    Ok((r, tag))
}

fn finish<T>(r: &Reader, value: T) -> Result<T, GridDecodeError> {
    match r.rest() {
        0 => Ok(value),
        n => Err(GridDecodeError::Trailing(n)),
    }
}

fn write_key(w: &mut Writer, k: Option<GridKey>) {
    match k {
        Some(k) => {
            w.u8(1);
            w.u32(k);
        }
        None => w.u8(0),
    }
}

fn read_key(r: &mut Reader) -> Result<Option<GridKey>, GridDecodeError> {
    match r.u8()? {
        0 => Ok(None),
        1 => Ok(Some(r.u32()?)),
        _ => Err(GridDecodeError::Invalid("option tag")),
    }
}

fn flag(r: &mut Reader) -> Result<bool, GridDecodeError> {
    match r.u8()? {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(GridDecodeError::Invalid("option tag")),
    }
}

/// A [`ToWorker::Pass`]'s request, after its tag.
fn read_pass(r: &mut Reader) -> Result<PassRequest, GridDecodeError> {
    let id = r.u32()?;
    let age = YearsBp(r.f64()?);
    let sizes = LatticeSizes {
        recent_n: r.u32()?,
        deep_n: r.u32()?,
    };
    let overview = read_key(r)?;
    let frames = read_keys(r)?;
    let climate = if flag(r)? {
        Some(([r.u32()?, r.u32()?], r.f64()?))
    } else {
        None
    };
    Ok(PassRequest {
        id,
        age,
        sizes,
        overview,
        frames,
        climate,
        climate_today: read_key(r)?,
        table: read_table(r)?,
        send_back: flag(r)?,
        ready: if flag(r)? {
            Some(r.bytes()?.into())
        } else {
            None
        },
    })
}

/// A [`FromWorker::PassDone`], after its tag.
fn read_pass_done(r: &mut Reader) -> Result<FromWorker, GridDecodeError> {
    let id = r.u32()?;
    let age = YearsBp(r.f64()?);
    let error = read_opt_str(r)?;
    let ms = r.f64()?;
    let era = if flag(r)? {
        Some(Arc::new(EraHydrology::read(r)?))
    } else {
        None
    };
    if !age.0.is_finite()
        || std::time::Duration::try_from_secs_f64(ms / 1000.).is_err()
        || era
            .as_ref()
            .is_some_and(|pass| error.is_some() || pass.age != age)
    {
        return Err(GridDecodeError::Invalid("hydrology reply"));
    }
    Ok(FromWorker::PassDone {
        id,
        age,
        error,
        ms,
        era,
    })
}

fn write_keys(w: &mut Writer, keys: &[Option<GridKey>]) {
    w.len(keys.len());
    for &k in keys {
        write_key(w, k);
    }
}

fn read_keys(r: &mut Reader) -> Result<Vec<Option<GridKey>>, GridDecodeError> {
    let n = r.len(1)?;
    (0..n).map(|_| read_key(r)).collect()
}

fn write_opt_str(w: &mut Writer, s: Option<&str>) {
    match s {
        Some(s) => {
            w.u8(1);
            w.str(s);
        }
        None => w.u8(0),
    }
}

fn write_done_tail(w: &mut Writer, run: &RegionRun, ms: f64) {
    run.times.write(w);
    write_opt_str(w, run.boulder_warning.as_deref());
    match run.city_footprints_year {
        Some(y) => {
            w.u8(1);
            w.u32(u32::from(y));
        }
        None => w.u8(0),
    }
    w.f64(run.prep_ms);
    w.f64(ms);
}

fn read_opt_str(r: &mut Reader) -> Result<Option<String>, GridDecodeError> {
    match r.u8()? {
        0 => Ok(None),
        1 => Ok(Some(r.string()?)),
        _ => Err(GridDecodeError::Invalid("option tag")),
    }
}

fn write_grid(w: &mut Writer, g: &Grid) {
    w.u8(match g.kind {
        GridKind::Cube => 0,
        GridKind::LatLon => 1,
    });
    w.u8(match g.dtype {
        DType::F16 => 0,
        DType::U16 => 1,
        DType::F32 => 2,
        DType::U8 => 3,
    });
    w.u8(g.channels);
    w.u32(g.width);
    w.u32(g.height);
    w.bytes(&g.data);
}

fn read_grid(r: &mut Reader) -> Result<Grid, GridDecodeError> {
    let kind = match r.u8()? {
        0 => GridKind::Cube,
        1 => GridKind::LatLon,
        _ => return Err(GridDecodeError::Invalid("grid kind")),
    };
    let dtype = match r.u8()? {
        0 => DType::F16,
        1 => DType::U16,
        2 => DType::F32,
        3 => DType::U8,
        _ => return Err(GridDecodeError::Invalid("grid dtype")),
    };
    let (channels, width, height) = (r.u8()?, r.u32()?, r.u32()?);
    let data = r.bytes()?;
    let size = match dtype {
        DType::U8 => 1,
        DType::F16 | DType::U16 => 2,
        DType::F32 => 4,
    };
    let faces = if kind == GridKind::Cube { 6 } else { 1 };
    let expected = (faces * u64::from(height) * u64::from(width))
        .checked_mul(u64::from(channels) * size)
        .ok_or(GridDecodeError::Invalid("grid size"))?;
    if data.len() as u64 != expected {
        return Err(GridDecodeError::Invalid("grid size"));
    }
    Ok(Grid {
        kind,
        dtype,
        channels,
        width,
        height,
        data,
    })
}

fn write_pairs(w: &mut Writer, v: &[(f32, f32)]) {
    w.len(v.len());
    for &(a, b) in v {
        w.f32(a);
        w.f32(b);
    }
}

fn read_pairs(r: &mut Reader) -> Result<Vec<(f32, f32)>, GridDecodeError> {
    let n = r.len(8)?;
    (0..n).map(|_| Ok((r.f32()?, r.f32()?))).collect()
}

fn write_table(w: &mut Writer, t: &ClimateTable) {
    write_pairs(w, &t.pet_mm);
    write_pairs(w, &t.lake_evaporation_mm);
    w.f32(t.floodplain_width_channels);
    w.f32(t.turc_pike_n);
    w.f32(t.tropical_turc_pike_n);
    w.f32(t.ice_melt_runoff_mm);
    for c in &t.biome_climate {
        w.f32(c.precip_mm);
        w.f32(c.temp_c);
    }
}

fn read_table(r: &mut Reader) -> Result<ClimateTable, GridDecodeError> {
    let pet_mm = read_pairs(r)?;
    let lake_evaporation_mm = read_pairs(r)?;
    let floodplain_width_channels = r.f32()?;
    let turc_pike_n = r.f32()?;
    let tropical_turc_pike_n = r.f32()?;
    let ice_melt_runoff_mm = r.f32()?;
    let mut biome_climate = [Climate {
        precip_mm: 0.0,
        temp_c: 0.0,
    }; 12];
    for c in &mut biome_climate {
        c.precip_mm = r.f32()?;
        c.temp_c = r.f32()?;
    }
    Ok(ClimateTable {
        pet_mm,
        lake_evaporation_mm,
        floodplain_width_channels,
        turc_pike_n,
        tropical_turc_pike_n,
        ice_melt_runoff_mm,
        biome_climate,
    })
}

fn write_frame(w: &mut Writer, f: &FrameMeta) {
    w.f64(f.age_myr);
    match f.source {
        FrameSource::Ice6g => w.u8(0),
        FrameSource::PaleoDem {
            source_rotation_age_myr,
        } => {
            w.u8(1);
            w.f64(source_rotation_age_myr);
        }
    }
    w.u32(f.image_slot);
}

fn read_frame(r: &mut Reader) -> Result<FrameMeta, GridDecodeError> {
    let age_myr = r.f64()?;
    let source = match r.u8()? {
        0 => FrameSource::Ice6g,
        1 => FrameSource::PaleoDem {
            source_rotation_age_myr: r.f64()?,
        },
        _ => return Err(GridDecodeError::Invalid("frame source")),
    };
    Ok(FrameMeta {
        age_myr,
        source,
        image_slot: r.u32()?,
    })
}

const SETUP: u8 = 0;
const GRIDS: u8 = 1;
const PASS: u8 = 2;
const GENERATE: u8 = 4;
const CANCEL: u8 = 5;
const TABLE: u8 = 6;
const SETTLEMENTS: u8 = 7;
const TILE: u8 = 8;
const WANT: u8 = 9;
const FORGET: u8 = 10;

const READY: u8 = 0;
const SETUP_FAILED: u8 = 1;
const PASS_DONE: u8 = 2;
const DONE: u8 = 3;
const FAILED: u8 = 4;
const MEMORY: u8 = 5;
const TILE_PLACED: u8 = 6;
const TILE_FAILED: u8 = 7;
const PROGRESS: u8 = 8;
const SHELF: u8 = 9;
const KEPT: u8 = 10;

/// A [`ToWorker::Table`] message from borrowed parts.
pub fn table_bytes(path: &str, bytes: &[u8]) -> Vec<u8> {
    let mut w = Writer(Vec::with_capacity(bytes.len() + path.len() + 32));
    header(&mut w, TABLE);
    w.str(path);
    w.bytes(bytes);
    w.0
}

/// A [`ToWorker::Setup`] message from borrowed parts, so the game's tables are copied once.
pub fn setup_bytes<'a>(
    frames: &[FrameMeta],
    sea_level: &[(f64, f64)],
    footprints: &[u8],
    rotations: &[u8],
    tables: impl Iterator<Item = (&'a str, &'a [u8])> + Clone,
) -> Vec<u8> {
    let size: usize = tables.clone().map(|(p, b)| p.len() + b.len() + 8).sum();
    let mut w = Writer(Vec::with_capacity(
        size + footprints.len() + rotations.len() + 64 * frames.len() + 1024,
    ));
    header(&mut w, SETUP);
    w.len(frames.len());
    for f in frames {
        write_frame(&mut w, f);
    }
    w.len(sea_level.len());
    for &(a, b) in sea_level {
        w.f64(a);
        w.f64(b);
    }
    w.bytes(footprints);
    w.bytes(rotations);
    w.len(tables.clone().count());
    for (path, bytes) in tables {
        w.str(path);
        w.bytes(bytes);
    }
    w.0
}

impl ToWorker {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = Writer(Vec::new());
        match self {
            ToWorker::Setup(s) => {
                return setup_bytes(
                    &s.frames,
                    &s.sea_level,
                    &s.footprints,
                    &s.rotations,
                    s.tables.iter().map(|(p, b)| (p.as_str(), b.as_slice())),
                );
            }
            ToWorker::Grids { put, drop } => {
                let size: usize = put.iter().map(|(_, g)| g.data.len() + 20).sum();
                w.0.reserve(size + 4 * drop.len() + 32);
                header(&mut w, GRIDS);
                w.len(put.len());
                for (k, g) in put {
                    w.u32(*k);
                    write_grid(&mut w, g);
                }
                w.len(drop.len());
                for &k in drop {
                    w.u32(k);
                }
            }
            ToWorker::Pass(p) => {
                header(&mut w, PASS);
                w.u32(p.id);
                w.f64(p.age.0);
                w.u32(p.sizes.recent_n);
                w.u32(p.sizes.deep_n);
                write_key(&mut w, p.overview);
                write_keys(&mut w, &p.frames);
                match &p.climate {
                    Some((keys, weight)) => {
                        w.u8(1);
                        w.u32(keys[0]);
                        w.u32(keys[1]);
                        w.f64(*weight);
                    }
                    None => w.u8(0),
                }
                write_key(&mut w, p.climate_today);
                write_table(&mut w, &p.table);
                w.u8(u8::from(p.send_back));
                w.u8(u8::from(p.ready.is_some()));
                if let Some(file) = &p.ready {
                    w.bytes(file);
                }
            }
            ToWorker::Generate(g) => {
                header(&mut w, GENERATE);
                w.u32(g.id);
                write_spec(&mut w, &g.spec);
                w.u32(g.prep_step);
                w.len(g.tiles.len());
                for &((row, col), k) in &g.tiles {
                    w.u8(row);
                    w.u8(col);
                    w.u32(k);
                }
                write_key(&mut w, g.overview);
                write_keys(&mut w, &g.frames);
                w.u8(u8::from(g.fallback));
                write_key(&mut w, g.pass_id);
                match &g.climate {
                    Some(c) => {
                        w.u8(1);
                        w.u32(c.today);
                        w.u32(c.bracket[0]);
                        w.u32(c.bracket[1]);
                        w.f64(c.older_weight);
                    }
                    None => w.u8(0),
                }
                match &g.landuse {
                    Some(l) => {
                        w.u8(1);
                        write_landuse(&mut w, l);
                    }
                    None => w.u8(0),
                }
                w.u8(u8::from(g.keep));
                w.u8(u8::from(g.send));
            }
            ToWorker::Cancel { id } => write_id(&mut w, CANCEL, *id),
            ToWorker::Want { id } => write_id(&mut w, WANT, *id),
            ToWorker::Forget { id } => write_id(&mut w, FORGET, *id),
            ToWorker::Settlements {
                id,
                region,
                landuse,
                parts,
            } => {
                header(&mut w, SETTLEMENTS);
                w.u32(*id);
                w.u32(*region);
                write_landuse(&mut w, landuse);
                w.bytes(parts);
            }
            ToWorker::Tile {
                id,
                settlements,
                request,
            } => {
                w.0.reserve(request.len() + 32);
                header(&mut w, TILE);
                w.u32(*id);
                w.u32(*settlements);
                w.bytes(request);
            }
            ToWorker::Table { path, bytes } => return table_bytes(path, bytes),
        }
        w.0
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<ToWorker, GridDecodeError> {
        let (mut r, tag) = open(bytes)?;
        let r = &mut r;
        let message = match tag {
            SETUP => ToWorker::Setup(read_setup(r)?),
            GRIDS => read_grids(r)?,
            PASS => ToWorker::Pass(read_pass(r)?),
            GENERATE => ToWorker::Generate(read_generate(r)?),
            CANCEL => ToWorker::Cancel { id: r.u32()? },
            WANT => ToWorker::Want { id: r.u32()? },
            FORGET => ToWorker::Forget { id: r.u32()? },
            SETTLEMENTS => ToWorker::Settlements {
                id: r.u32()?,
                region: r.u32()?,
                landuse: read_landuse_keys(r)?,
                parts: r.bytes()?,
            },
            TILE => ToWorker::Tile {
                id: r.u32()?,
                settlements: r.u32()?,
                request: r.bytes()?,
            },
            TABLE => ToWorker::Table {
                path: r.string()?,
                bytes: r.bytes()?,
            },
            _ => return Err(GridDecodeError::Invalid("message tag")),
        };
        finish(r, message)
    }
}

/// Routing information that fits in a reply header, before any grid or era bytes.
pub enum ReplyOwner {
    Link,
    Region(u32),
    Pass(u32),
    Tile(u32),
}

impl FromWorker {
    pub fn owner(bytes: &[u8]) -> Result<ReplyOwner, GridDecodeError> {
        let (mut reader, tag) = open(bytes)?;
        match tag {
            DONE | FAILED => Ok(ReplyOwner::Region(reader.u32()?)),
            PASS_DONE => Ok(ReplyOwner::Pass(reader.u32()?)),
            TILE_PLACED | TILE_FAILED => Ok(ReplyOwner::Tile(reader.u32()?)),
            // Its request may be over: the game then has no use for it.
            READY | SETUP_FAILED | MEMORY | PROGRESS | SHELF | KEPT => Ok(ReplyOwner::Link),
            _ => Err(GridDecodeError::Header),
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = Writer(Vec::new());
        match self {
            FromWorker::Ready => header(&mut w, READY),
            FromWorker::SetupFailed(e) => {
                header(&mut w, SETUP_FAILED);
                w.str(e);
            }
            FromWorker::PassDone {
                id,
                age,
                error,
                ms,
                era,
            } => {
                if let Some(era) = era {
                    w.0.reserve(era.bytes() + 4096);
                }
                header(&mut w, PASS_DONE);
                w.u32(*id);
                w.f64(age.0);
                write_opt_str(&mut w, error.as_deref());
                w.f64(*ms);
                // Written in place, like a region: tens of MB.
                match era {
                    Some(era) => {
                        w.u8(1);
                        era.write(&mut w);
                    }
                    None => w.u8(0),
                }
            }
            FromWorker::Done { id, run, ms } => {
                // Written in place: a region is tens of MB, and a copy of it would raise the
                // worker's memory, which never shrinks.
                w.0.reserve(run.grid.bytes() + 8192);
                header(&mut w, DONE);
                w.u32(*id);
                run.grid.write_sized(&mut w);
                write_done_tail(&mut w, run, *ms);
            }
            FromWorker::Failed { id, error } => {
                header(&mut w, FAILED);
                w.u32(*id);
                w.str(error);
            }
            FromWorker::Shelf { slots } => write_id(&mut w, SHELF, *slots),
            FromWorker::Kept { id, ms } => {
                write_id(&mut w, KEPT, *id);
                w.f64(*ms);
            }
            FromWorker::Progress { id, doing } => {
                header(&mut w, PROGRESS);
                w.u32(*id);
                w.u32(doing.code());
            }
            FromWorker::Tile { id, ms, tile } => {
                w.0.reserve(tile.len() + 64);
                header(&mut w, TILE_PLACED);
                w.u32(*id);
                w.f64(*ms);
                w.bytes(tile);
            }
            FromWorker::TileFailed { id, error } => {
                header(&mut w, TILE_FAILED);
                w.u32(*id);
                w.str(error);
            }
            FromWorker::Memory {
                bytes,
                live,
                peak,
                after,
            } => {
                header(&mut w, MEMORY);
                w.u64(*bytes);
                w.u64(*live);
                w.u64(*peak);
                w.str(after);
            }
        }
        w.0
    }

    /// Writes [`FromWorker::Done`] through a bounded-memory chunked writer, patching the 4-byte
    /// grid length prefix after flushing. Returns the total message byte length.
    pub fn write_done_stream(
        id: u32,
        run: &RegionRun,
        ms: f64,
        write_at: &mut dyn FnMut(usize, &[u8]) -> bool,
    ) -> Option<usize> {
        use timefly_core::region::grid_codec::ChunkedWriter;
        let mut out = ChunkedWriter::new(write_at);
        out.write_with(|w| {
            header(w, DONE);
            w.u32(id);
            w.u32(0);
        });
        let grid_start = out.pos();
        let grid_len_at = grid_start - 4;
        run.grid.write_stream(&mut out);
        let grid_len = u32::try_from(out.pos() - grid_start).expect("a region fits in u32");
        out.write_with(|w| write_done_tail(w, run, ms));
        let total = out.finish()?;
        write_at(grid_len_at, &grid_len.to_le_bytes()).then_some(total)
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<FromWorker, GridDecodeError> {
        let (mut r, tag) = open(bytes)?;
        let r = &mut r;
        let message = match tag {
            READY => FromWorker::Ready,
            SETUP_FAILED => FromWorker::SetupFailed(r.string()?),
            PASS_DONE => read_pass_done(r)?,
            DONE => read_done(r)?,
            FAILED => FromWorker::Failed {
                id: r.u32()?,
                error: r.string()?,
            },
            SHELF => FromWorker::Shelf { slots: r.u32()? },
            KEPT => FromWorker::Kept {
                id: r.u32()?,
                ms: r.f64()?,
            },
            PROGRESS => read_progress(r)?,
            TILE_PLACED => FromWorker::Tile {
                id: r.u32()?,
                ms: r.f64()?,
                tile: r.bytes()?,
            },
            TILE_FAILED => FromWorker::TileFailed {
                id: r.u32()?,
                error: r.string()?,
            },
            MEMORY => read_memory(r)?,
            _ => return Err(GridDecodeError::Invalid("message tag")),
        };
        finish(r, message)
    }
}

fn read_progress(r: &mut Reader) -> Result<FromWorker, GridDecodeError> {
    Ok(FromWorker::Progress {
        id: r.u32()?,
        doing: Doing::from_code(r.u32()?).ok_or(GridDecodeError::Invalid("progress"))?,
    })
}

fn read_memory(r: &mut Reader) -> Result<FromWorker, GridDecodeError> {
    Ok(FromWorker::Memory {
        bytes: r.u64()?,
        live: r.u64()?,
        peak: r.u64()?,
        after: r.string()?,
    })
}

fn read_setup(r: &mut Reader) -> Result<Setup, GridDecodeError> {
    let n = r.len(13)?;
    let frames = (0..n).map(|_| read_frame(r)).collect::<Result<_, _>>()?;
    let n = r.len(16)?;
    let sea_level = (0..n)
        .map(|_| Ok((r.f64()?, r.f64()?)))
        .collect::<Result<_, GridDecodeError>>()?;
    let footprints = r.bytes()?;
    let rotations = r.bytes()?;
    let n = r.len(8)?;
    let tables = (0..n)
        .map(|_| Ok((r.string()?, r.bytes()?)))
        .collect::<Result<_, GridDecodeError>>()?;
    Ok(Setup {
        frames,
        sea_level,
        footprints,
        rotations,
        tables,
    })
}

fn read_grids(r: &mut Reader) -> Result<ToWorker, GridDecodeError> {
    let n = r.len(17)?;
    let put = (0..n)
        .map(|_| Ok((r.u32()?, Arc::new(read_grid(r)?))))
        .collect::<Result<_, GridDecodeError>>()?;
    let n = r.len(4)?;
    let drop = (0..n).map(|_| r.u32()).collect::<Result<_, _>>()?;
    Ok(ToWorker::Grids { put, drop })
}

fn read_generate(r: &mut Reader) -> Result<GenerateRequest, GridDecodeError> {
    let id = r.u32()?;
    let spec = read_spec(r)?;
    let prep_step = r.u32()?;
    let n = r.len(6)?;
    let tiles = (0..n)
        .map(|_| Ok(((r.u8()?, r.u8()?), r.u32()?)))
        .collect::<Result<_, GridDecodeError>>()?;
    Ok(GenerateRequest {
        id,
        spec,
        prep_step,
        tiles,
        overview: read_key(r)?,
        frames: read_keys(r)?,
        fallback: flag(r)?,
        pass_id: read_key(r)?,
        climate: read_climate(r)?,
        landuse: read_landuse(r)?,
        keep: flag(r)?,
        send: flag(r)?,
    })
}

fn read_climate(r: &mut Reader) -> Result<Option<ClimateKeys>, GridDecodeError> {
    if !flag(r)? {
        return Ok(None);
    }
    Ok(Some(ClimateKeys {
        today: r.u32()?,
        bracket: [r.u32()?, r.u32()?],
        older_weight: r.f64()?,
    }))
}

fn read_landuse(r: &mut Reader) -> Result<Option<LandUseKeys>, GridDecodeError> {
    flag(r)?.then(|| read_landuse_keys(r)).transpose()
}

fn write_landuse(w: &mut Writer, l: &LandUseKeys) {
    w.len(l.ages.len());
    for a in &l.ages {
        w.f64(a.0);
    }
    write_keys(w, &l.grids);
    w.f32(l.density_scale);
}

fn read_landuse_keys(r: &mut Reader) -> Result<LandUseKeys, GridDecodeError> {
    let n = r.len(8)?;
    let ages = (0..n)
        .map(|_| Ok(YearsBp(r.f64()?)))
        .collect::<Result<_, GridDecodeError>>()?;
    Ok(LandUseKeys {
        ages,
        grids: read_keys(r)?,
        density_scale: r.f32()?,
    })
}

fn read_done(r: &mut Reader) -> Result<FromWorker, GridDecodeError> {
    let id = r.u32()?;
    let n = r.len(1)?;
    let grid = RegionGrid::from_bytes(r.take(n)?)?;
    let times = PrepTimes::read(r)?;
    let boulder_warning = read_opt_str(r)?;
    let city_footprints_year = match r.u8()? {
        0 => None,
        1 => Some(u16::try_from(r.u32()?).map_err(|_| GridDecodeError::Invalid("city year"))?),
        _ => return Err(GridDecodeError::Invalid("option tag")),
    };
    let prep_ms = r.f64()?;
    let ms = r.f64()?;
    Ok(FromWorker::Done {
        id,
        run: Box::new(RegionRun {
            grid,
            times,
            boulder_warning,
            city_footprints_year,
            prep_ms,
        }),
        ms,
    })
}

/// The worker's side of the keys: the grids it holds, its timeline and plates.
#[derive(Default)]
pub struct Inputs {
    pub grids: HashMap<GridKey, Arc<Grid>>,
    pub globe: Option<(Arc<Timeline>, Arc<CrustModel>)>,
}

impl Inputs {
    fn grid(&self, k: GridKey) -> Result<Arc<Grid>, InputError> {
        self.grids
            .get(&k)
            .cloned()
            .ok_or(InputError::MissingGrid(k))
    }

    fn grids(&self, keys: &[Option<GridKey>]) -> Result<Vec<Option<Arc<Grid>>>, InputError> {
        keys.iter()
            .map(|k| k.map(|k| self.grid(k)).transpose())
            .collect()
    }

    fn globe(&self) -> Result<(Arc<Timeline>, Arc<CrustModel>), InputError> {
        self.globe.clone().ok_or(InputError::NotSetUp)
    }

    fn tiles(
        &self,
        tiles: &[((u8, u8), GridKey)],
        overview: Option<GridKey>,
    ) -> Result<TileSet, InputError> {
        let mut set = TileSet::new();
        for &((row, col), k) in tiles {
            set.insert(row, col, self.grid(k)?)
                .map_err(|_| InputError::BadGrid("a tile"))?;
        }
        if let Some(k) = overview {
            set.set_overview(self.grid(k)?)
                .map_err(|_| InputError::BadGrid("the overview"))?;
        }
        Ok(set)
    }

    /// A pass's inputs.
    pub fn pass(&self, p: &PassRequest) -> Result<HydroInputs, InputError> {
        let (timeline, crust) = self.globe()?;
        let climate = match &p.climate {
            Some((keys, weight)) => Some(([self.grid(keys[0])?, self.grid(keys[1])?], *weight)),
            None => None,
        };
        Ok(HydroInputs {
            age: p.age,
            sizes: p.sizes,
            timeline,
            crust,
            tiles: self.tiles(&[], p.overview)?,
            frames: self.grids(&p.frames)?,
            climate,
            climate_today: p.climate_today.map(|k| self.grid(k)).transpose()?,
            table: p.table.clone(),
            ready: p.ready.clone(),
        })
    }

    /// Land-use steps from their keys.
    pub fn landuse(&self, l: &LandUseKeys) -> Result<LandUseSteps, InputError> {
        let mut steps = LandUseSteps::new(&l.ages, l.density_scale);
        for (age, k) in l.ages.iter().zip(&l.grids) {
            if let Some(k) = k
                && !steps.insert(*age, self.grid(*k)?)
            {
                return Err(InputError::BadGrid("a land-use step"));
            }
        }
        Ok(steps)
    }

    /// A region's inputs, its pass taken from `eras`.
    pub fn region(
        &self,
        g: &GenerateRequest,
        era: impl FnOnce(u32) -> Option<Arc<timefly_core::hydrology::EraHydrology>>,
    ) -> Result<GenInputs, InputError> {
        let (timeline, crust) = self.globe()?;
        let hydro = match g.pass_id {
            Some(id) => Some(era(id).ok_or(InputError::MissingPass(id))?),
            None => None,
        };
        let climate = match &g.climate {
            Some(c) => Some(RegionClimate {
                today: self.grid(c.today)?,
                bracket: [self.grid(c.bracket[0])?, self.grid(c.bracket[1])?],
                older_weight: c.older_weight,
            }),
            None => None,
        };
        let landuse = g
            .landuse
            .as_ref()
            .map(|l| self.landuse(l).map(Arc::new))
            .transpose()?;
        Ok(GenInputs {
            spec: g.spec,
            timeline,
            crust,
            tiles: self.tiles(&g.tiles, g.overview)?,
            frames: self.grids(&g.frames)?,
            fallback: g.fallback,
            hydro,
            climate,
            landuse,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::geo::RenderDir;

    fn grid(kind: GridKind, dtype: DType, w: u32, h: u32, channels: u8) -> Grid {
        let faces = if kind == GridKind::Cube { 6 } else { 1 };
        let size = match dtype {
            DType::U8 => 1,
            DType::F16 | DType::U16 => 2,
            DType::F32 => 4,
        };
        let n = faces * w * h * u32::from(channels) * size;
        Grid {
            kind,
            dtype,
            channels,
            width: w,
            height: h,
            data: (0..n).map(|i| (i * 7 % 251) as u8).collect(),
        }
    }

    fn table() -> ClimateTable {
        ClimateTable {
            pet_mm: vec![(0.0, 100.0), (30.0, 1500.0)],
            lake_evaporation_mm: vec![(-10.0, 50.0)],
            floodplain_width_channels: 6.0,
            turc_pike_n: 2.0,
            tropical_turc_pike_n: 2.5,
            ice_melt_runoff_mm: 300.0,
            biome_climate: [Climate {
                precip_mm: 700.0,
                temp_c: 12.5,
            }; 12],
        }
    }

    fn requests() -> Vec<ToWorker> {
        let spec = RegionSpec {
            center: RenderDir(bevy_math::DVec3::new(0.0, 0.6, 0.8)),
            snapshot: YearsBp(21_000.0),
            seed: 7,
            inner_res: 33,
            apron_res: 17,
            sea_level_anomaly_m: -120.0,
        };
        vec![
            ToWorker::Setup(Setup {
                frames: vec![
                    FrameMeta {
                        age_myr: 0.0,
                        source: FrameSource::Ice6g,
                        image_slot: 0,
                    },
                    FrameMeta {
                        age_myr: 66.0,
                        source: FrameSource::PaleoDem {
                            source_rotation_age_myr: 65.0,
                        },
                        image_slot: 1,
                    },
                ],
                sea_level: vec![(0.0, 0.0), (66.0, 120.0)],
                footprints: vec![1, 2, 3],
                rotations: vec![4, 5],
                tables: vec![("a/b.json".into(), b"{}".to_vec())],
            }),
            ToWorker::Grids {
                put: vec![
                    (3, Arc::new(grid(GridKind::Cube, DType::F16, 4, 4, 2))),
                    (9, Arc::new(grid(GridKind::LatLon, DType::U8, 5, 3, 4))),
                ],
                drop: vec![1, 2],
            },
            ToWorker::Pass(PassRequest {
                id: 11,
                age: YearsBp(21_000.0),
                sizes: LatticeSizes {
                    recent_n: 900,
                    deep_n: 600,
                },
                overview: Some(4),
                frames: vec![None, Some(3)],
                climate: Some(([5, 6], 0.25)),
                climate_today: Some(7),
                table: table(),
                send_back: true,
                ready: Some([1, 2, 3].into()),
            }),
            ToWorker::Generate(GenerateRequest {
                id: 12,
                spec,
                prep_step: 4096,
                tiles: vec![((3, 7), 10), ((3, 8), 11)],
                overview: None,
                frames: vec![Some(3), None],
                fallback: true,
                pass_id: Some(11),
                climate: Some(ClimateKeys {
                    today: 7,
                    bracket: [5, 6],
                    older_weight: 0.5,
                }),
                landuse: Some(LandUseKeys {
                    ages: vec![YearsBp(0.0), YearsBp(1000.0)],
                    grids: vec![Some(9), None],
                    density_scale: 1.5,
                }),
                keep: true,
                send: false,
            }),
            ToWorker::Want { id: 12 },
            ToWorker::Forget { id: 12 },
            ToWorker::Cancel { id: 12 },
            ToWorker::Settlements {
                id: 13,
                region: 3,
                landuse: LandUseKeys {
                    ages: vec![YearsBp(0.0)],
                    grids: vec![Some(9)],
                    density_scale: 1.0,
                },
                parts: vec![1, 2, 3],
            },
            ToWorker::Tile {
                id: 14,
                settlements: 13,
                request: vec![4, 5],
            },
            ToWorker::Table {
                path: "a/b.json".into(),
                bytes: b"{}".to_vec(),
            },
        ]
    }

    #[test]
    fn requests_read_back_as_written() {
        for m in requests() {
            let bytes = m.to_bytes();
            assert_eq!(ToWorker::from_bytes(&bytes).unwrap(), m);
        }
    }

    #[test]
    fn bad_requests_are_refused() {
        let bytes = requests()[4].to_bytes();
        assert_eq!(
            ToWorker::from_bytes(&bytes[..bytes.len() - 1]),
            Err(GridDecodeError::Truncated)
        );
        let mut long = bytes.clone();
        long.push(0);
        assert_eq!(
            ToWorker::from_bytes(&long),
            Err(GridDecodeError::Trailing(1))
        );
        assert_eq!(ToWorker::from_bytes(b"TFRG"), Err(GridDecodeError::Header));
        let mut bad = requests()[1].to_bytes();
        // The first grid's byte count, one short of its shape.
        let at = 4 + 4 + 1 + 4 + 4 + 1 + 1 + 1 + 4 + 4;
        let n = u32::from_le_bytes(bad[at..at + 4].try_into().unwrap()) - 1;
        bad[at..at + 4].copy_from_slice(&n.to_le_bytes());
        bad.remove(at + 4);
        assert!(ToWorker::from_bytes(&bad).is_err());
    }

    #[test]
    fn replies_read_back_as_written() {
        let mut times = PrepTimes::default();
        times.ecology_ms = 3.5;
        times.grid_bytes = 1234;
        times.slice_overruns = 2;
        times.add_ms(crate::generate::PrepStage::ALL[0], 9.0);
        let run = RegionRun {
            grid: timefly_core::region::grid_codec::fixtures::grid(),
            times,
            boulder_warning: Some("cap".into()),
            city_footprints_year: Some(1991),
            prep_ms: 40.0,
        };
        let done = FromWorker::Done {
            id: 4,
            run: Box::new(run),
            ms: 51.0,
        };
        match FromWorker::from_bytes(&done.to_bytes()).unwrap() {
            FromWorker::Done { id, run: back, ms } => {
                let FromWorker::Done { run, .. } = &done else {
                    unreachable!()
                };
                assert_eq!((id, ms), (4, 51.0));
                assert_eq!(back.grid.to_bytes(), run.grid.to_bytes());
                assert_eq!(back.times, run.times);
                assert_eq!(back.boulder_warning, run.boulder_warning);
                assert_eq!(back.city_footprints_year, run.city_footprints_year);
                assert_eq!(back.prep_ms, run.prep_ms);
            }
            other => panic!("{other:?}"),
        }
        for m in [
            FromWorker::Ready,
            FromWorker::SetupFailed("no plates".into()),
            FromWorker::PassDone {
                id: 11,
                age: YearsBp(0.0),
                error: None,
                ms: 3.0,
                era: None,
            },
            FromWorker::Failed {
                id: 2,
                error: "grid 3 was never sent".into(),
            },
            FromWorker::Shelf { slots: 13 },
            FromWorker::Kept { id: 3, ms: 7.5 },
            FromWorker::Progress {
                id: 3,
                doing: Doing::counted(timefly_core::work::Step::Ground, 41, 100),
            },
            FromWorker::Tile {
                id: 5,
                ms: 12.5,
                tile: vec![1, 2, 3],
            },
            FromWorker::TileFailed {
                id: 6,
                error: "region 1 is not here".into(),
            },
            FromWorker::Memory {
                bytes: 512 << 20,
                live: 300 << 20,
                peak: 400 << 20,
                after: "region".into(),
            },
        ] {
            let back = FromWorker::from_bytes(&m.to_bytes()).unwrap();
            assert_eq!(format!("{back:?}"), format!("{m:?}"));
        }
    }

    #[test]
    fn write_done_stream_matches_to_bytes_and_bounds_chunks() {
        let mut times = PrepTimes::default();
        times.ecology_ms = 3.5;
        times.grid_bytes = 1234;
        let run = RegionRun {
            grid: timefly_core::region::grid_codec::fixtures::grid(),
            times,
            boulder_warning: Some("cap".into()),
            city_footprints_year: Some(1991),
            prep_ms: 40.0,
        };
        let done = FromWorker::Done {
            id: 4,
            run: Box::new(run),
            ms: 51.0,
        };
        let expected = done.to_bytes();
        let FromWorker::Done { run, .. } = &done else {
            unreachable!()
        };
        let mut got = Vec::new();
        let mut max_chunk = 0usize;
        let written = FromWorker::write_done_stream(4, run, 51.0, &mut |offset, bytes| {
            max_chunk = max_chunk.max(bytes.len());
            let end = offset + bytes.len();
            if end > got.len() {
                got.resize(end, 0);
            }
            got[offset..end].copy_from_slice(bytes);
            true
        })
        .unwrap();
        assert_eq!(written, expected.len());
        assert_eq!(got, expected);
        assert!(max_chunk <= 1024 * 1024, "max_chunk={max_chunk}");
    }
}

//! An era's continental pass from owned inputs ([`HydroInputs`]), so the same pass can run in
//! the game's own runners (a native task, the web's time-boxed slices) and in the web's region
//! worker ([`run_pass`]), which has no game around it.

use std::sync::Arc;

use timefly_core::deep_time::YearsBp;
use timefly_core::formats::Grid;
use timefly_core::geodynamics::CrustModel;
use timefly_core::hydrology::climate::{
    BeyerClimate, ClimateSource, ClimateTable, RegionClimate, ZonalClimate,
};
use timefly_core::hydrology::globe_paint::GlobeBiomes;
use timefly_core::hydrology::params::CLIMATE_MAX_KA;
use timefly_core::hydrology::{
    CubeLattice, EraHydrology, HydroPrep, LatticeSizes, NodeSource, SnapshotSource, SourceMode,
    hydro_lattice_for,
};
use timefly_core::region::coarse::{
    CoarseField, FieldError, SnapshotField, frames_needed, snapshot_field,
    snapshot_sea_level_anomaly_m,
};
use timefly_core::region::tiles::TileSet;
use timefly_core::surface::Timeline;
use timefly_core::vegetation::iceland;
use timefly_core::work::{Checkpoint, Step};

use crate::ready::ReadyError;

/// Units per [`HydroPrep::step`] in [`run_pass`]: about 40 ms at most natively at n = 900
/// (the pass's final build being the longest step), so a checkpoint comes round often enough to
/// cancel.
pub const PASS_STEP_UNITS: u32 = 1 << 18;

/// Everything a pass needs, owned.
#[derive(Clone)]
pub struct HydroInputs {
    pub age: YearsBp,
    pub sizes: LatticeSizes,
    pub timeline: Arc<Timeline>,
    pub crust: Arc<CrustModel>,
    /// The session's overview (no tiles), when it loaded.
    pub tiles: TileSet,
    /// Timeline frame `i`'s CPU grid at index `i`, for every frame [`frames_needed`] lists.
    pub frames: Vec<Option<Arc<Grid>>>,
    /// The Beyer et al. 2020 grids around the age (`[younger, older]`) and the older one's
    /// weight; `None` for the zonal rule.
    pub climate: Option<([Arc<Grid>; 2], f64)>,
    /// Beyer's 0 ka grid, for a past pass on today's terrain to anchor its closed basins to
    /// today's lake map; used only with `climate`.
    pub climate_today: Option<Arc<Grid>>,
    pub table: ClimateTable,
    /// The pass's result as the site ships it ([`crate::ready`]), when that has loaded: a run
    /// opens it instead of working the pass out.
    pub ready: Option<Arc<[u8]>>,
}

impl std::fmt::Debug for HydroInputs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HydroInputs")
            .field("age", &self.age)
            .field("climate", &self.climate.is_some())
            .finish_non_exhaustive()
    }
}

/// Why a hydrology run ended without a result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PassError {
    /// Its cancel flag was set: it stopped at the next sample block or step, having sampled
    /// `nodes_sampled` nodes and done `units` units of the pass after sampling.
    Cancelled {
        nodes_sampled: u64,
        units: u64,
    },
    MissingFrame(usize),
    Field(FieldError),
}

impl std::fmt::Display for PassError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PassError::Cancelled { .. } => f.write_str("cancelled"),
            PassError::MissingFrame(i) => write!(f, "timeline frame {i} is not loaded"),
            PassError::Field(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for PassError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            PassError::Field(e) => Some(e),
            PassError::Cancelled { .. } | PassError::MissingFrame(_) => None,
        }
    }
}

impl HydroInputs {
    /// The era's coarse field.
    pub fn field(&self) -> Result<SnapshotField<'_>, PassError> {
        let age_myr = self.age.myr();
        for i in frames_needed(&self.timeline, age_myr) {
            if self.frames.get(i).is_none_or(Option::is_none) {
                return Err(PassError::MissingFrame(i));
            }
        }
        snapshot_field(
            &self.timeline,
            &self.crust,
            &self.tiles,
            false,
            age_myr,
            |i| self.frames[i].as_deref().expect("checked above"),
        )
        .map_err(PassError::Field)
    }

    /// The pass's lattice and how its nodes are sampled.
    pub fn lattice(&self) -> (CubeLattice, SourceMode) {
        hydro_lattice_for(&self.timeline, self.age.myr(), self.sizes)
    }

    /// The zonal climate rule at the era's sea level.
    pub fn zonal(&self) -> ZonalClimate<'_> {
        ZonalClimate {
            table: &self.table,
            sea_level_anomaly_m: snapshot_sea_level_anomaly_m(&self.timeline, self.age.myr()),
        }
    }

    /// Beyer's climate, when its grids are in.
    pub fn beyer(&self) -> Option<BeyerClimate<'_>> {
        self.climate.as_ref().map(|(g, w)| {
            let beyer = BeyerClimate::new([&g[0], &g[1]], *w, self.zonal());
            match &self.climate_today {
                Some(today) => beyer.with_today(today),
                None => beyer,
            }
        })
    }

    /// The climate a region job of this era takes: today's and the era's bracket, only past
    /// the present and up to [`CLIMATE_MAX_KA`].
    fn region_climate(&self) -> Option<RegionClimate> {
        let ka = self.age.0 / 1000.0;
        match (&self.climate, &self.climate_today) {
            (Some((bracket, weight)), Some(today)) if ka > 0.0 && ka <= CLIMATE_MAX_KA => {
                Some(RegionClimate {
                    today: today.clone(),
                    bracket: bracket.clone(),
                    older_weight: *weight,
                })
            }
            _ => None,
        }
    }

    /// The era the site shipped, where these inputs hold its file.
    pub async fn ready_era(
        &self,
        checkpoint: &mut impl Checkpoint,
    ) -> Option<Result<EraHydrology, ReadyError>> {
        let file = self.ready.as_ref()?;
        checkpoint.doing(Step::Rivers.into());
        Some(crate::ready::open(file, self, checkpoint).await)
    }

    /// The era's biomes on an `n`-per-face cube for the globe's paint near the dive
    /// ([`GlobeBiomes`]), from these inputs and their pass `hydro`: the field and climate the
    /// era's regions read (the climate only up to [`CLIMATE_MAX_KA`], as region jobs take it),
    /// with Iceland as open as its woods' history has it ([`iceland::from_afar`]).
    /// `None` when the field cannot be built.
    pub async fn globe_biomes(
        &self,
        hydro: &EraHydrology,
        n: u32,
        checkpoint: &mut impl Checkpoint,
    ) -> Option<GlobeBiomes> {
        let field = self.field().ok()?;
        let climate = self.region_climate();
        let anomaly = snapshot_sea_level_anomaly_m(&self.timeline, self.age.myr());
        let mut biomes = GlobeBiomes::build_sliced(
            n,
            &field,
            hydro,
            climate.as_ref(),
            self.age,
            anomaly,
            checkpoint,
        )
        .await;
        let height_m = |dir| field.sample_sparse(dir).elevation_m;
        biomes.retake(|dir, biome| iceland::from_afar(self.age, dir, height_m, biome));
        Some(biomes)
    }
}

async fn step_to_end<S: NodeSource, C: ClimateSource>(
    prep: &mut HydroPrep,
    source: &S,
    climate: &C,
    table: &ClimateTable,
    checkpoint: &mut impl Checkpoint,
) {
    checkpoint.doing(prep.doing());
    while !prep.step(source, climate, table, PASS_STEP_UNITS) {
        checkpoint.doing(prep.doing());
        checkpoint.checkpoint().await;
    }
}

/// The era's pass on the calling thread (the shipped one opened, if it can be), one [`PASS_STEP_UNITS`] step between checkpoints. Its
/// result equals the game's parallel and time-boxed runs' (the steps' size does not change it).
pub async fn run_pass(
    inputs: Arc<HydroInputs>,
    checkpoint: &mut impl Checkpoint,
) -> Result<EraHydrology, PassError> {
    if let Some(Ok(era)) = inputs.ready_era(checkpoint).await {
        return Ok(era);
    }
    let field = inputs.field()?;
    let (lattice, mode) = inputs.lattice();
    let source = SnapshotSource::new(
        &field,
        &inputs.tiles,
        &inputs.timeline,
        inputs.age.myr(),
        mode,
    );
    let mut prep = HydroPrep::new(lattice, inputs.age);
    let zonal = inputs.zonal();
    match inputs.beyer() {
        Some(b) => step_to_end(&mut prep, &source, &b, &inputs.table, checkpoint).await,
        None => step_to_end(&mut prep, &source, &zonal, &inputs.table, checkpoint).await,
    }
    Ok(prep.finish())
}

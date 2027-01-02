//! The web's region worker. The page's main thread gives the game's frames to drawing and
//! flight, so on the web a region generated there took 10–15 s in 3 ms slices. This worker runs
//! the same generation ([`run_region`]) and the era's pass ([`run_pass`]) on a thread of its
//! own, from the inputs the game sends ([`timefly_worldgen::remote`]).
//!
//! While it has no region or pass to make, it also places the settlement tiles of the regions it
//! made ([`timefly_settlement::remote`]), which took the page a millisecond a frame.
//!
//! A region can be kept on disk ([`Disk`]) and sent later: the neighbours of the region shown are
//! made this way before the fly heads for one. Settlement tiles go before those.
//!
//! [`Engine`] is the worker without the browser: it takes messages ([`Engine::receive`]) and
//! works through its queue in slices ([`Engine::run_for`]), so a cancel can arrive between
//! slices. The `wasm32` build wraps it for the worker script (`packaging/web/region-worker.js`).

use std::collections::VecDeque;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::task::{Context, Poll, Waker};

use timefly_core::deep_time::YearsBp;
use timefly_core::formats::{FormatError, read_tfplates, read_tfrot};
use timefly_core::geodynamics::{CrustModel, CrustModelError};
use timefly_core::hydrology::EraHydrology;
use timefly_core::packed::{InstallError, TableBatch};
use timefly_core::region::grid::RegionGrid;
use timefly_core::surface::{Timeline, TimelineError};
use timefly_core::work::{Checkpoint, Doing};
use timefly_settlement::remote::{City, TileRequest};
use timefly_settlement::tiles::TileJob;
use timefly_worldgen::pass::{PassError, run_pass};
use timefly_worldgen::remote::{
    FromWorker, GenerateRequest, Inputs, LandUseKeys, PassRequest, Setup, ToWorker,
};
use timefly_worldgen::run::{GenError, RegionRun, run_region};

mod shelf;
#[cfg(target_arch = "wasm32")]
mod web;

pub use shelf::Disk;
#[cfg(not(target_arch = "wasm32"))]
pub use shelf::MemoryDisk;
use shelf::Shelf;

/// Milliseconds on a clock that only goes forward, for the run's own timings.
#[cfg(target_arch = "wasm32")]
pub fn now_ms() -> f64 {
    // `Date.now()` steps back when the system clock is set back.
    web::performance_now()
}

/// Milliseconds on a clock that only goes forward, for the run's own timings.
#[cfg(not(target_arch = "wasm32"))]
pub fn now_ms() -> f64 {
    static ORIGIN: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    ORIGIN
        .get_or_init(std::time::Instant::now)
        .elapsed()
        .as_secs_f64()
        * 1e3
}

/// A checkpoint that always yields once, so [`Engine::run_for`] can stop between any two steps,
/// and says what the work is doing.
struct Yield(Watch);

/// What the run is doing ([`Doing::code`]), shared with it. It only moves on: work that comes
/// back to an earlier step keeps the later one.
#[derive(Clone, Default)]
struct Watch(Arc<AtomicU32>);

impl Watch {
    fn set(&self, doing: Doing) {
        self.0.fetch_max(doing.code(), Ordering::Relaxed);
    }

    fn get(&self) -> Option<Doing> {
        Doing::from_code(self.0.load(Ordering::Relaxed))
    }
}

struct YieldOnce(bool);

impl Future for YieldOnce {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            Poll::Ready(())
        } else {
            self.0 = true;
            Poll::Pending
        }
    }
}

impl Checkpoint for Yield {
    fn checkpoint(&mut self) -> impl Future<Output = ()> + Send {
        YieldOnce(false)
    }

    fn doing(&mut self, doing: Doing) {
        self.0.set(doing);
    }
}

enum Task {
    Pass(PassRequest),
    Generate(GenerateRequest),
}

enum Outcome {
    /// The era, whether the game wants it back, and the pass's result.
    Pass(u32, YearsBp, bool, Result<Arc<EraHydrology>, PassError>),
    Region(u32, Result<Box<RegionRun>, GenError>),
}

struct Running {
    /// Region and pass requests share one ID sequence.
    id: u32,
    /// What becomes of the region, if it is one.
    region: Option<Delivery>,
    future: Pin<Box<dyn Future<Output = Outcome> + Send>>,
    ms: f64,
    watch: Watch,
    /// What the game was last told of it.
    told: Option<Doing>,
}

/// What becomes of a finished region.
#[derive(Clone, Copy)]
struct Delivery {
    keep: bool,
    send: bool,
}

impl Running {
    /// Word for the game of what it does now, if that is news.
    fn news(&mut self) -> Option<Vec<u8>> {
        let doing = self.watch.get()?;
        if self.told == Some(doing) {
            return None;
        }
        self.told = Some(doing);
        Some(FromWorker::Progress { id: self.id, doing }.to_bytes())
    }
}

/// Regions whose grids it keeps for their settlements: the one shown and one made ahead.
const KEEP_REGIONS: usize = 2;

/// The settlement tiles it places between regions and passes.
#[derive(Default)]
struct Settlements {
    /// The last regions made here, oldest first.
    regions: VecDeque<(u32, Arc<RegionGrid>)>,
    city: Option<(u32, City)>,
    queue: VecDeque<(u32, TileRequest)>,
    placing: Option<Placing>,
}

struct Placing {
    id: u32,
    job: TileJob,
    ms: f64,
}

/// Why a tile could not be placed here. The game reads it as text and places it itself.
#[derive(Debug)]
enum TileError {
    NoRegion(u32),
    LandUse(timefly_worldgen::remote::InputError),
    /// The settlements it belongs to are not the ones here.
    OtherSettlements(u32),
    Remote(timefly_settlement::remote::RemoteError),
}

impl std::fmt::Display for TileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TileError::NoRegion(id) => write!(f, "region {id} is not here"),
            TileError::LandUse(e) => write!(f, "land use: {e}"),
            TileError::OtherSettlements(id) => write!(f, "settlements {id} are not here"),
            TileError::Remote(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for TileError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            TileError::LandUse(e) => Some(e),
            TileError::Remote(e) => Some(e),
            TileError::NoRegion(_) | TileError::OtherSettlements(_) => None,
        }
    }
}

fn tile_failed(id: u32, why: &TileError) -> Vec<u8> {
    FromWorker::TileFailed {
        id,
        error: why.to_string(),
    }
    .to_bytes()
}

impl Settlements {
    /// Keeps a region sent from here, its rivers packed as the page packs them.
    fn keep(&mut self, id: u32, mut grid: RegionGrid) {
        grid.inner.free_rivers();
        grid.apron.free_rivers();
        self.regions.retain(|(k, _)| *k != id);
        self.regions.push_back((id, Arc::new(grid)));
        while self.regions.len() > KEEP_REGIONS {
            self.regions.pop_front();
        }
    }

    /// Leaves memory for the next region: of the regions made before it, the last alone stays
    /// (and the one whose settlements are placed now).
    fn make_room(&mut self) {
        while self.regions.len() > KEEP_REGIONS - 1 {
            self.regions.pop_front();
        }
    }

    /// Moves to the settlements `id` of `region`. If they can't be made, their tiles' requests
    /// find none here and fail.
    fn settle(
        &mut self,
        inputs: &Inputs,
        id: u32,
        region: u32,
        landuse: &LandUseKeys,
        parts: &[u8],
    ) -> Result<(), TileError> {
        self.queue.clear();
        self.placing = None;
        self.city = None;
        let grid = self
            .regions
            .iter()
            .find(|(k, _)| *k == region)
            .map(|(_, g)| g.clone())
            .ok_or(TileError::NoRegion(region))?;
        let landuse = inputs.landuse(landuse).map_err(TileError::LandUse)?;
        let city = City::new(grid, landuse, parts).map_err(TileError::Remote)?;
        self.city = Some((id, city));
        Ok(())
    }

    fn ask(&mut self, id: u32, settlements: u32, request: &[u8]) -> Result<(), TileError> {
        let city = self
            .city
            .as_mut()
            .filter(|(k, _)| *k == settlements)
            .map(|(_, c)| c)
            .ok_or(TileError::OtherSettlements(settlements))?;
        let request = city.take(request).map_err(TileError::Remote)?;
        self.queue.push_back((id, request));
        Ok(())
    }

    fn cancel(&mut self, id: u32) {
        self.queue.retain(|(k, _)| *k != id);
        if self.placing.as_ref().is_some_and(|p| p.id == id) {
            self.placing = None;
        }
    }

    fn busy(&self) -> bool {
        self.placing.is_some() || !self.queue.is_empty()
    }

    /// One step of the tile being placed, or the start of the next; a finished tile's reply.
    fn step(&mut self, clock: &impl Fn() -> f64) -> Option<Vec<u8>> {
        let started = clock();
        let (_, city) = self.city.as_mut()?;
        let mut placing = match self.placing.take() {
            Some(p) => p,
            None => {
                let (id, request) = self.queue.pop_front()?;
                match city.start(request) {
                    Ok(job) => Placing { id, job, ms: 0.0 },
                    Err(e) => return Some(tile_failed(id, &TileError::Remote(e))),
                }
            }
        };
        let done = placing.job.step(city.source());
        if !done {
            placing.ms += clock() - started;
            self.placing = Some(placing);
            return None;
        }
        let Placing { id, job, ms } = placing;
        let tile = timefly_settlement::remote::finish(job);
        Some(
            FromWorker::Tile {
                id,
                ms: ms + clock() - started,
                tile,
            }
            .to_bytes(),
        )
    }
}

/// The worker's state: its inputs, its eras' passes and its queue.
#[derive(Default)]
pub struct Engine {
    inputs: Inputs,
    era: Option<(u32, Arc<EraHydrology>)>,
    queue: VecDeque<Task>,
    running: Option<Running>,
    settlements: Settlements,
    /// The regions kept on disk.
    shelf: Shelf,
    /// Why the last settlements asked for are not here.
    unsettled: Option<TileError>,
    /// Tables sent one per message ahead of the setup, which publishes them.
    tables: Option<TableBatch>,
    /// What it did last, for memory reports.
    last: &'static str,
    /// How many passes and regions it has finished.
    finished: u64,
}

/// Why the worker could not set up. The game reads it as text ([`FromWorker::SetupFailed`]).
#[derive(Debug)]
enum SetupError {
    Tables(InstallError),
    Plates(FormatError),
    Rotations(FormatError),
    Crust(CrustModelError),
    Timeline(TimelineError),
}

impl std::fmt::Display for SetupError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SetupError::Tables(e) => write!(f, "{e}"),
            SetupError::Plates(e) => write!(f, "plates: {e}"),
            SetupError::Rotations(e) => write!(f, "rotations: {e}"),
            SetupError::Crust(e) => write!(f, "{e}"),
            SetupError::Timeline(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for SetupError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(match self {
            SetupError::Tables(e) => e,
            SetupError::Plates(e) | SetupError::Rotations(e) => e,
            SetupError::Crust(e) => e,
            SetupError::Timeline(e) => e,
        })
    }
}

fn setup(
    s: Setup,
    sent: Option<TableBatch>,
) -> Result<(Arc<Timeline>, Arc<CrustModel>), SetupError> {
    // A setup without tables, sent alone or in its own message (the game's tests, whose core
    // reads them from the repository), installs none.
    if sent.is_some() || !s.tables.is_empty() {
        let mut batch = sent.unwrap_or_default();
        for (path, bytes) in s.tables {
            batch.insert(&path, bytes).map_err(SetupError::Tables)?;
        }
        batch.publish().map_err(SetupError::Tables)?;
        // Tables the passes and regions keep for the whole game, read now, before any pass:
        // read during the first pass or region they landed among its scratch, and the gaps
        // they left grew the worker's memory (which never shrinks) by about 15 MB.
        timefly_core::hydrology::coastmask::inflate_boxes();
        timefly_core::settlement::shipped_sites();
    }
    let footprints = read_tfplates(&s.footprints).map_err(SetupError::Plates)?;
    let rotations = read_tfrot(&s.rotations).map_err(SetupError::Rotations)?;
    let crust = CrustModel::new(rotations, footprints).map_err(SetupError::Crust)?;
    let timeline = Timeline::new(s.frames, s.sea_level).map_err(SetupError::Timeline)?;
    Ok((Arc::new(timeline), Arc::new(crust)))
}

impl Engine {
    pub fn new() -> Engine {
        Engine::default()
    }

    /// Whether work is queued or running.
    pub fn busy(&self) -> bool {
        self.running.is_some() || !self.queue.is_empty() || self.settlements.busy()
    }

    /// Takes the disk it can keep regions on; word of it for the game.
    pub fn open_shelf(&mut self, disk: Box<dyn Disk>) -> Vec<u8> {
        self.shelf = Shelf::new(disk);
        let slots = u32::try_from(self.shelf.slots()).unwrap_or(u32::MAX);
        FromWorker::Shelf { slots }.to_bytes()
    }

    /// The game wants region `id`: one still to be made is sent when it is, a kept one now.
    fn want(&mut self, id: u32) -> Vec<Vec<u8>> {
        let queued = self.queue.iter_mut().find_map(|t| match t {
            Task::Generate(g) if g.id == id => Some(&mut g.send),
            _ => None,
        });
        let running = self
            .running
            .as_mut()
            .filter(|r| r.id == id)
            .and_then(|r| r.region.as_mut())
            .map(|d| &mut d.send);
        if let Some(send) = queued.or(running) {
            *send = true;
            return Vec::new();
        }
        self.last = "region from disk";
        self.settlements.make_room();
        let kept = self.shelf.get(id).and_then(|bytes| {
            // Read back for its settlements, and to be sure of it before the game gets it.
            match FromWorker::from_bytes(&bytes) {
                Ok(FromWorker::Done { run, .. }) => Some((bytes, run)),
                _ => None,
            }
        });
        vec![match kept {
            Some((bytes, run)) => {
                self.settlements.keep(id, run.grid);
                bytes
            }
            None => {
                self.shelf.forget(id);
                FromWorker::Failed {
                    id,
                    error: "it is not on disk".to_owned(),
                }
                .to_bytes()
            }
        }]
    }

    /// A finished region: kept, sent, or both. Kept-only neighbours stream directly to disk
    /// so the worker never allocates a full serialized copy alongside `run`.
    fn deliver(&mut self, id: u32, to: Delivery, run: Box<RegionRun>, ms: f64) -> Vec<Vec<u8>> {
        if !to.send {
            let kept = to.keep
                && self.shelf.put_stream(id, |write_at| {
                    FromWorker::write_done_stream(id, &run, ms, write_at)
                });
            drop(run);
            return vec![if kept {
                FromWorker::Kept { id, ms }.to_bytes()
            } else {
                FromWorker::Failed {
                    id,
                    error: "no room to keep it on disk".to_owned(),
                }
                .to_bytes()
            }];
        }
        let done = FromWorker::Done { id, run, ms };
        let bytes = done.to_bytes();
        // Release the rest of `RegionRun` before writing to disk or queuing replies so peak
        // memory does not hold the full unpacked run alongside its serialized bytes.
        let grid = match done {
            FromWorker::Done { run, .. } => run.grid,
            _ => unreachable!(),
        };
        let mut replies = Vec::new();
        if to.keep && self.shelf.put(id, &bytes) {
            replies.push(FromWorker::Kept { id, ms }.to_bytes());
        }
        replies.push(bytes);
        self.settlements.keep(id, grid);
        replies
    }

    /// Whether tiles go first: nothing the game waits for is running or next.
    fn tiles_first(&self) -> bool {
        match (&self.running, self.queue.front()) {
            (Some(r), _) => r.region.is_some_and(|d| !d.send),
            (None, Some(Task::Generate(g))) => !g.send,
            (None, Some(Task::Pass(_))) => false,
            (None, None) => true,
        }
    }

    /// Takes one message; any replies it gives at once (to a setup, or to a message it could
    /// not read, which it otherwise ignores).
    pub fn receive(&mut self, bytes: &[u8]) -> Vec<Vec<u8>> {
        let message = match ToWorker::from_bytes(bytes) {
            Ok(m) => m,
            Err(e) => {
                return vec![
                    FromWorker::SetupFailed(format!("unreadable message: {e}")).to_bytes(),
                ];
            }
        };
        self.last = match &message {
            ToWorker::Table { .. } => "table",
            ToWorker::Setup(_) => "setup",
            ToWorker::Grids { .. } => "grids",
            ToWorker::Pass(_) => "pass queued",
            ToWorker::Generate(_) => "region queued",
            ToWorker::Settlements { .. } => "settlements",
            ToWorker::Tile { .. } => "tile queued",
            ToWorker::Cancel { .. } => "cancel",
            ToWorker::Want { .. } => "want",
            ToWorker::Forget { .. } => "forget",
        };
        match message {
            ToWorker::Table { path, bytes } => {
                let batch = self.tables.get_or_insert_with(TableBatch::default);
                if let Err(e) = batch.insert(&path, bytes) {
                    return vec![FromWorker::SetupFailed(format!("{path}: {e}")).to_bytes()];
                }
            }
            ToWorker::Setup(s) => {
                let reply = match setup(s, self.tables.take()) {
                    Ok(globe) => {
                        self.inputs.globe = Some(globe);
                        FromWorker::Ready
                    }
                    Err(e) => FromWorker::SetupFailed(e.to_string()),
                };
                return vec![reply.to_bytes()];
            }
            ToWorker::Grids { put, drop } => {
                for k in drop {
                    self.inputs.grids.remove(&k);
                }
                for (k, g) in put {
                    self.inputs.grids.insert(k, g);
                }
            }
            ToWorker::Pass(p) => self.queue.push_back(Task::Pass(p)),
            ToWorker::Generate(g) => self.queue.push_back(Task::Generate(g)),
            ToWorker::Settlements {
                id,
                region,
                landuse,
                parts,
            } => {
                // The tiles asked for next say why, if there are none.
                self.unsettled = self
                    .settlements
                    .settle(&self.inputs, id, region, &landuse, &parts)
                    .err();
            }
            ToWorker::Tile {
                id,
                settlements,
                request,
            } => {
                if let Err(e) = self.settlements.ask(id, settlements, &request) {
                    let why = self.unsettled.as_ref().unwrap_or(&e);
                    return vec![tile_failed(id, why)];
                }
            }
            ToWorker::Want { id } => return self.want(id),
            ToWorker::Forget { id } => self.shelf.forget(id),
            ToWorker::Cancel { id } => self.cancel(id),
        }
        Vec::new()
    }

    /// Drops the pass, the region or the settlements `id`, begun or not.
    fn cancel(&mut self, id: u32) {
        self.settlements.cancel(id);
        self.queue.retain(|t| match t {
            Task::Generate(g) => g.id != id,
            Task::Pass(p) => p.id != id,
        });
        if self.era.as_ref().is_some_and(|(pass, _)| *pass == id) {
            self.era = None;
        }
        if self.running.as_ref().is_some_and(|r| r.id == id) {
            self.running = None;
        }
    }

    fn start(&mut self, task: Task) -> Result<Running, Vec<u8>> {
        match task {
            Task::Pass(p) => {
                // Keep only one completed pass, freeing it before the next starts.
                self.era = None;
                let (id, age, send_back) = (p.id, p.age, p.send_back);
                let inputs = self.inputs.pass(&p).map_err(|e| {
                    FromWorker::PassDone {
                        id,
                        age,
                        error: Some(e.to_string()),
                        ms: 0.0,
                        era: None,
                    }
                    .to_bytes()
                })?;
                let watch = Watch::default();
                let mut checkpoint = Yield(watch.clone());
                Ok(Running {
                    id,
                    region: None,
                    watch,
                    told: None,
                    future: Box::pin(async move {
                        let result = run_pass(Arc::new(inputs), &mut checkpoint).await;
                        let result = result.map(Arc::new);
                        Outcome::Pass(id, age, send_back, result)
                    }),
                    ms: 0.0,
                })
            }
            Task::Generate(g) => {
                self.settlements.make_room();
                let id = g.id;
                let delivery = Delivery {
                    keep: g.keep,
                    send: g.send,
                };
                let era = |id| {
                    self.era
                        .as_ref()
                        .filter(|(k, _)| *k == id)
                        .map(|(_, h)| h.clone())
                };
                let inputs = self.inputs.region(&g, era).map_err(|e| {
                    FromWorker::Failed {
                        id,
                        error: e.to_string(),
                    }
                    .to_bytes()
                })?;
                let step = g.prep_step.max(1);
                let watch = Watch::default();
                let mut checkpoint = Yield(watch.clone());
                Ok(Running {
                    id,
                    region: Some(delivery),
                    watch,
                    told: None,
                    future: Box::pin(async move {
                        let result = run_region(inputs, step, &mut checkpoint, now_ms).await;
                        Outcome::Region(id, result.map(Box::new))
                    }),
                    ms: 0.0,
                })
            }
        }
    }

    /// Works through the queue until `budget_ms` has passed on `clock` (milliseconds), plus at
    /// most one step; the replies of whatever finished, and word of what the rest is at.
    pub fn run_for(&mut self, budget_ms: f64, clock: &impl Fn() -> f64) -> Vec<Vec<u8>> {
        let started = clock();
        let mut replies = Vec::new();
        let mut cx = Context::from_waker(Waker::noop());
        while clock() - started < budget_ms {
            if self.settlements.busy() && self.tiles_first() {
                self.last = "tile";
                replies.extend(self.settlements.step(clock));
                continue;
            }
            let mut running = match self.running.take() {
                Some(r) => r,
                None => match self.queue.pop_front() {
                    Some(task) => match self.start(task) {
                        Ok(r) => r,
                        Err(reply) => {
                            replies.push(reply);
                            continue;
                        }
                    },
                    None => break,
                },
            };
            self.last = if running.region.is_some() {
                "region"
            } else {
                "pass"
            };
            let t = clock();
            let poll = running.future.as_mut().poll(&mut cx);
            running.ms += clock() - t;
            if poll.is_ready() {
                self.finished += 1;
            }
            match poll {
                Poll::Pending => self.running = Some(running),
                Poll::Ready(Outcome::Pass(id, age, send_back, result)) => {
                    let (error, era) = match result {
                        Ok(hydro) => {
                            self.era = Some((id, hydro.clone()));
                            (None, send_back.then_some(hydro))
                        }
                        Err(e) => (Some(e.to_string()), None),
                    };
                    replies.push(
                        FromWorker::PassDone {
                            id,
                            age,
                            error,
                            ms: running.ms,
                            era,
                        }
                        .to_bytes(),
                    );
                }
                Poll::Ready(Outcome::Region(id, Ok(run))) => {
                    let to = running.region.unwrap_or(Delivery {
                        keep: false,
                        send: true,
                    });
                    replies.extend(self.deliver(id, to, run, running.ms));
                }
                Poll::Ready(Outcome::Region(id, Err(e))) => replies.push(
                    FromWorker::Failed {
                        id,
                        error: e.to_string(),
                    }
                    .to_bytes(),
                ),
            }
        }
        replies.extend(self.running.as_mut().and_then(Running::news));
        replies
    }

    /// Runs everything queued to the end (natively, for tests).
    pub fn run_all(&mut self) -> Vec<Vec<u8>> {
        let mut replies = Vec::new();
        while self.busy() {
            replies.extend(self.run_for(f64::INFINITY, &now_ms));
        }
        replies
    }

    /// The ages of the eras whose passes it holds, oldest first.
    pub fn eras(&self) -> Vec<YearsBp> {
        self.era.iter().map(|(_, h)| h.age).collect()
    }

    /// How many grids it holds.
    pub fn grids(&self) -> usize {
        self.inputs.grids.len()
    }

    /// What it did last ("setup", "grids", "pass", "region", …), for memory reports.
    pub fn last(&self) -> &'static str {
        self.last
    }

    /// How many passes and regions it has finished.
    pub fn finished(&self) -> u64 {
        self.finished
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::geo::RenderDir;
    use timefly_core::region::grid::RegionSpec;

    fn generate(id: u32) -> Vec<u8> {
        ToWorker::Generate(GenerateRequest {
            id,
            spec: RegionSpec {
                center: RenderDir(bevy_math::DVec3::Z),
                snapshot: YearsBp(0.0),
                seed: 1,
                inner_res: 33,
                apron_res: 17,
                sea_level_anomaly_m: 0.0,
            },
            prep_step: 256,
            tiles: Vec::new(),
            overview: Some(5),
            frames: Vec::new(),
            fallback: false,
            pass_id: None,
            climate: None,
            landuse: None,
            keep: false,
            send: true,
        })
        .to_bytes()
    }

    #[test]
    fn a_failed_setup_says_which_part_failed() {
        use std::error::Error;
        let errors = [
            (
                SetupError::Tables(InstallError::Missing("a.bin")),
                "missing table a.bin".to_owned(),
            ),
            (
                SetupError::Plates(FormatError::BadMagic),
                format!("plates: {}", FormatError::BadMagic),
            ),
            (
                SetupError::Rotations(FormatError::Truncated),
                format!("rotations: {}", FormatError::Truncated),
            ),
            (
                SetupError::Crust(CrustModelError::Rotations("no plates")),
                CrustModelError::Rotations("no plates").to_string(),
            ),
            (
                SetupError::Timeline(TimelineError::NoFrames),
                TimelineError::NoFrames.to_string(),
            ),
        ];
        for (error, text) in errors {
            assert_eq!(error.to_string(), text);
            let source = error.source().expect("what failed").to_string();
            assert!(text.ends_with(&source), "{text}: {source}");
        }
    }

    #[test]
    fn a_region_before_the_setup_fails_back_to_the_game() {
        let mut engine = Engine::new();
        assert!(engine.receive(&generate(3)).is_empty());
        assert!(engine.busy());
        let replies = engine.run_all();
        assert_eq!(replies.len(), 1);
        match FromWorker::from_bytes(&replies[0]).unwrap() {
            FromWorker::Failed { id, error } => {
                assert_eq!(id, 3);
                assert!(error.contains("no setup"), "{error}");
            }
            other => panic!("{other:?}"),
        }
        assert!(!engine.busy());
    }

    #[test]
    fn a_cancelled_region_never_answers() {
        let mut engine = Engine::new();
        engine.receive(&generate(3));
        engine.receive(&generate(4));
        engine.receive(&ToWorker::Cancel { id: 3 }.to_bytes());
        let replies = engine.run_all();
        assert_eq!(replies.len(), 1);
        assert!(matches!(
            FromWorker::from_bytes(&replies[0]).unwrap(),
            FromWorker::Failed { id: 4, .. }
        ));
    }

    #[test]
    fn grids_come_and_go_by_key() {
        let mut engine = Engine::new();
        let grid = timefly_core::formats::Grid {
            kind: timefly_core::formats::GridKind::LatLon,
            dtype: timefly_core::formats::DType::U8,
            channels: 1,
            width: 2,
            height: 2,
            data: vec![0; 4],
        };
        engine.receive(
            &ToWorker::Grids {
                put: vec![(1, Arc::new(grid.clone())), (2, Arc::new(grid))],
                drop: Vec::new(),
            }
            .to_bytes(),
        );
        assert_eq!(engine.grids(), 2);
        engine.receive(
            &ToWorker::Grids {
                put: Vec::new(),
                drop: vec![1],
            }
            .to_bytes(),
        );
        assert_eq!(engine.grids(), 1);
    }

    #[test]
    fn an_unreadable_message_is_answered_not_kept() {
        let mut engine = Engine::new();
        let replies = engine.receive(b"nonsense");
        assert!(matches!(
            FromWorker::from_bytes(&replies[0]).unwrap(),
            FromWorker::SetupFailed(_)
        ));
        assert!(!engine.busy());
    }

    #[test]
    fn a_table_the_build_does_not_pin_fails_the_setup() {
        let mut engine = Engine::new();
        let replies = engine.receive(&timefly_worldgen::remote::table_bytes(
            "no/such.json",
            b"{}",
        ));
        assert!(matches!(
            FromWorker::from_bytes(&replies[0]).unwrap(),
            FromWorker::SetupFailed(why) if why.contains("no/such.json")
        ));
        // The batch stays, missing that table, so the setup that follows fails too rather
        // than starting without tables.
        assert!(engine.tables.is_some());
    }

    fn settlements(
        engine: &mut Engine,
        id: u32,
        region: u32,
    ) -> timefly_settlement::tiles::SettlementSource {
        let source = timefly_settlement::test_support::flat_source_at(40.755, -73.985, 12.0);
        engine.receive(
            &ToWorker::Settlements {
                id,
                region,
                landuse: LandUseKeys {
                    ages: Vec::new(),
                    grids: Vec::new(),
                    density_scale: 1.0,
                },
                parts: timefly_settlement::remote::SourceParts::of(&source).to_bytes(),
            }
            .to_bytes(),
        );
        source
    }

    fn tile(id: u32, settlements: u32, ix: i64) -> Vec<u8> {
        let request = timefly_settlement::remote::FrameKeys::default().request(
            timefly_settlement::tiles::SettlementTileKey { ix, iz: 0 },
            timefly_settlement::reach::TileDetail::Far,
            &Default::default(),
            None,
        );
        ToWorker::Tile {
            id,
            settlements,
            request: request.to_bytes(),
        }
        .to_bytes()
    }

    #[test]
    fn a_kept_regions_tiles_are_placed_after_any_region_and_cancelled_ones_never_answer() {
        let mut engine = Engine::new();
        let grid = timefly_settlement::test_support::flat_source_at(40.755, -73.985, 12.0).grid;
        engine.settlements.keep(7, (*grid).clone());
        let source = settlements(&mut engine, 20, 7);
        for (id, ix) in [(21, 0), (22, 1), (23, 0)] {
            assert!(engine.receive(&tile(id, 20, ix)).is_empty());
        }
        engine.receive(&generate(24));
        engine.receive(&ToWorker::Cancel { id: 22 }.to_bytes());
        let replies: Vec<_> = engine
            .run_all()
            .iter()
            .map(|r| FromWorker::from_bytes(r).unwrap())
            .collect();
        let [
            FromWorker::Failed { id: 24, .. },
            FromWorker::Tile {
                id: 21,
                tile: first,
                ..
            },
            FromWorker::Tile { id: 23, .. },
        ] = &replies[..]
        else {
            panic!("{replies:?}")
        };
        let (layout, failures) = timefly_settlement::remote::read_tile(first).unwrap();
        assert!(failures.is_empty());
        let mut job = TileJob::with_detail(
            &source,
            timefly_settlement::tiles::SettlementTileKey { ix: 0, iz: 0 },
            timefly_settlement::reach::TileDetail::Far,
        );
        job.inputs.complete(&source, job.key());
        while !job.step(&source) {}
        let expected = job.finish();
        assert!(!expected.buildings.is_empty());
        assert_eq!(layout.buildings, expected.buildings);
    }

    #[test]
    fn tiles_go_before_a_region_made_ahead_of_need_until_it_is_wanted() {
        for wanted in [false, true] {
            let mut engine = Engine::new();
            let grid = timefly_settlement::test_support::flat_source_at(40.755, -73.985, 12.0).grid;
            engine.settlements.keep(7, (*grid).clone());
            settlements(&mut engine, 20, 7);
            let ToWorker::Generate(request) = ToWorker::from_bytes(&generate(24)).unwrap() else {
                unreachable!()
            };
            let early = ToWorker::Generate(GenerateRequest {
                keep: true,
                send: false,
                ..request
            });
            engine.receive(&early.to_bytes());
            engine.receive(&tile(21, 20, 0));
            if wanted {
                engine.receive(&ToWorker::Want { id: 24 }.to_bytes());
            }
            let replies = engine.run_all();
            let first = FromWorker::from_bytes(&replies[0]).unwrap();
            assert_eq!(matches!(first, FromWorker::Failed { id: 24, .. }), wanted);
            assert_eq!(replies.len(), 2);
        }
    }

    #[test]
    fn tiles_of_other_settlements_and_of_dropped_regions_go_back_to_the_game() {
        let mut engine = Engine::new();
        let grid = timefly_settlement::test_support::flat_source_at(40.755, -73.985, 12.0).grid;
        let why = |replies: Vec<Vec<u8>>| match FromWorker::from_bytes(&replies[0]).unwrap() {
            FromWorker::TileFailed { error, .. } => error,
            other => panic!("{other:?}"),
        };
        for region in 1..=3 {
            engine.settlements.keep(region, (*grid).clone());
        }
        settlements(&mut engine, 20, 1);
        assert!(why(engine.receive(&tile(21, 20, 0))).contains("region 1 is not here"));
        settlements(&mut engine, 22, 3);
        assert!(why(engine.receive(&tile(23, 20, 0))).contains("settlements 20"));
        assert!(!engine.busy());
    }

    mod properties {
        use super::*;
        use proptest::prelude::*;
        use std::collections::{HashSet, VecDeque};

        #[derive(Clone, Debug)]
        enum Action {
            PutGrids(Vec<u32>),
            DropGrids(Vec<u32>),
            QueueGenerate,
            Cancel(usize),
            Corrupt(Vec<u8>),
            RunSlice(f64),
        }

        fn any_action() -> impl Strategy<Value = Action> {
            prop_oneof![
                prop::collection::vec(0u32..8, 1..4).prop_map(Action::PutGrids),
                prop::collection::vec(0u32..8, 1..4).prop_map(Action::DropGrids),
                Just(Action::QueueGenerate),
                (0usize..12).prop_map(Action::Cancel),
                prop::collection::vec(any::<u8>(), 0..32).prop_map(Action::Corrupt),
                (0.0f64..100.0).prop_map(Action::RunSlice),
            ]
        }

        fn empty_grid() -> Arc<timefly_core::formats::Grid> {
            Arc::new(timefly_core::formats::Grid {
                kind: timefly_core::formats::GridKind::LatLon,
                dtype: timefly_core::formats::DType::U8,
                channels: 1,
                width: 2,
                height: 2,
                data: vec![0; 4],
            })
        }

        proptest! {
            #[test]
            fn engine_respects_cancellations_grid_lifecycle_and_corrupt_messages(
                actions in prop::collection::vec(any_action(), 1..40),
            ) {
                let mut engine = Engine::new();
                let mut grids: HashSet<u32> = HashSet::new();
                let mut queued: VecDeque<u32> = VecDeque::new();
                let mut cancelled: HashSet<u32> = HashSet::new();
                let mut replied: HashSet<u32> = HashSet::new();
                let mut next_id = 1u32;

                let record = |replies: Vec<Vec<u8>>,
                              cancelled: &HashSet<u32>,
                              replied: &mut HashSet<u32>|
                 -> Result<(), TestCaseError> {
                    for bytes in replies {
                        match FromWorker::from_bytes(&bytes).expect("valid worker reply") {
                            FromWorker::Failed { id, .. } | FromWorker::Done { id, .. } => {
                                prop_assert!(!cancelled.contains(&id), "cancelled id {id} answered");
                                prop_assert!(replied.insert(id), "duplicate reply for {id}");
                            }
                            _ => {}
                        }
                    }
                    Ok(())
                };

                for action in actions {
                    match action {
                        Action::PutGrids(keys) => {
                            let put: Vec<_> = keys
                                .iter()
                                .map(|&k| {
                                    grids.insert(k);
                                    (k, empty_grid())
                                })
                                .collect();
                            let out = engine.receive(
                                &ToWorker::Grids { put, drop: Vec::new() }.to_bytes(),
                            );
                            prop_assert!(out.is_empty());
                        }
                        Action::DropGrids(keys) => {
                            for &k in &keys {
                                grids.remove(&k);
                            }
                            let out = engine.receive(
                                &ToWorker::Grids { put: Vec::new(), drop: keys }.to_bytes(),
                            );
                            prop_assert!(out.is_empty());
                        }
                        Action::QueueGenerate => {
                            let id = next_id;
                            next_id += 1;
                            queued.push_back(id);
                            let out = engine.receive(&generate(id));
                            prop_assert!(out.is_empty());
                        }
                        Action::Cancel(idx) => {
                            if let Some(&id) = queued.get(idx % queued.len().max(1))
                                && !replied.contains(&id)
                            {
                                cancelled.insert(id);
                                let out = engine.receive(&ToWorker::Cancel { id }.to_bytes());
                                prop_assert!(out.is_empty());
                            }
                        }
                        Action::Corrupt(bytes) => {
                            let out = engine.receive(&bytes);
                            prop_assert_eq!(out.len(), 1);
                            prop_assert!(matches!(
                                FromWorker::from_bytes(&out[0]).expect("error reply"),
                                FromWorker::SetupFailed(_)
                            ));
                        }
                        Action::RunSlice(budget_ms) => {
                            let out = engine.run_for(budget_ms, &now_ms);
                            record(out, &cancelled, &mut replied)?;
                        }
                    }
                    prop_assert_eq!(engine.grids(), grids.len());
                }

                record(engine.run_all(), &cancelled, &mut replied)?;
                prop_assert!(!engine.busy());
                let expected: HashSet<u32> = queued
                    .into_iter()
                    .filter(|id| !cancelled.contains(id))
                    .collect();
                prop_assert_eq!(replied, expected);
            }
        }
    }

    #[test]
    fn kept_only_deliver_streams_and_reads_back() {
        let mut engine = Engine::new();
        let _ = engine.open_shelf(Box::new(MemoryDisk::new(2)));
        let run = RegionRun {
            grid: timefly_core::region::grid_codec::fixtures::grid(),
            times: timefly_worldgen::run::PrepTimes::default(),
            boulder_warning: Some("cap".into()),
            city_footprints_year: Some(1991),
            prep_ms: 12.0,
        };
        let expected = FromWorker::Done {
            id: 7,
            run: Box::new(RegionRun {
                grid: run.grid.clone(),
                times: run.times,
                boulder_warning: run.boulder_warning.clone(),
                city_footprints_year: run.city_footprints_year,
                prep_ms: run.prep_ms,
            }),
            ms: 34.0,
        }
        .to_bytes();
        let replies = engine.deliver(
            7,
            Delivery {
                send: false,
                keep: true,
            },
            Box::new(run),
            34.0,
        );
        assert_eq!(replies.len(), 1);
        assert!(matches!(
            FromWorker::from_bytes(&replies[0]).unwrap(),
            FromWorker::Kept { id: 7, .. }
        ));
        assert_eq!(engine.shelf.get(7), Some(expected));
    }
}

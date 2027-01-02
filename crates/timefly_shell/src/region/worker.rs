//! Region generation in the web's region worker (`timefly_worker`, owner choice 2026-12-15:
//! desktop browsers first). On the web a region made on the page's main thread got 3–12 ms a
//! frame, so a neighbour took 10–15 s to be ready for 3–5 s of work; the worker makes it on a
//! thread of its own at full speed.
//!
//! The game keeps one [`Link`] to the worker. A region job hands it its [`GenInputs`]
//! ([`submit`]); the link sends each input grid once under a key ([`GridKeys`]), the era's pass
//! inputs by request ID (the worker sends back the page's hydrology) and
//! then the region by keys. The job polls its [`WorkerRun`]; a region the worker could not make
//! (a broken worker, a failed pass, a missing grid) falls back to the main thread's time-boxed
//! run with the same inputs. Natively no link is ever made: native runs are already parallel.
//!
//! A worker that dies or stops answering is replaced by a new one after a wait
//! ([`crate::asset_retry::PATIENT_DELAYS_S`]); what it was at falls back, and the page does the
//! work until the new one is ready.
//!
//! The worker keeps the regions it makes on disk where the browser lets it, so that the game can
//! have the neighbours of the region shown made ahead of need ([`super::early`]) and go back to
//! one ([`WorkerRun::recall`]) in the time it takes to read it.
//!
//! The worker takes some 500 MB more, so a phone or tablet gets one only where its browser says
//! that it has plenty of memory ([`HAS_ROOM_GB`]): Chrome on Android does, Safari never says, and
//! iPhones have closed the game for less. `?worker=0` keeps generation on the main thread;
//! `?worker=1` uses the worker everywhere.
//!
//! [`EraHydrology`]: timefly_core::hydrology::EraHydrology

use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, Weak};
use std::time::Duration;

use bevy::prelude::*;
use timefly_core::deep_time::YearsBp;
use timefly_core::formats::Grid;
use timefly_core::hydrology::EraHydrology;
use timefly_core::landuse::LandUseSteps;
use timefly_core::region::grid::{RegionGrid, RegionSpec};
use timefly_core::region::grid_codec::GridDecodeError;
use timefly_core::work::Doing;
use timefly_worldgen::pass::HydroInputs;
use timefly_worldgen::remote::{
    ClimateKeys, FromWorker, GenerateRequest, GridKey, LandUseKeys, PassRequest, ToWorker,
};
use timefly_worldgen::run::{GenInputs, PrepTimes, RegionRun};

use crate::asset_retry::AssetRetry;

/// Units per prep step in the worker: its checkpoints only need to come round often enough to
/// cancel, so 16 times the main thread's step ([`super::generate::WEB_PREP_STEP`]).
pub const WORKER_PREP_STEP: u32 = 4096;

/// The worker holds the grids of the last this many submissions, plus those of any region or
/// pass still in flight; older grids are dropped there and sent again when next used.
pub const WORKER_KEEP_SUBMISSIONS: u64 = 2;

/// The memory (GB) that a phone or tablet needs to be given the worker: the most that browsers on
/// Android tell a page of.
pub const HAS_ROOM_GB: f64 = 8.0;

/// Whether this launch makes its regions in the worker: `Auto` on desktop browsers, and on phones
/// and tablets with room for it.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WorkerChoice {
    #[default]
    Auto,
    /// `?worker=1`
    On,
    /// `?worker=0`
    Off,
}

impl WorkerChoice {
    pub fn from_flag(flag: Option<bool>) -> WorkerChoice {
        match flag {
            None => WorkerChoice::Auto,
            Some(true) => WorkerChoice::On,
            Some(false) => WorkerChoice::Off,
        }
    }

    /// Whether to start the worker on a device that is (`mobile`) or isn't a phone or tablet, with
    /// the memory that its browser tells of, if any.
    pub fn uses_worker(self, mobile: bool, memory_gb: Option<f64>) -> bool {
        match self {
            WorkerChoice::Auto => !mobile || memory_gb.is_some_and(|gb| gb >= HAS_ROOM_GB),
            WorkerChoice::On => true,
            WorkerChoice::Off => false,
        }
    }
}

/// Whether a browser's user agent and touch points read as a phone or tablet (an iPad reports a
/// Mac's user agent, with touch).
pub fn is_mobile(user_agent: &str, max_touch_points: i32) -> bool {
    let ua = user_agent.to_ascii_lowercase();
    ["iphone", "ipad", "ipod", "android", "mobile"]
        .iter()
        .any(|m| ua.contains(m))
        || (ua.contains("macintosh") && max_touch_points > 1)
}

/// Whether the game runs in a phone's or tablet's browser.
pub fn on_mobile() -> bool {
    #[cfg(target_arch = "wasm32")]
    if let Some(navigator) = web_sys::window().map(|w| w.navigator()) {
        let user_agent = navigator.user_agent().unwrap_or_default();
        return is_mobile(&user_agent, navigator.max_touch_points());
    }
    false
}

/// Keys for the grids sent to the worker. A key keeps a [`Weak`] to its grid, so the grid's
/// allocation (and so its address) is never reused while the key lives: the same address is the
/// same grid. A key whose grid the game has dropped is swept and the worker drops it too.
#[derive(Default)]
pub struct GridKeys {
    next: GridKey,
    /// Each live key: its grid, the key, and the last submission that used it.
    live: Vec<(Weak<Grid>, GridKey, u64)>,
    /// The current submission ([`GridKeys::begin`]).
    now: u64,
}

impl GridKeys {
    /// Starts a submission: keys used from here on are marked with it. Its number.
    pub fn begin(&mut self) -> u64 {
        self.now += 1;
        self.now
    }

    /// `grid`'s key, new keys' grids added to `put`.
    pub fn key(&mut self, grid: &Arc<Grid>, put: &mut Vec<(GridKey, Arc<Grid>)>) -> GridKey {
        let now = self.now;
        if let Some((_, k, last)) = self
            .live
            .iter_mut()
            .find(|(w, _, _)| std::ptr::eq(w.as_ptr(), Arc::as_ptr(grid)))
        {
            *last = now;
            return *k;
        }
        let k = self.next;
        self.next = self.next.wrapping_add(1);
        self.live.push((Arc::downgrade(grid), k, now));
        put.push((k, grid.clone()));
        k
    }

    fn maybe(
        &mut self,
        grid: Option<&Arc<Grid>>,
        put: &mut Vec<(GridKey, Arc<Grid>)>,
    ) -> Option<GridKey> {
        grid.map(|g| self.key(g, put))
    }

    fn list(
        &mut self,
        grids: &[Option<Arc<Grid>>],
        put: &mut Vec<(GridKey, Arc<Grid>)>,
    ) -> Vec<Option<GridKey>> {
        grids.iter().map(|g| self.maybe(g.as_ref(), put)).collect()
    }

    /// Forgets the keys whose grids the game no longer holds, and those no submission from
    /// `keep_from` on used (the worker need not hold them; a later use sends the grid again).
    /// The forgotten keys.
    pub fn sweep(&mut self, keep_from: u64) -> Vec<GridKey> {
        let mut dropped = Vec::new();
        self.live.retain(|(w, k, last)| {
            let keep = w.strong_count() > 0 && *last >= keep_from;
            if !keep {
                dropped.push(*k);
            }
            keep
        });
        dropped
    }

    pub fn len(&self) -> usize {
        self.live.len()
    }

    pub fn is_empty(&self) -> bool {
        self.live.is_empty()
    }
}

/// Why the worker did not make an era or a region, so that the page makes it.
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum WorkerError {
    #[error("no worker")]
    NoWorker,
    /// The browser could not start it, run it or post to it, in the browser's words.
    #[error("{0}")]
    Browser(String),
    /// Its own error, which crosses from its thread as text.
    #[error("{0}")]
    Reported(String),
    #[error("unreadable reply: {0}")]
    Unreadable(#[source] GridDecodeError),
    /// A reply of this kind that is not what was asked for.
    #[error("{0} reply did not match its request")]
    Mismatched(&'static str),
    #[error("the worker sent no era back")]
    NoEra,
    #[error("the worker was not asked for this")]
    NotAsked,
    /// It took too long over this stage.
    #[error("worker {0} timed out")]
    TimedOut(&'static str),
}

/// One message from the worker, or word that it broke.
#[derive(Debug)]
pub enum Incoming {
    Message(Vec<u8>),
    /// Its engine, this many bytes, is downloading.
    Loading(u64),
    /// It is still at its work (about once a second while busy).
    Working,
    Broken(WorkerError),
}

/// How messages reach the worker and come back: the browser's `Worker` on the web, the engine
/// itself in tests.
pub trait Port {
    fn post(&mut self, bytes: Vec<u8>);
    /// Everything that has come back since the last call.
    fn take(&mut self) -> Vec<Incoming>;
    fn stop(&mut self) {}
}

/// A region the worker made, and its compute there.
#[derive(Debug)]
pub struct Made {
    pub run: RegionRun,
    pub worker_ms: f64,
}

#[derive(Clone, Debug, PartialEq)]
enum Health {
    Starting,
    Ready,
    Broken(WorkerError),
}

/// An era the worker ran for the game and its compute there (ms), or why it could not.
pub type EraBack = Result<(Arc<EraHydrology>, f64), WorkerError>;

/// What a pass's reply gives whoever awaits it: the era with the worker's time, or why not.
fn era_outcome(era: Option<Arc<EraHydrology>>, error: Option<WorkerError>, ms: f64) -> EraBack {
    match (era, error) {
        (Some(era), None) => Ok((era, ms)),
        (_, Some(e)) => Err(e),
        (None, None) => Err(WorkerError::NoEra),
    }
}

/// A settlement tile the worker placed (`timefly_settlement::remote` reads it) and its compute
/// there (ms), or why the page must place it.
pub type TileBack = Result<(Vec<u8>, f64), WorkerError>;

/// How many regions the worker keeps the grids of at most.
const REGIONS_KEPT: usize = 2;

struct RegionWork {
    seq: u64,
    spec: RegionSpec,
    pass_id: Option<u32>,
    /// Whether the game wants it when it is made, or only wants it kept.
    send: bool,
}

struct PassWork {
    seq: u64,
    age: YearsBp,
    n: u32,
    send_back: bool,
}

impl WorkerError {
    /// Whether a new worker may do better: one that died or fell silent, but not one that refused
    /// this build's setup or answered what this build can't read.
    fn may_pass(&self) -> bool {
        matches!(self, WorkerError::Browser(_) | WorkerError::TimedOut(_))
    }
}

/// Starts another worker and sends it what goes ahead of the setup.
pub type Starter = Box<dyn FnMut() -> Result<Box<dyn Port>, WorkerError>>;

/// How a link replaces a worker that died.
struct Revival {
    start: Starter,
    setup: Vec<u8>,
    /// The deaths since a worker last finished a pass or a region, and when the next one starts.
    wait: AssetRetry,
    /// A death `wait` has not heard of yet, and whether another worker may do better.
    died: Option<bool>,
}

impl PassWork {
    fn matches(&self, age: YearsBp, era: Option<&EraHydrology>, failed: bool) -> bool {
        age == self.age
            && era.is_some() == (self.send_back && !failed)
            && era.is_none_or(|h| h.age == age && h.lattice.n == self.n)
    }
}

/// The game's side of the worker.
pub struct Link {
    port: Box<dyn Port>,
    keys: GridKeys,
    health: Health,
    /// Since when the game has waited without a sign of work, on the load clock.
    waiting_since: Option<f64>,
    /// The worker engine's size, once it has said so: its start may take as long as any other
    /// download of that size.
    engine_bytes: Option<u64>,
    next_id: u32,
    pass: Option<PassRequest>,
    finished: HashMap<u32, Result<Made, WorkerError>>,
    made: u32,
    fell_back: u32,
    /// How many settlement tiles it placed for the page.
    tiles_placed: u32,
    /// The worker's wasm memory as it last reported it, in bytes.
    memory: u64,
    /// The submission of each region in flight there, by id.
    in_flight: HashMap<u32, RegionWork>,
    passes: HashMap<u32, PassWork>,
    awaiting: HashMap<u32, Option<EraBack>>,
    /// What the worker last said it does, and for which pass or region.
    doing: Option<(u32, Doing)>,
    /// How many regions it can keep on disk; none until it says so.
    shelf_slots: usize,
    /// The regions it keeps on disk.
    kept: HashSet<u32>,
    /// Those the game asked it only to keep, now kept: the compute there (ms).
    kept_only: HashMap<u32, f64>,
    /// The last regions sent from there, oldest first: it keeps their grids for their settlements.
    regions: VecDeque<(RegionSpec, u32)>,
    /// Each settlement tile asked for, and its bytes once it is in.
    tiles: HashMap<u32, Option<TileBack>>,
    /// `None` leaves a dead worker dead.
    revival: Option<Revival>,
    /// How many workers have replaced one that died.
    restarts: u32,
    events: Vec<super::RegionWorkerEvent>,
}

impl Link {
    /// A link that has sent `setup` ([`timefly_worldgen::remote::setup_bytes`]).
    pub fn new(mut port: Box<dyn Port>, setup: Vec<u8>) -> Link {
        port.post(setup);
        Link {
            port,
            keys: GridKeys::default(),
            health: Health::Starting,
            waiting_since: None,
            engine_bytes: None,
            next_id: 1,
            pass: None,
            finished: HashMap::new(),
            made: 0,
            fell_back: 0,
            tiles_placed: 0,
            memory: 0,
            in_flight: HashMap::new(),
            passes: HashMap::new(),
            awaiting: HashMap::new(),
            doing: None,
            shelf_slots: 0,
            kept: HashSet::new(),
            kept_only: HashMap::new(),
            regions: VecDeque::new(),
            tiles: HashMap::new(),
            revival: None,
            restarts: 0,
            events: Vec::new(),
        }
    }

    /// A link to a worker from `start`, sent `setup`, that starts another when it dies.
    pub fn reviving(mut start: Starter, setup: Vec<u8>) -> Result<Link, WorkerError> {
        let mut link = Link::new(start()?, setup.clone());
        link.revival = Some(Revival {
            start,
            setup,
            wait: AssetRetry::patient(),
            died: None,
        });
        Ok(link)
    }

    fn broken(&self) -> Option<&WorkerError> {
        match &self.health {
            Health::Broken(why) => Some(why),
            _ => None,
        }
    }

    fn retire(&mut self, why: WorkerError) {
        self.port.stop();
        if let Some(revival) = &mut self.revival {
            revival.died = Some(why.may_pass());
        }
        // Completed replies still have live owners. The rest learn here that theirs won't come:
        // by their next poll another worker may have taken over.
        for era in self.awaiting.values_mut() {
            era.get_or_insert_with(|| Err(why.clone()));
        }
        for tile in self.tiles.values_mut() {
            tile.get_or_insert_with(|| Err(why.clone()));
        }
        for (id, _) in self.in_flight.drain() {
            self.finished.entry(id).or_insert_with(|| Err(why.clone()));
        }
        self.health = Health::Broken(why);
        self.doing = None;
        self.keys = GridKeys::default();
        self.pass = None;
        self.passes.clear();
        self.regions.clear();
        self.shelf_slots = 0;
        self.kept.clear();
        self.kept_only.clear();
    }

    /// Starts another worker once the wait after a death is over.
    fn revive(&mut self, now_s: f64) {
        let Some(revival) = &mut self.revival else {
            return;
        };
        if let Some(may_pass) = revival.died.take() {
            revival.wait.record(may_pass, now_s);
            if revival.wait.retry_at_s.is_none() {
                self.events.push(super::RegionWorkerEvent::GaveUp {
                    restarts: self.restarts,
                });
            }
        }
        if !revival.wait.due(now_s) {
            return;
        }
        revival.wait.retry_at_s = None;
        match (revival.start)() {
            Ok(mut port) => {
                port.post(revival.setup.clone());
                self.port = port;
                self.health = Health::Starting;
                self.waiting_since = None;
                self.engine_bytes = None;
                self.restarts += 1;
                self.events.push(super::RegionWorkerEvent::Restarted {
                    restarts: self.restarts,
                });
            }
            Err(error) => {
                revival.died = Some(error.may_pass());
                self.events
                    .push(super::RegionWorkerEvent::CouldNotStart { error });
            }
        }
    }

    /// Whether to hand the worker a pass or a region: not while a replacement starts, as the page
    /// would then wait for its download where it can do the work itself.
    fn takes_work(&self) -> bool {
        match self.health {
            Health::Ready => true,
            Health::Starting => self.restarts == 0,
            Health::Broken(_) => false,
        }
    }

    /// The worker finished a pass or a region: it works, so its next death is a first one.
    fn proved(&mut self) {
        self.waiting_since = None;
        if let Some(revival) = &mut self.revival {
            revival.wait = AssetRetry::patient();
        }
    }

    fn stale_reply(&self, bytes: &[u8]) -> bool {
        use timefly_worldgen::remote::ReplyOwner;
        match FromWorker::owner(bytes) {
            Ok(ReplyOwner::Pass(id)) => !self.passes.contains_key(&id),
            Ok(ReplyOwner::Tile(id)) => !self.tiles.contains_key(&id),
            Ok(ReplyOwner::Region(id)) => {
                !self.in_flight.contains_key(&id) || self.finished.contains_key(&id)
            }
            // The full decoder handles link messages and reports invalid headers.
            Ok(ReplyOwner::Link) | Err(_) => false,
        }
    }

    fn pump(&mut self) {
        if self.broken().is_some() {
            return;
        }
        for incoming in self.port.take() {
            let bytes = match incoming {
                Incoming::Message(bytes) => bytes,
                Incoming::Loading(bytes) => {
                    self.engine_bytes = Some(bytes);
                    self.waiting_since = None;
                    continue;
                }
                Incoming::Working => {
                    self.waiting_since = None;
                    continue;
                }
                Incoming::Broken(why) => {
                    self.events
                        .push(super::RegionWorkerEvent::Broke { error: why.clone() });
                    self.retire(why);
                    return;
                }
            };
            if self.stale_reply(&bytes) {
                continue;
            }
            let taken = match FromWorker::from_bytes(&bytes) {
                Ok(reply) => self.take_reply(reply),
                Err(e) => Err(WorkerError::Unreadable(e)),
            };
            if let Err(why) = taken {
                self.retire(why);
                return;
            }
        }
    }

    /// Takes one reply in; an `Err` names why the link must retire.
    fn take_reply(&mut self, reply: FromWorker) -> Result<(), WorkerError> {
        match reply {
            FromWorker::Ready => {
                self.events.push(super::RegionWorkerEvent::Ready);
                if self.health == Health::Starting {
                    self.health = Health::Ready;
                    self.waiting_since = None;
                }
                Ok(())
            }
            FromWorker::SetupFailed(why) => {
                let why = WorkerError::Reported(why);
                self.events
                    .push(super::RegionWorkerEvent::SetupFailed { error: why.clone() });
                Err(why)
            }
            FromWorker::PassDone {
                id,
                age,
                error,
                ms,
                era,
            } => self.pass_done(id, age, error.map(WorkerError::Reported), ms, era),
            FromWorker::Done { id, run, ms } => self.region_done(id, *run, ms),
            FromWorker::Failed { id, error } => {
                if self.in_flight.contains_key(&id) {
                    self.waiting_since = None;
                    self.finished.insert(id, Err(WorkerError::Reported(error)));
                }
                Ok(())
            }
            FromWorker::Shelf { slots } => {
                self.shelf_slots = slots as usize;
                self.events
                    .push(super::RegionWorkerEvent::CanKeep { regions: slots });
                Ok(())
            }
            FromWorker::Kept { id, ms } => {
                self.region_kept(id, ms);
                Ok(())
            }
            FromWorker::Progress { id, doing } => {
                self.doing = Some((id, doing));
                Ok(())
            }
            FromWorker::Tile { id, ms, tile } => {
                if let Some(slot) = self.tiles.get_mut(&id) {
                    self.waiting_since = None;
                    self.tiles_placed += 1;
                    *slot = Some(Ok((tile, ms)));
                }
                Ok(())
            }
            FromWorker::TileFailed { id, error } => {
                if let Some(slot) = self.tiles.get_mut(&id) {
                    self.waiting_since = None;
                    *slot = Some(Err(WorkerError::Reported(error)));
                }
                Ok(())
            }
            FromWorker::Memory {
                bytes,
                live,
                peak,
                after,
            } => {
                self.events.push(super::RegionWorkerEvent::Memory {
                    mib: bytes >> 20,
                    live_mib: live >> 20,
                    peak_mib: peak >> 20,
                    after,
                    grids: self.keys.len(),
                    eras: usize::from(self.pass.is_some()),
                });
                self.memory = self.memory.max(bytes);
                Ok(())
            }
        }
    }

    /// A pass's reply: checked against its request, then handed to whoever awaits it.
    fn pass_done(
        &mut self,
        id: u32,
        age: YearsBp,
        error: Option<WorkerError>,
        ms: f64,
        era: Option<Arc<EraHydrology>>,
    ) -> Result<(), WorkerError> {
        let Some(expected) = self.passes.remove(&id) else {
            return Ok(());
        };
        if !expected.matches(age, era.as_deref(), error.is_some()) {
            return Err(WorkerError::Mismatched("hydrology"));
        }
        if error.is_some() && self.pass.as_ref().is_some_and(|p| p.id == id) {
            self.pass = None;
        }
        self.waiting_since = None;
        if error.is_none() {
            self.proved();
        }
        match &error {
            None => self.events.push(super::RegionWorkerEvent::PassDone {
                age,
                worker_ms: ms,
                for_the_page: era.is_some(),
            }),
            Some(e) => {
                self.events.push(super::RegionWorkerEvent::PassFailed {
                    age,
                    error: e.clone(),
                });
            }
        }
        if let Some(slot) = self.awaiting.get_mut(&id) {
            *slot = Some(era_outcome(era, error, ms));
        }
        Ok(())
    }

    /// Region `id` is on the worker's disk.
    fn region_kept(&mut self, id: u32, ms: f64) {
        let Some(region) = self.in_flight.get(&id) else {
            // Cancelled as it finished: no one can ask for it.
            self.port.post(ToWorker::Forget { id }.to_bytes());
            return;
        };
        self.kept.insert(id);
        if !region.send {
            self.in_flight.remove(&id);
            self.kept_only.insert(id, ms);
            self.made += 1;
            self.proved();
        }
    }

    /// A region's reply, checked against its request.
    fn region_done(&mut self, id: u32, run: RegionRun, ms: f64) -> Result<(), WorkerError> {
        // A result may already have been posted when its owner cancelled.
        let Some(expected) = self.in_flight.get(&id) else {
            return Ok(());
        };
        if expected.spec != run.grid.spec {
            return Err(WorkerError::Mismatched("region"));
        }
        let spec = expected.spec;
        self.proved();
        self.regions.retain(|(_, k)| *k != id);
        self.regions.push_back((spec, id));
        while self.regions.len() > REGIONS_KEPT {
            self.regions.pop_front();
        }
        self.finished.insert(id, Ok(Made { run, worker_ms: ms }));
        Ok(())
    }

    fn pass_request(
        &mut self,
        p: &HydroInputs,
        send_back: bool,
        put: &mut Vec<(GridKey, Arc<Grid>)>,
    ) -> PassRequest {
        let climate = p
            .climate
            .as_ref()
            .map(|(g, w)| ([self.keys.key(&g[0], put), self.keys.key(&g[1], put)], *w));
        PassRequest {
            id: self.allocate_id(),
            age: p.age,
            sizes: p.sizes,
            overview: self.keys.maybe(p.tiles.shared_overview(), put),
            frames: self.keys.list(&p.frames, put),
            climate,
            climate_today: self.keys.maybe(p.climate_today.as_ref(), put),
            table: p.table.clone(),
            send_back,
            ready: p.ready.clone(),
        }
    }

    /// What the worker does for pass or region `id`, if it is at it. A region it runs its own
    /// pass for reads as that pass until the region's turn.
    pub fn doing(&self, id: u32) -> Option<Doing> {
        let (at, doing) = self.doing?;
        let pass = self.in_flight.get(&id).and_then(|region| region.pass_id);
        (at == id || pass == Some(at)).then_some(doing)
    }

    fn allocate_id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1).max(1);
        id
    }

    /// Run a pass for the page. Repeated visits to an age have distinct owners.
    pub fn start_pass(&mut self, p: &HydroInputs) -> Option<u32> {
        self.pump();
        if !self.takes_work() {
            return None;
        }
        let seq = self.keys.begin();
        let mut put = Vec::new();
        let request = self.pass_request(p, true, &mut put);
        let id = request.id;
        self.awaiting.insert(id, None);
        self.send_pass(request, p.lattice().0.n, seq, put);
        self.events
            .push(super::RegionWorkerEvent::PassStartedForPage { age: p.age, id });
        Some(id)
    }

    pub fn take_era(&mut self, id: u32) -> Option<EraBack> {
        self.pump();
        match self.awaiting.get(&id) {
            Some(Some(_)) => self.awaiting.remove(&id).flatten(),
            Some(None) => None,
            None => Some(Err(WorkerError::NotAsked)),
        }
    }

    /// A region can share a pass started for the page or for another region.
    pub fn forget_era(&mut self, id: u32) {
        if self.awaiting.remove(&id).is_some() {
            self.release_pass(id);
        }
    }

    fn release_pass(&mut self, id: u32) {
        if self.awaiting.contains_key(&id)
            || self
                .in_flight
                .values()
                .any(|region| region.pass_id == Some(id))
            || self.passes.remove(&id).is_none()
        {
            return;
        }
        if self.pass.as_ref().is_some_and(|p| p.id == id) {
            self.pass = None;
        }
        self.port.post(ToWorker::Cancel { id }.to_bytes());
        self.clear_idle_timer();
    }

    /// The oldest submission whose grids the worker must keep.
    fn keep_from(&self, seq: u64) -> u64 {
        self.in_flight
            .values()
            .map(|work| work.seq)
            .chain(self.passes.values().map(|work| work.seq))
            .fold(seq.saturating_sub(WORKER_KEEP_SUBMISSIONS - 1), u64::min)
    }

    /// Posts the drops due at submission `seq`, then `put`'s grids one per message: the worker
    /// frees what it no longer needs before the new grids arrive, and neither side holds a
    /// message with all of them at once (wasm memory never shrinks).
    fn send_grids(&mut self, seq: u64, put: Vec<(GridKey, Arc<Grid>)>) {
        let keep_from = self.keep_from(seq);
        let drop = self.keys.sweep(keep_from);
        if !drop.is_empty() {
            self.port.post(
                ToWorker::Grids {
                    put: Vec::new(),
                    drop,
                }
                .to_bytes(),
            );
        }
        for grid in put {
            self.port.post(
                ToWorker::Grids {
                    put: vec![grid],
                    drop: Vec::new(),
                }
                .to_bytes(),
            );
        }
    }

    fn send_pass(&mut self, p: PassRequest, n: u32, seq: u64, put: Vec<(GridKey, Arc<Grid>)>) {
        self.passes.insert(
            p.id,
            PassWork {
                seq,
                age: p.age,
                n,
                send_back: p.send_back,
            },
        );
        self.send_grids(seq, put);
        self.pass = Some(p.clone());
        self.port.post(ToWorker::Pass(p).to_bytes());
    }

    /// Sends a region; its id, or `None` when the worker can't take it (broken, starting after a
    /// death, or the era's pass inputs are not `pass`). It is kept on the worker's disk where
    /// there is one, and sent when made only if `send`.
    pub fn submit(
        &mut self,
        inputs: &GenInputs,
        pass: Option<&HydroInputs>,
        send: bool,
    ) -> Option<u32> {
        self.pump();
        if !self.takes_work() {
            return None;
        }
        let seq = self.keys.begin();
        let mut put = Vec::new();
        let mut pass_request = None;
        let pass_id = match &inputs.hydro {
            Some(h) => {
                let p = pass.filter(|p| p.age == h.age)?;
                let request = self.pass_request(p, false, &mut put);
                // Only the input keys matter, not the old job's delivery options, nor the shipped
                // file: the page lets go of it once it is read.
                if let Some(previous) = &self.pass
                    && *previous
                        == (PassRequest {
                            id: previous.id,
                            send_back: previous.send_back,
                            ready: previous.ready.clone(),
                            ..request.clone()
                        })
                {
                    Some(previous.id)
                } else {
                    let id = request.id;
                    pass_request = Some((request, p.lattice().0.n));
                    Some(id)
                }
            }
            None => None,
        };
        let id = self.allocate_id();
        let tiles = inputs
            .tiles
            .shared_tiles()
            .map(|(rc, g)| (rc, self.keys.key(g, &mut put)))
            .collect();
        let climate = inputs.climate.as_ref().map(|c| ClimateKeys {
            today: self.keys.key(&c.today, &mut put),
            bracket: [
                self.keys.key(&c.bracket[0], &mut put),
                self.keys.key(&c.bracket[1], &mut put),
            ],
            older_weight: c.older_weight,
        });
        let landuse = inputs
            .landuse
            .as_ref()
            .map(|l| self.landuse_keys(l, &mut put));
        let request = GenerateRequest {
            id,
            spec: inputs.spec,
            prep_step: WORKER_PREP_STEP,
            tiles,
            overview: self.keys.maybe(inputs.tiles.shared_overview(), &mut put),
            frames: self.keys.list(&inputs.frames, &mut put),
            fallback: inputs.fallback,
            pass_id,
            climate,
            landuse,
            keep: self.shelf_slots > 0,
            send,
        };
        self.in_flight.insert(
            id,
            RegionWork {
                seq,
                spec: inputs.spec,
                pass_id,
                send,
            },
        );
        match pass_request {
            Some((p, n)) => self.send_pass(p, n, seq, put),
            None => self.send_grids(seq, put),
        }
        self.port.post(ToWorker::Generate(request).to_bytes());
        Some(id)
    }

    /// Region `id`'s outcome, once it is in: an error when the worker could not make it.
    pub fn poll(&mut self, id: u32) -> Option<Result<Made, WorkerError>> {
        self.pump();
        if let Some(done) = self.finished.remove(&id) {
            self.in_flight.remove(&id);
            match &done {
                Ok(_) => self.made += 1,
                Err(_) => self.fell_back += 1,
            }
            return Some(done);
        }
        let why = self.broken()?.clone();
        self.in_flight.remove(&id);
        self.fell_back += 1;
        Some(Err(why))
    }

    /// Asks for region `id` with this `spec`, which was only to be kept: sent once it is made, or
    /// from disk. Whether the worker has it or is at it; its outcome then comes by [`Link::poll`].
    pub fn want(&mut self, id: u32, spec: &RegionSpec) -> bool {
        self.pump();
        if !(self.kept.contains(&id) || self.in_flight.contains_key(&id)) {
            return false;
        }
        self.kept_only.remove(&id);
        let seq = self.keys.now;
        let region = self.in_flight.entry(id).or_insert(RegionWork {
            seq,
            spec: *spec,
            pass_id: None,
            send: false,
        });
        region.send = true;
        self.port.post(ToWorker::Want { id }.to_bytes());
        true
    }

    /// The compute (ms) of region `id`, once it is made and kept, if it was only to be kept.
    pub fn take_kept(&mut self, id: u32) -> Option<f64> {
        self.pump();
        self.kept_only.remove(&id)
    }

    /// Region `id` need not be kept any more.
    pub fn forget_kept(&mut self, id: u32) {
        self.kept_only.remove(&id);
        if self.kept.remove(&id) {
            self.port.post(ToWorker::Forget { id }.to_bytes());
        }
    }

    /// Region `id` is no longer wanted.
    pub fn cancel(&mut self, id: u32) {
        self.finished.remove(&id);
        if let Some(region) = self.in_flight.remove(&id) {
            self.port.post(ToWorker::Cancel { id }.to_bytes());
            if let Some(pass) = region.pass_id {
                self.release_pass(pass);
            }
        }
        // A replacement can arrive before the next tick observes the idle link.
        self.clear_idle_timer();
    }

    /// Sends the settlements of the region with this `spec` (`parts` as
    /// `timefly_settlement::remote` writes them, asked for only if they are to be sent), so that
    /// its tiles can be asked for; `None` when the worker is not ready or did not make that
    /// region.
    pub fn settle(
        &mut self,
        spec: &RegionSpec,
        landuse: &LandUseSteps,
        parts: impl FnOnce() -> Vec<u8>,
    ) -> Option<u32> {
        self.pump();
        if self.health != Health::Ready {
            return None;
        }
        let region = self.regions.iter().rev().find(|(s, _)| s == spec)?.1;
        // Not a submission of its own: that would age the last regions' grids.
        let seq = self.keys.now;
        let mut put = Vec::new();
        let landuse = self.landuse_keys(landuse, &mut put);
        self.send_grids(seq, put);
        let id = self.allocate_id();
        let message = ToWorker::Settlements {
            id,
            region,
            landuse,
            parts: parts(),
        };
        self.port.post(message.to_bytes());
        Some(id)
    }

    /// Asks for a tile of `settlements`; its id.
    pub fn ask_tile(&mut self, settlements: u32, request: Vec<u8>) -> u32 {
        let id = self.allocate_id();
        let ready = self.health == Health::Ready;
        // The settlements went to a worker that was ready: it has died since.
        self.tiles
            .insert(id, (!ready).then_some(Err(WorkerError::NoWorker)));
        if ready {
            let message = ToWorker::Tile {
                id,
                settlements,
                request,
            };
            self.port.post(message.to_bytes());
        }
        id
    }

    /// Tile `id`, once it is in.
    pub fn take_tile(&mut self, id: u32) -> Option<TileBack> {
        self.pump();
        match self.tiles.get(&id) {
            Some(Some(_)) => self.tiles.remove(&id).flatten(),
            Some(None) => None,
            None => Some(Err(WorkerError::NotAsked)),
        }
    }

    /// Tile `id` is no longer wanted.
    pub fn forget_tile(&mut self, id: u32) {
        if self.tiles.remove(&id) == Some(None) {
            self.port.post(ToWorker::Cancel { id }.to_bytes());
            self.clear_idle_timer();
        }
    }

    fn landuse_keys(
        &mut self,
        l: &LandUseSteps,
        put: &mut Vec<(GridKey, Arc<Grid>)>,
    ) -> LandUseKeys {
        LandUseKeys {
            ages: l.ages().to_vec(),
            grids: self.keys.list(l.shared_grids(), put),
            density_scale: l.density_scale(),
        }
    }

    fn clear_idle_timer(&mut self) -> bool {
        let idle = self.health == Health::Ready
            && self.passes.is_empty()
            && self
                .in_flight
                .keys()
                .all(|id| self.finished.contains_key(id))
            && self.tiles.values().all(Option::is_some);
        if idle {
            self.waiting_since = None;
        }
        idle
    }

    /// Reads the worker's replies (each frame, so its state is current between regions), and
    /// replaces a worker that died.
    pub fn tick(&mut self, now_s: f64) {
        self.pump();
        if self.broken().is_some() {
            self.revive(now_s);
            return;
        }
        if self.clear_idle_timer() {
            return;
        }
        let starting = self.health == Health::Starting;
        // Count running frames, allowing a fresh window after setup, each completed job and
        // each sign of work.
        let since = *self.waiting_since.get_or_insert(now_s);
        if crate::grid_load::load_timed_out(since, now_s, self.engine_bytes.filter(|_| starting)) {
            let stage = if starting { "setup" } else { "generation" };
            self.events
                .push(super::RegionWorkerEvent::TimedOut { stage });
            self.retire(WorkerError::TimedOut(stage));
        }
    }

    /// How many grids the worker holds for the game.
    pub fn grids(&self) -> usize {
        self.keys.len()
    }

    /// For reports: whether it works and how many regions it made and gave back.
    pub fn describe(&self) -> String {
        let state = match &self.health {
            Health::Starting => "starting".to_owned(),
            Health::Ready => "ready".to_owned(),
            Health::Broken(why) => format!("broken ({why})"),
        };
        format!(
            "worker, {state}; {} restarts; {} regions made there, {} back on the main thread; \
             {} settlement tiles placed there; worker wasm memory {} MiB",
            self.restarts,
            self.made,
            self.fell_back,
            self.tiles_placed,
            self.memory >> 20
        )
    }
}

thread_local! {
    /// The game's link to its worker. The web runs every system on the one thread; natively no
    /// link is made outside tests.
    static LINK: RefCell<Option<Link>> = const { RefCell::new(None) };
    /// Why there is no link, for reports.
    static WHY_NOT: RefCell<&'static str> = const { RefCell::new("no worker") };
}

/// Makes `link` the game's link to its worker.
pub fn install(link: Link) {
    LINK.with_borrow_mut(|l| *l = Some(link));
}

/// Drops the link (tests).
pub fn uninstall() {
    LINK.with_borrow_mut(|l| *l = None);
}

/// Notes why no worker runs, for [`describe`].
pub fn set_why_not(why: &'static str) {
    WHY_NOT.with_borrow_mut(|w| *w = why);
}

/// Whether a live, unbroken worker link is currently installed on this thread.
pub fn active() -> bool {
    LINK.with_borrow(|l| l.as_ref().is_some_and(|l| l.broken().is_none()))
}

/// Reads the worker's replies, if there is one.
pub fn tick(now_s: f64) {
    LINK.with_borrow_mut(|l| {
        if let Some(l) = l.as_mut() {
            l.tick(now_s);
        }
    });
}

/// Runs the era's pass in the worker for the game ([`Link::start_pass`]); `None` without a
/// working worker.
pub fn start_pass(p: &HydroInputs) -> Option<u32> {
    LINK.with_borrow_mut(|l| l.as_mut().and_then(|l| l.start_pass(p)))
}

/// What the worker does for that pass or region ([`Link::doing`]).
pub fn doing(id: u32) -> Option<Doing> {
    LINK.with_borrow(|l| l.as_ref()?.doing(id))
}

/// The era [`start_pass`] asked for, once in ([`Link::take_era`]); an error without a worker.
pub fn take_era(id: u32) -> Option<EraBack> {
    LINK.with_borrow_mut(|l| match l.as_mut() {
        Some(l) => l.take_era(id),
        None => Some(Err(WorkerError::NoWorker)),
    })
}

/// The game no longer wants that era ([`Link::forget_era`]).
pub fn forget_era(id: u32) {
    LINK.with_borrow_mut(|l| {
        if let Some(l) = l.as_mut() {
            l.forget_era(id);
        }
    });
}

/// How many regions the worker can keep on disk: none without a worker, and none from one that
/// replaced a dead one, which may have died of the work this adds.
pub fn shelf_slots() -> usize {
    LINK.with_borrow(|l| {
        l.as_ref()
            .filter(|l| l.restarts == 0)
            .map_or(0, |l| l.shelf_slots)
    })
}

/// Whether region `id` is on the worker's disk.
pub fn is_kept(id: u32) -> bool {
    LINK.with_borrow(|l| l.as_ref().is_some_and(|l| l.kept.contains(&id)))
}

/// Region `id` need not be kept any more ([`Link::forget_kept`]).
pub fn forget_kept(id: u32) {
    LINK.with_borrow_mut(|l| {
        if let Some(l) = l.as_mut() {
            l.forget_kept(id);
        }
    });
}

/// Of the kept regions, only `ids` are still wanted.
pub fn keep_only(ids: &[u32]) {
    LINK.with_borrow_mut(|l| {
        if let Some(l) = l.as_mut() {
            let others: Vec<u32> = l
                .kept
                .iter()
                .copied()
                .filter(|id| !ids.contains(id))
                .collect();
            for id in others {
                l.forget_kept(id);
            }
        }
    });
}

/// Hands the worker a region's settlements ([`Link::settle`]); `None` without a worker that can
/// place their tiles.
pub fn settle(
    spec: &RegionSpec,
    landuse: &LandUseSteps,
    parts: impl FnOnce() -> Vec<u8>,
) -> Option<u32> {
    LINK.with_borrow_mut(|l| l.as_mut()?.settle(spec, landuse, parts))
}

/// A settlement tile asked of the worker ([`Link::ask_tile`]). Dropping it before it is in
/// cancels it there.
pub struct TileRun(u32);

impl TileRun {
    pub fn ask(settlements: u32, request: Vec<u8>) -> Option<TileRun> {
        LINK.with_borrow_mut(|l| Some(TileRun(l.as_mut()?.ask_tile(settlements, request))))
    }

    /// The tile, once it is in ([`Link::take_tile`]).
    pub fn poll(&mut self) -> Option<TileBack> {
        LINK.with_borrow_mut(|l| match l.as_mut() {
            Some(l) => l.take_tile(self.0),
            None => Some(Err(WorkerError::NoWorker)),
        })
    }
}

impl Drop for TileRun {
    fn drop(&mut self) {
        LINK.with_borrow_mut(|l| {
            if let Some(l) = l.as_mut() {
                l.forget_tile(self.0);
            }
        });
    }
}

/// Drains buffered worker domain events into Bevy messages so they log through
/// [`RegionWorkerEvent::log`].
pub(crate) fn drain_worker_events(mut events: MessageWriter<super::RegionWorkerEvent>) {
    let drained = LINK.with_borrow_mut(|l| {
        l.as_mut()
            .map(|link| std::mem::take(&mut link.events))
            .unwrap_or_default()
    });
    if !drained.is_empty() {
        events.write_batch(drained);
    }
}

/// Passes start on a page request or when a region needs a missing replica.
/// A sliced fallback on the page must not spawn another speculative copy.
#[cfg(target_arch = "wasm32")]
pub(crate) fn pump_worker(
    clock: Res<crate::clock::LoadClock>,
    events: MessageWriter<super::RegionWorkerEvent>,
) {
    tick(clock.elapsed_s);
    drain_worker_events(events);
}

/// Where regions are made this launch, for bench reports.
pub fn describe() -> String {
    if cfg!(not(target_arch = "wasm32")) {
        return "native tasks".to_owned();
    }
    LINK.with_borrow(|l| match l {
        Some(link) => link.describe(),
        None => format!("main thread ({})", WHY_NOT.with_borrow(|w| *w)),
    })
}

/// The browser's `Worker` running `region-worker.js`.
#[cfg(target_arch = "wasm32")]
mod web {
    use std::cell::RefCell;
    use std::rc::Rc;

    use wasm_bindgen::JsCast;
    use wasm_bindgen::closure::Closure;

    use super::{Incoming, Port, WorkerError};

    /// The worker script, beside the page.
    pub const WORKER_URL: &str = "region-worker.js";

    pub struct WebPort {
        worker: web_sys::Worker,
        inbox: Rc<RefCell<Vec<Incoming>>>,
        _on_message: Closure<dyn FnMut(web_sys::MessageEvent)>,
        _on_error: Closure<dyn FnMut(web_sys::ErrorEvent)>,
    }

    /// What the script itself says, beside the engine's own replies.
    fn note(data: &wasm_bindgen::JsValue) -> Incoming {
        let field = |name: &str| {
            js_sys::Reflect::get(data, &name.into())
                .ok()
                .filter(|v| !v.is_undefined())
        };
        if let Some(bytes) = field("loading").and_then(|b| b.as_f64()) {
            return Incoming::Loading(bytes as u64);
        }
        if field("working").is_some() {
            return Incoming::Working;
        }
        Incoming::Broken(WorkerError::Browser(
            field("error")
                .and_then(|e| e.as_string())
                .unwrap_or_else(|| "the worker sent something unexpected".into()),
        ))
    }

    impl WebPort {
        pub fn start() -> Result<WebPort, WorkerError> {
            let options = web_sys::WorkerOptions::new();
            options.set_type(web_sys::WorkerType::Module);
            // The page's build tag (`?v=<commit>`, index.html), so the worker loads this
            // deploy's engine files and no cached ones from another.
            let tag = js_sys::Reflect::get(&js_sys::global(), &"timeFlyBuildTag".into())
                .ok()
                .and_then(|t| t.as_string())
                .unwrap_or_default();
            let worker = web_sys::Worker::new_with_options(&format!("{WORKER_URL}{tag}"), &options)
                .map_err(|e| WorkerError::Browser(format!("{e:?}")))?;
            let inbox: Rc<RefCell<Vec<Incoming>>> = Rc::default();
            let messages = inbox.clone();
            let on_message = Closure::<dyn FnMut(_)>::new(move |event: web_sys::MessageEvent| {
                let data = event.data();
                let incoming = match data.dyn_ref::<js_sys::ArrayBuffer>() {
                    Some(buffer) => Incoming::Message(js_sys::Uint8Array::new(buffer).to_vec()),
                    None => note(&data),
                };
                messages.borrow_mut().push(incoming);
            });
            let errors = inbox.clone();
            let on_error = Closure::<dyn FnMut(_)>::new(move |event: web_sys::ErrorEvent| {
                let message = event.message();
                let why = if message.is_empty() {
                    "the worker failed to start".into()
                } else {
                    message
                };
                errors
                    .borrow_mut()
                    .push(Incoming::Broken(WorkerError::Browser(why)));
            });
            worker.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
            worker.set_onerror(Some(on_error.as_ref().unchecked_ref()));
            Ok(WebPort {
                worker,
                inbox,
                _on_message: on_message,
                _on_error: on_error,
            })
        }
    }

    impl Port for WebPort {
        fn stop(&mut self) {
            self.worker.set_onmessage(None);
            self.worker.set_onerror(None);
            self.worker.terminate();
            self.inbox.borrow_mut().clear();
        }
        fn post(&mut self, bytes: Vec<u8>) {
            let buffer = js_sys::Uint8Array::from(bytes.as_slice()).buffer();
            drop(bytes);
            let transfer = js_sys::Array::of1(&buffer);
            if let Err(e) = self.worker.post_message_with_transfer(&buffer, &transfer) {
                self.inbox
                    .borrow_mut()
                    .push(Incoming::Broken(WorkerError::Browser(format!(
                        "could not post: {e:?}"
                    ))));
            }
        }

        fn take(&mut self) -> Vec<Incoming> {
            std::mem::take(&mut *self.inbox.borrow_mut())
        }
    }
}

/// Starts the worker once the globe and the tables are in, if this launch uses one: sends it the
/// timeline, the plates and the tables.
#[cfg(target_arch = "wasm32")]
pub(crate) fn start_worker(
    mut commands: Commands,
    choice: Option<Res<WorkerChoice>>,
    globe: Option<Res<crate::data::GlobeData>>,
    plates: Option<Res<crate::data::PlateFiles>>,
    mut events: MessageWriter<super::RegionWorkerEvent>,
    mut done: Local<bool>,
) {
    if *done {
        return;
    }
    let (Some(globe), Some(plates)) = (globe, plates) else {
        return;
    };
    let Some(tables) = timefly_core::packed::installed_tables() else {
        return;
    };
    *done = true;
    commands.remove_resource::<crate::data::PlateFiles>();
    let mobile = on_mobile();
    let choice = choice.as_deref().copied().unwrap_or_default();
    let memory_gb = web_sys::window()
        .map(|w| w.navigator())
        .and_then(|n| js_sys::Reflect::get(&n, &"deviceMemory".into()).ok())
        .and_then(|gb| gb.as_f64());
    if !choice.uses_worker(mobile, memory_gb) {
        set_why_not(if choice == WorkerChoice::Off {
            "worker off: ?worker=0"
        } else {
            "phone or tablet without room for it: ?worker=1 to use the worker"
        });
        events.write(super::RegionWorkerEvent::MainThreadOnly {
            choice: format!("{choice:?}"),
            mobile,
        });
        return;
    }
    let sent = move || {
        timefly_core::packed::fetched_tables()
            .iter()
            .filter_map(|t| Some((t.path, tables.get(t.path)?)))
    };
    let start = move || {
        let mut port = web::WebPort::start()?;
        // Tables go one per message, so neither side holds a second copy of all of them at once.
        for (path, bytes) in sent() {
            port.post(timefly_worldgen::remote::table_bytes(path, bytes));
        }
        Ok(Box::new(port) as Box<dyn Port>)
    };
    let setup = timefly_worldgen::remote::setup_bytes(
        globe.timeline.frames(),
        globe.timeline.sea_level_knots(),
        &plates.footprints,
        &plates.rotations,
        std::iter::empty(),
    );
    let setup_bytes = setup.len();
    match Link::reviving(Box::new(start), setup) {
        Ok(link) => {
            events.write(super::RegionWorkerEvent::Starting {
                table_bytes: sent().map(|(_, bytes)| bytes.len()).sum(),
                setup_bytes,
            });
            install(link);
        }
        Err(error) => {
            set_why_not("the worker could not start");
            events.write(super::RegionWorkerEvent::CouldNotStart { error });
        }
    }
}

/// A region running in the worker, or on its way from its disk. Dropping it before it finishes
/// cancels it there.
pub struct WorkerRun {
    id: u32,
    spec: RegionSpec,
    finished: bool,
    /// The inputs, kept to run on the main thread if the worker can't; `None` for a region from
    /// disk.
    inputs: Option<GenInputs>,
    probe: Duration,
    started: bevy::platform::time::Instant,
}

/// What a poll of a [`WorkerRun`] gives.
pub enum WorkerPoll {
    Pending,
    Done(Box<(RegionGrid, PrepTimes)>),
    /// It is made and on the worker's disk, as asked.
    Kept,
    /// It could not be read from disk: it must be made again.
    Lost,
    /// The worker could not make it: run these inputs on the main thread (with the tile probe's
    /// time, as [`super::generate::BudgetedRun::new`] takes it).
    Fallback(Box<GenInputs>, Duration),
}

/// Sends a region to the worker, if there is one that can take it; `pass` is the era's pass
/// inputs, needed when `inputs` has a pass. Without `send` it is only made and kept, until
/// [`WorkerRun::want`].
pub fn submit(
    inputs: GenInputs,
    pass: Option<&HydroInputs>,
    probe: Duration,
    send: bool,
) -> Result<WorkerRun, Box<GenInputs>> {
    let id = LINK.with_borrow_mut(|l| l.as_mut().and_then(|l| l.submit(&inputs, pass, send)));
    match id {
        Some(id) => Ok(WorkerRun {
            id,
            spec: inputs.spec,
            finished: false,
            inputs: Some(inputs),
            probe,
            started: bevy::platform::time::Instant::now(),
        }),
        None => Err(Box::new(inputs)),
    }
}

impl WorkerRun {
    /// Region `id` with this `spec`, from the worker's disk.
    pub fn recall(id: u32, spec: RegionSpec) -> Option<WorkerRun> {
        let run = WorkerRun {
            id,
            spec,
            finished: false,
            inputs: None,
            probe: Duration::ZERO,
            started: bevy::platform::time::Instant::now(),
        };
        run.want().then_some(run)
    }

    /// The game wants this region, which was only to be kept ([`Link::want`]).
    pub fn want(&self) -> bool {
        LINK.with_borrow_mut(|l| l.as_mut().is_some_and(|l| l.want(self.id, &self.spec)))
    }

    /// What the worker keeps it on disk as, if it does ([`is_kept`]).
    pub fn id(&self) -> u32 {
        self.id
    }

    pub fn doing(&self) -> Option<Doing> {
        doing(self.id)
    }

    pub fn poll(&mut self) -> WorkerPoll {
        if let Some(worker_ms) =
            LINK.with_borrow_mut(|l| l.as_mut().and_then(|l| l.take_kept(self.id)))
        {
            self.finished = true;
            note(super::RegionWorkerEvent::RegionKept {
                worker_ms,
                wall_ms: self.started.elapsed().as_secs_f64() * 1e3,
            });
            return WorkerPoll::Kept;
        }
        let Some(outcome) = LINK.with_borrow_mut(|l| match l.as_mut() {
            Some(l) => l.poll(self.id),
            None => Some(Err(WorkerError::NoWorker)),
        }) else {
            return WorkerPoll::Pending;
        };
        self.finished = true;
        match outcome {
            Ok(made) => {
                let decoded_ms = self.started.elapsed().as_secs_f64() * 1e3;
                super::generate::warn_dropped_boulders(made.run.boulder_warning);
                if let Some(year) = made.run.city_footprints_year {
                    debug!(year, "city footprints decoded");
                }
                note(if self.inputs.is_some() {
                    super::RegionWorkerEvent::RegionGenerated {
                        worker_ms: made.worker_ms,
                        wall_ms: decoded_ms,
                        prep_ms: made.run.prep_ms,
                    }
                } else {
                    super::RegionWorkerEvent::RegionRecalled {
                        wall_ms: decoded_ms,
                    }
                });
                WorkerPoll::Done(Box::new((made.run.grid, made.run.times)))
            }
            Err(why) => {
                note(super::RegionWorkerEvent::RegionFallback { error: why });
                match self.inputs.take() {
                    Some(inputs) => WorkerPoll::Fallback(Box::new(inputs), self.probe),
                    None => {
                        forget_kept(self.id);
                        WorkerPoll::Lost
                    }
                }
            }
        }
    }
}

/// Adds to the link's events.
fn note(event: super::RegionWorkerEvent) {
    LINK.with_borrow_mut(|l| {
        if let Some(l) = l.as_mut() {
            l.events.push(event);
        }
    });
}

impl Drop for WorkerRun {
    fn drop(&mut self) {
        if !self.finished {
            let id = self.id;
            LINK.with_borrow_mut(|l| {
                if let Some(l) = l.as_mut() {
                    l.cancel(id);
                }
            });
        }
    }
}

/// Installs a link to a worker in this process (for cross-crate tests).
#[cfg(not(target_arch = "wasm32"))]
pub fn installed_tiles_placed() -> u32 {
    LINK.with_borrow(|l| l.as_ref().map_or(0, |l| l.tiles_placed))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use timefly_core::formats::{DType, GridKind};

    fn grid() -> Arc<Grid> {
        Arc::new(Grid {
            kind: GridKind::LatLon,
            dtype: DType::U8,
            channels: 1,
            width: 2,
            height: 2,
            data: vec![1, 2, 3, 4],
        })
    }

    #[test]
    fn a_grid_is_sent_once_and_dropped_with_the_game() {
        let mut keys = GridKeys::default();
        let (a, b) = (grid(), grid());
        let mut put = Vec::new();
        let ka = keys.key(&a, &mut put);
        assert_eq!(keys.key(&a, &mut put), ka);
        let kb = keys.key(&b, &mut put);
        assert_ne!(ka, kb, "equal contents, another grid");
        assert_eq!(put.len(), 2);
        assert!(keys.sweep(0).is_empty());
        // The message took the grids it sent and is gone.
        drop(put);
        drop(a);
        assert_eq!(keys.sweep(0), vec![ka]);
        assert_eq!(keys.len(), 1);
        let mut put = Vec::new();
        assert_eq!(keys.key(&b, &mut put), kb);
        assert!(put.is_empty());
    }

    #[test]
    fn grids_no_recent_submission_used_leave_the_worker_and_go_again() {
        let mut keys = GridKeys::default();
        let (a, b) = (grid(), grid());
        let mut put = Vec::new();
        let first = keys.begin();
        let ka = keys.key(&a, &mut put);
        let kb = keys.key(&b, &mut put);
        let second = keys.begin();
        assert_eq!(keys.key(&b, &mut put), kb);
        assert!(keys.sweep(first).is_empty());
        // Only `b` was used from the second submission on.
        assert_eq!(keys.sweep(second), vec![ka]);
        let mut put = Vec::new();
        keys.begin();
        let again = keys.key(&a, &mut put);
        assert_ne!(again, ka, "sent again under a new key");
        assert_eq!(put.len(), 1);
    }

    /// The worker's engine in-process: each message is taken and everything queued is run at
    /// once.
    struct EnginePort(std::rc::Rc<RefCell<(timefly_worker::Engine, Vec<Vec<u8>>)>>);

    impl Port for EnginePort {
        fn post(&mut self, bytes: Vec<u8>) {
            let mut s = self.0.borrow_mut();
            let (engine, out) = &mut *s;
            let replies = engine.receive(&bytes);
            out.extend(replies);
            let replies = engine.run_all();
            out.extend(replies);
        }
        fn take(&mut self) -> Vec<Incoming> {
            std::mem::take(&mut self.0.borrow_mut().1)
                .into_iter()
                .map(Incoming::Message)
                .collect()
        }
    }

    fn tiny_setup(pass: &HydroInputs) -> Vec<u8> {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../timefly/tests/assets/data/globe");
        let footprints = std::fs::read(root.join("plates.tfplates")).unwrap();
        let rotations = std::fs::read(root.join("rotations.tfrot")).unwrap();
        timefly_worldgen::remote::setup_bytes(
            pass.timeline.frames(),
            pass.timeline.sea_level_knots(),
            &footprints,
            &rotations,
            std::iter::empty(),
        )
    }

    #[test]
    fn the_worker_makes_the_regions_the_main_thread_would() {
        use timefly_core::geo::{geo_to_render, latlon_to_geo};
        use timefly_core::hydrology::LatticeSizes;
        use timefly_core::region::grid::RegionSpec;
        use timefly_worldgen::pass::run_pass;
        use timefly_worldgen::run::{WEB_PREP_STEP, run_region};

        let pass = crate::hydro::job::tests::tiny_inputs(
            0.0,
            LatticeSizes {
                recent_n: 16,
                deep_n: 8,
            },
        );
        let hydro =
            Arc::new(bevy::tasks::block_on(run_pass(Arc::new(pass.clone()), &mut ())).unwrap());
        let region = |lat: f64, lon: f64| GenInputs {
            spec: RegionSpec {
                center: geo_to_render(latlon_to_geo(lat, lon)),
                snapshot: YearsBp(0.0),
                seed: 11,
                inner_res: 33,
                apron_res: 17,
                sea_level_anomaly_m: 0.0,
            },
            timeline: pass.timeline.clone(),
            crust: pass.crust.clone(),
            tiles: pass.tiles.clone(),
            frames: pass.frames.clone(),
            fallback: true,
            hydro: Some(hydro.clone()),
            climate: None,
            landuse: None,
        };
        let state = std::rc::Rc::new(RefCell::new((timefly_worker::Engine::new(), Vec::new())));
        let mut link = Link::new(Box::new(EnginePort(state.clone())), tiny_setup(&pass));
        // The first region requests a replica. The second reuses it.
        for (lat, lon) in [(45.0, 7.0), (45.2, 7.4)] {
            let inputs = region(lat, lon);
            let expected =
                bevy::tasks::block_on(run_region(inputs.clone(), WEB_PREP_STEP, &mut (), || 0.0))
                    .unwrap();
            let id = link
                .submit(&inputs, Some(&pass), true)
                .expect("the worker takes it");
            let made = link.poll(id).expect("finished in-process").unwrap();
            assert_eq!(made.run.grid.to_bytes(), expected.grid.to_bytes());
            assert_eq!(made.run.times.grid_bytes, expected.times.grid_bytes);
        }
        // EnginePort has queued the completed grid, but the page hasn't pumped it yet.
        for _ in 0..2 {
            let id = link.submit(&region(45.0, 7.0), Some(&pass), true).unwrap();
            link.cancel(id);
            // Even an unreadable body is irrelevant once its ID is retired.
            state.borrow_mut().1.last_mut().unwrap().pop();
            link.tick(0.);
            assert!(link.broken().is_none());
            assert!(link.finished.is_empty() && link.in_flight.is_empty());
        }
        // The era's pass and its grids went once, for both regions.
        {
            let engine = &state.borrow().0;
            assert_eq!(engine.eras(), vec![YearsBp(0.0)]);
            assert_eq!(engine.grids(), link.grids());
        }
        assert!(
            link.describe().contains("2 regions made there, 0 back"),
            "{}",
            link.describe()
        );

        // A region without its era's pass inputs stays with the game.
        assert!(link.submit(&region(45.0, 7.0), None, true).is_none());
    }

    type InProcess = std::rc::Rc<RefCell<(timefly_worker::Engine, Vec<Vec<u8>>)>>;

    /// A link to an engine with room on its disk for `slots` regions, and a region for it.
    fn keeping_link(slots: usize) -> (Link, InProcess, GenInputs) {
        let pass = crate::hydro::job::tests::tiny_inputs(
            0.,
            timefly_core::hydrology::LatticeSizes {
                recent_n: 16,
                deep_n: 8,
            },
        );
        let state: InProcess =
            std::rc::Rc::new(RefCell::new((timefly_worker::Engine::new(), Vec::new())));
        let mut link = Link::new(Box::new(EnginePort(state.clone())), tiny_setup(&pass));
        if slots > 0 {
            let (engine, out) = &mut *state.borrow_mut();
            out.push(engine.open_shelf(Box::new(timefly_worker::MemoryDisk::new(slots))));
        }
        link.tick(0.);
        assert_eq!(link.shelf_slots, slots);
        let mut inputs = tiny_region();
        inputs.timeline = pass.timeline.clone();
        inputs.crust = pass.crust.clone();
        (link, state, inputs)
    }

    #[test]
    fn a_region_only_kept_comes_when_it_is_wanted_as_often_as_it_is() {
        let (mut link, _, inputs) = keeping_link(2);
        let sent = link.submit(&inputs, None, true).unwrap();
        let expected = link.poll(sent).unwrap().unwrap().run.grid.to_bytes();
        assert!(link.kept.contains(&sent), "one that is sent is kept too");
        assert_eq!(link.take_kept(sent), None);

        let id = link.submit(&inputs, None, false).unwrap();
        assert!(link.take_kept(id).is_some());
        assert_eq!(link.take_kept(id), None, "said once");
        assert!(link.in_flight.is_empty() && link.finished.is_empty());
        for _ in 0..2 {
            assert!(link.want(id, &inputs.spec));
            let back = link.poll(id).unwrap().unwrap();
            assert_eq!(back.run.grid.to_bytes(), expected);
        }
        // It can place that region's settlements again.
        assert_eq!(link.regions.back(), Some(&(inputs.spec, id)));

        link.forget_kept(id);
        assert!(!link.want(id, &inputs.spec));
        assert!(link.want(sent, &inputs.spec));
    }

    #[test]
    fn a_region_wanted_before_it_is_made_is_sent_when_it_is() {
        let (mut link, state, inputs) = keeping_link(2);
        // Wanted as word that it is kept is on its way.
        let id = link.submit(&inputs, None, false).unwrap();
        assert!(link.want(id, &inputs.spec));
        assert_eq!(link.take_kept(id), None);
        assert!(link.poll(id).unwrap().is_ok());
        assert!(link.kept.contains(&id));

        // Wanted while the engine is at it.
        let (engine, _) = &mut *state.borrow_mut();
        let generate = ToWorker::Generate(GenerateRequest {
            id: 90,
            spec: inputs.spec,
            prep_step: WORKER_PREP_STEP,
            tiles: Vec::new(),
            overview: None,
            frames: Vec::new(),
            fallback: true,
            pass_id: None,
            climate: None,
            landuse: None,
            keep: true,
            send: false,
        });
        assert!(engine.receive(&generate.to_bytes()).is_empty());
        assert!(
            engine
                .receive(&ToWorker::Want { id: 90 }.to_bytes())
                .is_empty()
        );
        let last = engine.run_all().pop().unwrap();
        // This one lacks its frames, so it is an error that is sent, not silence.
        assert!(matches!(
            FromWorker::from_bytes(&last).unwrap(),
            FromWorker::Failed { id: 90, .. } | FromWorker::Done { id: 90, .. }
        ));
    }

    #[test]
    fn a_region_that_cannot_be_kept_or_read_back_is_an_error() {
        // No disk, and so nothing to keep it for.
        let (mut link, _, inputs) = keeping_link(0);
        let id = link.submit(&inputs, None, false).unwrap();
        assert!(link.poll(id).unwrap().is_err());
        // Gone from the disk behind the game's back.
        let (mut link, state, inputs) = keeping_link(1);
        let id = link.submit(&inputs, None, false).unwrap();
        assert!(link.take_kept(id).is_some());
        let forget = ToWorker::Forget { id }.to_bytes();
        assert!(state.borrow_mut().0.receive(&forget).is_empty());
        assert!(link.want(id, &inputs.spec));
        assert!(link.poll(id).unwrap().is_err());
        assert!(link.broken().is_none());
    }

    #[test]
    fn a_region_cancelled_as_it_is_kept_does_not_stay_on_disk() {
        let (mut link, state, inputs) = keeping_link(1);
        let id = link.submit(&inputs, None, false).unwrap();
        link.cancel(id);
        link.tick(0.);
        assert!(link.kept.is_empty());
        // The one slot is free again.
        let id = link.submit(&inputs, None, false).unwrap();
        assert!(link.take_kept(id).is_some());
        // A dead worker's disk is gone with it.
        link.retire(WorkerError::Browser("gone".into()));
        assert!(!link.want(id, &inputs.spec));
        assert_eq!((link.shelf_slots, link.kept.len()), (0, 0));
        drop(state);
    }

    #[test]
    fn the_worker_runs_the_era_for_the_page_and_its_regions() {
        use timefly_core::hydrology::{EraHydrology, LatticeSizes};
        use timefly_worldgen::pass::run_pass;

        let pass = crate::hydro::job::tests::tiny_inputs(
            0.0,
            LatticeSizes {
                recent_n: 16,
                deep_n: 8,
            },
        );
        let expected = bevy::tasks::block_on(run_pass(Arc::new(pass.clone()), &mut ())).unwrap();
        // The era's bytes read back as the era.
        let back = EraHydrology::from_bytes(&expected.to_bytes()).unwrap();
        assert_eq!(back, expected);
        assert!(EraHydrology::from_bytes(&expected.to_bytes()[1..]).is_err());

        let state = std::rc::Rc::new(RefCell::new((timefly_worker::Engine::new(), Vec::new())));
        let mut link = Link::new(Box::new(EnginePort(state.clone())), tiny_setup(&pass));
        let id = link.start_pass(&pass).unwrap();
        let (era, ms) = link.take_era(id).expect("in-process").unwrap();
        assert_eq!(*era, expected);
        assert!(ms >= 0.0);
        // Taken once; the worker keeps its own copy for the era's regions, so the page's
        // running inputs start no second pass there.
        assert!(link.take_era(id).unwrap().is_err());
        assert_eq!(state.borrow().0.eras(), vec![YearsBp(0.0)]);
        let mut region = tiny_region();
        region.hydro = Some(era);
        let id = link.submit(&region, Some(&pass), true).unwrap();
        assert!(link.poll(id).unwrap().is_ok());
        assert_eq!(state.borrow().0.finished(), 2, "one pass and one region");

        // A pass the site ships is opened there, for the page and the era's regions. The page
        // keeps its inputs without the file.
        let shipped = crate::hydro::job::tests::as_shipped(expected);
        let ready = Some(crate::hydro::job::tests::shipped_file(&shipped));
        let pass = HydroInputs { ready, ..pass };
        let id = link.start_pass(&pass).unwrap();
        let (era, _) = link.take_era(id).expect("in-process").unwrap();
        assert_eq!(*era, shipped);
        region.hydro = Some(era);
        let read = HydroInputs {
            ready: None,
            ..pass
        };
        let id = link.submit(&region, Some(&read), true).unwrap();
        assert!(link.poll(id).unwrap().is_ok());
        assert_eq!(
            state.borrow().0.finished(),
            4,
            "one pass and one region more"
        );
    }

    /// The engine a slice at a time, as in the browser, each slice one step of its work.
    struct SlicedPort(timefly_worker::Engine);

    impl Port for SlicedPort {
        fn post(&mut self, bytes: Vec<u8>) {
            let _ = self.0.receive(&bytes);
        }
        fn take(&mut self) -> Vec<Incoming> {
            let ticks = std::cell::Cell::new(0.0);
            let clock = || ticks.replace(ticks.get() + 1.0);
            let replies = self.0.run_for(2.0, &clock);
            replies.into_iter().map(Incoming::Message).collect()
        }
    }

    #[test]
    fn the_worker_says_what_it_is_at_for_the_pass_and_region_that_wait() {
        use timefly_core::work::Step;

        let pass = crate::hydro::job::tests::tiny_inputs(
            0.0,
            timefly_core::hydrology::LatticeSizes {
                recent_n: 16,
                deep_n: 8,
            },
        );
        let port = SlicedPort(timefly_worker::Engine::new());
        let mut link = Link::new(Box::new(port), tiny_setup(&pass));
        let steps = |said: &[Doing]| {
            assert!(said.is_sorted(), "{said:?}");
            let mut steps: Vec<_> = said.iter().map(|d| d.step).collect();
            steps.dedup();
            steps
        };

        let id = link.start_pass(&pass).unwrap();
        assert_eq!(link.doing(id), None);
        let mut said = Vec::new();
        let era = loop {
            if let Some(era) = link.take_era(id) {
                break era.unwrap().0;
            }
            said.extend(link.doing(id));
            assert_eq!(link.doing(id + 1), None, "another run's");
        };
        let pass_steps = steps(&said);
        // So small a pass is through in a slice or two, which one to say so is up to the clock.
        assert!(!pass_steps.is_empty());
        assert!(
            pass_steps.iter().all(|s| *s <= Step::LakeBeds),
            "{pass_steps:?}"
        );

        let mut region = tiny_region();
        region.hydro = Some(era);
        let id = link.submit(&region, Some(&pass), true).unwrap();
        said.clear();
        while link.poll(id).is_none() {
            said.extend(link.doing(id));
        }
        let region_steps = steps(&said);
        assert_eq!(region_steps.first(), Some(&Step::Hills));
        assert!(region_steps.contains(&Step::Ground), "{region_steps:?}");
    }

    #[test]
    fn contradictory_worker_replies_return_the_original_inputs() {
        let pass = crate::hydro::job::tests::tiny_inputs(
            0.,
            timefly_core::hydrology::LatticeSizes {
                recent_n: 16,
                deep_n: 8,
            },
        );
        let state = std::rc::Rc::new(RefCell::new((timefly_worker::Engine::new(), Vec::new())));
        let mut link = Link::new(Box::new(EnginePort(state.clone())), tiny_setup(&pass));
        let mut inputs = tiny_region();
        // Use the same fixture globe on the two sides.
        inputs.timeline = pass.timeline.clone();
        inputs.crust = pass.crust.clone();
        let id = link.submit(&inputs, None, true).unwrap();
        let bytes = state.borrow_mut().1.pop().unwrap();
        let mut done = FromWorker::from_bytes(&bytes).unwrap();
        let FromWorker::Done { run, .. } = &mut done else {
            panic!("expected a grid")
        };
        run.grid.spec.seed += 1;
        state.borrow_mut().1.push(done.to_bytes());
        assert!(link.poll(id).unwrap().is_err());
        assert_eq!(link.fell_back, 1);

        for conflict in [false, true] {
            let state = std::rc::Rc::new(RefCell::new((timefly_worker::Engine::new(), Vec::new())));
            let mut link = Link::new(Box::new(EnginePort(state.clone())), tiny_setup(&pass));
            let id = link.start_pass(&pass).unwrap();
            let bytes = state.borrow_mut().1.pop().unwrap();
            let mut reply = FromWorker::from_bytes(&bytes).unwrap();
            let FromWorker::PassDone {
                age, era, error, ..
            } = &mut reply
            else {
                panic!("expected an era")
            };
            if conflict {
                *error = Some("failed".into());
            } else {
                *age = YearsBp(100.);
                Arc::make_mut(era.as_mut().unwrap()).age = *age;
            }
            state.borrow_mut().1.push(reply.to_bytes());
            assert!(link.take_era(id).unwrap().is_err());
            assert!(link.awaiting.is_empty());
        }
    }

    #[test]
    fn cancelled_replicas_do_not_queue_behind_each_other() {
        // Do not drain the engine until the requests have been superseded.
        struct Queued(std::rc::Rc<RefCell<timefly_worker::Engine>>);
        impl Port for Queued {
            fn post(&mut self, bytes: Vec<u8>) {
                self.0.borrow_mut().receive(&bytes);
            }
            fn take(&mut self) -> Vec<Incoming> {
                vec![]
            }
        }
        let sizes = timefly_core::hydrology::LatticeSizes {
            recent_n: 16,
            deep_n: 8,
        };
        let first = crate::hydro::job::tests::tiny_inputs(0., sizes);
        let second = crate::hydro::job::tests::tiny_inputs(21000., sizes);
        let engine = std::rc::Rc::new(RefCell::new(timefly_worker::Engine::new()));
        let mut link = Link::new(Box::new(Queued(engine.clone())), tiny_setup(&first));
        let mut region = tiny_region();
        for pass in [&first, &second, &first] {
            region.spec.snapshot = pass.age;
            region.hydro = Some(Arc::new(
                bevy::tasks::block_on(timefly_worldgen::pass::run_pass(
                    Arc::new(pass.clone()),
                    &mut (),
                ))
                .unwrap(),
            ));
            let a = link.submit(&region, Some(pass), true).unwrap();
            let b = link.submit(&region, Some(pass), true).unwrap();
            link.cancel(a);
            assert_eq!(link.passes.len(), 1);
            assert!(engine.borrow().busy());
            link.cancel(b);
            assert!(link.passes.is_empty() && link.pass.is_none());
            assert!(!engine.borrow().busy());
        }
        let page = link.start_pass(&first).unwrap();
        let id = link.submit(&region, Some(&first), true).unwrap();
        link.forget_era(page);
        assert!(link.passes.contains_key(&page));
        link.cancel(id);
        assert!(!engine.borrow().busy());
    }

    #[test]
    fn a_late_pass_cannot_satisfy_a_new_visit_to_the_same_age() {
        let pass = crate::hydro::job::tests::tiny_inputs(
            0.,
            timefly_core::hydrology::LatticeSizes {
                recent_n: 16,
                deep_n: 8,
            },
        );
        let mut partial = pass.clone();
        partial.tiles = timefly_core::region::tiles::TileSet::new();
        let state = std::rc::Rc::new(RefCell::new((timefly_worker::Engine::new(), Vec::new())));
        let mut link = Link::new(Box::new(EnginePort(state.clone())), tiny_setup(&pass));
        let old = link.start_pass(&partial).unwrap();
        let delayed = std::mem::take(&mut state.borrow_mut().1);
        link.forget_era(old);
        let new = link.start_pass(&pass).unwrap();
        assert_ne!(new, old);
        let correct = std::mem::replace(&mut state.borrow_mut().1, delayed);
        assert!(link.take_era(new).is_none());
        assert!(link.passes.contains_key(&new));
        state.borrow_mut().1 = correct;
        let (era, _) = link.take_era(new).unwrap().unwrap();
        let expected =
            bevy::tasks::block_on(timefly_worldgen::pass::run_pass(Arc::new(pass), &mut ()))
                .unwrap();
        assert_eq!(*era, expected);
    }

    #[test]
    fn a_broken_worker_hands_the_era_back_to_the_page() {
        use timefly_core::hydrology::LatticeSizes;

        struct Dead;
        impl Port for Dead {
            fn post(&mut self, _: Vec<u8>) {}
            fn take(&mut self) -> Vec<Incoming> {
                vec![Incoming::Broken(WorkerError::Browser("gone".into()))]
            }
        }
        let pass = crate::hydro::job::tests::tiny_inputs(
            0.0,
            LatticeSizes {
                recent_n: 16,
                deep_n: 8,
            },
        );
        let mut link = Link::new(Box::new(Dead), Vec::new());
        assert!(link.start_pass(&pass).is_none(), "broken before it starts");

        struct Later(u32);
        impl Port for Later {
            fn post(&mut self, _: Vec<u8>) {}
            fn take(&mut self) -> Vec<Incoming> {
                self.0 += 1;
                if self.0 > 1 {
                    vec![Incoming::Broken(WorkerError::Browser("gone".into()))]
                } else {
                    Vec::new()
                }
            }
        }
        let mut link = Link::new(Box::new(Later(0)), Vec::new());
        let id = link.start_pass(&pass).unwrap();
        assert_eq!(
            link.take_era(id).map(|r| r.map(|_| ())),
            Some(Err(WorkerError::Browser("gone".into())))
        );
    }

    /// Replies queued one batch per `take`.
    struct Script(std::collections::VecDeque<Vec<Incoming>>);
    impl Port for Script {
        fn post(&mut self, _: Vec<u8>) {}
        fn take(&mut self) -> Vec<Incoming> {
            self.0.pop_front().unwrap_or_default()
        }
    }

    fn scripted(batches: Vec<Vec<FromWorker>>) -> Link {
        let batches = batches
            .into_iter()
            .map(|b| b.iter().map(|m| Incoming::Message(m.to_bytes())).collect())
            .collect();
        Link::new(Box::new(Script(batches)), Vec::new())
    }

    fn memory(bytes: u64) -> FromWorker {
        FromWorker::Memory {
            bytes,
            live: bytes / 2,
            peak: bytes,
            after: "a region".into(),
        }
    }

    /// Memory reports keep the largest, a failure for no region in flight and a second
    /// `Ready` change nothing, and a failed setup retires the link with the worker's reason.
    #[test]
    fn link_replies_update_its_state_or_retire_it() {
        let mut link = scripted(vec![
            vec![
                memory(64 << 20),
                memory(32 << 20),
                FromWorker::Failed {
                    id: 9,
                    error: "no grid".into(),
                },
                FromWorker::Ready,
            ],
            vec![FromWorker::Ready],
            vec![FromWorker::SetupFailed("no tables".into()), memory(1 << 40)],
        ]);
        link.pump();
        assert_eq!(link.memory, 64 << 20);
        assert!(link.finished.is_empty());
        assert!(link.health == Health::Ready);
        link.pump();
        assert!(link.health == Health::Ready && link.broken().is_none());
        link.pump();
        assert_eq!(
            link.broken(),
            Some(&WorkerError::Reported("no tables".into()))
        );
        assert_eq!(link.memory, 64 << 20, "nothing read after it retired");
        // A retired link reads nothing more.
        link.pump();
        assert_eq!(
            link.broken(),
            Some(&WorkerError::Reported("no tables".into()))
        );
    }

    #[test]
    fn an_unreadable_reply_retires_the_link() {
        let mut link = Link::new(
            Box::new(Script(
                vec![vec![Incoming::Message(vec![0xff, 0, 1])]].into(),
            )),
            Vec::new(),
        );
        link.pump();
        assert!(matches!(link.broken(), Some(WorkerError::Unreadable(_))));
    }

    /// A reply to a pass no one sent, or a region no one awaits, is ignored.
    #[test]
    fn replies_to_unknown_work_are_ignored() {
        let mut link = scripted(Vec::new());
        assert_eq!(link.pass_done(7, YearsBp(0.0), None, 1.0, None), Ok(()));
        assert!(link.awaiting.is_empty() && link.broken().is_none());
    }

    #[test]
    fn a_pass_reply_without_its_era_is_an_error() {
        assert_eq!(
            era_outcome(None, Some(WorkerError::Reported("no frames".into())), 3.0).map(|_| ()),
            Err(WorkerError::Reported("no frames".into()))
        );
        assert_eq!(
            era_outcome(None, None, 3.0).map(|_| ()),
            Err(WorkerError::NoEra)
        );
    }

    /// Writes the messages of [`the_worker_makes_the_regions_the_main_thread_would`]'s first
    /// region, with the real tables, to `TF_WORKER_DUMP` (`00-setup.bin`, …), and the region's
    /// bytes as made here (`expected.bin`), so the wasm build can be checked against them.
    #[test]
    #[ignore = "writes files for a wasm check"]
    fn dump_messages_for_the_wasm_worker() {
        use timefly_core::geo::{geo_to_render, latlon_to_geo};
        use timefly_core::hydrology::LatticeSizes;
        use timefly_core::region::grid::RegionSpec;
        use timefly_worldgen::pass::run_pass;
        use timefly_worldgen::run::{WEB_PREP_STEP, run_region};

        struct Recorder(std::rc::Rc<RefCell<Vec<Vec<u8>>>>);
        impl Port for Recorder {
            fn post(&mut self, bytes: Vec<u8>) {
                self.0.borrow_mut().push(bytes);
            }
            fn take(&mut self) -> Vec<Incoming> {
                Vec::new()
            }
        }
        let dir = std::path::PathBuf::from(std::env::var("TF_WORKER_DUMP").unwrap());
        let pass = crate::hydro::job::tests::tiny_inputs(
            0.0,
            LatticeSizes {
                recent_n: 16,
                deep_n: 8,
            },
        );
        let hydro =
            Arc::new(bevy::tasks::block_on(run_pass(Arc::new(pass.clone()), &mut ())).unwrap());
        let inputs = GenInputs {
            spec: RegionSpec {
                center: geo_to_render(latlon_to_geo(45.0, 7.0)),
                snapshot: YearsBp(0.0),
                seed: 11,
                inner_res: 33,
                apron_res: 17,
                sea_level_anomaly_m: 0.0,
            },
            timeline: pass.timeline.clone(),
            crust: pass.crust.clone(),
            tiles: pass.tiles.clone(),
            frames: pass.frames.clone(),
            fallback: true,
            hydro: Some(hydro),
            climate: None,
            landuse: None,
        };
        let expected =
            bevy::tasks::block_on(run_region(inputs.clone(), WEB_PREP_STEP, &mut (), || 0.0))
                .unwrap();
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let globe = root.join("../timefly/tests/assets/data/globe");
        let tables: Vec<(&str, Vec<u8>)> = timefly_core::packed::fetched_tables()
            .iter()
            .map(|t| {
                (
                    t.path,
                    std::fs::read(root.join("../../data").join(t.path)).unwrap(),
                )
            })
            .collect();
        let setup = timefly_worldgen::remote::setup_bytes(
            pass.timeline.frames(),
            pass.timeline.sea_level_knots(),
            &std::fs::read(globe.join("plates.tfplates")).unwrap(),
            &std::fs::read(globe.join("rotations.tfrot")).unwrap(),
            tables.iter().map(|(p, b)| (*p, b.as_slice())),
        );
        let sent = std::rc::Rc::new(RefCell::new(Vec::new()));
        let mut link = Link::new(Box::new(Recorder(sent.clone())), setup);
        link.submit(&inputs, Some(&pass), true).unwrap();
        std::fs::create_dir_all(&dir).unwrap();
        for (i, bytes) in sent.borrow().iter().enumerate() {
            std::fs::write(dir.join(format!("{i:02}.bin")), bytes).unwrap();
        }
        std::fs::write(dir.join("expected.bin"), expected.grid.to_bytes()).unwrap();
    }

    fn tiny_region() -> GenInputs {
        let pass = crate::hydro::job::tests::tiny_inputs(
            0.0,
            timefly_core::hydrology::LatticeSizes {
                recent_n: 16,
                deep_n: 8,
            },
        );
        GenInputs {
            spec: timefly_core::region::grid::RegionSpec {
                center: timefly_core::geo::geo_to_render(timefly_core::geo::latlon_to_geo(
                    45.0, 7.0,
                )),
                snapshot: YearsBp(0.0),
                seed: 1,
                inner_res: 33,
                apron_res: 17,
                sea_level_anomaly_m: 0.0,
            },
            timeline: pass.timeline.clone(),
            crust: pass.crust.clone(),
            tiles: pass.tiles.clone(),
            frames: pass.frames.clone(),
            fallback: true,
            hydro: None,
            climate: None,
            landuse: None,
        }
    }

    /// What the last worker started by [`mortal`]'s link was posted, and what it says next.
    #[derive(Default)]
    struct Worker {
        started: u32,
        refuses: bool,
        posted: Vec<Vec<u8>>,
        says: Vec<Incoming>,
    }

    impl Port for std::rc::Rc<RefCell<Worker>> {
        fn post(&mut self, bytes: Vec<u8>) {
            self.borrow_mut().posted.push(bytes);
        }
        fn take(&mut self) -> Vec<Incoming> {
            std::mem::take(&mut self.borrow_mut().says)
        }
    }

    fn ready() -> Incoming {
        Incoming::Message(FromWorker::Ready.to_bytes())
    }

    fn died() -> Incoming {
        Incoming::Broken(WorkerError::Browser("out of memory".into()))
    }

    /// A link that starts another worker when one dies.
    fn mortal() -> (Link, std::rc::Rc<RefCell<Worker>>) {
        let worker = std::rc::Rc::new(RefCell::new(Worker::default()));
        let next = worker.clone();
        let start = move || {
            let mut w = next.borrow_mut();
            if w.refuses {
                return Err(WorkerError::Browser("could not start".into()));
            }
            w.started += 1;
            w.posted.clear();
            w.says.clear();
            drop(w);
            Ok(Box::new(next.clone()) as Box<dyn Port>)
        };
        let link = Link::reviving(Box::new(start), b"setup".to_vec()).unwrap();
        (link, worker)
    }

    #[test]
    fn a_dead_worker_is_replaced_and_its_work_goes_back_to_the_page() {
        let (mut link, worker) = mortal();
        let inputs = tiny_region();
        let lost = link
            .submit(&inputs, None, true)
            .expect("the first start takes work");
        worker.borrow_mut().says = vec![ready()];
        link.tick(0.);
        let tile = link.ask_tile(1, vec![]);
        worker.borrow_mut().says = vec![died()];
        link.tick(10.);
        link.tick(11.9);
        assert_eq!(worker.borrow().started, 1, "not at once");
        link.tick(12.);
        assert_eq!((worker.borrow().started, link.restarts), (2, 1));
        assert_eq!(worker.borrow().posted, [b"setup".to_vec()]);
        // The page has not looked since: it still learns that the work is lost.
        assert!(link.poll(lost).unwrap().is_err());
        assert!(link.take_tile(tile).unwrap().is_err());
        assert!(
            link.submit(&inputs, None, true).is_none(),
            "the page won't wait"
        );
        let stale = link.ask_tile(1, vec![]);
        assert!(link.take_tile(stale).unwrap().is_err());
        worker.borrow_mut().says = vec![ready()];
        link.tick(13.);
        let id = link.submit(&inputs, None, true).expect("ready again");
        assert!(id > lost, "a late reply to the old id fits nothing");
        let sent = &worker.borrow().posted;
        assert!(
            sent.len() > 2,
            "the setup, every grid the dead worker held, and the region"
        );
    }

    #[test]
    fn workers_that_keep_dying_are_replaced_ever_later_and_then_left() {
        let (mut link, worker) = mortal();
        let mut now = 0.;
        for (n, wait) in crate::asset_retry::PATIENT_DELAYS_S.iter().enumerate() {
            worker.borrow_mut().says = vec![ready(), died()];
            link.tick(now);
            link.tick(now + wait - 0.1);
            assert_eq!(worker.borrow().started as usize, n + 1);
            now += wait;
            // One that can't even start counts as dead.
            worker.borrow_mut().refuses = n == 1;
            link.tick(now);
            if n == 1 {
                worker.borrow_mut().refuses = false;
                worker.borrow_mut().started += 1;
            }
        }
        let started = worker.borrow().started;
        worker.borrow_mut().says = vec![died()];
        link.tick(now);
        link.tick(now + 1e6);
        assert_eq!(worker.borrow().started, started);
        assert!(link.broken().is_some());
        assert!(matches!(
            link.events.last(),
            Some(crate::region::RegionWorkerEvent::GaveUp { .. })
        ));
    }

    #[test]
    fn a_worker_that_did_some_work_has_all_its_replacements_again() {
        let (mut link, worker) = mortal();
        let mut now = 0.;
        for _ in 0..2 * crate::asset_retry::PATIENT_DELAYS_S.len() {
            worker.borrow_mut().says = vec![ready()];
            link.tick(now);
            link.proved();
            worker.borrow_mut().says = vec![died()];
            link.tick(now);
            now += crate::asset_retry::PATIENT_DELAYS_S[0];
            link.tick(now);
            assert!(link.broken().is_none());
        }
    }

    #[test]
    fn a_worker_from_another_build_is_not_started_again() {
        for says in [
            Incoming::Message(FromWorker::SetupFailed("no tables".into()).to_bytes()),
            Incoming::Message(vec![0xff, 0, 1]),
        ] {
            let (mut link, worker) = mortal();
            worker.borrow_mut().says = vec![says];
            link.tick(0.);
            link.tick(1e6);
            assert_eq!(worker.borrow().started, 1);
        }
    }

    #[test]
    fn a_worker_that_hangs_over_a_tile_is_noticed() {
        let mut link = Link::new(Box::new(Silent(true)), Vec::new());
        link.tick(0.);
        let tile = link.ask_tile(1, vec![]);
        link.tick(1.);
        link.tick(1. + crate::grid_load::LOAD_TIMEOUT_S);
        assert_eq!(
            link.take_tile(tile),
            Some(Err(WorkerError::TimedOut("generation")))
        );
        let mut link = Link::new(Box::new(Silent(true)), Vec::new());
        link.tick(0.);
        let tile = link.ask_tile(1, vec![]);
        link.tick(1.);
        link.forget_tile(tile);
        link.tick(1e6);
        assert!(link.broken().is_none(), "nothing asked for, nothing late");
    }

    struct Silent(bool);
    impl Port for Silent {
        fn post(&mut self, _: Vec<u8>) {}
        fn take(&mut self) -> Vec<Incoming> {
            if std::mem::take(&mut self.0) {
                vec![Incoming::Message(FromWorker::Ready.to_bytes())]
            } else {
                Vec::new()
            }
        }
    }
    #[test]
    fn a_replacement_can_finish_after_the_cancelled_deadline() {
        let pass = crate::hydro::job::tests::tiny_inputs(
            0.,
            timefly_core::hydrology::LatticeSizes {
                recent_n: 16,
                deep_n: 8,
            },
        );
        let state = std::rc::Rc::new(RefCell::new((timefly_worker::Engine::new(), Vec::new())));
        let mut link = Link::new(Box::new(EnginePort(state.clone())), tiny_setup(&pass));
        let inputs = tiny_region();
        let timeout = crate::grid_load::LOAD_TIMEOUT_S;
        let first = link.submit(&inputs, None, true).unwrap();
        let late = std::mem::take(&mut state.borrow_mut().1);
        link.tick(0.);
        link.tick(timeout - 0.1);
        link.cancel(first);
        let next = link.submit(&inputs, None, true).unwrap();
        // Let the cancelled reply arrive first. The replacement still has its own window.
        let replacement = std::mem::replace(&mut state.borrow_mut().1, late);
        link.tick(timeout + 0.1);
        assert!(link.poll(next).is_none());
        state.borrow_mut().1 = replacement;
        link.tick(1.5 * timeout);
        assert!(link.poll(next).unwrap().is_ok());
        assert_eq!((link.made, link.fell_back), (1, 0));
    }

    #[test]
    fn cancelling_the_last_job_resets_only_the_work_deadline() {
        let inputs = tiny_region();
        let timeout = crate::grid_load::LOAD_TIMEOUT_S;
        let mut link = Link::new(Box::new(Silent(true)), vec![]);
        let first = link.submit(&inputs, None, true).unwrap();
        link.tick(0.);
        link.tick(timeout - 0.1);
        link.cancel(first);
        let next = link.submit(&inputs, None, true).unwrap();
        link.tick(timeout);
        assert!(link.poll(next).is_none());
        let other = link.submit(&inputs, None, true).unwrap();
        link.cancel(other);
        link.tick(2. * timeout);
        assert!(link.poll(next).unwrap().is_err());

        let mut link = Link::new(Box::new(Silent(false)), vec![]);
        link.tick(0.);
        let first = link.submit(&inputs, None, true).unwrap();
        link.cancel(first);
        link.tick(timeout);
        assert!(link.broken().is_some());
    }

    /// A slow job that says it is working, and a big engine still downloading, are given time;
    /// silence is not.
    #[test]
    fn signs_of_work_keep_a_slow_worker() {
        struct Says(std::rc::Rc<RefCell<Vec<Incoming>>>);
        impl Port for Says {
            fn post(&mut self, _: Vec<u8>) {}
            fn take(&mut self) -> Vec<Incoming> {
                std::mem::take(&mut *self.0.borrow_mut())
            }
        }
        let timeout = crate::grid_load::LOAD_TIMEOUT_S;
        let said = std::rc::Rc::new(RefCell::new(Vec::new()));
        let mut link = Link::new(Box::new(Says(said.clone())), vec![]);
        let bytes = (3. * timeout * crate::grid_load::MIN_LOAD_RATE_BYTES_PER_S) as u64;
        said.borrow_mut().push(Incoming::Loading(bytes));
        link.tick(0.);
        link.tick(2. * timeout);
        assert!(link.broken().is_none(), "the engine is still downloading");
        said.borrow_mut()
            .push(Incoming::Message(FromWorker::Ready.to_bytes()));
        link.tick(2.5 * timeout);
        let id = link.submit(&tiny_region(), None, true).unwrap();
        for k in 0..50 {
            said.borrow_mut().push(Incoming::Working);
            link.tick(3. * timeout + f64::from(k));
        }
        assert!(link.poll(id).is_none(), "slow, but working");
        link.tick(3. * timeout + 49. + timeout);
        assert!(
            link.poll(id).unwrap().is_err(),
            "silent for the whole limit"
        );
    }

    #[test]
    fn silent_setup_and_silent_work_fall_back_but_idle_time_is_free() {
        for ready in [false, true] {
            let mut link = Link::new(Box::new(Silent(ready)), vec![]);
            if ready {
                link.tick(0.);
                link.tick(1000.);
                assert!(link.broken().is_none());
            }
            install(link);
            let inputs = tiny_region();
            let spec = inputs.spec;
            let probe = Duration::from_millis(2);
            let Ok(mut job) = submit(inputs, None, probe, true) else {
                panic!("silent worker should accept the job")
            };
            tick(1001.);
            assert!(matches!(job.poll(), WorkerPoll::Pending));
            tick(1002. + crate::grid_load::LOAD_TIMEOUT_S);
            let WorkerPoll::Fallback(inputs, elapsed) = job.poll() else {
                panic!("lost fallback")
            };
            assert_eq!(inputs.spec, spec);
            assert_eq!(elapsed, probe);
            drop(job);
            LINK.with_borrow(|link| {
                let link = link.as_ref().unwrap();
                assert!(link.in_flight.is_empty() && link.finished.is_empty());
                assert_eq!(link.fell_back, 1);
            });
            uninstall();
        }
    }

    #[test]
    fn a_broken_worker_gives_its_regions_back() {
        struct Dead;
        impl Port for Dead {
            fn post(&mut self, _: Vec<u8>) {}
            fn take(&mut self) -> Vec<Incoming> {
                vec![Incoming::Broken(WorkerError::Browser(
                    "RuntimeError: unreachable".into(),
                ))]
            }
        }
        install(Link::new(Box::new(Dead), Vec::new()));
        let inputs = tiny_region();
        // Broken before the region goes: it never leaves the game.
        assert!(submit(inputs, None, Duration::ZERO, true).is_err());
        assert!(describe().contains("native tasks") || describe().contains("broken"));
        uninstall();
    }

    #[test]
    fn phones_and_tablets_without_room_stay_on_the_main_thread_unless_asked() {
        let iphone = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15";
        let ipad = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 Safari";
        let mac = ipad;
        let android = "Mozilla/5.0 (Linux; Android 15; Pixel 9) Chrome/131 Mobile Safari";
        assert!(is_mobile(iphone, 5));
        assert!(is_mobile(ipad, 5));
        assert!(!is_mobile(mac, 0));
        assert!(is_mobile(android, 5));
        assert!(!is_mobile(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/131",
            0
        ));
        assert!(WorkerChoice::Auto.uses_worker(false, None));
        assert!(WorkerChoice::Auto.uses_worker(false, Some(4.0)));
        assert!(WorkerChoice::Auto.uses_worker(true, Some(8.0)));
        assert!(!WorkerChoice::Auto.uses_worker(true, Some(4.0)));
        // Safari doesn't say.
        assert!(!WorkerChoice::Auto.uses_worker(true, None));
        assert!(WorkerChoice::On.uses_worker(true, None));
        assert!(!WorkerChoice::Off.uses_worker(false, Some(8.0)));
        assert_eq!(WorkerChoice::from_flag(Some(false)), WorkerChoice::Off);
    }
}

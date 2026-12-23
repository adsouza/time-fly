//! The web's region worker. The page's main thread gives the game's frames to drawing and
//! flight, so on the web a region generated there took 10–15 s in 3 ms slices. This worker runs
//! the same generation ([`run_region`]) and the era's pass ([`run_pass`]) on a thread of its
//! own, from the inputs the game sends ([`timefly_worldgen::remote`]).
//!
//! [`Engine`] is the worker without the browser: it takes messages ([`Engine::receive`]) and
//! works through its queue in slices ([`Engine::run_for`]), so a cancel can arrive between
//! slices. The `wasm32` build wraps it for the worker script (`packaging/web/region-worker.js`).

use std::collections::VecDeque;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

use timefly_core::deep_time::YearsBp;
use timefly_core::formats::{FormatError, read_tfplates, read_tfrot};
use timefly_core::geodynamics::{CrustModel, CrustModelError};
use timefly_core::hydrology::EraHydrology;
use timefly_core::packed::{InstallError, TableBatch};
use timefly_core::surface::{Timeline, TimelineError};
use timefly_core::work::Checkpoint;
use timefly_worldgen::pass::{PassError, run_pass};
use timefly_worldgen::remote::{FromWorker, GenerateRequest, Inputs, PassRequest, Setup, ToWorker};
use timefly_worldgen::run::{GenError, RegionRun, run_region};

#[cfg(target_arch = "wasm32")]
mod web;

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

/// A checkpoint that always yields once, so [`Engine::run_for`] can stop between any two steps.
struct Yield;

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
    region: bool,
    future: Pin<Box<dyn Future<Output = Outcome> + Send>>,
    ms: f64,
}

/// The worker's state: its inputs, its eras' passes and its queue.
#[derive(Default)]
pub struct Engine {
    inputs: Inputs,
    era: Option<(u32, Arc<EraHydrology>)>,
    queue: VecDeque<Task>,
    running: Option<Running>,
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
        self.running.is_some() || !self.queue.is_empty()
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
            ToWorker::Cancel { .. } => "cancel",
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
            ToWorker::Cancel { id } => {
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
        }
        Vec::new()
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
                Ok(Running {
                    id,
                    region: false,
                    future: Box::pin(async move {
                        let result = run_pass(Arc::new(inputs), &mut Yield).await;
                        let result = result.map(Arc::new);
                        Outcome::Pass(id, age, send_back, result)
                    }),
                    ms: 0.0,
                })
            }
            Task::Generate(g) => {
                let id = g.id;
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
                Ok(Running {
                    id,
                    region: true,
                    future: Box::pin(async move {
                        let result = run_region(inputs, step, &mut Yield, now_ms).await;
                        Outcome::Region(id, result.map(Box::new))
                    }),
                    ms: 0.0,
                })
            }
        }
    }

    /// Works through the queue until `budget_ms` has passed on `clock` (milliseconds), plus at
    /// most one step; the replies of whatever finished.
    pub fn run_for(&mut self, budget_ms: f64, clock: &impl Fn() -> f64) -> Vec<Vec<u8>> {
        let started = clock();
        let mut replies = Vec::new();
        let mut cx = Context::from_waker(Waker::noop());
        while clock() - started < budget_ms {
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
            self.last = if running.region { "region" } else { "pass" };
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
                Poll::Ready(Outcome::Region(id, result)) => replies.push(
                    match result {
                        Ok(run) => FromWorker::Done {
                            id,
                            run,
                            ms: running.ms,
                        },
                        Err(e) => FromWorker::Failed {
                            id,
                            error: e.to_string(),
                        },
                    }
                    .to_bytes(),
                ),
            }
        }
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
        })
        .to_bytes()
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
}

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
use timefly_core::formats::{read_tfplates, read_tfrot};
use timefly_core::geodynamics::CrustModel;
use timefly_core::hydrology::EraHydrology;
use timefly_core::packed::TableBatch;
use timefly_core::surface::Timeline;
use timefly_core::work::Checkpoint;
use timefly_worldgen::pass::run_pass;
use timefly_worldgen::remote::{FromWorker, GenerateRequest, Inputs, PassRequest, Setup, ToWorker};
use timefly_worldgen::run::run_region;

#[cfg(target_arch = "wasm32")]
mod web;

/// The most eras' passes the worker keeps, whatever the game asks: each is tens of MB, and the
/// game makes regions of one era at a time (a time step starts the next era's pass).
pub const MAX_ERAS: usize = 1;

/// Milliseconds on a clock that only goes forward, for the run's own timings.
#[cfg(target_arch = "wasm32")]
pub fn now_ms() -> f64 {
    js_sys::Date::now()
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
    Pass(YearsBp, bool, Result<Arc<EraHydrology>, String>),
    Region(u32, Result<Box<timefly_worldgen::run::RegionRun>, String>),
}

struct Running {
    /// The request id of a region run, to cancel it.
    id: Option<u32>,
    future: Pin<Box<dyn Future<Output = Outcome> + Send>>,
    ms: f64,
}

/// The worker's state: its inputs, its eras' passes and its queue.
#[derive(Default)]
pub struct Engine {
    inputs: Inputs,
    eras: Vec<(YearsBp, Arc<EraHydrology>)>,
    queue: VecDeque<Task>,
    running: Option<Running>,
    /// Tables sent one per message ahead of the setup, which publishes them.
    tables: Option<TableBatch>,
    /// What it did last, for memory reports.
    last: &'static str,
    /// How many passes and regions it has finished.
    finished: u64,
}

fn setup(s: Setup, sent: Option<TableBatch>) -> Result<(Arc<Timeline>, Arc<CrustModel>), String> {
    // A setup without tables, sent alone or in its own message (the game's tests, whose core
    // reads them from the repository), installs none.
    if sent.is_some() || !s.tables.is_empty() {
        let mut batch = sent.unwrap_or_default();
        for (path, bytes) in s.tables {
            batch.insert(&path, bytes).map_err(|e| e.to_string())?;
        }
        batch.publish().map_err(|e| e.to_string())?;
    }
    let footprints = read_tfplates(&s.footprints).map_err(|e| format!("plates: {e}"))?;
    let rotations = read_tfrot(&s.rotations).map_err(|e| format!("rotations: {e}"))?;
    let crust = CrustModel::new(rotations, footprints).map_err(|e| format!("{e:?}"))?;
    let timeline = Timeline::new(s.frames, s.sea_level).map_err(|e| format!("{e:?}"))?;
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
            ToWorker::KeepEras(_) => "keep eras",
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
                    Err(e) => FromWorker::SetupFailed(e),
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
            ToWorker::KeepEras(ages) => {
                self.eras.retain(|(a, _)| ages.iter().any(|k| k.0 == a.0));
            }
            ToWorker::Pass(p) => self.queue.push_back(Task::Pass(p)),
            ToWorker::Generate(g) => self.queue.push_back(Task::Generate(g)),
            ToWorker::Cancel { id } => {
                self.queue
                    .retain(|t| !matches!(t, Task::Generate(g) if g.id == id));
                if self.running.as_ref().is_some_and(|r| r.id == Some(id)) {
                    self.running = None;
                }
            }
        }
        Vec::new()
    }

    fn start(&mut self, task: Task) -> Result<Running, Vec<u8>> {
        match task {
            Task::Pass(p) => {
                let (age, send_back) = (p.age, p.send_back);
                let inputs = self.inputs.pass(&p).map_err(|e| {
                    FromWorker::PassDone {
                        age,
                        error: Some(e.to_string()),
                        ms: 0.0,
                        era: None,
                    }
                    .to_bytes()
                })?;
                Ok(Running {
                    id: None,
                    future: Box::pin(async move {
                        let result = run_pass(Arc::new(inputs), &mut Yield).await;
                        let result = result.map(Arc::new).map_err(|e| e.to_string());
                        Outcome::Pass(age, send_back, result)
                    }),
                    ms: 0.0,
                })
            }
            Task::Generate(g) => {
                let id = g.id;
                let era = |age: YearsBp| {
                    self.eras
                        .iter()
                        .find(|(a, _)| a.0 == age.0)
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
                    id: Some(id),
                    future: Box::pin(async move {
                        let result = run_region(inputs, step, &mut Yield, now_ms).await;
                        Outcome::Region(id, result.map(Box::new).map_err(|e| e.to_string()))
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
            self.last = if running.id.is_some() {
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
                Poll::Ready(Outcome::Pass(age, send_back, result)) => {
                    let (error, era) = match result {
                        Ok(hydro) => {
                            self.eras.retain(|(a, _)| a.0 != age.0);
                            self.eras.push((age, hydro.clone()));
                            if self.eras.len() > MAX_ERAS {
                                self.eras.remove(0);
                            }
                            (None, send_back.then_some(hydro))
                        }
                        Err(e) => (Some(e), None),
                    };
                    replies.push(
                        FromWorker::PassDone {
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
                        Err(error) => FromWorker::Failed { id, error },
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
        self.eras.iter().map(|(a, _)| *a).collect()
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
            era: None,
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
}

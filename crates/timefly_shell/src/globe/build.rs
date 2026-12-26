//! A stop's data for the globe (its water, its paint) built without holding up a frame: natively
//! on the async compute pool, on the web in slices of the frame. The web's pool is the page's
//! one thread, so a build spawned there runs in one block and stops the frames and the music
//! with it (2026-12-23: the paint of 50,000 years to 1 Ma took seconds).

use std::time::Duration;

use bevy::tasks::futures::check_ready;
#[cfg(not(target_arch = "wasm32"))]
use bevy::tasks::{AsyncComputeTaskPool, Task};
use timefly_core::deep_time::YearsBp;

use crate::hydro::WEB_HYDRO_BUDGET_MS;
use crate::work::{SharedBudget, Slice};

#[cfg(any(target_arch = "wasm32", test))]
type Sliced<T> = std::sync::Mutex<std::pin::Pin<Box<dyn Future<Output = T> + Send>>>;

enum Run<T> {
    /// It hands the pool's thread back every slice, so a dropped build stops within one.
    #[cfg(not(target_arch = "wasm32"))]
    Task(Task<T>),
    /// Polled once a frame. A `Mutex` only to make it `Sync`; it is never contended.
    #[cfg(any(target_arch = "wasm32", test))]
    Sliced(Sliced<T>),
}

/// A build in flight for one stop; dropping it cancels it.
pub(super) struct StopBuild<T> {
    stop: YearsBp,
    run: Run<T>,
}

impl<T> std::fmt::Debug for StopBuild<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StopBuild")
            .field("stop", &self.stop)
            .finish_non_exhaustive()
    }
}

/// The checkpoint a build takes: it yields once the slice's time is spent.
fn slice() -> Slice {
    Slice::new(SharedBudget::new(Duration::from_secs_f64(
        WEB_HYDRO_BUDGET_MS / 1000.0,
    )))
}

impl<T: Send + 'static> StopBuild<T> {
    /// Starts `work` for `stop`. It must come to its checkpoint every millisecond or so.
    pub(super) fn start<F>(stop: YearsBp, work: impl FnOnce(Slice) -> F) -> StopBuild<T>
    where
        F: Future<Output = T> + Send + 'static,
    {
        #[cfg(not(target_arch = "wasm32"))]
        let run = Run::Task(AsyncComputeTaskPool::get().spawn(work(slice())));
        #[cfg(target_arch = "wasm32")]
        let run = Run::Sliced(std::sync::Mutex::new(Box::pin(work(slice()))));
        StopBuild { stop, run }
    }

    pub(super) fn stop(&self) -> YearsBp {
        self.stop
    }

    /// The result once it is done; on the web each call runs one slice.
    pub(super) fn poll(&mut self) -> Option<T> {
        match &mut self.run {
            #[cfg(not(target_arch = "wasm32"))]
            Run::Task(task) => check_ready(task),
            #[cfg(any(target_arch = "wasm32", test))]
            Run::Sliced(future) => check_ready(
                future
                    .get_mut()
                    .unwrap_or_else(std::sync::PoisonError::into_inner),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::platform::time::Instant;
    use timefly_core::work::Checkpoint;

    /// Works for `steps` milliseconds, a checkpoint after each.
    async fn busy(mut slice: Slice, steps: u32) -> u32 {
        for _ in 0..steps {
            let t = Instant::now();
            while t.elapsed() < Duration::from_millis(1) {}
            slice.checkpoint().await;
        }
        steps
    }

    #[test]
    fn a_sliced_build_hands_the_frame_back_until_it_is_done() {
        let mut build = StopBuild {
            stop: YearsBp(300_000.0),
            run: Run::Sliced(std::sync::Mutex::new(Box::pin(busy(slice(), 40)))),
        };
        let mut frames = 1;
        let done = loop {
            if let Some(done) = build.poll() {
                break done;
            }
            frames += 1;
        };
        assert_eq!(done, 40);
        // At most the budget's six steps a frame, one more for the step that spends it.
        assert!(frames >= 40 / 7, "{frames} frames");
    }

    #[test]
    fn a_pool_task_runs_on_past_its_yields() {
        AsyncComputeTaskPool::get_or_init(bevy::tasks::TaskPool::new);
        let mut build = StopBuild::start(YearsBp(0.0), |slice| busy(slice, 20));
        let started = Instant::now();
        while started.elapsed() < Duration::from_secs(20) {
            if let Some(done) = build.poll() {
                assert_eq!(done, 20);
                return;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        panic!("the task never finished");
    }
}

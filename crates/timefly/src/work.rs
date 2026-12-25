//! Shared cooperative scheduling for native jobs and web frame slices.
use bevy::platform::time::Instant;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::atomic::AtomicBool;
use std::{
    pin::Pin,
    sync::{
        Arc,
        atomic::{AtomicU32, AtomicU64, Ordering},
    },
    task::{Context, Poll},
    time::Duration,
};

use timefly_core::work::Doing;

/// What a run on another thread, or in a future, is doing. Its clones share it. It only moves on:
/// work that comes back to an earlier step keeps the
/// later one.
#[derive(Clone, Debug, Default)]
pub struct Watch(Arc<AtomicU32>);

impl Watch {
    pub fn set(&self, doing: Doing) {
        self.0.fetch_max(doing.code(), Ordering::Relaxed);
    }

    /// `None` until the run says.
    pub fn get(&self) -> Option<Doing> {
        Doing::from_code(self.0.load(Ordering::Relaxed))
    }
}

/// A future that is pending once: it hands control back to whoever polls the run, and wakes it
/// so that an executor (a native task pool) polls it again.
pub(crate) struct YieldOnce(pub(crate) bool);

impl Future for YieldOnce {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            Poll::Ready(())
        } else {
            self.0 = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

/// A slice budget the run reads at every check and its owner may change between slices
/// (`BudgetedRun::set_budget`), in nanoseconds.
#[derive(Clone, Debug)]
pub(crate) struct SharedBudget(Arc<AtomicU64>);

impl SharedBudget {
    pub(crate) fn new(budget: Duration) -> SharedBudget {
        let b = SharedBudget(Arc::new(AtomicU64::new(0)));
        b.set(budget);
        b
    }

    pub(crate) fn set(&self, budget: Duration) {
        let nanos = u64::try_from(budget.as_nanos()).unwrap_or(u64::MAX);
        self.0.store(nanos, Ordering::Relaxed);
    }

    pub(crate) fn get(&self) -> Duration {
        Duration::from_nanos(self.0.load(Ordering::Relaxed))
    }
}

/// The time spent in the current slice, and the slices so far.
pub(crate) struct Slice<N = fn() -> Instant> {
    now: N,
    budget: SharedBudget,
    started: Instant,
    pub(crate) count: u32,
    pub(crate) overruns: u32,
    pub(crate) longest: Duration,
    /// The time of every slice so far, the current one up to its last [`Slice::record`].
    pub(crate) total: Duration,
    /// The time of the finished slices.
    done: Duration,
    /// What the run is doing, for the player waiting on it.
    pub(crate) watch: Watch,
}

impl Slice {
    pub(crate) fn new(budget: SharedBudget) -> Slice {
        Slice::with_clock(budget, Instant::now)
    }
}

impl<N: Fn() -> Instant + Send> timefly_core::work::Checkpoint for Slice<N> {
    async fn checkpoint(&mut self) {
        self.yield_if_spent().await;
    }

    fn doing(&mut self, doing: Doing) {
        self.watch.set(doing);
    }
}

impl<N: Fn() -> Instant> Slice<N> {
    pub(crate) fn with_clock(budget: SharedBudget, now: N) -> Self {
        let started = now();
        Slice {
            budget,
            now,
            started,
            count: 1,
            overruns: 0,
            longest: Duration::ZERO,
            total: Duration::ZERO,
            done: Duration::ZERO,
            watch: Watch::default(),
        }
    }

    pub(crate) fn now(&self) -> Instant {
        (self.now)()
    }

    /// Counts the time spent so far in this slice towards the longest slice and the total.
    pub(crate) fn record(&mut self) -> Duration {
        let spent = self.now() - self.started;
        self.longest = self.longest.max(spent);
        self.total = self.done + spent;
        spent
    }

    /// Yields when the slice's budget is spent and starts the next slice on resuming.
    pub(crate) async fn yield_if_spent(&mut self) {
        let spent = self.record();
        let limit = self.budget.get();
        if spent >= limit {
            self.overruns += u32::from(spent > limit);
            self.done += spent;
            YieldOnce(false).await;
            self.started = self.now();
            self.count += 1;
        }
    }
}

/// A native task's cancel flag, also set when dropped (an app shutting down mid-pass): the
/// task stops within one sample block or one step.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct CancelOnDrop(pub(crate) Arc<AtomicBool>);

#[cfg(not(target_arch = "wasm32"))]
impl CancelOnDrop {
    pub(crate) fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        self.cancel();
    }
}

/// Wall-time limit for incremental placement. Each caller chooses its first-step
/// guarantee and how much headroom to reserve for the next indivisible operation.
#[derive(Clone, Copy)]
pub(crate) struct FrameWindow {
    start: Instant,
    limit: Duration,
}
impl FrameWindow {
    pub(crate) fn new(start: Instant, limit: Duration) -> Self {
        Self { start, limit }
    }
    pub(crate) fn spent(self) -> bool {
        self.start.elapsed() >= self.limit
    }
    pub(crate) fn permits(self, elapsed: Duration, reserve: Duration) -> bool {
        elapsed < self.limit && reserve <= self.limit - elapsed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn placement_keeps_room_for_the_next_step() {
        let ms = Duration::from_millis;
        let window = FrameWindow::new(Instant::now(), ms(5));
        assert!(window.permits(ms(2), ms(3)));
        assert!(!window.permits(ms(2), ms(4)));
        assert!(!window.permits(ms(5), Duration::ZERO));
    }
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn moving_a_task_transfers_cancellation_ownership() {
        let guard = CancelOnDrop(Arc::default());
        let worker = guard.0.clone();
        let running = Some(guard);
        assert!(!worker.load(Ordering::Relaxed));
        drop(running);
        assert!(worker.load(Ordering::Relaxed));
    }
    #[test]
    fn a_watch_only_moves_on() {
        use timefly_core::work::Step;
        let watch = Watch::default();
        assert_eq!(watch.get(), None);
        let run = watch.clone();
        run.set(Step::Fields.into());
        run.set(Step::Ground.into());
        assert_eq!(watch.get(), Some(Step::Fields.into()));
    }
}

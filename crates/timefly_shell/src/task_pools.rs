//! The shell's task pools (native): Bevy's, with a larger async compute pool.
//!
//! Bevy gives the async compute pool a quarter of the cores, 1 to 4 threads (3 on a 10-core
//! Mac), and the era's continental pass, the region's lattice fill and its rows all run there.
//! The shell gives it [`ASYNC_COMPUTE_SHARE`] of the cores, at least Bevy's count and at most
//! [`ASYNC_COMPUTE_MAX`], while the IO and compute pools keep Bevy's counts, so the frame's own
//! systems keep their threads. `--async-threads N` sets the count outright, for comparing sizes.

use bevy::app::{TaskPoolOptions, TaskPoolPlugin, TaskPoolThreadAssignmentPolicy};

/// The async compute pool's share of the cores: 5 threads on a 10-core Mac.
pub const ASYNC_COMPUTE_SHARE: f32 = 0.5;
/// The most threads the async compute pool takes by its share.
pub const ASYNC_COMPUTE_MAX: usize = 6;

/// The threads each pool gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PoolSizes {
    pub io: usize,
    pub async_compute: usize,
    pub compute: usize,
}

/// A policy's threads, as Bevy counts them: its share of `total`, rounded, at most what is left,
/// then clamped to its bounds.
fn bevy_count(policy: &TaskPoolThreadAssignmentPolicy, remaining: usize, total: usize) -> usize {
    let share = (total as f32 * policy.percent).round() as usize;
    share
        .min(remaining)
        .clamp(policy.min_threads, policy.max_threads)
}

/// The pools Bevy would make on `cores` cores.
pub fn bevy_sizes(cores: usize) -> PoolSizes {
    let options = TaskPoolOptions::default();
    let total = cores.clamp(options.min_total_threads, options.max_total_threads);
    let io = bevy_count(&options.io, total, total);
    let remaining = total.saturating_sub(io);
    let async_compute = bevy_count(&options.async_compute, remaining, total);
    let remaining = remaining.saturating_sub(async_compute);
    let compute = bevy_count(&options.compute, remaining, total);
    PoolSizes {
        io,
        async_compute,
        compute,
    }
}

/// The shell's pools on `cores` cores: Bevy's, with the async compute pool's threads from
/// `async_threads` or [`ASYNC_COMPUTE_SHARE`] of the cores.
pub fn shell_sizes(cores: usize, async_threads: Option<usize>) -> PoolSizes {
    let bevy = bevy_sizes(cores);
    let by_share = ((cores as f32 * ASYNC_COMPUTE_SHARE).round() as usize)
        .min(ASYNC_COMPUTE_MAX)
        .max(bevy.async_compute);
    PoolSizes {
        async_compute: async_threads.unwrap_or(by_share),
        ..bevy
    }
}

/// A policy of exactly `threads` threads.
fn exactly(threads: usize) -> TaskPoolThreadAssignmentPolicy {
    TaskPoolThreadAssignmentPolicy {
        min_threads: threads,
        max_threads: threads,
        percent: 0.0,
        on_thread_spawn: None,
        on_thread_destroy: None,
    }
}

/// The shell's pools on this machine's cores ([`shell_sizes`]).
pub fn sizes_here(async_threads: Option<usize>) -> PoolSizes {
    shell_sizes(bevy::tasks::available_parallelism(), async_threads)
}

/// [`TaskPoolPlugin`] making the pools `sizes`.
pub fn plugin(sizes: PoolSizes) -> TaskPoolPlugin {
    TaskPoolPlugin {
        task_pool_options: TaskPoolOptions {
            io: exactly(sizes.io),
            async_compute: exactly(sizes.async_compute),
            compute: exactly(sizes.compute),
            ..TaskPoolOptions::default()
        },
    }
}

/// A startup system logging `sizes` ("task pools"): the plugins are built before the log
/// subscriber is installed, so an event from [`plugin`] would be dropped.
pub fn log_sizes(sizes: PoolSizes) -> impl FnMut() {
    move || {
        bevy::log::info!(
            cores = bevy::tasks::available_parallelism(),
            io = sizes.io,
            async_compute = sizes.async_compute,
            compute = sizes.compute,
            "task pools"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bevy_sizes_match_its_defaults() {
        // Bevy 0.20: a quarter each for IO and async compute (1 to 4), the rest for compute.
        let cases = [
            (1, (1, 1, 1)),
            (4, (1, 1, 2)),
            (8, (2, 2, 4)),
            (10, (3, 3, 4)),
            (16, (4, 4, 8)),
        ];
        for (cores, (io, async_compute, compute)) in cases {
            assert_eq!(
                bevy_sizes(cores),
                PoolSizes {
                    io,
                    async_compute,
                    compute
                },
                "{cores} cores"
            );
        }
    }

    #[test]
    fn the_shell_widens_only_async_compute() {
        for (cores, threads) in [(1, 1), (4, 2), (8, 4), (10, 5), (16, 6), (32, 6)] {
            let (bevy, shell) = (bevy_sizes(cores), shell_sizes(cores, None));
            assert_eq!(shell.async_compute, threads, "{cores} cores");
            assert_eq!((shell.io, shell.compute), (bevy.io, bevy.compute));
        }
        assert_eq!(shell_sizes(10, Some(3)), bevy_sizes(10));
        assert_eq!(shell_sizes(10, Some(8)).async_compute, 8);
    }
}

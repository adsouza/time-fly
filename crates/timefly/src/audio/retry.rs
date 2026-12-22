//! Sound files that failed to load for a passing reason (on the web: a dropped connection, or
//! the host answering 408, 429 or 5xx, as GitHub Pages sometimes does) are asked for again, a
//! few times over a few minutes, so a brief outage doesn't leave a sound silent all session.
//! A file that is missing or broken is not asked for again.
use std::collections::HashMap;

use bevy::asset::{LoadState, UntypedAssetId};
use bevy::prelude::*;
use bevy_kira_audio::prelude::AudioSource;

use crate::asset_retry::transport_failure;

/// How long after each failure the file is asked for again (s); after the last, it stays
/// silent.
pub const RETRY_DELAYS_S: [f64; 5] = [2.0, 8.0, 30.0, 60.0, 120.0];

/// When to ask again after a file's `failures`-th failure (counted from 0) at `now_s`, or
/// `None` to give up: the failure isn't a passing one, or the retries are spent.
pub fn next_retry_s(failures: usize, retryable: bool, now_s: f64) -> Option<f64> {
    RETRY_DELAYS_S
        .get(failures)
        .filter(|_| retryable)
        .map(|delay| now_s + delay)
}

#[derive(Default)]
struct Retry {
    failures: usize,
    /// When to ask again; `None` while the file loads, or once given up.
    at_s: Option<f64>,
    given_up: bool,
}

/// The sound files that have failed, by asset.
#[derive(Resource, Default)]
pub(super) struct SoundRetries(HashMap<UntypedAssetId, Retry>);

impl SoundRetries {
    /// Whether this file won't be asked for again.
    pub(super) fn given_up(&self, handle: &Handle<AudioSource>) -> bool {
        self.0
            .get(&handle.id().untyped())
            .is_some_and(|retry| retry.given_up)
    }
}

/// Asks again for the bank's sound files that failed for a passing reason, once their wait is
/// over.
pub(super) fn retry_failed(
    server: Res<AssetServer>,
    cues: Res<super::place::CueBank>,
    beds: Res<super::beds::BedBank>,
    orchestra: Res<super::music::Orchestra>,
    time: Res<Time<Real>>,
    mut retries: ResMut<SoundRetries>,
) {
    let now = time.elapsed_secs_f64();
    retry_loads(
        &server,
        cues.handles()
            .chain(beds.handles())
            .chain(orchestra.handles()),
        now,
        &mut retries,
    );
}

/// [`retry_failed`] over any handles. A failed handle loads again when asked:
/// `AssetServer::load` requests a failed path anew, under the same id.
fn retry_loads<'a>(
    server: &AssetServer,
    handles: impl Iterator<Item = &'a Handle<AudioSource>>,
    now: f64,
    retries: &mut SoundRetries,
) {
    for handle in handles {
        let Some(LoadState::Failed(error)) = server.get_load_state(handle.id()) else {
            continue;
        };
        let retry = retries.0.entry(handle.id().untyped()).or_default();
        if retry.given_up {
            continue;
        }
        if retry.at_s.is_none() {
            let policy = transport_failure(&error);
            retry.at_s = next_retry_s(retry.failures, policy.retryable, now);
            retry.failures += 1;
            if retry.at_s.is_none() {
                retry.given_up = true;
                warn!(path = ?handle.path(), %error, "sound: not loaded, left silent");
                continue;
            }
        }
        if retry.at_s.is_some_and(|at| at <= now) {
            retry.at_s = None;
            if let Some(path) = handle.path() {
                info!(%path, attempt = retry.failures, "sound: asking again");
                let _ = server.load::<AudioSource>(path.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passing_failures_are_retried_a_few_times_then_dropped() {
        assert_eq!(next_retry_s(0, true, 10.0), Some(12.0));
        assert_eq!(next_retry_s(1, true, 10.0), Some(18.0));
        assert_eq!(
            next_retry_s(RETRY_DELAYS_S.len() - 1, true, 0.0),
            Some(120.0)
        );
        assert_eq!(next_retry_s(RETRY_DELAYS_S.len(), true, 0.0), None);
        assert_eq!(
            next_retry_s(0, false, 0.0),
            None,
            "a missing file stays silent"
        );
    }

    use std::path::{Path, PathBuf};
    use std::sync::Mutex;
    use std::time::{Duration, Instant};

    use bevy::asset::io::{
        AssetReader, AssetReaderError, AssetSourceBuilder, AssetSourceId, PathStream, Reader,
        VecReader,
    };
    use bevy::time::TimeUpdateStrategy;

    /// The game's assets, with a few 503s for the wind first (as GitHub Pages answered on
    /// 2026-12-15).
    struct FlakyReader {
        fails_left: Mutex<usize>,
    }

    impl AssetReader for FlakyReader {
        async fn read<'a>(&'a self, path: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> {
            if path.ends_with("wind.ogg") {
                let mut fails_left = self.fails_left.lock().unwrap();
                if *fails_left > 0 {
                    *fails_left -= 1;
                    return Err(AssetReaderError::HttpError(503));
                }
            }
            let file = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("assets")
                .join(path);
            std::fs::read(&file)
                .map(VecReader::new)
                .map_err(|_| AssetReaderError::NotFound(path.into()))
        }

        async fn read_meta<'a>(
            &'a self,
            path: &'a Path,
        ) -> Result<impl Reader + 'a, AssetReaderError> {
            Err::<VecReader, _>(AssetReaderError::NotFound(path.into()))
        }

        async fn read_directory<'a>(
            &'a self,
            path: &'a Path,
        ) -> Result<Box<PathStream>, AssetReaderError> {
            Err(AssetReaderError::NotFound(path.into()))
        }

        async fn is_directory<'a>(&'a self, _path: &'a Path) -> Result<bool, AssetReaderError> {
            Ok(false)
        }
    }

    #[derive(Resource)]
    struct Wanted(Vec<Handle<AudioSource>>);

    fn retry_wanted(
        server: Res<AssetServer>,
        wanted: Res<Wanted>,
        time: Res<Time<Real>>,
        mut retries: ResMut<SoundRetries>,
    ) {
        retry_loads(
            &server,
            wanted.0.iter(),
            time.elapsed_secs_f64(),
            &mut retries,
        );
    }

    /// A bed whose first two fetches get 503s loads on the second retry (2 s and 8 s later), and
    /// is asked for no more; a missing file is given up at once.
    #[test]
    fn a_sound_that_got_a_503_loads_on_a_retry() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .register_asset_source(
                AssetSourceId::Default,
                AssetSourceBuilder::new(|| {
                    Box::new(FlakyReader {
                        fails_left: Mutex::new(2),
                    })
                }),
            )
            .add_plugins((AssetPlugin::default(), bevy_kira_audio::AudioPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                250,
            )))
            .init_resource::<SoundRetries>()
            .add_systems(Update, retry_wanted);
        let server = app.world().resource::<AssetServer>().clone();
        let wind: Handle<AudioSource> = server.load("sounds/ambient/wind.ogg");
        let missing: Handle<AudioSource> = server.load("sounds/ambient/nowhere.ogg");
        app.insert_resource(Wanted(vec![wind.clone(), missing.clone()]));
        // Each update is 0.25 s on the game's clock, so both retries are asked for by about the
        // 40th. The loop is bounded by the wall instead of by a count of updates: decoding the
        // wind once it arrives takes wall time, not game time, and in the unoptimized test
        // build on a loaded runner it outlasted the 20 updates a 60-update loop had left
        // (linux-package, 2026-12-15). Updates after the second retry ask for nothing more, as
        // the host answers from then on.
        let deadline = Instant::now() + Duration::from_secs(60);
        while Instant::now() < deadline {
            app.update();
            std::thread::sleep(Duration::from_millis(20));
            if app
                .world()
                .resource::<Assets<AudioSource>>()
                .contains(wind.id())
            {
                break;
            }
        }
        assert!(
            app.world()
                .resource::<Assets<AudioSource>>()
                .contains(wind.id()),
            "the wind loads once the host answers"
        );
        let retries = app.world().resource::<SoundRetries>();
        assert_eq!(retries.0[&wind.id().untyped()].failures, 2);
        let gone = &retries.0[&missing.id().untyped()];
        assert!(
            gone.given_up && gone.failures == 1,
            "a missing file isn't asked for again"
        );
    }
}

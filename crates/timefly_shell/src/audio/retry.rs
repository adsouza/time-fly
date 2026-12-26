//! Sound files that failed to load for a passing reason (on the web: a dropped connection, or
//! the host answering 408, 429 or 5xx, as GitHub Pages sometimes does) are asked for again, a
//! few times over a few minutes ([`LateLoads`]), so a brief outage doesn't leave a sound silent
//! all session. A file that is missing or broken is not asked for again.
use bevy::prelude::*;
use bevy_kira_audio::prelude::AudioSource;

use crate::asset_retry::LateLoads;

/// The sound files that have failed.
#[derive(Resource, Default)]
pub(super) struct SoundRetries(LateLoads);

impl SoundRetries {
    /// Whether this file won't be asked for again.
    pub(super) fn given_up(&self, handle: &Handle<AudioSource>) -> bool {
        self.0.given_up(handle)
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
    retries.0.retry(
        &server,
        cues.handles()
            .chain(beds.handles())
            .chain(orchestra.handles()),
        time.elapsed_secs_f64(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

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
                .join("../timefly/assets")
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
        retries
            .0
            .retry(&server, wanted.0.iter(), time.elapsed_secs_f64());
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
        assert_eq!(retries.0.failures(&wind), 2);
        assert!(
            retries.given_up(&missing) && retries.0.failures(&missing) == 1,
            "a missing file isn't asked for again"
        );
    }
}

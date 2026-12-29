//! Puts the newest Mac release in the place of the running app when the player asks for it.
//!
//! - **Which app:** only a packaged one ([`Installed`]), whose `Info.plist` names the commit it
//!   was built from. A Cargo build, the Linux packages and the web never look.
//! - **Looking:** once per launch, in the background. A release publishes [`MANIFEST`] beside its
//!   archive. Its commit differs from the app's when another release is the latest: a newer one, or
//!   an older one that was put back.
//! - **Installing:** the archive has to match the manifest's SHA-256, and what it holds has to be
//!   the commit it names, before anything of the player's is touched. The new app is unpacked beside
//!   the old one, so that two renames swap them. The game then ends as usual, which saves the
//!   flight, and the new one opens.
//! - **Failing:** the installed app stays, or comes back, and the player can try again.

use std::{
    io::{self, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{Arc, Mutex, MutexGuard, PoisonError},
};

use bevy::{app::AppExit, prelude::*};
use serde::Deserialize;
use timefly_core::sha256::sha256_hex;

use crate::{downloads, storage};

pub mod data;

/// A release's description of its archive (`packaging/macos/package.sh`).
const MANIFEST: &str = "time-fly-app.json";
const ARCHIVE: &str = "time-fly-app.tar.xz";
/// The only thing in the archive.
const APP: &str = "Time Fly.app";
/// The program inside an app.
const PROGRAM: &str = "Contents/MacOS/time-fly";
/// Beside the app while an update is unpacked, and until the next launch.
const STAGING: &str = ".time-fly-update";
/// The replaced app, in [`STAGING`].
const REPLACED: &str = "replaced.app";
/// More than a manifest can take.
const MANIFEST_LIMIT: u64 = 4096;

const RELEASES: &str = "https://github.com/adsouza/time-fly/releases";
/// Set while compiling a game that is to try an update from a stand-in for GitHub.
const STAND_IN: Option<&str> = option_env!("TIMEFLY_STAND_IN_RELEASES");

#[derive(Debug, thiserror::Error)]
pub enum UpdateError {
    #[error("the release could not be downloaded: {0}")]
    Download(String),
    #[error("the release is not what its description says: {0}")]
    Mismatch(&'static str),
    #[error("the archive could not be unpacked: {0}")]
    Unpack(String),
    #[error("the app could not be replaced: {0}")]
    Replace(#[from] io::Error),
}

/// The app this program runs from.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Installed {
    app: PathBuf,
    commit: String,
}

impl Installed {
    fn here() -> Option<Self> {
        Self::of(&std::env::current_exe().ok()?)
    }

    fn of(program: &Path) -> Option<Self> {
        let app = program.ancestors().nth(3)?;
        if app.extension()? != "app" || app.join(PROGRAM) != program {
            return None;
        }
        Some(Self {
            app: app.into(),
            commit: source_commit(app)?,
        })
    }

    fn staging(&self) -> PathBuf {
        self.app.with_file_name(STAGING)
    }
}

/// The commit that `app` was built from, as `packaging/macos/package.sh` wrote it.
#[tracing::instrument(level = "debug")]
fn source_commit(app: &Path) -> Option<String> {
    let plist = std::fs::read_to_string(app.join("Contents/Info.plist")).ok()?;
    let (_, after) = plist.split_once("<key>TimeFlySourceCommit</key>")?;
    let commit = after.trim_start().strip_prefix("<string>")?;
    let (commit, _) = commit.split_once("</string>")?;
    Some(commit.to_owned())
}

/// The latest release's archive.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct Manifest {
    commit: String,
    bytes: u64,
    sha256: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Release {
    manifest: Manifest,
    /// The release's own address, so that the archive is of the same release even if another
    /// becomes the latest in the meantime.
    archive_url: String,
}

/// Where the releases are.
struct Releases {
    base: &'static str,
    /// Shows a redirect instead of following it.
    direct: ureq::Agent,
    following: ureq::Agent,
}

impl Releases {
    fn published() -> Self {
        let base = STAND_IN.unwrap_or(RELEASES);
        let [direct, following] = downloads::release_agents(STAND_IN.is_none());
        Self {
            base,
            direct,
            following,
        }
    }

    /// The latest release, or none if it has no manifest, as those before this module had not.
    #[tracing::instrument(level = "debug", skip_all, err(level = "warn"))]
    fn latest(&self) -> Result<Option<Release>, UpdateError> {
        let failed = |e: ureq::Error| UpdateError::Download(e.to_string());
        let newest = format!("{}/latest/download/{MANIFEST}", self.base);
        let answer = self.direct.get(&newest).call().map_err(failed)?;
        let to = answer.headers().get("location");
        let Some(url) = to.and_then(|to| to.to_str().ok()) else {
            return match answer.status().as_u16() {
                404 => Ok(None),
                status => Err(UpdateError::Download(format!("HTTP {status}"))),
            };
        };
        let of_a_release = url
            .strip_prefix(self.base)
            .is_some_and(|path| path.starts_with("/download/"));
        let Some(folder) = url.strip_suffix(MANIFEST).filter(|_| of_a_release) else {
            return Err(UpdateError::Mismatch("its address"));
        };
        let mut answer = self.following.get(url).call().map_err(failed)?;
        match answer.status().as_u16() {
            200 => {}
            404 => return Ok(None),
            status => return Err(UpdateError::Download(format!("HTTP {status}"))),
        }
        let text = answer.body_mut().with_config().limit(MANIFEST_LIMIT);
        let text = text.read_to_string().map_err(failed)?;
        let manifest =
            serde_json::from_str(&text).map_err(|_| UpdateError::Mismatch("its manifest"))?;
        Ok(Some(Release {
            manifest,
            archive_url: format!("{folder}{ARCHIVE}"),
        }))
    }

    fn archive(
        &self,
        release: &Release,
        mut received: impl FnMut(u64),
    ) -> Result<Vec<u8>, UpdateError> {
        let size = release.manifest.bytes;
        let bytes = downloads::fetch(&self.following, &release.archive_url, size, |bytes| {
            received(bytes);
            Ok(())
        })
        .map_err(|e| UpdateError::Download(e.to_string()))?;
        if bytes.len() as u64 != size || sha256_hex(&bytes) != release.manifest.sha256 {
            return Err(UpdateError::Mismatch("its archive"));
        }
        Ok(bytes)
    }
}

/// Unpacks the verified `archive` beside the installed app and checks that it is `commit`'s.
#[tracing::instrument(level = "debug", skip(archive), err(level = "warn"))]
fn unpack(archive: &[u8], installed: &Installed, commit: &str) -> Result<(), UpdateError> {
    let staging = installed.staging();
    storage::empty_folder(&staging)?;
    let failed = |e: io::Error| UpdateError::Unpack(e.to_string());
    let mut tar = Command::new("/usr/bin/tar")
        .args(["-xJf", "-", "-C"])
        .arg(&staging)
        .stdin(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(failed)?;
    // Dropped once written, which is how tar learns of the end.
    let written = tar.stdin.take().expect("piped").write_all(archive);
    let status = tar.wait().map_err(failed)?;
    if !status.success() {
        return Err(UpdateError::Unpack(format!("tar: {status}")));
    }
    written.map_err(failed)?;
    let unpacked = Installed::of(&staging.join(APP).join(PROGRAM));
    if unpacked.is_none_or(|new| new.commit != commit) {
        return Err(UpdateError::Mismatch("its app"));
    }
    Ok(())
}

/// How far an update has got.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UpdateStage {
    /// There is no other release, or none is known yet, or the player said later.
    #[default]
    None,
    /// The player can have it, for a download of so many bytes.
    Offered {
        bytes: u64,
    },
    /// So much of it is here, in percent.
    Downloading(u8),
    Unpacking,
    /// Unpacked: the game ends, and [`AppUpdate::install`] does the rest.
    Ready,
    /// The installed app is as it was.
    Failed,
}

impl UpdateStage {
    /// Whether the player can take the update up, or leave it.
    pub fn is_open(self) -> bool {
        matches!(self, Self::Offered { .. } | Self::Failed)
    }
}

#[derive(Default)]
struct State {
    stage: UpdateStage,
    release: Option<Release>,
}

/// The update on offer, shared by the game and the thread that works on it.
#[derive(Resource, Clone)]
pub struct AppUpdate {
    installed: Installed,
    state: Arc<Mutex<State>>,
}

impl AppUpdate {
    fn new(installed: Installed) -> Self {
        Self {
            installed,
            state: Arc::default(),
        }
    }

    /// An update that got to `stage` with no release behind it, for tests of what shows it.
    #[doc(hidden)]
    pub fn stand_in(stage: UpdateStage) -> Self {
        let update = Self::new(Installed {
            app: PathBuf::new(),
            commit: String::new(),
        });
        update.set(stage);
        update
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn stage(&self) -> UpdateStage {
        self.state().stage
    }

    fn set(&self, stage: UpdateStage) {
        self.state().stage = stage;
    }

    /// Offers the latest release if it is not the installed one.
    fn look(&self, releases: &Releases) {
        // Logged where it failed. The next launch looks again.
        let Ok(Some(release)) = releases.latest() else {
            return;
        };
        if release.manifest.commit == self.installed.commit {
            info!("this is the latest release");
            return;
        }
        info!(commit = %release.manifest.commit, "another release is the latest");
        let mut state = self.state();
        state.stage = UpdateStage::Offered {
            bytes: release.manifest.bytes,
        };
        state.release = Some(release);
    }

    /// Takes the offer, or tries again after a failure. The rest happens in the background.
    pub fn accept(&self) {
        let Some(release) = self.take_up() else {
            return;
        };
        let update = self.clone();
        std::thread::spawn(move || update.prepare(&Releases::published(), &release));
    }

    /// The release to work on, unless there is none or it is being worked on already.
    fn take_up(&self) -> Option<Release> {
        let mut state = self.state();
        if !state.stage.is_open() {
            return None;
        }
        state.stage = UpdateStage::Downloading(0);
        state.release.clone()
    }

    /// Hides the offer until the next launch.
    pub fn later(&self) {
        let mut state = self.state();
        if state.stage.is_open() {
            state.stage = UpdateStage::None;
        }
    }

    fn prepare(&self, releases: &Releases, release: &Release) {
        let (mut got, size) = (0, release.manifest.bytes.max(1));
        let archive = releases.archive(release, |bytes| {
            got += bytes;
            self.set(UpdateStage::Downloading((got * 100 / size).min(100) as u8));
        });
        let unpacked = archive.and_then(|archive| {
            self.set(UpdateStage::Unpacking);
            unpack(&archive, &self.installed, &release.manifest.commit)
        });
        self.set(match unpacked {
            Ok(()) => UpdateStage::Ready,
            Err(error) => {
                warn!(%error, "the update failed");
                UpdateStage::Failed
            }
        });
    }

    /// Swaps the apps once the game has ended for an update, and says what to open then.
    pub fn install(&self) -> Option<Reopen> {
        if self.stage() != UpdateStage::Ready {
            return None;
        }
        let Installed { app, .. } = &self.installed;
        let staging = self.installed.staging();
        // A failure is logged there and leaves the old app, which opens again.
        let _ = storage::swap_folder(app, &staging.join(APP), &staging.join(REPLACED));
        Some(Reopen(app.clone()))
    }
}

/// The app to open when this program ends.
pub struct Reopen(PathBuf);

impl Reopen {
    /// `-n`: this program still runs, so macOS would only bring it to the front.
    pub fn open(self) {
        if let Err(error) = Command::new("/usr/bin/open").arg("-n").arg(self.0).spawn() {
            eprintln!("The updated Time Fly did not open: {error}");
        }
    }
}

/// Looks for another release, and ends the game when one is ready to take over.
pub struct UpdatesPlugin;

impl Plugin for UpdatesPlugin {
    #[tracing::instrument(name = "UpdatesPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        let Some(installed) = Installed::here().filter(|_| !downloads::offline()) else {
            return;
        };
        let update = AppUpdate::new(installed);
        app.insert_resource(update.clone())
            .add_systems(Last, end_when_ready);
        std::thread::spawn(move || {
            // The last update's leftovers, if there was one.
            let _ = storage::remove_folder(&update.installed.staging());
            update.look(&Releases::published());
        });
    }
}

fn end_when_ready(
    update: Res<AppUpdate>,
    mut exits: MessageWriter<AppExit>,
    mut ending: Local<bool>,
) {
    if !*ending && update.stage() == UpdateStage::Ready {
        *ending = true;
        info!("ending the game to open the new version");
        exits.write(AppExit::Success);
    }
}

#[cfg(test)]
mod tests;

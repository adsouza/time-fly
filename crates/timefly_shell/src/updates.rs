//! Puts the newest Mac release in the place of the running app when the player asks for it.
//!
//! - **Which app:** only a packaged one ([`Installed`]), whose `Info.plist` names the commit it
//!   was built from. A Cargo build, the Linux packages and the web never look.
//! - **Looking:** once per launch, in the background. A release publishes [`MANIFEST`] beside its
//!   archive. Its commit differs from the app's when another release is the latest: a newer one, or
//!   an older one that was put back.
//! - **Installing:** the archive has to match the manifest's SHA-256, and what it holds has to be
//!   the commit it names, before anything of the player's is touched. The new app is unpacked beside
//!   the old one, so that two renames swap them. That waits until the game ends, because a running
//!   game still reads its app's files. The player can restart at once, which ends the game as
//!   usual and opens the new one, or play on and have the new one at the next start.
//! - **Failing:** the installed app stays, or comes back, and the player can try again. After a
//!   crash the next launch offers the release again.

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
    /// Unpacked: it takes the app's place when the game ends.
    Ready,
    /// The player wants it now: the game ends, and [`AppUpdate::reopen`] opens the new one.
    Restarting,
    /// The installed app is as it was.
    Failed,
}

impl UpdateStage {
    /// Whether the player can take the next step, or leave it.
    pub fn is_open(self) -> bool {
        matches!(self, Self::Offered { .. } | Self::Failed | Self::Ready)
    }
}

#[derive(Default)]
struct State {
    stage: UpdateStage,
    release: Option<Release>,
    /// Whether the new app waits in [`STAGING`] for the game to end, shown or not.
    unpacked: bool,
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

    /// Takes the next step: the offer, which goes on in the background, another try after a
    /// failure, or the restart.
    pub fn accept(&self) {
        if self.restart() {
            return;
        }
        let Some(release) = self.take_up() else {
            return;
        };
        let update = self.clone();
        std::thread::spawn(move || update.prepare(&Releases::published(), &release));
    }

    /// Whether there is a new app to restart into. The game then ends.
    fn restart(&self) -> bool {
        let mut state = self.state();
        let ready = state.stage == UpdateStage::Ready;
        if ready {
            state.stage = UpdateStage::Restarting;
        }
        ready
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

    /// Hides the offer, or the reminder to restart, until the next launch.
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
        let mut state = self.state();
        state.unpacked = unpacked.is_ok();
        state.stage = match unpacked {
            Ok(()) => {
                info!("the new version is ready for the next start");
                UpdateStage::Ready
            }
            Err(error) => {
                warn!(%error, "the update failed");
                UpdateStage::Failed
            }
        };
    }

    /// Swaps the apps if a new one waits.
    fn install(&self) {
        if !std::mem::take(&mut self.state().unpacked) {
            return;
        }
        let staging = self.installed.staging();
        let new = staging.join(APP);
        // A failure is logged there and leaves the old app.
        let _ = storage::swap_folder(&self.installed.app, &new, &staging.join(REPLACED));
    }

    /// What to open once the game has ended for a restart.
    pub fn reopen(&self) -> Option<Reopen> {
        let restarts = self.stage() == UpdateStage::Restarting;
        restarts.then(|| Reopen(self.installed.app.clone()))
    }
}

/// Installs the update when the `App`'s world is torn down. That is the only end that every quit
/// comes to: after a quit from macOS (`Cmd+Q`, the Dock, a shutdown) `App::run` never returns
/// (`diagnostics::EndOnTeardown`).
#[derive(Resource)]
struct InstallOnTeardown(AppUpdate);

impl Drop for InstallOnTeardown {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            self.0.install();
        }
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

/// Looks for another release, installs it when the game ends, and ends the game for a restart.
pub struct UpdatesPlugin;

impl Plugin for UpdatesPlugin {
    #[tracing::instrument(name = "UpdatesPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        let Some(installed) = Installed::here().filter(|_| !downloads::offline()) else {
            return;
        };
        let update = AppUpdate::new(installed);
        app.insert_resource(update.clone())
            .insert_resource(InstallOnTeardown(update.clone()))
            .add_systems(Last, end_to_restart);
        std::thread::spawn(move || {
            // The last update's leftovers, if there was one.
            let _ = storage::remove_folder(&update.installed.staging());
            update.look(&Releases::published());
        });
    }
}

fn end_to_restart(
    update: Res<AppUpdate>,
    mut exits: MessageWriter<AppExit>,
    mut ending: Local<bool>,
) {
    if !*ending && update.stage() == UpdateStage::Restarting {
        *ending = true;
        info!("ending the game to open the new version");
        exits.write(AppExit::Success);
    }
}

#[cfg(test)]
mod tests;

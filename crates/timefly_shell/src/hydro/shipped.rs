//! The pass of a stop as the site ships it ([`timefly_worldgen::ready`]), opened by a run instead
//! of working the pass out.
//!
//! - The file of the date the game opens on is asked for as it starts ([`fetch_shipped`]).
//! - A prefetch waits for its file. A region doesn't: its run works the pass out meanwhile, and
//!   opens the file if that comes first (`job::open_late_file`).
//! - On the web a pass worked out for want of its file is saved for the next visit
//!   ([`super::saved`]), which looks there before it asks the site.

use std::sync::Arc;

use bevy::asset::io::Reader;
use bevy::asset::{AssetLoader, LoadContext};
use bevy::prelude::*;
use timefly_core::deep_time::YearsBp;
use timefly_worldgen::ready;

use super::HydroSettings;
use crate::asset_retry::{LoadStep, WaitedLoad, transport_failure};
use crate::clock::LoadClock;
use crate::time::{GlobeTime, nearest_stop};

/// About the size of a file, for its time limit.
const FILE_BYTES: u64 = 5_000_000;

/// A shipped file as it came, still compressed.
#[derive(Asset, TypePath, Debug)]
pub struct ShippedPass(Vec<u8>);

#[derive(Default, TypePath)]
pub struct ShippedPassLoader;

impl AssetLoader for ShippedPassLoader {
    type Asset = ShippedPass;
    type Settings = ();
    type Error = std::io::Error;

    #[tracing::instrument(name = "ShippedPassLoader::load", level = "debug", skip_all, err)]
    async fn load(
        &self,
        reader: &mut dyn Reader,
        _: &(),
        _: &mut LoadContext<'_>,
    ) -> Result<ShippedPass, std::io::Error> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        Ok(ShippedPass(bytes))
    }

    fn extensions(&self) -> &[&str] {
        &["zst"]
    }
}

/// Where an era's file stands.
enum Load {
    /// Looking among the passes this browser saved ([`super::saved`]).
    #[cfg(target_arch = "wasm32")]
    Saved(futures_channel::oneshot::Receiver<Option<Vec<u8>>>),
    Loading(Handle<ShippedPass>, WaitedLoad),
    /// Its file; `None` once taken, or where the pass must be worked out.
    Settled(Option<Arc<[u8]>>),
}

/// The file of the era the game wants next: asked for as the game starts, for the date it opens
/// on, then for each pass's era as the pass starts.
#[derive(Resource, Default)]
pub struct ShippedFile(Option<(YearsBp, Load)>);

impl ShippedFile {
    /// Asks for the file of `age`, unless it is on its way or here.
    pub(super) fn want(&mut self, server: &AssetServer, age: YearsBp, now_s: f64) {
        let has = |(of, load): &(YearsBp, Load)| *of == age && !matches!(load, Load::Settled(None));
        if !self.0.as_ref().is_some_and(has) {
            #[cfg(target_arch = "wasm32")]
            let load = {
                let _ = (server, now_s);
                Load::Saved(super::saved::look(age))
            };
            #[cfg(not(target_arch = "wasm32"))]
            let load = ask(server, age, now_s);
            self.0 = Some((age, load));
        }
    }

    /// Whether the file of `age` may still come.
    pub(super) fn coming(&self, age: YearsBp) -> bool {
        self.0
            .as_ref()
            .is_some_and(|(of, load)| *of == age && !matches!(load, Load::Settled(_)))
    }

    /// The file of `age`, once.
    pub(super) fn take(&mut self, age: YearsBp) -> Option<Arc<[u8]>> {
        match &mut self.0 {
            Some((of, Load::Settled(file))) if *of == age => file.take(),
            _ => None,
        }
    }

    /// With the file of `age` here.
    #[cfg(test)]
    pub(super) fn arrived(age: YearsBp, file: Arc<[u8]>) -> Self {
        Self(Some((age, Load::Settled(Some(file)))))
    }

    fn advance(&mut self, server: &AssetServer, files: &mut Assets<ShippedPass>, now_s: f64) {
        let Some((age, load)) = &mut self.0 else {
            return;
        };
        let next = match load {
            #[cfg(target_arch = "wasm32")]
            Load::Saved(answer) => match answer.try_recv() {
                Ok(None) => return,
                Ok(Some(Some(bytes))) => Load::Settled(Some(bytes.into())),
                Ok(Some(None)) | Err(_) => ask(server, *age, now_s),
            },
            Load::Loading(handle, waited) => {
                let passing = |e: &_| transport_failure(e).retryable;
                match waited.step(server, handle, now_s, passing, || file(server, *age)) {
                    LoadStep::Waiting => return,
                    LoadStep::Loaded => {
                        Load::Settled(files.remove(handle.id()).map(|file| file.0.into()))
                    }
                    LoadStep::Failed(_) | LoadStep::TimedOut(_) => Load::Settled(None),
                }
            }
            Load::Settled(_) => return,
        };
        *load = next;
    }
}

fn ask(server: &AssetServer, age: YearsBp, now_s: f64) -> Load {
    Load::Loading(file(server, age), WaitedLoad::new(now_s, Some(FILE_BYTES)))
}

fn file(server: &AssetServer, age: YearsBp) -> Handle<ShippedPass> {
    server.load(format!("{}/{}", ready::folder(), ready::file_name(age)))
}

/// Asks for the file of the date the game opens on, before the globe is in, and moves the load
/// on.
pub(super) fn fetch_shipped(
    mut asked: Local<bool>,
    time: Option<Res<GlobeTime>>,
    settings: Res<HydroSettings>,
    server: Res<AssetServer>,
    mut files: ResMut<Assets<ShippedPass>>,
    mut shipped: ResMut<ShippedFile>,
    clock: Res<LoadClock>,
) {
    if !settings.enabled || !settings.shipped {
        return;
    }
    if let Some(time) = time.filter(|_| !*asked) {
        *asked = true;
        shipped.want(&server, nearest_stop(time.years()), clock.elapsed_s);
    }
    shipped.advance(&server, &mut files, clock.elapsed_s);
}

//! What the fly has seen, kept from flight to flight.
//!
//! Presentation says what the fly sees ([`Sighted`]); this module counts it ([`Discoveries`],
//! which the tally screen reads) and saves it: natively as lines at the end of
//! [`SIGHTINGS_FILE`] in the game's state folder (beside the saved flight,
//! [`crate::resume`]), on the web in `localStorage` under [`SIGHTINGS_KEY`]. The lines are
//! [`timefly_core::discoveries::journal`]'s: each sighting's time, place, date in the game and,
//! for a landmark, when the fly went inside, for a later screen to show.
//!
//! - **When:** at most once a second, and as the app exits. A sighting is never held longer, as
//!   a browser tab can close without the game hearing of it.
//! - **Who:** the launches that save the flight ([`crate::resume::saves_flight`]). A bug shot's
//!   repro counts for its own run only; the benches count nothing.
//! - **Falling back:** a record that cannot be read starts the tally empty and is added to all
//!   the same; one that cannot be written is tried again, and the player's flight goes on.

use std::path::PathBuf;

use bevy::prelude::*;
use timefly_core::discoveries::journal::Journal;
use timefly_core::discoveries::{Sighting, Tally};

use crate::diagnostics::aspects::DiagnosticsAppExt;
use crate::storage::{Scope, StorageError};

/// The record's file inside the state folder (native).
pub const SIGHTINGS_FILE: &str = "sightings.jsonl";
/// The record's `localStorage` key (web).
pub const SIGHTINGS_KEY: &str = "timefly.sightings";
/// The least time between two saves (real seconds).
pub const SAVE_INTERVAL_S: f64 = 1.0;
/// A browser keeps about 5 MB for a whole site, so once its record is longer than the first
/// number of sightings, the oldest are put together until the second number are left
/// ([`Journal::fold`]). A sighting takes about 150 characters.
const BROWSER_KEEPS: [usize; 2] = [10_000, 8_000];

/// The fly has just seen something, been to a landmark, or gone inside the one it is at.
#[derive(Message, Clone, Debug, PartialEq)]
pub struct Sighted(pub Sighting);

/// How often each kind has been seen, this flight and the saved ones.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct Discoveries {
    pub tally: Tally,
}

/// Where the record is kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SightingsStore {
    /// A file (native).
    File(PathBuf),
    /// The browser's `localStorage`, under [`SIGHTINGS_KEY`] (web).
    Browser,
}

impl SightingsStore {
    /// This machine's store (`None` natively without a state folder).
    pub fn for_this_machine() -> Option<SightingsStore> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let env = crate::diagnostics::session::store::log_root_env();
            crate::window_memory::resolve_state_dir(std::env::consts::OS, &env)
                .map(|dir| SightingsStore::File(dir.join(SIGHTINGS_FILE)))
        }
        #[cfg(target_arch = "wasm32")]
        {
            Some(SightingsStore::Browser)
        }
    }

    /// The saved text, empty when nothing is saved. Bytes that are not text only spoil their
    /// own line.
    #[tracing::instrument(level = "debug")]
    fn read(&self) -> Result<String, StorageError> {
        match self {
            Self::File(path) => match std::fs::read(path) {
                Ok(bytes) => Ok(String::from_utf8_lossy(&bytes).into_owned()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
                Err(e) => Err(StorageError::Read(e)),
            },
            Self::Browser => Ok(Scope::Local.read(SIGHTINGS_KEY)?.unwrap_or_default()),
        }
    }

    /// Adds whole lines to the end.
    fn append(&self, lines: &str) -> Result<(), StorageError> {
        match self {
            Self::File(path) => crate::storage::append(path, lines).map_err(StorageError::Write),
            // Read again each time: another tab may have added to it.
            Self::Browser => {
                let saved = Scope::Local.read(SIGHTINGS_KEY)?.unwrap_or_default();
                Scope::Local.write(SIGHTINGS_KEY, &(saved + lines))
            }
        }
    }

    /// Makes room in a browser whose record has grown long.
    fn make_room(&self, journal: &mut Journal) -> Result<(), StorageError> {
        let [longest, kept] = BROWSER_KEEPS;
        let long = *self == Self::Browser && journal.sightings.len() > longest;
        if long && journal.fold(kept) {
            Scope::Local.write(SIGHTINGS_KEY, &journal.text())?;
        }
        Ok(())
    }
}

/// Counts what the fly sees, and saves it if there is a store.
pub struct DiscoveriesPlugin {
    pub store: Option<SightingsStore>,
}

/// The saver's state.
#[derive(Resource, Debug)]
struct Saver {
    store: Option<SightingsStore>,
    /// Lines not saved yet.
    waiting: String,
    last_attempt_s: Option<f64>,
    /// A failed write is logged once, not every second.
    warned: bool,
}

impl Plugin for DiscoveriesPlugin {
    #[tracing::instrument(name = "DiscoveriesPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.add_domain_event::<Sighted>()
            .init_resource::<Discoveries>()
            .insert_resource(Saver {
                store: self.store.clone(),
                waiting: String::new(),
                last_attempt_s: None,
                warned: false,
            })
            .add_systems(Startup, load)
            .add_systems(Last, (count, save).chain());
    }
}

/// Counts what earlier flights saved.
fn load(mut discoveries: ResMut<Discoveries>, mut saver: ResMut<Saver>) {
    let Some(store) = &saver.store else { return };
    let text = match store.read() {
        Ok(text) => text,
        Err(e) => {
            warn!(error = %e, "discoveries: the saved sightings were not read");
            return;
        }
    };
    let mut journal = Journal::parse(&text);
    if !journal.unread.is_empty() {
        warn!(
            lines = journal.unread.len(),
            "discoveries: saved lines this build cannot read"
        );
    }
    info!(sightings = journal.sightings.len(), "discoveries loaded");
    discoveries.tally = Tally::of(&journal);
    if let Err(e) = store.make_room(&mut journal) {
        warn!(error = %e, "discoveries: the saved sightings were not shortened");
    }
    // A game that died while writing left half a line: end it, so the next stands alone.
    if !text.is_empty() && !text.ends_with('\n') {
        saver.waiting.push('\n');
    }
}

fn count(
    mut sighted: MessageReader<Sighted>,
    mut discoveries: ResMut<Discoveries>,
    mut saver: ResMut<Saver>,
) {
    for Sighted(sighting) in sighted.read() {
        discoveries.tally.count(sighting);
        if saver.store.is_some() {
            saver.waiting.push_str(&sighting.line());
        }
    }
}

fn save(time: Res<Time<Real>>, mut exits: MessageReader<AppExit>, mut saver: ResMut<Saver>) {
    let exiting = exits.read().count() > 0;
    // Half a line alone is no reason to write.
    if saver.waiting.trim_end().is_empty() {
        return;
    }
    let now = time.elapsed_secs_f64();
    let due = saver
        .last_attempt_s
        .is_none_or(|at| now - at >= SAVE_INTERVAL_S);
    let Some(store) = saver.store.clone().filter(|_| due || exiting) else {
        return;
    };
    saver.last_attempt_s = Some(now);
    match store.append(&saver.waiting) {
        Ok(()) => {
            saver.waiting.clear();
            saver.warned = false;
        }
        Err(e) if !saver.warned => {
            warn!(error = %e, "discoveries: the sightings were not saved");
            saver.warned = true;
        }
        Err(_) => {}
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use std::time::Duration;
    use timefly_core::deep_time::YearsBp;
    use timefly_core::discoveries::Find;

    fn app(store: Option<SightingsStore>) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(400),
            ))
            .add_plugins(DiscoveriesPlugin { store });
        app.update();
        app
    }

    fn sighting(find: &str, at: &str) -> Sighting {
        Sighting {
            find: find.into(),
            at: at.into(),
            lat: -2.3,
            lon: 34.8,
            altitude_m: 1_520.0,
            age: YearsBp(0.0),
            entered: None,
            times: 1,
        }
    }

    fn times(app: &App, id: &str) -> u32 {
        let tally = &app.world().resource::<Discoveries>().tally;
        tally.get(Find::by_id(id).unwrap()).times
    }

    #[test]
    fn sightings_are_counted_and_the_next_flight_goes_on_from_them() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state").join(SIGHTINGS_FILE);
        let store = SightingsStore::File(path.clone());
        let mut first = app(Some(store.clone()));
        assert!(!path.exists(), "nothing seen, nothing saved");
        first
            .world_mut()
            .write_message(Sighted(sighting("animal/lion", "a")));
        first.update();
        assert_eq!(times(&first, "animal/lion"), 1);
        let saved = std::fs::read_to_string(&path).unwrap();
        assert_eq!(saved.lines().count(), 1);
        // The next two wait for the second to pass, or for the game to close.
        for at in ["b", "c"] {
            first
                .world_mut()
                .write_message(Sighted(sighting("animal/lion", at)));
        }
        first.update();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), saved);
        first.world_mut().write_message(AppExit::Success);
        first.update();
        assert_eq!(times(&app(Some(store)), "animal/lion"), 3);
    }

    #[test]
    fn a_line_cut_short_spoils_only_itself() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(SIGHTINGS_FILE);
        let whole = sighting("animal/lion", "a").line();
        std::fs::write(&path, format!("{whole}{}", &whole[..40])).unwrap();
        let store = SightingsStore::File(path.clone());
        let mut app = app(Some(store));
        assert_eq!(times(&app, "animal/lion"), 1);
        app.world_mut()
            .write_message(Sighted(sighting("animal/zebra", "b")));
        app.update();
        app.update();
        let journal = Journal::parse(&std::fs::read_to_string(&path).unwrap());
        assert_eq!(journal.sightings.len(), 2);
        assert_eq!(journal.unread, [&whole[..40]]);
    }

    #[test]
    fn a_store_that_refuses_is_tried_again_and_a_flight_without_one_still_counts() {
        let dir = tempfile::tempdir().unwrap();
        // A folder stands where the file should.
        let path = dir.path().join(SIGHTINGS_FILE);
        std::fs::create_dir(&path).unwrap();
        let mut blocked = app(Some(SightingsStore::File(path.clone())));
        blocked
            .world_mut()
            .write_message(Sighted(sighting("animal/lion", "a")));
        blocked.update();
        assert_eq!(times(&blocked, "animal/lion"), 1);
        std::fs::remove_dir(&path).unwrap();
        for _ in 0..4 {
            blocked.update();
        }
        assert_eq!(std::fs::read_to_string(&path).unwrap().lines().count(), 1);

        let mut alone = app(None);
        alone
            .world_mut()
            .write_message(Sighted(sighting("animal/lion", "a")));
        alone.update();
        assert_eq!(times(&alone, "animal/lion"), 1);
        assert!(alone.world().resource::<Saver>().waiting.is_empty());
    }
}

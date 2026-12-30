use super::*;
use crate::downloads::map_data::tests::{CHANGED_TABLE, lists};
use std::{convert::Infallible, fs, path::Path};
use timefly_core::sha256::sha256_hex;

fn commit(state: &mut State, package: &List) -> Option<String> {
    state.launch(package.clone()).map(|l| l.commit.clone())
}

#[test]
fn a_downloaded_list_is_drawn_from_the_next_launch_until_two_bad_ends() {
    let (own, newer, ..) = lists();
    let mut state = State::default();
    assert_eq!(commit(&mut state, &own), None);
    assert!(state.wants(&newer) && !state.wants(&own));
    state.next = Some(newer.clone());
    assert!(!state.wants(&newer));
    for bad_ends in [0, 1] {
        assert_eq!(commit(&mut state, &own).as_ref(), Some(&newer.commit));
        assert_eq!(state.bad_ends, bad_ends);
        state.bad_ends += 1;
    }
    assert_eq!(commit(&mut state, &own), None);
    assert_eq!(state.bad_ends, 0);
    assert!(!state.wants(&newer), "a list that ended badly came back");
    assert_eq!(state.replaced, std::slice::from_ref(&newer));
    // The one after it gets its own two tries.
    let fixed = List {
        commit: "4".repeat(40),
        ..newer
    };
    assert!(state.wants(&fixed));
    state.next = Some(fixed.clone());
    assert_eq!(commit(&mut state, &own), Some(fixed.commit));
    assert_eq!(state.bad_ends, 0);
}

#[test]
fn a_list_can_be_taken_back_and_another_package_starts_afresh() {
    let (own, newer, ..) = lists();
    let mut state = State {
        package: Some(own.clone()),
        list: Some(newer.clone()),
        bad_ends: 1,
        refused: vec!["4".repeat(40)],
        ..default()
    };
    // Publishing the package's own data again ends the newer one's use.
    assert!(state.wants(&own));
    let package = List {
        commit: "5".repeat(40),
        ..own.clone()
    };
    assert_eq!(commit(&mut state, &package), None);
    assert_eq!(
        state,
        State {
            package: Some(package),
            replaced: vec![own, newer],
            ..default()
        }
    );
}

#[test]
fn a_launch_falls_back_to_the_packages_data_when_files_are_gone() {
    let tmp = tempfile::tempdir().unwrap();
    let store = Store(tmp.path().into());
    let (own, newer, _, pins) = lists();
    let ready = |store: &Store| {
        store
            .change(|state| state.next = Some(newer.clone()))
            .unwrap();
    };
    let launch = |store: &Store| {
        let launched = store.launch(own.clone(), |data| Ok::<_, Infallible>(data.tables().len()));
        launched.map(|(data, tables)| (data.commit().unwrap().to_owned(), tables))
    };
    assert_eq!(launch(&store), None);
    ready(&store);
    // The pins of its packs were never written.
    assert_eq!(launch(&store), None);
    assert_eq!(store.state().list, None);
    storage::cache_file(&store.table(&sha256_hex(pins.as_bytes())), pins.as_bytes()).unwrap();
    ready(&store);
    assert_eq!(
        launch(&store),
        Some((newer.commit.clone(), own.tables.len()))
    );
    assert_eq!(store.state().list.as_ref(), Some(&newer));
    // A table is missing.
    let failed = store.launch(own.clone(), |_| Err::<(), _>("no table"));
    assert!(failed.is_none());
    assert_eq!(launch(&store), None);
    assert!(store.state().wants(&newer));
    fs::write(store.state_file(), b"{ not json").unwrap();
    assert_eq!(launch(&store), None);
}

#[test]
fn only_files_of_replaced_lists_leave_the_cache() {
    let tmp = tempfile::tempdir().unwrap();
    let store = Store(tmp.path().into());
    let (own, newer, files, pins) = lists();
    let [tables, tiles] = store.files();
    let put = |folder: &Path, bytes: &[u8]| {
        let file = folder.join(sha256_hex(bytes));
        storage::cache_file(&file, bytes).unwrap();
        file
    };
    // A table and a pack that only the newer list has, its pins, and somebody else's file.
    let theirs = [
        put(&tables, files[0]),
        put(&tiles, files[1]),
        put(&tables, pins.as_bytes()),
    ];
    let unknown = put(&tables, b"an unpublished bake");
    let shared = tables.join(&own.tables["culture/chronology.json"].sha256);
    fs::write(&shared, b"in both").unwrap();
    let mut state = State {
        package: Some(own.clone()),
        list: Some(newer.clone()),
        ..default()
    };
    store.save(&state).unwrap();
    store.tidy().unwrap();
    assert!(theirs.iter().all(|file| file.exists()));
    for pin in own.packs.values() {
        assert!(store.table(&pin.sha256).exists(), "for the next package");
    }
    state.replaced.extend(state.list.take());
    store.save(&state).unwrap();
    store.tidy().unwrap();
    assert!(!theirs.iter().any(|file| file.exists()));
    assert!(unknown.exists() && shared.exists());
    assert_eq!(store.state().replaced, []);
}

#[test]
fn a_list_whose_files_are_here_needs_no_download() {
    let tmp = tempfile::tempdir().unwrap();
    let store = Store(tmp.path().into());
    let (_, newer, files, pins) = lists();
    let [agent, _] = downloads::release_agents(true);
    for bytes in [files[0], pins.as_bytes()] {
        storage::cache_file(&store.table(&sha256_hex(bytes)), bytes).unwrap();
    }
    store.fetch(&newer, &agent).unwrap();
    let mut without = newer;
    without.tables.remove(CHANGED_TABLE);
    assert!(matches!(
        store.fetch(&without, &agent),
        Err(DataError::List(ListError::Lacks(_)))
    ));
}

/// macOS's own quits tear the world down and never come back to `main`.
#[test]
fn only_a_crash_or_an_error_is_a_bad_end() {
    let tmp = tempfile::tempdir().unwrap();
    let store = Store(tmp.path().into());
    let bad_ends = || store.state().bad_ends;
    let quit = |exit: Option<AppExit>| {
        let trial = Trial::of(store.clone());
        let mut app = App::new();
        trial.watch(&mut app);
        app.world_mut().clear_all();
        if let Some(exit) = exit {
            trial.ended(&exit);
        }
    };
    let crash = || drop(Trial::of(store.clone()));
    crash();
    assert_eq!(bad_ends(), 1);
    quit(None);
    assert_eq!(bad_ends(), 0);
    quit(Some(AppExit::Success));
    assert_eq!(bad_ends(), 0);
    quit(Some(AppExit::error()));
    assert_eq!(bad_ends(), 1);
    crash();
    assert_eq!(bad_ends(), 2);
}

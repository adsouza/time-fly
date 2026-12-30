use super::*;
use std::{
    collections::HashMap,
    fs,
    io::{BufRead, BufReader},
    net::TcpListener,
};
use tempfile::TempDir;

const OLD: &str = "0000000000000000000000000000000000000001";
const NEW: &str = "0000000000000000000000000000000000000002";

/// An app built from `commit`, whose program is `program`.
fn make_app(folder: &Path, name: &str, commit: &str, program: &str) -> Installed {
    let app = folder.join(name);
    fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
    let plist = format!(
        "<dict>\n  <key>CFBundleName</key><string>Time Fly</string>\n  \
         <key>TimeFlySourceCommit</key><string>{commit}</string>\n</dict>"
    );
    fs::write(app.join("Contents/Info.plist"), plist).unwrap();
    fs::write(app.join(PROGRAM), program).unwrap();
    Installed::of(&app.join(PROGRAM)).unwrap()
}

/// `package.sh`'s archive of an app built from `commit`.
fn pack(commit: &str) -> Vec<u8> {
    let folder = tempfile::tempdir().unwrap();
    make_app(folder.path(), APP, commit, "new");
    let tar = Command::new("tar")
        .args(["-cJf", "-", "-C"])
        .arg(folder.path())
        .arg(APP)
        .output()
        .unwrap();
    assert!(tar.status.success());
    tar.stdout
}

fn manifest(commit: &str, archive: &[u8]) -> String {
    let (bytes, sha256) = (archive.len(), sha256_hex(archive));
    format!(r#"{{"commit": "{commit}", "bytes": {bytes}, "sha256": "{sha256}"}}"#)
}

/// What a server answers at a path: a redirect to another of its paths, or a file.
enum Answer {
    To(&'static str),
    File(Vec<u8>),
}

/// GitHub's releases as `answers` has them, and 404 for the rest.
fn serve(answers: impl IntoIterator<Item = (&'static str, Answer)>) -> Releases {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let (answers, own) = (HashMap::<_, _>::from_iter(answers), base.clone());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
            let asked = lines.next().unwrap().unwrap();
            while lines.next().is_some_and(|line| !line.unwrap().is_empty()) {}
            let (head, body): (_, &[u8]) = match answers.get(asked.split(' ').nth(1).unwrap()) {
                Some(Answer::To(path)) => (format!("302 Found\r\nLocation: {own}{path}"), b""),
                Some(Answer::File(bytes)) => ("200 OK".into(), bytes),
                None => ("404 Not Found".into(), b""),
            };
            let length = body.len();
            let _ = write!(
                stream,
                "HTTP/1.1 {head}\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n"
            );
            // A client that has what it wants may hang up first.
            let _ = stream.write_all(body);
        }
    });
    let [direct, following] = downloads::release_agents(false);
    Releases {
        base: base.leak(),
        direct,
        following,
    }
}

const LATEST: &str = "/latest/download/time-fly-app.json";
const TAGGED: &str = "/download/mac-2026-12-29/time-fly-app.json";
const TAGGED_ARCHIVE: &str = "/download/mac-2026-12-29/time-fly-app.tar.xz";

/// The latest release, as GitHub serves it: each file's address leads to its storage.
fn publish(manifest: String, archive: Vec<u8>) -> Releases {
    serve([
        (LATEST, Answer::To(TAGGED)),
        (TAGGED, Answer::To("/storage/1")),
        (TAGGED_ARCHIVE, Answer::To("/storage/2")),
        ("/storage/1", Answer::File(manifest.into_bytes())),
        ("/storage/2", Answer::File(archive)),
    ])
}

/// A player's folder with the old app in it, and that app's update.
fn player() -> (TempDir, AppUpdate) {
    let folder = tempfile::tempdir().unwrap();
    let installed = make_app(folder.path(), "My Fly.app", OLD, "old");
    (folder, AppUpdate::new(installed))
}

fn program(update: &AppUpdate) -> String {
    fs::read_to_string(update.installed.app.join(PROGRAM)).unwrap()
}

/// Takes the offer up here rather than in the background.
fn accept(update: &AppUpdate, releases: &Releases) {
    let release = update.take_up().unwrap();
    update.prepare(releases, &release);
}

#[test]
fn only_a_packaged_app_is_an_install() {
    let folder = tempfile::tempdir().unwrap();
    let app = make_app(folder.path(), APP, OLD, "old");
    assert_eq!(app.commit, OLD);
    assert_eq!(app.app, folder.path().join(APP));
    // The test itself, a program elsewhere in the app, and an app that says no commit.
    assert_eq!(Installed::here(), None);
    let elsewhere = app.app.join("Contents/Resources/time-fly");
    assert_eq!(Installed::of(&elsewhere), None);
    fs::write(app.app.join("Contents/Info.plist"), "<dict></dict>").unwrap();
    assert_eq!(Installed::of(&app.app.join(PROGRAM)), None);
}

#[test]
fn another_release_replaces_the_app() {
    let archive = pack(NEW);
    let size = archive.len() as u64;
    let releases = publish(manifest(NEW, &archive), archive);
    let (folder, update) = player();
    update.look(&releases);
    assert_eq!(update.stage(), UpdateStage::Offered { bytes: size });
    update.install();
    assert_eq!(program(&update), "old", "not asked for yet");

    accept(&update, &releases);
    assert_eq!(update.stage(), UpdateStage::Ready);
    assert_eq!(program(&update), "old", "until the game has ended");
    assert!(update.reopen().is_none(), "not asked for yet");
    update.accept();
    assert_eq!(update.stage(), UpdateStage::Restarting);
    // Once, however often it is asked for.
    update.install();
    update.install();
    // Under the name the player gave it.
    assert_eq!(update.reopen().unwrap().0, folder.path().join("My Fly.app"));
    assert_eq!(program(&update), "new");
    assert_eq!(source_commit(&update.installed.app).unwrap(), NEW);

    // The next launch clears up, and is of the latest release.
    storage::remove_folder(&update.installed.staging()).unwrap();
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
    let next = AppUpdate::new(Installed::of(&update.installed.app.join(PROGRAM)).unwrap());
    next.look(&releases);
    assert_eq!(next.stage(), UpdateStage::None);
}

#[test]
fn nothing_is_offered_without_a_release_that_describes_itself() {
    let (_folder, update) = player();
    let archive = pack(NEW);
    let releases = [
        // The releases before this module, a server in trouble, and a redirect off to elsewhere.
        serve([(LATEST, Answer::To(TAGGED))]),
        serve([]),
        serve([
            (LATEST, Answer::To("/login")),
            ("/login", Answer::File(manifest(NEW, &archive).into())),
        ]),
        publish("<html>".into(), archive.clone()),
        publish(" ".repeat(5000) + &manifest(NEW, &archive), archive),
    ];
    for releases in releases {
        update.look(&releases);
        assert_eq!(update.stage(), UpdateStage::None);
    }
}

#[test]
fn a_release_that_is_not_as_described_leaves_the_app() {
    let (_folder, update) = player();
    let archive = pack(NEW);
    let mut damaged = archive.clone();
    damaged[40] ^= 1;
    let other = pack(OLD);
    for releases in [
        publish(manifest(NEW, &archive), damaged),
        publish(manifest(NEW, &archive), archive[1..].into()),
        publish(manifest(NEW, &other), other),
        publish(manifest(NEW, b"no archive"), b"no archive".into()),
    ] {
        update.look(&releases);
        accept(&update, &releases);
        assert_eq!(update.stage(), UpdateStage::Failed);
        update.install();
        assert_eq!(program(&update), "old");
    }
    // The player can try again.
    let releases = publish(manifest(NEW, &archive), archive);
    update.look(&releases);
    accept(&update, &releases);
    assert_eq!(update.stage(), UpdateStage::Ready);
}

#[test]
fn a_swap_that_fails_brings_the_old_app_back() {
    let (_folder, update) = player();
    storage::empty_folder(&update.installed.staging()).unwrap();
    // Its app is gone.
    update.state().unpacked = true;
    update.set(UpdateStage::Restarting);
    update.install();
    assert_eq!(update.reopen().unwrap().0, update.installed.app);
    assert_eq!(program(&update), "old");
}

/// macOS's own quits tear the world down and never come back to `main`.
#[test]
fn a_new_version_that_waits_is_installed_by_any_quit() {
    let archive = pack(NEW);
    let releases = publish(manifest(NEW, &archive), archive);
    for later in [false, true] {
        let (_folder, update) = player();
        update.look(&releases);
        accept(&update, &releases);
        if later {
            update.later();
            assert_eq!(update.stage(), UpdateStage::None);
        }
        let mut app = App::new();
        app.insert_resource(InstallOnTeardown(update.clone()));
        app.update();
        assert_eq!(program(&update), "old");
        app.world_mut().clear_all();
        assert_eq!(program(&update), "new");
        assert!(update.reopen().is_none(), "the player only quit");
    }
}

#[test]
fn later_hides_the_offer_and_an_update_under_way_stays() {
    for (stage, after) in [
        (UpdateStage::Offered { bytes: 1 }, UpdateStage::None),
        (UpdateStage::Failed, UpdateStage::None),
        (UpdateStage::Downloading(3), UpdateStage::Downloading(3)),
        (UpdateStage::Ready, UpdateStage::None),
        (UpdateStage::Restarting, UpdateStage::Restarting),
    ] {
        let update = AppUpdate::stand_in(stage);
        update.later();
        assert_eq!(update.stage(), after);
        assert_eq!(stage.is_open(), after == UpdateStage::None);
    }
    let update = AppUpdate::stand_in(UpdateStage::Downloading(3));
    assert_eq!(update.take_up(), None, "one download at a time");
}

#[test]
fn a_restart_ends_the_game_once() {
    let mut app = App::new();
    let update = AppUpdate::stand_in(UpdateStage::Ready);
    app.add_plugins(MinimalPlugins)
        .insert_resource(update.clone())
        .add_systems(Last, end_to_restart);
    app.update();
    assert_eq!(app.should_exit(), None, "the player can play on");
    update.accept();
    app.update();
    assert_eq!(app.should_exit(), Some(AppExit::Success));
    let world = app.world_mut();
    world.resource_mut::<Messages<AppExit>>().clear();
    app.update();
    assert_eq!(app.should_exit(), None);
}

/// Asks GitHub itself: whatever the latest release is, an app of another commit hears of it, or
/// the release has no description.
#[test]
#[ignore = "network"]
fn github_answers() {
    let releases = Releases::published();
    let latest = releases.latest().unwrap();
    if let Some(release) = latest {
        assert_eq!(release.manifest.commit.len(), 40);
        assert!(release.archive_url.starts_with(RELEASES));
    }
}

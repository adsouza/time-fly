use super::*;
use crate::application::position::{Place, ShotWorld};
use std::{
    fs,
    sync::atomic::{AtomicUsize, Ordering},
};
use timefly_core::sha256::sha256_hex;

const LONDON: (f64, f64) = (51.5, -0.1);
const TOKYO: (f64, f64) = (35.7, 139.7);

/// A pack whose bytes are its own name.
fn at(name: &str, (lat, lon): (f64, f64)) -> Pack {
    Pack {
        name: name.to_owned(),
        pin: FileEntry {
            bytes: name.len() as u64,
            sha256: sha256_hex(name.as_bytes()),
        },
        covers: LatLonBox::new([lat - 0.1, lat + 0.1], [lon - 0.1, lon + 0.1]),
    }
}

fn cities() -> Vec<Pack> {
    vec![
        at("osaka", (34.7, 135.5)),
        at("paris", (48.9, 2.4)),
        at("tokyo", TOKYO),
        at("london", LONDON),
    ]
}

fn queue(left: Vec<Pack>) -> Queue {
    let queue = Queue::default();
    queue.state().left = left;
    queue.fly_to(LONDON.0, LONDON.1);
    queue
}

fn bytes_of(pack: &Pack) -> Result<Vec<u8>, AssetReaderError> {
    Ok(pack.name.clone().into_bytes())
}

#[test]
fn the_closest_place_comes_first_wherever_the_fly_goes() {
    let queue = queue(cities());
    let next = || queue.next().unwrap().name;
    assert_eq!(next(), "london");
    queue.fly_to(TOKYO.0, TOKYO.1);
    assert_eq!(next(), "tokyo");
    assert_eq!(next(), "osaka");
    assert_eq!(next(), "paris");
    assert!(queue.next().is_none());
}

#[test]
fn the_queue_follows_the_place_that_the_game_shows() {
    let queue = Queue::default();
    let mut app = App::new();
    app.init_resource::<FlyPlace>()
        .insert_resource(queue.clone())
        .add_systems(Last, follow_fly);
    app.update();
    assert_eq!(queue.state().fly, None, "no world shows the fly yet");
    app.world_mut().resource_mut::<FlyPlace>().0 = Some(Place {
        world: ShotWorld::Globe,
        lat_deg: TOKYO.0,
        lon_deg: TOKYO.1,
        altitude_m: 1e6,
        heading_deg: 0.,
        look_pitch_deg: 0.,
        era_years: 0.,
    });
    app.update();
    assert_eq!(queue.state().fly, Some(TOKYO));
}

#[test]
fn every_road_and_border_pack_is_downloaded_once() {
    let data = MapData::built();
    let packs = packs(data);
    let mut names: Vec<_> = packs.iter().map(|p| p.name.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), packs.len());
    let left_out = |name: &str| {
        name.starts_with("historical-roads/")
            || (name.starts_with("ohm-political/") && name.ends_with(".opm"))
    };
    let pinned = data.pack_names();
    let pinned = pinned.filter(|k| left_out(k.to_str().unwrap()));
    assert_eq!(names.len(), pinned.count());
    // Over London, the borders of its 10-degree cell and its own roads.
    let here = |name: &str| {
        let pack = packs.iter().find(|p| p.name == name).unwrap();
        pack.covers.distance_km(LONDON.0, LONDON.1)
    };
    assert_eq!(here("ohm-political/17-14.opm"), 0.);
    assert!(here("ohm-political/31-12.opm") > 5_000.);
    let roads = packs.iter().filter(|p| p.name.ends_with(".rds"));
    let close = roads.filter(|p| p.covers.distance_km(LONDON.0, LONDON.1) < 10.);
    assert!((1..100).contains(&close.count()));
}

#[test]
fn installed_and_cached_packs_are_left_alone() {
    let tmp = tempfile::tempdir().unwrap();
    let (assets, cache) = (tmp.path().join("assets"), tmp.path().join("cache"));
    fs::create_dir_all(&assets).unwrap();
    fs::create_dir_all(&cache).unwrap();
    fs::write(assets.join("osaka"), b"installed").unwrap();
    let [_, paris, tokyo, _] = &cities()[..] else {
        unreachable!()
    };
    fs::write(cache.join(&paris.pin.sha256), b"paris").unwrap();
    fs::write(cache.join(&tokyo.pin.sha256), b"tok").unwrap();
    let left = missing(MapData::built(), cities(), &assets, &cache);
    let names: Vec<_> = left.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["tokyo", "london"], "half a file is no pack");
}

#[test]
fn downloads_fill_the_cache_that_the_game_reads() {
    let tmp = tempfile::tempdir().unwrap();
    let queue = queue(cities());
    let wanted_now = InUse::default();
    std::thread::scope(|scope| {
        for _ in 0..WORKERS {
            scope.spawn(|| queue.work(tmp.path(), &wanted_now, &bytes_of));
        }
    });
    for pack in cities() {
        let cached = super::super::cached(Some(&tmp.path().join(&pack.pin.sha256)), &pack.pin);
        assert_eq!(cached.unwrap(), pack.name.into_bytes());
    }
}

#[test]
fn a_passing_failure_holds_the_queue_and_a_lasting_one_drops_the_pack() {
    let queue = queue(cities());
    let london = queue.next().unwrap();
    queue.failed(london, &AssetReaderError::NotFound("london".into()));
    assert_eq!(queue.state().left.len(), 3);
    assert!(queue.state().resume_at.is_none());
    // Two workers fail at once: one failure, one wait, and both packs are back.
    let (a, b) = (queue.next().unwrap(), queue.next().unwrap());
    queue.failed(a, &AssetReaderError::HttpError(429));
    queue.failed(b, &AssetReaderError::HttpError(429));
    let state = queue.state();
    assert_eq!((state.left.len(), state.failures), (3, 1));
    let wait = state.resume_at.unwrap() - Instant::now();
    let first = Duration::from_secs_f64(PATIENT_DELAYS_S[0]);
    assert!(wait <= first && wait > first / 2, "{wait:?}");
}

#[test]
fn a_cache_that_keeps_nothing_ends_the_downloads() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("not a folder");
    fs::write(&file, b"").unwrap();
    let queue = queue(cities());
    let tries = AtomicUsize::new(0);
    queue.work(&file, &InUse::default(), &|pack| {
        tries.fetch_add(1, Ordering::Relaxed);
        bytes_of(pack)
    });
    assert_eq!(tries.into_inner(), 1);
}

#[test]
fn downloads_stand_aside_for_the_game() {
    let tmp = tempfile::tempdir().unwrap();
    let queue = queue(cities());
    let wanted_now = InUse::default();
    let held = wanted_now.hold();
    std::thread::scope(|scope| {
        let worker = scope.spawn(|| queue.work(tmp.path(), &wanted_now, &bytes_of));
        std::thread::sleep(STAND_ASIDE / 2);
        assert_eq!(queue.state().left.len(), 4);
        drop(held);
        worker.join().unwrap();
    });
    assert!(queue.state().left.is_empty());
}

#[test]
#[ignore = "downloads every old road and border pack from the pinned Git revision"]
fn every_pack_downloads_in_one_go() {
    let tmp = tempfile::tempdir().unwrap();
    let data = MapData::built();
    let queue = queue(packs(data));
    let agent = https_agent();
    let failures = Mutex::new(Vec::new());
    let started = Instant::now();
    std::thread::scope(|scope| {
        for _ in 0..WORKERS {
            scope.spawn(|| {
                queue.work(tmp.path(), &InUse::default(), &|pack| {
                    let url = asset_url(data, &pack.name);
                    fetch(&agent, &url, pack.pin.bytes, |_| Ok(()))
                        .inspect_err(|e| failures.lock().unwrap().push(e.to_string()))
                });
            });
        }
    });
    println!("{:?}, failures {failures:?}", started.elapsed());
    assert!(missing(data, packs(data), Path::new("none"), tmp.path()).is_empty());
}

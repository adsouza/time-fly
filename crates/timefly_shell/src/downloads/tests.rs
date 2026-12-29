use super::*;
use crate::asset_retry::{PATIENT_DELAYS_S, reader_failure};
use std::fs;

/// The tables come from the page that the desktop's shared links open.
#[test]
fn the_tables_come_from_the_web_game() {
    let web_game = crate::session::snapshot::link::WEB_GAME;
    assert_eq!(PAGES, format!("{web_game}assets/"));
}

fn pin(bytes: &[u8]) -> FileEntry {
    FileEntry {
        bytes: bytes.len() as u64,
        sha256: sha256_hex(bytes),
    }
}

fn read(reader: &TileReader, name: &str) -> Result<Vec<u8>, AssetReaderError> {
    bevy::tasks::block_on(async {
        let mut file = reader.read(Path::new(name)).await?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).await?;
        Ok(bytes)
    })
}

/// What `load` gives, asked again after each of `delays_s` while its failure may pass, by the
/// game's own rule ([`crate::asset_retry`]).
fn retried<T>(
    delays_s: &[f64],
    mut load: impl FnMut() -> Result<T, AssetReaderError>,
) -> Result<T, AssetReaderError> {
    for &delay in delays_s {
        match load() {
            Err(error) if reader_failure(&error).retryable => {
                eprintln!("{error}: asking again in {delay} s");
                std::thread::sleep(Duration::from_secs_f64(delay));
            }
            done => return done,
        }
    }
    load()
}

/// [`read`] over the real network, whose server sometimes answers 503 (GitHub did, 2026-12-26).
fn read_patiently(reader: &TileReader, name: &str) -> Vec<u8> {
    retried(&PATIENT_DELAYS_S, || read(reader, name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

#[test]
fn a_real_download_is_asked_for_again_only_when_its_failure_may_pass() {
    let answers = |codes: &[u16]| {
        let mut asked = 0;
        let result = retried(&[0.; 2], || {
            asked += 1;
            match codes[asked - 1] {
                200 => Ok(()),
                404 => Err(AssetReaderError::NotFound("a".into())),
                code => Err(AssetReaderError::HttpError(code)),
            }
        });
        (asked, result.is_ok())
    };
    assert_eq!(answers(&[200]), (1, true));
    assert_eq!(answers(&[503, 429, 200]), (3, true));
    assert_eq!(answers(&[503, 503, 503, 200]), (3, false));
    assert_eq!(answers(&[404, 200]), (1, false));
    assert_eq!(answers(&[403, 200]), (1, false));
}

#[test]
fn each_tile_in_the_compiled_railway_index_has_a_pin() {
    let index = include_bytes!("../../../timefly/assets/railways/index.bin");
    let used = index.iter().filter(|&&used| used != 0).count();
    let data = MapData::built();
    let tiles = data
        .pack_names()
        .filter(|name| name.starts_with("railways"));
    assert_eq!(tiles.count(), used);
    for (id, &used) in index.iter().enumerate() {
        let tile = format!("railways/{id}.rail");
        assert_eq!(data.pack(Path::new(&tile)).is_some(), used != 0);
    }
    // Never where only the newest build's tiles are.
    let url = asset_url(data, "railways/525.rail");
    assert!(url.starts_with("https://raw.githubusercontent.com/adsouza/time-fly-data/"));
    assert!(url.ends_with("/railways/525.rail"));
    let pins: Index =
        serde_json::from_str(include_str!("../../../../data/native_downloads.json")).unwrap();
    assert!(pins.keys().eq([Path::new(TILE_MANIFEST_PATH)]));
    for entry in pins
        .values()
        .chain(data.pack_names().filter_map(|name| data.pack(name)))
    {
        assert!(entry.bytes > 0);
        assert_eq!(entry.sha256.len(), 64);
        assert!(entry.sha256.bytes().all(|b| b.is_ascii_hexdigit()));
    }
}

#[test]
fn only_verified_bytes_are_published_and_corrupt_cache_is_repaired() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("cache/blob");
    let expected = pin(b"right");
    let load = |data: &[u8]| cached_or_fetch(Some(&file), &expected, || Ok(data.to_vec()));
    assert!(load(b"wrong").is_err());
    assert!(load(b"shorter or longer").is_err());
    assert!(!file.exists());
    assert_eq!(load(b"right").unwrap(), b"right");
    assert_eq!(
        cached_or_fetch(Some(&file), &expected, || panic!("cache hit")).unwrap(),
        b"right"
    );
    fs::write(&file, b"wrong").unwrap();
    assert_eq!(load(b"right").unwrap(), b"right");
    assert_eq!(fs::read(&file).unwrap(), b"right");
    assert_eq!(fs::read_dir(file.parent().unwrap()).unwrap().count(), 1);
    // Even an unwritable cache (parent is a file) does not block play.
    assert!(cached_or_fetch(Some(&file.join("bad")), &expected, || Ok(b"right".to_vec())).is_ok());
}

#[test]
fn bundled_files_win_and_only_pinned_misses_can_use_the_cache() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let mut reader = TileReader::new(FileAssetReader::new(root), Some(root.into()), false);
    let rail = "railways/525.rail";
    reader.pins.insert(rail.into(), pin(b"cached"));
    fs::write(root.join(sha256_hex(b"cached")), b"cached").unwrap();
    assert_eq!(read(&reader, rail).unwrap(), b"cached");
    fs::create_dir(root.join("railways")).unwrap();
    fs::write(root.join(rail), b"local").unwrap();
    assert_eq!(read(&reader, rail).unwrap(), b"local");
    for name in [
        "railways/0.rail",
        "railways/../525.rail",
        "data/globe/manifest.json",
        "data/climate/manifest.json",
        "shaders/a.wgsl",
        TILE_MANIFEST_PATH,
    ] {
        assert!(matches!(
            read(&reader, name),
            Err(AssetReaderError::NotFound(_))
        ));
    }
}

#[test]
fn missing_buildings_use_pinned_packs_and_work_from_cache_offline() {
    let tmp = tempfile::tempdir().unwrap();
    let cache = tmp.path().join("cache");
    let reader = TileReader::new(FileAssetReader::new(tmp.path()), Some(cache.clone()), false);
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../timefly/assets");
    for name in [
        "modern-buildings/0.ohb",
        "modern-roads/0.rds",
        "today-districts/0.tdp",
        "modern-piers/0.ohb",
        "modern-golf/0.glf",
        "modern-power/0.pwl",
        "ohm-buildings/0.ohb",
        "historical-roads/0.rds",
        "ohm-industry/0.ohb",
        "ohm-political/19-14.opm",
        "ohm-political/globe.opg",
    ] {
        let key = Path::new(name);
        let root = if name.starts_with("modern-") {
            crate::modern_assets()
        } else {
            crate::ohm_assets()
        };
        let data = MapData::built();
        let expected = data.pack(key).unwrap();
        assert_eq!(asset_url(data, name), format!("{root}/{name}"));
        let bytes = fs::read(assets.join(name)).unwrap();
        assert_eq!(pin(&bytes), *expected);
        let file = cache.join(&expected.sha256);
        assert!(read(&reader, name).is_err());
        cached_or_fetch(Some(&file), expected, || Ok(bytes.clone())).unwrap();
        assert_eq!(read(&reader, name).unwrap(), bytes);
        fs::write(&file, b"bad").unwrap();
        assert!(read(&reader, name).is_err());
        fs::create_dir_all(tmp.path().join(key.parent().unwrap())).unwrap();
        fs::write(tmp.path().join(name), b"installed").unwrap();
        assert_eq!(read(&reader, name).unwrap(), b"installed");
    }
    for path in [
        "osm-buildings/../0.ohb",
        "osm-buildings/999999.ohb",
        "modern-piers/999999.ohb",
        "modern-roads/../0.rds",
        "ohm-political/../globe.opg",
        "historical-roads/999999.rds",
    ] {
        assert!(MapData::built().pack(Path::new(path)).is_none());
    }
}

#[test]
#[ignore = "downloads one real pack per survey layer at the pinned Git revisions"]
fn buildings_then_offline() {
    let tmp = tempfile::tempdir().unwrap();
    for online in [true, false] {
        let reader = TileReader::new(
            FileAssetReader::new(tmp.path()),
            Some(tmp.path().join("cache")),
            online,
        );
        for name in [
            "modern-buildings/0.ohb",
            "modern-roads/0.rds",
            "today-districts/0.tdp",
            "modern-piers/0.ohb",
            "modern-golf/0.glf",
            "modern-power/0.pwl",
            "ohm-buildings/0.ohb",
            "historical-roads/0.rds",
            "ohm-industry/0.ohb",
            "ohm-political/19-14.opm",
            "ohm-political/globe.opg",
            "osm-buildings/0.ohb",
            "osm-roads/0.rds",
        ] {
            let key = Path::new(name);
            let expected = MapData::built().pack(key).unwrap();
            assert_eq!(&pin(&read_patiently(&reader, name)), expected);
        }
    }
}

#[test]
fn only_the_pinned_manifest_enables_its_generation() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let mut reader = TileReader::new(FileAssetReader::new(root), Some(root.into()), false);
    let id = "a".repeat(64);
    let manifest = format!(
        r#"{{"version":2,"generation":"{id}","tile_deg":5,"samples":301,
        "overview":{{"bytes":4,"sha256":"{}"}},
        "tiles":[{{"row":1,"col":2,"bytes":4,"sha256":"{}"}}]}}"#,
        sha256_hex(b"grid"),
        sha256_hex(b"tile")
    );
    reader
        .pins
        .insert(TILE_MANIFEST_PATH.into(), pin(manifest.as_bytes()));
    fs::create_dir_all(root.join("data/tiles")).unwrap();
    let local = root.join(TILE_MANIFEST_PATH);
    fs::write(&local, format!("{manifest} ")).unwrap();
    fs::write(root.join(sha256_hex(b"grid")), b"grid").unwrap();
    fs::write(root.join(sha256_hex(b"tile")), b"tile").unwrap();
    let tile = format!("data/tiles/{id}/r01c02.tfgrid");
    read(&reader, TILE_MANIFEST_PATH).unwrap();
    assert!(read(&reader, &tile).is_err());
    fs::write(&local, manifest).unwrap();
    read(&reader, TILE_MANIFEST_PATH).unwrap();
    assert_eq!(read(&reader, &tile).unwrap(), b"tile");
    assert_eq!(
        read(&reader, &format!("data/tiles/{id}/overview.tfgrid")).unwrap(),
        b"grid"
    );
    assert!(read(&reader, "data/tiles/r01c02.tfgrid").is_err());
    assert!(read(&reader, &tile.replace(&id, &"b".repeat(64))).is_err());
}

#[test]
#[ignore = "downloads production assets from GitHub Pages and Time Fly Data"]
fn pages_then_offline() {
    let tmp = tempfile::tempdir().unwrap();
    for online in [true, false] {
        let reader = TileReader::new(
            FileAssetReader::new(tmp.path()),
            Some(tmp.path().join("cache")),
            online,
        );
        let manifest = TileManifest::parse(&read_patiently(&reader, TILE_MANIFEST_PATH)).unwrap();
        for name in [OVERVIEW_PATH, &tile_path(0, 0)] {
            let bytes = read_patiently(&reader, &manifest.payload_path(name));
            timefly_core::formats::read_tfgrid(&bytes).unwrap();
        }
        let rail = read_patiently(&reader, "railways/525.rail");
        assert_eq!(
            Some(&pin(&rail)),
            MapData::built().pack(Path::new("railways/525.rail"))
        );
        timefly_railways::Tile::parse(rail).unwrap();
    }
}

/// A body is read in pieces, each reported as it comes, one byte past the size at most, and a
/// refusal ends the download.
#[test]
fn a_download_reports_its_pieces_and_can_be_stopped() {
    let answer = |status: u16, bytes: Vec<u8>| {
        ureq::http::Response::builder()
            .status(status)
            .body(ureq::Body::builder().data(bytes))
            .unwrap()
    };
    let size = PIECE_BYTES * 2 + 10;
    let whole = vec![7; size as usize];
    let mut pieces = Vec::new();
    let read = read_response(answer(200, whole.clone()), "u", size, |n| {
        pieces.push(n);
        Ok(())
    });
    assert_eq!(read.unwrap(), whole);
    assert_eq!(pieces, [PIECE_BYTES, PIECE_BYTES, 10]);
    let long = read_response(answer(200, vec![7; 100]), "u", 10, |_| Ok(()));
    assert_eq!(long.unwrap().len(), 11);
    let mut calls = 0;
    let stopped = read_response(answer(200, whole), "u", size, |_| {
        calls += 1;
        Err(io::Error::other("stopped"))
    });
    assert!(stopped.is_err() && calls == 1);
    assert!(matches!(
        read_response(answer(503, vec![]), "u", 10, |_| Ok(())),
        Err(AssetReaderError::HttpError(503))
    ));
}

/// Six slow downloads hold every slot; a file already on the disk is read all the same.
#[test]
fn cached_files_do_not_wait_behind_downloads() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let mut reader = TileReader::new(FileAssetReader::new(root), Some(root.into()), false);
    let rail = "railways/525.rail";
    reader.pins.insert(rail.into(), pin(b"cached"));
    fs::write(root.join(sha256_hex(b"cached")), b"cached").unwrap();
    let _slots: Vec<_> = (0..6)
        .map(|_| reader.slots.try_acquire().expect("a free slot"))
        .collect();
    assert_eq!(read(&reader, rail).unwrap(), b"cached");
}

/// A capture tool waits while a file is on its way and hears of one that could not be had.
#[test]
fn a_tool_sees_its_downloads_and_the_files_it_lacks() {
    let tmp = tempfile::tempdir().unwrap();
    let tool = ToolDownloads::default();
    let mut reader = TileReader {
        wanted_now: tool.wanted_now.clone(),
        lacking: tool.lacking.clone(),
        ..TileReader::new(FileAssetReader::new(tmp.path()), None, false)
    };
    reader.pins.insert("railways/525.rail".into(), pin(b"rail"));
    let held = tool.wanted_now.hold();
    assert!(tool.under_way());
    drop(held);
    assert!(!tool.under_way());
    assert!(read(&reader, "railways/none.rail").is_err());
    assert_eq!(tool.failed(), 0, "no such file is pinned");
    assert!(read(&reader, "railways/525.rail").is_err());
    assert_eq!(tool.failed(), 1);
}

#[test]
fn a_tools_assets_folder_reaches_the_cache_only_when_asked() {
    let tmp = tempfile::tempdir().unwrap();
    let (root, cache) = (tmp.path().join("assets"), tmp.path().join("cache"));
    fs::create_dir_all(root.join("railways")).unwrap();
    fs::create_dir(&cache).unwrap();
    let rail = "railways/525.rail";
    fs::write(cache.join(sha256_hex(b"cached")), b"cached").unwrap();
    let mut assets = AssetFolder::with_missing(&root, Some(cache), false);
    let pins = &mut assets.missing.as_mut().unwrap().pins;
    pins.insert(rail.into(), pin(b"cached"));
    assert_eq!(assets.read(rail).unwrap(), b"cached");
    assert!(assets.read("railways/526.rail").is_err());
    assert!(AssetFolder::new(&root).read(rail).is_err());
    fs::write(root.join(rail), b"local").unwrap();
    assert_eq!(assets.read(rail).unwrap(), b"local");
    assert_eq!(AssetFolder::new(&root).read(rail).unwrap(), b"local");
}

/// The grids of the terrain are pinned by its manifest, from the cache as from the folder.
#[test]
fn a_tools_assets_folder_finds_the_grids_of_a_cached_manifest() {
    let tmp = tempfile::tempdir().unwrap();
    let id = "a".repeat(64);
    let manifest = format!(
        r#"{{"version":2,"generation":"{id}","tile_deg":5,"samples":301,
        "overview":{{"bytes":4,"sha256":"{}"}},"tiles":[]}}"#,
        sha256_hex(b"grid"),
    );
    for bytes in [manifest.as_bytes(), b"grid"] {
        fs::write(tmp.path().join(sha256_hex(bytes)), bytes).unwrap();
    }
    let root = tmp.path().join("assets");
    let mut assets = AssetFolder::with_missing(&root, Some(tmp.path().into()), false);
    let pins = &mut assets.missing.as_mut().unwrap().pins;
    pins.insert(TILE_MANIFEST_PATH.into(), pin(manifest.as_bytes()));
    let overview = format!("data/tiles/{id}/overview.tfgrid");
    assert!(assets.read(&overview).is_err());
    assets.read(TILE_MANIFEST_PATH).unwrap();
    assert_eq!(assets.read(&overview).unwrap(), b"grid");
}

/// An installed file of another version than the game's newer data is passed over for the right one.
#[test]
fn newer_map_data_passes_over_the_packages_own_version() {
    use map_data::tests::{CHANGED_PACK, data, lists};
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let (_, newer, [_, pack], pins) = lists();
    let reader = TileReader {
        data: data(&newer, &pins),
        ..TileReader::new(FileAssetReader::new(root), Some(root.into()), false)
    };
    fs::create_dir(root.join("modern-roads")).unwrap();
    for name in [CHANGED_PACK, "modern-roads/1.rds", "modern-roads/2.rds"] {
        fs::write(root.join(name), b"installed").unwrap();
    }
    assert!(read(&reader, CHANGED_PACK).is_err());
    fs::write(root.join(sha256_hex(pack)), pack).unwrap();
    assert_eq!(read(&reader, CHANGED_PACK).unwrap(), pack);
    assert_eq!(read(&reader, "modern-roads/1.rds").unwrap(), b"installed");
    assert!(read(&reader, "modern-roads/2.rds").is_err());
}

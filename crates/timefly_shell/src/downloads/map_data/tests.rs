use super::*;

const OWN: &str = "1111111111111111111111111111111111111111";
const NEWER: &str = "2222222222222222222222222222222222222222";
const PACKS: &str = "3333333333333333333333333333333333333333";
pub(crate) const CHANGED_TABLE: &str = "culture/regions.json";
pub(crate) const CHANGED_PACK: &str = "modern-roads/0.rds";

/// What a package has, a list with one other table and one other modern pack, which leaves the
/// rest of that folder out, and the files that the list names.
pub(crate) fn lists() -> (List, List, [&'static [u8]; 2], String) {
    let own = List::of_build(OWN);
    let mut newer = own.clone();
    newer.commit = NEWER.to_owned();
    newer.date = "28 December 2026".to_owned();
    let files: [&[u8]; 2] = [b"newer regions", b"newer streets"];
    let [table, pack] = files.map(|file| (file.len() as u64, sha256_hex(file)));
    let changed = newer.tables.get_mut(CHANGED_TABLE).unwrap();
    (changed.bytes, changed.sha256) = table;
    let kept = MapData::built()
        .pack(Path::new("modern-roads/1.rds"))
        .unwrap();
    let pins = format!(
        r#"{{"{CHANGED_PACK}": {{"bytes": {}, "sha256": "{}"}},
            "modern-roads/1.rds": {{"bytes": {}, "sha256": "{}"}}}}"#,
        pack.0, pack.1, kept.bytes, kept.sha256
    );
    let modern = newer.packs.get_mut("modern").unwrap();
    *modern = PacksPin {
        revision: PACKS.to_owned(),
        bytes: pins.len() as u64,
        sha256: sha256_hex(pins.as_bytes()),
    };
    (own, newer, files, pins)
}

/// The data that `list` names, for a reader that is not the whole game's.
pub(crate) fn data(list: &List, pins: &str) -> &'static MapData {
    let read = |pin: &FileEntry| {
        compiled_packs(pin)
            .or((pin.sha256 == sha256_hex(pins.as_bytes())).then_some(pins))
            .map(|text| text.as_bytes().to_vec())
    };
    Box::leak(Box::new(MapData::listed(list, read).unwrap()))
}

#[test]
fn a_builds_own_list_is_what_it_has_compiled_in() {
    let own = List::of_build(OWN);
    let text = serde_json::to_string(&own).unwrap();
    assert_eq!(serde_json::from_str::<List>(&text).unwrap(), own);
    let (listed, built) = (data(&own, ""), MapData::built());
    assert_eq!(listed.tables(), built.tables());
    assert!(built.pack_names().count() > 10_000);
    for name in built.pack_names() {
        assert_eq!(listed.pack(name), built.pack(name));
        assert!(!listed.replaces_pack(name));
    }
    for folder in ["historical", "modern", "osm/history", "railways"] {
        assert!(compiled_packs(&own.packs[folder].file()).is_some());
    }
}

#[test]
fn a_newer_list_names_its_versions_and_where_they_stay() {
    let (own, newer, files, pins) = lists();
    let newer = data(&newer, &pins);
    assert_eq!(newer.commit(), Some(NEWER));
    let table = |path: &str| newer.tables().iter().find(|t| t.path == path).unwrap();
    let changed = table(CHANGED_TABLE);
    assert_eq!(changed.sha256, sha256_hex(files[0]));
    assert!(newer.replaces_table(changed));
    assert!(!newer.replaces_table(table("culture/chronology.json")));
    assert_eq!(
        newer.table_url(changed).unwrap(),
        format!("{REPOSITORIES}/time-fly/{NEWER}/data/{CHANGED_TABLE}")
    );
    let packs = Path::new(CHANGED_PACK);
    assert_eq!(newer.pack(packs).unwrap().sha256, sha256_hex(files[1]));
    assert!(newer.replaces_pack(packs));
    assert_eq!(
        newer.pack_url(CHANGED_PACK).unwrap(),
        format!("{REPOSITORIES}/time-fly-data/{PACKS}/{CHANGED_PACK}")
    );
    // The same file at another commit is the same file.
    assert!(!newer.replaces_pack(Path::new("modern-roads/1.rds")));
    // One that is gone from the list is not to be read from the package either.
    assert!(newer.replaces_pack(Path::new("modern-roads/2.rds")));
    assert!(!newer.replaces_pack(Path::new("modern-roads/audit.json")));
    assert!(!newer.replaces_pack(Path::new("railways/525.rail")));
    let hashes = |list: &List| {
        list.hashes(|pin| {
            compiled_packs(pin)
                .or((pin.bytes == pins.len() as u64).then_some(&pins))
                .map(|text| text.as_bytes().to_vec())
        })
    };
    let (before, after) = (hashes(&own), hashes(&lists().1));
    for file in [files[0], files[1], pins.as_bytes()] {
        assert!(after.contains(&sha256_hex(file)) && !before.contains(&sha256_hex(file)));
    }
}

#[test]
fn borders_stay_the_builds_own_beside_newer_surveys() {
    let pins = format!(
        r#"{{"ohm-political/globe.opg": {0}, "today-districts/9999.tdp": {0}, "historical-roads/0.rds": {0}}}"#,
        format_args!(r#"{{"bytes": 1, "sha256": "{}"}}"#, "a".repeat(64))
    );
    let mut list = List::of_build(NEWER);
    list.packs.insert(
        "historical".to_owned(),
        PacksPin {
            revision: PACKS.to_owned(),
            bytes: pins.len() as u64,
            sha256: sha256_hex(pins.as_bytes()),
        },
    );
    let (newer, built) = (data(&list, &pins), MapData::built());
    assert!(newer.replaces_pack(Path::new("historical-roads/0.rds")));
    let globe = "ohm-political/globe.opg";
    assert!(!newer.replaces_pack(Path::new(globe)));
    assert_eq!(newer.pack_url(globe), built.pack_url(globe));
    assert_eq!(newer.pack(Path::new("today-districts/9999.tdp")), None);
}

#[test]
fn a_list_that_lacks_something_or_could_leave_its_folder_is_refused() {
    let refused = |change: &dyn Fn(&mut List)| {
        let mut list = lists().1;
        change(&mut list);
        list.check().unwrap_err().to_string()
    };
    assert!(lists().1.check().is_ok());
    let lacks = refused(&|list| drop(list.tables.remove(CHANGED_TABLE)));
    assert!(lacks.contains(CHANGED_TABLE), "{lacks}");
    let lacks = refused(&|list| drop(list.packs.remove("railways")));
    assert!(lacks.contains("railways"), "{lacks}");
    let malformed = ListError::Malformed.to_string();
    let escapes = "../../../../../../../../../../../../../../../../../../../../../etc/x";
    assert_eq!(refused(&|list| list.commit = "main".to_owned()), malformed);
    let date = "<b>28 December 2026</b>";
    assert_eq!(refused(&|list| list.date = date.to_owned()), malformed);
    assert_eq!(
        refused(&|list| list.packs.get_mut("modern").unwrap().sha256 = escapes.to_owned()),
        malformed
    );
    assert_eq!(
        refused(&|list| list.tables.get_mut(CHANGED_TABLE).unwrap().sha256 = escapes.to_owned()),
        malformed
    );
    let (_, newer, ..) = lists();
    assert!(matches!(
        MapData::listed(&newer, |pin| compiled_packs(pin).map(|t| t.into())),
        Err(ListError::Pins(folder)) if folder == "modern"
    ));
    let bad = format!(r#"{{"a": {{"bytes": 1, "sha256": "{escapes}"}}}}"#);
    assert!(Layer::new("modern", PACKS, bad.as_bytes()).is_none());
}

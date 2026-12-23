use super::*;
use crate::deep_time::YearsBp;
use crate::geo::latlon_to_geo;

fn chron() -> &'static Chronology {
    Chronology::shipped()
}

fn regions() -> &'static Regions {
    Regions::shipped()
}

/// Game age of a CE year.
fn ce(n: f64) -> YearsBp {
    YearsBp(2026.0 - n)
}

/// Game age of a BCE year.
fn bce(n: f64) -> YearsBp {
    YearsBp(2026.0 + n - 1.0)
}

fn entry(id: &str) -> EntryId {
    chron().find(id).unwrap_or_else(|| panic!("no entry {id}"))
}

/// The civilization names `culture_at` returns at a place, smallest region first.
fn cultures(lat: f64, lon: f64, age: YearsBp) -> Vec<String> {
    culture_at(chron(), regions(), latlon_to_geo(lat, lon), age)
        .iter()
        .map(|a| chron().get(a.civilization).name.clone())
        .collect()
}

const MANTA: (f64, f64) = (-0.95, -80.72);
const MOHENJO_DARO: (f64, f64) = (27.33, 68.14);
const LUXOR: (f64, f64) = (25.70, 32.65);
const JERUSALEM: (f64, f64) = (31.78, 35.22);
const KNOSSOS: (f64, f64) = (35.30, 25.16);
const STOCKHOLM: (f64, f64) = (59.33, 18.07);
const POVERTY_POINT: (f64, f64) = (32.64, -91.41);
const YOSEMITE: (f64, f64) = (37.72, -119.64);
const MECCA: (f64, f64) = (21.42, 39.83);
const HATTUSA: (f64, f64) = (40.02, 34.62);
const WASHUKANNI: (f64, f64) = (36.80, 40.10);
const ASHUR: (f64, f64) = (35.46, 43.26);
const UR: (f64, f64) = (30.96, 46.10);
const ATHENS_NORTH: (f64, f64) = (38.05, 23.80);
const HALLSTATT: (f64, f64) = (47.56, 13.65);
const ROME: (f64, f64) = (41.90, 12.50);
const TEOTIHUACAN: (f64, f64) = (19.69, -98.84);
const TIKAL: (f64, f64) = (17.22, -89.62);

#[test]
fn the_andes_at_849_850_851_ce() {
    let ages = [ce(849.0), ce(850.0), ce(851.0)];
    let want = [
        None,
        Some("Manteños Guancavilcas"),
        Some("Manteños Guancavilcas"),
    ];
    let up: Vec<_> = ages
        .iter()
        .map(|&a| cultures(MANTA.0, MANTA.1, a))
        .collect();
    let down: Vec<_> = ages
        .iter()
        .rev()
        .map(|&a| cultures(MANTA.0, MANTA.1, a))
        .collect();
    for (i, w) in want.iter().enumerate() {
        assert_eq!(up[i].first().map(String::as_str), *w, "at {:?}", ages[i]);
        assert_eq!(
            down[ages.len() - 1 - i],
            up[i],
            "descending differs at {:?}",
            ages[i]
        );
    }
}

#[test]
fn an_end_closes_the_most_recent_span() {
    let caral = entry("andes-caral-bce3300");
    let at = |age| culture_at(chron(), regions(), latlon_to_geo(-10.89, -77.52), age);
    assert_eq!(at(bce(1801.0))[0].civilization, caral);
    let after = at(bce(1799.0));
    assert!(after.iter().all(|a| a.civilization != caral), "{after:?}");
    // The span closes at the End's own date.
    assert!(at(bce(1800.0)).iter().all(|a| a.civilization != caral));
}

#[test]
fn an_end_date_closes_its_span() {
    let (lat, lon) = POVERTY_POINT;
    assert_eq!(
        cultures(lat, lon, bce(1200.0)),
        vec!["Poverty Point".to_string()]
    );
    // The span closes at its end date, and nothing older reopens after it.
    assert!(cultures(lat, lon, bce(1100.0)).is_empty());
    assert!(cultures(lat, lon, bce(500.0)).is_empty());
    assert_eq!(
        cultures(lat, lon, ce(1200.0)),
        vec!["Mississippian".to_string()]
    );
    assert!(cultures(lat, lon, ce(1700.0)).is_empty());
    let pp = chron().get(entry("north-america-poverty-point-bce1700"));
    assert_eq!(pp.end, Some(bce(1100.0)));
    assert_eq!(pp.polygon, "mississippi");
}

#[test]
fn ended_cultures_stay_out_of_the_present() {
    // Poverty Point used to caption all of North America today (2026-12-03).
    let (lat, lon) = YOSEMITE;
    assert!(cultures(lat, lon, YearsBp(0.0)).is_empty());
    assert!(cultures(POVERTY_POINT.0, POVERTY_POINT.1, YearsBp(0.0)).is_empty());
    // Captions follow the settlements (owner, 2026-12-04): Mecca's towns are modern today, so
    // no culture names them; the Muslims hold it while its towns are medinas.
    assert!(cultures(MECCA.0, MECCA.1, YearsBp(0.0)).is_empty());
    assert_eq!(
        cultures(MECCA.0, MECCA.1, ce(1900.0)),
        vec!["Muslims".to_string()]
    );
    // Every civilization either ends (by date, End or successor) or is one the game's
    // settlements still show today.
    let still_here: [&str; 0] = [];
    for (i, e) in chron().entries().iter().enumerate() {
        if e.kind != EntryKind::Civilization {
            continue;
        }
        let span = span_of(chron(), EntryId(i));
        assert_eq!(
            span.end.is_none(),
            still_here.contains(&e.id.as_str()),
            "{}: {:?}",
            e.id,
            span.end
        );
    }
}

#[test]
fn india_after_the_harappan_collapse_has_no_civilization() {
    let (lat, lon) = MOHENJO_DARO;
    assert_eq!(cultures(lat, lon, bce(1801.0)), vec!["Harappa".to_string()]);
    assert!(cultures(lat, lon, bce(1799.0)).is_empty());
    assert_eq!(cultures(lat, lon, bce(321.0)), vec!["Maurya".to_string()]);
    // Harappa replaced Kot Diji, which replaced Hakra Wares.
    assert_eq!(
        cultures(lat, lon, bce(2700.0)),
        vec!["Kot Diji".to_string()]
    );
}

#[test]
fn an_admixture_ends_nothing() {
    let geo = latlon_to_geo(JERUSALEM.0, JERUSALEM.1);
    let before = culture_at(chron(), regions(), geo, bce(545.0));
    let after = culture_at(chron(), regions(), geo, bce(535.0));
    assert_eq!(before.len(), 1);
    assert_eq!(after.len(), 1);
    assert_eq!(after[0].civilization, before[0].civilization);
    assert_eq!(after[0].civilization, entry("levant-phoenicians-bce1150"));
    let persians = entry("levant-persians-bce539");
    assert!(!before[0].admixtures.contains(&persians));
    assert!(after[0].admixtures.contains(&persians));
    assert!(
        after[0]
            .admixtures
            .contains(&entry("levant-babylonians-bce597"))
    );
}

#[test]
fn egypt_after_the_new_kingdom_has_no_civilization() {
    // The earlier kingdoms have end dates, so the 1077 BCE collapse no longer reopens the Middle
    // Kingdom (the sheet has no later Egyptian civilization).
    let (lat, lon) = LUXOR;
    assert_eq!(
        cultures(lat, lon, bce(1100.0)),
        vec!["New Kingdom".to_string()]
    );
    assert!(cultures(lat, lon, bce(520.0)).is_empty());
}

#[test]
fn minoans_caption_over_the_aegean_not_scandinavia() {
    let crete = cultures(KNOSSOS.0, KNOSSOS.1, bce(2000.0));
    assert_eq!(
        crete.first().map(String::as_str),
        Some("Minoans"),
        "{crete:?}"
    );
    let sweden = cultures(STOCKHOLM.0, STOCKHOLM.1, bce(2000.0));
    assert!(!sweden.iter().any(|n| n == "Minoans"), "{sweden:?}");
    let aegean = regions().id("aegean").unwrap();
    assert!(regions().contains(aegean, latlon_to_geo(KNOSSOS.0, KNOSSOS.1)));
    assert!(!regions().contains(aegean, latlon_to_geo(STOCKHOLM.0, STOCKHOLM.1)));
}

/// The Sahel column ran to Sudan's Red Sea coast, so the Ghana empire captioned there (owner,
/// 2026-12-04). It and Djenné-Djenno now hold only the western Sahel.
#[test]
fn ghana_stays_in_the_western_sahel() {
    const KOUMBI_SALEH: (f64, f64) = (15.77, -7.97);
    const PORT_SUDAN: (f64, f64) = (19.6, 37.2);
    const KHARTOUM: (f64, f64) = (15.6, 32.5);
    let age = ce(1000.0);
    let ghana = cultures(KOUMBI_SALEH.0, KOUMBI_SALEH.1, age);
    assert_eq!(
        ghana.first().map(String::as_str),
        Some("Ghana empire"),
        "{ghana:?}"
    );
    for (lat, lon) in [PORT_SUDAN, KHARTOUM] {
        let here = cultures(lat, lon, age);
        assert!(
            !here
                .iter()
                .any(|n| n == "Ghana empire" || n == "Djenné-Djenno"),
            "{lat},{lon}: {here:?}"
        );
    }
}

/// The Swahili towns hold the coast, not Aksum's highlands (owner, 2026-12-04).
#[test]
fn aksum_keeps_its_highlands_after_the_swahili_towns_begin() {
    const AKSUM: (f64, f64) = (14.13, 38.72);
    const KILWA: (f64, f64) = (-8.96, 39.51);
    const LAMU: (f64, f64) = (-2.27, 40.90);
    let age = ce(900.0);
    let aksum = cultures(AKSUM.0, AKSUM.1, age);
    assert_eq!(
        aksum.first().map(String::as_str),
        Some("Aksum"),
        "{aksum:?}"
    );
    for (lat, lon) in [KILWA, LAMU] {
        let here = cultures(lat, lon, age);
        assert_eq!(
            here.first().map(String::as_str),
            Some("Swahili towns"),
            "{here:?}"
        );
    }
    assert!(cultures(KILWA.0, KILWA.1, YearsBp(0.0)).is_empty());
}

/// The Haya ironworkers hold the lands west of Lake Victoria (owner, 2026-12-04).
#[test]
fn the_haya_hold_the_great_lakes() {
    const KATURUKA: (f64, f64) = (-1.31, 31.70);
    const KAMPALA: (f64, f64) = (0.35, 32.58);
    for (lat, lon) in [KATURUKA, KAMPALA] {
        let here = cultures(lat, lon, ce(1000.0));
        assert_eq!(
            here.first().map(String::as_str),
            Some("Haya ironworkers"),
            "{here:?}"
        );
        assert!(cultures(lat, lon, bce(600.0)).is_empty());
        assert!(cultures(lat, lon, YearsBp(0.0)).is_empty());
    }
}

/// The owner's 2026-12-03 split: two cultures that held a region at once each get their part of
/// it, so neither always loses to the newer one at the stops.
#[test]
fn split_regions_show_both_neighbours() {
    let first = |p: (f64, f64), age| cultures(p.0, p.1, age).into_iter().next();
    let some = |s: &str| Some(s.to_string());
    // The 2260 and 1930 BCE stops: the Hattians in Anatolia, the Hurrians in the Jazira.
    for age in [bce(2260.0), bce(1930.0)] {
        assert_eq!(first(HATTUSA, age), some("Hattians"), "{age:?}");
        assert_eq!(first(WASHUKANNI, age), some("Hurrians"), "{age:?}");
    }
    // 1340 BCE: Mitanni on the Khabur, the Assyrians on the Tigris.
    assert_eq!(first(WASHUKANNI, bce(1340.0)), some("Mitanni"));
    assert_eq!(first(ASHUR, bce(1340.0)), some("Assyrians"));
    // 630 BCE: Hallstatt north of the Alps, the Roman kingdom in Italy.
    assert_eq!(first(HALLSTATT, bce(630.0)), some("Celts (Hallstatt)"));
    assert_eq!(first(ROME, bce(630.0)), some("Roman kingdom"));
    // 420 and 230 BCE: La Tène beyond the Alps, the Republic in Italy.
    for age in [bce(420.0), bce(230.0)] {
        assert_eq!(first(HALLSTATT, age), some("La Tène"), "{age:?}");
        assert_eq!(first(ROME, age), some("Roman Republic"), "{age:?}");
    }
    // 250, 390 and 520 CE: Teotihuacan in the Basin of Mexico, the Maya at Tikal.
    for age in [ce(250.0), ce(390.0), ce(520.0)] {
        assert_eq!(first(TEOTIHUACAN, age), some("Teotihuacáns"), "{age:?}");
        assert_eq!(first(TIKAL, age), some("Mayans"), "{age:?}");
    }
    // Past Italy's own cultures, Rome falls back to Europe's: the Roman Empire.
    assert_eq!(first(ROME, ce(100.0)), some("Roman Empire"));
    // The 2026-12-04 splits. 2500 BCE: Sumer at Ur, the Assyrians at Ashur; after Ur III the
    // south falls back to Mesopotamia's cultures.
    assert_eq!(first(UR, bce(2500.0)), some("Sumer"));
    assert_eq!(first(ASHUR, bce(2500.0)), some("Assyrians"));
    assert_eq!(first(UR, bce(1750.0)), some("Babylonians"));
    // Greece after the Mycenaeans: its own cultures, not Europe's, until Rome.
    assert_eq!(first(ATHENS_NORTH, bce(800.0)), some("Greek dark age"));
    assert_eq!(first(ATHENS_NORTH, bce(400.0)), some("Greek classical"));
    assert_eq!(first(HALLSTATT, bce(400.0)), some("La Tène"));
    assert_eq!(first(ATHENS_NORTH, ce(100.0)), some("Roman Empire"));
}

/// Every civilization whose span holds a stop is its region's culture at one of them; only spans
/// shorter than the gap between stops go unseen (the owner left those as arrival-list lines).
#[test]
fn every_civilization_spanning_a_stop_shows_at_one() {
    use crate::deep_time::StopCatalog;
    let stops: Vec<YearsBp> = StopCatalog::shipped()
        .stops()
        .iter()
        .map(|s| s.age)
        .collect();
    let (c, r) = (chron(), regions());
    let mut shown = std::collections::HashSet::new();
    for &age in &stops {
        for i in 0..r.all().len() {
            if let Some(a) = attribution::region_culture(c, r, RegionId(i), age) {
                shown.insert(a.civilization);
            }
        }
    }
    let hidden: Vec<&str> = (0..c.entries().len())
        .map(EntryId)
        .filter(|&i| c.get(i).kind == EntryKind::Civilization && !shown.contains(&i))
        .filter(|&i| stops.iter().any(|&a| attribution::span_of(c, i).covers(a)))
        .map(|i| c.get(i).id.as_str())
        .collect();
    assert!(hidden.is_empty(), "{hidden:?}");
}

#[test]
fn a_point_in_no_polygon_has_no_culture() {
    let south_atlantic = latlon_to_geo(-30.0, -15.0);
    assert!(regions().containing(south_atlantic).is_empty());
    assert!(culture_at(chron(), regions(), south_atlantic, bce(500.0)).is_empty());
}

#[test]
fn caption_wording_per_kind() {
    let cases = [
        (
            "levant-natufians-bce12000",
            "Natufians · Levant · began 12,000 BCE",
        ),
        (
            "mesopotamia-assyrians-bce911",
            "Assyrians, new phase · Mesopotamia · 911 BCE",
        ),
        (
            "andes-collapse-bce1800",
            "End of Caral · Norte Chico · 1800 BCE",
        ),
        ("egypt-persians-bce525", "Persians arrive · Egypt · 525 BCE"),
        (
            "egypt-unification-bce3100",
            "Unification · Egypt · 3100 BCE",
        ),
        ("china-pottery-bce18000", "Pottery · China · by 18,000 BCE"),
        (
            "frangistan-minoans-bce2700",
            "Minoans · Aegean · began 2700 BCE",
        ),
        (
            "frangistan-roman-empire-bce27",
            "Roman Empire · Frangistan · began 27 BCE",
        ),
    ];
    for (id, want) in cases {
        assert_eq!(
            caption_text(chron(), regions(), chron().get(entry(id))),
            want
        );
    }
}

#[test]
fn dates_keep_their_source_convention() {
    for e in chron().entries() {
        let suffix = match e.convention {
            Convention::Bce => "BCE",
            Convention::Ce => "CE",
            Convention::ApproxBp => "BP",
        };
        let want = match e.convention {
            Convention::ApproxBp => format!("about {} {suffix}", e.source_text),
            _ => format!("{} {suffix}", e.source_text),
        };
        assert_eq!(format_entry_date(e), want, "{}", e.id);
    }
    let mut e = chron()
        .get(entry("andes-mantenos-guancavilcas-ce850"))
        .clone();
    assert_eq!(format_entry_date(&e), "850 CE");
    e.convention = Convention::ApproxBp;
    e.year = 45_000;
    assert_eq!(format_entry_date(&e), "about 45,000 BP");
    e.year = 1_234_567;
    e.convention = Convention::Bce;
    assert_eq!(format_entry_date(&e), "1,234,567 BCE");
}

#[test]
fn the_shipped_chronology_and_regions_validate() {
    let (c, r) = (chron(), regions());
    assert_eq!(c.entries().len(), 739);
    for e in c.entries() {
        assert!(r.id(&e.region).is_some(), "{} column {}", e.id, e.region);
        assert!(r.id(&e.polygon).is_some(), "{} polygon {}", e.id, e.polygon);
    }
    assert_eq!(r.all().len(), 363);
    for region in r.all() {
        assert!(
            region.polygons.iter().all(|p| p.vertices().len() <= 400),
            "{}",
            region.id
        );
    }
    // Areas are plausible: Egypt is about a million km².
    let egypt = r.area_km2(r.id("egypt").unwrap());
    assert!((egypt - 1.0e6).abs() < 2.0e4, "{egypt}");
}

#[test]
fn the_constructor_rejects_bad_tables() {
    let base = || -> Vec<entries::PendingEntry> {
        chron()
            .entries()
            .iter()
            .map(|e| {
                (
                    e.clone(),
                    e.ends.map(|x| chron().get(x).id.clone()),
                    e.replaces.map(|x| chron().get(x).id.clone()),
                )
            })
            .collect()
    };
    assert!(Chronology::new(base()).is_ok());
    // Unsorted.
    let mut raw = base();
    raw.swap(0, 5);
    assert!(matches!(
        Chronology::new(raw),
        Err(ChronologyError::Unsorted(_))
    ));
    // A repeated id.
    let mut raw = base();
    raw[1].0.id = raw[0].0.id.clone();
    raw[1].0.game_age = raw[0].0.game_age;
    assert!(matches!(
        Chronology::new(raw),
        Err(ChronologyError::DuplicateId(_))
    ));
    // An End naming something unknown, something later, or something in another column.
    let at =
        |raw: &[entries::PendingEntry], id: &str| raw.iter().position(|r| r.0.id == id).unwrap();
    let mut raw = base();
    let i = at(&raw, "andes-collapse-bce1800");
    raw[i].1 = Some("nowhere".into());
    assert!(matches!(
        Chronology::new(raw),
        Err(ChronologyError::UnknownLink(_))
    ));
    let mut raw = base();
    let i = at(&raw, "andes-collapse-bce1800");
    raw[i].1 = Some("andes-chimu-ce900".into());
    assert!(matches!(
        Chronology::new(raw),
        Err(ChronologyError::UnknownLink(_))
    ));
    let mut raw = base();
    let i = at(&raw, "andes-collapse-bce1800");
    raw[i].1 = Some("india-kot-diji-bce2800".into());
    assert!(matches!(
        Chronology::new(raw),
        Err(ChronologyError::BadLink(_))
    ));
    // Linking to a non-civilization, an End without a target, a replace on a non-civilization.
    let mut raw = base();
    let i = at(&raw, "andes-collapse-bce1800");
    raw[i].1 = Some("andes-collapse-bce4600".into());
    assert!(matches!(
        Chronology::new(raw),
        Err(ChronologyError::BadLink(_))
    ));
    let mut raw = base();
    let i = at(&raw, "andes-collapse-bce1800");
    raw[i].1 = None;
    assert!(matches!(
        Chronology::new(raw),
        Err(ChronologyError::BadLink(_))
    ));
    let mut raw = base();
    let i = at(&raw, "egypt-persians-bce525");
    raw[i].2 = Some("egypt-new-kingdom-bce1554".into());
    assert!(matches!(
        Chronology::new(raw),
        Err(ChronologyError::BadLink(_))
    ));
    // An Event that names an end.
    let mut raw = base();
    let i = at(&raw, "egypt-unification-bce3100");
    raw[i].1 = Some("egypt-old-kingdom-bce2686".into());
    assert!(Chronology::new(raw).is_err());
    // An end date on a non-civilization, or one not younger than its start.
    let mut raw = base();
    let i = at(&raw, "egypt-unification-bce3100");
    raw[i].0.end = Some(bce(3000.0));
    assert!(matches!(
        Chronology::new(raw),
        Err(ChronologyError::BadLink(_))
    ));
    let mut raw = base();
    let i = at(&raw, "china-song-ce960");
    raw[i].0.end = Some(raw[i].0.game_age);
    assert!(matches!(
        Chronology::new(raw),
        Err(ChronologyError::BadLink(_))
    ));
}

#[test]
fn malformed_tables_are_refused() {
    assert!(Chronology::from_json("{").is_err());
    assert!(Chronology::from_json("{}").is_err());
    assert!(Regions::from_json("{}").is_err());
    let one = r#"{"regions":[{"id":"a","name":"A","polygons":[[[0,0],[0,1],[1,0]]]}]}"#;
    assert!(Regions::from_json(one).is_ok());
    let twice = r#"{"regions":[{"id":"a","name":"A","polygons":[[[0,0],[0,1],[1,0]]]},{"id":"a","name":"B","polygons":[[[0,0],[0,1],[1,0]]]}]}"#;
    assert!(matches!(
        Regions::from_json(twice),
        Err(RegionError::Duplicate(_))
    ));
    let empty = r#"{"regions":[{"id":"a","name":"A","polygons":[]}]}"#;
    assert!(Regions::from_json(empty).is_err());
    let two = r#"{"regions":[{"id":"a","name":"A","polygons":[[[0,0],[0,1]]]}]}"#;
    assert!(matches!(
        Regions::from_json(two),
        Err(RegionError::TooFewVertices)
    ));
    // A polygon too wide for a hemisphere.
    let wide = SphericalPolygon::new(&[(0.0, 0.0), (0.0, 120.0), (0.0, -120.0)]);
    assert!(matches!(wide, Err(RegionError::CapTooWide)));
}

#[test]
fn a_small_square_contains_its_middle_and_not_beyond() {
    let square = SphericalPolygon::new(&[(0.0, 0.0), (0.0, 2.0), (2.0, 2.0), (2.0, 0.0)]).unwrap();
    assert!(square.contains(latlon_to_geo(1.0, 1.0)));
    assert!(square.contains(latlon_to_geo(0.1, 1.9)));
    assert!(!square.contains(latlon_to_geo(-0.1, 1.0)));
    assert!(!square.contains(latlon_to_geo(1.0, 2.1)));
    assert!(!square.contains(latlon_to_geo(1.0, 182.0)));
    // About 2° × 2° at the equator.
    let side = 2.0f64.to_radians() * crate::globe::EARTH_RADIUS_KM;
    assert!((square.area_km2() - side * side).abs() / (side * side) < 0.01);
    // The cap centre itself is inside.
    assert!(square.contains(latlon_to_geo(1.0, 1.0)));
}

#[test]
fn regions_list_smallest_first() {
    let crete = regions().containing(latlon_to_geo(KNOSSOS.0, KNOSSOS.1));
    let ids: Vec<&str> = crete
        .iter()
        .map(|&r| regions().get(r).id.as_str())
        .collect();
    assert_eq!(ids, ["crete", "aegean", "balkans", "frangistan"]);
}

#[test]
fn phases_renew_their_span() {
    // Mesopotamia at 800 BCE: the Assyrians, renewed in 911 BCE (the Kassites are an admixture).
    let baghdad = (33.3, 44.4);
    assert_eq!(
        cultures(baghdad.0, baghdad.1, bce(800.0)),
        vec!["Assyrians".to_string()]
    );
    let span = span_of(chron(), entry("mesopotamia-assyrians-bce2610"));
    assert_eq!(span.renewals, vec![bce(1392.0), bce(911.0)]);
    assert_eq!(span.end, Some(bce(609.0)));
    // Before the 1392 BCE renewal, the Mitanni's later start wins in their own region, Upper
    // Mesopotamia (the owner's 2026-12-03 split), and Baghdad keeps the Assyrians.
    assert_eq!(
        cultures(WASHUKANNI.0, WASHUKANNI.1, bce(1500.0)),
        vec!["Mitanni".to_string(), "Assyrians".to_string()]
    );
    assert_eq!(
        cultures(baghdad.0, baghdad.1, bce(1500.0)),
        vec!["Assyrians".to_string()]
    );
}

/// Tony, 2026-12-09: Cusco in 1526 captioned the Manteños Guancavilcas; the sheet's rows stop
/// at 960 CE. The Inca hold the Andes from 1438 to the Spanish taking of Cusco in 1533.
#[test]
fn cusco_is_inca_in_1526() {
    let (lat, lon) = (-13.5163, -71.9786);
    let at = |year: f64| cultures(lat, lon, YearsBp(2026.0 - year));
    assert_eq!(at(1526.0)[0], "Inca");
    assert!(at(1430.0).iter().all(|c| c != "Inca"));
    assert!(at(1600.0).iter().all(|c| c != "Inca"));
}

/// The later centuries (2026-12-09): the culture under a place at the stops after 960 CE.
#[test]
fn the_later_centuries_caption_their_cultures_at_the_stops() {
    let first = |lat: f64, lon: f64, year: f64| {
        cultures(lat, lon, YearsBp(2026.0 - year))
            .first()
            .cloned()
            .unwrap_or_default()
    };
    for (lat, lon, year, culture) in [
        (39.91, 116.39, 1526.0, "Ming"),
        (39.91, 116.39, 1776.0, "Qing"),
        (39.91, 116.39, 1929.0, "Republic of China"),
        (37.88, -4.78, 1026.0, "Al-Andalus"),
        (37.88, -4.78, 1776.0, "Spain"),
        (48.85, 2.35, 1526.0, "Kingdom of France"),
        (50.94, 6.96, 1776.0, "Holy Roman Empire"),
        (51.51, -0.13, 1776.0, "Great Britain"),
        (39.93, 32.85, 1526.0, "Ottoman Anatolia"),
        (30.05, 31.25, 1026.0, "Fatimids"),
        (28.61, 77.21, 1776.0, "Mughals"),
        (28.61, 77.21, 1929.0, "British Raj"),
        (15.33, 76.46, 1526.0, "Vijayanagara"),
        (16.77, -3.0, 1526.0, "Songhai empire"),
        (12.0, 8.52, 1776.0, "Hausa kingdoms"),
        (37.57, 126.98, 1776.0, "Joseon"),
        (35.01, 135.77, 1026.0, "Heian"),
        (35.68, 139.69, 1776.0, "Edo"),
        (19.43, -99.13, 1776.0, "New Spain"),
        (20.68, -88.57, 1026.0, "Postclassic Maya"),
        (42.36, -71.06, 1776.0, "Thirteen Colonies"),
        (43.05, -76.15, 1776.0, "Haudenosaunee"),
        (-38.14, 176.25, 1776.0, "Māori"),
    ] {
        assert_eq!(first(lat, lon, year), culture, "{lat}, {lon} in {year}");
    }
    // Cultures that came and went between stops are kept but caption no stop.
    assert_eq!(first(19.43, -99.13, 1400.0), "Aztecs");
    assert!(first(19.43, -99.13, 1526.0) != "Aztecs");
    // No culture is open at the present.
    for (lat, lon) in [
        (39.91, 116.39),
        (48.85, 2.35),
        (28.61, 77.21),
        (19.43, -99.13),
    ] {
        assert_eq!(first(lat, lon, 2026.0), "", "{lat}, {lon}");
    }
}

/// Harbour cities just off their region's simplified coast caption its culture (2026-12-09:
/// Istanbul, Venice, Mumbai, Sydney and New York captioned nothing), and the slack never carries
/// a culture across a land border or a strait onto a city its own region holds.
#[test]
fn harbour_cities_caption_their_culture_across_the_coastal_slack() {
    let first = |lat: f64, lon: f64, year: f64| {
        cultures(lat, lon, ce(year))
            .first()
            .cloned()
            .unwrap_or_default()
    };
    for (lat, lon, year, culture) in [
        (41.01, 28.98, 1526.0, "Ottoman Anatolia"),
        (45.44, 12.33, 1526.0, "Italian city-states"),
        (13.08, 80.27, 1776.0, "Carnatic sultanate"),
        (-36.85, 174.76, 1776.0, "Māori"),
        (18.94, 72.83, 1776.0, "British Bombay"),
        (22.28, 114.16, 1776.0, "Qing"),
        (55.68, 12.57, 1526.0, "Denmark–Norway"),
        (40.71, -74.0, 1776.0, "Thirteen Colonies"),
        (-33.86, 151.21, 1776.0, "first Australians"),
        (-33.92, 18.42, 1776.0, "Cape Colony"),
        (-12.97, -38.51, 1776.0, "Colonial Brazil"),
        // Held by its own region: England's coast across the strait doesn't reach it.
        (50.95, 1.86, 1776.0, "Kingdom of France"),
    ] {
        assert_eq!(first(lat, lon, year), culture, "{lat}, {lon} in {year}");
    }
    // Calais is French whatever England's coast across the strait; Strasbourg keeps the culture
    // of the region that holds it.
    let held = regions().containing(latlon_to_geo(48.58, 7.75));
    let by_coast = regions().containing_by_coast(latlon_to_geo(48.58, 7.75));
    assert_eq!(by_coast[..held.len()], held[..]);
    // The open ocean is still no region's.
    assert!(
        regions()
            .containing_by_coast(latlon_to_geo(-30.0, -15.0))
            .is_empty()
    );
}

/// The Greater Antilles after the Taíno (2026-12-09: Havana in 1776 had no caption): each
/// island's colony or state at each stop, Havana by the coastal slack.
#[test]
fn the_greater_antilles_caption_their_colonies_and_states() {
    let first = |lat: f64, lon: f64, year: f64| {
        cultures(lat, lon, ce(year))
            .first()
            .cloned()
            .unwrap_or_default()
    };
    for (lat, lon, year, culture) in [
        (23.13, -82.36, 1526.0, "Spanish Cuba"),
        (23.13, -82.36, 1776.0, "Spanish Cuba"),
        (23.13, -82.36, 1929.0, "Republic of Cuba"),
        (18.47, -69.89, 1526.0, "Spanish Hispaniola"),
        (18.47, -69.89, 1776.0, "Santo Domingo"),
        (18.47, -69.89, 1929.0, "Dominican Republic"),
        (19.0, -72.6, 1776.0, "Saint-Domingue"),
        (18.54, -72.34, 1929.0, "Haiti"),
        (18.0, -76.8, 1526.0, "Spanish Jamaica"),
        (18.0, -76.8, 1776.0, "Colony of Jamaica"),
        (18.2, -66.5, 1776.0, "Spanish Puerto Rico"),
        (18.2, -66.5, 1929.0, "US Puerto Rico"),
    ] {
        assert_eq!(first(lat, lon, year), culture, "{lat}, {lon} in {year}");
    }
}

/// A culture whose region bears its own name is placed by its sheet column's region instead, so
/// no caption says the name twice (Al-Andalus over Al-Andalus, 2026-12-09); a culture over a
/// region of another name keeps that region.
#[test]
fn a_caption_never_names_its_culture_twice() {
    let caption = |id: &str| caption_text(chron(), regions(), chron().get(entry(id)));
    assert!(caption("frangistan-al-andalus-ce711").starts_with("Al-Andalus · Frangistan · "));
    assert!(
        caption("north-america-thirteen-colonies-ce1607")
            .starts_with("Thirteen Colonies · North America · ")
    );
    assert!(caption("mesopotamia-sumer-bce3300").starts_with("Sumer · Mesopotamia · "));
    assert!(
        caption("frangistan-kingdom-of-france-ce987").starts_with("Kingdom of France · France · ")
    );
    for e in chron().entries() {
        let text = caption_text(chron(), regions(), e);
        let mut parts = text.split(" · ");
        let (subject, place) = (parts.next().unwrap(), parts.next().unwrap_or(""));
        assert!(!same_name(subject, place), "{text}");
    }
}

#[test]
fn american_heartlands_at_the_flight_stops() {
    use crate::settlement::{Style, Tier, coverage::family_at, styles::style_at};
    for (lat, lon, year, name, style, family) in [
        (
            36.06,
            -107.96,
            1026,
            "Ancestral Puebloans",
            Style::Packed,
            "pueblo",
        ),
        (
            33.43,
            -111.93,
            1026,
            "Hohokam",
            Style::Plaza,
            "north-american",
        ),
        (
            17.04,
            -96.77,
            520,
            "Zapotecs",
            Style::Plaza,
            "american-adobe-stone",
        ),
        (
            14.84,
            -89.14,
            520,
            "Mayans",
            Style::Plaza,
            "american-adobe-stone",
        ),
        (
            53.25,
            -132.08,
            1026,
            "Haida",
            Style::Longhouses,
            "northwest-plank",
        ),
        (
            19.50,
            -98.89,
            1526,
            "Nahua towns",
            Style::Plaza,
            "american-adobe-stone",
        ),
        (
            19.32,
            -98.21,
            1526,
            "Nahua towns",
            Style::Plaza,
            "american-adobe-stone",
        ),
        (
            19.063,
            -98.306,
            1526,
            "Nahua towns",
            Style::Plaza,
            "american-adobe-stone",
        ),
        (
            19.444,
            -96.405,
            1526,
            "Totonacs",
            Style::Plaza,
            "american-adobe-stone",
        ),
        (
            15.01,
            -91.17,
            1526,
            "Highland Maya",
            Style::Plaza,
            "american-adobe-stone",
        ),
        (4.60, -74.08, 1526, "Muisca", Style::Ring, "chibchan"),
        (
            15.43,
            -61.32,
            1526,
            "Kalinago",
            Style::Ring,
            "tropical-lowlands",
        ),
        (47.3, -101.4, 1026, "Plains peoples", Style::Ring, "plains"),
    ] {
        let geo = latlon_to_geo(lat, lon);
        let age = YearsBp::of_year(year);
        assert_eq!(
            cultures(lat, lon, age).first().map(String::as_str),
            Some(name),
            "{lat}, {lon} in {year}"
        );
        assert_eq!(style_at(geo, age, Tier::Town), style, "{name}");
        assert_eq!(family_at(geo, age, Tier::Town, style), family, "{name}");
    }
    assert_eq!(
        style_at(latlon_to_geo(19.433, -99.133), ce(1526.0), Tier::Town),
        Style::Colonial
    );
    assert_eq!(cultures(19.433, -99.133, ce(1526.0))[0], "New Spain");
    assert_eq!(cultures(36.46, -116.87, ce(1526.0))[0], "Timbisha Shoshone");
    assert_eq!(cultures(42.35, -71.06, ce(1526.0))[0], "Massachusett");
    for (lat, lon, year, wrong) in [
        (21.0, -89.0, 940.0, "Zapotecs"),
        (64.5, -165.4, 520.0, "Dorset"),
        (18.5, -69.9, 750.0, "Marajoara"),
        (-13.52, -71.97, 1026.0, "Chimú"),
    ] {
        assert!(!cultures(lat, lon, ce(year)).iter().any(|n| n == wrong));
    }
}

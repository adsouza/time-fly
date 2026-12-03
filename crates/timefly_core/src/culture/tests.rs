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

const LIMA: (f64, f64) = (-12.05, -77.04);
const MOHENJO_DARO: (f64, f64) = (27.33, 68.14);
const LUXOR: (f64, f64) = (25.70, 32.65);
const JERUSALEM: (f64, f64) = (31.78, 35.22);
const KNOSSOS: (f64, f64) = (35.30, 25.16);
const STOCKHOLM: (f64, f64) = (59.33, 18.07);
const POVERTY_POINT: (f64, f64) = (32.64, -91.41);
const YOSEMITE: (f64, f64) = (37.72, -119.64);
const MECCA: (f64, f64) = (21.42, 39.83);

#[test]
fn the_andes_at_849_850_851_ce() {
    let ages = [ce(849.0), ce(850.0), ce(851.0)];
    let want = ["Sicán", "Manteños Guancavilcas", "Manteños Guancavilcas"];
    let up: Vec<_> = ages.iter().map(|&a| cultures(LIMA.0, LIMA.1, a)).collect();
    let down: Vec<_> = ages
        .iter()
        .rev()
        .map(|&a| cultures(LIMA.0, LIMA.1, a))
        .collect();
    for (i, w) in want.iter().enumerate() {
        assert_eq!(up[i], vec![w.to_string()], "at {:?}", ages[i]);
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
    let at = |age| culture_at(chron(), regions(), latlon_to_geo(LIMA.0, LIMA.1), age);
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
    // Peoples still here keep their spans.
    assert_eq!(
        cultures(MECCA.0, MECCA.1, YearsBp(0.0)),
        vec!["Muslims".to_string()]
    );
    // Every civilization either ends (by date, End or successor) or is on the list of those
    // still here.
    let still_here = [
        "australia-first-australians-bce48000",
        "maghreb-berbers-bce9670",
        "north-america-haida-bce8000",
        "north-america-makah-bce2000",
        "southern-africa-bantu-farmers-ce300",
        "arabia-muslims-ce622",
        "east-africa-swahili-towns-ce800",
    ];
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
        ("andes-collapse-bce1800", "End of Caral · Andes · 1800 BCE"),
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
    assert_eq!(c.entries().len(), 278);
    for e in c.entries() {
        assert!(r.id(&e.region).is_some(), "{} column {}", e.id, e.region);
        assert!(r.id(&e.polygon).is_some(), "{} polygon {}", e.id, e.polygon);
    }
    assert_eq!(r.all().len(), 34);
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
    assert_eq!(ids, ["aegean", "frangistan"]);
}

#[test]
fn phases_renew_their_span() {
    // Mesopotamia at 800 BCE: the Assyrians, renewed in 911 BCE, rather than older spans still
    // open (the Mitanni of 1550 BCE; the Kassites are an admixture).
    let baghdad = (33.3, 44.4);
    assert_eq!(
        cultures(baghdad.0, baghdad.1, bce(800.0)),
        vec!["Assyrians".to_string()]
    );
    let span = span_of(chron(), entry("mesopotamia-assyrians-bce2610"));
    assert_eq!(span.renewals, vec![bce(1392.0), bce(911.0)]);
    assert_eq!(span.end, Some(bce(609.0)));
    // Before the 1392 BCE renewal, a later start wins.
    assert_eq!(
        cultures(baghdad.0, baghdad.1, bce(1500.0)),
        vec!["Mitanni".to_string()]
    );
}

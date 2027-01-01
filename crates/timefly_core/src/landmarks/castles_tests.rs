use super::*;
use crate::geo::{geo_to_render, latlon_to_geo};
use crate::landmarks::types::LandmarkType;
use crate::landmarks::{for_region, standing_at};
use crate::region::grid::RegionSpec;

fn sample(qid: &str, style: CastleStyle, built: i32, approx: u8, fame_rank: u32) -> Row {
    let idx = CastleStyle::ALL.iter().position(|s| *s == style).unwrap() as u8;
    Row(
        qid.into(),
        "Test".into(),
        idx,
        48.5,
        10.5,
        built,
        approx,
        fame_rank,
    )
}

#[test]
fn bce_undated_and_ruin_dates_follow_rules() {
    let bce = entry(&sample("Q100", CastleStyle::Fortress, -700, 1, 10));
    assert_eq!(bce.stages[0].state, State::Built);
    assert_eq!(bce.stages[0].from, CalendarYear(-699));
    assert_eq!(bce.stages[0].caption, "fortress (built c. 700 BCE)");
    assert!(standing_at(&bce, CalendarYear(-700).age()).is_none());
    assert!(standing_at(&bce, CalendarYear(-699).age()).is_some());

    let ruin = entry(&sample("Q101", CastleStyle::Ruin, 1180, 0, 200));
    assert_eq!(ruin.stages.len(), 1);
    assert_eq!(ruin.stages[0].state, State::Ruined);
    assert_eq!(ruin.stages[0].from, CalendarYear(1180));
    assert_eq!(ruin.stages[0].caption, "ruins (founded 1180 CE)");
    assert!(standing_at(&ruin, CalendarYear(1100).age()).is_none());
    assert!(standing_at(&ruin, CalendarYear(1200).age()).is_some());
    assert!(standing_at(&ruin, CalendarYear::PRESENT.age()).is_some());

    let undated = entry(&sample("Q102", CastleStyle::Palace, 0, 0, 5000));
    assert_eq!(undated.stages[0].from, CalendarYear::PRESENT);
    assert_eq!(undated.stages[0].caption, "palace (date unknown)");
    assert!(standing_at(&undated, CalendarYear(1991).age()).is_none());
    assert!(standing_at(&undated, CalendarYear::PRESENT.age()).is_some());
}

#[test]
fn bad_rows_are_rejected() {
    let good = sample("Q42", CastleStyle::Castle, 1200, 0, 1);
    assert_eq!(check(&good), Ok(()));
    type Spoil = fn(&mut Row);
    let cases: [(Spoil, &str); 6] = [
        (|r| r.0 = "42".into(), "bad qid"),
        (|r| r.1 = "  ".into(), "no name"),
        (|r| r.2 = 9, "no such style"),
        (|r| r.3 = 90.0, "off the map"),
        (|r| r.5 = 2050, "founding date out of range"),
        (
            |r| {
                r.5 = 0;
                r.6 = 1;
            },
            "bad approx flag",
        ),
    ];
    for (spoil, want) in cases {
        let mut bad = good.clone();
        spoil(&mut bad);
        assert_eq!(check(&bad), Err(want));
    }
    assert!(matches!(parse("{}"), Err(CastlesError::Malformed(_))));
}

#[test]
fn shipped_table_validates_has_all_styles_and_deduplicates_named_landmarks() {
    let entries = &shipped().entries;
    assert!(entries.len() > 9_000, "{}", entries.len());
    for style in CastleStyle::ALL {
        assert!(
            entries.iter().any(|e| e.category == style.name()),
            "missing style {style:?}"
        );
    }
    for e in entries {
        assert!(is_generic(e));
        assert_eq!(e.tier, 2);
        assert_eq!(e.kind, Kind::Schematic);
        assert_eq!(e.stages.len(), 1);
        match e.category.as_str() {
            "castle" | "fortress" | "palace" => assert_eq!(LandmarkType::of(e), LandmarkType::Fort),
            "ruin" => assert_eq!(LandmarkType::of(e), LandmarkType::Ancient),
            other => panic!("unexpected category {other}"),
        }
    }
    // Covered named landmarks, Great Wall / Hadrian's Wall, and Venetian canal-side palazzi stay out.
    for absent in [
        "castle-q12501",
        "castle-q57357",
        "castle-q201428",
        "castle-q62378",
        "castle-q615079",
        "castle-q1265593",
    ] {
        assert!(entries.iter().all(|e| e.id != absent), "{absent} leaked in");
    }
    let venice = RegionSpec::new(
        geo_to_render(latlon_to_geo(45.4372, 12.3320)),
        CalendarYear::PRESENT.age(),
        0,
    );
    assert!(
        for_region(&venice)
            .iter()
            .filter(|p| is_generic(p.entry))
            .all(|p| p.centre.length() > 300.0),
        "generic castle overlapped Venice's surveyed canal houses"
    );
    // Windsor Castle is present from 1070 CE.
    let windsor = entries
        .iter()
        .find(|e| e.id == "castle-q42646")
        .expect("Windsor Castle");
    assert_eq!(windsor.stages[0].from, CalendarYear(1070));
    let spec_before = RegionSpec::new(
        geo_to_render(latlon_to_geo(51.48389, -0.60444)),
        CalendarYear(1000).age(),
        0,
    );
    let spec_after = RegionSpec::new(
        geo_to_render(latlon_to_geo(51.48389, -0.60444)),
        CalendarYear(1200).age(),
        0,
    );
    assert!(
        for_region(&spec_before)
            .iter()
            .all(|p| p.entry.id != "castle-q42646")
    );
    assert!(
        for_region(&spec_after)
            .iter()
            .any(|p| p.entry.id == "castle-q42646")
    );
}

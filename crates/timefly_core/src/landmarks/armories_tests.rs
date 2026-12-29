use super::*;
use crate::deep_time::YearsBp;
use crate::geo::{geo_to_render, latlon_to_geo};
use crate::landmarks as lm;
use crate::region::grid::RegionSpec;

fn rows() -> Vec<Row> {
    parse(shipped_text()).unwrap()
}

/// The armories that the region round a place lists in `year`.
fn standing(at: [f64; 2], year: i32) -> Vec<String> {
    let spec = RegionSpec::new(
        geo_to_render(latlon_to_geo(at[0], at[1])),
        YearsBp::of_year(year),
        7,
    );
    let placed = lm::for_region(&spec);
    let ours = placed.iter().filter(|p| p.entry.group == GROUP);
    ours.map(|p| p.entry.id.clone()).collect()
}

fn stands(id: &str, year: i32) -> bool {
    let row = rows().into_iter().find(|r| r.id == id).unwrap();
    standing(row.anchor, year).contains(&format!("armory-{id}"))
}

#[test]
fn every_row_is_an_uncaptioned_armory_in_the_united_states() {
    let rows = rows();
    assert!(rows.len() >= 75, "{}", rows.len());
    for r in &rows {
        assert!((24.0..49.5).contains(&r.anchor[0]), "{}", r.id);
        assert!((-125.0..-66.0).contains(&r.anchor[1]), "{}", r.id);
        assert!(
            (1877..1930).contains(&r.built.0) || r.hall == 0.,
            "{}",
            r.id
        );
    }
    // No named landmark stands on one, so every row is drawn.
    assert_eq!(shipped().entries.len(), rows.len());
    let generic = |e: &Entry| e.rank == GENERIC_RANK && e.group == GROUP;
    assert!(shipped().entries.iter().all(generic));
}

#[test]
fn armories_stand_for_their_own_years() {
    assert!(!stands("nyc-seventh-regiment", 1857));
    assert!(stands("nyc-seventh-regiment", 1929));
    assert!(stands("nyc-seventh-regiment", 2026));
    assert!(stands("chicago-first-regiment", 1929));
    assert!(!stands("chicago-first-regiment", 1991));
    // Squadron A lost its drill hall, and its front on Madison Avenue was kept.
    let front = "nyc-squadron-a-front";
    assert!(stands("nyc-squadron-a", 1929) && !stands(front, 1929));
    assert!(!stands("nyc-squadron-a", 1991) && stands(front, 1991));
}

#[test]
fn no_two_stand_on_the_same_ground_at_once() {
    let rows = rows();
    for (i, a) in rows.iter().enumerate() {
        for b in &rows[i + 1..] {
            let together = a.gone.is_none_or(|y| y > b.built) && b.gone.is_none_or(|y| y > a.built);
            assert!(
                !together || !shares_site(&entry(a), &entry(b)),
                "{} {}",
                a.id,
                b.id
            );
        }
    }
    for s in &super::super::stadiums::shipped().entries {
        let on = |r: &&Row| shares_site(&entry(r), s);
        assert_eq!(rows.iter().find(on).map(|r| &r.id), None, "{}", s.id);
    }
}

#[test]
fn a_faulty_table_is_refused_with_the_row_and_the_reason() {
    let row = r#"{"id": "a", "name": "A", "city": "C", "anchor": [40.0, -75.0], "faces_deg": 10,
        "size_m": [60, 40], "built": 1890, "masonry": "red", "roof": "vault", "head_m": 15,
        "floors": 3, "towers": [{"plan": "round", "at": [-1, 0],
        "half_m": 3, "height_m": 20}], "kind": "surveyed", "sources": ["s"]}"#;
    let table = |rows: &str| format!(r#"{{"version": 1, "armories": [{rows}]}}"#);
    assert_eq!(parse(&table(row)).unwrap().len(), 1);
    let refused = |rows: &str, why: &str| {
        let Refused(id, said) = parse(&table(rows)).unwrap_err();
        assert_eq!(id, "a", "{said}");
        assert!(said.contains(why), "{said}");
    };
    for (from, to, why) in [
        ("[60, 40]", "[60, 400]", "size_m"),
        ("40.0", "140.0", "anchor"),
        (r#""faces_deg": 10"#, r#""faces_deg": 360"#, "bearing"),
        (r#""head_m": 15"#, r#""head_m": 61"#, "head house"),
        (r#""floors": 3"#, r#""floors": 9"#, "floors"),
        ("[-1, 0]", "[-2, 0]", "tower"),
        // A turret hangs from a wall, not from its own top; and a square tower stands on the ground.
        (r#""half_m": 3"#, r#""half_m": 3, "from_m": 19"#, "tower"),
        (
            r#""plan": "round""#,
            r#""plan": "square", "from_m": 8"#,
            "tower",
        ),
        (r#""half_m": 3"#, r#""half_m": 3, "turrets": true"#, "tower"),
        (
            r#""head_m": 15"#,
            r#""head_m": 31, "twin": true"#,
            "head house",
        ),
        ("1890", r#"1890, "gone": 1880"#, "gone"),
        (r#""floors""#, r#""gate": 2, "floors""#, "gate"),
        (r#"["s"]"#, r#"[" "]"#, "source"),
    ] {
        refused(&row.replacen(from, to, 1), why);
    }
    refused(&format!("{row}, {row}"), "duplicate");
    assert!(parse(r#"{"version": 2, "armories": []}"#).is_err());
    assert!(parse("{").is_err());
    assert!(parse(&table(&row.replacen(r#""id""#, r#""wings": 2, "id""#, 1))).is_err());
}

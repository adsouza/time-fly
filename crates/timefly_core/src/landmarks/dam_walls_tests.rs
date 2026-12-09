use super::*;

#[test]
fn the_shipped_walls_validate_and_stand_from_their_reservoirs_fill_year() {
    let (rows, _) = parse(shipped_text()).expect("the shipped walls validate");
    assert!(rows.len() > 300, "{} walls", rows.len());
    // The reservoir table's rows, read as data (landmarks don't reach into hydrology).
    let table: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../data/hydrology/reservoir_lakes.json"
    ))
    .unwrap();
    let lakes = table["reservoirs"].as_array().unwrap();
    for r in &rows {
        let lake = lakes
            .iter()
            .find(|l| l["gdw_id"] == r.gdw_id)
            .unwrap_or_else(|| panic!("GDW {} is a listed reservoir", r.gdw_id));
        assert_eq!(
            i64::from(r.built),
            lake["fill_year"].as_i64().unwrap(),
            "{}",
            r.dam
        );
        // The crest stands above the water it holds back, by a freeboard of at most 8 m.
        let free = r.crest_m - lake["level_m"].as_f64().unwrap();
        assert!((1.9..=8.1).contains(&free), "{}: {free} m", r.dam);
    }
    // A narrow, high wall in a gorge is concrete; a long low one an embankment.
    let hoover = rows.iter().find(|r| r.dam == "Hoover").unwrap();
    assert_eq!(hoover.style, Style::Concrete);
    let garrison = rows.iter().find(|r| r.dam == "Garrison Dam").unwrap();
    assert_eq!(garrison.style, Style::Embankment);
    assert!(shipped().entries.iter().all(is_generic));
}

#[test]
fn a_wall_draws_as_the_dam_model_on_its_riverbed() {
    let text = shipped_text();
    let (rows, sources) = parse(text).unwrap();
    let r = rows.iter().find(|r| r.style == Style::Embankment).unwrap();
    let e = entry(r, &sources);
    assert_eq!(e.ground.kind, GroundKind::Fixed);
    assert_eq!(e.ground.height_m, Some(r.crest_m - r.height_m));
    assert_eq!(e.stages.len(), 1);
    assert_eq!(e.stages[0].from, r.built);
    assert_eq!(e.stages[0].model, "dam");
    assert_eq!(e.footprint.rect[0], r.length_m);
    let c = rows.iter().find(|r| r.style == Style::Concrete).unwrap();
    let e = entry(c, &sources);
    let p = &e.stages[0].params;
    assert_eq!(p["style"], "masonry");
    assert_eq!(p["material"], "concrete");
    let s: Vec<f64> = p["sluices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_f64().unwrap())
        .collect();
    assert!(s[2] + s[3] < c.height_m, "{s:?}");
}

#[test]
fn bad_walls_are_refused() {
    let table = |rows: &[&str]| {
        format!(
            r#"{{"version": 1, "description": "d", "sources": ["s"], "walls": [{}]}}"#,
            rows.join(", ")
        )
    };
    let row = |id: u32, length: f64| {
        format!(
            r#"{{"gdw_id": {id}, "dam": "D", "anchor": [10.0, 20.0], "yaw_deg": 90.0, "length_m": {length}, "crest_m": 105.0, "height_m": 40.0, "style": "embankment", "built": 1960}}"#
        )
    };
    let good = table(&[&row(1, 800.0), &row(2, 800.0)]);
    assert_eq!(parse(&good).unwrap().0.len(), 2);
    let dup = table(&[&row(1, 800.0), &row(1, 800.0)]);
    assert_eq!(
        parse(&dup).unwrap_err(),
        WallsError::Row(1, "duplicate GDW id")
    );
    let long = table(&[&row(3, 9000.0)]);
    assert!(matches!(parse(&long), Err(WallsError::Row(3, _))));
    let sourceless = good.replace(r#"["s"]"#, "[]");
    assert!(matches!(parse(&sourceless), Err(WallsError::Malformed(_))));
    assert!(parse("{}").is_err());
}

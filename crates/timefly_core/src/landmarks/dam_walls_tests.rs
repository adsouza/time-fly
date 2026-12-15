use super::*;

#[test]
fn the_shipped_walls_validate_and_stand_from_their_reservoirs_fill_year() {
    let (rows, _) = parse(shipped_text()).expect("the shipped walls validate");
    assert!(rows.len() > 150, "{} walls", rows.len());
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
            i64::from(r.built.get()),
            lake["fill_year"].as_i64().unwrap(),
            "{}",
            r.dam
        );
        // The crest stands above the water it holds back, by a freeboard of at most 8 m.
        let free = r.crest_m - lake["level_m"].as_f64().unwrap();
        assert!((1.9..=8.1).contains(&free), "{}: {free} m", r.dam);
    }
    // A narrow, high wall in a gorge is concrete; a long low one an embankment.
    let xilodu = rows.iter().find(|r| r.dam == "Xilodu").unwrap();
    assert_eq!(xilodu.style, Style::Concrete);
    assert!(rows.iter().any(|r| r.style == Style::Embankment));
    assert!(shipped().entries.iter().all(is_generic));
    // The Hoover Dam is a named landmark with its own gorge, so it has no generated wall.
    assert!(rows.iter().all(|r| r.dam != "Hoover"));
}

#[test]
fn every_wall_stands_on_the_floor_of_its_gorge() {
    let (rows, _) = parse(shipped_text()).unwrap();
    // The gorge table, read as data (landmarks don't reach into works).
    let table: serde_json::Value =
        serde_json::from_str(include_str!("../../../../data/hydrology/gorges.json")).unwrap();
    let gorges = table["gorges"].as_array().unwrap();
    for r in &rows {
        let id = format!("gdw-{}", r.gdw_id);
        let g = gorges
            .iter()
            .find(|g| g["id"] == id.as_str())
            .unwrap_or_else(|| panic!("{}: no gorge {id}", r.dam));
        let at = g["points"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| {
                p.as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_f64().unwrap())
                    .collect::<Vec<_>>()
            })
            .find(|p| (p[0] - r.anchor[0]).abs() < 1e-6 && (p[1] - r.anchor[1]).abs() < 1e-6)
            .unwrap_or_else(|| panic!("{}: its anchor is a point of {id}", r.dam));
        assert!(
            (r.crest_m - r.height_m - at[2]).abs() < 0.11,
            "{}: wall base {} on floor {}",
            r.dam,
            r.crest_m - r.height_m,
            at[2]
        );
    }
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
    assert_eq!(e.stages[0].model(), "dam");
    assert_eq!(e.footprint.rect[0], r.length_m);
    let c = rows.iter().find(|r| r.style == Style::Concrete).unwrap();
    let e = entry(c, &sources);
    let crate::landmarks::params::Params::Dam(p) = &e.stages[0].params else {
        panic!("a dam");
    };
    assert_eq!(
        p.style,
        crate::landmarks::params::bridges::DamStyle::Masonry
    );
    assert_eq!(
        p.finish,
        crate::landmarks::params::bridges::DamFinish::Concrete
    );
    let s: Vec<f64> = p.sluices.unwrap().iter().map(|&v| f64::from(v)).collect();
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

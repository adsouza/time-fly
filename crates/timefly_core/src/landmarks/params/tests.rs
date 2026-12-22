use super::*;
use serde_json::json;

fn parse(model: &str, params: Value) -> Result<Params, ReadError> {
    let Value::Object(map) = params else {
        panic!("params are an object");
    };
    Params::parse(model, map)
}

#[test]
fn every_shipped_stage_parses_into_its_model() {
    let table = crate::landmarks::table::shipped();
    let stages: usize = table.entries.iter().map(|e| e.stages.len()).sum();
    assert!(stages > 1500, "{stages}");
    for e in &table.entries {
        for s in &e.stages {
            assert!(!s.model().is_empty(), "{}", e.id);
        }
    }
}

/// A model that draws a surveyed site names it, and a ground lattice has a positive spacing.
#[test]
fn every_shipped_site_name_and_ground_step_is_usable() {
    let table = crate::landmarks::table::shipped();
    let (mut sites, mut steps) = (0, 0);
    for e in &table.entries {
        for s in &e.stages {
            if let Some(site) = s.params.site() {
                assert!(!site.is_empty(), "{}", e.id);
                sites += 1;
            }
            if let Some(step) = s.params.ground_step_m() {
                assert!(step.is_finite() && step > 0.0, "{} steps {step} m", e.id);
                steps += 1;
            }
        }
    }
    assert!(
        sites > 100 && steps > 0,
        "{sites} sites, {steps} ground steps"
    );
}

#[test]
fn an_unknown_model_a_stray_key_or_a_wrong_type_is_a_table_error() {
    assert!(parse("no_such_model", json!({})).is_err());
    let pyramid = json!({"base_m": 230.0, "height_m": 146.0, "casing": "smooth"});
    assert!(parse("pyramid", pyramid.clone()).is_ok());
    let mut stray = pyramid.clone();
    stray["heigth_m"] = json!(140.0);
    let err = parse("pyramid", stray).unwrap_err().to_string();
    assert!(err.contains("pyramid") && err.contains("heigth_m"), "{err}");
    let mut wrong = pyramid.clone();
    wrong["casing"] = json!("gilded");
    assert!(parse("pyramid", wrong).is_err());
    let mut missing = pyramid;
    missing.as_object_mut().unwrap().remove("base_m");
    assert!(parse("pyramid", missing).is_err());
}

#[test]
fn models_name_themselves_as_the_table_writes_them() {
    let eye = parse("london-eye", json!({})).unwrap();
    assert_eq!(eye.model(), "london-eye");
    let site = parse("world_site", json!({"site": "x", "phase": "ruin"})).unwrap();
    assert_eq!(
        (site.model(), site.site(), site.phase()),
        ("world_site", Some("x"), Some("ruin"))
    );
}

#[test]
fn seeds_written_as_whole_floats_parse() {
    let row = json!({"ahu_m": [20.0, 4.0, 1.5], "moai_m": [5.0], "pose": "standing",
        "face": "left", "seed": 7.0});
    let Params::MoaiRow(p) = parse("moai_row", row.clone()).unwrap() else {
        panic!("a moai row");
    };
    assert_eq!(p.seed, 7);
    let mut frac = row;
    frac["seed"] = json!(7.5);
    assert!(parse("moai_row", frac).is_err());
}

#[test]
fn menkaures_gash_is_read() {
    let menkaure = crate::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "giza-menkaure")
        .unwrap();
    assert!(menkaure.stages.iter().any(|s| matches!(
        &s.params,
        Params::Pyramid(p) if p.gash.as_deref() == Some("north")
    )));
}

//! Stage params as JSON, for tests written against the table's text: parse a model's JSON
//! params, or change a shipped stage's JSON and build the result.

use crate::Seat;
use std::collections::HashMap;
use std::sync::LazyLock;
use timefly_core::landmarks::params::Params;
use timefly_core::landmarks::table;

/// A stage's params for `model` from JSON, for tests: panics, naming the model, where they
/// don't parse.
pub fn parse(model: &str, params: serde_json::Value) -> Params {
    let serde_json::Value::Object(map) = params else {
        panic!("{model}: params are not an object");
    };
    Params::parse(model, map).unwrap_or_else(|e| panic!("{e}"))
}

/// For tests written against a stage's JSON params: `params` parsed as `T`, with the street
/// ends a test sets under `approach_end_m` and the ground under `ground_grid_m` taken out
/// into the seat, as the shell seats a landmark on fixed ground; `None` where they don't parse, as such a stage fails to load.
pub fn from_json<T: serde::de::DeserializeOwned>(
    params: &serde_json::Map<String, serde_json::Value>,
) -> Option<(T, Seat)> {
    let mut p = params.clone();
    let ends = p
        .remove("approach_end_m")
        .and_then(|v| serde_json::from_value(v).ok());
    let ground = match p.remove("ground_grid_m") {
        Some(g) => Some(serde_json::from_value(g).ok()?),
        None => None,
    };
    let typed = serde_json::from_value(serde_json::Value::Object(p)).ok()?;
    let seat = Seat {
        approach_end_m: ends,
        ground,
    };
    Some((typed, seat))
}

/// A shipped stage's params as the table's JSON gives them, for tests that change them and
/// build the result ([`from_json`]).
pub trait ShippedJson {
    fn json(&self) -> serde_json::Map<String, serde_json::Value>;
}

/// Each shipped stage's `params`, by the stage's own address: the table never moves.
static PARAMS: LazyLock<HashMap<usize, serde_json::Map<String, serde_json::Value>>> =
    LazyLock::new(|| {
        let raw: serde_json::Value =
            serde_json::from_str(table::shipped_text()).expect("the shipped table is JSON");
        let all = raw["entries"].as_array().expect("the shipped entries");
        let by_id: HashMap<_, _> = all.iter().map(|r| (r["id"].as_str(), r)).collect();
        let entries = table::shipped().entries.iter();
        let stages = entries.flat_map(|e| {
            let raw = by_id.get(&Some(e.id.as_str()));
            let raw = raw.expect("the entry in the shipped JSON");
            e.stages.iter().enumerate().map(move |(i, stage)| {
                let params = raw["stages"][i]["params"].as_object();
                let params = params.expect("a stage's params are an object");
                (std::ptr::from_ref(stage).addr(), params.clone())
            })
        });
        stages.collect()
    });

impl ShippedJson for timefly_core::landmarks::Stage {
    fn json(&self) -> serde_json::Map<String, serde_json::Value> {
        PARAMS
            .get(&std::ptr::from_ref(self).addr())
            .expect("a stage of the shipped table")
            .clone()
    }
}

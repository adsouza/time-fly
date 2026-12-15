//! Stage params as JSON, for tests written against the table's text: parse a model's JSON
//! params, or change a shipped stage's JSON and build the result.

use super::Seat;
use timefly_core::landmarks::params::Params;

/// A stage's params for `model` from JSON, for tests: panics, naming the model, where they
/// don't parse.
pub(crate) fn parse(model: &str, params: serde_json::Value) -> Params {
    let serde_json::Value::Object(map) = params else {
        panic!("{model}: params are not an object");
    };
    Params::parse(model, map).unwrap_or_else(|e| panic!("{e}"))
}

/// For tests written against a stage's JSON params: `params` parsed as `T`, with the street
/// ends a test sets under `approach_end_m` and the ground under `ground_grid_m` taken out
/// into the seat, as the shell seats a landmark on fixed ground; `None` where they don't parse, as such a stage fails to load.
pub(crate) fn from_json<T: serde::de::DeserializeOwned>(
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
pub(crate) trait ShippedJson {
    fn json(&self) -> serde_json::Map<String, serde_json::Value>;
}

impl ShippedJson for timefly_core::landmarks::Stage {
    fn json(&self) -> serde_json::Map<String, serde_json::Value> {
        use timefly_core::landmarks::table;
        static RAW: std::sync::LazyLock<serde_json::Value> = std::sync::LazyLock::new(|| {
            serde_json::from_str(table::shipped_text()).expect("the shipped table is JSON")
        });
        for e in &table::shipped().entries {
            if let Some(i) = e.stages.iter().position(|s| std::ptr::eq(s, self)) {
                let raw = RAW["entries"]
                    .as_array()
                    .and_then(|all| all.iter().find(|r| r["id"] == e.id.as_str()))
                    .expect("the entry in the shipped JSON");
                return raw["stages"][i]["params"]
                    .as_object()
                    .expect("a stage's params are an object")
                    .clone();
            }
        }
        panic!("not a stage of the shipped table")
    }
}

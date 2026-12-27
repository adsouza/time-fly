//! A site file dates its parts and `landmarks.json` dates the stages, each drawn in a year of its
//! own: at every stop of the slider the two must agree on what stands.

use serde_json::Value;
use timefly_core::deep_time::StopCatalog;
use timefly_core::landmarks::{standing_at, table};
use timefly_landmarks_kit::test_json::ShippedJson;

fn read(name: &str) -> Value {
    let path = format!(
        "{}/../../data/landmarks/sites/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}")))
        .unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// Every dated thing under `v`: where it is, and the years it stands from and until.
fn spans(v: &Value, at: &str, out: &mut Vec<(String, i64, i64)>) {
    match v {
        Value::Object(map) => {
            let year = |k: &str| map.get(k).and_then(Value::as_i64);
            let (from, until) = (year("from"), year("until").or(year("to")));
            if from.is_some() || until.is_some() {
                let (from, until) = (from.unwrap_or(i64::MIN), until.unwrap_or(i64::MAX));
                out.push((at.to_string(), from, until));
            }
            for (k, v) in map {
                spans(v, &format!("{at}/{k}"), out);
            }
        }
        Value::Array(all) => {
            for (i, v) in all.iter().enumerate() {
                spans(v, &format!("{at}/{i}"), out);
            }
        }
        _ => {}
    }
}

#[test]
fn the_stages_draw_each_stops_own_parts() {
    let [versailles, landscapes, precincts] =
        ["versailles", "landscapes", "historic-precincts"].map(read);
    let plans = ["osaka-castle", "edo-castle"].map(|id| (id, read(id)));
    let own = ["hagia-sophia", "st-pauls", "westminster"].map(|id| (id, read(id)));
    let (mut checked, mut wrong) = (0, Vec::new());
    // The early Kaaba's stage draws only its own part of Mecca's file.
    for entry in table::shipped()
        .entries
        .iter()
        .filter(|e| e.id != "kaaba-early")
    {
        for stop in StopCatalog::shipped().stops() {
            let Some(stage) = standing_at(entry, stop.age) else {
                continue;
            };
            let params = stage.json();
            let text = |k: &str| params.get(k).and_then(Value::as_str);
            let year = |k: &str| params.get(k).and_then(Value::as_i64);
            let Some(site) = text("site") else { continue };
            let plan = plans.iter().find(|(id, _)| *id == site).map(|(_, p)| p);
            // The site's part of its file, and the year the stage draws it in.
            let drawn = if let Some(pad) = text("pad") {
                let pads = versailles["pads"].as_array().expect("Versailles's pads");
                let pad = pads.iter().find(|p| p["name"] == pad);
                Some((pad.expect("the stage's pad"), year("year")))
            } else if let Some(plan) = plan {
                Some((plan, text("phase").and_then(|p| plan["phases"][p].as_i64())))
            } else if let Some(own) = own.iter().find(|(id, _)| *id == site) {
                Some((&own.1, year("year")))
            } else {
                [&landscapes, &precincts]
                    .into_iter()
                    .find_map(|file| file.get(site))
                    .zip(year("phase").or(year("year")))
                    .map(|(parts, y)| (parts, Some(y)))
            };
            let Some((parts, year)) = drawn else { continue };
            let year = year.unwrap_or_else(|| panic!("{}: no year to draw {site} in", entry.id));
            let now = i64::from(stop.age.year().0);
            let mut dated = Vec::new();
            spans(parts, site, &mut dated);
            checked += dated.len();
            for (at, from, until) in dated {
                let stands = |y| (from..until).contains(&y);
                if stands(year) != stands(now) {
                    wrong.push(format!("{} at {now}, drawn as in {year}: {at}", entry.id));
                }
            }
        }
    }
    assert!(checked > 10_000, "{checked} dated parts read");
    assert!(
        wrong.is_empty(),
        "add a stage to landmarks.json for each date:\n{}",
        wrong.join("\n")
    );
}

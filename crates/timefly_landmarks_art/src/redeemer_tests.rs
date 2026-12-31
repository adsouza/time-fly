use timefly_core::deep_time::CalendarYear;
use timefly_core::landmarks::table::shipped;

use super::*;
use crate::models::ShippedJson;
use serde_json::{Map, Value};

/// [`super::summit_statue`] from JSON params, `None` where they don't parse.
fn summit_statue(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, _) = crate::models::from_json(p)?;
    super::summit_statue(&t, lod)
}

fn params(from: i32) -> Map<String, Value> {
    shipped()
        .entries
        .iter()
        .find(|e| e.id == "christ-the-redeemer")
        .expect("the entry")
        .stages
        .iter()
        .find(|s| s.from == CalendarYear(from))
        .expect("that stage")
        .json()
}

fn top(m: &Model) -> f32 {
    m.triangles()
        .flatten()
        .map(|p| p.y)
        .fold(f32::MIN, f32::max)
}

fn hits(m: &Model, p: Vec3) -> bool {
    m.colliders
        .iter()
        .any(|c| ((p - c.centre).abs() - c.half).max_element() <= 0.0)
}

#[test]
fn every_stage_builds_inside_its_footprint() {
    let e = shipped()
        .entries
        .iter()
        .find(|e| e.id == "christ-the-redeemer")
        .unwrap();
    let [l, w] = e.footprint.rect;
    for s in &e.stages {
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let m = summit_statue(&s.json(), lod).unwrap_or_else(|| panic!("{} builds", s.from));
            assert!(
                m.triangles()
                    .flatten()
                    .all(|p| f64::from(p.x.abs()) <= l / 2.0 && f64::from(p.z.abs()) <= w / 2.0),
                "{} leaves its footprint",
                s.from
            );
            assert!(m.triangles().count() < 40_000, "{}", s.from);
        }
    }
}

#[test]
fn the_statue_stands_thirty_metres_on_its_pedestal_on_the_summit() {
    let site = Site::named("corcovado").unwrap();
    assert!((site.summit_m - 704.0).abs() < 0.01);
    let bare = summit_statue(&params(1500), Lod::Full).unwrap();
    assert!((top(&bare) - site.summit_m).abs() < 0.01);
    let built = summit_statue(&params(1931), Lod::Full).unwrap();
    let crown = site.summit_m + PEDESTAL_M[1] + FIGURE_M;
    assert!((top(&built) - crown).abs() < 0.3, "{}", top(&built));
    // The arms reach 14 m either side.
    let reach = built
        .triangles()
        .flatten()
        .filter(|p| p.y > site.summit_m + PEDESTAL_M[1])
        .map(|p| p.z.abs())
        .fold(0.0, f32::max);
    assert!((reach - SPAN_M / 2.0).abs() < 0.3, "{reach}");
    assert!(hits(&built, Vec3::new(0.0, site.summit_m + 20.0, 0.0)));
    assert!(hits(&built, Vec3::new(0.0, crown - 7.0, 12.0)));
    // While it rose, a shorter grey frame in its scaffold.
    let rising = summit_statue(&params(1922), Lod::Full).unwrap();
    assert!(top(&rising) < crown - 8.0 && top(&rising) > site.summit_m + PEDESTAL_M[1] + 10.0);
}

#[test]
fn the_peak_is_granite_above_and_forest_below() {
    let m = summit_statue(&params(1500), Lod::Mid).unwrap();
    let ys = |colour: [u8; 3]| -> Vec<f32> {
        m.meshes()
            .iter()
            .filter(|(c, _)| *c == colour)
            .flat_map(
                |(_, mesh)| match mesh.attribute(bevy_mesh::Mesh::ATTRIBUTE_POSITION) {
                    Some(bevy_mesh::VertexAttributeValues::Float32x3(p)) => p.clone(),
                    _ => Vec::new(),
                },
            )
            .map(|p| p[1])
            .collect()
    };
    let granite: Vec<f32> = m
        .meshes()
        .iter()
        .map(|(c, _)| *c)
        .filter(|c| c[0] > 100 && c[0] < 160 && c[1] > 100)
        .flat_map(&ys)
        .collect();
    let forest = ys(FOREST);
    // The share of bare granite high on the peak and on its lower slopes (above the foot).
    let share = |lo: f32, hi: f32| {
        let g = granite.iter().filter(|y| (lo..hi).contains(*y)).count() as f32;
        let f = forest.iter().filter(|y| (lo..hi).contains(*y)).count() as f32;
        g / (g + f).max(1.0)
    };
    let (high, low) = (share(600.0, 704.0), share(260.0, 450.0));
    assert!(high > 0.15 && high > 1.5 * low, "{high} {low}");
    // Something to stand on all the way up.
    assert!(hits(&m, Vec3::new(0.0, 650.0, 0.0)));
}

#[test]
fn bad_parameters_make_no_model() {
    let mut p = params(1931);
    p.insert("statue".into(), "gold".into());
    assert!(summit_statue(&p, Lod::Full).is_none());
    let mut p = params(1931);
    p.insert("site".into(), "sugarloaf".into());
    assert!(summit_statue(&p, Lod::Full).is_none());
    let mut p = params(1931);
    p.insert("approach_end_m".into(), serde_json::json!([600.0, 600.0]));
    assert!(summit_statue(&p, Lod::Full).is_some());
}

#[test]
fn the_rim_sinks_under_the_drawn_hill() {
    // The game draws Corcovado as a hill rising to about 194 m under the statue and 266 m at
    // the footprint's west edge (seat probe, 2026-12-10): the model's rim lies under it all
    // round, so the peak meets the land without a floating skirt.
    let site = Site::named("corcovado").unwrap();
    let last = site.dist_m.len() - 1;
    for (k, ray) in site.heights_m.iter().enumerate() {
        assert!(ray[last] < 250.0, "ray {k}: {}", ray[last]);
    }
    let m = summit_statue(&params(1931), Lod::Far).unwrap();
    let low = m
        .triangles()
        .flatten()
        .map(|p| p.y)
        .fold(f32::MAX, f32::min);
    assert!(low < 100.0, "{low}");
}

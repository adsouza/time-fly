use serde_json::json;

use super::*;
use serde_json::{Map, Value};

/// [`super::terraces`] from JSON params, `None` where they don't parse.
fn terraces(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, _) = crate::landmarks::models::from_json(p)?;
    super::terraces(&t, lod)
}

/// The signed volume (m³) the model's triangles close round.
fn volume(m: &Model) -> f32 {
    m.triangles().map(|[a, b, c]| a.dot(b.cross(c)) / 6.0).sum()
}

fn stage(roofs: bool, overgrown: bool) -> Map<String, Value> {
    json!({"site": "machu-picchu", "roofs": roofs, "overgrown": overgrown, "seed": 7})
        .as_object()
        .unwrap()
        .clone()
}

fn vertices(m: &Model, colour: [u8; 3]) -> usize {
    m.meshes()
        .iter()
        .filter(|(c, _)| *c == colour)
        .map(|(_, mesh)| mesh.count_vertices())
        .sum()
}

#[test]
fn the_site_parses_and_holds_its_survey() {
    let site = Site::named("machu-picchu").expect("the site");
    assert!(site.walls_m.len() > 150, "{} walls", site.walls_m.len());
    assert!(site.houses.len() > 100, "{} houses", site.houses.len());
    let g = &site.ground;
    let grass = g.cover.bytes().filter(|&c| c == b'g').count();
    assert!(grass > g.cover.len() / 4 && grass < g.cover.len() * 3 / 4);
    // The ridge: the saddle about 2,430 m at the middle (30 m over the entry's 2,400 m), the
    // ground falling away across the footprint.
    let (lo, hi) = g
        .heights_m
        .iter()
        .fold((f32::MAX, f32::MIN), |(a, b), &h| (a.min(h), b.max(h)));
    assert!(lo < -40.0 && hi > 80.0, "{lo} {hi}");
    assert!(
        (g.height(0.0, 0.0) - 30.0).abs() < 10.0,
        "{}",
        g.height(0.0, 0.0)
    );
}

#[test]
fn roofs_and_forest_follow_the_stage() {
    let built = terraces(&stage(true, false), Lod::Full).unwrap();
    let ruin = terraces(&stage(false, true), Lod::Full).unwrap();
    let cleared = terraces(&stage(false, false), Lod::Full).unwrap();
    assert!(vertices(&built, THATCH) > 0);
    assert_eq!(vertices(&ruin, THATCH), 0);
    assert_eq!(vertices(&cleared, THATCH), 0);
    assert!(vertices(&built, GRASS) > 0);
    assert_eq!(vertices(&ruin, GRASS), 0);
    assert!(vertices(&ruin, SCRUB) > 0);
    // The forest takes the site: more crowns while overgrown.
    let crowns = |m: &Model| m.triangles().count();
    assert!(crowns(&ruin) > crowns(&cleared) + 4_000);
}

#[test]
fn the_ground_follows_the_survey_and_the_houses_stand_on_it() {
    let site = Site::named("machu-picchu").unwrap();
    let m = terraces(&stage(true, false), Lod::Full).unwrap();
    // Every house's walls reach from under the ground round it to over its floor.
    for h in &site.houses {
        for p in &h.outline_m {
            let g = site.ground.height(p[0], p[1]);
            assert!(h.foot_m < g, "{:?} foot {} ground {g}", p, h.foot_m);
        }
        assert!(h.floor_m + WALL_M > h.foot_m + 2.0);
    }
    // The grid stays inside the footprint; only the flare runs out past it, and down.
    let (hx, hz) = (240.0 + 1e-3, 135.0 + 1e-3);
    for t in m.triangles() {
        for p in t {
            let out = (p.x.abs() - hx).max(p.z.abs() - hz);
            if out > 0.0 {
                assert!(out < FLARE_DROP_M * FLARE_RUN + 2.0 * CROWN_M, "{p}");
            }
        }
    }
    assert!(m.colliders.len() < 450 && m.colliders.len() > 50);
}

#[test]
fn every_stage_builds_closed_within_budget() {
    for (roofs, overgrown) in [(true, false), (false, true), (false, false)] {
        let p = stage(roofs, overgrown);
        for (lod, most) in [(Lod::Full, 150_000), (Lod::Mid, 50_000), (Lod::Far, 15_000)] {
            let m = terraces(&p, lod).unwrap();
            let n = m.triangles().count();
            assert!(n < most, "{roofs} {overgrown} {lod:?}: {n} triangles");
            assert!(volume(&m) > 0.0);
        }
    }
}

#[test]
fn bad_params_build_nothing() {
    let mut p = stage(true, false);
    p.insert("site".into(), "nowhere".into());
    assert!(terraces(&p, Lod::Full).is_none());
    let mut p = stage(true, false);
    p.insert("roof".into(), true.into());
    assert!(terraces(&p, Lod::Full).is_none());
}

use serde_json::json;
use timefly_core::landmarks::table::shipped;

use super::*;
use serde_json::{Map, Value};

/// [`super::formal_garden`] from JSON params, `None` where they don't parse.
fn formal_garden(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, _) = crate::models::from_json(p)?;
    super::formal_garden(&t, lod)
}

fn stage(pad: &str, year: i32, trees: &str) -> Map<String, Value> {
    json!({"site": "versailles", "pad": pad, "year": year, "trees": trees, "seed": 39})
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

fn top_of(m: &Model, colour: [u8; 3]) -> f32 {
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
        .fold(f32::MIN, f32::max)
}

#[test]
fn the_site_parses_with_every_terrace() {
    let s = Site::named("versailles").expect("the site");
    let names: Vec<&str> = s.pads.iter().map(|p| p.name.as_str()).collect();
    for want in [
        "palace",
        "latona",
        "groves",
        "canal",
        "canal-cross",
        "orangerie",
        "suisses",
        "grand-trianon",
        "petit-trianon",
    ] {
        assert!(names.contains(&want), "{want} in {names:?}");
    }
    let groves = s.pads.iter().find(|p| p.name == "groves").unwrap();
    assert!(groves.woods.len() > 20, "{}", groves.woods.len());
}

#[test]
fn every_entry_stage_builds_at_every_detail() {
    let mut seen = 0;
    for e in shipped().entries.iter().filter(|e| e.group == "versailles") {
        for s in &e.stages {
            assert_eq!(s.model(), "formal_garden", "{}", e.id);
            for lod in [Lod::Full, Lod::Mid, Lod::Far] {
                let m = match &s.params {
                    timefly_core::landmarks::params::Params::FormalGarden(p) => {
                        super::formal_garden(p, lod)
                    }
                    other => panic!("unexpected params: {other:?}"),
                }
                .unwrap_or_else(|| panic!("{} {} {lod:?}", e.id, s.from));
                assert!(!m.meshes().is_empty(), "{} {}", e.id, s.from);
            }
            seen += 1;
        }
    }
    assert!(seen >= 20, "{seen} stages");
}

#[test]
fn the_palace_grows_from_louis_xiii_s_chateau() {
    let at = |year| formal_garden(&stage("palace", year, "young"), Lod::Mid).unwrap();
    // Brick and slate only in 1634; the garden front's stone from 1668; the chapel's roof
    // rises over everything from 1710.
    let first = at(1634);
    assert!(vertices(&first, BRICK) > 0);
    assert_eq!(vertices(&first, STONE), vertices(&at(1634), STONE));
    let stone = |y| vertices(&at(y), STONE);
    assert!(stone(1668) > stone(1634));
    assert!(stone(1689) > stone(1668));
    assert!(
        top_of(&at(1710), SLATE) > 40.0,
        "{}",
        top_of(&at(1710), SLATE)
    );
    assert!(top_of(&at(1700), SLATE) < 30.0);
    // Louis XIII's brick end ranges go by 1820.
    assert!(vertices(&at(1820), BRICK) < vertices(&at(1634), BRICK));
}

#[test]
fn the_canal_holds_water_only_once_dug() {
    let at = |year| formal_garden(&stage("canal", year, "mature"), Lod::Mid).unwrap();
    assert_eq!(vertices(&at(1670), WATER), 0);
    assert!(vertices(&at(1680), WATER) > 0);
    // The water lies over its rim, both over the floor.
    let m = at(1776);
    assert!((top_of(&m, WATER) - WATER_Y).abs() < 1e-3);
}

#[test]
fn replanted_groves_stand_lower_than_grown_ones() {
    let at = |trees| formal_garden(&stage("groves", 1776, trees), Lod::Full).unwrap();
    let crowns = |m: &Model| {
        (0..3)
            .map(|k| top_of(m, jitter(CROWN, 39 + k, 10)))
            .fold(f32::MIN, f32::max)
    };
    let (young, mature) = (crowns(&at("young")), crowns(&at("mature")));
    assert!(young < 8.0 && mature > 14.0, "{young} {mature}");
}

#[test]
fn surfaces_clear_the_seat_and_stack_in_order() {
    // Floor, groves, lawns, beds, courts, rims and water each over the last.
    let ys = [FLOOR_Y, GROVE_Y, LAWN_Y, BED_Y, COURT_Y, RIM_Y, WATER_Y];
    const { assert!(FLOOR_Y > GROUND_TOP_M) };
    assert!(ys.windows(2).all(|w| w[1] > w[0] + 0.03), "{ys:?}");
}

#[test]
fn the_terrace_walls_reach_down_to_the_terrace_below() {
    let m = formal_garden(&stage("palace", 1776, "young"), Lod::Mid).unwrap();
    let low = m
        .triangles()
        .flatten()
        .map(|p| p.y)
        .fold(f32::MAX, f32::min);
    // The palace terrace stands 11 m over Latona's and 15 m over the Orangerie's parterre.
    assert!(low < -15.0, "{low}");
}

#[test]
fn the_terraces_below_the_palace_are_walled() {
    // Each lower terrace is graded after the one above it (ids in order) and must cut only its
    // edge, under the upper terrace's walls: a widened shoulder buried Latona's whole terrace.
    for e in shipped().entries.iter().filter(|e| e.group == "versailles") {
        assert_eq!(e.ground.walled, e.id != "versailles", "{}", e.id);
        assert!(e.ground.height_m.is_some(), "{}", e.id);
    }
}

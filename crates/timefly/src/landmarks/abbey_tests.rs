use super::*;
use crate::landmarks::models::ShippedJson;
use serde_json::{Map, Value};

/// [`super::abbey_mount`] from JSON params, `None` where they don't parse.
fn abbey_mount(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, _) = crate::landmarks::models::from_json(p)?;
    super::abbey_mount(&t, lod)
}

fn entry() -> &'static timefly_core::landmarks::table::Entry {
    timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "mont-saint-michel")
        .expect("the Mont-Saint-Michel entry")
}

fn stage(year: i32) -> Map<String, Value> {
    entry()
        .stages
        .iter()
        .find(|s| s.from.chronology() == year)
        .expect("a stage from that year")
        .json()
}

fn model(year: i32, lod: Lod) -> Model {
    abbey_mount(&stage(year), lod).expect("the shipped parameters make the mount")
}

fn bounds(m: &Model) -> (Vec3, Vec3) {
    m.triangles().flatten().fold(
        (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)),
        |(a, b), p| (a.min(p), b.max(p)),
    )
}

fn hits(m: &Model, p: Vec3) -> bool {
    m.colliders
        .iter()
        .any(|c| ((p - c.centre).abs() - c.half).max_element() <= 0.0)
}

#[test]
fn the_rock_rises_from_its_shore_to_the_summit_and_the_spire_to_170_m() {
    let mt = crate::landmarks::models::from_json(&stage(1897))
        .and_then(|(t, _)| Mount::from_params(&t))
        .unwrap();
    assert_eq!(mt.ground(mt.rock.summit), 79.0);
    // Its foot at nearly every shore point (a cove's shore lies under the flank beyond it).
    let feet = mt
        .island
        .iter()
        .filter(|&&p| (mt.ground(p) - mt.rock.foot).abs() < 0.5)
        .count();
    assert!(
        feet * 10 >= mt.island.len() * 8,
        "{feet} of {}",
        mt.island.len()
    );
    let m = model(1897, Lod::Full);
    let (lo, hi) = bounds(&m);
    assert!((hi.y - 170.0).abs() < 0.1, "top {}", hi.y);
    assert!(lo.y >= -FOOTING_M - 0.01);
    let [l, w] = entry().footprint.rect;
    assert!(f64::from(hi.x.max(-lo.x)) <= l / 2.0, "{lo} {hi}");
    assert!(f64::from(hi.z.max(-lo.z)) <= w / 2.0, "{lo} {hi}");
    // Before the spire the crossing tower's roof was the top.
    assert!((bounds(&model(1780, Lod::Mid)).1.y - 125.0).abs() < 0.1);
}

#[test]
fn the_abbey_stands_on_the_summit_and_the_village_down_the_south_east_slope() {
    let mt = crate::landmarks::models::from_json(&stage(1897))
        .and_then(|(t, _)| Mount::from_params(&t))
        .unwrap();
    // The houses stand lower than the abbey church's floor, mostly east of the summit.
    let east = mt.houses.iter().filter(|h| h[1] > mt.rock.summit.y).count();
    assert!(
        east * 4 > mt.houses.len() * 3,
        "{east} of {}",
        mt.houses.len()
    );
    for h in &mt.houses {
        assert!(mt.ground(Vec2::new(h[0], h[1])) < 70.0, "{h:?}");
    }
    let m = model(1897, Lod::Mid);
    // The church stops the fly above the summit; the rock under the village too.
    assert!(hits(&m, Vec3::new(-0.5, 95.0, -20.0)));
    assert!(hits(&m, Vec3::new(-0.9, 150.0, -8.6)));
    assert!(m.colliders.len() < 450, "{} colliders", m.colliders.len());
    // Open air beside the spire.
    assert!(!hits(&m, Vec3::new(-0.9, 150.0, 20.0)));
}

#[test]
fn the_stages_follow_the_abbey_s_history() {
    let tris = |year| model(year, Lod::Mid).triangles().count();
    // The bare rock, Aubert's chapel, the abbey, its ramparts.
    assert!(tris(-5000) < tris(709) && tris(709) < tris(1228) && tris(1228) < tris(1421));
    // The ramparts come with the Hundred Years' War.
    assert!(stage(1228).get("walls_m").is_none());
    assert!(stage(1421).get("walls_m").is_some());
    // The nave loses its west bays in 1780.
    let nave = |year| {
        crate::landmarks::models::from_json(&stage(year))
            .and_then(|(t, _)| Mount::from_params(&t))
            .unwrap()
            .blocks
            .iter()
            .filter(|b| b.yaw == 90.0 && b.roof == Roof::Gable)
            .map(|b| b.at.y - b.size.x / 2.0)
            .fold(f32::INFINITY, f32::min)
    };
    assert!(nave(1780) > nave(1523) + 10.0);
}

#[test]
fn closer_tiers_carry_more_detail_within_budget() {
    let n = |lod| model(1897, lod).triangles().count();
    let (full, mid, far) = (n(Lod::Full), n(Lod::Mid), n(Lod::Far));
    assert!(full > mid && mid > far, "{full} {mid} {far}");
    assert!(full < 60_000, "{full} triangles at full detail");
}

#[test]
fn bad_parameters_make_no_mount() {
    use serde_json::json;
    let with = |f: &dyn Fn(&mut Map<String, Value>)| {
        let mut p = stage(1897);
        f(&mut p);
        abbey_mount(&p, Lod::Far).is_none()
    };
    // The summit off the island; a roof under its eaves; an unknown roof; a house of no
    // storeys.
    assert!(with(&|p| {
        p["rock_m"][0] = json!(900.0);
    }));
    assert!(with(&|p| {
        p["blocks"][1]["top_m"] = json!(10.0);
    }));
    assert!(with(&|p| {
        p["blocks"][1]["roof"] = json!("dome");
    }));
    assert!(with(&|p| {
        p["houses_m"][0][5] = json!(0.0);
    }));
    assert!(!with(&|_| {}));
}

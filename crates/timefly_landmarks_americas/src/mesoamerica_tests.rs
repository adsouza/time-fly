use super::*;
use crate::models::ShippedJson;
use serde_json::{Map, Value};
use timefly_core::deep_time::CalendarYear;
use timefly_core::landmarks::table::{Entry, shipped};

/// [`super::talud_tablero`] from JSON params, `None` where they don't parse.
fn talud_tablero(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, _) = crate::models::from_json(p)?;
    super::talud_tablero(&t, lod)
}

/// The stage's parsed site, as the table loaded it.
fn site(p: &timefly_core::landmarks::params::Params) -> &Site {
    crate::models::typed!(*p, TaludTablero)
}

/// The site from JSON params, `None` where they don't parse or fail its checks.
fn site_of(p: &Map<String, Value>) -> Option<Site> {
    let (s, _) = crate::models::from_json(p)?;
    valid(&s).then_some(s)
}

/// [`summit`] of JSON params.
fn summit_of(p: &Map<String, Value>) -> Option<f32> {
    summit(&site_of(p)?)
}

fn teotihuacan() -> Vec<&'static Entry> {
    let v: Vec<_> = shipped()
        .entries
        .iter()
        .filter(|e| e.group == "teotihuacan")
        .collect();
    assert!(v.len() >= 8, "{} Teotihuacán entries", v.len());
    v
}

fn entry(id: &str) -> &'static Entry {
    shipped()
        .entries
        .iter()
        .find(|e| e.id == id)
        .unwrap_or_else(|| panic!("the {id} entry"))
}

fn params(id: &str, from: i32) -> Map<String, Value> {
    entry(id)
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
    for e in teotihuacan() {
        let [l, w] = e.footprint.rect;
        for s in &e.stages {
            for lod in [Lod::Full, Lod::Mid, Lod::Far] {
                let m = match &s.params {
                    timefly_core::landmarks::params::Params::TaludTablero(p) => {
                        super::talud_tablero(p, lod)
                    }
                    timefly_core::landmarks::params::Params::WorldSite(p) => {
                        crate::world::build(&p.site, p.phase.as_deref(), None, lod)
                            .and_then(crate::models::compact)
                    }
                    other => panic!("unexpected params: {other:?}"),
                }
                .unwrap_or_else(|| panic!("{} {} builds", e.id, s.from));
                assert!(
                    m.triangles().flatten().all(|p| f64::from(p.x.abs()) <= l / 2.0
                        && f64::from(p.z.abs()) <= w / 2.0),
                    "{} {} leaves its footprint",
                    e.id,
                    s.from
                );
                let height = match s.model() {
                    "talud_tablero" => summit(site(&s.params)).unwrap(),
                    "world_site" => s.top_m.expect("apartment height") as f32,
                    other => panic!("unexpected Teotihuacan model {other}"),
                };
                assert!((top(&m) - height).abs() < 0.01);
            }
        }
    }
}

#[test]
fn the_sun_stands_to_its_surveyed_tiers_and_slumps_as_a_ruin() {
    let built = summit_of(&params("teotihuacan-sun", 200)).unwrap();
    let ruin = summit_of(&params("teotihuacan-sun", 550)).unwrap();
    let rebuilt = summit_of(&params("teotihuacan-sun", 1905)).unwrap();
    // About 75 m with its temple; 65 m as rebuilt (the 3D survey's top tier); lower, rounded
    // and bare of its stair and temple in between.
    assert!((built - 75.0).abs() < 0.01, "{built}");
    assert!((rebuilt - 65.0).abs() < 0.01, "{rebuilt}");
    assert!(ruin < rebuilt - 5.0 && ruin > 50.0, "{ruin}");
    let tris = |from| {
        talud_tablero(&params("teotihuacan-sun", from), Lod::Full)
            .unwrap()
            .triangles()
            .count()
    };
    assert!(tris(550) < tris(1905));
    let m = talud_tablero(&params("teotihuacan-sun", 1905), Lod::Mid).unwrap();
    assert!(hits(&m, Vec3::new(0.0, 40.0, 0.0)));
    assert!(!hits(&m, Vec3::new(0.0, 40.0, -100.0)));
}

#[test]
fn the_feathered_serpent_wears_its_heads_close_up_and_the_adosada_from_350() {
    let site = |from| site_of(&params("teotihuacan-ciudadela", from)).unwrap();
    let fs = |s: &Site| s.pyramids.iter().filter(|p| p.heads_m.is_some()).count();
    assert_eq!(fs(&site(200)), 1);
    // The Adosada joins the pyramids in front of it.
    assert_eq!(site(350).pyramids.len(), site(200).pyramids.len() + 1);
    let n = |lod| {
        talud_tablero(&params("teotihuacan-ciudadela", 1917), lod)
            .unwrap()
            .triangles()
            .count()
    };
    let (full, mid, far) = (n(Lod::Full), n(Lod::Mid), n(Lod::Far));
    assert!(full > mid && mid > far, "{full} {mid} {far}");
    assert!(full < 40_000, "{full} triangles at full detail");
}

#[test]
fn the_avenue_steps_down_its_cross_walls() {
    for e in teotihuacan()
        .into_iter()
        .filter(|e| e.id.starts_with("teotihuacan-avenue-") && e.id != "teotihuacan-avenue-south")
    {
        let s = site(&e.stages[0].params);
        assert_eq!(s.walls.len(), 1, "{}", e.id);
        let w = &s.walls[0];
        // Across the avenue at the section's downhill (southern) end, reaching below it.
        assert!(w.bottom_m < -1.0 && w.top_m > 1.0);
        assert!(f64::from(w.from_m[0]) < -e.footprint.rect[0] / 2.0 + 5.0);
        assert!((w.from_m[0] - w.to_m[0]).abs() < 0.01);
    }
}

#[test]
fn bad_parameters_make_no_site() {
    let good = params("teotihuacan-sun", 1905);
    assert!(talud_tablero(&good, Lod::Full).is_some());
    let bad = |edit: &dyn Fn(&mut Value)| {
        let mut v = Value::Object(good.clone());
        edit(&mut v);
        talud_tablero(v.as_object().unwrap(), Lod::Full).is_none()
    };
    assert!(bad(&|v| v["finish"] = "marble".into()));
    assert!(bad(&|v| v["pyramids"] = Value::Array(vec![])));
    assert!(bad(&|v| v["pyramids"][1]["bodies"][0][2] = 20.0.into()));
    assert!(bad(&|v| v["pyramids"][1]["rect_m"][2] = (-200.0).into()));
    assert!(bad(&|v| v["pyramids"][1]["stairs"][0]["first"] = 5.into()));
    assert!(bad(&|v| v["pyramids"][1]["stairs"][0]["face"] = "up".into()));
    assert!(bad(&|v| v["pyramids"][1]["colour"] = "red".into()));
    assert!(bad(&|v| v["walls"] = serde_json::json!([{
        "from_m": [0.0, 0.0], "to_m": [0.0, 0.0], "thick_m": 1.0, "bottom_m": 0.0, "top_m": 1.0
    }])));
}

fn chichen() -> Vec<&'static Entry> {
    let v: Vec<_> = shipped()
        .entries
        .iter()
        .filter(|e| e.group == "chichen-itza")
        .collect();
    assert_eq!(v.len(), 2, "Chichén Itzá entries");
    v
}

fn colour_vertices(m: &Model, colour: [u8; 3]) -> usize {
    m.meshes()
        .iter()
        .filter(|(c, _)| *c == colour)
        .map(|(_, mesh)| mesh.count_vertices())
        .sum()
}

#[test]
fn every_chichen_stage_builds_inside_its_footprint() {
    for e in chichen() {
        let [l, w] = e.footprint.rect;
        for s in &e.stages {
            for lod in [Lod::Full, Lod::Mid, Lod::Far] {
                let m = talud_tablero(&s.json(), lod)
                    .unwrap_or_else(|| panic!("{} {} builds", e.id, s.from));
                assert!(
                    m.triangles().flatten().all(|p| f64::from(p.x.abs()) <= l / 2.0
                        && f64::from(p.z.abs()) <= w / 2.0),
                    "{} {} leaves its footprint",
                    e.id,
                    s.from
                );
                assert!(
                    (top(&m) - summit(site(&s.params)).unwrap()).abs() < 0.01,
                    "{} {} {lod:?}: {} vs {}",
                    e.id,
                    s.from,
                    top(&m),
                    summit(site(&s.params)).unwrap()
                );
                assert!(m.triangles().count() < 60_000, "{} {}", e.id, s.from);
            }
        }
    }
}

#[test]
fn el_castillo_stands_to_its_surveyed_thirty_metres_in_every_stage() {
    // Nine bodies of 2.66 m to 23.94 m and the temple to 30 m, the survey's tiers; its stone
    // temple outlasted the forest.
    for s in &entry("chichen-itza").stages {
        let top = summit(site(&s.params)).unwrap();
        assert!((top - 30.0).abs() < 0.01, "{}: {top}", s.from);
    }
    let site = site_of(&params("chichen-itza", 1936)).unwrap();
    let castillo = site
        .pyramids
        .iter()
        .find(|p| p.bodies.len() == 9)
        .expect("El Castillo");
    assert_eq!(castillo.stairs.len(), 4);
    assert!((castillo.yaw_deg - 3.9).abs() < 0.01);
}

#[test]
fn the_warriors_are_rebuilt_first_and_the_rest_by_the_thirties() {
    let colours = |from| {
        let m = talud_tablero(&params("chichen-itza", from), Lod::Mid).unwrap();
        (colour_vertices(&m, LIMESTONE), colour_vertices(&m, SCRUB))
    };
    let (stone, scrub) = colours(1100);
    assert!(stone == 0 && scrub > 0);
    let (stone, scrub) = colours(1928);
    assert!(stone > 0 && scrub > stone, "{stone} {scrub}");
    let (stone, scrub) = colours(1936);
    assert!(stone > 0 && scrub == 0);
}

#[test]
fn colonnades_fall_to_stubs_and_the_caracol_loses_its_dome() {
    let plain = site_of(&params("chichen-itza", 1000)).unwrap();
    let c = &plain.columns[0];
    let mut built = Model::default();
    colonnade(&mut built, c, Finish::Plaster, Palette::Maya);
    let mut fallen = Model::default();
    colonnade(&mut fallen, c, Finish::Overgrown, Palette::Maya);
    assert!(top(&fallen) < top(&built) - 2.0);
    let south = site_of(&params("chichen-itza-south", 900)).unwrap();
    let t = &south.towers[0];
    let mut domed = Model::default();
    tower(&mut domed, t, Finish::Plaster, Palette::Maya);
    let mut bare = Model::default();
    tower(&mut bare, t, Finish::Stone, Palette::Maya);
    assert!((top(&bare) - (t.base_m + t.height_m)).abs() < 0.01);
    assert!(top(&domed) > top(&bare) + 2.0);
}

#[test]
fn the_osario_comes_with_998_and_the_carnegie_digs_before_the_akab_dzib() {
    let site = |from| site_of(&params("chichen-itza-south", from)).unwrap();
    assert_eq!(site(998).pyramids.len(), site(900).pyramids.len() + 4);
    let own = |s: &Site| s.pyramids.iter().filter(|p| p.finish.is_some()).count();
    assert_eq!(own(&site(1100)), 0);
    assert!(own(&site(1940)) >= 5);
    assert_eq!(site(1940).finish, Finish::Overgrown);
    assert_eq!(site(2007).finish, Finish::Stone);
}

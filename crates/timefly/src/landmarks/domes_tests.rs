use timefly_core::landmarks::table::shipped;

use super::*;
use crate::landmarks::models::ShippedJson;
use serde_json::{Map, Value};

/// [`super::surveyed_parts`] from JSON params, `None` where they don't parse.
fn surveyed_parts(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, _) = crate::landmarks::models::from_json(p)?;
    super::surveyed_parts(&t, lod)
}

fn stage(from: i32) -> Map<String, Value> {
    shipped()
        .entries
        .iter()
        .find(|e| e.id == "hagia-sophia")
        .expect("the entry")
        .stages
        .iter()
        .find(|s| s.from == from)
        .expect("that stage")
        .json()
}

fn top(m: &Model) -> f32 {
    m.triangles()
        .flatten()
        .map(|p| p.y)
        .fold(f32::MIN, f32::max)
}

/// The highest point within `r` m of `(x, z)` across the ground.
fn top_near(m: &Model, x: f32, z: f32, r: f32) -> f32 {
    m.triangles()
        .flatten()
        .filter(|p| Vec2::new(p.x - x, p.z - z).length() < r)
        .map(|p| p.y)
        .fold(f32::MIN, f32::max)
}

#[test]
fn every_stage_builds_inside_its_footprint() {
    let e = shipped()
        .entries
        .iter()
        .find(|e| e.id == "hagia-sophia")
        .unwrap();
    let [l, w] = e.footprint.rect;
    for s in &e.stages {
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let m = surveyed_parts(&s.json(), lod).unwrap_or_else(|| panic!("{}", s.from));
            assert!(
                m.triangles()
                    .flatten()
                    .all(|p| f64::from(p.x.abs()) <= l / 2.0 && f64::from(p.z.abs()) <= w / 2.0),
                "{} leaves its footprint",
                s.from
            );
            assert!(m.triangles().count() < 30_000, "{}", s.from);
        }
    }
}

#[test]
fn the_dome_rises_in_562_and_the_minarets_come_in_pairs() {
    let site = Site::named("hagia-sophia").unwrap();
    let dome = site
        .parts
        .iter()
        .find(|p| p.roof == Roof::Dome && p.from == Some(562))
        .expect("the rebuilt dome");
    let c = dome.outline().iter().copied().sum::<Vec2>() / dome.outline().len() as f32;
    let crown = |from| {
        top_near(
            &surveyed_parts(&stage(from), Lod::Mid).unwrap(),
            c.x,
            c.y,
            4.0,
        )
    };
    assert!((crown(537) + 6.25 - crown(562)).abs() < 0.01);
    assert!((crown(562) - 56.0).abs() < 0.01, "{}", crown(562));
    // No minaret before the conquest; two by about 1500; four from 1577, to 72 m.
    let minarets = |from| {
        site.parts
            .iter()
            .filter(|p| p.roof == Roof::Cone && p.top_m > 60.0 && p.stands(from))
            .count()
    };
    assert_eq!(minarets(CalendarYear(1453)), 0);
    assert_eq!(minarets(CalendarYear(1481)), 2);
    assert_eq!(minarets(CalendarYear(1577)), 4);
    assert!((top(&surveyed_parts(&stage(1577), Lod::Full).unwrap()) - 72.0).abs() < 0.01);
}

#[test]
fn the_fossatis_tinted_the_walls() {
    let walls = |from| {
        let m = surveyed_parts(&stage(from), Lod::Mid).unwrap();
        m.meshes()
            .iter()
            .map(|(c, _)| *c)
            .filter(|c| ![LEAD, STONE, BRICK].contains(c))
            .collect::<Vec<_>>()
    };
    let (before, after) = (walls(1608), walls(1847));
    assert!(!before.is_empty() && !after.is_empty());
    assert!(before.iter().all(|c| !after.contains(c)));
}

#[test]
fn bad_parameters_make_no_model() {
    let mut p = stage(2020);
    p.insert("site".into(), "aya-irini".into());
    assert!(surveyed_parts(&p, Lod::Full).is_none());
    p = stage(2020);
    p.remove("year");
    assert!(surveyed_parts(&p, Lod::Full).is_none());
}

fn st_pauls(from: i32) -> Map<String, Value> {
    shipped()
        .entries
        .iter()
        .find(|e| e.id == "st-pauls-cathedral")
        .expect("the entry")
        .stages
        .iter()
        .find(|s| s.from == from)
        .expect("that stage")
        .json()
}

#[test]
fn st_pauls_builds_inside_its_footprint() {
    let e = shipped()
        .entries
        .iter()
        .find(|e| e.id == "st-pauls-cathedral")
        .unwrap();
    let [l, w] = e.footprint.rect;
    for s in &e.stages {
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let m = surveyed_parts(&s.json(), lod).unwrap_or_else(|| panic!("{}", s.from));
            assert!(
                m.triangles()
                    .flatten()
                    .all(|p| f64::from(p.x.abs()) <= l / 2.0 && f64::from(p.z.abs()) <= w / 2.0),
                "{} leaves its footprint",
                s.from
            );
            assert!(m.triangles().count() < 30_000, "{}", s.from);
        }
    }
}

#[test]
fn old_st_pauls_spire_falls_in_1561_and_wrens_dome_rises_in_1708() {
    let top_at = |from| top(&surveyed_parts(&st_pauls(from), Lod::Full).unwrap());
    assert!(top_at(604) < top_at(962));
    assert!(top_at(962) < top_at(1087));
    assert_eq!(top_at(1220), top_at(1314));
    // The Gothic spire to 149 m, the tower alone after the fire of 1561.
    assert!((top_at(1314) - 149.0).abs() < 0.01, "{}", top_at(1314));
    assert!((top_at(1561) - 62.0).abs() < 0.01, "{}", top_at(1561));
    // The burnt shell, Wren's walls rising, then the cross on the lantern at 111 m.
    assert!(top_at(1666) < 50.0);
    assert!(top_at(1675) < 50.0, "{}", top_at(1675));
    assert!((top_at(1708) - 111.0).abs() < 0.01, "{}", top_at(1708));
}

#[test]
fn gable_roofs_rise_to_their_ridge_over_the_long_sides() {
    let site = Site::named("st-pauls").unwrap();
    let nave = site
        .parts
        .iter()
        .find(|p| {
            p.roof == Roof::Gable && p.stands(CalendarYear(1400)) && p.outline_m[0][0] < -50.0
        })
        .expect("the old nave");
    let mut m = Model::default();
    part(&mut m, nave, STONE, Lod::Full);
    let o = nave.outline();
    let (long, short) = if o[0].distance(o[1]) >= o[1].distance(o[2]) {
        ((o[0], o[1]), (o[1], o[2]))
    } else {
        ((o[1], o[2]), (o[0], o[1]))
    };
    assert!(long.0.distance(long.1) > short.0.distance(short.1));
    // The ridge's ends stand at the top over the short sides' midpoints; every other point of
    // the roof stays at the eaves.
    assert!((top(&m) - nave.top_m).abs() < 0.01);
    let mids = [
        (o[0] + o[3]) / 2.0,
        (o[1] + o[2]) / 2.0,
        (o[0] + o[1]) / 2.0,
        (o[2] + o[3]) / 2.0,
    ];
    let ends = if long == (o[0], o[1]) {
        &mids[..2]
    } else {
        &mids[2..]
    };
    for p in m
        .triangles()
        .flatten()
        .filter(|p| p.y > nave.top_m - nave.roof_m + 0.01)
    {
        assert!((p.y - nave.top_m).abs() < 0.01, "{p}");
        assert!(
            ends.iter().any(|e| e.distance(Vec2::new(p.x, p.z)) < 0.01),
            "{p}"
        );
    }
}

#[test]
fn st_pauls_stone_darkens_with_the_smoke_and_is_cleaned() {
    let walls = |from| {
        let m = surveyed_parts(&st_pauls(from), Lod::Mid).unwrap();
        m.meshes()
            .iter()
            .map(|(c, _)| *c)
            .filter(|c| ![LEAD, STONE, BRICK].contains(c))
            .collect::<Vec<_>>()
    };
    let lum = |cs: Vec<[u8; 3]>| cs.iter().map(|c| u32::from(c[0])).max().unwrap();
    assert!(lum(walls(1800)) < lum(walls(1708)));
    assert!(lum(walls(1964)) > lum(walls(1800)));
}

use timefly_core::landmarks::table::shipped;

use super::*;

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
        .params
        .clone()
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
            let m = surveyed_parts(&s.params, lod).unwrap_or_else(|| panic!("{}", s.from));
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
    assert_eq!(minarets(1453), 0);
    assert_eq!(minarets(1481), 2);
    assert_eq!(minarets(1577), 4);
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

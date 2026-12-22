use std::collections::BTreeSet;

use timefly_core::landmarks::table::shipped;

use super::*;
use crate::hagia_sophia::{
    AXIS_YAW, DOME_ORIGIN, MINARET_NE_POS, MINARET_NW_POS, MINARET_SE_POS, MINARET_SW_POS,
};
use crate::models::{Collider, ShippedJson};
use serde_json::{Map, Value};

/// [`super::surveyed_parts`] from JSON params, `None` where they don't parse.
fn surveyed_parts(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, _) = crate::models::from_json(p)?;
    super::surveyed_parts(&t, lod)
}

fn hagia_at(year: i32, lod: Lod) -> Model {
    let mut p = Map::new();
    p.insert("site".into(), "hagia-sophia".into());
    p.insert("year".into(), year.into());
    surveyed_parts(&p, lod).unwrap_or_else(|| panic!("hagia-sophia at {year} ({lod:?})"))
}

fn local_to_model(lx: f32, y: f32, lz: f32) -> Vec3 {
    let (sin, cos) = AXIS_YAW.sin_cos();
    Vec3::new(
        DOME_ORIGIN.x + lx * cos - lz * sin,
        y,
        DOME_ORIGIN.y + lx * sin + lz * cos,
    )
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

/// The highest point of a specific mesh colour within `r` m of `(x, z)`.
fn colour_top_near(m: &Model, colour: [u8; 3], x: f32, z: f32, r: f32) -> f32 {
    m.meshes()
        .into_iter()
        .find(|(c, _)| *c == colour)
        .and_then(|(_, mesh)| {
            let bevy_mesh::VertexAttributeValues::Float32x3(pos) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)?
            else {
                return None;
            };
            pos.iter()
                .filter(|p| Vec2::new(p[0] - x, p[2] - z).length() < r)
                .map(|p| p[1])
                .fold(None, |a: Option<f32>, y| Some(a.map_or(y, |v| v.max(y))))
        })
        .unwrap_or(f32::MIN)
}

fn has_colour(m: &Model, colour: [u8; 3]) -> bool {
    m.meshes().iter().any(|(c, _)| *c == colour)
}

fn collider_hits(colliders: &[Collider], p: Vec3, radius: f32) -> bool {
    colliders.iter().any(|c| {
        let d = p - c.centre;
        let (sin, cos) = (-c.yaw).sin_cos();
        let u = Vec2::new(cos, sin);
        let v = Vec2::new(-sin, cos);
        let d2 = Vec2::new(d.x, d.z);
        let dx = (d2.dot(u).abs() - c.half.x).max(0.0);
        let dy = (d.y.abs() - c.half.y).max(0.0);
        let dz = (d2.dot(v).abs() - c.half.z).max(0.0);
        dx * dx + dy * dy + dz * dz < radius * radius
    })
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

#[test]
fn every_stage_builds_inside_its_footprint() {
    let e = shipped()
        .entries
        .iter()
        .find(|e| e.id == "hagia-sophia")
        .unwrap();
    assert_eq!(e.stages.len(), 24);
    let [l, w] = e.footprint.rect;
    for s in &e.stages {
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let m = surveyed_parts(&s.json(), lod).unwrap_or_else(|| panic!("{}", s.from));
            assert!(
                m.triangles()
                    .flatten()
                    .all(|p| f64::from(p.x.abs()) <= l / 2.0 && f64::from(p.z.abs()) <= w / 2.0),
                "{} ({lod:?}) leaves its footprint",
                s.from
            );
            assert!(
                m.triangles().count() < 30_000,
                "{} ({lod:?}) has {} triangles",
                s.from,
                m.triangles().count()
            );
        }
    }
}

#[test]
fn pre_537_churches_and_construction_progress() {
    let mut before = Map::new();
    before.insert("site".into(), "hagia-sophia".into());
    before.insert("year".into(), 359.into());
    assert!(surveyed_parts(&before, Lod::Full).is_none());

    let c1 = hagia_at(360, Lod::Full);
    let ruins = hagia_at(404, Lod::Full);
    let c2 = hagia_at(415, Lod::Full);
    let build = hagia_at(532, Lod::Full);

    assert!(top(&ruins) < 10.0, "ruins top {}", top(&ruins));
    assert!(top(&c1) > 20.0, "first church top {}", top(&c1));
    assert!(
        top(&c2) > top(&c1),
        "second church {} <= {}",
        top(&c2),
        top(&c1)
    );
    // Second church includes the western propylaeum near local x = -52.5.
    let prop = local_to_model(-52.5, 0.0, 0.0);
    assert!(top_near(&c2, prop.x, prop.z, 3.0) > 12.0);
    // Justinian's construction has rising piers and wooden scaffolding.
    assert!(top(&build) > 25.0);
    assert!(
        has_colour(&build, [116, 84, 52]),
        "expected wood scaffolding"
    );
}

#[test]
fn dome_heightens_in_562_and_collapses_breach_the_shell() {
    let m537 = hagia_at(537, Lod::Mid);
    let m558 = hagia_at(558, Lod::Mid);
    let m562 = hagia_at(562, Lod::Mid);
    let m989 = hagia_at(989, Lod::Mid);
    let m994 = hagia_at(994, Lod::Mid);
    let m1346 = hagia_at(1346, Lod::Mid);
    let m1354 = hagia_at(1354, Lod::Mid);

    let crown_537 = colour_top_near(&m537, LEAD, DOME_ORIGIN.x, DOME_ORIGIN.y, 18.0);
    let crown_562 = colour_top_near(&m562, LEAD, DOME_ORIGIN.x, DOME_ORIGIN.y, 18.0);
    assert!(
        (crown_537 - 49.75).abs() < 0.05,
        "537 lead crown {crown_537}"
    );
    assert!(
        (crown_562 - 56.0).abs() < 0.05,
        "562 lead crown {crown_562}"
    );
    assert!((crown_537 + 6.25 - crown_562).abs() < 0.05);

    // Active collapse years drop triangles on the breached sector and remove the finial.
    assert!(m558.triangles().count() < m562.triangles().count());
    assert!(m989.triangles().count() < m994.triangles().count());
    assert!(m1346.triangles().count() < m1354.triangles().count());
    assert!(colour_top_near(&m558, GILT, DOME_ORIGIN.x, DOME_ORIGIN.y, 5.0) < 0.0);
    assert!(colour_top_near(&m989, GILT, DOME_ORIGIN.x, DOME_ORIGIN.y, 5.0) < 0.0);
    assert!(colour_top_near(&m1346, GILT, DOME_ORIGIN.x, DOME_ORIGIN.y, 5.0) < 0.0);
    assert!(colour_top_near(&m562, GILT, DOME_ORIGIN.x, DOME_ORIGIN.y, 5.0) > 56.0);
    assert!(colour_top_near(&m994, GILT, DOME_ORIGIN.x, DOME_ORIGIN.y, 5.0) > 56.0);
    assert!(colour_top_near(&m1354, GILT, DOME_ORIGIN.x, DOME_ORIGIN.y, 5.0) > 56.0);
}

#[test]
fn no_anachronistic_buttresses_or_minaret_bases_in_537() {
    let m537 = hagia_at(537, Lod::Full);
    for pos in [
        MINARET_SE_POS,
        MINARET_NE_POS,
        MINARET_NW_POS,
        MINARET_SW_POS,
    ] {
        assert!(
            top_near(&m537, pos.x, pos.y, 2.0) < 1.0,
            "unexpected geometry near minaret {pos} in 537"
        );
    }
    // Western flying buttresses absent in 537 (at local x = -57, z = -11), present from 1317.
    let buttress = local_to_model(-57.0, 6.0, -11.0);
    assert!(!collider_hits(&m537.colliders, buttress, 0.1));
    assert!(top_near(&m537, buttress.x, buttress.z, 3.5) < 1.0);
    let m1317 = hagia_at(1317, Lod::Full);
    assert!(collider_hits(&m1317.colliders, buttress, 0.1));
    assert!(top_near(&m1317, buttress.x, buttress.z, 3.5) > 10.0);
}

#[test]
fn minarets_arrive_sequentially_with_distinct_heights_balconies_and_survive_far_lod() {
    let m1453 = hagia_at(1453, Lod::Full);
    // No masonry minarets at surveyed corners in 1453 (wooden turret on SW roof corner instead).
    for pos in [
        MINARET_SE_POS,
        MINARET_NE_POS,
        MINARET_NW_POS,
        MINARET_SW_POS,
    ] {
        assert!(top_near(&m1453, pos.x, pos.y, 3.0) < 20.0);
    }
    assert!(
        has_colour(&m1453, [116, 84, 52]),
        "expected wooden minaret in 1453"
    );

    // 1481: SE brick minaret only.
    let m1481 = hagia_at(1481, Lod::Full);
    let se_h = top_near(&m1481, MINARET_SE_POS.x, MINARET_SE_POS.y, 4.0);
    assert!((58.0..=61.0).contains(&se_h), "SE minaret {se_h}");
    assert!(top_near(&m1481, MINARET_NE_POS.x, MINARET_NE_POS.y, 4.0) < 20.0);
    assert!(has_colour(&m1481, BRICK));

    // 1500: NE stone minaret joins with its projecting şerefe balcony (r = 2.8 > shaft r = 1.8).
    let m1500 = hagia_at(1500, Lod::Full);
    let ne_h = top_near(&m1500, MINARET_NE_POS.x, MINARET_NE_POS.y, 4.0);
    assert!((62.0..=65.0).contains(&ne_h), "NE minaret {ne_h}");
    assert!(ne_h > se_h);
    let ne_balcony = m1500
        .triangles()
        .flatten()
        .filter(|p| (44.5..=47.2).contains(&p.y))
        .map(|p| Vec2::new(p.x - MINARET_NE_POS.x, p.z - MINARET_NE_POS.y).length())
        .filter(|&r| r < 4.5)
        .fold(0.0_f32, f32::max);
    assert!(
        ne_balcony > 2.5,
        "expected NE balcony r > 2.5, got {ne_balcony}"
    );

    // 1577: Sinan's NW & SW minarets join, taller than NE & SE.
    let m1577 = hagia_at(1577, Lod::Full);
    let nw_h = top_near(&m1577, MINARET_NW_POS.x, MINARET_NW_POS.y, 4.0);
    let sw_h = top_near(&m1577, MINARET_SW_POS.x, MINARET_SW_POS.y, 4.0);
    assert!((65.0..=68.5).contains(&nw_h), "NW minaret {nw_h}");
    assert!((65.0..=68.5).contains(&sw_h), "SW minaret {sw_h}");
    assert!(nw_h > ne_h);

    // Far LOD keeps every standing minaret in the skyline!
    let far_1481 = hagia_at(1481, Lod::Far);
    assert!(top_near(&far_1481, MINARET_SE_POS.x, MINARET_SE_POS.y, 4.0) > 55.0);
    let far_1500 = hagia_at(1500, Lod::Far);
    assert!(top_near(&far_1500, MINARET_NE_POS.x, MINARET_NE_POS.y, 4.0) > 55.0);
    let far_1577 = hagia_at(1577, Lod::Far);
    for pos in [
        MINARET_SE_POS,
        MINARET_NE_POS,
        MINARET_NW_POS,
        MINARET_SW_POS,
    ] {
        assert!(
            top_near(&far_1577, pos.x, pos.y, 4.0) > 55.0,
            "minaret {pos} dropped at Lod::Far"
        );
    }
}

#[test]
fn murad_iii_tomb_waits_until_1600_and_courtyard_buildings_follow_dates() {
    let murad = Vec2::new(-58.9, -48.2);
    assert!(top_near(&hagia_at(1594, Lod::Full), murad.x, murad.y, 6.0) < 0.0);
    assert!(top_near(&hagia_at(1600, Lod::Full), murad.x, murad.y, 6.0) > 20.0);

    // Atrium: 537–1452 only.
    let atrium_col = local_to_model(-64.0, 0.0, 22.0);
    assert!(top_near(&hagia_at(537, Lod::Full), atrium_col.x, atrium_col.z, 3.0) > 6.0);
    assert!(top_near(&hagia_at(1453, Lod::Full), atrium_col.x, atrium_col.z, 3.0) < 1.0);

    // Latin belfry: 1204–1452 only.
    let belfry = local_to_model(-46.5, 0.0, 0.0);
    assert!(top_near(&hagia_at(1204, Lod::Full), belfry.x, belfry.z, 3.0) > 40.0);
    assert!(top_near(&hagia_at(1453, Lod::Full), belfry.x, belfry.z, 3.0) < 30.0);

    // Madrasa: 1481–1934 only.
    let madrasa = local_to_model(-4.0, 0.0, -56.0);
    assert!(top_near(&hagia_at(1481, Lod::Full), madrasa.x, madrasa.z, 4.0) > 6.0);
    assert!(top_near(&hagia_at(1935, Lod::Full), madrasa.x, madrasa.z, 4.0) < 1.0);

    // Şadırvan: 1740+.
    let sadirvan = local_to_model(-44.0, 0.0, 57.0);
    assert!(top_near(&hagia_at(1608, Lod::Full), sadirvan.x, sadirvan.z, 4.0) < 1.0);
    assert!(top_near(&hagia_at(1740, Lod::Full), sadirvan.x, sadirvan.z, 4.0) > 8.0);

    // Muvakkithane: 1847+.
    let clock_house = local_to_model(-59.5, 0.0, 45.0);
    assert!(
        top_near(
            &hagia_at(1740, Lod::Full),
            clock_house.x,
            clock_house.z,
            4.0
        ) < 1.0
    );
    assert!(
        top_near(
            &hagia_at(1847, Lod::Full),
            clock_house.x,
            clock_house.z,
            4.0
        ) > 7.0
    );

    // Theodosian propylaeum ruins: 1935+.
    let ruins = local_to_model(-64.0, 0.0, -12.0);
    assert!(top_near(&hagia_at(1847, Lod::Full), ruins.x, ruins.z, 3.0) < 0.0);
    assert!(top_near(&hagia_at(1935, Lod::Full), ruins.x, ruins.z, 3.0) > 1.0);
}

#[test]
fn the_fossatis_striped_the_walls_and_modern_terracotta_follows() {
    let m1608 = hagia_at(1608, Lod::Mid);
    let m1847 = hagia_at(1847, Lod::Mid);
    let m1935 = hagia_at(1935, Lod::Mid);

    assert!(has_colour(&m1608, [214, 206, 188]));
    assert!(!has_colour(&m1608, [222, 188, 122]));
    assert!(has_colour(&m1847, [222, 188, 122]));
    assert!(has_colour(&m1847, [176, 86, 68]));
    assert!(has_colour(&m1935, [206, 152, 116]));
    assert!(!has_colour(&m1935, [222, 188, 122]));
}

#[test]
fn interior_is_enterable_and_fittings_change_by_era() {
    for year in [537, 1317, 1453, 1847, 1935, 2020] {
        let m = hagia_at(year, Lod::Full);
        // Fly glides straight from outside west facade through atrium & portal into the nave,
        // then rises straight up under the hollow main dome.
        for lx in (-80..=0).step_by(2) {
            let p = local_to_model(lx as f32, 3.0, 0.0);
            assert!(
                !collider_hits(&m.colliders, p, 0.1),
                "year {year} blocked at local x={lx}, y=3.0"
            );
        }
        for y in (3..=35).step_by(2) {
            let p = local_to_model(0.0, y as f32, 0.0);
            assert!(
                !collider_hits(&m.colliders, p, 0.1),
                "year {year} blocked under dome at y={y}"
            );
        }
        // Solid crossing piers must still collide!
        let pier = local_to_model(16.5, 10.0, 16.5);
        assert!(
            collider_hits(&m.colliders, pier, 0.1),
            "year {year} NE/SE pier missing collider"
        );
    }

    // Era-specific interior fittings.
    let m537 = hagia_at(537, Lod::Full);
    let m1453 = hagia_at(1453, Lod::Full);
    let m1847 = hagia_at(1847, Lod::Full);
    let m1935 = hagia_at(1935, Lod::Full);
    let m2020 = hagia_at(2020, Lod::Full);

    assert!(
        has_colour(&m537, [118, 52, 66]),
        "Byzantine porphyry omphalion"
    );
    assert!(has_colour(&m1453, [142, 46, 44]), "Ottoman crimson carpets");
    assert!(
        !has_colour(&m1453, [26, 62, 44]),
        "no Fossati medallions before 1847"
    );
    assert!(
        has_colour(&m1847, [26, 62, 44]),
        "Fossati green calligraphy medallions"
    );
    assert!(
        !has_colour(&m1935, [142, 46, 44]),
        "carpets removed in museum era"
    );
    assert!(
        has_colour(&m1935, [26, 62, 44]),
        "medallions kept in museum era"
    );
    assert!(has_colour(&m2020, [44, 132, 118]), "2020 turquoise carpets");
    assert!(
        has_colour(&m2020, [234, 228, 214]),
        "2020 cream apse drapery curtains"
    );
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
        // Far off, where only the outside is drawn (the hollow body keeps its inside stone).
        let m = surveyed_parts(&st_pauls(from), Lod::Far).unwrap();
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

#[test]
fn looking_up_inside_hagia_sophia_never_shows_the_sky() {
    for year in [537, 1200, 1600, 2025] {
        let m = hagia_at(year, Lod::Full);
        // Under the dome, both semi-domes, an exedra and both aisles.
        for (x, z) in [
            (0.3, 0.2),
            (-9.0, 6.0),
            (-24.0, 0.5),
            (24.0, -0.5),
            (27.0, 13.5),
            (2.0, 26.0),
            (-20.0, -26.0),
        ] {
            let way = crate::ceilings::open_sky(&m, local_to_model(x, 5.0, z));
            assert!(
                way.is_none(),
                "{year}: open sky from ({x}, {z}) towards {way:?}"
            );
        }
    }
}

/// A site's stages follow its dates: at every stop the stage standing there draws the parts, the
/// walls and the features the site's file has at the stop's own year. A date between two stages
/// would show late, or never, as Westminster's royal halls and St Paul's painted dome once did.
#[test]
fn every_stop_draws_what_the_site_file_has_that_year() {
    use timefly_core::deep_time::StopCatalog;
    use timefly_core::landmarks::params::Params;
    use timefly_core::landmarks::{standing_at, table};

    let mut checked = BTreeMap::new();
    for entry in &table::shipped().entries {
        for stop in StopCatalog::shipped().stops() {
            let Some(stage) = standing_at(entry, stop.age) else {
                continue;
            };
            let (Params::SurveyedParts(p) | Params::Westminster(p)) = &stage.params else {
                continue;
            };
            let site = Site::named(&p.site).expect("a surveyed site");
            let look = |year| {
                let era = site.at(year);
                let parts: Vec<_> = era.parts().map(|(i, _)| i).collect();
                let there: Vec<_> = site.features.keys().filter(|f| era.has(**f)).collect();
                (parts, there, era.walls())
            };
            let year = stop.age.year();
            assert!(
                look(p.year) == look(year),
                "{} at {year:?}: its stage of {:?} draws another year",
                entry.id,
                stage.from
            );
            *checked.entry(p.site.clone()).or_insert(0) += 1;
        }
    }
    let named: BTreeSet<_> = SITES.iter().map(|(name, _)| (*name).to_owned()).collect();
    assert_eq!(checked.into_keys().collect::<BTreeSet<_>>(), named);
}

/// Every feature the code can ask for is dated in exactly one site's file.
#[test]
fn every_feature_is_dated() {
    let mut dated: Vec<_> = SITES
        .iter()
        .flat_map(|(name, _)| {
            Site::named(name)
                .expect("a surveyed site")
                .features
                .into_keys()
        })
        .collect();
    dated.sort();
    let all: Vec<_> = (0..dated.len()).collect();
    assert_eq!(dated.iter().map(|f| *f as usize).collect::<Vec<_>>(), all);
    assert_eq!(
        dated.last(),
        Some(&Feature::VictoriaTower),
        "the last feature"
    );
}

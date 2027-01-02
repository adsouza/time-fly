//! The kits' models against the table's hulls, and when each vessel sails.

use timefly_core::deep_time::YearsBp;
use timefly_core::maritime::shipped_vessels;
use timefly_core::settlement::bce_age;

use crate::kits::exhausts;
use crate::prelude::*;
use crate::{cruise, kits, meshes, sails, timber};

fn archived_liners() -> timefly_core::maritime::VesselTable {
    timefly_core::maritime::table_from_json(include_str!(
        "../../../data/culture/archived-liners.json"
    ))
    .unwrap()
}

/// A hull with its deck.
fn whole_hull(h: &timefly_core::maritime::Hull, form: &kits::HullForm) -> timefly_geom::Builder {
    let shell = meshes::hull(h, form);
    let mut all = shell.skin;
    all.append(&shell.deck, Vec3::ZERO);
    all.shape().clone()
}

/// Every kit's hull keeps to its type's length and beam and reaches its draft; its spars,
/// cabins, funnels and sails keep to its length (a dragon reaches a little past it); and a boat
/// stays a handful of draws of at most a couple of thousand triangles, a few hundred more where
/// it is hung with shields.
#[test]
fn every_kit_keeps_to_its_hull() {
    let table = timefly_core::maritime::shipped_table();
    let mut kitted = Vec::new();
    let archive = archived_liners();
    for t in table.types.iter().chain(&archive.types) {
        let Some(kit) = kits::kit(&t.id) else {
            continue;
        };
        kitted.push(t.id.as_str());
        let (half_l, half_b) = (t.hull.length_m as f32 / 2.0, t.hull.beam_m as f32 / 2.0);
        let hull = whole_hull(&t.hull, &kit.form);
        let mut lowest = f32::MAX;
        for p in hull.positions() {
            assert!(
                p.x.abs() <= half_l + 1e-3 && p.z.abs() <= half_b + 1e-3,
                "{}: {p:?}",
                t.id
            );
            lowest = lowest.min(p.y);
        }
        assert!(
            (lowest + t.hull.draft_m as f32).abs() < 1e-3,
            "{}: {lowest}",
            t.id
        );
        let g = meshes::kit_geometry(&kit, &t.hull);
        let mut triangles = 0;
        let reach = half_l + if kit.dragon.is_some() { 1.4 } else { 0.0 };
        for b in g.body.iter().map(|p| p.part.shape()) {
            triangles += meshes::triangle_count(&b.mesh());
            for p in b.positions() {
                assert!(p.x.abs() <= reach + 1e-3, "{}: {p:?}", t.id);
            }
        }
        for (b, foot) in g
            .sails
            .iter()
            .flat_map(|(s, foot)| [(&s.cloth, foot), (&s.yards, foot)])
        {
            triangles += meshes::triangle_count(&b.mesh());
            for p in b.positions() {
                assert!((*p + *foot).x.abs() <= half_l + 1e-3, "{}: {p:?}", t.id);
            }
        }
        // Every oar shares one mesh and material (one instanced draw), as does the wheel.
        if let Some((oar, pins)) = &g.oars {
            triangles += meshes::triangle_count(&oar.part.shape().mesh()) * pins.len();
            for (thole, _) in pins {
                assert!(thole.x.abs() <= half_l + 1e-3, "{}: {thole:?}", t.id);
            }
        }
        if let Some((wheel, axle)) = &g.wheel {
            triangles += meshes::triangle_count(&wheel.part.shape().mesh());
            for p in wheel.part.shape().positions() {
                assert!((*p + *axle).x.abs() <= half_l + 1e-3, "{}: {p:?}", t.id);
            }
        }
        let draws = g.body.len()
            + g.sails.len()
            + usize::from(g.oars.is_some())
            + usize::from(g.wheel.is_some());
        // A cruise ship is the largest thing on the water, and few are ever near.
        let cruises = cruise::of_type(&t.id).is_some();
        assert!(
            draws <= if cruises { 13 } else { 8 },
            "{}: {draws} draws",
            t.id
        );
        let most = match (cruises, kit.shields.is_some()) {
            (true, _) => 9_000,
            (_, true) => 2_800,
            _ => 2_000,
        };
        assert!(triangles < most, "{}: {triangles}", t.id);
    }
    // The river types sail first.
    for id in [
        "harappan-river-boat",
        "nile-reed-skiff",
        "egyptian-plank-boat",
        "mesopotamian-reed-boat",
        "quffa",
        "chinese-junk",
        "river-paddle-steamer",
        "river-cargo-ship",
        "european-river-barge",
        "motor-barge",
        "dugout-canoe",
        "birchbark-canoe",
    ] {
        assert!(kitted.contains(&id), "{id}");
    }
    // The Harappan prow and stern rise above its deck.
    let harappan = kits::kit("harappan-river-boat").unwrap();
    let v = shipped_vessels()
        .iter()
        .find(|v| v.id == "harappan-river-boat")
        .unwrap();
    let hull = whole_hull(&v.hull, &harappan.form);
    let highest = hull
        .positions()
        .iter()
        .map(|p| p.y)
        .fold(f32::MIN, f32::max);
    assert!(highest > harappan.form.deck_m + 1.5, "{highest}");
}

#[test]
fn cargo_ship_hull_closes_ends_and_extends_deck_to_bow_and_stern() {
    let kit = kits::kit("cargo-ship").unwrap();
    let v = shipped_vessels()
        .iter()
        .find(|v| v.type_id == "cargo-ship")
        .unwrap();
    let b = whole_hull(&v.hull, &kit.form);
    let half_l = v.hull.length_m as f32 / 2.0;
    let deck_y = kit.form.deck_m - kit.form.deck_drop_m;
    let positions = b.positions();
    let has_end_cap = |sign: f32| {
        b.faces()
            .any(|pts| pts.iter().all(|p| (p.x - sign * half_l).abs() < 1e-3))
    };
    assert!(has_end_cap(-1.0), "stern transom must be closed");
    assert!(has_end_cap(1.0), "bow transom must be closed");
    let has_deck_at = |sign: f32| {
        positions
            .iter()
            .any(|p| (p.x - sign * half_l).abs() < 1e-3 && (p.y - deck_y).abs() < 0.2)
    };
    assert!(has_deck_at(-1.0), "deck must reach stern ring");
    assert!(has_deck_at(1.0), "deck must reach bow ring");
}

/// A longship's stem and sternpost sweep clear of the water into a dragon that stands over the
/// rail and looks ahead, and its shields hang along both sides over the oars' ports; a knarr, a
/// merchant's ship, has neither.
#[test]
fn a_longship_carries_a_dragon_and_a_row_of_shields_a_side() {
    let table = timefly_core::maritime::shipped_table();
    let of = |id: &str| {
        let t = table.types.iter().find(|t| t.id == id).unwrap();
        (kits::kit(id).unwrap(), t.hull)
    };
    let (kit, h) = of("norse-longship");
    let (half_l, half_b) = (h.length_m as f32 / 2.0, h.beam_m as f32 / 2.0);
    let ends = meshes::bottom_m(&kit.form, 1.0, h.draft_m as f32);
    assert!(ends > 2.0, "the stem's foot at {ends} m");
    let g = meshes::kit_geometry(&kit, &h);
    let points = |colour: usize| -> Vec<Vec3> {
        let pieces = g.body.iter().filter(|p| p.colour == colour);
        pieces
            .flat_map(|p| p.part.shape().positions().to_vec())
            .collect()
    };
    let stem = meshes::sheer_m(&kit.form, 1.0);
    let head = points(kit.spar_colour)
        .into_iter()
        .filter(|p| p.x > half_l + 0.7)
        .collect::<Vec<_>>();
    assert!(!head.is_empty() && head.iter().all(|p| p.y > stem + 1.0));

    let shields = kit.shields.unwrap();
    let bosses = points(shields.boss_colour);
    // Each boss stands farthest out at its middle.
    let middles: Vec<Vec3> = bosses.chunks(bosses.len() / 64).map(|b| b[0]).collect();
    assert_eq!(middles.len(), 64);
    let oars = g.oars.as_ref().unwrap();
    assert_eq!(oars.1.len(), 32);
    for m in &middles {
        let u = m.x / half_l;
        let rail = half_b * meshes::half_beam_share(&kit.form, u);
        assert!(m.z.abs() > rail - 0.05, "{m}: outside the rail at {rail}");
        let near = |a: f32, b: f32| (a - b).abs() < 0.6;
        let port = oars
            .1
            .iter()
            .find(|(p, side)| near(p.x, m.x) && side * m.z > 0.0);
        assert!(
            port.is_some_and(|(p, _)| p.y < m.y - 0.3 && p.y > 0.3),
            "{m}"
        );
    }
    // Yellow and black by turns.
    let [yellow, black] = shields
        .colours
        .map(|c| points(c).iter().filter(|p| p.x.abs() < 9.0).count());
    assert_eq!(yellow, black);

    let (knarr, _) = of("norse-knarr");
    assert!(knarr.dragon.is_none() && knarr.shields.is_none());
}

/// A mast that carries sail is rigged.
#[test]
fn masts_that_carry_sail_are_rigged() {
    let kit = kits::kit("european-sailing-ship").unwrap();
    let v = shipped_vessels()
        .iter()
        .find(|v| v.type_id == "european-sailing-ship")
        .unwrap();
    let rigged = meshes::kit_geometry(&kit, &v.hull);
    let mut bare = kit.clone();
    for m in &mut bare.masts {
        m.rig = kits::Rig::None;
    }
    let unrigged = meshes::kit_geometry(&bare, &v.hull);
    let ropes = |g: &meshes::KitGeometry| {
        g.body
            .iter()
            .find(|p| p.timber == Some(timber::SPAR))
            .map_or(0, |p| p.part.shape().positions().len())
    };
    assert!(ropes(&rigged) > ropes(&unrigged));
}

/// Every type has a kit, so every vessel sails in its era, on any water.
#[test]
fn vessels_sail_in_their_eras() {
    let age = bce_age(2260.0);
    let by_id = |id: &str| shipped_vessels().iter().find(|v| v.id == id).unwrap();
    for id in [
        "harappan-river-boat",
        "nile-reed-skiff",
        "euphrates-reed-boat",
    ] {
        assert!(sails(by_id(id), age), "{id}");
    }
    for id in ["solent-dinghy", "solent-yacht"] {
        let v = by_id(id);
        assert!(sails(v, YearsBp(0.0)));
        assert!(!sails(v, YearsBp(100.0)));
        let kit = kits::kit(&v.type_id).unwrap();
        assert!(matches!(kit.masts[0].rig, kits::Rig::Sloop { .. }));
        assert_eq!(meshes::kit_geometry(&kit, &v.hull).sails.len(), 1);
    }
    // Before glass fibre, the same waters carry wooden gaff yachts and dinghies.
    for (id, modern) in [
        ("solent-wooden-dinghy", "solent-dinghy"),
        ("solent-gaff-yacht", "solent-yacht"),
    ] {
        let (old, new) = (by_id(id), by_id(modern));
        assert!(
            sails(old, YearsBp(97.0)) && !sails(new, YearsBp(97.0)),
            "{id}"
        );
        assert!(
            !sails(old, YearsBp(35.0)) && sails(new, YearsBp(35.0)),
            "{id}"
        );
        let kit = kits::kit(&old.type_id).unwrap();
        assert!(matches!(kit.masts[0].rig, kits::Rig::Gaff { .. }), "{id}");
        assert_eq!(meshes::kit_geometry(&kit, &old.hull).sails.len(), 1);
    }
    assert!(sails(by_id("solent-gaff-yacht"), YearsBp(169.0)));
    assert!(!sails(by_id("solent-wooden-dinghy"), YearsBp(169.0)));
    // The Mediterranean's sailing ships, from 1526 to the end of sail (none at 1929).
    let cadiz = by_id("med-west-ship");
    assert!(sails(cadiz, YearsBp(500.)) && sails(cadiz, YearsBp(250.)));
    assert!(!sails(cadiz, YearsBp(97.)));
    // A sea lane's.
    assert!(sails(by_id("aegean-galley"), bce_age(1340.0)));
    assert!(!sails(by_id("aegean-galley"), bce_age(2975.0)));
    assert!(!sails(by_id("harappan-river-boat"), bce_age(1340.0)));
}

#[test]
fn passenger_generations_have_distinct_profiles_and_working_funnels() {
    let archive = archived_liners();
    // Each stack is its casing and its mouth, but for a cruise ship's, in its big top.
    for (id, age, funnels, working) in [
        ("ocean-mail", 136., 4, 2),
        ("ocean-express", 97., 8, 3),
        ("ocean-normandie", 91., 6, 2),
        ("ocean-cunard", 0., 2, 0),
        ("ocean-alaska", 0., 1, 0),
    ] {
        let v = shipped_vessels()
            .iter()
            .chain(&archive.vessels)
            .find(|v| v.id == id)
            .unwrap();
        assert!(sails(v, YearsBp(age)));
        assert_eq!(sails(v, YearsBp(0.)), age == 0.);
        let kit = kits::kit(&v.type_id).unwrap();
        assert_eq!(kit.funnels.len(), funnels);
        let mouths = exhausts(&kit, v.hull.length_m as f32);
        assert_eq!(mouths.len(), working);
        assert!(mouths.iter().all(|p| p.y > kit.form.deck_m + 15.));
        assert!(kit.colours.iter().any(|p| p.luminous));
    }
}

#[test]
fn every_sail_carries_finite_unit_cloth_weights() {
    let table = timefly_core::maritime::shipped_table();
    let mut checked = 0usize;
    for t in &table.types {
        let Some(kit) = kits::kit(&t.id) else {
            continue;
        };
        let g = meshes::kit_geometry(&kit, &t.hull);
        for (sail, _) in &g.sails {
            checked += 1;
            let n = sail.cloth.positions().len();
            assert_eq!(sail.cloth_uv.len(), n, "{}", t.id);
            assert_eq!(sail.cloth_span.len(), n, "{}", t.id);
            for &[belly, leech] in &sail.cloth_uv {
                assert!(
                    belly.is_finite() && (0.0..=1.0).contains(&belly),
                    "{}: belly {belly}",
                    t.id
                );
                assert!(
                    leech.is_finite() && (0.0..=1.0).contains(&leech),
                    "{}: leech {leech}",
                    t.id
                );
            }
            for &[span, phase] in &sail.cloth_span {
                assert!(span.is_finite() && span > 0.0, "{}: span {span}", t.id);
                assert!(phase.is_finite(), "{}: phase {phase}", t.id);
            }
        }
    }
    assert!(checked > 10, "expected sailing vessels, saw {checked}");
}

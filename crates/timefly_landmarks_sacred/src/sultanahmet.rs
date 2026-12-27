//! Surveyed Sultanahmet street blocks and the earlier Ottoman precinct. Coordinates
//! are east/south metres around the Blue Mosque; roof profiles without tags are schematic.
use super::Seat;
use super::castles::{Colour, GOLD, PALE, round};
use super::historic_sanctuaries::dome;
use super::models::{Lod, Model};
use super::parts::{face, paved_surface};
use crate::prelude::*;
use serde::Deserialize;
use std::sync::LazyLock;
use timefly_core::landmarks::params::sites::GroundedSitePhase;

#[derive(Deserialize)]
struct Plan {
    buildings: Vec<Footprint>,
    surfaces: Vec<(u8, bool, [[f32; 2]; 3])>,
}
#[derive(Deserialize)]
struct Footprint {
    id: u64,
    historic: bool,
    tone: usize,
    h: f32,
    rings: Vec<Vec<[f32; 2]>>,
    caps: Vec<[[f32; 3]; 3]>,
    boxes: Vec<[f32; 5]>,
}
const WALLS: [Colour; 6] = [
    [199, 185, 159],
    [207, 196, 171],
    [173, 159, 143],
    [183, 162, 136],
    [178, 166, 141],
    [178, 149, 115],
];
const ROOFS: [Colour; 6] = [
    [151, 103, 75],
    [130, 93, 76],
    [125, 123, 115],
    [153, 115, 89],
    [111, 118, 121],
    [153, 100, 66],
];

pub fn build(st: &GroundedSitePhase, seat: &Seat, lod: Lod) -> Option<Model> {
    static PLAN: LazyLock<Plan> = LazyLock::new(|| {
        serde_json::from_str(include_str!(
            "../../timefly/assets/landmarks/sultanahmet-footprints.json"
        ))
        .expect("surveyed Sultanahmet plans parse")
    });
    let modern = st.phase == "survey";
    let fountain = modern || st.phase == "fountain";
    let at = |x: f32, z: f32| seat.ground.as_ref().map_or(0., |g| g.at(x, z));
    let mut m = Model::default();
    for (material, historic, t) in &PLAN.surfaces {
        if !modern && !historic {
            continue;
        }
        let grass = *material == 1;
        let c = if grass {
            [115, 131, 83]
        } else {
            [184, 176, 156]
        };
        let top = if grass { 0.16 } else { 0.10 };
        paved_surface(&mut m, c, *t, top, &at);
    }
    for b in &PLAN.buildings {
        if !modern && !b.historic {
            continue;
        }
        let mut lo = f32::INFINITY;
        let mut high = f32::NEG_INFINITY;
        for [x, z] in &b.rings[0] {
            let h = at(*x, *z);
            lo = lo.min(h);
            high = high.max(h);
        }
        let top = ((lo + high) * 0.5 + b.h).max(high + 1.);
        for ring in &b.rings {
            // The data builder orients shells counterclockwise and holes clockwise.
            for (&a, &d) in ring.iter().zip(ring.iter().cycle().skip(1)) {
                let bottom = |[x, z]: [f32; 2]| Vec3::new(x, at(x, z) - 0.4, z);
                let u = Vec3::new(a[0], top, a[1]);
                let v = Vec3::new(d[0], top, d[1]);
                let edge = v - u;
                face(
                    m.part(WALLS[b.tone]),
                    &[bottom(a), bottom(d), v, u],
                    Vec3::new(edge.z, 0., -edge.x),
                );
            }
        }
        for cap in &b.caps {
            face(
                m.part(ROOFS[b.tone]),
                &cap.map(|[x, z, rise]| Vec3::new(x, top + rise, z)),
                Vec3::Y,
            );
            if lod != Lod::Far {
                face(
                    m.part(WALLS[b.tone]),
                    &cap.map(|[x, z, _]| Vec3::new(x, at(x, z) - 0.4, z)),
                    Vec3::NEG_Y,
                );
            }
        }
        for &[x, z, length, width, rise] in &b.boxes {
            let top = top + rise;
            m.collide(
                Vec3::new(x, (top + lo) * 0.5, z),
                Vec3::new(length, top - lo, width),
            );
        }
        if b.id == 103953125 {
            let p = Vec2::new(32., -149.);
            round(&mut m, PALE, p, &[(9.8, top), (9.3, top + 2.4)], 16);
            dome(&mut m, [114, 124, 129], p, top + 2.4, 9.6, 6.8, 20);
        }
    }
    if fountain {
        let p = Vec2::new(7.2, -186.);
        let y = at(p.x, p.y);
        round(
            &mut m,
            PALE,
            p,
            &[(5., y - 0.2), (5., y + 0.9), (3.8, y + 1.4)],
            8,
        );
        for i in 0..8 {
            let q = p + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 8.) * 3.7;
            round(
                &mut m,
                [114, 124, 107],
                q,
                &[(0.32, y + 0.8), (0.22, y + 5.)],
                8,
            );
        }
        dome(&mut m, [105, 126, 112], p, y + 5., 4.5, 3., 16);
        round(&mut m, GOLD, p, &[(0.19, y + 7.9), (0.04, y + 8.45)], 6);
    }
    m.batch_flat_parts();
    Some(m)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn far_views_keep_every_roof_mapped_for_the_active_stage() {
        let plan: Plan = serde_json::from_str(include_str!(
            "../../timefly/assets/landmarks/sultanahmet-footprints.json"
        ))
        .unwrap();
        for (phase, modern) in [("survey", true), ("fountain", false), ("complex", false)] {
            let params = serde_json::from_value(
                serde_json::json!({"site": "sultanahmet-precinct", "phase": phase}),
            )
            .unwrap();
            let model = build(&params, &crate::Seat::default(), Lod::Far).unwrap();
            let drawn = model
                .meshes()
                .into_iter()
                .filter(|(colour, _)| ROOFS.contains(colour))
                .map(|(_, mesh)| mesh.count_vertices() / 3)
                .sum::<usize>();
            let surveyed = plan
                .buildings
                .iter()
                .filter(|b| modern || b.historic)
                .map(|b| b.caps.len())
                .sum::<usize>();
            assert_eq!(drawn, surveyed, "{phase}");
        }
    }

    #[test]
    fn the_modern_survey_keeps_the_square_open_and_the_market_along_its_street() {
        let plan: Plan = serde_json::from_str(include_str!(
            "../../timefly/assets/landmarks/sultanahmet-footprints.json"
        ))
        .unwrap();
        assert_eq!(plan.buildings.len(), 423);
        let count = |p: Vec2| {
            plan.buildings
                .iter()
                .filter(|b| {
                    b.boxes
                        .iter()
                        .any(|r| (p.x - r[0]).abs() < r[2] * 0.5 && (p.y - r[1]).abs() < r[3] * 0.5)
                })
                .count()
        };
        assert_eq!(count(Vec2::new(-99.9, -54.3)), 0);
        assert_eq!(count(Vec2::new(-124.2, -25.)), 0);
        assert!(
            plan.buildings
                .iter()
                .any(|b| b.id == 103953128 && b.historic)
        );
        assert_eq!(plan.buildings.iter().filter(|b| b.historic).count(), 6);
        assert!(
            plan.surfaces
                .iter()
                .any(|(material, historic, _)| *material == 0 && *historic)
        );
    }

    #[test]
    fn german_fountain_appears_in_1900_and_not_in_1617() {
        let has_gold = |phase| {
            let params = serde_json::from_value(
                serde_json::json!({"site": "sultanahmet-precinct", "phase": phase}),
            )
            .unwrap();
            let model = build(&params, &crate::Seat::default(), Lod::Full).unwrap();
            model.meshes().into_iter().any(|(c, _)| c == GOLD)
        };
        assert!(!has_gold("complex"));
        assert!(has_gold("fountain"));
        assert!(has_gold("survey"));
    }
}

//! The neighborhoods' models: they fit their ground, thin out with distance and let the fly
//! through where people walk.
use super::*;
use crate::interiors::probe::{hits, top_near};
use timefly_core::landmarks::params::Params;
use timefly_core::landmarks::table::shipped;

fn of(id: &str) -> impl Iterator<Item = (&'static timefly_core::landmarks::table::Entry, usize)> {
    let e = shipped().entries.iter().find(|e| e.id == id).unwrap();
    let stands = |i: &usize| e.stages[*i].top_m.is_some();
    (0..e.stages.len()).filter(stands).map(move |i| (e, i))
}

fn model(id: &str, stage: usize, lod: Lod) -> Model {
    let e = shipped().entries.iter().find(|e| e.id == id).unwrap();
    let Params::WorldSite(site) = &e.stages[stage].params else {
        panic!("a world site");
    };
    crate::world::build(&site.site, site.phase.as_deref(), None, lod).expect("a model")
}

const ALL: [&str; 13] = [
    "toronto-crescent-town",
    "toronto-crescent-place",
    "toronto-crescent-town-walkway",
    "toronto-carpet-factory",
    "toronto-toy-factory",
    "toronto-inglis-works",
    "toronto-central-prison-chapel",
    "toronto-distillery-district",
    "toronto-stone-distillery",
    "toronto-worts-windmill",
    "toronto-muchmusic",
    "toronto-city-hall",
    "toronto-nathan-phillips-square",
];

#[test]
fn models_fit_their_footprints_and_thin_out_with_distance() {
    for (e, stage) in ALL.into_iter().flat_map(of) {
        let half = e.footprint.rect.map(|v| v as f32 / 2.);
        let mut previous = 60_000;
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let m = model(&e.id, stage, lod);
            let mut top = 0_f32;
            for p in m.triangles().flatten() {
                assert!(
                    p.x.abs() <= half[0] && p.z.abs() <= half[1],
                    "{} {stage} {p}",
                    e.id
                );
                top = top.max(p.y);
            }
            let want = e.stages[stage].top_m.unwrap() as f32;
            assert!(
                (top - want).abs() < 0.5,
                "{} {stage}: {top} for {want}",
                e.id
            );
            // One finish a colour: each colour makes one mesh.
            let mut colours: Vec<_> = m.meshes().into_iter().map(|(c, _)| c).collect();
            colours.sort_unstable();
            let twice: Vec<_> = colours.windows(2).filter(|w| w[0] == w[1]).collect();
            assert!(twice.is_empty(), "{} {stage}: {twice:?}", e.id);
            let n = m.triangles().count();
            assert!(
                n < previous,
                "{} {stage} {lod:?}: {n} after {previous}",
                e.id
            );
            previous = n;
        }
        let n = model(&e.id, stage, Lod::Full).colliders.len();
        assert!(n < 900, "{} {stage}: {n} colliders", e.id);
    }
}

/// Every building of a model stands on ground that its entry clears of mapped houses.
#[test]
fn tall_parts_stand_on_cleared_ground() {
    for (e, stage) in ALL.into_iter().flat_map(of) {
        let spots = e.stages[stage]
            .spots_m
            .as_ref()
            .or(e.footprint.spots_m.as_ref());
        let Some(spots) = spots else { continue };
        for c in &model(&e.id, stage, Lod::Far).colliders {
            if c.centre.y - c.half.y > 1. || c.half.x.max(c.half.z) < 1. {
                continue; // carried over the road, or a post under it
            }
            if c.centre.y + c.half.y < 1. {
                continue; // a street's paving
            }
            let near = spots.iter().any(|&[x, z, r]| {
                Vec2::new(x as f32, z as f32).distance(c.centre.xz()) < r as f32 + 1.
            });
            assert!(near, "{} {stage}: {}", e.id, c.centre);
        }
    }
}

#[test]
fn the_five_towers_of_crescent_town_have_their_own_heights() {
    let west = model("toronto-crescent-town", 2, Lod::Full);
    let east = model("toronto-crescent-place", 0, Lod::Full);
    for (m, [x, z], high) in [
        (&west, [-64., -34.], 87.2),
        (&west, [29., 11.], 90.),
        (&west, [2., -74.], 108.),
        (&east, [9., -44.], 85.3),
        (&east, [-41., 36.], 85.3),
    ] {
        assert!((top_near(m, x, z, 22.) - high).abs() < 0.5, "{x} {z}");
    }
}

#[test]
fn the_fly_passes_under_the_shops_and_through_the_walkway() {
    let west = model("toronto-crescent-town", 2, Lod::Full);
    // Crescent Town Road runs under the slanting hall.
    let hall = Vec3::new(112., 0., 65.);
    assert!(hits(&west.colliders, hall + Vec3::Y * 7., 0.05));
    assert!(!hits(&west.colliders, hall + Vec3::Y * 2., 0.05));
    let walk = model("toronto-crescent-town-walkway", 0, Lod::Full);
    for i in 0..80 {
        let p = Vec3::new(-40. + i as f32, 5.8, 5.);
        assert!(!hits(&walk.colliders, p, 0.3), "{p}");
        assert!(
            hits(&walk.colliders, p - Vec3::Y * 1.6, 0.05),
            "a floor at {p}"
        );
    }
}

#[test]
fn the_market_street_is_open_from_end_to_end() {
    let m = model("toronto-inglis-works", 3, Lod::Full);
    for i in 0..95 {
        let p = Vec3::new(-68. + i as f32, 4., 0.);
        assert!(!hits(&m.colliders, p, 0.4), "{p}");
    }
}

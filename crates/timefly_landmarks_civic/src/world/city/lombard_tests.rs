//! The crooked block keeps to its own ground: on the slope, and between the houses' fronts.
use super::lombard::{BENDS, build};
use super::lombard_lie::LIE;
use super::*;
use timefly_core::city_ground;
use timefly_core::deep_time::YearsBp;
use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::landmarks;
use timefly_core::region::falls_ground::FallsGround;
use timefly_core::region::grid::RegionSpec;

fn model(phase: &str, lod: Lod) -> Site<'_> {
    let mut s = Site::new(lod, Some(phase), false);
    build(&mut s);
    s
}

#[test]
fn the_slope_is_the_citys_survey() {
    let middle = geo_to_render(latlon_to_geo(37.8, -122.42));
    let spec = RegionSpec::new(middle, YearsBp(0.), 1);
    let placed = landmarks::for_region(&spec);
    let p = (placed.iter())
        .find(|p| p.entry.id == "sanfrancisco-lombard-street")
        .unwrap();
    let base = p.entry.ground.height_m.unwrap() as f32;
    let city = (city_ground::all().iter()).find_map(|c| c.ground(&spec.frame().basis()));
    let ground = FallsGround::new(vec![city.unwrap()]);
    for i in -12..=12 {
        for z in [-10., 0., 10.] {
            let x = 5. * i as f32;
            let q = p.point(x.into(), z.into());
            let survey = ground.fold(q.x as f32, q.y as f32, 0.);
            let ours = base + LIE.at(Vec2::new(x, z));
            assert!(
                (survey - ours).abs() < 0.1,
                "{x}, {z}: {ours} m, not {survey}"
            );
        }
    }
}

/// Lombard Street is known for its eight bends.
#[test]
fn the_street_turns_eight_times() {
    let ways = BENDS.windows(2).map(|w| w[1][1] > w[0][1]);
    let ways: Vec<bool> = ways.collect();
    assert_eq!(ways.windows(2).filter(|w| w[0] != w[1]).count(), 8);
}

#[test]
fn every_stage_lies_on_the_slope_between_the_houses() {
    for phase in ["track", "cobbled", "shrubs", "gardens"] {
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let s = model(phase, lod);
            for p in s.m.triangles().flatten() {
                let over = p.y - LIE.at(p.xz());
                assert!(p.x.abs() < 63.1 && p.z.abs() <= 10.5, "{phase} {lod:?} {p}");
                assert!(
                    (-1.5..2.).contains(&over),
                    "{phase} {lod:?} {p}: {over} m up"
                );
            }
        }
    }
}

/// Nothing is planted on the bricks.
#[test]
fn the_carriageway_is_clear() {
    let s = model("gardens", Lod::Full);
    let line = BENDS.map(Vec2::from);
    for p in s.m.triangles().flatten() {
        let q = p.xz();
        let near = |w: &[Vec2]| {
            let way = w[1] - w[0];
            let t = ((q - w[0]).dot(way) / way.length_squared()).clamp(0., 1.);
            q.distance(w[0] + way * t)
        };
        let from_middle = line.windows(2).map(near).fold(f32::INFINITY, f32::min);
        let over = p.y - LIE.at(q);
        assert!(
            from_middle > 1.5 || over < 0.5,
            "{p} is {over} m over the bricks"
        );
    }
}

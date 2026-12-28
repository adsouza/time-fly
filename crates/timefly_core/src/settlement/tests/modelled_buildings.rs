//! City buildings with a model of their own among the mapped ones
//! ([`crate::landmarks::city_buildings`]).

use crate::deep_time::YearsBp;
use crate::geo::{geo_to_render, latlon_to_geo};
use crate::landmarks::city_buildings;
use crate::region::grid::RegionSpec;
use crate::settlement::city::skyline::{self, District};
use crate::works::Works;
use bevy_math::DVec2;

/// A modelled building takes the place of the mapped one, every piece of it and its garage, and
/// of no neighbour.
#[test]
fn the_apartments_at_broadway_and_96th_replace_their_own_mapped_pieces_alone() {
    let e = &city_buildings::shipped().entries[0];
    let [lat, lon] = e.anchor;
    let centre = geo_to_render(latlon_to_geo(lat, lon));
    let works = Works::for_region(&RegionSpec::new(centre, YearsBp::of_year(2026), 7));
    let model = works
        .landmarks()
        .find(|l| city_buildings::is_city_building(l.entry))
        .expect("the corner building");
    let plan = skyline::shipped()
        .iter()
        .position(|p| p.id == "manhattan")
        .expect("Manhattan");
    let (mut replaced, mut kept) = (0, 0);
    for &ij in skyline::shipped()[plan].districts() {
        let district = District::Grid {
            plan: plan as u16,
            ij,
        };
        for b in skyline::layout(district, centre).buildings {
            let f = b.footprint;
            let at = DVec2::from(f.centre);
            if at.distance(model.centre) > 100.0 {
                continue;
            }
            let axis = DVec2::new(f.yaw.cos(), -f.yaw.sin());
            let gives_way = works.overlaps_landmark(at, axis, f.half.into());
            assert_eq!(gives_way, model.contains(at, 0.0), "{b:?}");
            if gives_way {
                replaced += 1;
            } else {
                kept += 1;
            }
        }
    }
    assert!(replaced >= 5 && kept >= 5, "{replaced} and {kept}");
}

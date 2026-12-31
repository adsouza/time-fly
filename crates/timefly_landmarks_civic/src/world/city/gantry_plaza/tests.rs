use super::super::super::tests::{at, at_lod, occupied};
use super::*;

const WORKS: &str = "newyorkcity-acme-koala-works";
const SIGN: &str = "newyorkcity-acme-koala-sign";
const NORTH: &str = "newyorkcity-long-island-gantries-north";
const SOUTH: &str = "newyorkcity-long-island-gantries-south";

/// The box round everything of `colour`.
fn span(m: &Model, colour: Colour) -> [Vec3; 2] {
    let points = m.looks().into_iter().filter(|(l, _)| l.colour == colour);
    let points = points.flat_map(|(_, mesh)| {
        let at = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        at.as_float3().unwrap().to_vec()
    });
    points.fold([Vec3::INFINITY, Vec3::NEG_INFINITY], |[lo, hi], p| {
        [lo.min(p.into()), hi.max(p.into())]
    })
}

#[test]
fn the_sign_keeps_its_published_size() {
    let m = at(SIGN, 2026);
    let [lo, hi] = span(&m, script::RED);
    // 150 feet of grid, letters' feet 20 feet up, and a top near 70 feet.
    assert!(lo.y > 5.9 && lo.y < 6.3, "{lo}");
    assert!(hi.y > 18.5 && hi.y < 21.4, "{hi}");
    let [lo, hi] = span(&m, STEEL);
    assert!((hi.x - lo.x - 45.7).abs() < 0.6, "{}", hi.x - lo.x);
    assert_eq!(
        m.triangles().flatten().filter(|p| p.x.abs() > 24.).count(),
        0
    );
}

#[test]
fn a_fly_can_pass_between_the_letters_but_not_through_them() {
    let m = at(SIGN, 2026);
    // The big P's bowl, the K's back, and the sweep under the first word.
    for (x, y) in [(-12.9, 16.1), (-0.1, 11.5), (-8.1, 7.1)] {
        assert!(occupied(&m, x, y, 0.), "{x} {y}");
    }
    // Inside the P's bowl, over the small letters, and in the loop at the K's foot.
    for (x, y) in [(-14.7, 15.2), (-5., 15.), (3.6, 8.7), (0., 2.5)] {
        assert!(!occupied(&m, x, y, 0.), "{x} {y}");
    }
}

#[test]
fn the_letters_front_faces_look_over_the_river() {
    for lod in [Lod::Full, Lod::Mid, Lod::Far] {
        let m = at_lod(SIGN, 2026, lod);
        let front = m.triangles().filter(|t| t.iter().all(|p| p.z == 0.3));
        let mut count = 0;
        for [a, b, c] in front {
            assert!((b - a).cross(c - a).z >= -1e-4, "{a}");
            count += 1;
        }
        assert!(count > 100, "{count}");
    }
}

#[test]
fn the_sign_moves_from_the_roof_to_the_park() {
    let [lo, _] = span(&at(WORKS, 1950), script::RED);
    assert!(lo.y > 14., "{lo}");
    use timefly_core::deep_time::YearsBp;
    use timefly_core::landmarks::{standing_at, table::shipped};
    let stands = |id: &str, year| {
        let entry = shipped().entries.iter().find(|e| e.id == id).unwrap();
        standing_at(entry, YearsBp::of_year(year)).is_some_and(|s| s.state.has_footprint())
    };
    for year in [1929, 1950, 1974, 1991, 2006, 2026] {
        assert_eq!(stands(WORKS, year), (1940..2004).contains(&year), "{year}");
        assert_eq!(stands(SIGN, year), year >= 2009, "{year}");
    }
    // The swirled bottle has streaks on it.
    let parts = |year| at(WORKS, year).triangles().count();
    assert!(parts(1991) > parts(1950));
}

#[test]
fn a_fly_can_go_through_the_gantries() {
    for (id, middles) in [(NORTH, [-13.5, 9.2]), (SOUTH, [-9.3, 5.3])] {
        for year in [1929, 1991, 2026] {
            let m = at(id, year);
            for x in middles {
                for z in [-6., -2., 0., 2., 6.] {
                    assert!(!occupied(&m, x, 4.5, z), "{id} {year}: {x} {z}");
                }
                assert!(occupied(&m, x, 9.5, m_front(id)), "{id} {year}: {x}");
            }
        }
        let [lo, hi] = span(&at(id, 2026), [214, 84, 52]);
        assert!(hi.x - lo.x > 25. && hi.y < 12.6 && lo.y > 8.6, "{lo} {hi}");
    }
}

/// The plane of a pair's river girder.
fn m_front(id: &str) -> f32 {
    if id == NORTH { 1.95 } else { 1.3 }
}

#[test]
fn the_float_bridges_go_with_the_barges() {
    for id in [NORTH, SOUTH] {
        let deck = |year| {
            occupied(
                &at(id, year),
                if id == NORTH { -11.3 } else { -7.2 },
                0.,
                0.,
            )
        };
        assert!(
            deck(1929) && deck(1974) && !deck(1991) && !deck(2026),
            "{id}"
        );
    }
}

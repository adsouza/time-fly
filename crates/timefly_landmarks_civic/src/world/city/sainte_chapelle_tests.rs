use super::*;
use crate::interiors::probe::{blocked, hits, volume};

const ID: &str = "paris-sainte-chapelle";

fn built(year: i32, lod: Lod) -> Model {
    crate::world::tests::at_lod(ID, year, lod)
}

fn flight(m: &Model, way: &[[f32; 3]]) -> Option<Vec3> {
    let way: Vec<Vec3> = way.iter().map(|&p| p.into()).collect();
    way.windows(2).find_map(|w| blocked(m, w[0], w[1]))
}

#[test]
fn the_fly_enters_both_chapels_from_their_porches() {
    for year in [1350, 1900] {
        for m in [Lod::Full, Lod::Mid].map(|l| built(year, l)) {
            assert!(volume(&m) > 0.);
            // In at the upper door, down the chapel, up under the vault and round the shrine.
            let upper = [
                [0., 10.5, 26.],
                [0., 10.5, 12.],
                [0., 14., -8.],
                [0., 27.6, 5.],
                [0., 27.6, -9.],
                [3.4, 14., -9.],
                [3.4, 12., -13.],
            ];
            assert_eq!(flight(&m, &upper), None, "{year}");
            // And at the lower, between the columns and up an aisle.
            let lower = [[0., 3., 26.], [0., 3., -9.], [4.3, 3., -9.], [4.3, 3., 12.]];
            assert_eq!(flight(&m, &lower), None, "{year}");
            assert_eq!(m.doors.len(), 2);
            // The floors, the glass, the vault and the roof hold.
            for p in [
                [0., 7.6, 0.],
                [5.7, 18., bay(1)],
                [-5.7, 18., bay(2)],
                [0., 18., APSE - 5.7],
                [0., 29.4, 0.],
                [0., 36., 8.],
            ] {
                assert!(hits(&m.colliders, p.into(), 0.1), "{year}: {p:?} open");
            }
        }
    }
}

/// The upper chapel is as wide and high as the record gives it, 10.7 m and 20.6 m, and all but
/// walled in glass: about 670 m² of it.
#[test]
fn the_upper_chapel_has_its_recorded_size_and_its_glass() {
    let m = built(1350, Lod::Full);
    let from = Vec3::new(0., UP + 5., bay(2) + 1.);
    let reach = |way: Vec3| {
        (0..800)
            .map(|i| 0.05 * i as f32)
            .find(|t| hits(&m.colliders, from + way * *t, 0.02))
            .expect("a wall")
    };
    let wide = reach(Vec3::X) + reach(Vec3::NEG_X);
    assert!((wide - 10.7).abs() < 0.3, "{wide}");
    let crown = ((SPRING + RISE) - UP - 20.6).abs();
    assert!(crown < 0.1, "{crown}");
    let glazed: f32 = windows(HALF)
        .iter()
        .map(|&(_, _, apse)| {
            let [_, wide, high] = if apse { APSE_WINDOW } else { LONG_WINDOW };
            wide * (high - 0.35 * wide)
        })
        .sum();
    assert_eq!(windows(HALF).len(), 15);
    assert!((glazed - 670.).abs() < 40., "{glazed}");
}

/// Inside, the glass glows with the day; outside it is the lamps' to light.
#[test]
fn its_glass_is_seen_from_both_sides() {
    let sides = |lod| {
        let looks = built(1900, lod).looks();
        [Side::Inside, Side::Outside].map(|side| {
            let stained = |f: Finish| f == Finish::Stained(side);
            looks.iter().filter(|(l, _)| stained(l.finish)).count()
        })
    };
    let [inside, outside] = sides(Lod::Full);
    assert!(inside >= 7 && outside >= 4, "{inside} {outside}");
    assert_eq!(sides(Lod::Far)[0], 0);
    assert!(sides(Lod::Far)[1] > 0);
}

#[test]
fn a_new_rose_replaced_the_first_in_the_1490s() {
    let old = built(1489, Lod::Full);
    let new = built(1490, Lod::Full);
    assert!(old.triangles().zip(new.triangles()).any(|(a, b)| a != b));
}

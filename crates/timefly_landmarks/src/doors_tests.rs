use super::*;
use crate::doors::{Door, MAX_LAMPS, OAK, distance_to_rooms};
use crate::interiors::probe::hits;
use crate::prelude::*;
use crate::{Seat, moving};
use timefly_core::landmarks::table::{Entry, shipped};

/// The buildings whose interiors are modelled, with how many of their stages have a hall.
pub const ENTERABLE: &[(&str, usize)] = &[
    ("grand-central", 1),
    ("hagia-sophia", 20),
    ("sultan-ahmed-mosque", 1),
    ("st-peters-basilica", 4),
    ("dome-of-the-rock", 3),
    ("sagrada-familia", 4),
    ("brasilia-cathedral", 2),
    ("guggenheim-new-york", 4),
    ("notre-dame-paris", 6),
    ("st-pauls-cathedral", 7),
    ("florence-duomo", 2),
    ("cordoba", 3),
    ("taj-mahal", 1),
    ("berlin-reichstag-building", 1),
    ("london-british-museum", 3),
    ("paris-musee-dorsay", 2),
    // One chapel over another, a door to each.
    ("paris-sainte-chapelle", 2),
    ("pantheon-rome", 2),
    ("nara-daibutsu", 3),
    ("kamakura-daibutsu", 1),
    ("abu-simbel", 1),
    // Its door lies under the sand from 550 BCE until 1910.
    ("abu-simbel-original", 4),
    ("lalibela-giyorgis", 1),
    ("lalibela-medhane", 2),
    ("lalibela-maryam", 2),
    ("lalibela-amanuel", 2),
    ("rome-sistine-chapel", 4),
    // Open always: a train shed and a temple with columns in its entrance.
    ("st-pancras", 2),
    ("lincoln-memorial", 1),
    ("temple-of-heaven", 3),
    ("great-mosque-djenne", 1),
    ("shah-isfahan", 1),
    ("registan", 2),
    ("hassan-ii", 1),
    ("lotus-temple", 1),
    ("washingtondc-library-of-congress", 1),
    ("baltimore-peabody-library", 1),
    ("baltimore-mount-vernon-church", 2),
    ("baltimore-st-michael-ukrainian", 1),
    ("toronto-casa-loma", 1),
    ("albany-dudley-observatory", 2),
    ("london-science-museum", 3),
    ("london-tate-britain", 3),
    // The power station's turbine hall too, before and after it shut.
    ("london-tate-modern", 4),
    // The White Tower, up its timber stair.
    ("london-tower-of-london", 3),
    ("newyorkcity-american-museum-of-natural-history", 3),
    ("newyorkcity-roosevelt-memorial", 1),
    // The Rose Center's cube, since 2000.
    ("newyorkcity-hayden-planetarium", 1),
    ("newyorkcity-metropolitan-museum-of-art", 2),
    ("newyorkcity-museum-of-modern-art", 4),
    // The Hall of Supreme Harmony.
    ("forbidden-city", 2),
    // A chapel under a chapel, its doors in the porch.
    ("sedlec-ossuary", 4),
    // Mines.
    ("zipaquira-salt-cathedral", 1),
    ("wieliczka-salt-mine", 5),
    ("khewra-salt-mine", 3),
    ("turda-salt-mine", 2),
    ("hallstatt-salt-mine", 4),
    ("naica-mine", 3),
    ("cerro-rico-mine", 4),
    ("llechwedd-slate-mine", 3),
    ("iwami-ryugenji-mabu", 3),
    ("pommery-chalk-cellars", 3),
    ("spiennes-flint-mines", 2),
    ("eisinga-planetarium", 1),
    ("reichenau-st-george", 2),
    ("gonabad-qanat", 2),
    ("old-timers-mine", 2),
    ("st-elijah-coober-pedy", 1),
    ("nefertari-tomb", 4),
    ("tutankhamun-tomb", 5),
    ("giza-khufu", 3),
];

fn entry(id: &str) -> &'static Entry {
    let mut entries = shipped().entries.iter();
    entries.find(|e| e.id == id).expect("a shipped landmark")
}

/// Every stage of `id` with lamps, up close.
pub fn lit(id: &str) -> Vec<Model> {
    entry(id)
        .stages
        .iter()
        .filter_map(|s| crate::models::build(&s.params, &Seat::default(), Lod::Full))
        .filter(|m| !m.lamps.is_empty())
        .collect()
}

fn flat(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}

#[test]
fn every_building_with_an_interior_has_doors_and_lamps() {
    for &(id, stages) in ENTERABLE {
        let models = lit(id);
        assert_eq!(models.len(), stages, "{id}");
        for m in &models {
            let open = ["st-pancras", "lincoln-memorial"].contains(&id);
            assert_eq!(m.doors.is_empty(), open, "{id}");
            assert!(m.lamps.len() <= MAX_LAMPS, "{id}: {}", m.lamps.len());
            for l in &m.lamps {
                assert_eq!(distance_to_rooms(&[*l], l.at), 0.0, "{id}: {l:?}");
            }
        }
    }
}

/// Shut, each door fills its doorway; open, the way through it is as clear as the doorway was.
#[test]
fn each_door_fills_its_doorway_and_opens_it() {
    for &(id, _) in ENTERABLE {
        for m in lit(id) {
            for d in &m.doors {
                let y = 0.5 * (d.y[0] + d.y[1]);
                let way = |t: f32, side: f32| flat(d.at + d.inward * t + d.along() * side, y);
                let shut = |p: Vec3| hits(&d.colliders(0.0), p, 0.1);
                let open = |p: Vec3| hits(&d.colliders(1.0), p, 0.1);
                for k in -3_i32..=3 {
                    let side = d.half_m * 0.3 * k as f32;
                    assert!(shut(way(0.0, side)), "{id}: shut at {side} of {d:?}");
                    // The boxes round curved masonry reach past its curve, over the door's edge.
                    let curved = ["sagrada-familia", "pantheon-rome"].contains(&id);
                    if curved && k.abs() == 3 {
                        continue;
                    }
                    let stuck = m
                        .colliders
                        .iter()
                        .find(|c| hits(&[**c], way(0.0, side), 0.05));
                    assert!(stuck.is_none(), "{id}: {stuck:?} in {d:?}");
                }
                // The great pier under Albany's telescope stands three metres behind its door.
                let clear = if id == "albany-dudley-observatory" {
                    6
                } else {
                    10
                };
                for k in -5..=clear {
                    let p = way(0.4 * k as f32, 0.0);
                    let stuck = m.colliders.iter().find(|c| hits(&[**c], p, 0.1));
                    assert!(
                        !open(p) && stuck.is_none(),
                        "{id}: {stuck:?} at {p} of {d:?}"
                    );
                }
                // The jambs and the lintel stand round it.
                let beyond = |s: f32| {
                    (1..=8)
                        .any(|k| hits(&m.colliders, way(0.0, s * (d.half_m + 0.2 * k as f32)), 0.1))
                };
                assert!(beyond(1.0) && beyond(-1.0), "{id}: jambs of {d:?}");
                let lintel =
                    (1..=8).any(|k| hits(&m.colliders, flat(d.at, d.y[1] + 0.2 * k as f32), 0.15));
                assert!(lintel, "{id}: lintel of {d:?}");
            }
        }
    }
}

#[test]
fn a_leaf_turns_about_its_hinge_and_carries_its_box() {
    let d = Door {
        at: Vec2::new(5.0, -3.0),
        inward: Vec2::from_angle(0.7),
        half_m: 2.0,
        y: [0.65, 6.0],
        colour: OAK,
    };
    for leaf in 0..Door::LEAVES {
        let (hinge, way, _) = d.hinge(leaf);
        let shut = d.colliders(0.0)[leaf];
        assert!(
            (flat(d.at, shut.centre.y) - shut.centre)
                .dot(flat(d.inward, 0.0))
                .abs()
                < 1e-4
        );
        for open in [0.0, 0.3, 1.0] {
            let (t, r) = d.pose(leaf, open);
            let jamb = flat(hinge, 1.0);
            assert!((r * jamb + t - jamb).length() < 1e-4, "the hinge stays");
            let moved = r * shut.centre + t;
            assert!((moved - d.colliders(open)[leaf].centre).length() < 1e-4);
            let tip = r * flat(hinge + way * d.half_m, 1.0) + t;
            let inward = (tip.xz() - d.at).dot(d.inward);
            assert!((0.0..=d.half_m).contains(&(inward + 1e-4)), "{inward}");
        }
        assert!(!d.leaf(leaf, Lod::Full).looks().is_empty());
        assert!(d.leaf(leaf, Lod::Far).looks().is_empty());
    }
}

#[test]
fn doors_and_lamps_turn_with_their_model() {
    let mut m = Model::default();
    m.hang_doors(OAK, true, &[[-2.0, 2.0, 5.0]], [10.0, -1.0], 0.65);
    let door = m.doors[0];
    m.light_doorway(&door);
    let quarter = std::f32::consts::FRAC_PI_2;
    let mut placed = Model::default();
    placed.extend_placed(m, Vec2::new(100.0, 0.0), quarter);
    // The model's +z turns onto -x.
    let d = placed.doors[0];
    assert!((d.at - Vec2::new(90.0, 0.0)).length() < 1e-4, "{d:?}");
    assert!((d.inward - Vec2::X).length() < 1e-4, "{d:?}");
    let inside = flat(d.at + d.inward * 5.0, 2.0);
    assert_eq!(distance_to_rooms(&placed.lamps, inside), 0.0);
    let behind = flat(d.at + d.inward * 40.0, 2.0);
    assert!((distance_to_rooms(&placed.lamps, behind) - 33.0).abs() < 1e-3);
}

#[test]
fn a_door_opens_for_a_fly_near_the_ground_only() {
    let d = lit("grand-central")[0].doors[1];
    let t = d.trigger();
    let near = flat(d.at - d.inward * 30.0, 5.0);
    assert!(t.step(0.0, t.distance_m(near), 0.1) > 0.0);
    assert_eq!(t.step(0.0, t.distance_m(near.with_y(300.0)), 0.1), 0.0);
    let params = &entry("grand-central").stages[0].params;
    assert_eq!(moving::movers(params, &lit("grand-central")[0]).len(), 7);
}

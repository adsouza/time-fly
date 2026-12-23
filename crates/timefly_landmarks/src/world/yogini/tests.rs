use super::figure::{Carved, Head, Hurt, Mount, Pose};
use super::hirapur::MAHAMAYA;
use super::laid::{Hole, spans};
use super::*;
use crate::interiors::probe::blocked;

const TEMPLES: [(&str, &[&str]); 3] = [
    (
        bhedaghat::ID,
        &["goddesses", "gallery", "broken", "renewed", "kept"],
    ),
    (hirapur::ID, &["goddesses", "forgotten", "restored"]),
    (ranipur::ID, &["goddesses", "weathered"]),
];

fn temple(id: &str, phase: &str, lod: Lod) -> Model {
    super::super::build(id, Some(phase), None, lod).expect("a temple")
}

/// The middle of the ring, the eye height of a fly before the niches, and its wall's inner face.
fn ring(id: &str) -> (Vec2, f32, f32) {
    match id {
        hirapur::ID => (Vec2::ZERO, 1.3, 3.55),
        ranipur::ID => (ranipur::RING, 1.7, ranipur::INNER),
        _ => (Vec2::ZERO, 2.1, bhedaghat::WALL),
    }
}

fn angles(id: &str) -> Vec<f32> {
    match id {
        hirapur::ID => hirapur::niches().iter().map(|n| n.0).collect(),
        ranipur::ID => ranipur::niches().iter().map(|n| n.0).collect(),
        _ => (0..bhedaghat::BAYS)
            .filter(|&i| !bhedaghat::open(i))
            .map(bhedaghat::middle)
            .collect(),
    }
}

/// The ways in, as angles.
fn doors(id: &str) -> Vec<f32> {
    if id == bhedaghat::ID {
        [bhedaghat::SOUTH_EAST, bhedaghat::WEST[1]]
            .map(bhedaghat::middle)
            .into()
    } else {
        vec![0.]
    }
}

#[test]
fn the_fly_goes_in_by_the_doors_and_round_before_every_goddess() {
    for (id, phases) in TEMPLES {
        for phase in phases {
            let m = temple(id, phase, Lod::Full);
            let (c, y, inner) = ring(id);
            let r = inner - 0.75;
            // The wind and rain left stones on the floor of the forgotten one.
            for a in doors(id).into_iter().filter(|_| *phase != "forgotten") {
                let door = Vec2::from_angle(a);
                assert_eq!(
                    blocked(
                        &m,
                        point(c + door * (inner + 5.), y),
                        point(c + door * r, y)
                    ),
                    None,
                    "{id} {phase} {a}"
                );
            }
            let clear = *phase != "forgotten";
            let turn = |i: usize| point(c + radial(i, 180) * r, y);
            for i in (0..180).filter(|_| clear) {
                assert_eq!(blocked(&m, turn(i), turn(i + 1)), None, "{id} {phase} {i}");
            }
            for a in angles(id) {
                let out = Vec2::from_angle(a);
                let near = point(c + out * (inner - 0.3), y);
                let hit = blocked(&m, near, point(c + out * (inner + 1.), y));
                assert!(hit.is_some(), "{id} {phase}: a hole at {a}");
            }
        }
    }
}

#[test]
fn the_rings_have_their_sixty_four_and_their_eighty_one() {
    assert_eq!(hirapur::niches().len(), 60);
    assert_eq!(ranipur::niches().len(), 64);
    // The shrine's goddess faces the door, and the bays run on without a gap or an overlap.
    let (west, _) = hirapur::niches()[MAHAMAYA];
    assert!((west - PI).abs() < 0.12, "{west}");
    for id in [hirapur::ID, ranipur::ID] {
        let all = angles(id);
        assert!(all.windows(2).all(|p| p[1] - p[0] > 0.08));
        assert!(all[0] > 0.1 && all[all.len() - 1] < TAU - 0.1);
    }
    assert_eq!(angles(bhedaghat::ID).len(), 81);
    // Bhedaghat's ways in lie on the south-east and the west, as compass bearings.
    let bearing = |i: usize| (bhedaghat::middle(i).to_degrees() + 90.) % 360.;
    assert!((135. ..155.).contains(&bearing(bhedaghat::SOUTH_EAST)));
    for i in bhedaghat::WEST {
        assert!((290. ..305.).contains(&bearing(i)), "{}", bearing(i));
    }
}

#[test]
fn the_rings_keep_their_measured_widths_and_heights() {
    // Each temple's outer width, and the ground its wall stands on to the wall's top.
    for (id, wide, tall) in [
        (hirapur::ID, 10.5, 2.1),
        (ranipur::ID, 16.6, 2.45),
        (bhedaghat::ID, 39.85, 1.75),
    ] {
        let m = temple(id, "goddesses", Lod::Full);
        let (c, _, inner) = ring(id);
        let mut span = [f32::MAX, f32::MIN];
        let mut top = 0_f32;
        for p in m.triangles().flatten() {
            let from = p.xz() - c;
            if p.y > 1. && from.length() < wide * 0.6 {
                span = [span[0].min(from.x), span[1].max(from.x)];
                if from.length() > inner + 0.1 && from.x < 0. {
                    top = top.max(p.y);
                }
            }
        }
        assert!((span[1] - span[0] - wide).abs() < 0.35, "{id} {span:?}");
        let ground = crate::models::GROUND_TOP_M;
        assert!((top - ground - tall).abs() < 0.05, "{id} {top}");
    }
}

#[test]
fn ranipur_stands_wholly_on_its_rock() {
    let ground = crate::models::GROUND_TOP_M;
    // The ring's foot, and the outer corners of the three shrines' platforms.
    let ring = (0..72).map(|i| ranipur::RING + radial(i, 72) * (ranipur::OUTER + 0.3));
    let shrines = [
        [24.4, -1.],
        [24.4, -4.3],
        [10.3, -5.9],
        [8.5, 14.4],
        [5.5, 14.4],
    ];
    let feet: Vec<Vec2> = ring.chain(shrines.map(Vec2::from)).collect();
    for lod in [Lod::Full, Lod::Mid] {
        let m = temple(ranipur::ID, "goddesses", lod);
        let rock: Vec<_> = m
            .triangles()
            .filter(|t| t.iter().all(|p| (p.y - ground).abs() < 1e-3))
            .map(|t| t.map(|p| p.xz()))
            .collect();
        for p in &feet {
            let on = rock.iter().any(|t| {
                let turns = [0, 1, 2].map(|k| (t[(k + 1) % 3] - t[k]).perp_dot(*p - t[k]));
                turns.iter().all(|x| *x >= 0.) || turns.iter().all(|x| *x <= 0.)
            });
            assert!(on, "{lod:?}: nothing under {p}");
            let held = m.colliders.iter().any(|c| {
                let away = (*p - c.centre.xz()).abs();
                c.half.y <= ground && away.x <= c.half.x && away.y <= c.half.z
            });
            assert!(held, "{lod:?}: the fly falls through at {p}");
        }
    }
}

#[test]
fn the_goddesses_are_carved_close_up_and_change_with_the_years() {
    let count = |m: &Model| m.triangles().count();
    for (id, phases) in TEMPLES {
        let counts: Vec<_> = phases
            .iter()
            .map(|phase| {
                let full = count(&temple(id, phase, Lod::Full));
                let mid = count(&temple(id, phase, Lod::Mid));
                assert!(full > mid + 25_000, "{id} {phase}: {full} {mid}");
                full
            })
            .collect();
        assert!(counts.windows(2).all(|p| p[0] != p[1]), "{id} {counts:?}");
    }
}

#[test]
fn a_course_is_cut_only_by_the_holes_it_meets() {
    let holes = [
        Hole::about(2., 1., [0., 2.]),
        Hole::about(5., 1., [1., 2.]),
        Hole::about(20., 1., [0., 2.]),
    ];
    assert_eq!(spans([0., 10.], 0.5, &holes), [[0., 1.5], [2.5, 10.]]);
    assert_eq!(
        spans([0., 10.], 1.5, &holes),
        [[0., 1.5], [2.5, 4.5], [5.5, 10.]]
    );
    assert_eq!(spans([2.2, 2.4], 0.5, &holes), Vec::<[f32; 2]>::new());
    assert_eq!(spans([3., 4.], 3., &holes), [[3., 4.]]);
}

#[test]
fn a_broken_goddess_loses_what_was_struck_off_her() {
    let height = |hurt| {
        let carved = Carved {
            pose: Pose::Seat,
            head: Head::Woman,
            arms: 4,
            mount: Mount::Lotus,
            luck: 1,
            hurt,
            lean: true,
        };
        let b = figure::carve(&carved);
        b.positions().iter().fold(0_f32, |y, p| y.max(p.y))
    };
    let heights = [Hurt::Whole, Hurt::Head, Hurt::Waist].map(height);
    assert!(heights.windows(2).all(|h| h[0] > h[1] + 0.1), "{heights:?}");
}

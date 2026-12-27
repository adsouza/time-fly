use super::*;

use timefly_core::landmarks::params::Params;

fn abbey(state: MonasteryState, seed: u32, apse: bool, cloister_north: bool) -> Params {
    Params::Monastery(Monastery {
        state,
        masonry: Masonry::Grey,
        apse,
        cloister_north,
        seed,
    })
}

fn blocked(m: &Model, p: Vec3) -> bool {
    m.colliders.iter().any(|c| {
        let d = p - c.centre;
        let flat = Vec2::from_angle(c.yaw).rotate(d.xz());
        flat.x.abs() <= c.half.x && d.y.abs() <= c.half.y && flat.y.abs() <= c.half.z
    })
}

/// Every plan, in every state and at every distance.
fn all() -> impl Iterator<Item = (MonasteryState, u32, bool, Model)> {
    let states = [MonasteryState::Standing, MonasteryState::Ruined];
    let seeds = [0, 0x3FFF, 0x1234_5678, u32::MAX];
    let lods = [Lod::Full, Lod::Mid, Lod::Far];
    states.into_iter().flat_map(move |state| {
        seeds.into_iter().flat_map(move |seed| {
            [false, true].into_iter().flat_map(move |flip| {
                lods.into_iter().map(move |lod| {
                    let p = abbey(state, seed, flip, flip);
                    (
                        state,
                        seed,
                        flip,
                        crate::world::abbey(
                            match &p {
                                Params::Monastery(m) => m,
                                _ => unreachable!(),
                            },
                            lod,
                        )
                        .unwrap(),
                    )
                })
            })
        })
    })
}

#[test]
fn every_plan_stays_in_its_precinct() {
    for (state, seed, _, m) in all() {
        let mut high = 0.0_f32;
        for p in m.triangles().flatten() {
            assert!(p.is_finite());
            assert!(p.x.abs() <= 75. && p.z.abs() <= 65., "{state:?} {seed} {p}");
            assert!(p.y >= -0.01, "{state:?} {seed} {p}");
            high = high.max(p.y);
        }
        let want = if state == MonasteryState::Standing {
            20.0..=34.
        } else {
            12.0..=20.
        };
        assert!(want.contains(&high), "{state:?} {seed}: {high}");
    }
}

#[test]
fn the_garth_and_the_gate_are_open_and_the_church_is_not() {
    for (state, _, north, m) in all() {
        let side = if north { -1. } else { 1. };
        let garth = Vec3::new(0., 3., side * 3.5);
        assert!(!blocked(&m, garth), "{state:?}");
        assert!(!blocked(&m, Vec3::new(-PRECINCT.x, 2., 0.)), "{state:?}");
        let nave = Vec3::new(-5., 8., side * AXIS);
        assert_eq!(blocked(&m, nave), state == MonasteryState::Standing);
    }
}

#[test]
fn far_plans_are_light_and_a_vanished_abbey_draws_nothing() {
    for lod in [Lod::Full, Lod::Mid, Lod::Far] {
        let count = |p: &Params| {
            crate::world::abbey(
                match p {
                    Params::Monastery(m) => m,
                    _ => unreachable!(),
                },
                lod,
            )
            .map(|m| m.triangles().count())
        };
        let most = match lod {
            Lod::Full => 9_000,
            Lod::Mid => 5_000,
            Lod::Far => 1_600,
        };
        for state in [MonasteryState::Standing, MonasteryState::Ruined] {
            let n = count(&abbey(state, 0, true, false)).unwrap();
            assert!((100..=most).contains(&n), "{state:?} {lod:?}: {n}");
        }
        assert_eq!(count(&abbey(MonasteryState::Gone, 0, true, false)), None);
    }
}

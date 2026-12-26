//! The approach: the region under a descending globe fly generates in the background before the
//! dive commits, and the dive adopts it (owner's ask, 2026-12-13).

use super::*;

use timefly_core::flight::altitudes::{
    APPROACH_ALTITUDE_KM, APPROACH_LEAD_S, APPROACH_MAX_ALTITUDE_KM,
};
use timefly_flow::navigate::{APPROACH_RETARGET_KM, APPROACH_RETARGET_S};

const AGE: YearsBp = YearsBp(21_000.0);

fn alps() -> RenderDir {
    RenderDir(geo_to_render(latlon_to_geo(46.5, 10.0)).0.normalize())
}

/// `dir` moved `east_km` east along the ground.
fn east_of(dir: RenderDir, east_km: f64) -> RenderDir {
    RegionFrame { center: dir }.local_to_dir(east_km * 1000.0, 0.0)
}

/// A fly on the globe at `altitude_km`, descending, whose descent reaches the dive at `dive`
/// in `t_s` seconds.
fn descending(altitude_km: f64, dive: RenderDir, t_s: f64) -> NavInputs {
    NavInputs {
        time: AGE,
        globe_altitude_km: altitude_km,
        globe_dir: alps(),
        globe_dive: Some((dive, t_s)),
        vertical_held: true,
        descending: true,
        ..inputs()
    }
}

fn approach_at(centre: RenderDir, since_s: f64) -> Option<Approach> {
    Some(Approach {
        centre,
        snapshot: AGE,
        since_s,
    })
}

fn approach_request(dir: RenderDir) -> NavAction {
    NavAction::Request(RegionRequest {
        era_dir: dir,
        snapshot: AGE,
        purpose: RequestPurpose::Approach,
    })
}

#[test]
fn a_descent_below_the_approach_altitude_starts_its_region_where_it_will_dive() {
    let dive = east_of(alps(), 40.0);
    let i = descending(APPROACH_ALTITUDE_KM - 1.0, dive, 5.0);
    let (next, actions) = step_nav(NavPhase::Globe, &i);
    assert_eq!(next, NavPhase::Globe, "the fly flies on");
    assert_eq!(actions, vec![approach_request(dive)]);
    // Without a descent there is nothing to aim at.
    let level = NavInputs {
        globe_dive: None,
        descending: false,
        vertical_held: false,
        ..i
    };
    assert_eq!(step_nav(NavPhase::Globe, &level).1, vec![]);
    // Nor with a region already on the way (a dive, a launch).
    let busy = NavInputs {
        region_state: RegionStage::Generating,
        ..i
    };
    assert_eq!(step_nav(NavPhase::Globe, &busy).1, vec![]);
}

#[test]
fn a_fast_descent_starts_its_approach_higher_up() {
    let dive = alps();
    let high = APPROACH_ALTITUDE_KM + 700.0;
    // Fast: the dive is within the lead.
    let fast = descending(high, dive, APPROACH_LEAD_S - 0.1);
    assert_eq!(
        step_nav(NavPhase::Globe, &fast).1,
        vec![approach_request(dive)]
    );
    // Slow: not yet.
    let slow = descending(high, dive, APPROACH_LEAD_S + 0.1);
    assert_eq!(step_nav(NavPhase::Globe, &slow).1, vec![]);
    // Never above the ceiling, however fast.
    let too_high = descending(APPROACH_MAX_ALTITUDE_KM + 1.0, dive, 0.5);
    assert_eq!(step_nav(NavPhase::Globe, &too_high).1, vec![]);
}

#[test]
fn the_approach_follows_the_predicted_dive_point_at_a_bounded_rate() {
    let centre = alps();
    let at = |east_km: f64, since_s: f64| {
        let i = NavInputs {
            approach: approach_at(centre, since_s),
            ..descending(700.0, east_of(centre, east_km), 1.0)
        };
        step_nav(NavPhase::Globe, &i).1
    };
    let now = inputs().load_s;
    // Near enough: kept.
    assert_eq!(at(APPROACH_RETARGET_KM - 1.0, now - 10.0), vec![]);
    // Moved off, and the last move was long enough ago: moved.
    let off = APPROACH_RETARGET_KM + 5.0;
    assert_eq!(
        at(off, now - APPROACH_RETARGET_S),
        vec![approach_request(east_of(centre, off))]
    );
    // Moved off just now: wait.
    assert_eq!(at(off, now - APPROACH_RETARGET_S / 2.0), vec![]);
}

#[test]
fn a_climb_a_new_snapshot_or_the_ceiling_drops_the_approach() {
    let centre = alps();
    let base = NavInputs {
        approach: approach_at(centre, 0.0),
        ..descending(700.0, centre, 1.0)
    };
    let climbing = NavInputs {
        globe_dive: None,
        descending: false,
        ..base
    };
    let other_time = NavInputs {
        time: YearsBp(0.0),
        ..base
    };
    let too_high = NavInputs {
        globe_altitude_km: APPROACH_MAX_ALTITUDE_KM + 1.0,
        ..base
    };
    for i in [climbing, other_time, too_high] {
        assert_eq!(
            step_nav(NavPhase::Globe, &i).1,
            vec![NavAction::CancelApproach],
            "{i:?}"
        );
    }
    // Levelling off keeps it: the dive may still come.
    let level = NavInputs {
        globe_dive: None,
        descending: false,
        vertical_held: false,
        ..base
    };
    assert_eq!(step_nav(NavPhase::Globe, &level).1, vec![]);
}

#[test]
fn the_dive_adopts_a_near_approach_and_lands_at_its_own_place_in_it() {
    let fly = alps();
    let near = east_of(fly, APPROACH_KEEP_KM - 5.0);
    let commit = |approach_centre: RenderDir| {
        let i = NavInputs {
            time: AGE,
            globe_altitude_km: DIVE_ALTITUDE_KM,
            globe_dir: fly,
            approach: approach_at(approach_centre, 0.0),
            ..inputs()
        };
        step_nav(NavPhase::Globe, &i)
    };
    let enter = |dir| {
        NavAction::Request(RegionRequest {
            era_dir: dir,
            snapshot: AGE,
            purpose: RequestPurpose::Enter,
        })
    };
    let (phase, actions) = commit(near);
    assert_eq!(actions, vec![enter(near)], "the approach's own centre");
    let NavPhase::Diving { target, .. } = phase else {
        panic!("{phase:?}");
    };
    assert!(
        same_region(target, AGE, fly, AGE),
        "the dive is still where the fly is"
    );
    // Too far: a region of its own, as before.
    let far = east_of(fly, APPROACH_KEEP_KM + 5.0);
    assert_eq!(commit(far).1, vec![enter(fly)]);

    // The approach's region, ready: the fly goes in over the dive point, not the centre.
    let i = ready(
        near,
        NavInputs {
            entered: true,
            globe_dir: fly,
            globe_altitude_km: DIVE_ALTITUDE_KM,
            time: AGE,
            shown_density: 1.0,
            ..inputs()
        },
    );
    let (next, actions) = step_nav(phase, &i);
    assert!(matches!(next, NavPhase::Emerging { .. }), "{next:?}");
    let [NavAction::PlaceInRegion { pos_m, .. }] = actions[..] else {
        panic!("{actions:?}");
    };
    let want = (APPROACH_KEEP_KM - 5.0) * 1000.0;
    assert!(
        (pos_m.x as f64 + want).abs() < 50.0,
        "west of the centre: {pos_m}"
    );
    // The bearing back is west within the meridians' convergence over 20 km.
    assert!(pos_m.y.abs() < 200.0, "{pos_m}");
}

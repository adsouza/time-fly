//! Boats on a park's lake: no lanes, but loops of all sizes about the open water, as people row who
//! have a boat for the hour and nowhere to go. As in the canals ([`super`]), a boat's place is a
//! function of the clock and no two ever meet.

use bevy_math::DVec2;

use super::{Fleet, HEADWAY_S, Pose, Round, STEP_M, Service, Timetable, Traffic, smoothed};
use crate::maritime::motion::slot_seed;
use crate::work::Checkpoint;

/// A lake as its boats need it.
#[derive(Clone, Copy)]
pub struct Lake<'a> {
    /// The corners of the box round it.
    pub bounds: [DVec2; 2],
    /// The length (m) of its shore.
    pub shore_m: f64,
    /// How far (m) a place is inside the water; less than 0 on land.
    pub inside_m: &'a (dyn Fn(DVec2) -> f64 + Sync),
}

/// How far (m) a hull keeps off the shore: its oars, and the rocks along the water's edge.
const OFF_SHORE_M: f64 = 2.6;
/// How far (m) from its middle a loop goes, when there is room.
const REACH_M: [f64; 2] = [16.0, 95.0];
/// The shortest and the longest loop (m).
const LOOP_M: [f64; 2] = [90.0, 700.0];
/// The slowest and the fastest that a boat is rowed, as shares of its type's speed: a loop is gone
/// round in a whole number of headways.
const PACE: [f64; 2] = [0.6, 1.25];
/// How many ways out from its middle a loop is drawn by.
const CORNERS: u32 = 9;
/// How far (m) on either side its corners are rounded off.
const ROUNDING_M: f64 = 7.0;
/// Loops tried for each boat that is wanted.
const TRIES: u32 = 24;

/// A fraction in `[0, 1)` from `seed`, another for each `k`.
fn share(seed: u64, k: u32) -> f64 {
    slot_seed("pond", k ^ (seed as u32) ^ ((seed >> 32) as u32)) as f64 / 2f64.powi(64)
}

/// A loop somewhere on `lake` that `hull` keeps clear of the shore all along; `None` where this
/// `seed`'s doesn't fit.
fn a_loop(lake: &Lake, seed: u64, clear_m: f64) -> Option<Round> {
    let [lo, hi] = lake.bounds;
    let middle = lo + (hi - lo) * DVec2::new(share(seed, 0), share(seed, 1));
    let wet = |p: DVec2| (lake.inside_m)(p) >= clear_m;
    if !wet(middle) {
        return None;
    }
    let wide = REACH_M[0] + (REACH_M[1] - REACH_M[0]) * share(seed, 2).powi(2);
    let turn = std::f64::consts::TAU / f64::from(CORNERS);
    let way = if share(seed, 3) < 0.5 { 1.0 } else { -1.0 };
    let corners: Vec<DVec2> = (0..CORNERS)
        .map(|k| {
            let bearing = way * turn * (f64::from(k) + 0.5 * share(seed, 10 + k));
            let out = DVec2::from_angle(bearing);
            let want = wide * (0.55 + 0.45 * share(seed, 30 + k));
            // As far as the water goes that way.
            let steps = (want / 2.0) as u32;
            let free = (1..=steps).take_while(|s| wet(middle + out * (2.0 * f64::from(*s))));
            middle + out * (2.0 * free.count() as f64)
        })
        .collect();
    let line = Round::new(corners);
    if line.length_m < LOOP_M[0] {
        return None;
    }
    let count = (line.length_m / STEP_M).round() as usize;
    let even = (0..count).map(|k| line.at(k as f64 * line.length_m / count as f64));
    let round = Round::new(smoothed(even.collect(), ROUNDING_M));
    let fits =
        (LOOP_M[0]..=LOOP_M[1]).contains(&round.length_m) && round.points.iter().all(|p| wet(*p));
    fits.then_some(round)
}

/// The traffic of every one of `services` on `lake`, none in another's way, nor in that of the
/// boats drawn up at `moored`, which are the first service's.
pub async fn on_pond(
    lake: Lake<'_>,
    services: &[Service<'_>],
    moored: &[Pose],
    checkpoint: &mut impl Checkpoint,
) -> Vec<Traffic> {
    let mut table = Timetable::new(HEADWAY_S);
    if let Some(first) = services.first() {
        table.lay(moored, &first.hull);
    }
    let mut out = Vec::new();
    for (k, s) in services.iter().enumerate() {
        let fleet = Fleet {
            hull: s.hull,
            speed_mps: s.speed_mps,
            headway_s: HEADWAY_S,
        };
        let clear_m = s.hull.beam_m / 2.0 + OFF_SHORE_M;
        let count = (s.traffic_per_100km * lake.shore_m / 100_000.0).ceil() as u32;
        let (mut rounds, mut boats) = (Vec::new(), 0);
        for slot in 0..count * TRIES {
            if boats >= count {
                break;
            }
            checkpoint.checkpoint().await;
            let seed = slot_seed(s.name, slot);
            let Some(mut round) = a_loop(&lake, seed, clear_m) else {
                continue;
            };
            let headways = (round.length_m / s.speed_mps / HEADWAY_S).round().max(1.0);
            round.lap_s = headways * HEADWAY_S;
            let pace = round.length_m / round.lap_s / s.speed_mps;
            if !(PACE[0]..=PACE[1]).contains(&pace) || boats + round.boats(HEADWAY_S) > count {
                continue;
            }
            if table.keeps_apart(&round, &fleet)
                && table
                    .admit(&mut round, &fleet, share(seed, 4), checkpoint)
                    .await
            {
                boats += round.boats(HEADWAY_S);
                rounds.push(round);
            }
        }
        out.push(Traffic {
            fleet,
            rounds,
            berths: if k == 0 { moored.to_vec() } else { Vec::new() },
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maritime::Hull;

    /// Two round waters 150 m and 90 m across joined by a neck 24 m wide.
    fn inside(p: DVec2) -> f64 {
        let round = |at: DVec2, m: f64| m - p.distance(at);
        let neck = if (0.0..140.0).contains(&p.x) {
            12.0 - p.y.abs()
        } else {
            -9.0
        };
        round(DVec2::ZERO, 75.0)
            .max(round(DVec2::new(140.0, 0.0), 45.0))
            .max(neck)
    }

    /// Boats keep off the shore, out of each other's way and out of the row's through a whole headway,
    /// after which the pattern comes again.
    #[test]
    fn boats_on_a_lake_keep_off_its_shore_and_each_other() {
        let lake = Lake {
            bounds: [DVec2::new(-75.0, -75.0), DVec2::new(185.0, 75.0)],
            shore_m: 750.0,
            inside_m: &inside,
        };
        let hull = Hull {
            length_m: 4.3,
            beam_m: 1.45,
            draft_m: 0.2,
        };
        let service = |name, traffic_per_100km| Service {
            name,
            hull,
            speed_mps: 0.8,
            traffic_per_100km,
            line: None,
        };
        let row: Vec<Pose> = (0..8)
            .map(|k| Pose {
                at_m: DVec2::new(-8.0 + 2.1 * f64::from(k), 68.0),
                heading: DVec2::Y,
            })
            .collect();
        let services = [service("skiffs", 2_000.0), service("one", 60.0)];
        let all = futures_lite::future::block_on(on_pond(lake, &services, &row, &mut ()));
        let count = |t: &Traffic| t.rounds.iter().map(|r| r.boats(HEADWAY_S)).sum::<u32>();
        assert!((11..=15).contains(&count(&all[0])), "{}", count(&all[0]));
        assert_eq!(count(&all[1]), 1);
        assert_eq!((all[0].berths.len(), all[1].berths.len()), (8, 0));
        for second in 0..HEADWAY_S as u32 {
            let out = all.iter().flat_map(|t| &t.rounds).flat_map(|r| {
                (0..r.boats(HEADWAY_S)).map(move |k| {
                    let (s, speed) = r.travel(k, HEADWAY_S, f64::from(second));
                    assert!((0.4..1.1).contains(&speed), "{speed} m/s");
                    r.pose(s, hull.length_m)
                })
            });
            let at: Vec<Pose> = out.chain(row.iter().copied()).collect();
            for (k, a) in at.iter().enumerate() {
                for p in a.outline(&hull) {
                    assert!(inside(p) > 0.8, "{} m from the shore", inside(p));
                }
                for b in &at[..k] {
                    assert!(!a.meets(&hull, b, &hull, 0.2), "at {second} s");
                }
            }
        }
    }
}

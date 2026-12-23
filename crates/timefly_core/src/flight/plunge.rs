//! Where the arrow stands that shows a flying fly the painted canals it can dive into (Tony,
//! 2026-12-23): most of a city's canals are only paint, and these look just like them from above.
//!
//! The arrow stands over the middle of the channel a little ahead of the fly ([`seek`]), keeps its
//! place until another is clearly better.

use bevy_math::DVec2;

/// The fly is shown a canal no farther off than this (m) over the ground...
pub const SEEK_M: f64 = 100.0;
/// ...and from no higher over the water than this (m).
pub const SEEK_HIGH_M: f64 = 100.0;
/// The best place for the arrow is this far (m) ahead of the fly, and farther by twice its height
/// over the water, but no farther than the second: in the fly's view, clear of what is written at
/// the foot of the screen.
const AHEAD_M: [f64; 2] = [12.0, 65.0];
/// The places looked at lie this far (m) apart, on a lattice fixed to the ground.
const STEP_M: f64 = 4.0;
/// A place has at least this much (m) water round it, and is no better for more than the second.
const INSIDE_M: [f64; 2] = [0.8, 3.0];
/// What a metre farther inside the water is worth in metres nearer to the best place.
const INSIDE_WORTH: f64 = 2.0;
/// Another place is taken when it is this much (m) better than the one held.
const HOLD_M: f64 = 12.0;

/// Where the arrow stands for a fly at `fly`, `high_m` over it, that looks along `forward` (a unit
/// vector), if there
/// is water to dive into near it. `inside` tells how far (m) a place is inside such water. `held`
/// is where the arrow stands already.
pub fn seek(
    fly: DVec2,
    forward: DVec2,
    high_m: f64,
    held: Option<DVec2>,
    inside: impl Fn(DVec2) -> Option<f64>,
) -> Option<DVec2> {
    let ahead_m = (AHEAD_M[0] + 2.0 * high_m.max(0.0)).min(AHEAD_M[1]);
    let best = fly + forward * ahead_m;
    let cost = |at: DVec2| {
        let [least, most] = INSIDE_M;
        let inside_m = inside(at).filter(|m| *m >= least)?;
        (at.distance(fly) <= SEEK_M).then(|| at.distance(best) - INSIDE_WORTH * inside_m.min(most))
    };
    let near = (fly / STEP_M).round();
    let reach = (SEEK_M / STEP_M) as i32;
    let found = (-reach..=reach)
        .flat_map(|x| (-reach..=reach).map(move |y| DVec2::new(f64::from(x), f64::from(y))))
        .map(|step| (near + step) * STEP_M)
        // The dearest test last.
        .filter(|at| at.distance_squared(fly) <= SEEK_M * SEEK_M)
        .filter_map(|at| Some((at, cost(at)?)))
        .min_by(|a, b| a.1.total_cmp(&b.1));
    let kept = held.and_then(|at| Some((at, cost(at)?)));
    match (kept, found) {
        (Some((at, now)), Some((_, best))) if now <= best + HOLD_M => Some(at),
        (_, found) => found.map(|(at, _)| at),
    }
}

/// How strongly (0 to 1) the arrow shows for a fly `away_m` from it over the ground and `high_m`
/// over the water: it grows in as the fly comes near.
pub fn strength(away_m: f64, high_m: f64) -> f64 {
    let fade = |at: f64, end: f64| ((end - at) / (0.25 * end)).clamp(0.0, 1.0);
    let t = fade(away_m, SEEK_M).min(fade(high_m, SEEK_HIGH_M));
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A canal 6 m wide along x, its middle at y = 20.
    fn canal(p: DVec2) -> Option<f64> {
        Some(3.0 - (p.y - 20.0).abs())
    }

    #[test]
    fn it_stands_in_the_middle_of_the_canal_ahead_of_the_fly() {
        let at = seek(DVec2::ZERO, DVec2::Y, 0.0, None, canal).unwrap();
        assert!(
            (at.y - 20.0).abs() <= STEP_M / 2.0 && at.x.abs() <= STEP_M,
            "{at}"
        );
        // Flying along it, a few metres ahead.
        let at = seek(DVec2::new(0.0, 20.0), DVec2::X, 0.0, None, canal).unwrap();
        assert!((8.0..16.0).contains(&at.x), "{at}");
        // Farther ahead from higher up.
        let at = seek(DVec2::new(0.0, 20.0), DVec2::X, 14.0, None, canal).unwrap();
        assert!((36.0..44.0).contains(&at.x), "{at}");
        let at = seek(DVec2::new(0.0, 20.0), DVec2::X, 90.0, None, canal).unwrap();
        assert!((61.0..69.0).contains(&at.x), "{at}");
    }

    #[test]
    fn it_shows_no_canal_far_off_or_only_painted() {
        assert_eq!(
            seek(DVec2::new(0.0, -90.0), DVec2::Y, 0.0, None, canal),
            None
        );
        assert_eq!(seek(DVec2::ZERO, DVec2::Y, 0.0, None, |_| None), None);
        // A gutter is too narrow.
        assert_eq!(seek(DVec2::ZERO, DVec2::Y, 0.0, None, |_| Some(0.5)), None);
    }

    #[test]
    fn it_keeps_its_place_while_the_fly_comes_nearer_and_moves_on_once_it_has_passed() {
        let mut held = None;
        let mut places = Vec::new();
        for step in 0..160 {
            let fly = DVec2::new(0.25 * f64::from(step), 20.0);
            held = seek(fly, DVec2::X, 0.0, held, canal);
            if places.last() != held.as_ref() {
                places.push(held.unwrap());
            }
        }
        assert!((2..=6).contains(&places.len()), "{places:?}");
    }

    #[test]
    fn it_grows_in() {
        assert_eq!(strength(SEEK_M, 5.0), 0.0);
        assert_eq!(strength(5.0, SEEK_HIGH_M), 0.0);
        assert_eq!(strength(10.0, 10.0), 1.0);
        assert!((0.1..0.9).contains(&strength(0.88 * SEEK_M, 5.0)));
    }
}

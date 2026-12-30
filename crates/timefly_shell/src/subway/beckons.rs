//! The signs that show the fly the ways in: a train on a plate over each stair near by, where
//! [`timefly_railways::subway::Entrance`] puts it, and an arrow in each open door of a train.
//! `landmarks::eyes` draws them.

use bevy::math::DVec3;
use timefly_landmarks::beckon::Sign;

use super::Network;
use super::ride::Lines;
use crate::application::view::Underground;
use crate::landmarks::eyes::{Beckon, BeckoningEye};

/// How long (s) the stairs' signs take to go once the fly is in a station, and to come back.
const FADE_S: f32 = 0.3;

/// The signs for a fly at `fly`, `passed_s` after the last ones.
pub(super) fn around(
    net: &mut Network,
    underground: &Underground,
    fly: Option<DVec3>,
    passed_s: f32,
) -> Vec<(BeckoningEye, Beckon)> {
    let Some(fly) = fly else {
        return Vec::new();
    };
    let inside = Underground::holds(Some(underground), fly);
    let way = if inside { -1.0 } else { 1.0 };
    net.outside = (net.outside + way * passed_s / FADE_S).clamp(0.0, 1.0);
    let mut found = Vec::new();
    for (&stop, near) in &net.near {
        let entrances = near.laid.iter().flat_map(|laid| laid.plan.entrances());
        for (i, entrance) in entrances.enumerate() {
            let shows = entrance.beckons(fly) * net.outside;
            if shows > 0.0 {
                let sign = Beckon {
                    at: entrance.over,
                    shows,
                    arrow: 1.0,
                    sign: Sign::Train,
                };
                found.push((BeckoningEye::Stair(stop, i), sign));
            }
        }
    }
    if !net.ride.is_aboard() {
        let lines = Lines {
            near: &mut net.near,
            elevated: &mut net.elevated,
        };
        found.extend(lines.open().flat_map(|train| train.beckons(fly)));
    }
    found
}

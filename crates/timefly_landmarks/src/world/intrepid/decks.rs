//! Who stands where. Positions on the flight deck are the ship's own (from amidships, `+x` to the
//! bow, `+z` to starboard), and on the pier the landmark's. A nose at 0° points to the bow and at
//! 90° to starboard.
use super::aeroplanes as jets;
use super::airframes::{Airframe, Paint, Parked};
use super::helicopters as helis;
use crate::world::Colour;

const WHITE: Colour = [232, 233, 230];
const GULL: Colour = [186, 190, 190];
const SILVER: Colour = [168, 174, 180];
const NAVY_BLUE: Colour = [36, 48, 78];
const ROYAL: Colour = [40, 78, 150];
const YELLOW: Colour = [226, 184, 52];
const RED: Colour = [186, 48, 40];
const ORANGE: Colour = [214, 84, 40];
const BLACK: Colour = [34, 36, 38];
const OLIVE: Colour = [84, 84, 56];
const FIELD_GREEN: Colour = [70, 82, 58];
const SEA_GREY: Colour = [78, 88, 90];
const CAMOUFLAGE: Colour = [116, 116, 86];
const SAND: Colour = [188, 160, 118];
const PRIMER: Colour = [172, 174, 88];

const fn stand(craft: &'static Airframe, at: [f32; 2], yaw: f32, paint: Paint) -> Parked {
    Parked {
        craft,
        at,
        yaw,
        paint,
        folded: false,
    }
}
const fn fold(craft: &'static Airframe, at: [f32; 2], yaw: f32, paint: Paint) -> Parked {
    Parked {
        craft,
        at,
        yaw,
        paint,
        folded: true,
    }
}

/// The deck in the 2020s: from the 2023 orthophoto, checked against photographs of June 2026.
pub(super) const TODAY: &[Parked] = &[
    // Down the port side from the shuttle's tent to the bow.
    stand(&jets::TALON, [-40., -18.4], 124., [WHITE, ROYAL, WHITE]),
    stand(
        &jets::MIG_21,
        [-30.4, -20.8],
        124.,
        [CAMOUFLAGE, CAMOUFLAGE, FIELD_GREEN],
    ),
    stand(
        &jets::MIG_17,
        [-20.6, -21.6],
        124.,
        [SILVER, SILVER, SILVER],
    ),
    stand(&jets::CRUSADER, [-9.6, -21.6], 124., [GULL, GULL, GULL]),
    stand(&jets::PHANTOM, [1.6, -19.8], 124., [WHITE, ROYAL, BLACK]),
    fold(&jets::SKYRAY, [28.6, -11.6], 112., [WHITE, WHITE, BLACK]),
    stand(&helis::HUEY, [35.6, -12.6], 104., [OLIVE, ORANGE, BLACK]),
    stand(
        &helis::COBRA,
        [40.8, -12.4],
        104.,
        [FIELD_GREEN, RED, FIELD_GREEN],
    ),
    stand(&helis::CHICKASAW, [46., -12.8], 104., [SEA_GREY, RED, RED]),
    stand(
        &helis::SEAGUARD,
        [52.2, -12.8],
        104.,
        [WHITE, ORANGE, WHITE],
    ),
    stand(&jets::FALCON, [81.5, -11.6], 150., [GULL, GULL, GULL]),
    stand(&jets::KFIR, [96.5, -10.4], 150., [SAND, SAND, SAND]),
    stand(&jets::A_12, [119.8, -8.6], 167., [BLACK, BLACK, BLACK]),
    // Down the starboard side from the island to the bow.
    stand(&jets::MENTOR, [39.6, 9.2], 215., [WHITE, RED, RED]),
    fold(&jets::SKYRAIDER, [47.8, 9.4], 225., [GULL, GULL, RED]),
    stand(
        &jets::MB_339,
        [56.4, 8.8],
        225.,
        [NAVY_BLUE, WHITE, NAVY_BLUE],
    ),
    fold(&jets::DEMON, [66.6, 7.6], 225., [WHITE, WHITE, BLACK]),
    stand(&jets::TRACER, [77.8, 7.8], 225., [GULL, WHITE, GULL]),
    fold(
        &jets::COUGAR,
        [89., 9.2],
        225.,
        [NAVY_BLUE, NAVY_BLUE, NAVY_BLUE],
    ),
    stand(&jets::TIGER, [98.6, 7.8], 225., [ROYAL, YELLOW, ROYAL]),
    fold(&jets::INTRUDER, [109.6, 7.4], 225., [WHITE, RED, WHITE]),
    stand(&jets::TOMCAT, [124.6, 9.2], 190., [WHITE, NAVY_BLUE, WHITE]),
];

/// The deck in May 1989, from the Navy's photographs from upriver and off the bow. The photographs
/// don't show all of it: where each machine stood is read by eye.
pub(super) const FIRST_YEARS: &[Parked] = &[
    fold(&jets::SKYWARRIOR, [119., -6.6], 180., [WHITE, GULL, GULL]),
    fold(&jets::CRUSADER, [98., -9.4], 124., [GULL, ORANGE, GULL]),
    fold(&jets::PHANTOM, [86., -11.], 124., [GULL, YELLOW, BLACK]),
    fold(&jets::COUGAR, [75.4, -12.2], 124., [WHITE, RED, WHITE]),
    fold(
        &jets::SCIMITAR,
        [64.4, -11.6],
        124.,
        [[104, 118, 132], WHITE, WHITE],
    ),
    fold(&jets::FURY, [53.4, -12.6], 124., [WHITE, WHITE, WHITE]),
    stand(&jets::SKYHAWK, [42.8, -12.8], 124., [WHITE, GULL, GULL]),
    stand(&helis::SHAWNEE, [-2., -19.8], 124., [OLIVE, OLIVE, OLIVE]),
    stand(
        &helis::SEAHORSE,
        [27., -6.2],
        0.,
        [FIELD_GREEN, FIELD_GREEN, FIELD_GREEN],
    ),
    stand(&jets::TIGER, [-18., -20.6], 124., [WHITE, YELLOW, YELLOW]),
    stand(
        &helis::SEAGUARD,
        [-31., -18.6],
        124.,
        [WHITE, ORANGE, WHITE],
    ),
    fold(&jets::COUGAR, [-43.4, -17.], 124., [PRIMER, PRIMER, PRIMER]),
    stand(
        &jets::THUNDERSTREAK,
        [-56.4, -14.6],
        124.,
        [CAMOUFLAGE, FIELD_GREEN, FIELD_GREEN],
    ),
    stand(&jets::TRACKER, [-71., -11.], 124., [WHITE, GULL, GULL]),
    stand(&jets::FURY, [-86., -8.4], 124., [SILVER, SILVER, SILVER]),
    stand(&helis::HUEY, [47., 8.2], 200., [OLIVE, OLIVE, OLIVE]),
    fold(&jets::DEMON, [66., 6.4], 20., [WHITE, RED, BLACK]),
];

/// On the pier, her tail to the river.
pub(super) const PIER: &[Parked] = &[stand(
    &jets::CONCORDE,
    [-120.4, -25.4],
    -8.5,
    [WHITE, ROYAL, WHITE],
)];

/// In the tent on the flight deck.
pub(super) const ENTERPRISE_AT: [Parked; 1] = [stand(
    &jets::ENTERPRISE,
    [-94., -1.6],
    0.,
    [WHITE, WHITE, BLACK],
)];

#[cfg(test)]
pub(super) const HELICOPTERS: [&Airframe; 6] = [
    &helis::HUEY,
    &helis::COBRA,
    &helis::CHICKASAW,
    &helis::SEAGUARD,
    &helis::SHAWNEE,
    &helis::SEAHORSE,
];

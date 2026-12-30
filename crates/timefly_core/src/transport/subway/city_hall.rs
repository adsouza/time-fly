//! The first subway's southern end of 1904, under the park before City Hall: one short platform on
//! the outside of a loop, under twelve tiled vaults, with a domed ticket hall beside it.
//!
//! Its trains outgrew it, and it closed on the last day of 1945. The local trains still turn on
//! its track, and the Transit Museum takes visitors down one of its two stairs.
//!
//! Where it lies is from the loop's track in OpenStreetMap, whose curve is a circle to within
//! half a metre. The shape is from the "Plan of Brooklyn Bridge Station and City Hall Loop" of
//! 1904 (the radius, the platform's ends, the ticket hall and the stairs to either side of the
//! drive) and from the Historic American Engineering Record's photographs of 1978. The depths
//! are Claude's estimates from the number of steps in those.

use bevy_math::DVec2;

use super::{Chamber, Design, Division, Flight, Hall, SLOPE, Stair, Station};

/// The middle of the loop, latitude and longitude (degrees).
const CENTRE: [f64; 2] = [40.712_217, -74.006_511];
/// The track's radius (m): 147.25 feet.
const RADIUS_M: f64 = 44.88;
/// The bearings (degrees) of the station's western end and between its vaults.
const FROM_DEG: f64 = 300.5;
const VAULT_DEG: f64 = 7.0;
const VAULTS: usize = 12;
/// The vault the ticket hall opens into.
const DOOR: usize = 6;

/// The platforms' depth and the ticket hall's under the park (m).
const PLATFORM_M: f64 = 6.65;
const TICKETS_M: f64 = 4.65;
/// The offsets (m) out from the track of the wall behind it, of the platform's edge and of the
/// wall behind the platform. A car's ends swing out by 0.3 m on so tight a curve.
const INNER_M: f64 = -1.9;
const EDGE_M: f64 = 1.72;
const OUTER_M: f64 = 5.75;
/// Half the ticket hall's side, and of the stair's width up to it (m).
const TICKETS_HALF_M: f64 = 4.2;
const STAIR_HALF_M: f64 = 2.0;
/// The length (m) kept for each stair from the park, and on to the middle of its landing.
const RUN_M: f64 = 8.8;
const TO_LANDING_M: f64 = RUN_M + super::LANDING_M - super::PASSAGE_HALF_M;
/// How far a passage reaches into the ticket hall (m).
const INTO_M: f64 = 0.05;

fn bearing(degrees: f64) -> DVec2 {
    let (east, north) = degrees.to_radians().sin_cos();
    DVec2::new(east, north)
}

pub(super) fn station() -> Station {
    let vaults = (0..=VAULTS).map(|i| bearing(FROM_DEG + VAULT_DEG * i as f64) * RADIUS_M);
    // Out through the ticket hall, and to its left and right.
    let out = bearing(FROM_DEG + VAULT_DEG * (DOOR as f64 + 0.5));
    let (left, right) = (out.perp(), -out.perp());
    let half_vault = (VAULT_DEG / 2.0).to_radians().cos();
    let wall = (RADIUS_M + OUTER_M / half_vault) * half_vault;
    let drop = PLATFORM_M - TICKETS_M;
    let top = wall - 0.05 + drop / SLOPE;
    let tickets = out * (top + TICKETS_HALF_M);
    let landing = tickets + right * (TICKETS_HALF_M + 2.2);
    Station {
        name: "City Hall".to_owned(),
        stop: "city-hall-1904".to_owned(),
        zh: None,
        was: None,
        was_zh: None,
        listed: false,
        division: Division::Irt,
        routes: Vec::new(),
        opened: 1904,
        at: CENTRE,
        floor: TICKETS_M,
        direct: false,
        halls: vec![Hall {
            depth: PLATFORM_M,
            axis: vaults.map(|p| p.to_array()).collect(),
            walls: [INNER_M, OUTER_M],
            platforms: vec![[EDGE_M, OUTER_M]],
            tracks: vec![0.0],
            height: Some(5.8),
            routes: Vec::new(),
        }],
        rooms: Vec::new(),
        stairs: vec![
            // Straight in from the west side of the drive; a slab covers it since the closing.
            Stair {
                at: (tickets + left * (TICKETS_HALF_M - INTO_M + RUN_M + super::LANDING_M))
                    .to_array(),
                dir: right.to_array(),
                run: RUN_M,
                exit: false,
                to: None,
                until: Some(1945),
            },
            // Down from the City Hall side, and round a corner.
            Stair {
                at: (landing + out * TO_LANDING_M).to_array(),
                dir: (-out).to_array(),
                run: RUN_M,
                exit: false,
                to: Some((tickets + right * (TICKETS_HALF_M - INTO_M + 1.2)).to_array()),
                until: None,
            },
        ],
        flights: vec![Flight {
            at: (out * top).to_array(),
            dir: (-out).to_array(),
            hall: 0,
            drop,
            half: Some(STAIR_HALF_M),
        }],
        chambers: vec![Chamber {
            centre: tickets.to_array(),
            dir: out.to_array(),
            half: [TICKETS_HALF_M; 2],
            height: 4.2,
        }],
        design: Design::CityHall,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_time::CalendarYear;

    #[test]
    fn the_platform_lies_outside_the_curve() {
        let s = station();
        let hall = &s.halls[0];
        for i in 0..=8 {
            let at = |t| DVec2::from(hall.point(hall.length_m() * f64::from(i) / 8.0, t)).length();
            assert!(at(EDGE_M) > at(0.0) + 1.4 && at(INNER_M) < at(0.0));
        }
        // Five cars of the first subway, 51 feet each, less the ends of the outer two.
        assert!((60.0..75.0).contains(&hall.length_m()));
    }

    #[test]
    fn one_stair_is_left_since_1945() {
        let open = |year| {
            let s = station();
            s.stairs
                .iter()
                .filter(|q| q.is_open(CalendarYear(year)))
                .count()
        };
        assert_eq!(
            (open(1929), open(1945), open(1950), open(2026)),
            (2, 2, 1, 1)
        );
    }
}

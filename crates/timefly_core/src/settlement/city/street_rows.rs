//! Rows of houses in the gaps of a partly surveyed block.
//!
//! A historical skyline plan ([`super::skyline`]) fills each street block with one to three lots,
//! up to 110 m long. Where a survey of the year's real houses covers the same streets
//! (OpenHistoricalMap's Manhattan), a single mapped house drops the whole lot it stands on, and
//! the rest of its block lay empty: the Midtown of 1900 stood half built (Tony's report,
//! 2026-12-23). So such a lot gives way to rows of houses along its streets, each where nothing
//! real stands, with the yards between them open as the surveyed blocks have theirs.
//!
//! The same goes for a lot a real street runs through. The plan's streets lie some metres off the
//! real ones uptown, and once today's streets were drawn at past stops, three lots in four fell
//! on one: Harlem lay bare in 1950 (Tony's report, 2026-12-28). A lot taller than its rows would
//! be first looks for room between the streets near by ([`moved_lots`]).

use super::super::layout::{Building, FORM_HOUSE, OrientedRect};
use crate::deep_time::CalendarYear;
use crate::region::noise::hash3;
use crate::settlement::model::seed_unit_at;

/// The first year a well surveyed block's gaps stay open: from here on the ground between its
/// mapped buildings is as often a housing estate's lawn (Stuyvesant Town, 1947) or a car park.
pub const GAPS_OPEN_FROM: CalendarYear = CalendarYear(1945);
/// The least share of the ground in and round a lot its mapped buildings cover for the survey to
/// know its gaps. A lone church among streets of houses nobody has mapped yet says nothing of them.
const SURVEYED_SHARE: f64 = 0.12;
/// The least part of what the plan has built there that they cover. Midtown's records of 1950 are
/// the few big blocks still standing today: a fifth of the ground where buildings cover half, and
/// the lots between them lay empty (Tony's report, 2026-12-30). A mapped estate has all of its own.
const SURVEYED_PART: f64 = 0.6;
/// How far (m) round a lot those shares are taken.
pub const SURVEYED_REACH_M: f64 = 40.0;

/// A house's width along the street (m): a New York lot's 25 feet.
const HOUSE_M: f64 = 7.62;
/// How far back from the street a row reaches (m), the deepest that fits first.
const DEPTHS_M: [f64; 2] = [16.0, 11.0];
/// How far in from the lot's edge a row may stand (m) where the real street lies over it.
const SETBACKS_M: [f64; 3] = [0.0, 2.0, 4.0];
/// The open ground (m) left between a lot's two rows, back to back.
const YARD_M: f64 = 6.0;
/// At most this many houses share one roof line.
const TERRACE_HOUSES: usize = 5;
/// A row stands no taller than this (m), six storeys, whatever tower its lot was to hold.
const ROW_MAX_M: f32 = 21.0;
/// How far (m) a tall lot may move across its block and along it to find room, a try every
/// [`MOVE_STEP_M`], and the shares of its depth it is tried at.
const MOVE_M: [i32; 2] = [6, 3];
const MOVE_STEP_M: f64 = 4.0;
const MOVED_DEPTHS: [f64; 2] = [1.0, 0.8];
/// A terrace's height as a share of its lot's.
const HEIGHT_SHARE: [f64; 2] = [0.78, 1.0];
/// Party walls stand this far (m) inside each terrace's ends.
const PARTY_M: f64 = 0.15;

const SALT: u32 = 0x0057_2EE7;
const STREAM_LENGTH: u32 = 1;
const STREAM_HEIGHT: u32 = 2;

/// One street front of a lot, in the lot's own axes: its middle on the lot's edge, the way
/// along it, the way in from the street and half its length.
struct Front {
    middle: [f64; 2],
    along: [f64; 2],
    inward: [f64; 2],
    half_length: f64,
}

/// The rows of houses that stand along `lot`'s streets wherever `free` allows. Its streets run
/// along both its `z` sides, and past its `-x` or `x` end where `avenues` says so.
pub fn street_rows(
    lot: &Building,
    avenues: [bool; 2],
    free: impl Fn(&OrientedRect) -> bool,
) -> Vec<Building> {
    let rect = lot.footprint;
    let [hu, hv] = rect.half;
    let seed = hash3(
        [
            (rect.centre[0] * 2.0).round() as i32,
            (rect.centre[1] * 2.0).round() as i32,
            0,
        ],
        SALT,
    );
    let ends = [(-1.0, avenues[0]), (1.0, avenues[1])]
        .into_iter()
        .filter(|(_, avenue)| *avenue)
        .map(|(side, _)| Front {
            middle: [side * hu, 0.0],
            along: [0.0, 1.0],
            inward: [-side, 0.0],
            half_length: hv,
        });
    let sides = [-1.0, 1.0].map(|side| Front {
        middle: [0.0, side * hv],
        along: [1.0, 0.0],
        inward: [0.0, -side],
        half_length: hu,
    });
    let mut rows = Rows {
        lot,
        seed,
        laid: Vec::new(),
        out: Vec::new(),
    };
    // The avenues' houses take the corners.
    for front in ends.chain(sides) {
        let across = if front.along[0] == 0.0 { hu } else { hv };
        let corners = if front.along[0] == 0.0 {
            [false; 2]
        } else {
            avenues
        };
        rows.lay(&front, across, corners, &free);
    }
    rows.out
}

/// Whether the year's survey knows the gaps between its buildings round a lot, from the share of
/// the ground there that its mapped buildings cover and the share built over in the plan.
pub fn gaps_known(mapped: f64, planned: f64) -> bool {
    mapped >= SURVEYED_SHARE.max(SURVEYED_PART * planned)
}

/// Where else near by `lot` might stand, if it is taller than rows of houses in its place would
/// be: the nearest first, whole before cut shallower.
pub fn moved_lots(lot: &Building) -> Vec<OrientedRect> {
    if lot.height_m <= ROW_MAX_M {
        return Vec::new();
    }
    let rect = lot.footprint;
    let (s, c) = rect.yaw.sin_cos();
    let mut moves: Vec<[i32; 2]> = (-MOVE_M[1]..=MOVE_M[1])
        .flat_map(|u| (-MOVE_M[0]..=MOVE_M[0]).map(move |v| [u, v]))
        .collect();
    moves.sort_by_key(|[u, v]| u * u + v * v);
    MOVED_DEPTHS
        .iter()
        .flat_map(|depth| {
            moves.iter().map(move |&[u, v]| {
                let [u, v] = [u, v].map(|k| f64::from(k) * MOVE_STEP_M);
                OrientedRect {
                    centre: [
                        rect.centre[0] + u * c + v * s,
                        rect.centre[1] - u * s + v * c,
                    ],
                    half: [rect.half[0], rect.half[1] * depth],
                    yaw: rect.yaw,
                }
            })
        })
        .collect()
}

/// The rows laid so far, with each one's ground in the lot's axes (centre and half-sides).
struct Rows<'a> {
    lot: &'a Building,
    seed: u32,
    laid: Vec<([f64; 2], [f64; 2])>,
    out: Vec<Building>,
}

impl Rows<'_> {
    /// Lays the terraces of one street front of a lot reaching `across` metres to each side of
    /// its middle. `corners` says which of its ends lie on an avenue: a house alone there stands
    /// in the sliver between the lot's edge and the avenue's real houses, out on its pavement,
    /// so it is left out.
    fn lay(
        &mut self,
        front: &Front,
        across: f64,
        corners: [bool; 2],
        free: &impl Fn(&OrientedRect) -> bool,
    ) {
        let houses = (2.0 * front.half_length / HOUSE_M).floor() as usize;
        if houses == 0 {
            return;
        }
        let width = 2.0 * front.half_length / houses as f64;
        // The depth and setback of the house at each place on the front, if one stands there.
        let mut places: Vec<Option<[f64; 2]>> = (0..houses)
            .map(|i| {
                let at = (i as f64 + 0.5) * width - front.half_length;
                DEPTHS_M
                    .iter()
                    .flat_map(|&depth| SETBACKS_M.map(|setback| [depth, setback]))
                    .filter(|[depth, setback]| depth + setback <= across - YARD_M / 2.0)
                    .find(|&place| {
                        let (centre, half) = ground(front, at, width / 2.0, place);
                        self.clear(centre, half) && free(&self.rect(centre, half))
                    })
            })
            .collect();
        for (corner, i, next) in [
            (corners[0], 0, 1),
            (corners[1], houses - 1, houses.wrapping_sub(2)),
        ] {
            if corner && places.get(next).is_none_or(|p| p.is_none()) {
                places[i] = None;
            }
        }
        let mut from = 0;
        while from < houses {
            let Some(place) = places[from] else {
                from += 1;
                continue;
            };
            let k = self.out.len() as u64;
            let unit = |stream: u32| seed_unit_at(self.seed, stream, k);
            let longest = 1 + (unit(STREAM_LENGTH) * TERRACE_HOUSES as f64) as usize;
            let n = places[from..]
                .iter()
                .take(longest)
                .take_while(|p| **p == Some(place))
                .count();
            let [low, high] = HEIGHT_SHARE;
            let share = low + (high - low) * unit(STREAM_HEIGHT);
            let at = (from as f64 + n as f64 / 2.0) * width - front.half_length;
            let (centre, half) = ground(front, at, n as f64 * width / 2.0 - PARTY_M, place);
            self.laid.push((centre, half));
            self.out.push(Building {
                footprint: self.rect(centre, half),
                height_m: self.lot.height_m.min(ROW_MAX_M) * share as f32,
                form: FORM_HOUSE,
                ..*self.lot
            });
            from += n;
        }
    }

    /// Whether no row already laid stands on this ground.
    fn clear(&self, centre: [f64; 2], half: [f64; 2]) -> bool {
        self.laid
            .iter()
            .all(|(c, h)| (0..2).any(|k| (centre[k] - c[k]).abs() >= half[k] + h[k] - PARTY_M))
    }

    /// Ground in the lot's axes as a rectangle beside the lot.
    fn rect(&self, [u, v]: [f64; 2], half: [f64; 2]) -> OrientedRect {
        let lot = self.lot.footprint;
        let (s, c) = lot.yaw.sin_cos();
        OrientedRect {
            centre: [lot.centre[0] + u * c + v * s, lot.centre[1] - u * s + v * c],
            half,
            yaw: lot.yaw,
        }
    }
}

/// The ground (centre and half-sides, in the lot's axes) of houses `at` metres along `front`
/// from its middle, `half_width` to each side, at `[depth, setback]`.
fn ground(
    front: &Front,
    at: f64,
    half_width: f64,
    [depth, setback]: [f64; 2],
) -> ([f64; 2], [f64; 2]) {
    let inward = setback + depth / 2.0;
    let centre = [0, 1].map(|k| front.middle[k] + front.along[k] * at + front.inward[k] * inward);
    let half = if front.along[0] == 0.0 {
        [depth / 2.0, half_width]
    } else {
        [half_width, depth / 2.0]
    };
    (centre, half)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settlement::layout::{FORM_COURTYARD_HOUSE, MATERIAL_BAKED_BRICK};

    /// A 100 by 60 m lot turned like Manhattan's blocks.
    fn lot(height_m: f32) -> Building {
        Building {
            footprint: OrientedRect {
                centre: [240.0, -130.0],
                half: [50.0, 30.0],
                yaw: -0.5,
            },
            height_m,
            form: FORM_COURTYARD_HOUSE,
            material: MATERIAL_BAKED_BRICK,
        }
    }

    fn overlap(a: &OrientedRect, b: &OrientedRect) -> bool {
        let c = a.to_local(b.centre[0], b.centre[1]);
        (0..2).all(|k| c[k].abs() < a.half[k] + b.half[k] - 1e-6)
    }

    #[test]
    fn free_ground_is_lined_along_every_street_with_yards_behind() {
        let lot = lot(14.0);
        let rows = street_rows(&lot, [true, false], |_| true);
        let front: f64 = rows
            .iter()
            .map(|b| 2.0 * b.footprint.half[0].max(b.footprint.half[1]))
            .sum();
        // Both long sides and one end, less the corners they share.
        assert!((220.0..=260.0).contains(&front), "{front} m of houses");
        for (i, a) in rows.iter().enumerate() {
            for corner in a.footprint.corners() {
                assert!(lot.footprint.contains(corner[0], corner[1], 1e-6));
            }
            assert!((10.0..=14.0).contains(&a.height_m), "{}", a.height_m);
            assert!(
                rows[i + 1..]
                    .iter()
                    .all(|b| !overlap(&a.footprint, &b.footprint))
            );
            // The middle of the block is its yards.
            let [x, z] = lot.footprint.centre;
            assert!(!a.footprint.contains(x, z, 5.0));
        }
    }

    #[test]
    fn rows_leave_the_real_houses_their_ground_and_fill_the_rest() {
        let lot = lot(14.0);
        // A real house a third of the way along one street.
        let real = OrientedRect {
            centre: {
                let (s, c) = lot.footprint.yaw.sin_cos();
                let (u, v) = (-15.0, -20.0);
                [240.0 + u * c + v * s, -130.0 - u * s + v * c]
            },
            half: [6.0, 9.0],
            yaw: lot.footprint.yaw,
        };
        let rows = street_rows(&lot, [false, false], |r| !overlap(r, &real));
        assert!(rows.iter().all(|b| !overlap(&b.footprint, &real)));
        let front: f64 = rows.iter().map(|b| 2.0 * b.footprint.half[0]).sum();
        assert!(front > 165.0, "{front} m of houses");
        assert!(street_rows(&lot, [true, true], |_| false).is_empty());
    }

    #[test]
    fn only_a_survey_of_most_buildings_knows_its_gaps() {
        // Midtown in 1950, Stuyvesant Town, and a church where the plan knows of little else.
        assert!(!gaps_known(0.2, 0.5));
        assert!(gaps_known(0.25, 0.25));
        assert!(!gaps_known(0.05, 0.05));
    }

    #[test]
    fn no_house_stands_alone_on_an_avenues_pavement() {
        let lot = lot(14.0);
        // The avenue's real houses, set back 8 m from the lot's end all the way across it.
        let (s, c) = lot.footprint.yaw.sin_cos();
        let u = -50.0 + 8.0 + 9.0;
        let real = OrientedRect {
            centre: [240.0 + u * c, -130.0 - u * s],
            half: [9.0, 30.0],
            yaw: lot.footprint.yaw,
        };
        let rows = street_rows(&lot, [true, false], |r| !overlap(r, &real));
        assert!(!rows.is_empty());
        for b in &rows {
            let [u, _] = lot
                .footprint
                .to_local(b.footprint.centre[0], b.footprint.centre[1]);
            assert!(u > -24.0, "a house at {u} m, past the avenue's own");
        }
    }

    #[test]
    fn a_towers_lot_gets_no_row_as_tall_as_the_tower() {
        let rows = street_rows(&lot(150.0), [false, false], |_| true);
        assert!(!rows.is_empty() && rows.iter().all(|b| b.height_m <= ROW_MAX_M));
    }

    #[test]
    fn a_tall_lot_looks_for_room_near_by_and_a_low_one_becomes_rows() {
        assert!(moved_lots(&lot(18.0)).is_empty());
        let tall = lot(60.0);
        let moves = moved_lots(&tall);
        // Where it lies first, then ever farther off, then all again cut shallower.
        assert_eq!(moves[0], tall.footprint);
        let away = |r: &OrientedRect| {
            let [u, v] = tall.footprint.to_local(r.centre[0], r.centre[1]);
            u.hypot(v)
        };
        let (whole, cut) = moves.split_at(moves.len() / 2);
        for tries in [whole, cut] {
            assert!(tries.is_sorted_by(|a, b| away(a) <= away(b) + 1e-6));
        }
        assert!(whole.iter().all(|r| r.half == tall.footprint.half));
        assert!(cut.iter().all(|r| r.half[1] < tall.footprint.half[1]));
        // Room 20 m up the block, past a street, is found.
        let street = |r: &OrientedRect| {
            let [_, v] = tall.footprint.to_local(r.centre[0], r.centre[1]);
            v - r.half[1] < -12.0
        };
        let room = moves.iter().find(|r| !street(r)).unwrap();
        assert!((away(room) - 20.0).abs() < 1e-6, "{}", away(room));
    }
}

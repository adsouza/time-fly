//! Today's cycle paths and the tracks mapped apart from their streets (Tony, 2026-12-30: "bike
//! paths that aren't on streets too, such as Manhattan's West side Greenway"). The street packs
//! draw both as narrow asphalt paths; here each gets its width, its colour, its lines and its
//! bicycle symbols.
//!
//! The packs don't tell a track along a street from a path through a park, nor always which are
//! one-way, so where a cycleway lies decides: close beside a street it is a track in the colour of
//! its city's lanes, elsewhere a path for both directions.
use super::*;
use timefly_core::settlement::city::street_detail::{KERB_M, Style};

use crate::survey_types::StreetFrontages;
use street_detail::{MARK_RISE, PAINT, PAINT_RISE, Piece, lane_paint, paint_at, symbols, v3};

/// The width (m) of a path for both directions, and of a one-way track.
pub const TWO_WAY_M: f64 = 3.0;
const ONE_WAY_M: f64 = 2.0;
/// How far (m) from a street's edge a cycleway still is its track: one that its tags say is
/// one-way, and one they say nothing of. The Hudson River Greenway keeps 4 to 9 m from West
/// Street; nine tenths of the one-way ways in nine cities lie nearer than that to theirs.
const ONE_WAY_TRACK_M: f64 = 9.0;
const TRACK_M: f64 = 4.0;
/// The narrowest street (m) with such a track: not a park's drive or an alley.
const TRACK_STREET_M: f64 = 5.5;
/// A track within this distance (m) of its street's edge lies on the pavement drawn there, or
/// where it would be.
const ON_PAVEMENT_M: f64 = 4.5;
/// How far (m) a track on a pavement stands over the path it would be: a little over the pavement.
const TRACK_RISE: f32 = ROAD_RISE - PATH_ROAD_RISE + KERB_M as f32 + 0.03;
/// The rise (m) over the path of paint on a street that it crosses.
const CROSSING_RISE: f32 = ROAD_RISE - PATH_ROAD_RISE + PAINT_RISE;
/// The dashed line between a path's two directions: the dashes' length, how far apart they start,
/// and their width (m).
const DASH_M: f64 = 1.5;
const DASH_EVERY_M: f64 = 4.5;
const DASH_WIDE_M: f64 = 0.12;
/// Its yellow in North America, where yellow parts opposite directions. White elsewhere.
const YELLOW: [u8; 3] = [214, 168, 52];
/// The markings are laid in pieces of at most this length (m), so that they follow the ground and
/// stop at the streets.
const PIECE_M: f64 = 2.0;

/// A cycleway as mapped.
#[derive(Clone, Copy)]
pub struct Cycleway {
    /// Whether it is one-way, where the map tells.
    pub one_way: Option<bool>,
    /// Its place's street style.
    pub style: Style,
    /// How far (m) along the way its edge starts, so that markings run on from edge to edge.
    pub from_m: f64,
}

/// How a cycleway is drawn along one edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Look {
    pub width: f64,
    pub colour: [u8; 3],
    pub two_way: bool,
    /// Whether it lies on its street's pavement.
    pub on_pavement: bool,
    /// Its paint across a street.
    pub crossing: Option<[u8; 3]>,
}

impl Cycleway {
    /// Its look from `a` to `b` among `streets`.
    pub(super) fn look(&self, streets: &StreetFrontages, a: DVec2, b: DVec2) -> Look {
        let track_m = if self.one_way == Some(true) {
            ONE_WAY_TRACK_M
        } else {
            TRACK_M
        };
        let gap = streets
            .alongside((a + b) * 0.5, (b - a).normalize_or_zero(), track_m)
            .filter(|&(_, half)| half * 2.0 >= TRACK_STREET_M)
            .map(|(gap, _)| gap)
            .fold(f64::INFINITY, f64::min);
        let track = gap < track_m;
        let own = if track {
            self.style.lanes()
        } else {
            self.style.cycle_paths()
        };
        let two_way = !self.one_way.unwrap_or(track);
        Look {
            width: if two_way { TWO_WAY_M } else { ONE_WAY_M },
            colour: own.map_or(ASPHALT, lane_paint),
            two_way,
            on_pavement: gap < ON_PAVEMENT_M,
            crossing: self.style.lane_crossings().or(own).map(lane_paint),
        }
    }
}

impl Drawn<'_> {
    /// Lays the markings of the stretch `a`–`b` of a cycleway on the ground, and the track itself
    /// where it lies on a pavement, but where a street runs over it: there, only its paint.
    pub(super) fn cycleway(
        &self,
        survey: &mut Survey,
        (a, b): (DVec2, DVec2),
        way: &Cycleway,
        look: &Look,
    ) {
        let (from, to) = (self.along(a), self.along(b));
        let steps = ((to - from) / PIECE_M).ceil().max(1.0) as usize;
        let at = |i: usize| from + (to - from) * i as f64 / steps as f64;
        let mut pieces = Vec::new();
        let ground = StreetGround::new(self, &survey.shore);
        // What people ride at one height over the path: where it starts, and how high.
        let mut ridden: Vec<(f64, f32)> = Vec::new();
        let mut ride = |from: f64, rise: f32| {
            if ridden.last().is_none_or(|(_, last)| *last != rise) {
                ridden.push((from, rise));
            }
        };
        for i in 0..steps {
            let span = (at(i), at(i + 1));
            let middle = self.edge.a + self.axis * (span.0 + span.1) * 0.5;
            if survey.streets.crosses(middle, self.axis) {
                ride(span.0, CROSSING_RISE);
                if let Some(colour) = look.crossing {
                    let band = self.band(span, 0.0, look.width);
                    pieces.push(paint_at(&ground, band, colour, CROSSING_RISE));
                }
                continue;
            }
            let rise = if look.on_pavement { TRACK_RISE } else { 0.0 };
            ride(span.0, rise);
            if look.on_pavement {
                pieces.push(self.raised_track(&ground, span, look));
            }
            self.mark(&mut pieces, &ground, span, way, look, rise + MARK_RISE);
        }
        for piece in pieces {
            survey.lay_street_piece(piece);
        }
        for (k, &(start, rise)) in ridden.iter().enumerate() {
            let end = ridden.get(k + 1).map_or(to, |next| next.0);
            self.ride_path(survey, (start, end), look, Over::Road(rise));
        }
    }

    /// The corners of a strip `width` m wide along the edge from `span.0` to `span.1`, its middle
    /// `off` m to the right.
    fn band(&self, span: (f64, f64), off: f64, width: f64) -> [DVec2; 4] {
        let right = self.axis.perp();
        let at =
            |t: f64, side: f64| self.edge.a + self.axis * t + right * (off + side * width * 0.5);
        [
            at(span.0, -1.0),
            at(span.1, -1.0),
            at(span.1, 1.0),
            at(span.0, 1.0),
        ]
    }

    /// The track over a pavement, with a kerb's face on both sides.
    fn raised_track(&self, ground: &StreetGround, span: (f64, f64), look: &Look) -> Piece {
        use street_detail::Ground;
        let [e0, e1, o1, o0] = self.band(span, 0.0, look.width);
        let [r0, r1] = [o0, o1].map(|p| ground.road_and_ground(p));
        Piece::Slab {
            edge: [v3(e0, ground.road(e0)), v3(e1, ground.road(e1))],
            rise: TRACK_RISE,
            outer: [v3(o0, r0.0 + TRACK_RISE), v3(o1, r1.0 + TRACK_RISE)],
            back: TRACK_RISE + (r0.0 - r0.1).max(r1.0 - r1.1),
            // Upright, where a pavement's back slopes down.
            quay: true,
            colour: look.colour,
        }
    }

    /// The dashes and bicycle symbols that fall in `span`, `rise` m over the path.
    fn mark(
        &self,
        pieces: &mut Vec<Piece>,
        ground: &StreetGround,
        span: (f64, f64),
        way: &Cycleway,
        look: &Look,
        rise: f32,
    ) {
        let on_way = (span.0 + way.from_m, span.1 + way.from_m);
        if look.two_way {
            let first = (on_way.0 / DASH_EVERY_M).floor() * DASH_EVERY_M;
            for start in [first, first + DASH_EVERY_M] {
                let dash = (
                    start.max(on_way.0) - way.from_m,
                    (start + DASH_M).min(on_way.1) - way.from_m,
                );
                if dash.1 - dash.0 > 0.05 {
                    let line = if way.style.mounting() == street_detail::Mounting::MastArms {
                        YELLOW
                    } else {
                        PAINT
                    };
                    let band = self.band(dash, 0.0, DASH_WIDE_M);
                    pieces.push(paint_at(ground, band, line, rise));
                }
            }
        }
        let ends = (
            self.edge.a + self.axis * span.0,
            self.edge.a + self.axis * span.1,
        );
        let lanes: &[f64] = if look.two_way { &[-0.25, 0.25] } else { &[0.0] };
        for lane in lanes {
            let off = lane * look.width;
            symbols(pieces, ground, ends, self.axis.perp(), (off, rise), on_way);
        }
    }
}

#[cfg(test)]
mod tests;

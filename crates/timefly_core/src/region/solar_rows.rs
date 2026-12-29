//! How the rows of a solar farm lie, as the surveyed land's code holds it
//! ([`super::land_cover::Cover::Solar`]). The farms themselves are in
//! [`crate::settlement::solar`].
use serde::Deserialize;

/// What gathers the sunlight.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
#[repr(u8)]
pub enum Kind {
    /// Panels that lean toward the sun at noon.
    Fixed,
    /// Panels that turn after the sun, about an axis from north to south.
    Tracked,
    /// Long mirrors bent round a pipe of hot oil.
    Troughs,
    /// Flat mirrors on posts, which all shine at the top of one tower.
    Mirrors,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Fixed, Kind::Tracked, Kind::Troughs, Kind::Mirrors];
}

/// Which way a field's rows run, and how far apart they are. The terrain's paint reads the same from
/// the field's code ([`Rows::code`]), and [`Rows::middle_m`] and [`Rows::in_road`] are
/// `solar_ground`'s in `terrain.wesl`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rows {
    pub kind: Kind,
    /// The angle (degrees, below 180) from the region's +x toward its +z.
    pub axis_deg: u8,
    /// Which of [`PITCHES_M`].
    pub pitch: u8,
}

/// How far (m) one row's middle is from the next's.
pub const PITCHES_M: [f64; 8] = [5., 6., 7., 8., 9., 10., 12., 17.];
/// Along a row, a road crosses this often (m), and is this wide.
pub const BLOCK_M: f64 = 186.0;
pub const ROAD_M: f64 = 6.0;

impl Rows {
    /// Those of a field at latitude `lat`: panels stand further apart where the sun is low.
    pub fn at(kind: Kind, axis_deg: u8, lat: f64) -> Rows {
        let pitch = match (kind, lat.abs()) {
            (Kind::Tracked, _) => 1,
            (Kind::Troughs, _) => 7,
            (_, 0. ..18.) => 1,
            (_, 18. ..30.) => 2,
            (_, 30. ..38.) => 3,
            (_, 38. ..46.) => 4,
            (_, 46. ..54.) => 5,
            _ => 6,
        };
        Rows {
            kind,
            axis_deg,
            pitch,
        }
    }

    /// The bits above a surveyed land cover's three lowest.
    pub fn code(self) -> u32 {
        (u32::from(self.axis_deg) + 1) << 3 | (self.kind as u32) << 11 | u32::from(self.pitch) << 13
    }

    /// The other way round.
    pub fn of_code(code: u32) -> Option<Rows> {
        let axis = ((code >> 3) & 255).checked_sub(1)?;
        Some(Rows {
            kind: Kind::ALL[(code >> 11 & 3) as usize],
            axis_deg: axis as u8,
            pitch: (code >> 13 & 7) as u8,
        })
    }

    pub fn pitch_m(self) -> f64 {
        PITCHES_M[usize::from(self.pitch & 7)]
    }

    /// How far (m) across it a row reaches over the ground.
    pub fn width_m(self) -> f64 {
        match self.kind {
            Kind::Fixed => 3.9,
            Kind::Tracked => 2.3,
            Kind::Troughs => 5.8,
            Kind::Mirrors => 0.,
        }
    }

    /// How far (m) the middle of row `k` is across the region's origin.
    pub fn middle_m(self, k: i64) -> f64 {
        (k as f64 + 0.5) * self.pitch_m()
    }
}

/// Whether a road crosses the rows `along` them from the region's origin (m).
pub fn in_road(along: f64) -> bool {
    along.rem_euclid(BLOCK_M) < ROAD_M
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_keep_their_code() {
        for kind in Kind::ALL {
            for (axis, lat) in [(0, 0.), (90, 37.), (179, -52.)] {
                let rows = Rows::at(kind, axis, lat);
                assert_eq!(Rows::of_code(rows.code() | 6), Some(rows));
                assert!(rows.width_m() < rows.pitch_m());
                // A shader reads the code from an f32.
                assert!(rows.code() < 1 << 24);
            }
        }
        assert_eq!(Rows::of_code(6), None);
    }
}

//! Which whole degrees of the world a table's boxes reach into, so that a lookup far from all of
//! them is one bit instead of a search through the table.

const COLS: usize = 360;
const ROWS: usize = 180;

/// One bit per square degree.
pub(super) struct Squares(Vec<u64>);

impl Squares {
    /// The squares that `boxes` touch, each `[west, south, east, north]` degrees.
    pub fn of(boxes: impl IntoIterator<Item = [f64; 4]>) -> Squares {
        let mut bits = vec![0; (COLS * ROWS).div_ceil(64)];
        for [west, south, east, north] in boxes {
            let ((first, bottom), (last, top)) = (square(south, west), square(north, east));
            for row in bottom..=top {
                for k in row * COLS + first..=row * COLS + last {
                    bits[k / 64] |= 1 << (k % 64);
                }
            }
        }
        Squares(bits)
    }

    /// Whether some box reaches into the point's square: if not, none holds the point.
    pub fn touched(&self, lat: f64, lon: f64) -> bool {
        let (col, row) = square(lat, lon);
        let k = row * COLS + col;
        self.0[k / 64] >> (k % 64) & 1 == 1
    }
}

/// The column (from 180° W) and the row (from 90° S) of a point's square.
fn square(lat: f64, lon: f64) -> (usize, usize) {
    // A negative float casts to 0.
    let at = |x: f64, last: usize| (x as usize).min(last);
    (at(lon + 180.0, COLS - 1), at(lat + 90.0, ROWS - 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_box_touches_every_square_it_reaches_into() {
        let s = Squares::of([[4.6, 52.3, 5.1, 52.6], [179.5, -90.0, 180.0, -89.5]]);
        for (lat, lon) in [(52.4, 4.7), (52.6, 5.1), (52.0, 5.9), (-90.0, 180.0)] {
            assert!(s.touched(lat, lon), "{lat} {lon}");
        }
        for (lat, lon) in [(51.9, 4.7), (53.0, 5.0), (52.4, 6.0), (0.0, 0.0)] {
            assert!(!s.touched(lat, lon), "{lat} {lon}");
        }
    }
}

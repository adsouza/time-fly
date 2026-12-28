//! Sparse clearance constraints from tools/bakers/bake_crossings.py. An anchor
//! describes a minimum height at a fraction of an *unclipped* survey edge.
//! The same grade continues through both endpoint nodes and into adjacent
//! frames. No dependency on which network streamed in first.
use crate::packed::packed_bytes;
use bevy_math::DVec2;

#[derive(Clone, Copy, Debug, Default)]
pub struct Clearance {
    records: &'static [[u8; 20]],
    start: f64,
    span: f64,
    fall: f64,
}

impl Clearance {
    pub const EMPTY: Self = Self {
        records: &[],
        start: 0.,
        span: 1.,
        fall: 0.,
    };
    fn lookup(table: &'static [u8], points: [[i32; 2]; 2], fall: f64) -> Self {
        let records = table.as_chunks::<20>().0;
        let key = |r: &[u8; 20]| {
            let xyz = r.as_chunks::<4>().0;
            let word = |i: usize| i32::from_le_bytes(xyz[i]);
            [[word(0), word(1)], [word(2), word(3)]]
        };
        let tail = &records[records.partition_point(|r| key(r) < points)..];
        let n = tail.iter().take_while(|r| key(r) == points).count();
        Self {
            records: &tail[..n],
            start: 0.,
            span: 1.,
            fall,
        }
    }

    pub fn rail(points: [[f64; 2]; 2], length: f64) -> Self {
        let key = points.map(|[lat, lon]| {
            [
                (lon * 1e5).round() as i32 * 100,
                (lat * 1e5).round() as i32 * 100,
            ]
        });
        let table = packed_bytes!("roads/modern/rail-clearance.bin");
        Self::lookup(table, key, length * 0.05)
    }

    pub fn road(points: [[i32; 2]; 2], length: f64) -> Self {
        let table = packed_bytes!("roads/modern/road-clearance.bin");
        Self::lookup(table, points, length * 0.08)
    }

    pub fn clip(self, lo: f64, hi: f64) -> Self {
        Self {
            start: self.start + self.span * lo,
            span: self.span * (hi - lo),
            ..self
        }
    }

    pub fn on_segment(self, [a, b]: [DVec2; 2], [p, q]: [DVec2; 2]) -> Self {
        if self.is_empty() {
            return self;
        }
        let axis = (b - a) / a.distance_squared(b);
        self.clip((p - a).dot(axis), (q - a).dot(axis))
    }

    pub fn is_empty(self) -> bool {
        self.records.is_empty()
    }

    pub fn at(self, t: f64) -> f64 {
        let u = self.start + self.span * t;
        self.records.iter().fold(0_f64, |height, r| {
            let station = f64::from(u16::from_le_bytes([r[16], r[17]])) / 65535.;
            let lift = f64::from(u16::from_le_bytes([r[18], r[19]])) * 0.01;
            height.max(lift - (station - u).abs() * self.fall)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shipped_constraints_are_sorted_and_searchable_on_both_networks() {
        for table in [
            packed_bytes!("roads/modern/road-clearance.bin"),
            packed_bytes!("roads/modern/rail-clearance.bin"),
        ] {
            let (records, tail) = table.as_chunks::<20>();
            assert!(!records.is_empty() && tail.is_empty());
            let mut previous = None;
            for r in records {
                let word = |i| i32::from_le_bytes(r[i..i + 4].try_into().unwrap());
                let edge = [[word(0), word(4)], [word(8), word(12)]];
                let station = u16::from_le_bytes([r[16], r[17]]);
                let height = u16::from_le_bytes([r[18], r[19]]);
                assert!(previous.is_none_or(|prev| prev < (edge, station)));
                assert!((1..=5100).contains(&height));
                previous = Some((edge, station));
            }
        }
    }

    #[test]
    fn grandview_has_three_distinct_levels() {
        let road = Clearance::road([[-1230697542, 492635339], [-1230697650, 492630403]], 55.);
        let expo = Clearance::rail([[49.26367, -123.06996], [49.26351, -123.06965]], 29.);
        // Millennium descends through 6.8 m. Commercial Drive continues
        // another 3 m from the end of the bridge to meet the Expo Line.
        assert!(road.at(0.29) > 6.8 + 7.);
        assert!(expo.at(0.66) > road.at(0.) + 6.);
        assert!(Clearance::road([[1, 2], [3, 4]], 55.).is_empty());
    }

    #[test]
    fn clipping_preserves_an_interior_peak_and_both_approaches() {
        let points = [[-1230774361, 492660333], [-1230774575, 492654137]];
        let road = Clearance::road(points, 69.);
        let clipped = road.on_segment(
            [DVec2::ZERO, DVec2::X * 69.],
            [DVec2::X * 34.5, DVec2::X * 69.],
        );
        assert!(clipped.at(0.5) > 15.);
        assert!((clipped.at(0.5) - road.at(0.75)).abs() < 1e-6);
        assert!(road.at(0.) < road.at(0.75) && road.at(1.) < road.at(0.75));
        assert!(road.at(0.75) - road.at(0.) <= 0.08 * 69. * 0.75 + 1e-6);
    }
}

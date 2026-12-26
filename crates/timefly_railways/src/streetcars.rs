//! A sparse directory of independently compressed tram cells. No heavy-rail
//! tile or download is needed to run a streetcar.
use super::{Cell, MAX_TILE_BYTES, RailClearance};
use bevy_math::{DVec2, Vec3, Vec3Swizzles};
use std::{collections::BTreeMap, io::Read};
use timefly_core::transport::streetcar_lines;

pub const DIRECTED: u8 = 128;
// Only used in the shared mesh and bridge builder. Streetcar and railway
// exports have overlapping class numbers and different coordinate scales.
pub const NETWORK: u8 = 64;

fn word(bytes: &[u8]) -> usize {
    u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize
}

fn directory() -> (&'static [[u8; 12]], &'static [u8]) {
    let lines = streetcar_lines();
    let (index, frames) = lines[4..].split_at(word(lines) * 12);
    (index.as_chunks().0, frames)
}

fn decode(key: usize) -> Option<Vec<u8>> {
    let (index, frames) = directory();
    let entry = &index[index.binary_search_by_key(&key, |row| word(row)).ok()?];
    let offset = word(&entry[4..]);
    let compressed = &frames[offset..offset + word(&entry[8..])];
    let decoder =
        ruzstd::decoding::StreamingDecoder::new_with_max_window_size(compressed, MAX_TILE_BYTES)
            .ok()?;
    let mut raw = Vec::new();
    decoder
        .take(MAX_TILE_BYTES + 1)
        .read_to_end(&mut raw)
        .ok()?;
    (raw.len() <= MAX_TILE_BYTES as usize && raw.len().is_multiple_of(13)).then_some(raw)
}

fn key(c: &Cell) -> usize {
    c.tile * 2500 + c.slot
}

#[derive(Default)]
pub struct Cache(BTreeMap<usize, Vec<u8>>);

impl Cache {
    pub fn retain(&mut self, cells: &[Cell]) {
        self.0.retain(|k, _| cells.iter().any(|c| key(c) == *k));
    }

    pub fn get(&mut self, cell: &Cell) -> Option<(&[u8], &[u8])> {
        let k = key(cell);
        let raw = match self.0.entry(k) {
            std::collections::btree_map::Entry::Occupied(e) => e.into_mut(),
            std::collections::btree_map::Entry::Vacant(e) => e.insert(decode(k)?),
        };
        Some(raw.split_at(raw.len() / 13 * 12))
    }
}

// The independent tram and viaduct exports quantize to different grids.
// Match aligned spans within the rounding error, never an intersecting line.
const TOLERANCE: f64 = 1.35;

#[derive(Default)]
pub struct Decks(std::collections::HashMap<(i32, i32), Vec<(Vec3, Vec3)>>);

impl Decks {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn add(&mut self, a: Vec3, b: Vec3) {
        let lo = a.min(b).xz().as_dvec2() - TOLERANCE;
        let hi = a.max(b).xz().as_dvec2() + TOLERANCE;
        for bin in RailClearance::bins_for(lo, hi) {
            self.0.entry(bin).or_default().push((a, b));
        }
    }

    pub fn height(&self, p: DVec2, heading: DVec2) -> Option<f32> {
        let bin = RailClearance::bins_for(p, p).next()?;
        let mut nearest = TOLERANCE * TOLERANCE;
        let mut height = None;
        for &(a, b) in self.0.get(&bin)? {
            let d = (b - a).xz().as_dvec2();
            if d.dot(heading).abs() < 0.95 * d.length() || d.length_squared() < 0.01 {
                continue;
            }
            let offset = p - a.xz().as_dvec2();
            let t = (offset.dot(d) / d.length_squared()).clamp(0., 1.);
            let distance = (offset - d * t).length_squared();
            if distance < nearest {
                nearest = distance;
                height = Some(a.lerp(b, t as f32).y);
            }
        }
        height
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{active, nearby};
    use timefly_core::deep_time::CalendarYear;

    #[test]
    fn trams_follow_reversed_ramps_but_not_crossings_or_parallel_lines() {
        let mut decks = Decks::default();
        decks.add(Vec3::new(140., 14., 0.3), Vec3::new(120., 12., 0.3));
        let p = DVec2::new(130., -0.3);
        assert_eq!(decks.height(p, DVec2::X), Some(13.));
        assert_eq!(decks.height(p, DVec2::Y), None);
        assert_eq!(decks.height(p + DVec2::Y * 3., DVec2::X), None);
        assert_eq!(decks.height(p + DVec2::X * 14., DVec2::X), None);
    }

    #[test]
    fn shipped_cells_decode_and_cover_dated_and_present_services() {
        let (rows, _) = directory();
        assert!(rows.windows(2).all(|r| word(&r[0]) < word(&r[1])));
        let mut dated = false;
        for row in rows {
            let raw = decode(word(row)).unwrap();
            let (edges, classes) = raw.split_at(raw.len() / 13 * 12);
            assert!(!edges.is_empty());
            assert!(classes.iter().all(|c| (6..=11).contains(&(c & !DIRECTED))));
            dated |= edges.as_chunks::<12>().0.iter().any(|e| {
                active(
                    u16::from_le_bytes([e[8], e[9]]),
                    u16::from_le_bytes([e[10], e[11]]),
                    CalendarYear(1920),
                )
            });
        }
        assert!(dated);
    }

    #[test]
    fn named_cities_have_connected_surface_tracks_at_street_level() {
        use crate::prelude::*;
        use crate::traffic::Graph;
        let mut cache = Cache::default();
        for (lat, lon, class) in [
            (43.63803, -79.39018, 7),
            (38.69701, -9.20587, 8),
            (37.79634, -122.39507, 9),
            (29.92952, -90.08856, 10),
        ] {
            let mut graph = Graph::<true>::default();
            let cells = nearby(lat, lon, 500.);
            cache.retain(&cells);
            for cell in cells {
                let Some((edges, classes)) = cache.get(&cell) else {
                    continue;
                };
                for (e, &code) in edges.as_chunks::<12>().0.iter().zip(classes) {
                    let read = |i: usize| u16::from_le_bytes([e[i], e[i + 1]]);
                    if !active(read(8), read(10), CalendarYear::PRESENT) {
                        continue;
                    }
                    let xy = |i| {
                        Vec3::new(
                            ((cell.lon - lon + f64::from(read(i) as i16) * 5e-6)
                                * lat.to_radians().cos()
                                * 111195.) as f32,
                            0.,
                            ((lat - cell.lat - f64::from(read(i + 2) as i16) * 5e-6) * 111195.)
                                as f32,
                        )
                    };
                    graph.add(code, vec![xy(0), xy(4)]);
                }
            }
            let route = graph.route(Vec3::Y * 8., None).unwrap();
            assert_eq!(route.class, class);
            assert!(route.at(route.nearest).length() < 2.);
        }
    }

    #[test]
    fn istanbul_historical_trams_run_in_their_active_years() {
        let count_active = |lat: f64, lon: f64, year: i32| {
            let mut cache = Cache::default();
            let cells = nearby(lat, lon, 600.);
            cache.retain(&cells);
            let mut n = 0;
            for cell in cells {
                let Some((edges, _)) = cache.get(&cell) else {
                    continue;
                };
                for e in edges.as_chunks::<12>().0 {
                    let read = |i: usize| u16::from_le_bytes([e[i], e[i + 1]]);
                    if active(read(8), read(10), CalendarYear(year)) {
                        n += 1;
                    }
                }
            }
            n
        };
        // T2 İstiklal runs in 1929 and 2026, not in 1975.
        assert!(count_active(41.0329, 28.9778, 1929) > 0);
        assert_eq!(count_active(41.0329, 28.9778, 1975), 0);
        assert!(count_active(41.0329, 28.9778, 2026) > 0);
        // T3 Kadıköy–Moda runs in 1950 and 2026, not in 1975.
        assert!(count_active(40.9866, 29.0285, 1950) > 0);
        assert_eq!(count_active(40.9866, 29.0285, 1975), 0);
        assert!(count_active(40.9866, 29.0285, 2026) > 0);
    }

    #[test]
    fn old_delhi_trams_run_1908_to_1963() {
        let count_active = |lat: f64, lon: f64, year: i32| {
            let mut cache = Cache::default();
            let cells = nearby(lat, lon, 600.);
            cache.retain(&cells);
            let mut n = 0;
            for cell in cells {
                let Some((edges, _)) = cache.get(&cell) else {
                    continue;
                };
                for e in edges.as_chunks::<12>().0 {
                    let read = |i: usize| u16::from_le_bytes([e[i], e[i + 1]]);
                    if active(read(8), read(10), CalendarYear(year)) {
                        n += 1;
                    }
                }
            }
            n
        };
        assert_eq!(count_active(28.6562, 77.2305, 1907), 0);
        assert!(count_active(28.6562, 77.2305, 1929) > 0);
        assert!(count_active(28.6562, 77.2305, 1950) > 0);
        assert_eq!(count_active(28.6562, 77.2305, 1991), 0);
        assert_eq!(count_active(28.6562, 77.2305, 2026), 0);
    }

    #[test]
    fn beijing_historic_streetcars_run_1924_to_1966_and_keep_modern_edges() {
        for cell_key in [4_649_913, 4_649_914, 4_649_963, 4_649_964] {
            let raw = decode(cell_key).expect("Beijing streetcar cell");
            let (edges, classes) = raw.split_at(raw.len() / 13 * 12);
            assert!(classes.iter().all(|c| (6..=11).contains(&(c & !DIRECTED))));
            let spans: Vec<(u16, u16)> = edges
                .as_chunks::<12>()
                .0
                .iter()
                .map(|e| {
                    (
                        u16::from_le_bytes([e[8], e[9]]),
                        u16::from_le_bytes([e[10], e[11]]),
                    )
                })
                .collect();
            let historic = spans
                .iter()
                .filter(|&&(s, e)| s == 1924 && e == 1966)
                .count();
            assert!(historic > 0, "missing 1924..1966 edges in cell {cell_key}");
            assert!(
                spans
                    .iter()
                    .any(|&(s, e)| s == 1924 && active(s, e, CalendarYear(1929)))
            );
            assert!(
                spans
                    .iter()
                    .any(|&(s, e)| s == 1924 && active(s, e, CalendarYear(1950)))
            );
            assert!(
                !spans
                    .iter()
                    .any(|&(s, e)| s == 1924 && active(s, e, CalendarYear(1900)))
            );
            assert!(
                !spans
                    .iter()
                    .any(|&(s, e)| s == 1924 && active(s, e, CalendarYear(1991)))
            );
            if cell_key == 4_649_913 {
                assert_eq!(spans.iter().filter(|&&(s, e)| s == 0 && e == 0).count(), 9);
            }
            if cell_key == 4_649_963 {
                assert_eq!(spans.iter().filter(|&&(s, e)| s == 0 && e == 0).count(), 4);
            }
        }
    }

    #[test]
    fn hanoi_historic_streetcars_run_1901_to_1991() {
        for cell_key in [4_102_957, 4_102_958, 4_103_008] {
            let raw = decode(cell_key).expect("Hanoi streetcar cell");
            let (edges, classes) = raw.split_at(raw.len() / 13 * 12);
            assert!(classes.iter().all(|c| (6..=11).contains(&(c & !DIRECTED))));
            let spans: Vec<(u16, u16)> = edges
                .as_chunks::<12>()
                .0
                .iter()
                .map(|e| {
                    (
                        u16::from_le_bytes([e[8], e[9]]),
                        u16::from_le_bytes([e[10], e[11]]),
                    )
                })
                .collect();
            assert!(spans.iter().any(|&(s, e)| s == 1901 && e == 1991));
            assert!(
                spans
                    .iter()
                    .any(|&(s, e)| s == 1901 && active(s, e, CalendarYear(1929)))
            );
            assert!(
                spans
                    .iter()
                    .any(|&(s, e)| s == 1901 && active(s, e, CalendarYear(1950)))
            );
            assert!(
                !spans
                    .iter()
                    .any(|&(s, e)| s == 1901 && active(s, e, CalendarYear(1900)))
            );
            assert!(
                !spans
                    .iter()
                    .any(|&(s, e)| s == 1901 && active(s, e, CalendarYear(1991)))
            );
        }
    }
}

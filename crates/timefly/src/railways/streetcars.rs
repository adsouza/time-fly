//! A sparse directory of independently compressed tram cells. No heavy-rail
//! tile or download is needed to run a streetcar.
use super::{Cell, MAX_TILE_BYTES};
use std::{collections::BTreeMap, io::Read};

const LINES: &[u8] = include_bytes!("../../../../data/streetcars/lines.bin");
pub(super) const DIRECTED: u8 = 128;
pub(super) const FIRST: u8 = 6;

fn word(bytes: &[u8]) -> usize {
    u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize
}

fn directory() -> (&'static [[u8; 12]], &'static [u8]) {
    let (index, frames) = LINES[4..].split_at(word(LINES) * 12);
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
pub(super) struct Cache(BTreeMap<usize, Vec<u8>>);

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::railways::{active, nearby};
    use timefly_core::deep_time::PRESENT_YEAR_CE;

    #[test]
    fn shipped_cells_decode_and_cover_dated_and_present_services() {
        let (rows, _) = directory();
        assert!(rows.windows(2).all(|r| word(&r[0]) < word(&r[1])));
        let mut dated = false;
        for row in rows {
            let raw = decode(word(row)).unwrap();
            let (edges, classes) = raw.split_at(raw.len() / 13 * 12);
            assert!(!edges.is_empty());
            assert!(
                classes
                    .iter()
                    .all(|c| (FIRST..=11).contains(&(c & !DIRECTED)))
            );
            dated |= edges.as_chunks::<12>().0.iter().any(|e| {
                active(
                    u16::from_le_bytes([e[8], e[9]]),
                    u16::from_le_bytes([e[10], e[11]]),
                    1920,
                )
            });
        }
        assert!(dated);
    }

    #[test]
    fn named_cities_have_connected_surface_tracks_at_street_level() {
        use crate::railways::traffic::Graph;
        use bevy::prelude::*;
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
                    if !active(read(8), read(10), PRESENT_YEAR_CE) {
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
}

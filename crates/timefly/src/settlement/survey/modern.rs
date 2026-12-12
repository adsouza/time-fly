//! Compact present-day Overture wings. The compressed frame and its 16-byte
//! records are shared by every tile whose generated buildings could reach it.
use super::{Frame, Inputs, SURVEY_REACH_M, SettlementTileKey};
use bevy::{log::error, math::DVec2};
use std::io;
use timefly_core::{
    geo::{geo_to_render, latlon_to_geo},
    region::frame::FrameBasis,
    settlement::{Building, OrientedRect, skyline},
};

// TMB1: centre (1e-7 degrees), half axes (dm), clockwise bearing from
// geographic north (tenths of a degree) along the first axis, height (dm).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Wing {
    lon: i32,
    lat: i32,
    length: u16,
    width: u16,
    bearing: u16,
    height: u16,
}

fn unpack(bytes: &[u8]) -> io::Result<Vec<Wing>> {
    if !bytes.len().is_multiple_of(16) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "partial modern building record",
        ));
    }
    // Byte planes put like bytes together for compression. Deltas reset at
    // each frame, so a tile only needs to inflate the frames that reach it.
    let n = bytes.len() / 16;
    let mut rows = Vec::with_capacity(n);
    let (mut lon, mut lat) = (0_i32, 0_i32);
    for i in 0..n {
        let byte = |j: usize| bytes[j * n + i];
        let delta = |j: usize| i32::from_le_bytes(std::array::from_fn(|k| byte(j + k)));
        let word = |j: usize| u16::from_le_bytes([byte(j), byte(j + 1)]);
        lon = lon.wrapping_add(delta(0));
        lat = lat.wrapping_add(delta(4));
        rows.push(Wing {
            lon,
            lat,
            length: word(8),
            width: word(10),
            bearing: word(12),
            height: word(14),
        });
    }
    Ok(rows)
}

impl Frame {
    fn modern_rows(&self) -> &[Wing] {
        self.modern.get_or_init(|| {
            self.inflate()
                .and_then(|bytes| unpack(&bytes))
                .unwrap_or_else(|error| {
                    error!(%error, "invalid modern building frame");
                    Vec::new()
                })
        })
    }
}

fn building(row: &Wing, basis: &FrameBasis, key: SettlementTileKey) -> Option<Building> {
    let Wing {
        lon,
        lat,
        length,
        width,
        bearing,
        height,
    } = *row;
    let lon = f64::from(lon) * 1e-7;
    let lat = f64::from(lat) * 1e-7;
    if length == 0 || width == 0 || height == 0 || bearing >= 1800 {
        return None;
    }
    let project = |lat| basis.dir_to_local(geo_to_render(latlon_to_geo(lat, lon)));
    let (x, z) = project(lat)?;
    let half = [length, width].map(|v| f64::from(v) * 0.1);
    if key.distance_m(DVec2::new(x, z)) > SURVEY_REACH_M + half[0] + half[1] {
        return None;
    }
    // North turns across the region. Carry each angle at its own anchor.
    let (nx, nz) = project(lat + 0.0001)?;
    let yaw = (z - nz).atan2(nx - x) - (f64::from(bearing) * 0.1).to_radians();
    Some(skyline::mapped_building(
        OrientedRect {
            centre: [x, z],
            half,
            yaw,
        },
        f32::from(height) * 0.1,
    ))
}

impl Inputs {
    pub(in crate::settlement) fn has_modern(&self) -> bool {
        !self.modern.is_empty()
    }

    pub(in crate::settlement) fn step_modern(
        &mut self,
        basis: &FrameBasis,
        key: SettlementTileKey,
        mut place: impl FnMut(Building, bool),
    ) {
        let Some(frame) = self.modern.last() else {
            return;
        };
        let rows = frame.modern_rows();
        let tile = key.rect();
        let mut owners = 0;
        for row in rows[self.next..].iter().take(64) {
            self.next += 1;
            if let Some(b) = building(row, basis, key) {
                let [x, z] = b.footprint.centre;
                let owns = tile.contains(x, z);
                place(b, owns);
                owners += usize::from(owns);
                if owners == super::super::tiles::BUILDINGS_PER_STEP {
                    break;
                }
            }
        }
        if self.next == rows.len() {
            self.modern.pop();
            self.next = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settlement::survey::Pack;
    use timefly_core::{
        region::frame::RegionFrame,
        settlement::{
            layout::{FORM_HOUSE, FORM_STEPPED},
            survey::{frame_covers, nearby_modern_building_packs},
        },
    };

    const ROW: Wing = Wing {
        lon: -793_900_000,
        lat: 436_400_000,
        length: 150,
        width: 80,
        bearing: 0,
        height: 120,
    };

    impl Inputs {
        pub(in crate::settlement) fn with_modern_test_row() -> Self {
            Self {
                modern: vec![std::sync::Arc::new(Frame {
                    bounds: None,
                    modern: vec![Wing {
                        lon: 100,
                        lat: -100,
                        ..ROW
                    }]
                    .into(),
                    decoded: Default::default(),
                    roads: Default::default(),
                    compressed: vec![],
                })],
                ..Default::default()
            }
        }
    }

    #[test]
    fn byte_planes_recover_independent_signed_coordinates_and_unsigned_dimensions() {
        // Little endian rows (MAX, -501, 400, 23, 1799, 600) and
        // (1, 5, 70, 32, 900, 310) interleaved by byte plane.
        let bytes = [
            255, 1, 255, 0, 255, 0, 127, 0, 11, 5, 254, 0, 255, 0, 255, 0, 144, 70, 1, 0, 23, 32,
            0, 0, 7, 132, 7, 3, 88, 54, 2, 1,
        ];
        assert_eq!(
            unpack(&bytes).unwrap(),
            [
                Wing {
                    lon: i32::MAX,
                    lat: -501,
                    length: 400,
                    width: 23,
                    bearing: 1799,
                    height: 600
                },
                Wing {
                    lon: i32::MIN,
                    lat: -496,
                    length: 70,
                    width: 32,
                    bearing: 900,
                    height: 310
                },
            ]
        );
        assert!(unpack(&bytes[1..]).is_err());
    }

    #[test]
    fn bearings_follow_true_north_and_heights_choose_solid_forms() {
        let basis = RegionFrame {
            center: geo_to_render(latlon_to_geo(43.64, -79.39)),
        }
        .basis();
        let key = SettlementTileKey { ix: 0, iz: 0 };
        let north = building(&ROW, &basis, key).unwrap();
        assert_eq!(north.footprint.half, [15., 8.]);
        assert!((north.footprint.yaw - std::f64::consts::FRAC_PI_2).abs() < 1e-7);
        assert_eq!(north.form, FORM_HOUSE);
        let east = building(
            &Wing {
                bearing: 900,
                height: 500,
                ..ROW
            },
            &basis,
            key,
        )
        .unwrap();
        assert!(east.footprint.yaw.abs() < 1e-7);
        assert_eq!(east.height_m, 50.);
        assert_eq!(east.form, FORM_STEPPED);
        assert!(
            building(
                &Wing {
                    bearing: 1800,
                    ..ROW
                },
                &basis,
                key
            )
            .is_none()
        );
        assert!(building(&ROW, &basis, SettlementTileKey { ix: 2, iz: 0 }).is_none());
    }

    #[test]
    fn shipped_toronto_frames_are_spatially_indexed_and_present_only() {
        let assets =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/modern-buildings");
        let at = |year| nearby_modern_building_packs(43.64, -79.39, 0.005, year);
        assert!(at(2025.99).is_empty() && at(2027.).is_empty());
        let mut nearby = 0;
        for id in at(2026.) {
            let bytes = std::fs::read(assets.join(format!("{id}.ohb"))).unwrap();
            assert!(bytes.starts_with(b"TMB1"));
            for frame in Pack::parse(&bytes).unwrap().0 {
                let b = frame.bounds.unwrap();
                if !frame_covers(&b, 43.64, -79.39, 0.005, 2026.) {
                    continue;
                }
                let rows = frame.modern_rows();
                assert!(!rows.is_empty());
                for row in rows {
                    assert!((b[0]..=b[2]).contains(&f64::from(row.lon)));
                    assert!((b[1]..=b[3]).contains(&f64::from(row.lat)));
                    assert!(
                        row.bearing < 1800 && row.height > 0 && row.length > 0 && row.width > 0
                    );
                    if row.lon.abs_diff(ROW.lon) < 50_000 && row.lat.abs_diff(ROW.lat) < 50_000 {
                        nearby += 1;
                    }
                }
            }
        }
        assert!(nearby > 0, "no downtown Toronto footprints");
    }
}

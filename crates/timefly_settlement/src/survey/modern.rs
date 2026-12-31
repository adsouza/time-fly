//! Compact present-day Overture wings. The compressed frame and its 18-byte
//! records are shared by every tile whose generated buildings could reach it.
use super::{Frame, Inputs, SURVEY_REACH_M, SettlementTileKey};
use bevy_math::DVec2;
use std::io;
use timefly_core::deep_time::YearCe;
use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::region::frame::FrameBasis;
use timefly_core::settlement::city::{
    BuildingUse, alexandria, badgir, building_uses, cairo, damascus, skyline, slab_flats, venice,
    water_tower,
};
use timefly_core::settlement::{Building, OrientedRect, architecture::Design, variety};

// TMB2: centre (1e-7 degrees), half axes (dm), clockwise bearing from
// geographic north (tenths of a degree) along the first axis, top and base
// above ground (dm). The base's high bit marks a resolved part or podium.
const ROW_BYTES: usize = 18;
const PART: u16 = 1 << 15;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wing {
    lon: i32,
    lat: i32,
    length: u16,
    width: u16,
    bearing: u16,
    height: u16,
    base: u16,
}

fn unpack(bytes: &[u8]) -> io::Result<Vec<Wing>> {
    if !bytes.len().is_multiple_of(ROW_BYTES) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "partial modern building record",
        ));
    }
    // Byte planes put like bytes together for compression. Deltas reset at
    // each frame, so a tile only needs to inflate the frames that reach it.
    let n = bytes.len() / ROW_BYTES;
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
            base: word(16),
        });
    }
    Ok(rows)
}

impl Frame {
    pub(super) fn modern_rows(&self) -> Result<&[Wing], &io::Error> {
        self.modern
            .get_or_init(|| self.inflate().and_then(|bytes| unpack(&bytes)))
            .as_deref()
    }
}

/// The building of `row` in the region of `basis`, if near enough to tile `key` to matter, and
/// its use ([`building_uses`]), restyled by it.
fn building(
    row: &Wing,
    basis: &FrameBasis,
    key: SettlementTileKey,
) -> Option<(Building, Option<BuildingUse>)> {
    let Wing {
        lon,
        lat,
        length,
        width,
        bearing,
        height,
        base,
    } = *row;
    let used = building_uses::use_at(building_uses::shipped(), lat, lon);
    let lon = f64::from(lon) * 1e-7;
    let lat = f64::from(lat) * 1e-7;
    if length == 0 || width == 0 || height <= (base & !PART) || bearing >= 1800 {
        return None;
    }
    let project = |lat| basis.dir_to_local(geo_to_render(latlon_to_geo(lat, lon)));
    let (x, z) = project(lat)?;
    let half = [length, width].map(|v| f64::from(v) * 0.1);
    let height_m = f32::from(height) * 0.1;
    let base_m = f32::from(base & !PART) * 0.1;
    // A church's spire is as thin as the slips of glass that a mapped tower's outline is cut into.
    let sliver = if used.is_some_and(BuildingUse::is_church_part) {
        half[0].min(half[1]) < 0.4
    } else {
        skyline::is_sliver_rect(half, height_m, base_m)
    };
    if sliver {
        return None;
    }
    if key.distance_m(DVec2::new(x, z)) > SURVEY_REACH_M + half[0] + half[1] {
        return None;
    }
    // North turns across the region. Carry each angle at its own anchor.
    let (nx, nz) = project(lat + 0.0001)?;
    let yaw = (z - nz).atan2(nx - x) - (f64::from(bearing) * 0.1).to_radians();
    let mut b = skyline::mapped_building(
        OrientedRect {
            centre: [x, z],
            half,
            yaw,
        },
        height_m,
    );
    // A mausoleum in a cemetery or a pavilion in a park, not a block of flats (Tony's
    // Green-Wood Cemetery shots, 2026-12-18); a hospital in white render; a school with
    // classroom windows; churches, mosques, temples, synagogues, fire/police stations and water
    // towers in their own kits.
    if let Some(kind) = used {
        let (shape, form) = (b.footprint, b.form);
        building_uses::restyle(&mut b, kind, lat, lon);
        // A part of a school may stand on others: it takes the school's walls, not its form,
        // whose windows start at the ground.
        if base & PART != 0 && matches!(kind, BuildingUse::School | BuildingUse::SchoolFront) {
            (b.footprint, b.form) = (shape, form);
        }
    } else {
        restyle_historic_modern_building(&mut b, lat, lon, height_m);
    }
    Some((b, used))
}

fn restyle_historic_modern_building(b: &mut Building, lat: f64, lon: f64, height_m: f32) {
    use timefly_core::settlement::layout::{FORM_HOUSE, MATERIAL_BAKED_BRICK, MATERIAL_MUD_BRICK};
    if badgir::in_yazd_historic_core(lat, lon) && height_m <= badgir::ROOF_MAX_HEIGHT_M {
        // Keep Yazd's UNESCO historic core as flat mud-brick houses with rooftop badgirs
        // even under present-day Overture surveys.
        b.material = MATERIAL_MUD_BRICK;
        b.form = FORM_HOUSE;
    } else if cairo::in_cairo_historic_core(lat, lon) && height_m <= 18.0 {
        // Keep UNESCO Historic Cairo as warm flat-roofed limestone/plaster houses
        // under present-day Overture surveys while Downtown & outer Cairo stay metro.
        b.material = MATERIAL_BAKED_BRICK;
        b.form = FORM_HOUSE;
    } else if alexandria::in_alexandria_turkish_town(lat, lon) && height_m <= 18.0 {
        // Preserve Alexandria's Anfushi / Terbana Ottoman Turkish Town fabric.
        b.material = MATERIAL_BAKED_BRICK;
        b.form = FORM_HOUSE;
    } else if damascus::in_damascus_old_city(lat, lon) && height_m <= 16.0 {
        // Preserve UNESCO Walled Old City Damascus courtyard houses under modern surveys.
        b.material = MATERIAL_MUD_BRICK;
        b.form = FORM_HOUSE;
    } else if slab_flats::stands(lat, lon, b.footprint.half, height_m) {
        b.material = variety::mapped_wall(lat, lon);
        b.form = Design::SlabFlats.form();
        b.height_m = slab_flats::drawn_height_m(height_m);
    } else if b.form == FORM_HOUSE && venice::on_foot(lat, lon, YearCe::PRESENT) {
        b.material = venice::plaster(lat, lon);
    } else if b.form == FORM_HOUSE
        && b.material == MATERIAL_BAKED_BRICK
        && !(badgir::in_yazd_historic_core(lat, lon)
            || cairo::in_cairo_historic_core(lat, lon)
            || alexandria::in_alexandria_turkish_town(lat, lon)
            || damascus::in_damascus_old_city(lat, lon))
    {
        // The survey rarely tells what a building is faced with, so each takes brick, render or
        // pale stone in its country's shares, not brick all over the world.
        b.material = variety::mapped_wall(lat, lon);
    }
}

impl Inputs {
    pub fn has_modern(&self) -> bool {
        !self.modern.is_empty()
    }

    /// Region-space AABBs of loaded present-day modern building frames with spatial bounds.
    pub fn modern_coverage(&self, basis: &FrameBasis) -> Vec<[DVec2; 2]> {
        self.modern
            .iter()
            .filter_map(|frame| {
                let b = frame.bounds?;
                let [w, s, e, n] = [b[0], b[1], b[2], b[3]].map(|v| v * 1e-7);
                let mut lo = DVec2::splat(f64::INFINITY);
                let mut hi = DVec2::splat(f64::NEG_INFINITY);
                for (lat, lon) in [(s, w), (s, e), (n, w), (n, e)] {
                    let (x, z) = basis.dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))?;
                    let p = DVec2::new(x, z);
                    lo = lo.min(p);
                    hi = hi.max(p);
                }
                lo.is_finite().then_some([lo, hi])
            })
            .collect()
    }

    pub fn step_modern(
        &mut self,
        basis: &FrameBasis,
        key: SettlementTileKey,
        mut place: impl FnMut(Building, bool, bool, f32, Option<Building>, Option<Building>),
    ) {
        let Some(frame) = self.modern.last() else {
            return;
        };
        let rows = frame.modern_rows().unwrap_or_else(|error| {
            self.failures.push(frame.failure(error));
            &[]
        });
        let tile = key.rect();
        let mut candidates = 0;
        for row in rows[self.next..].iter().take(64) {
            self.next += 1;
            if let Some((b, used)) = building(row, basis, key) {
                let [x, z] = b.footprint.centre;
                let owns = tile.contains(x, z);
                let is_part = row.base & PART != 0;
                // A hospital's rooftop helipad stands on it as one of its parts.
                let pad = (used == Some(BuildingUse::HospitalHelipad))
                    .then(|| building_uses::helipad(&b))
                    .flatten();
                // Rooftop cedar water tanks on tall flat-roofed buildings in cities where they
                // belong (e.g. NYC / US Northeast), or sculpted mud-brick windcatchers (badgirs)
                // across Yazd's UNESCO historic core.
                let tank = if !is_part && used.is_none() {
                    let seed = (row.lat as u32).wrapping_mul(0x9E37_79B9)
                        ^ (row.lon as u32).wrapping_mul(0x85EB_CA6B);
                    let lat_deg = f64::from(row.lat) * 1e-7;
                    let lon_deg = f64::from(row.lon) * 1e-7;
                    water_tower::rooftop_on(&b, lat_deg, lon_deg, YearCe::PRESENT, seed).or_else(
                        || badgir::rooftop_on(&b, false, lat_deg, lon_deg, YearCe::PRESENT, seed),
                    )
                } else {
                    None
                };
                place(
                    b,
                    owns,
                    is_part,
                    f32::from(row.base & !PART) * 0.1,
                    pad,
                    tank,
                );
                // Grounded parts across an edge can also require a seating check.
                candidates += usize::from(owns || row.base == PART);
                if candidates == super::super::tiles::BUILDINGS_PER_STEP {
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
    use crate::survey::Pack;
    use timefly_core::region::frame::RegionFrame;
    use timefly_core::settlement::city::survey::{frame_covers, nearby_modern_building_packs};
    use timefly_core::settlement::layout::{FORM_HOUSE, FORM_STEPPED};

    const ROW: Wing = Wing {
        lon: -793_900_000,
        lat: 436_400_000,
        length: 150,
        width: 80,
        bearing: 0,
        height: 120,
        base: 0,
    };

    /// Each surveyed building takes a wall in its country's shares; the old cores keep theirs.
    #[test]
    fn surveyed_buildings_are_not_all_faced_alike() {
        use timefly_core::settlement::layout::{MATERIAL_BAKED_BRICK, MATERIAL_MUD_BRICK};
        let walls = |lat: f64, lon: f64| {
            let mut counts = std::collections::BTreeMap::new();
            for k in 0..400 {
                let mut b = Building {
                    footprint: OrientedRect {
                        centre: [0.; 2],
                        half: [8.; 2],
                        yaw: 0.,
                    },
                    height_m: 12.,
                    form: FORM_HOUSE,
                    material: MATERIAL_BAKED_BRICK,
                };
                let at = lat + f64::from(k) * 1e-6;
                restyle_historic_modern_building(&mut b, at, lon, 12.);
                *counts.entry(b.material.0).or_insert(0) += 1;
            }
            counts
        };
        let berlin = walls(52.52, 13.4);
        assert_eq!(berlin.len(), 3);
        assert!(berlin.values().all(|&n| n < 300), "{berlin:?}");
        let damascus = walls(33.5115, 36.307);
        assert_eq!(
            damascus.into_keys().collect::<Vec<_>>(),
            [MATERIAL_MUD_BRICK.0]
        );
    }

    impl Inputs {
        pub fn with_modern_test_rows(rows: &[(Option<u16>, u16)]) -> Self {
            Self::with_modern_test_rows_at([0., 0.], rows)
        }

        /// The rows stand a metre south-east of `at`, a latitude and longitude in degrees.
        pub fn with_modern_test_rows_at([lat, lon]: [f64; 2], rows: &[(Option<u16>, u16)]) -> Self {
            Self {
                modern: vec![std::sync::Arc::new(Frame {
                    bounds: None,
                    pack: "fixture".into(),
                    index: 0,
                    modern: Ok(rows
                        .iter()
                        .map(|&(part_base, height)| Wing {
                            lon: (lon * 1e7) as i32 + 100,
                            lat: (lat * 1e7) as i32 - 100,
                            height,
                            base: part_base.map_or(0, |v| v | PART),
                            ..ROW
                        })
                        .collect::<Vec<_>>())
                    .into(),
                    decoded: Default::default(),
                    roads: Default::default(),
                    streets: Default::default(),
                    golf: Default::default(),
                    power: Default::default(),
                    compressed: vec![],
                })],
                ..Default::default()
            }
        }
    }

    #[test]
    fn byte_planes_recover_independent_signed_coordinates_and_unsigned_dimensions() {
        // Little endian rows (MAX, -501, 400, 23, 1799, 600, 0) and
        // (1, 5, 70, 32, 900, 310, PART | 250) interleaved by byte plane.
        let bytes = [
            255, 1, 255, 0, 255, 0, 127, 0, 11, 5, 254, 0, 255, 0, 255, 0, 144, 70, 1, 0, 23, 32,
            0, 0, 7, 132, 7, 3, 88, 54, 2, 1, 0, 250, 0, 128,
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
                    height: 600,
                    base: 0,
                },
                Wing {
                    lon: i32::MIN,
                    lat: -496,
                    length: 70,
                    width: 32,
                    bearing: 900,
                    height: 310,
                    base: PART | 250,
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
        let north = building(&ROW, &basis, key).unwrap().0;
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
        .unwrap()
        .0;
        assert!(east.footprint.yaw.abs() < 1e-7);
        assert_eq!(east.height_m, 50.);
        assert_eq!(east.form, FORM_STEPPED);
        assert!(
            building(
                &Wing {
                    base: PART | ROW.height,
                    ..ROW
                },
                &basis,
                key
            )
            .is_none()
        );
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

    /// The parts of a church that stand on others keep their roofs: a spire on a tower.
    #[test]
    fn a_churchs_raised_part_keeps_its_form() {
        use timefly_core::settlement::architecture::Design;
        let &([lat, lon], _) = building_uses::shipped()
            .iter()
            .find(|(_, k)| *k == BuildingUse::ChurchSpire)
            .unwrap();
        let basis = RegionFrame {
            center: geo_to_render(latlon_to_geo(f64::from(lat) * 1e-7, f64::from(lon) * 1e-7)),
        }
        .basis();
        let key = SettlementTileKey::containing(bevy_math::DVec2::ZERO);
        let row = Wing {
            lat,
            lon,
            base: PART | 40,
            ..ROW
        };
        let (b, _) = building(&row, &basis, key).unwrap();
        assert_eq!(b.form, Design::ChurchSpire.form());
        assert_eq!(b.height_m, f32::from(ROW.height) * 0.1);
        // Park Street Church's in Boston is three metres wide and 66 m tall.
        let thin = Wing {
            length: 15,
            width: 15,
            height: 660,
            base: PART,
            ..row
        };
        assert!(building(&thin, &basis, key).is_some());
        assert!(
            building(
                &Wing {
                    lat: ROW.lat,
                    ..thin
                },
                &basis,
                key
            )
            .is_none()
        );
    }

    /// A mapped school's building takes classroom windows on its own shape; one that is a part
    /// takes the school's walls and keeps its form.
    #[test]
    fn a_school_row_has_classroom_windows() {
        use timefly_core::settlement::architecture::Design;
        for (kind, design) in [
            (BuildingUse::School, Design::SchoolWing),
            (BuildingUse::SchoolFront, Design::SchoolFront),
        ] {
            let &([lat, lon], _) = building_uses::shipped()
                .iter()
                .find(|(_, k)| *k == kind)
                .unwrap();
            let basis = RegionFrame {
                center: geo_to_render(latlon_to_geo(f64::from(lat) * 1e-7, f64::from(lon) * 1e-7)),
            }
            .basis();
            let key = SettlementTileKey::containing(bevy_math::DVec2::ZERO);
            let row = Wing { lat, lon, ..ROW };
            let (b, used) = building(&row, &basis, key).unwrap();
            assert_eq!((used, b.form), (Some(kind), design.form()));
            let part = Wing {
                base: PART | 40,
                ..row
            };
            let (part, _) = building(&part, &basis, key).unwrap();
            assert_eq!((part.form, part.material), (FORM_HOUSE, b.material));
        }
    }

    /// A row at a shipped hospital-with-helipad's centre comes out white with its use, and
    /// `step_modern` stands its pad on its roof as a part.
    #[test]
    fn a_hospital_row_carries_its_helipad() {
        use timefly_core::settlement::layout::MATERIAL_MUD_BRICK;
        let &([lat, lon], _) = building_uses::shipped()
            .iter()
            .find(|(_, k)| *k == BuildingUse::HospitalHelipad)
            .unwrap();
        let basis = RegionFrame {
            center: geo_to_render(latlon_to_geo(f64::from(lat) * 1e-7, f64::from(lon) * 1e-7)),
        }
        .basis();
        let row = Wing {
            lat,
            lon,
            length: 400,
            width: 200,
            height: 300,
            ..ROW
        };
        let key = SettlementTileKey::containing(bevy_math::DVec2::ZERO);
        let (b, used) = building(&row, &basis, key).unwrap();
        assert_eq!(used, Some(BuildingUse::HospitalHelipad));
        assert_eq!(b.material, MATERIAL_MUD_BRICK);
        let mut inputs = Inputs::with_modern_test_rows(&[]);
        std::sync::Arc::get_mut(&mut inputs.modern[0])
            .unwrap()
            .modern = Ok(vec![row]).into();
        let mut placed = Vec::new();
        inputs.step_modern(&basis, key, |b, owns, part, base, pad, _tank| {
            placed.push((b, owns, part, base, pad));
        });
        assert_eq!(placed.len(), 1, "{placed:?}");
        let (host, owns, part, base, pad) = placed[0];
        assert!(owns && !part && base == 0.0);
        let pad = pad.expect("hospital carries its helipad");
        assert_eq!(pad.height_m, host.height_m + building_uses::HELIPAD_DECK_M);
        assert_eq!(pad.footprint.half, [0.5 * building_uses::HELIPAD_M; 2]);
    }

    #[test]
    fn manhattan_rows_carry_rooftop_water_tanks_and_tokyo_rows_do_not() {
        use timefly_core::settlement::architecture::Design;
        let run = |lat: f64, lon: f64, count: i32| {
            let basis = RegionFrame {
                center: geo_to_render(latlon_to_geo(lat, lon)),
            }
            .basis();
            let key = SettlementTileKey::containing(bevy_math::DVec2::ZERO);
            let rows: Vec<Wing> = (0..count)
                .map(|i| Wing {
                    lat: (lat * 1e7) as i32 - (i + 1) * 500,
                    lon: (lon * 1e7) as i32 + (i + 1) * 300,
                    length: 140,
                    width: 100,
                    height: 300,
                    base: 0,
                    ..ROW
                })
                .collect();
            let mut inputs = Inputs::with_modern_test_rows(&[]);
            std::sync::Arc::get_mut(&mut inputs.modern[0])
                .unwrap()
                .modern = Ok(rows).into();
            let mut tanks = 0;
            while inputs.has_modern() {
                inputs.step_modern(&basis, key, |b, owns, part, base, _pad, tank| {
                    if let Some(tank) = tank {
                        assert!(owns && !part && base == 0.0);
                        assert_eq!(tank.form, Design::RoofWaterTower.form());
                        assert!(tank.height_m > b.height_m);
                        tanks += 1;
                    }
                });
            }
            tanks
        };
        assert!(run(40.75, -73.98, 40) > 0);
        assert_eq!(run(35.68, 139.77, 40), 0);
    }

    #[test]
    fn shipped_toronto_frames_are_spatially_indexed_and_present_only() {
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../timefly/assets/modern-buildings");
        let at = |year| nearby_modern_building_packs(43.64, -79.39, 0.005, year);
        assert!(at(YearCe(2025.99)).is_empty() && at(YearCe(2027.)).is_empty());
        let mut nearby = 0;
        for id in at(YearCe(2026.)) {
            let bytes = std::fs::read(assets.join(format!("{id}.ohb"))).unwrap();
            assert!(bytes.starts_with(b"TMB2"));
            for frame in Pack::parse(&bytes).unwrap().0 {
                let b = frame.bounds.unwrap();
                if !frame_covers(&b, 43.64, -79.39, 0.005, YearCe(2026.)) {
                    continue;
                }
                let rows = frame.modern_rows().unwrap();
                assert!(!rows.is_empty());
                for row in rows {
                    assert!((b[0]..=b[2]).contains(&f64::from(row.lon)));
                    assert!((b[1]..=b[3]).contains(&f64::from(row.lat)));
                    assert!(
                        row.bearing < 1800
                            && row.height > (row.base & !PART)
                            && row.length > 0
                            && row.width > 0
                    );
                    if row.lon.abs_diff(ROW.lon) < 50_000 && row.lat.abs_diff(ROW.lat) < 50_000 {
                        nearby += 1;
                    }
                }
            }
        }
        assert!(nearby > 0, "no downtown Toronto footprints");
    }

    #[test]
    fn yazd_unesco_core_keeps_mud_brick_and_rooftop_badgirs_in_modern_surveys() {
        use timefly_core::settlement::architecture::Design;
        use timefly_core::settlement::layout::{FORM_HOUSE, MATERIAL_MUD_BRICK};
        let core_lat = 31.9005;
        let core_lon = 54.3685;
        let basis = RegionFrame {
            center: geo_to_render(latlon_to_geo(core_lat, core_lon)),
        }
        .basis();
        let key = SettlementTileKey::containing(bevy_math::DVec2::ZERO);
        let core_row = Wing {
            lat: (core_lat * 1e7) as i32,
            lon: (core_lon * 1e7) as i32,
            length: 120,
            width: 100,
            height: 65,
            bearing: 0,
            base: 0,
        };
        let (b, used) = building(&core_row, &basis, key).unwrap();
        assert!(used.is_none());
        assert_eq!(b.material, MATERIAL_MUD_BRICK);
        assert_eq!(b.form, FORM_HOUSE);

        // Outer modern Yazd (Atash Behram area, ~2.2 km SE) stays standard metro.
        let outer_row = Wing {
            lat: (31.88114 * 1e7) as i32,
            lon: (54.37331 * 1e7) as i32,
            ..core_row
        };
        let (outer, _) = building(&outer_row, &basis, key).unwrap();
        assert_ne!(outer.material, MATERIAL_MUD_BRICK);

        // At least some core houses receive sculpted rooftop badgir attachments.
        let rows: Vec<_> = (0..40)
            .map(|i| Wing {
                lat: core_row.lat + i * 100,
                lon: core_row.lon + i * 73,
                ..core_row
            })
            .collect();
        let mut inputs = Inputs::with_modern_test_rows(&[]);
        std::sync::Arc::get_mut(&mut inputs.modern[0])
            .unwrap()
            .modern = Ok(rows).into();
        let mut badgirs = 0;
        inputs.step_modern(&basis, key, |_b, _owns, _part, _base, _pad, tank| {
            if let Some(t) = tank {
                assert_eq!(t.form, Design::RoofBadgir.form());
                badgirs += 1;
            }
        });
        assert!(badgirs > 0, "expected rooftop badgirs in Yazd UNESCO core");
    }

    #[test]
    fn cairo_unesco_core_keeps_historic_fabric_in_modern_surveys() {
        use timefly_core::settlement::layout::{FORM_HOUSE, MATERIAL_BAKED_BRICK};
        let core_lat = 30.0457;
        let core_lon = 31.2627;
        let basis = RegionFrame {
            center: geo_to_render(latlon_to_geo(core_lat, core_lon)),
        }
        .basis();
        let key = SettlementTileKey::containing(bevy_math::DVec2::ZERO);
        let core_row = Wing {
            lat: (core_lat * 1e7) as i32,
            lon: (core_lon * 1e7) as i32,
            length: 120,
            width: 100,
            height: 110,
            bearing: 0,
            base: 0,
        };
        let (b, used) = building(&core_row, &basis, key).unwrap();
        assert!(used.is_none());
        assert_eq!(b.material, MATERIAL_BAKED_BRICK);
        assert_eq!(b.form, FORM_HOUSE);

        // Downtown Tahrir Square lies outside Historic Cairo's boundary, and tall towers stay metro.
        assert!(!cairo::in_cairo_historic_core(30.0478, 31.2336));
        let tower_row = Wing {
            height: 600,
            ..core_row
        };
        let (tower, _) = building(&tower_row, &basis, key).unwrap();
        assert_ne!(tower.material, MATERIAL_BAKED_BRICK);
    }

    #[test]
    fn alexandria_turkish_town_and_damascus_old_city_keep_historic_fabric() {
        use timefly_core::settlement::layout::{
            FORM_HOUSE, MATERIAL_BAKED_BRICK, MATERIAL_MUD_BRICK,
        };
        let check = |lat: f64, lon: f64, expected_mat| {
            let basis = RegionFrame {
                center: geo_to_render(latlon_to_geo(lat, lon)),
            }
            .basis();
            let key = SettlementTileKey::containing(bevy_math::DVec2::ZERO);
            let row = Wing {
                lat: (lat * 1e7) as i32,
                lon: (lon * 1e7) as i32,
                length: 120,
                width: 100,
                height: 100,
                bearing: 0,
                base: 0,
            };
            let (b, used) = building(&row, &basis, key).unwrap();
            assert!(used.is_none());
            assert_eq!(b.material, expected_mat);
            assert_eq!(b.form, FORM_HOUSE);

            let tower = Wing { height: 600, ..row };
            let (t, _) = building(&tower, &basis, key).unwrap();
            assert_ne!(t.material, expected_mat);
        };
        // Alexandria Ottoman Turkish Town (Anfushi / Abu al-Abbas al-Mursi).
        check(31.2056, 29.8820, MATERIAL_BAKED_BRICK);
        assert!(!alexandria::in_alexandria_turkish_town(31.2007, 29.8996));
        // UNESCO Walled Old City Damascus.
        check(33.5110, 36.3080, MATERIAL_MUD_BRICK);
        assert!(!damascus::in_damascus_old_city(33.5125, 36.2914));
    }

    mod properties {
        use super::*;
        use proptest::prelude::*;

        fn pack(rows: &[Wing]) -> Vec<u8> {
            let n = rows.len();
            let mut planes = vec![0u8; n * ROW_BYTES];
            let (mut lon, mut lat) = (0i32, 0i32);
            for (i, w) in rows.iter().enumerate() {
                let dl = w.lon.wrapping_sub(lon).to_le_bytes();
                let da = w.lat.wrapping_sub(lat).to_le_bytes();
                lon = w.lon;
                lat = w.lat;
                let rec = [
                    dl[0],
                    dl[1],
                    dl[2],
                    dl[3],
                    da[0],
                    da[1],
                    da[2],
                    da[3],
                    w.length.to_le_bytes()[0],
                    w.length.to_le_bytes()[1],
                    w.width.to_le_bytes()[0],
                    w.width.to_le_bytes()[1],
                    w.bearing.to_le_bytes()[0],
                    w.bearing.to_le_bytes()[1],
                    w.height.to_le_bytes()[0],
                    w.height.to_le_bytes()[1],
                    w.base.to_le_bytes()[0],
                    w.base.to_le_bytes()[1],
                ];
                for j in 0..ROW_BYTES {
                    planes[j * n + i] = rec[j];
                }
            }
            planes
        }

        fn wing_strategy() -> impl Strategy<Value = Wing> {
            (
                any::<i32>(),
                any::<i32>(),
                any::<u16>(),
                any::<u16>(),
                any::<u16>(),
                any::<u16>(),
                any::<u16>(),
            )
                .prop_map(|(lon, lat, length, width, bearing, height, base)| Wing {
                    lon,
                    lat,
                    length,
                    width,
                    bearing,
                    height,
                    base,
                })
        }

        proptest! {
            #[test]
            fn tmb2_unpack_round_trips_and_rejects_partial_records(
                rows in prop::collection::vec(wing_strategy(), 0..64),
                extra in 1usize..ROW_BYTES,
            ) {
                let bytes = pack(&rows);
                let back = unpack(&bytes).expect("valid TMB2 planes");
                prop_assert_eq!(back, rows);
                let mut bad = bytes;
                bad.resize(bad.len() + extra, 0);
                prop_assert!(unpack(&bad).is_err());
            }
        }
    }
}

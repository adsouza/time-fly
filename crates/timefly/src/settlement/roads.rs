//! Dated road centrelines share the settlement stream and its ground reservations.
use std::{collections::HashMap, sync::Arc};

use bevy::{math::DVec2, prelude::*};
use serde::Deserialize;
use timefly_core::{
    geo::{geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo},
    terrain::{blended_height_m, blended_surface_m, drawn_ground_m},
};

use super::{
    survey::{CHUNK_M, Survey},
    tiles::{SITE_REACH_M, SettlementSource, SettlementTileKey},
};
use crate::geometry::Builder;

pub(super) mod freeway;

#[derive(Deserialize)]
pub(super) struct Road {
    #[cfg_attr(not(test), allow(dead_code))]
    pub id: u64,
    pub start: f64,
    pub end: f64,
    width: f64,
    surface: u8,
    crossing: u8,
    conjectural: u8,
    path: u8,
    points: Vec<[i32; 2]>,
    #[serde(skip)]
    freeway: Option<Box<freeway::Profile>>,
}

/// Historical frames contain dated JSON rows. MR1 is the compact, Present-only
/// road payload inside the same independently compressed TRD1 frame.
pub(super) fn decode(bytes: &[u8]) -> std::io::Result<Vec<Road>> {
    let (body, extra) = if let Some(body) = bytes.strip_prefix(b"MR1") {
        (body, &[][..])
    } else if let Some([lo, hi, tail @ ..]) = bytes.strip_prefix(b"MR2") {
        let size = u16::from_le_bytes([*lo, *hi]);
        if size == 0 {
            return Err(std::io::ErrorKind::InvalidData.into());
        }
        let (extra, body) = tail
            .split_at_checked(usize::from(size))
            .ok_or(std::io::ErrorKind::InvalidData)?;
        (body, extra)
    } else {
        return Ok(serde_json::from_slice(bytes)?);
    };
    let bad = || std::io::Error::new(std::io::ErrorKind::InvalidData, "invalid modern road frame");
    let (&n, data) = body.split_first().ok_or_else(bad)?;
    if !(1..=128).contains(&n) {
        return Err(bad());
    }
    let n = usize::from(n);
    let (headers, points) = data.split_at_checked(21 * n).ok_or_else(bad)?;
    if !points.len().is_multiple_of(8) || points.len() > 8 * 32 * n {
        return Err(bad());
    }
    // Byte planes group the same byte of each record. Read the two
    // tables directly without allocating a second buffer.
    let count = points.len() / 8;
    let (mut lon, mut lat) = (0_i32, 0_i32);
    let mut cursor = 0;
    let mut roads = Vec::with_capacity(n);
    for i in 0..n {
        let field = |k: usize| headers[k * n + i];
        let id = u64::from_le_bytes(std::array::from_fn(field));
        let width = f64::from_le_bytes(std::array::from_fn(|k| field(8 + k)));
        let length = usize::from(field(20));
        if !(2..=32).contains(&length) || cursor + length > count || !(width > 0. && width <= 100.)
        {
            return Err(bad());
        }
        let mut line = Vec::with_capacity(length);
        for j in cursor..cursor + length {
            let delta = |offset: usize| {
                i32::from_le_bytes(std::array::from_fn(|k| points[(offset + k) * count + j]))
            };
            lon = lon.checked_add(delta(0)).ok_or_else(bad)?;
            lat = lat.checked_add(delta(4)).ok_or_else(bad)?;
            line.push([lon, lat]);
        }
        cursor += length;
        roads.push(Road {
            id,
            start: 2026.,
            end: 2027.,
            width,
            surface: field(16),
            crossing: field(17),
            conjectural: field(18),
            path: field(19),
            points: line,
            freeway: None,
        });
    }
    if cursor != count {
        return Err(bad());
    }
    freeway::read_profiles(extra, &mut roads)?;
    Ok(roads)
}

#[derive(Clone, Debug)]
pub(super) struct Strip {
    corners: [Vec3; 4],
    colour: [u8; 3],
}

/// Short conjectural access roads, already split at the survey boundary and
/// water-fitted. They never feed the measured street index or displace a roof.
pub(super) fn access_lane(
    source: &SettlementSource,
    survey: &mut Survey,
    skyline: &timefly_core::settlement::survey::SurveyGround<f32>,
    a: DVec2,
    b: DVec2,
    width: f64,
) {
    let Some(axis) = (b - a).try_normalize() else {
        return;
    };
    let mid = (a + b) * 0.5;
    let side = axis.perp() * width * 0.5;
    let road = timefly_core::settlement::OrientedRect {
        centre: mid.to_array(),
        yaw: (-axis.y).atan2(axis.x),
        half: [a.distance(b) * 0.5, width * 0.5],
    };
    if survey.ground.overlaps(&road)
        || survey.generated_only.overlaps(&road)
        || survey.blocks.overlaps(&road)
        || skyline.overlaps(&road)
        || [a, b, mid].into_iter().any(|p| {
            source.works.reserved(p.x, p.y)
                || source.works.in_precinct(p.x, p.y)
                || source
                    .grid
                    .surveyed_land()
                    .at(p.x, p.y)
                    .is_some_and(|c| c != timefly_core::region::land_cover::Cover::Urban)
        })
    {
        return;
    }
    let corners = [a + side, b + side, b - side, a - side].map(|p| {
        let h = drawn_ground_m(&source.grid, &source.settings, p.x, p.y, 0);
        Vec3::new(p.x as f32, h + 0.18, p.y as f32)
    });
    let cell = (mid / CHUNK_M).floor().as_ivec2();
    Arc::make_mut(&mut survey.chunks)
        .entry((cell.x, cell.y))
        .or_default()
        .roads
        .push(Strip {
            corners,
            colour: [127, 121, 111],
        });
}

impl Strip {
    pub fn draw(&self, origin: DVec2, meshes: &mut HashMap<[u8; 3], Builder>) {
        let p = self
            .corners
            .map(|v| v - Vec3::new(origin.x as f32, 0., origin.y as f32));
        meshes
            .entry(self.colour)
            .or_default()
            .add(&p, &[[0, 1, 2], [0, 2, 3]]);
    }
}

/// Clip the centreline before tessellation. Half-open ownership keeps a road on a tile
/// boundary in exactly one mesh; an adjacent tile can still reserve its travelled width.
pub(super) fn clip(a: DVec2, b: DVec2, lo: DVec2, hi: DVec2) -> Option<(DVec2, DVec2)> {
    let d = b - a;
    let (mut start, mut end) = (0_f64, 1_f64);
    for i in 0..2 {
        if d[i].abs() < 1e-9 {
            if a[i] < lo[i] || a[i] >= hi[i] {
                return None;
            }
        } else {
            let p = (lo[i] - a[i]) / d[i];
            let q = (hi[i] - a[i]) / d[i];
            start = start.max(p.min(q));
            end = end.min(p.max(q));
        }
    }
    (start < end).then(|| (a + start * d, a + end * d))
}

// Coordinates in the level-14 source tile grid. Split historical lines at the survey edge
// before selecting contemporary geometry, including streets entering and leaving a tile.
pub(super) fn tile_position(lat: f64, lon: f64) -> DVec2 {
    DVec2::new(
        (lon + 180.) / 360. * 16384.,
        (1. - lat.to_radians().tan().asinh() / std::f64::consts::PI) * 8192.,
    )
}
pub(super) fn surveyed(p: DVec2) -> bool {
    static TILES: &[u8] = include_bytes!("../../../../data/roads/modern/coverage.bin");
    let key = (p.x.floor() as u32) << 16 | p.y.floor() as u32;
    TILES
        .as_chunks::<4>()
        .0
        .binary_search_by_key(&key, |b| u32::from_le_bytes(*b))
        .is_ok()
}
fn outside_modern(a: DVec2, b: DVec2, geo: &impl Fn(DVec2) -> DVec2) -> Vec<(DVec2, DVec2)> {
    let start = geo(a);
    let end = geo(b);
    if start.floor() == end.floor() {
        return if surveyed(start) {
            vec![]
        } else {
            vec![(a, b)]
        };
    }
    let d = end - start;
    let mut ts = vec![0., 1.];
    for i in 0..2 {
        // A dateline crossing is outside all surveyed metro windows.
        if d[i].abs() > 8192. {
            return vec![(a, b)];
        }
        for k in start[i].min(end[i]).floor() as i32 + 1..=start[i].max(end[i]).floor() as i32 {
            let t = (f64::from(k) - start[i]) / d[i];
            if t > 0. && t < 1. {
                ts.push(t);
            }
        }
    }
    ts.sort_unstable_by(f64::total_cmp);
    ts.windows(2)
        .filter(|t| t[0] < t[1] && !surveyed(start + d * ((t[0] + t[1]) * 0.5)))
        .map(|t| (a.lerp(b, t[0]), a.lerp(b, t[1])))
        .collect()
}
impl Road {
    fn reserve(&self, survey: &mut Survey, a: DVec2, b: DVec2, side: DVec2, year: f64) {
        // A path can lead inside a building or pass under an overhang. Estimated
        // path and bridge widths should still keep generated lots and trees clear.
        let ground = Arc::make_mut(if year >= 2026. && (self.path != 0 || self.crossing == 1) {
            &mut survey.generated_only
        } else {
            &mut survey.ground
        });
        ground.insert([a + side, b - side, a - side]);
        ground.insert([a + side, b + side, b - side]);
    }

    pub fn project(
        &self,
        source: &SettlementSource,
        key: SettlementTileKey,
        survey: &mut Survey,
        mask_modern: bool,
        prior: Option<&timefly_core::settlement::survey::SurveyGround>,
    ) {
        if self.crossing == 2 || self.width <= 0. {
            return;
        }
        let basis = source.grid.spec.frame().basis();
        let local = |p: [i32; 2]| {
            let dir = geo_to_render(latlon_to_geo(
                f64::from(p[1]) * 1e-7,
                f64::from(p[0]) * 1e-7,
            ));
            basis.dir_to_local(dir).map(|(x, z)| DVec2::new(x, z))
        };
        if let Some(profile) = &self.freeway {
            profile.project(source, key, survey, self, local);
            return;
        }
        let rect = key.rect();
        let lo = DVec2::from(rect.min_m);
        let hi = lo + rect.size_m;
        let colour = match (self.surface, self.path, self.conjectural) {
            (_, _, 1) => [153, 136, 105],
            (1, _, _) => [91, 91, 89],
            (2, _, _) => [147, 140, 128],
            (3, _, _) => [156, 147, 129],
            (4, _, _) | (_, 1, _) => [159, 134, 104],
            _ if source.grid.spec.snapshot.calendar_year() < 1850. => [157, 136, 111],
            _ => [120, 116, 111],
        };
        let mut prev = None;
        for &point in &self.points {
            let next = local(point);
            if let (Some(a), Some(b)) = (prev, next)
                && let Some((a, b)) = clip(a, b, lo - SITE_REACH_M, hi + SITE_REACH_M)
                && let Some(axis) = (b - a).try_normalize()
            {
                let segments = if mask_modern {
                    outside_modern(a, b, &|p| {
                        let (lat, lon) = geo_to_latlon(render_to_geo(basis.local_to_dir(p.x, p.y)));
                        tile_position(lat, lon)
                    })
                } else {
                    vec![(a, b)]
                };
                for (a, b) in segments {
                    // A crossing is not a duplicate. Require the prior survey to
                    // cover the centreline along the segment, in either direction.
                    if prior.is_some_and(|ground| {
                        !ground.is_empty()
                            && [0.1, 0.5, 0.9].into_iter().all(|t| {
                                let p = a.lerp(b, t);
                                ground.near(p.x, p.y, 0.01)
                            })
                    }) {
                        continue;
                    }
                    let side = axis.perp() * (self.width * 0.5);
                    // Both road bakers classify pedestrian streets as streets (path == 0);
                    // footways, tracks and steps are paths. Bridges and tunnels do not
                    // control the frontage of a building on the ground below.
                    if self.path == 0 && self.crossing == 0 {
                        Arc::make_mut(&mut survey.streets).insert(self.id, a, b, self.width * 0.5);
                    }
                    self.reserve(
                        survey,
                        a,
                        b,
                        side,
                        source.grid.spec.snapshot.calendar_year(),
                    );
                    if let Some((a, b)) = clip(a, b, lo, hi) {
                        let centre = (a + b) * 0.5;
                        let shore = &survey.shore;
                        let near_shore = !shore.is_empty()
                            && shore.near(
                                centre.x,
                                centre.y,
                                a.distance(b) * 0.5 + self.width * 0.5 + 5.,
                            );
                        let spacing = if near_shore { 5. } else { 20. };
                        let steps = (a.distance(b) / spacing).ceil().max(1.) as usize;
                        for j in 0..steps {
                            let u = a.lerp(b, j as f64 / steps as f64);
                            let v = a.lerp(b, (j + 1) as f64 / steps as f64);
                            let mid = (u + v) * 0.5;
                            let depth = blended_surface_m(&source.grid, mid.x, mid.y)
                                - blended_height_m(&source.grid, mid.x, mid.y);
                            if depth > 1. && self.crossing == 0 && !shore.near(mid.x, mid.y, 0.) {
                                continue;
                            }
                            let corners = [u + side, v + side, v - side, u - side].map(|p| {
                                let h = drawn_ground_m(&source.grid, &source.settings, p.x, p.y, 0);
                                let bank = near_shore
                                    .then(|| shore.height_near(p.x, p.y, 5.))
                                    .flatten();
                                let height = match self.crossing {
                                    1 => bridge_height(
                                        h,
                                        blended_surface_m(&source.grid, p.x, p.y),
                                        bank,
                                    ),
                                    3 => h
                                        .max(blended_surface_m(&source.grid, p.x, p.y))
                                        .max(bank.unwrap_or(h)),
                                    _ => h.max(bank.unwrap_or(h)),
                                };
                                Vec3::new(p.x as f32, height + 0.23, p.y as f32)
                            });
                            let cell = (mid / CHUNK_M).floor().as_ivec2();
                            Arc::make_mut(&mut survey.chunks)
                                .entry((cell.x, cell.y))
                                .or_default()
                                .roads
                                .push(Strip { corners, colour });
                        }
                    }
                }
            }
            prev = next;
        }
    }
}

// The mapped bank already stands above the water. Adding bridge clearance
// again leaves a vertical step where the road and bridge share a vertex.
fn bridge_height(ground: f32, surface: f32, bank: Option<f32>) -> f32 {
    bank.map_or(ground.max(surface) + 1.5, |grade| ground.max(grade))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bridge_and_approach_meet_at_the_surveyed_bank_grade() {
        let bank = super::super::industry::SHORE_HEIGHT_M;
        for ground in [-5., 3.] {
            assert_eq!(bridge_height(ground, 0., Some(bank)), ground.max(bank));
        }
        assert_eq!(bridge_height(-5., 0., None), 1.5);
        assert_eq!(bridge_height(3., 3., None), 4.5);
    }

    #[test]
    fn modern_road_deltas_cross_rows_and_reset_each_frame() {
        let mut bytes = b"MR1\x02".to_vec();
        let header = |id: u64, width: f64, path| {
            [
                id.to_le_bytes().as_slice(),
                &width.to_le_bytes(),
                &[1, 0, 0, path, 2],
            ]
            .concat()
        };
        let a = header(42, 6., 0);
        let b = header(100_000_000_000, 1.6, 1);
        for (&x, y) in a.iter().zip(b) {
            bytes.extend([x, y]);
        }
        let points = [[100_i32, -500_i32], [1, 2], [-200, 7], [4, -1]];
        for axis in 0..2 {
            for k in 0..4 {
                bytes.extend(points.iter().map(|p| p[axis].to_le_bytes()[k]));
            }
        }
        let rows = decode(&bytes).unwrap();
        assert_eq!(rows[0].points, [[100, -500], [101, -498]]);
        assert_eq!(rows[1].points, [[-99, -491], [-95, -492]]);
        assert_eq!(rows[1].id, 100_000_000_000);
        assert_eq!(rows[1].width, 1.6);
        assert_eq!(rows[1].path, 1);
        assert_eq!(decode(&bytes).unwrap()[0].points, rows[0].points);
        for n in 0..bytes.len() {
            assert!(decode(&bytes[..n]).is_err());
        }
        bytes.extend([0; 8]);
        assert!(decode(&bytes).is_err());
    }

    #[test]
    fn survey_includes_songdo_and_all_new_skyline_district_centres() {
        let districts: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../data/buildings/modern/districts.json"
        ))
        .unwrap();
        for district in districts.as_array().unwrap() {
            let lat = district["center"][0].as_f64().unwrap();
            let lon = district["center"][1].as_f64().unwrap();
            assert!(surveyed(tile_position(lat, lon)), "{}", district["name"]);
        }
        assert!(surveyed(tile_position(37.392, 126.642)));
    }

    #[test]
    fn paths_and_bridges_leave_present_day_mapped_roofs_in_place() {
        let reserve = |path, crossing, year| {
            let mut survey = Survey::default();
            let road = Road {
                id: 1,
                start: 1900.,
                end: 2027.,
                width: 2.,
                surface: 1,
                crossing,
                conjectural: 0,
                path,
                points: vec![],
                freeway: None,
            };
            road.reserve(&mut survey, DVec2::ZERO, DVec2::X * 10., DVec2::Y, year);
            assert!(survey.reservations().any(|ground| ground.near(5., 0., 0.1)));
            survey.ground.near(5., 0., 0.1)
        };
        assert!(!reserve(1, 0, 2026.));
        assert!(!reserve(0, 1, 2026.));
        assert!(reserve(0, 0, 2026.));
        assert!(reserve(1, 0, 1991.));
    }

    #[test]
    fn a_way_crossing_the_tile_edge_has_two_contiguous_halves() {
        let (a, b) = (DVec2::new(-2., 5.), DVec2::new(22., 5.));
        let l = clip(a, b, DVec2::ZERO, DVec2::splat(10.)).unwrap();
        let r = clip(a, b, DVec2::new(10., 0.), DVec2::new(20., 10.)).unwrap();
        assert!(l.1.distance(r.0) < 1e-8);
        assert!(
            clip(
                DVec2::splat(10.),
                DVec2::new(10., 0.),
                DVec2::ZERO,
                DVec2::splat(10.)
            )
            .is_none()
        );
    }
}

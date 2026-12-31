//! Select dated OHM frames for the region and project their triangles before flight.
use std::io::Read;
use std::sync::LazyLock;
use timefly_core::deep_time::YearCe;

use bevy_math::{dvec2, vec2};
use serde::Deserialize;

use timefly_core::geo::{geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo};
use timefly_core::region::frame::{EARTH_RADIUS_M, FrameBasis};
use timefly_core::region::grid::RegionSpec;
use timefly_core::work::Checkpoint;

use timefly_core::region::land_cover::{Cover, Survey};
use timefly_core::settlement::solar::{self, Rows};

/// The solar farms' triangles are grouped by squares of this side (m).
const SOLAR_CHUNK_M: f32 = 16_000.0;

#[derive(Deserialize)]
struct Frame(i32, i32, i32, i32, f64, f64, usize, usize);
#[derive(Deserialize)]
struct Parcel(
    u32,
    u8,
    f64,
    f64,
    i32,
    i32,
    Vec<[i32; 2]>,
    Vec<[usize; 3]>,
    #[serde(default)] Option<[u32; 2]>,
);

static ARCHIVE: LazyLock<(Vec<Frame>, &[u8])> = LazyLock::new(|| {
    let bytes = timefly_core::landuse::surveyed_polygons_bytes();
    let len = u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
    let (index, frames) = bytes[4..].split_at(len);
    (
        serde_json::from_slice(index).expect("land-use frame index"),
        frames,
    )
});

/// Outlines mapped as built-up ground that only show how far a set of map sheets reached: their
/// cover code, first year and first corner (longitude and latitude, millionths of a degree).
/// Toronto's fire insurance plans of 1890 took in the whole city within its limits, with High
/// Park's edge and Rosedale's ravines, and that ground was painted as roofs without a house on
/// it. The city's traced outline says what was built.
const SHEET_COVERS: [(u8, f64, [i32; 2]); 1] = [(5, 1890.0, [-79_459_820, 43_654_460])];

type Bounds = [f32; 4];

fn union(a: Bounds, b: Bounds) -> Bounds {
    [
        a[0].min(b[0]),
        a[1].min(b[1]),
        a[2].max(b[2]),
        a[3].max(b[3]),
    ]
}

/// Emit a bounding box and its escape distance, then its children in traversal order. A
/// rejected box skips the whole subtree. The same builder groups triangles and frame trees.
fn tree<T>(
    items: &mut [(Bounds, T)],
    rows: &mut Vec<Bounds>,
    leaf: usize,
    emit: &impl Fn(&mut T, &mut Vec<Bounds>),
) {
    let Some(bounds) = items.iter().map(|e| e.0).reduce(union) else {
        return;
    };
    let first = rows.len();
    rows.extend([bounds, [0.; 4]]);
    if items.len() <= leaf {
        for (_, item) in items {
            emit(item, rows);
        }
    } else {
        let axis = usize::from(bounds[3] - bounds[1] > bounds[2] - bounds[0]);
        let mid = items.len() / 2;
        let centre = |b: Bounds| b[axis] + b[axis + 2];
        items.select_nth_unstable_by(mid, |a, b| centre(a.0).total_cmp(&centre(b.0)));
        let (left, right) = items.split_at_mut(mid);
        tree(left, rows, leaf, emit);
        tree(right, rows, leaf, emit);
    }
    rows[first + 1][3] = (rows.len() - first) as f32;
}

pub async fn project(spec: &RegionSpec, size_m: f64, checkpoint: &mut impl Checkpoint) -> Survey {
    let (index, bytes) = &*ARCHIVE;
    let year = spec.snapshot.date();
    let basis = spec.frame().basis();
    let (lat, lon) = geo_to_latlon(render_to_geo(spec.frame().center));
    let limit = size_m as f32 * 0.5 + 2000.;
    let dy = (f64::from(limit) * std::f64::consts::SQRT_2 / EARTH_RADIUS_M).to_degrees();
    let mut chunks = Vec::new();
    for &Frame(w, s, e, n, start, end, offset, len) in index {
        let bounds = [w, s, e, n].map(|v| f64::from(v) * 10.);
        if !timefly_core::settlement::city::frame_covers(
            &[bounds[0], bounds[1], bounds[2], bounds[3], start, end],
            lat,
            lon,
            dy,
            year,
        ) {
            continue;
        }
        let mut decoder = ruzstd::decoding::StreamingDecoder::new(&bytes[offset..offset + len])
            .expect("land-use frame");
        let mut plain = Vec::new();
        decoder.read_to_end(&mut plain).expect("land-use payload");
        let parcels: Vec<Parcel> = serde_json::from_slice(&plain).expect("land-use polygons");
        let chunk = project_parcels(parcels, &basis, year, limit);
        if let Some(&bounds) = chunk.first() {
            chunks.push((bounds, chunk));
        }
        checkpoint.checkpoint().await;
    }
    // Geographic envelope of the modern field survey in ten-millionths of a degree.
    let bounds = [
        -64_837_200.,
        536_870_720.,
        -64_436_050.,
        537_040_050.,
        2014.,
        2027.,
    ];
    if timefly_core::settlement::city::frame_covers(&bounds, lat, lon, dy, year) {
        let parcels = serde_json::from_str(include_str!(
            "../../../../data/landuse/newgrange-fields.json"
        ))
        .expect("Newgrange field survey parses");
        let chunk = project_parcels(parcels, &basis, year, limit);
        if let Some(&bounds) = chunk.first() {
            chunks.push((bounds, chunk));
        }
        checkpoint.checkpoint().await;
    }
    for chunk in project_solar(spec, &basis, limit) {
        chunks.push((chunk[0], chunk));
        checkpoint.checkpoint().await;
    }
    let mut rows = Vec::new();
    tree(&mut chunks, &mut rows, 1, &|chunk, rows| rows.append(chunk));
    Survey::from_rows(rows)
}

/// The solar farms' triangles, by squares of [`SOLAR_CHUNK_M`].
fn project_solar(
    spec: &RegionSpec,
    basis: &FrameBasis,
    limit: f32,
) -> impl Iterator<Item = Vec<Bounds>> + use<> {
    let place = geo_to_latlon(render_to_geo(spec.frame().center));
    let reach = (f64::from(limit) * std::f64::consts::SQRT_2 / EARTH_RADIUS_M).to_degrees();
    let mut chunks = std::collections::BTreeMap::<_, Vec<_>>::new();
    for plant in solar::plants_near(place, reach, spec.snapshot.year()) {
        let local = |lat: f64, lon: f64| {
            let at = basis.dir_to_local(geo_to_render(latlon_to_geo(lat, lon)));
            at.map(|(x, z)| dvec2(x, z))
        };
        let degrees = |c: solar::Corner| c.map(|v| f64::from(v) * 1e-5);
        let points: Vec<_> = plant
            .ring
            .iter()
            .map(|c| {
                let [lat, lon] = degrees(*c);
                local(lat, lon).map(|p| p.as_vec2())
            })
            .collect();
        // Which way the rows run here, a little way along them.
        let [lat, lon] = degrees(plant.ring[0]);
        let (east, north) = f64::from(plant.way_deg).to_radians().sin_cos();
        let ahead = local(
            lat + 1e-3 * north,
            lon + 1e-3 * east / lat.to_radians().cos(),
        );
        let Some(along) = local(lat, lon).zip(ahead).map(|(a, b)| b - a) else {
            continue;
        };
        let axis = along.to_angle().to_degrees().round().rem_euclid(180.) as u8;
        let code = Cover::Solar as u32 | Rows::at(plant.kind, axis, lat).code();
        // Over every other cover, and a rough outline under an exact one.
        let rank = if plant.rough { -1. } else { -2. };
        for corners in plant.triangles() {
            let [Some(a), Some(b), Some(c)] = corners.map(|k| points[k]) else {
                continue;
            };
            let (lo, hi) = (a.min(b).min(c), a.max(b).max(c));
            if lo.max_element() > limit || hi.min_element() < -limit {
                continue;
            }
            let cell = ((lo + hi) / 2. / SOLAR_CHUNK_M).floor().as_ivec2();
            chunks.entry((cell.x, cell.y)).or_default().push((
                [lo.x, lo.y, hi.x, hi.y],
                [[a.x, a.y, b.x, b.y], [c.x, c.y, code as f32, rank]],
            ));
        }
    }
    chunks.into_values().map(|mut triangles| {
        let mut chunk = Vec::new();
        tree(&mut triangles, &mut chunk, 4, &|tri, rows| {
            rows.extend(*tri)
        });
        chunk
    })
}

fn project_parcels(
    parcels: Vec<Parcel>,
    basis: &FrameBasis,
    year: YearCe,
    limit: f32,
) -> Vec<Bounds> {
    let mut triangles = Vec::new();
    for Parcel(rank, kind, a, b, x, y, points, faces, paint) in parcels {
        if !(YearCe(a)..YearCe(b)).contains(&year) || SHEET_COVERS.contains(&(kind, a, [x, y])) {
            continue;
        }
        // The five land-cover codes occupy the low three bits. A surveyed field
        // also carries its drawing axis (degrees + 1) and a stable tint key.
        let code = u32::from(kind)
            | paint
                .filter(|_| matches!(kind, 2 | 3))
                .map_or(0, |[axis, way_id]| {
                    ((axis + 1) << 3) | ((way_id & 255) << 11)
                });
        let local: Vec<_> = points
            .into_iter()
            .map(|[dx, dy]| {
                let dir = geo_to_render(latlon_to_geo(
                    f64::from(y + dy) * 1e-6,
                    f64::from(x + dx) * 1e-6,
                ));
                basis
                    .dir_to_local(dir)
                    .map(|(x, z)| vec2(x as f32, z as f32))
            })
            .collect();
        for [i, j, k] in faces {
            let (Some(a), Some(b), Some(c)) = (local[i], local[j], local[k]) else {
                continue;
            };
            let lo = a.min(b).min(c);
            let hi = a.max(b).max(c);
            if lo.max_element() > limit
                || hi.min_element() < -limit
                || (b - a).perp_dot(c - a) == 0.
            {
                continue;
            }
            triangles.push((
                [lo.x, lo.y, hi.x, hi.y],
                [[a.x, a.y, b.x, b.y], [c.x, c.y, code as f32, rank as f32]],
            ));
        }
    }
    let mut chunk = Vec::new();
    tree(&mut triangles, &mut chunk, 6, &|tri, rows| {
        rows.extend(*tri)
    });
    chunk
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::deep_time::YearsBp;

    fn cover(lat: f64, lon: f64, year: f64, east_offset: f64) -> Option<Cover> {
        let point = geo_to_render(latlon_to_geo(lat, lon));
        let spec = RegionSpec::new(
            geo_to_render(latlon_to_geo(lat, lon + east_offset)),
            YearsBp(2026. - year),
            1,
        );
        let (x, z) = spec.frame().dir_to_local(point).unwrap();
        futures_lite::future::block_on(project(&spec, 5000., &mut ())).at(x, z)
    }

    #[test]
    fn dated_conversions_agree_across_overlapping_flight_regions() {
        for (lat, lon, year, before, after) in [
            (46.800977, 17.184540, 1830., Cover::Forest, Cover::Crops),
            (37.470130, -122.179633, 1936., Cover::Crops, Cover::Urban),
        ] {
            for offset in [-0.022, 0.022] {
                assert_eq!(cover(lat, lon, year - 0.001, offset), Some(before));
                assert_eq!(cover(lat, lon, year, offset), Some(after));
            }
        }
        assert_eq!(cover(-17.720, 178.008, 1750., 0.), None);
        assert_eq!(cover(37.470130, -122.179633, 1000., 0.), None);
    }

    /// Toronto's fire insurance plans took in ground without houses: Rosedale's ravines and the
    /// edge of High Park.
    #[test]
    fn a_map_sheets_cover_is_not_built_ground() {
        for (lat, lon) in [(43.677, -79.373), (43.648, -79.453)] {
            assert_eq!(cover(lat, lon, 1900., 0.), None);
        }
    }

    #[test]
    fn newgrange_grass_and_adjacent_fields_obey_their_survey_dates() {
        let visitor_lawn = (53.6944547, -6.474568);
        assert_eq!(cover(visitor_lawn.0, visitor_lawn.1, 1991., 0.), None);
        assert_eq!(
            cover(visitor_lawn.0, visitor_lawn.1, 2014., 0.),
            Some(Cover::Open)
        );
        for shift in [0., 0.01] {
            assert_eq!(
                cover(53.6947389, -6.4727708, 2026., shift),
                Some(Cover::Open)
            );
            assert_eq!(
                cover(53.694774, -6.4670724, 2026., shift),
                Some(Cover::Crops)
            );
            assert_eq!(
                cover(53.6932847, -6.4773788, 2026., shift),
                Some(Cover::Forest)
            );
        }
    }

    #[test]
    fn solar_farms_lie_over_the_land_with_their_rows() {
        // Ivanpah's mirrors; Solana's troughs, from north to south.
        assert_eq!(cover(35.54, -115.4516, 2026., 0.), Some(Cover::Solar));
        assert_eq!(cover(35.54, -115.4516, 1991., 0.), None);
        let spec = RegionSpec::new(
            geo_to_render(latlon_to_geo(32.925, -112.97)),
            YearsBp(0.),
            1,
        );
        let survey = futures_lite::future::block_on(project(&spec, 5000., &mut ()));
        let near = bevy_math::Vec2::splat(200.);
        let fields = survey.solar_fields(-near, near);
        assert!(!fields.is_empty());
        // The region's -z is north.
        assert!(fields.iter().all(|(_, rows, _)| {
            rows.kind == solar::Kind::Troughs && rows.axis_deg.abs_diff(90) < 4
        }));
        assert!(survey.solar_fields(near * 1e4, near * 1.1e4).is_empty());
    }

    #[test]
    fn holes_stay_open_and_the_most_specific_active_use_wins() {
        let mut leaves = Vec::new();
        let mut rect = |lo: [f32; 2], hi: [f32; 2], kind: Cover, rank: u32| {
            let [l, b] = lo;
            let [r, t] = hi;
            for [a, c, f] in [[[l, b], [r, b], [r, t]], [[l, b], [r, t], [l, t]]] {
                leaves.push((
                    [l, b, r, t],
                    [
                        [a[0], a[1], c[0], c[1]],
                        [f[0], f[1], kind as u8 as f32, rank as f32],
                    ],
                ));
            }
        };
        rect([0., 0.], [3., 1.], Cover::Forest, 5);
        rect([0., 2.], [3., 3.], Cover::Forest, 5);
        rect([0., 1.], [1., 2.], Cover::Forest, 5);
        rect([2., 1.], [3., 2.], Cover::Forest, 5);
        rect([2., 1.], [2.5, 1.5], Cover::Managed, 0);
        let mut rows = Vec::new();
        tree(&mut leaves, &mut rows, 2, &|tri, r| r.extend(*tri));
        let survey = Survey::from_rows(rows);
        assert_eq!(survey.at(1.5, 1.5), None);
        assert_eq!(survey.at(2.25, 1.25), Some(Cover::Managed));
        assert_eq!(survey.at(1., 1.), Some(Cover::Forest));
        assert_eq!(survey.at(3.1, 2.), None);
    }
}

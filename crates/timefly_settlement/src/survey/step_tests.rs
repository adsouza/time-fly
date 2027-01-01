//! Projection of surveyed frames into a tile's survey, one batch per step.
use std::hash::{DefaultHasher, Hash, Hasher};

use super::corrections::{earthwork, misdated};
use super::*;
use crate::test_support::flat_source_at;
use crate::tiles::PlacedBuilding;
use timefly_core::settlement::layout::MATERIAL_MONUMENT;

// Beside the Space Needle, whose curated model displaces mapped outlines.
const LAT: f64 = 47.6205;
const LON: f64 = -122.3493;
// Rows sit this far east and north of the needle, inside one tile.
const EAST_M: f64 = 180.;
const NORTH_M: f64 = 160.;

fn e7(degrees: f64) -> i32 {
    (degrees * 1e7).round() as i32
}

fn lat_units(m: f64) -> i32 {
    (m / 111_320. * 1e7).round() as i32
}

fn lon_units(m: f64) -> i32 {
    (m / (111_320. * LAT.to_radians().cos()) * 1e7).round() as i32
}

fn row(id: u64, east: f64, north: f64) -> Row {
    Row {
        id,
        start: 1800.,
        end: 2100.,
        lon: e7(LON) + lon_units(EAST_M + east),
        lat: e7(LAT) + lat_units(NORTH_M + north),
        polygons: Vec::new(),
        caps: Vec::new(),
        height: 0.,
        min_height: 0.,
        form: 0,
        _source: 0,
        part: 0,
        width: 0.,
        length: 0.,
        roof_shape: 0,
        roof_height: 0.,
        inactive: 0,
        group: 0,
        style_only: false,
    }
}

/// `row` with a `w` by `l` metre outline from its anchor.
fn mapped(mut row: Row, w: f64, l: f64) -> Row {
    let (x, z) = (lon_units(w), lat_units(l));
    row.polygons = vec![vec![vec![[0, 0], [x, 0], [x, z], [0, z]]]];
    row.caps = vec![vec![[0, 1, 2], [0, 2, 3]]];
    row
}

fn frame(rows: Vec<Row>) -> Arc<Frame> {
    Arc::new(Frame {
        bounds: None,
        pack: "fixture".into(),
        index: 0,
        roads: std::sync::OnceLock::from(Ok(Vec::new())),
        modern: Default::default(),
        streets: Default::default(),
        golf: Default::default(),
        power: Default::default(),
        compressed: Vec::new(),
        decoded: std::sync::OnceLock::from(Ok(rows)),
    })
}

fn key_of(source: &SettlementSource) -> SettlementTileKey {
    let basis = source.grid.spec.frame().basis();
    let anchor = row(0, 0., 0.);
    let geo = latlon_to_geo(f64::from(anchor.lat) * 1e-7, f64::from(anchor.lon) * 1e-7);
    let (x, z) = basis.dir_to_local(geo_to_render(geo)).unwrap();
    let tile = crate::reach::SETTLEMENT_TILE_M;
    SettlementTileKey {
        ix: (x / tile).floor() as i64,
        iz: (z / tile).floor() as i64,
    }
}

/// Steps `inputs` to the end: the number of steps taken and the buildings placed.
fn run(
    source: &SettlementSource,
    key: SettlementTileKey,
    mut inputs: Inputs,
    survey: &mut Survey,
) -> (usize, Vec<PlacedBuilding>) {
    let mut placed = Vec::new();
    let mut steps = 0;
    while inputs.pending() {
        inputs.step(source, key, survey, &mut placed);
        steps += 1;
        assert!(steps < 1_000, "inputs never finish");
    }
    // The last step resolves the road network once every frame is in.
    inputs.step(source, key, survey, &mut placed);
    (steps, placed)
}

/// A digest of everything the survey and the placed list hold, independent of hash order.
fn digest(survey: &Survey, placed: &[PlacedBuilding]) -> u64 {
    let text = format!("{survey:#?}\n{placed:#?}");
    let mut lines: Vec<&str> = text.lines().collect();
    lines.sort_unstable();
    let mut hasher = DefaultHasher::new();
    lines.hash(&mut hasher);
    hasher.finish()
}

fn solids(survey: &Survey) -> Vec<&Solid> {
    let mut chunks: Vec<_> = survey.chunks.iter().collect();
    chunks.sort_by_key(|(cell, _)| **cell);
    chunks
        .into_iter()
        .flat_map(|(_, chunk)| &chunk.buildings)
        .collect()
}

fn mapped_rows() -> Vec<Row> {
    let mut rows = Vec::new();
    // A style-only entry sets the form of a later, unstyled outline.
    rows.push(Row {
        style_only: true,
        form: 9,
        inactive: 1,
        ..row(10, 0., 0.)
    });
    rows.push(mapped(row(10, 0., 0.), 20., 14.));
    // Outlines of each solid kind, one with a measured base and roof.
    for (i, form) in [0u8, 1, 2, 9, 10, 11, 12, 16].into_iter().enumerate() {
        let mut r = mapped(row(20 + i as u64, 30. * i as f64, 40.), 18., 12.);
        r.form = form;
        r.height = if i % 2 == 0 { 0. } else { 9. + i as f32 };
        if form == 11 {
            r.min_height = 3.;
            r.roof_shape = 3;
            r.roof_height = 2.;
        }
        rows.push(r);
    }
    // Monuments and other points with and without their own size.
    for (i, form) in [3u8, 4, 5, 6, 0, 12].into_iter().enumerate() {
        let mut r = row(40 + i as u64, 30. * i as f64, 90.);
        r.form = form;
        if i == 4 {
            r.width = 8.;
            r.length = 5.;
        }
        rows.push(r);
    }
    // A factory proxy: a point of form 12 that is in use.
    rows.push(Row {
        form: 12,
        height: 15.,
        ..row(50, 0., 130.)
    });
    // Works yards and docks go to the industry pass.
    for (i, form) in [7u8, 8, 13, 14].into_iter().enumerate() {
        let mut r = mapped(row(60 + i as u64, 40. * i as f64, 170.), 30., 20.);
        r.form = form;
        rows.push(r);
    }
    // Out of date, out of reach, and on the needle.
    rows.push(Row {
        start: 2050.,
        ..mapped(row(70, 0., 220.), 10., 10.)
    });
    rows.push(mapped(row(71, 30_000., 0.), 10., 10.));
    rows.push(row(794_211_921, -EAST_M, -NORTH_M));
    rows.push(Row {
        form: 10,
        ..mapped(row(72, -EAST_M - 5., -NORTH_M - 5.), 10., 10.)
    });
    // Enough plain houses for a second batch.
    for i in 0..60 {
        rows.push(row(
            100 + i,
            20. * (i % 10) as f64,
            260. + 20. * (i / 10) as f64,
        ));
    }
    rows
}

#[test]
fn buildings_without_a_true_building_year_are_left_out_of_early_stops() {
    let dated = |id, start| Row {
        start,
        ..row(id, 0., 0.)
    };
    let unknown = dated(1, 1005.);
    let church = dated(281_475_021_376_094, 1630.);
    let medieval = dated(2, 1006.);
    let zero = dated(3, 0.);
    let roman = Row {
        end: 400.,
        ..dated(4, 0.)
    };
    let cartagena = dated(795_198_781, 0.);
    for (layer, row, year, left_out) in [
        (Layer::OsmBuildings, &unknown, 1655., true),
        (Layer::OsmBuildings, &unknown, 1929., false),
        (Layer::OsmBuildings, &church, 1655., true),
        (Layer::OsmBuildings, &church, 1929., false),
        (Layer::OsmBuildings, &medieval, 1655., false),
        (Layer::Buildings, &unknown, 1655., false),
        (Layer::Buildings, &zero, 1857., true),
        (Layer::Buildings, &zero, 1950., true),
        (Layer::Buildings, &zero, 1974., false),
        (Layer::Buildings, &roman, 100., false),
        (Layer::Buildings, &cartagena, 100., false),
        (Layer::Industry, &zero, 1857., false),
    ] {
        assert_eq!(
            misdated(layer, row, YearCe(year)),
            left_out,
            "{} in {year}",
            row.id
        );
    }
}

/// Berlin's fortress is mapped as two buildings of 53 hectares, which stood across the Spree in 1700.
#[test]
fn berlins_ramparts_are_no_buildings() {
    let mapped = row(794_780_685, 0., 0.);
    assert!(earthwork(Layer::Buildings, &mapped));
    assert!(earthwork(Layer::Buildings, &row(794_780_689, 0., 0.)));
    assert!(!earthwork(Layer::OsmBuildings, &mapped));
    assert!(!earthwork(Layer::Buildings, &row(794_780_693, 0., 0.)));
}

/// At the foot of Broadway in 1857 no house or hotel stands taller than its day's walk-up floors,
/// and no undated survey building stands on Staten Island.
#[test]
fn lower_manhattan_in_1857_has_no_later_buildings_height() {
    let year = YearCe(1857.);
    let assets =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../timefly/assets/ohm-buildings");
    let standing = |lat, lon| {
        let mut found = Vec::new();
        for i in nearby_frames(lat, lon, 0.01, year) {
            let bytes = std::fs::read(assets.join(format!("{}.ohb", i / FRAMES_PER_PACK)))
                .expect("a fetched pack");
            let pack = Pack::parse(&bytes).expect("a whole pack");
            let rows = pack.0[i % FRAMES_PER_PACK].rows().expect("sound rows");
            let near =
                |r: &&Row| (r.lat - e7(lat)).abs() < 100_000 && (r.lon - e7(lon)).abs() < 100_000;
            found.extend(
                rows.iter()
                    .filter(near)
                    .filter(|r| active(r.start, r.end, year))
                    .filter(|r| !misdated(Layer::Buildings, r, year))
                    .map(|r| (r.id, r.form, r.top(r.form))),
            );
        }
        found
    };
    const CITY_HALL: u64 = 794_197_965; // A landmark has its place.
    let broadway = standing(40.7090, -74.0120);
    assert!(broadway.contains(&(10_785_694, 0, 16.)));
    assert!(broadway.contains(&(792_413_573, 5, 18.)));
    for (id, _, top) in broadway {
        assert!(top <= 20. || id == CITY_HALL, "{id} is {top} m tall");
    }
    for (id, _, top) in standing(40.5915, -74.2005) {
        assert!(top <= 20., "{id} is {top} m tall");
    }
}

/// The four warehouses of the Matrix Global Logistics Park on Staten Island stand 14 m tall, not
/// at the heights measured while they were being built (Tony's bug shot, 2026-12-27).
#[test]
fn staten_islands_warehouses_stand_at_their_built_height() {
    let assets =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../timefly/assets/ohm-buildings");
    let mut tops = std::collections::BTreeMap::new();
    for i in nearby_frames(40.6175, -74.189, 0.01, YearCe::PRESENT) {
        let bytes = std::fs::read(assets.join(format!("{}.ohb", i / FRAMES_PER_PACK)))
            .expect("a fetched pack");
        let pack = Pack::parse(&bytes).expect("a whole pack");
        for r in pack.0[i % FRAMES_PER_PACK].rows().expect("sound rows") {
            if (r.lat - e7(40.6175)).abs() < 60_000
                && (r.lon + e7(74.189)).abs() < 60_000
                && r.area_m2() > 30_000.
            {
                let broad = Broad::of(r, r.form, r.area_m2(), r.polygons[0][0].len());
                assert_eq!(
                    broad,
                    Some(Broad {
                        shed: true,
                        membrane: true
                    }),
                    "{}",
                    r.id
                );
                tops.insert(r.id, r.top(r.form));
            }
        }
    }
    assert_eq!(tops.len(), 4, "{tops:?}");
    assert!(tops.values().all(|&top| top == 14.), "{tops:?}");
}

/// A building far too broad for a house takes a flat roof in a modern covering, and a warehouse
/// blank pale walls; a house, a tall block and a building of an earlier day keep their kit's.
#[test]
fn broad_buildings_are_not_drawn_as_houses() {
    let mut source = flat_source_at(LAT, LON, 10.);
    let grid = Arc::get_mut(&mut source.grid).expect("one owner");
    grid.spec.snapshot = YearsBp::of_year(2026);
    let key = SettlementTileKey { ix: 0, iz: 0 };
    let batch = Batch::new(&source, key, Layer::Buildings);
    let solid = |id: u64, start: f64, w: f64, l: f64, height: f32| {
        let mut row = mapped(row(4 * id, 0., 0.), w, l);
        (row.start, row.height) = (start, height);
        let site = batch.site(&row, (0, 0)).expect("in reach");
        let outline = batch.outline(&row, &site, 0).expect("in reach");
        batch.solid(
            &row,
            &site,
            outline,
            Footing::Ground,
            &mut Survey::default(),
        )
    };
    let white = srgb(crate::finishes::MEMBRANE);
    for id in 0..8 {
        let warehouse = solid(id, 2017., 300., 140., 14.);
        assert_eq!(warehouse.roof_shape, 0);
        assert_eq!((warehouse.roof, warehouse.wall), (white, SHED_WALL));
        assert_eq!(warehouse.facade, None);

        let school = solid(id, 1965., 80., 60., 0.);
        assert_eq!((school.roof_shape, school.top), (0, BROAD_HEIGHT_M));
        assert!(school.facade.is_some());
        let covering = srgb(crate::finishes::flat_covering(4 * id as u32));
        assert_eq!(school.roof, covering);

        assert_ne!(solid(id, 2017., 300., 140., 60.).wall, SHED_WALL);
        assert_ne!(solid(id, 1850., 300., 140., 14.).wall, SHED_WALL);
        let house = solid(id, 2017., 12., 9., 0.);
        assert_ne!(house.roof, white);
        assert!((4. ..6.).contains(&house.top));
    }
}

/// In Tromsø most mapped houses have a chimney, but none under an attic, whose roof is cut only
/// after the stack would be seated.
#[test]
fn a_mapped_house_under_an_attic_has_no_chimney() {
    let (lat, lon) = (69.65, 18.96);
    let mut source = flat_source_at(lat, lon, 10.);
    let grid = Arc::get_mut(&mut source.grid).expect("one owner");
    grid.spec.snapshot = YearsBp::of_year(2026);
    let spruce = timefly_core::region::biome::BiomeClass::Boreal as u8;
    for field in [&mut grid.inner, &mut grid.apron] {
        field.surface_mut().fill([spruce, 0, 0, 0]);
    }
    let key = SettlementTileKey { ix: 0, iz: 0 };
    let mut batch = Batch::new(&source, key, Layer::Buildings);
    let mut smoking = |boulevard| {
        batch.boulevard = boulevard;
        let houses = (0..40).map(|id| {
            let row = mapped(row_at(lat, lon, 4 * id), 12., 8.);
            let site = batch.site(&row, (0, 0)).expect("in reach");
            let outline = batch.outline(&row, &site, 0).expect("in reach");
            let mut survey = Survey::default();
            batch.solid(&row, &site, outline, Footing::Ground, &mut survey)
        });
        houses.filter(|h| h.chimney_mouth().is_some()).count()
    };
    assert!(smoking(false) > 20);
    assert_eq!(smoking(true), 0);
}

/// In London in 1820 a mapped building is drawn with the town houses' kit: their brick or
/// stucco, their slate or brown tile, and their windows. By 2026, and in Seattle, it is not.
#[test]
fn a_mapped_building_among_town_houses_takes_their_walls_and_windows() {
    let family = |lat, lon, year| {
        let mut source = flat_source_at(lat, lon, 10.);
        let grid = Arc::get_mut(&mut source.grid).expect("one owner");
        grid.spec.snapshot = YearsBp::of_year(year);
        let key = SettlementTileKey { ix: 0, iz: 0 };
        let batch = Batch::new(&source, key, Layer::Buildings);
        assert_eq!(source.kits.family(batch.kit).id, batch.family.id);
        let town = europe::town_family(&batch.family.id);
        // The last is a church mapped as a point, drawn as a square.
        for (id, form) in [(0, 0), (1, 0), (2, 0), (3, 5), (4, 5)]
            .into_iter()
            .filter(|_| town)
        {
            let mut row = row_at(lat, lon, 4 * id);
            if id < 4 {
                row = mapped(row, 12., 8.);
            }
            row.form = form;
            let site = batch.site(&row, (form, 0)).expect("in reach");
            assert_eq!(site.point, id == 4);
            let solid = batch.solid(
                &row,
                &site,
                house_at(0.),
                Footing::Ground,
                &mut Survey::default(),
            );
            let facade = solid.facade.expect("windows");
            assert_eq!(facade.kit, Some(batch.kit));
            // Only a church is of its stone, by which the shader knows its windows.
            assert_eq!(facade.material == MATERIAL_MONUMENT.0, form == 5);
            // The bright red of a flat tiled slab, or a slate gone blue.
            let [r, g, b] = solid.roof.map(i32::from);
            let grey = (r - b).abs().max((r - g).abs()) < 60;
            assert!(batch.family.id != "georgian-brick" || grey, "{r} {g} {b}");
        }
        batch.family.id.clone()
    };
    assert_eq!(family(51.51, -0.1, 1820), "georgian-brick");
    assert_eq!(family(51.51, -0.1, 1526), "european-town");
    // The houses mapped in 1974 are the old ones, still under their own roofs.
    assert_eq!(family(51.51, -0.1, 1974), "georgian-brick");
    assert_eq!(family(52.52, 13.4, 1974), "european-town");
    assert_ne!(family(51.51, -0.1, 2026), "georgian-brick");
    assert_ne!(family(LAT, LON, 2026), "georgian-brick");
}

/// A row anchored at (`lat`, `lon`).
fn row_at(lat: f64, lon: f64, id: u64) -> Row {
    Row {
        lat: e7(lat),
        lon: e7(lon),
        ..row(id, 0., 0.)
    }
}

/// A house 12 m by 8 m centred at `(x, 0)`.
fn house_at(x: f64) -> Outline {
    let (min, max) = (DVec2::new(x - 6., -4.), DVec2::new(x + 6., 4.));
    let flat = vec![min, DVec2::new(max.x, min.y), max, DVec2::new(min.x, max.y)];
    Outline {
        part: 0,
        rings: vec![flat.clone()],
        triangles: vec![[0, 1, 2], [0, 2, 3]],
        flat,
        min,
        max,
    }
}

#[test]
fn an_old_house_just_off_a_drawn_shore_is_left_out() {
    // The sea west of x = 0, the ground rising 1 m for every metre east.
    let mut source = flat_source_at(LAT, LON, -5.);
    let grid = Arc::get_mut(&mut source.grid).unwrap();
    for field in [&mut grid.inner, &mut grid.apron] {
        let side = [-30_000., 0., 30_000.];
        for (i, h) in field.elevation_m_mut().iter_mut().enumerate() {
            *h = side[i % 3];
        }
    }
    for (x, form, year, left_out, why) in [
        (-60., 0, 1655., true, "a house off the shore"),
        (-200., 0, 1655., true, "a house a texel off the shore"),
        (-900., 0, 1655., false, "a house on an islet"),
        (-1., 0, 1655., true, "a house half over the water"),
        (8., 0, 1655., false, "a house at the water's edge"),
        (60., 0, 1655., false, "a house ashore"),
        (-60., 6, 1655., false, "a fort off the shore"),
        (-60., 0, 1929., false, "a house on a later quay"),
    ] {
        assert_eq!(
            afloat(&source.grid, form, YearCe(year), &house_at(x)),
            left_out,
            "{why}"
        );
    }
}

#[test]
fn an_old_house_in_a_rivers_mouth_is_left_out_and_one_up_the_river_stays() {
    use timefly_core::region::grid::{Field, encode_river};
    // The sea and the river west of x = 0, the land east of it, on texels 100 m apart.
    const N: u32 = 41;
    let grid = |river: &dyn Fn(f64) -> bool| {
        let mut source = flat_source_at(LAT, LON, -5.);
        let grid = Arc::get_mut(&mut source.grid).unwrap();
        (grid.spec.inner_res, grid.spec.apron_res) = (N, N);
        let half = f64::from(N - 1) * 50.;
        let x_of = |i: usize| (i as u32 % N) as f32 * 100. - half as f32;
        let heights = (0..(N * N) as usize).map(x_of).collect();
        let mut inner = Field::dry(N, 2. * half, heights, vec![[0; 4]; (N * N) as usize]);
        inner.water_level_m_mut().fill(0.);
        let row = |i: usize| f64::from(i as u32 / N) * 100. - half;
        for (i, r) in inner.river_mut().iter_mut().enumerate() {
            if river(row(i)) {
                *r = encode_river(50., 0.3, 0., 0.);
            }
        }
        grid.apron = inner.clone();
        grid.inner = inner;
        source
    };
    let house = house_at(-60.);
    let mouth = grid(&|z| z < 100.);
    assert!(afloat(&mouth.grid, 0, YearCe(1655.), &house));
    let upriver = grid(&|_| true);
    assert!(!afloat(&upriver.grid, 0, YearCe(1655.), &house));
}

#[test]
fn mapped_outlines_points_and_works_are_projected_in_batches() {
    let source = flat_source_at(LAT, LON, 30.);
    let key = key_of(&source);
    let osm = vec![
        // Under an OHM outline: the earlier source keeps the ground.
        mapped(row(200, 0., 0.), 20., 14.),
        mapped(row(201, 0., 600.), 20., 14.),
    ];
    let inputs = Inputs {
        frames: vec![
            (Layer::OsmRoads, frame(Vec::new())),
            (Layer::OsmBuildings, frame(osm)),
            (Layer::HistoricalRoads, frame(Vec::new())),
            // Dry land: a deck without water leaves the lot as it is.
            (
                Layer::ModernPiers,
                frame(vec![Row {
                    form: 15,
                    ..mapped(row(300, 0., 700.), 20., 20.)
                }]),
            ),
            (Layer::Buildings, frame(mapped_rows())),
        ],
        ..Default::default()
    };
    let mut survey = Survey::default();
    let (steps, placed) = run(&source, key, inputs, &mut survey);
    let solids = solids(&survey);
    eprintln!(
        "survey step fingerprint: steps {steps}, solids {}, placed {}, digest {:#x}",
        solids.len(),
        placed.len(),
        digest(&survey, &placed)
    );
    assert_eq!(
        steps, 6,
        "two batches of OHM, then piers, roads, OSM, OSM roads"
    );
    assert_eq!(
        placed.len(),
        2,
        "the factory proxies, with and without a height"
    );
    assert!(!survey.ground.is_empty());
    // The style-only row made the unstyled outline a disused hall.
    assert!(
        solids
            .iter()
            .any(|s| s.form == 9 && s.wall == [122, 119, 110])
    );
    // The measured base and roof are kept.
    assert!(
        solids
            .iter()
            .any(|s| s.form == 11 && s.base == 3. && s.roof_shape == 3)
    );
    // Monuments without a roof shape get a flat pedestal cap or a gable.
    assert!(
        solids
            .iter()
            .any(|s| s.form == 3 && s.point && s.roof_shape == 0)
    );
    assert!(
        solids
            .iter()
            .any(|s| s.form == 5 && s.point && s.roof_shape == 2)
    );
    // 8 outlines, the styled one, 5 points (the sixth is a factory), 60 houses and the OSM
    // outline clear of the OHM ground.
    assert_eq!(solids.len(), 75);
}

#[test]
fn piers_stand_at_the_water_their_deck_resolved() {
    let source = flat_source_at(LAT, LON, -5.);
    let key = key_of(&source);
    let rows = vec![
        Row {
            form: 15,
            height: 3.,
            ..mapped(row(400, 0., 0.), 40., 20.)
        },
        // A terminal on the deck, and one whose deck never resolved.
        Row {
            form: 1,
            group: 400,
            height: 8.,
            ..mapped(row(401, 5., 5.), 10., 10.)
        },
        Row {
            form: 1,
            group: 999,
            ..mapped(row(402, 60., 0.), 10., 10.)
        },
        Row {
            form: PIER_SHORE,
            ..mapped(row(403, 0., 40.), 30., 10.)
        },
    ];
    let inputs = Inputs {
        frames: vec![(Layer::ModernPiers, frame(rows))],
        ..Default::default()
    };
    let mut survey = Survey::default();
    let (steps, placed) = run(&source, key, inputs, &mut survey);
    let solids = solids(&survey);
    eprintln!(
        "pier step fingerprint: steps {steps}, solids {}, digest {:#x}",
        solids.len(),
        digest(&survey, &placed)
    );
    assert_eq!(solids.len(), 2, "the deck and its terminal");
    assert!(!survey.decks.is_empty());
    assert!(placed.is_empty());
}

/// The marina of Antibes lay in the open sea without its breakwater (the owner, 2026-12-27). A
/// breakwater stands over the docks behind it, in Venice too, and only in the water.
#[test]
fn a_breakwater_stands_higher_than_the_docks() {
    let tops = |[lat, lon]: [f64; 2], height_m: f32| {
        let source = flat_source_at(lat, lon, height_m);
        let place = |id, form, north| {
            let at = Row {
                lat: e7(lat) - lat_units(north),
                lon: e7(lon) + lon_units(100.),
                form,
                ..row(id, 0., 0.)
            };
            mapped(at, 80., 10.)
        };
        let rows = vec![place(1, BREAKWATER, 100.), place(2, 15, 150.)];
        let inputs = Inputs {
            frames: vec![(Layer::ModernPiers, frame(rows))],
            ..Default::default()
        };
        let mut survey = Survey::default();
        run(
            &source,
            SettlementTileKey { ix: 0, iz: 0 },
            inputs,
            &mut survey,
        );
        let mut tops: Vec<f32> = solids(&survey).iter().map(|s| s.top).collect();
        tops.sort_by(f32::total_cmp);
        tops
    };
    let quays = [crate::quays::DECK_M, BREAKWATER_M];
    assert_eq!(tops([43., 5.], -5.), quays);
    assert_eq!(tops([45.4371, 12.3349], -5.), quays);
    assert!(tops([43., 5.], 5.).is_empty());
}

/// Venice's landing stages for its water buses and gondolas are low wooden pontoons (they stood
/// in the Grand Canal as blocks of stone 2.5 m tall, 2026-12-23); its port's quays, and piers
/// elsewhere, are stone decks.
#[test]
fn a_canal_citys_landing_stages_float_low() {
    let deck = |[lat, lon]: [f64; 2], [w, l]: [f64; 2]| {
        let source = flat_source_at(lat, lon, -5.);
        let pier = |id, form| {
            let at = Row {
                // 100 m south-east of the region's middle, well inside the tile.
                lat: e7(lat) - lat_units(100.),
                lon: e7(lon) + lon_units(100.),
                form,
                height: 3.,
                ..row(id, 0., 0.)
            };
            mapped(at, w, l)
        };
        let shelter = Row {
            group: 700,
            ..pier(701, 1)
        };
        let inputs = Inputs {
            frames: vec![(Layer::ModernPiers, frame(vec![pier(700, 15), shelter]))],
            ..Default::default()
        };
        let mut survey = Survey::default();
        let key = SettlementTileKey { ix: 0, iz: 0 };
        run(&source, key, inputs, &mut survey);
        let solids = solids(&survey);
        let deck = solids.iter().find(|s| s.form == 15).expect("a deck");
        let shelter = solids.iter().find(|s| s.form == 0).expect("a shelter");
        assert_eq!(shelter.foundation_m, deck.ground_m + deck.top);
        let walked = survey.pier_decks.height_near(105., 95., 5.);
        assert_eq!(walked, Some(deck.ground_m + deck.top));
        (deck.top, deck.roof)
    };
    let venice = [45.4371, 12.3349];
    let (stage, wood) = deck(venice, [20., 8.]);
    let (quay, stone) = deck(venice, [60., 40.]);
    assert_eq!((stage, quay), (STAGE_FREEBOARD_M, crate::quays::DECK_M));
    assert_ne!(wood, stone);
    assert_eq!(deck([43., 5.], [20., 8.]), (quay, stone));
}

/// Venice's side canals run between pale stone quays a little over the paving, level with a mapped
/// quay's deck where one stands there, and out in the lagoon between shoals alone.
#[test]
fn a_walled_canals_quays_stand_over_its_paving() {
    const PAVING_M: f32 = 1.2;
    let laid = |height_m: f32, deck_m: Option<f32>| {
        let source = flat_source_at(45.4371, 12.3349, height_m);
        assert!(!source.canal_quays.is_empty());
        let mut survey = Survey::default();
        if let Some(deck_m) = deck_m {
            let everywhere = [[-9e3, -9e3], [9e3, -9e3], [0., 9e3]].map(DVec2::from);
            Arc::make_mut(&mut survey.pier_decks).insert_with(everywhere, deck_m);
        }
        for (ix, iz) in [(0, 0), (-1, 0), (0, -1), (-1, -1)] {
            lay_canal_quays(&source, SettlementTileKey { ix, iz }, &mut survey);
        }
        let solids = solids(&survey);
        let tops: Vec<f32> = solids.iter().map(|s| s.ground_m + s.top).collect();
        assert!(solids.iter().all(|s| s.form == 15 && s.foundation_m < -1.));
        (solids.len(), tops)
    };
    let (count, tops) = laid(PAVING_M, None);
    assert!(count > 1_000, "{count} slabs");
    assert!(
        tops.iter()
            .all(|t| (t - PAVING_M - QUAY_RISE_M).abs() < 0.01)
    );
    let (beside_a_deck, tops) = laid(PAVING_M, Some(2.25));
    assert_eq!(beside_a_deck, count);
    assert!(
        tops.iter()
            .all(|t| (t - 2.25 - QUAY_OVER_DECK_M).abs() < 0.01)
    );
    assert_eq!(laid(-5., None).0, 0);
}

/// [`flat_source_at`] with the shore at x = 0: the sea east of it, a metre deeper every metre.
fn shore_source() -> SettlementSource {
    let mut source = flat_source_at(LAT, LON, -5.);
    let grid = Arc::get_mut(&mut source.grid).unwrap();
    for field in [&mut grid.inner, &mut grid.apron] {
        for (i, h) in field.elevation_m_mut().iter_mut().enumerate() {
            *h = [30_000., 0., -30_000.][i % 3];
        }
    }
    source
}

/// The coloured faces of a survey's chunks, as `(west, east, low, high)`.
fn deck_reach(survey: &Survey) -> (f32, f32, f32, f32) {
    let mut meshes = HashMap::new();
    let mut shore = Builder::default();
    for chunk in survey.chunks.values() {
        for face in &chunk.surfaces {
            face.draw(DVec2::ZERO, &mut meshes, &mut shore);
        }
    }
    let points: Vec<Vec3> = meshes.values().flat_map(|b| b.faces()).flatten().collect();
    let of = |v: fn(&Vec3) -> f32| {
        points
            .iter()
            .map(v)
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), x| {
                (lo.min(x), hi.max(x))
            })
    };
    let ((west, east), (low, high)) = (of(|p| p.x), of(|p| p.y));
    (west, east, low, high)
}

/// Manhattan at the 1974 stop: three Hudson piers hung 50 m off the drawn shore, and Pier A's
/// hall stood in the river beside them.
#[test]
fn piers_and_waterside_halls_join_the_drawn_shore() {
    let source = shore_source();
    let key = key_of(&source);
    // Each 130 m by 20 m, its root 60 m off the shore.
    let outline = |id| mapped(row(id, 60. - EAST_M, 0.), 130., 20.);
    for (layer, form, solids_drawn) in [(Layer::Industry, 15, 0), (Layer::Buildings, 0, 1)] {
        let inputs = Inputs {
            frames: vec![(
                layer,
                frame(vec![Row {
                    form,
                    ..outline(500)
                }]),
            )],
            ..Default::default()
        };
        let mut survey = Survey::default();
        run(&source, key, inputs, &mut survey);
        let (west, east, low, high) = deck_reach(&survey);
        assert!(west < 1. && east > 185., "{layer:?}: {west} to {east}");
        // The deck clears the water, and its sides reach down into it.
        assert!(low < -1. && high >= crate::quays::DECK_M, "{low} to {high}");
        assert!(survey.decks.near(30., -NORTH_M, 5.), "boats keep off it");
        let solids = solids(&survey);
        assert_eq!(solids.len(), solids_drawn, "{layer:?}");
        for hall in solids {
            assert_eq!(hall.ground_m, crate::quays::DECK_M);
            assert!(hall.foundation_m < 0.);
        }
    }
}

/// Ellis Island's halls stood on decks of their own in the harbour, whose terrain has no node on
/// the island.
#[test]
fn a_mapped_hall_stands_on_an_island_the_terrain_leaves_out() {
    let (lat, lon) = (40.6994, -74.041_57);
    let source = flat_source_at(lat, lon, -8.);
    // Its south-west corner `north` metres north of a hall of the island's.
    let hall = |id, north| {
        let mut hall = mapped(row(id, 0., 0.), 10., 10.);
        (hall.lat, hall.lon) = (e7(lat) + lat_units(north), e7(lon) + lon_units(5.));
        hall
    };
    let inputs = Inputs {
        frames: vec![(
            Layer::Buildings,
            frame(vec![hall(500, 5.), hall(501, 200.)]),
        )],
        ..Default::default()
    };
    let mut survey = Survey::default();
    let key = SettlementTileKey { ix: 0, iz: -1 };
    run(&source, key, inputs, &mut survey);
    let mut ground: Vec<f32> = solids(&survey).iter().map(|h| h.ground_m).collect();
    ground.sort_by(f32::total_cmp);
    assert_eq!(ground, [crate::quays::DECK_M, 3.5]);
    assert!(
        survey.decks.near(11., -205., 5.),
        "the harbour's hall is on a quay"
    );
    assert!(
        !survey.decks.near(11., -10., 5.),
        "the island's hall needs none"
    );
}

/// A wharf's walls face out of the deck whichever way its outline runs: single-sided materials
/// hid them, so the deck looked like a plank on the water.
#[test]
fn a_piers_sides_face_out_and_its_deck_faces_up() {
    let source = shore_source();
    let key = key_of(&source);
    let forward = mapped(row(600, 60. - EAST_M, 0.), 60., 20.);
    let mut backward = mapped(row(600, 60. - EAST_M, 0.), 60., 20.);
    backward.polygons[0][0].reverse();
    for mut pier in [forward, backward] {
        pier.form = 15;
        let inputs = Inputs {
            frames: vec![(Layer::Industry, frame(vec![pier]))],
            ..Default::default()
        };
        let mut survey = Survey::default();
        run(&source, key, inputs, &mut survey);
        let mut meshes = HashMap::new();
        for face in survey.chunks.values().flat_map(|c| &c.surfaces) {
            face.draw(DVec2::ZERO, &mut meshes, &mut Builder::default());
        }
        for [a, b, c] in meshes.values().flat_map(|m| m.faces().collect::<Vec<_>>()) {
            let normal = (b - a).cross(c - a).normalize_or_zero();
            let sea_end = [a, b, c].iter().all(|p| (p.x - 120.).abs() < 0.5);
            if sea_end {
                assert!(normal.x > 0.9, "the seaward side faces the land: {normal}");
            } else {
                assert!(normal.y > -0.01, "the deck faces down: {normal}");
            }
        }
    }
}

#[test]
fn invalid_geometry_stops_at_the_frame_boundary() {
    let valid = || mapped(row(1, 0., 0.), 10., 10.);
    let mut missing = valid();
    missing.caps.clear();
    let mut outside = valid();
    outside.caps[0][0][1] = 4;
    let mut short = valid();
    short.polygons[0][0].truncate(2);
    for bad in [missing, outside, short] {
        assert_eq!(
            bad.validate().unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }
    assert!(valid().validate().is_ok());
    assert!(frame(vec![]).rows().unwrap().is_empty());
    let bad = Pack::parse_named(&[1, 0, 0, 0, 1, 0, 0, 0, 0], "broken.ohb")
        .unwrap()
        .0
        .remove(0);
    let source = flat_source_at(LAT, LON, 30.);
    let mut inputs = Inputs {
        frames: vec![
            (Layer::Buildings, frame(vec![valid()])),
            (Layer::Buildings, bad),
        ],
        ..Default::default()
    };
    let mut survey = Survey::default();
    let key = key_of(&source);
    let mut placed = Vec::new();
    while inputs.pending() {
        inputs.step(&source, key, &mut survey, &mut placed);
    }
    assert_eq!(inputs.failures.len(), 1);
    assert_eq!(&*inputs.failures[0].pack, "broken.ohb");
    assert_eq!(inputs.failures[0].index, 0);
    assert!(!survey.ground.is_empty());
}

/// A street detail pack as `tools/bakers/bake_street_detail.py` writes it: one bounded frame whose
/// `MS1` payload holds a way's sides and a signal. The tile reads it before its streets, so the
/// network has the way's sides and the signal when they are projected.
#[test]
fn a_street_detail_frame_feeds_the_tiles_streets() {
    let mut raw = timefly_core::settlement::city::street_detail::FRAME_MAGIC.to_vec();
    raw.extend_from_slice(&1u32.to_le_bytes());
    raw.extend_from_slice(&1u32.to_le_bytes());
    raw.extend_from_slice(&34_080_508u64.to_le_bytes());
    raw.extend_from_slice(&(1u16 | 1 << 2).to_le_bytes());
    let (lat, lon) = (LAT + NORTH_M / 111_320., LON);
    raw.extend_from_slice(&e7(lat).to_le_bytes());
    raw.extend_from_slice(&e7(lon).to_le_bytes());
    raw.extend_from_slice(&[1, 0, 0]);
    let mut body = Vec::new();
    for v in [
        e7(LON) - 1000,
        e7(LAT) - 1000,
        e7(LON) + 1000,
        e7(LAT) + 1000,
    ] {
        body.extend_from_slice(&v.to_le_bytes());
    }
    body.extend_from_slice(&2026f64.to_le_bytes());
    body.extend_from_slice(&2027f64.to_le_bytes());
    body.extend_from_slice(&ruzstd::encoding::compress_to_vec(
        &raw[..],
        ruzstd::encoding::CompressionLevel::Fastest,
    ));
    let mut pack = b"TRD1".to_vec();
    pack.extend_from_slice(&1u32.to_le_bytes());
    pack.extend_from_slice(&(body.len() as u32).to_le_bytes());
    pack.extend_from_slice(&body);
    let frame = Pack::parse_named(&pack, "modern-streets/0.sds").unwrap().0[0].clone();
    assert!(frame.bounds.is_some());
    let source = flat_source_at(LAT, LON, 30.);
    let key = SettlementTileKey { ix: 0, iz: 0 };
    let mut inputs = Inputs {
        frames: vec![(Layer::ModernStreetDetails, frame)],
        ..Default::default()
    };
    let mut survey = Survey::default();
    inputs.step(&source, key, &mut survey, &mut Vec::new());
    assert!(inputs.frames.is_empty() && inputs.failures.is_empty());
    let sides = inputs.roads.street_sides(340_805_082);
    assert_eq!(
        sides.sidewalk(true),
        timefly_core::settlement::city::street_detail::Sidewalk::Yes
    );
    assert_eq!(inputs.roads.street_style().0, 0);
}

/// The boats a comb of six finger piers gets, 100 m south-east of the middle of a flat region.
fn boats_at_a_comb(lat: f64, lon: f64, height: f32) -> Vec<crate::marina::Moored> {
    let mut boats = boats_at(lat, lon, height, true, false);
    boats.sort_by(|a, b| a.at.x.total_cmp(&b.at.x));
    boats
}

/// The boats at a comb of finger piers or a plain dock, with a marina's outline round it or not.
fn boats_at(
    lat: f64,
    lon: f64,
    height: f32,
    fingers: bool,
    outlined: bool,
) -> Vec<crate::marina::Moored> {
    let source = flat_source_at(lat, lon, height);
    let (x, z) = (|m: f64| lon_units(m), |m: f64| lat_units(m));
    let end = 6. * 13.;
    let mut ring = vec![[0, 0], [x(end), 0], [x(end), z(3.)]];
    let mut caps = vec![[0, 1, 2], [0, 2, 27]];
    let count = if fingers { 6 } else { 0 };
    caps[1][2] = 3 + 4 * count as usize;
    for k in (0..count).rev() {
        let at = f64::from(k) * 13. + 6.5;
        let first = ring.len() as u32;
        caps.extend([[0, 1, 2], [0, 2, 3]].map(|t: [u32; 3]| t.map(|i| (first + i) as usize)));
        ring.extend([
            [x(at + 1.), z(3.)],
            [x(at + 1.), z(14.)],
            [x(at - 1.), z(14.)],
            [x(at - 1.), z(3.)],
        ]);
    }
    ring.push([0, z(3.)]);
    let comb = Row {
        lat: e7(lat) - lat_units(100.),
        lon: e7(lon) + lon_units(100.),
        polygons: vec![vec![ring]],
        caps: vec![caps],
        form: 15,
        height: 3.,
        ..row(900, 0., 0.)
    };
    let mut rows = vec![comb];
    if outlined {
        let around = Row {
            lat: e7(lat) - z(140.),
            lon: e7(lon) + x(60.),
            form: MARINA,
            ..row(901, 0., 0.)
        };
        rows.push(mapped(around, 160., 80.));
    }
    let key = SettlementTileKey { ix: 0, iz: 0 };
    let mut survey = Survey::default();
    let mut inputs = Inputs {
        frames: vec![(Layer::ModernPiers, frame(rows))],
        ..Default::default()
    };
    let mut placed = Vec::new();
    while inputs.pending() {
        inputs.step(&source, key, &mut survey, &mut placed);
    }
    let mut moorings = crate::marina::Moorings::default();
    let mut steps = 0;
    while !moorings.step(&source, key, &inputs.docks, &inputs.marinas, &mut survey) {
        steps += 1;
        assert!(steps < 100, "the moorings never finish");
    }
    let boats: Vec<_> = survey
        .chunks
        .values()
        .flat_map(|c| c.boats.iter().copied())
        .collect();
    for boat in &boats {
        assert!(survey.decks.near(boat.at.x.into(), boat.at.z.into(), 0.1));
    }
    boats
}

/// Yachts and sailboats fill a marina's fingers (Hyde Street Harbor's docks lay empty in the San
/// Francisco bug shot of 2026-12-27), afloat on its water.
#[test]
fn a_comb_of_finger_piers_is_full_of_boats() {
    // Far from any mapped marina: the fingers alone make it one.
    let boats = boats_at_a_comb(30.0, -40.0, -5.);
    assert!((7..=12).contains(&boats.len()), "{}", boats.len());
    assert!(boats.iter().all(|b| b.at.y.abs() < 0.01));
    // On dry land the docks aren't drawn, and in Venice they are the water buses' stages.
    assert!(boats_at_a_comb(30.0, -40.0, 5.).is_empty());
    let [lat, lon] = [45.4335, 12.3400];
    let stages = boats_at_a_comb(lat, lon, -5.);
    assert!(stages.len() < boats.len(), "{}", stages.len());
}

/// Harbours outside the surveyed cities come with their marinas' outlines (Tony, 2026-12-27:
/// "Other harbours should also have boats").
#[test]
fn a_plain_dock_has_boats_inside_a_marinas_outline_alone() {
    assert!(boats_at(30.0, -40.0, -5., false, false).is_empty());
    let boats = boats_at(30.0, -40.0, -5., false, true);
    assert!(boats.len() > 10, "{}", boats.len());
}

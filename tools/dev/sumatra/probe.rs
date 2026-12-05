//! Standalone present-day continental pass for the isolated regional experiments.
use std::io::Write;
use timefly_core::{
    deep_time::YearsBp,
    formats::read_tfgrid,
    geo::*,
    hydrology::{climate::*, *},
    surface::timeline::*,
    worldgen::{coarse::*, tiles::TileSet},
};
fn main() {
    let grid = |p: &str| read_tfgrid(&std::fs::read(p).unwrap()).unwrap();
    let mut tiles = TileSet::new();
    tiles
        .set_overview(grid("crates/timefly/assets/data/tiles/overview.tfgrid"))
        .unwrap();
    let args: Vec<_> = std::env::args().collect();
    let g = grid(&args[1]);
    let c = grid(&args[2]);
    let field = SnapshotField::Recent(RecentField::new(&tiles, [&g, &g], 0., &g, false).unwrap());
    let timeline = Timeline::new(
        vec![
            FrameMeta {
                age_myr: 0.,
                source: FrameSource::Ice6g,
                image_slot: 0,
            },
            FrameMeta {
                age_myr: 1.,
                source: FrameSource::PaleoDem {
                    source_rotation_age_myr: 0.,
                },
                image_slot: 1,
            },
        ],
        vec![(0., 0.)],
    )
    .unwrap();
    let (l, mode) = hydro_lattice_for(&timeline, 0., LatticeSizes::default());
    let source = SnapshotSource::new(&field, &tiles, &timeline, 0., mode);
    let j: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string("data/hydrology/climate_table.json").unwrap(),
    )
    .unwrap();
    let f = |k: &str| j[k].as_f64().unwrap() as f32;
    let table = ClimateTable {
        pet_mm: serde_json::from_value(j["pet_mm"].clone()).unwrap(),
        lake_evaporation_mm: serde_json::from_value(j["lake_evaporation_mm"].clone()).unwrap(),
        turc_pike_n: f("turc_pike_n"),
        tropical_turc_pike_n: f("tropical_turc_pike_n"),
        ice_melt_runoff_mm: f("ice_melt_runoff_mm"),
        floodplain_width_channels: f("floodplain_width_channels"),
        biome_climate: BIOME_ORDER.map(|b| {
            let v = &j["biome_climate"][format!("{b:?}")];
            Climate {
                precip_mm: v[0].as_f64().unwrap() as f32,
                temp_c: v[1].as_f64().unwrap() as f32,
            }
        }),
    };
    let climate = BeyerClimate::new(
        [&c, &c],
        0.,
        ZonalClimate {
            table: &table,
            sea_level_anomaly_m: 0.,
        },
    );
    let start = std::time::Instant::now();
    let mut prep = HydroPrep::new(l, YearsBp(0.));
    let mut burn = std::time::Duration::ZERO;
    loop {
        let stage = prep.stage_name();
        let t = std::time::Instant::now();
        let done = prep.step(&source, &climate, &table, 16384);
        if stage == "today_rivers" {
            burn += t.elapsed();
        }
        if done {
            break;
        }
    }
    let h = prep.finish();
    let elapsed = start.elapsed();
    let ns = h.rivers.nodes();
    println!(
        "{} {} {}",
        elapsed.as_secs_f64(),
        burn.as_secs_f64(),
        ns.len()
    );
    let mut out = std::io::BufWriter::new(std::fs::File::create(&args[3]).unwrap());
    let ll = |v| geo_to_latlon(render_to_geo(l.dir(v)));
    if std::env::var_os("TIMEFLY_PROBE_EURASIA").is_some()
        && std::env::var_os("TIMEFLY_TRACE_ROUTES").is_some()
    {
        let spec: std::collections::BTreeMap<String, Vec<(f64, f64)>> =
            serde_json::from_slice(&std::fs::read("tools/dev/eurasia/routes.json").unwrap())
                .unwrap();
        let dir = |(lat, lon)| geo_to_render(latlon_to_geo(lat, lon)).0;
        for (name, pts) in spec {
            let from = dir(pts[0]);
            if let Some(t) = compare::trace_outlet(&h, from, 30., None) {
                let via = pts[1..pts.len() - 1]
                    .iter()
                    .map(|&p| {
                        compare::trace_outlet(&h, from, 30., Some(dir(p)))
                            .unwrap()
                            .via_km
                            .unwrap()
                    })
                    .fold(0.0_f64, f64::max);
                let km = 6371. * t.end_dir.angle_between(dir(*pts.last().unwrap()));
                let water = if name == "Volga" {
                    matches!(t.end, Down::Lake(..))
                } else {
                    matches!(t.end, Down::Ocean(_))
                };
                eprintln!(
                    "{name},{km:.2},{via:.2},{water},{}",
                    water && km <= 150. && via <= 15.
                );
            } else {
                eprintln!("{name},,,false,false");
            }
        }
    }
    let africa = std::env::var_os("TIMEFLY_PROBE_AF").is_some();
    if africa && std::env::var_os("TIMEFLY_TRACE_ROUTES").is_some() {
        // Match the start, waypoint and mouth checks in timefly/src/hydro_check.rs.
        let dir = |(lat, lon)| geo_to_render(latlon_to_geo(lat, lon)).0;
        let deltas: serde_json::Value = serde_json::from_slice(
            &std::fs::read("crates/timefly/tests/fixtures/hydro_reference/delta_mouths.json")
                .unwrap(),
        )
        .unwrap();
        for (name, from, vias, mouth) in [
            (
                "Nile",
                (0.44361111, 33.185),
                vec![(15.6, 32.5), (24.08888889, 32.89972222)],
                (31.5125, 31.82555556),
            ),
            (
                "Congo",
                (-2.95, 25.95),
                vec![(0.51666667, 25.2), (-4.32194444, 15.31194444)],
                (-6.075, 12.45),
            ),
            (
                "Niger",
                (12.63916667, -8.00277778),
                vec![(15.2, -4.1), (16.70695, -2.9853), (7.80194444, 6.74416667)],
                (4.31666667, 6.06666667),
            ),
        ] {
            for via in vias {
                match compare::trace_outlet(&h, dir(from), 30., Some(dir(via))) {
                    Some(t) => {
                        let distance = |at| 6371. * t.end_dir.angle_between(dir(at));
                        let (km, branch) = deltas[name]["mouths"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .map(|m| {
                                (
                                    distance((
                                        m[1][0].as_f64().unwrap(),
                                        m[1][1].as_f64().unwrap(),
                                    )),
                                    m[0].as_str().unwrap(),
                                )
                            })
                            .min_by(|a, b| a.0.total_cmp(&b.0))
                            .unwrap_or((distance(mouth), name));
                        eprintln!(
                            "{name} via {via:?} {:.2} km, {:?}, nearest {branch} {km:.2} km, primary {:.2} km, {} lakes",
                            t.via_km.unwrap(),
                            t.end,
                            distance(mouth),
                            t.lakes
                        );
                    }
                    None => eprintln!("{name} no trace"),
                }
            }
        }
    }
    let south_america = std::env::var_os("TIMEFLY_PROBE_SA").is_some();
    let eurasia = std::env::var_os("TIMEFLY_PROBE_EURASIA").is_some();
    for (i, n) in ns.iter().enumerate() {
        let a = n.node;
        let b = match n.down {
            Down::River(i) => ns[i as usize].node,
            Down::Lake(_, i) | Down::Ocean(i) | Down::Ice(i) | Down::Sink(i) => i,
        };
        let (y, x) = ll(a);
        let in_region = if eurasia {
            true
        } else if africa {
            (-30.0..65.0).contains(&x) && (-42.0..42.0).contains(&y)
        } else if south_america {
            (-100.0..-25.0).contains(&x) && (-61.0..20.0).contains(&y)
        } else {
            (94.0..107.0).contains(&x) && (-7.0..7.0).contains(&y)
        };
        if !in_region {
            continue;
        }
        let (v, u) = ll(b);
        writeln!(
            out,
            "{i} {x:.7} {y:.7} {u:.7} {v:.7} {} {:?}",
            n.discharge_m3s, n.down
        )
        .unwrap();
    }
}

use super::*;
use crate::deep_time::YearsBp;

fn spec(lat: f64, lon: f64, year: i32) -> RegionSpec {
    RegionSpec::new(
        geo_to_render(latlon_to_geo(lat, lon)),
        YearsBp::of_year(year),
        7,
    )
}

/// The Hoover Dam's site: OSM's first Colorado point below it.
const DAM: [f64; 2] = [36.01629, -114.73723];

fn local(spec: &RegionSpec, [lat, lon]: [f64; 2]) -> [f32; 2] {
    let (x, z) = spec
        .frame()
        .basis()
        .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
        .unwrap();
    [x as f32, z as f32]
}

fn ground(records: &[GroundFeature], [x, z]: [f32; 2], land: f32) -> f32 {
    records.iter().fold(land, |h, c| c.height(x, z, h))
}

#[test]
fn the_shipped_gorges_parse() {
    let g = shipped();
    assert!(g.iter().any(|g| g.id == "black-canyon"));
}

#[test]
fn a_bad_table_is_refused() {
    let table = |waters: &str| {
        format!(
            r#"{{"comment": "", "gorges": [{{"id": "g", "name": "", "source": "s", "from": 0,
            "points": [[0, 0, 100, 50], [0, 0.01, 99, 50], [0, 0.02, 98, 50]],
            "waters": [{waters}]}}]}}"#
        )
    };
    assert!(
        parse(&table(
            r#"{"first": 0, "last": 2, "depth_m": 3, "note": "ok"}"#
        ))
        .is_ok()
    );
    // A run past the line, a water with neither (or both) of a level and a depth, one standing
    // below its floor, and two filling the same piece at once are refused.
    for bad in [
        r#"{"first": 0, "last": 3, "depth_m": 3, "note": "long"}"#,
        r#"{"first": 0, "last": 2, "note": "none"}"#,
        r#"{"first": 0, "last": 2, "depth_m": 3, "level_m": 120, "note": "both"}"#,
        r#"{"first": 0, "last": 2, "level_m": 99.5, "note": "low"}"#,
        r#"{"first": 0, "last": 2, "depth_m": 3, "note": "a"},
           {"from": 1900, "first": 1, "last": 2, "level_m": 120, "note": "b"}"#,
    ] {
        assert!(parse(&table(bad)).is_err(), "{bad}");
    }
    // Back to back in time, or on neighbouring pieces, is fine.
    assert!(
        parse(&table(
            r#"{"until": 1900, "first": 0, "last": 2, "depth_m": 3, "note": "a"},
               {"from": 1900, "first": 0, "last": 1, "level_m": 120, "note": "b"},
               {"from": 1900, "first": 1, "last": 2, "depth_m": 3, "note": "c"}"#
        ))
        .is_ok()
    );
}

/// Black Canyon at the dam: before it, the Colorado runs in the canyon at about 196 m; after,
/// Lake Mead stands at 339 m above the dam and Lake Mohave at 195 m below it, in a canyon cut
/// to its floor at 192 m, and the land beside the canyon is left alone.
#[test]
fn black_canyon_holds_the_river_then_the_lakes() {
    let at = |year: i32| {
        let s = spec(DAM[0], DAM[1], year);
        (records(&s), s)
    };
    let (before, s) = at(1929);
    let dam = local(&s, DAM);
    assert!(!before.is_empty());
    // The canyon's floor at the dam, under land the 1' terrain draws at 365 m.
    assert!((ground(&before, dam, 365.) - 192.).abs() < 0.5);
    // 600 m out the land stands as drawn.
    let side = [dam[0] + 600., dam[1]];
    assert_eq!(ground(&before, side, 365.), 365.);
    // The river: about 4 m over the floor, running.
    let (level, flow) = GroundFeature::gorge_water_at(&before, dam[0], dam[1]).unwrap();
    assert!((level - 196.).abs() < 0.5, "{level}");
    assert!(flow[0].hypot(flow[1]) > 1.0, "{flow:?}");

    let (after, s) = at(2026);
    let dam = local(&s, DAM);
    let up = local(&s, [36.0240, -114.7334]);
    let down = local(&s, [36.0089, -114.7431]);
    let (mead, flow) = GroundFeature::gorge_water_at(&after, up[0], up[1]).unwrap();
    assert_eq!((mead, flow), (339., [0., 0.]));
    let (mohave, flow) = GroundFeature::gorge_water_at(&after, down[0], down[1]).unwrap();
    assert_eq!((mohave, flow), (195., [0., 0.]));
    // The same canyon either side of the dam.
    assert!((ground(&after, dam, 365.) - 192.).abs() < 0.5);
    assert!(after.iter().filter(|c| c.is_gorge_water()).count() * 2 == after.len());
}

#[test]
fn a_region_far_from_any_gorge_has_none() {
    // The central Atlantic is beyond the 300 km field of any surveyed land channel.
    assert!(records(&spec(14., -38., 2026)).is_empty());
    // Nor one before the gorge's own date.
    assert!(records(&spec(DAM[0], DAM[1], -20_000)).is_empty());
}

#[test]
fn the_zambezi_backs_up_at_the_surveyed_kariba_crest() {
    // Test the surveyed crest and a point halfway along the reach directly upstream.
    let wall = [-16.522146, 28.761611];
    let upstream = [-16.522644, 28.761202];
    let downstream = [-16.51242, 28.774941];
    let s = spec(wall[0], wall[1], 1929);
    let before = records(&s);
    let dam = local(&s, wall);
    // The floor at the wall, under ground the 1' terrain draws far higher.
    assert!((ground(&before, dam, 520.) - 385.).abs() < 0.5);
    let up = local(&s, upstream);
    let (river, flow) = GroundFeature::gorge_water_at(&before, up[0], up[1]).unwrap();
    assert!((river - 388.05).abs() < 0.5, "{river}");
    assert!(flow[0].hypot(flow[1]) > 0.5, "{flow:?}");

    let s = spec(wall[0], wall[1], 2026);
    let after = records(&s);
    let up = local(&s, upstream);
    let down = local(&s, downstream);
    let (lake, flow) = GroundFeature::gorge_water_at(&after, up[0], up[1]).unwrap();
    assert_eq!((lake, flow), (483.5, [0., 0.]));
    let (river, _) = GroundFeature::gorge_water_at(&after, down[0], down[1]).unwrap();
    assert!((river - 385.).abs() < 0.5, "{river}");
    let far = local(&s, [-16.487835, 28.812115]);
    let (river, _) = GroundFeature::gorge_water_at(&after, far[0], far[1]).unwrap();
    assert_eq!(river, 380.);
}

#[test]
fn crag_lough_has_standing_water_beneath_the_sill() {
    let spec = spec(55.0058, -2.3653, 150);
    let records = records(&spec);
    let lake = local(&spec, [55.005853, -2.365318]);
    assert_eq!(
        GroundFeature::gorge_water_at(&records, lake[0], lake[1]),
        Some((240.53, [0., 0.]))
    );
    assert!((ground(&records, lake, 260.) - 238.8).abs() < 0.01);
    let crag = local(&spec, [55.0050, -2.3669]);
    assert!(GroundFeature::gorge_water_at(&records, crag[0], crag[1]).is_none());
}

#[test]
fn the_blue_nile_continues_round_the_bend_below_the_powerhouses() {
    let point = [11.22022, 35.058846];
    for year in [1991, 2026] {
        let s = spec(point[0], point[1], year);
        let cuts = records(&s);
        let [x, z] = local(&s, point);
        let (level, flow) = GroundFeature::gorge_water_at(&cuts, x, z).unwrap();
        assert!((level - 499.1).abs() < 0.1 && flow != [0., 0.]);
        if year == 2026 {
            let [x, z] = local(&s, [11.22022, 35.0613]);
            assert!(GroundFeature::gorge_water_at(&cuts, x, z).is_none());
        }
    }
}

#[test]
fn the_gardon_flows_below_the_aqueduct_at_roman_and_modern_stops() {
    // Local centre of the largest lower arch. The one-minute terrain draws this
    // point higher than the channel that carried water across the bridge (59 m).
    let arch = [43.9473493, 4.5351468];
    for year in [250, 1526, 2026] {
        let s = spec(arch[0], arch[1], year);
        let cuts = records(&s);
        let [x, z] = local(&s, arch);
        let bed = ground(&cuts, [x, z], 72.);
        let (water, _) = GroundFeature::gorge_water_at(&cuts, x, z).unwrap();
        assert!((18.0..20.0).contains(&water), "{year} water {water}");
        assert!(bed < water && bed > 15., "{year} floor {bed}");
    }
}

#[test]
fn mississippi_runs_east_of_the_gateway_arch() {
    let s = spec(38.62469, -90.18478, 2026);
    let cuts = records(&s);
    let [x, z] = local(&s, [38.62469, -90.180195]);
    let (level, flow) = GroundFeature::gorge_water_at(&cuts, x, z).unwrap();
    assert!((level - 117.8).abs() < 0.1 && flow[1] > 0.);
    assert!(ground(&cuts, [x, z], 135.) < level);
    let [x, z] = local(&s, [38.62469, -90.1840]);
    assert!(GroundFeature::gorge_water_at(&cuts, x, z).is_none());
}

#[test]
fn chambord_moat_dries_and_refills_while_the_cosson_flows() {
    for (year, wet) in [
        (1526, false),
        (1776, true),
        (1929, false),
        (1991, true),
        (2026, true),
    ] {
        let s = spec(47.61623, 1.51725, year);
        let cuts = records(&s);
        let [x, z] = local(&s, [47.616658, 1.516965]);
        assert_eq!(
            GroundFeature::gorge_water_at(&cuts, x, z).is_some(),
            wet,
            "{year}"
        );
        let [x, z] = local(&s, [47.618941, 1.517374]);
        assert_eq!(
            GroundFeature::gorge_water_at(&cuts, x, z).is_some(),
            year >= 1734
        );
        let [x, z] = local(&s, [47.61623, 1.51725]);
        assert!(GroundFeature::gorge_water_at(&cuts, x, z).is_none());
    }
}

#[test]
fn surveyed_city_water_reaches_the_real_banks_and_leaves_the_old_channels_dry() {
    for (real, old, expected) in [
        ([52.51936, 13.378293], [52.516773, 13.377763], 30.79),
        ([38.62469, -90.180195], [38.630792, -90.201349], 117.8),
    ] {
        let s = spec(real[0], real[1], 2026);
        let cuts = records(&s);
        let [x, z] = local(&s, real);
        let (water, _) = GroundFeature::gorge_water_at(&cuts, x, z).unwrap();
        assert!((water - expected).abs() < 0.1);
        assert!(ground(&cuts, [x, z], expected + 10.) < water);
        let [x, z] = local(&s, old);
        assert!(GroundFeature::gorge_water_at(&cuts, x, z).is_none());
        assert_eq!(ground(&cuts, [x, z], expected + 10.), expected + 10.);
    }
}

/// Berlin Cathedral and the Pergamon Museum stood in the Spree (2026-12-23, the owner): the one
/// turned round, the other 40 m west of its place, and the river cutting past both.
#[test]
fn no_landmark_stands_in_a_mapped_city_river() {
    use crate::landmarks::{for_region, table::GroundKind};
    let mut checked = Vec::new();
    for (real, year) in [
        ([52.51936, 13.378293], 1900),
        ([52.51936, 13.378293], 1974),
        ([52.51936, 13.378293], 2026),
        ([38.62469, -90.180195], 2026),
    ] {
        let s = spec(real[0], real[1], year);
        let cuts = records(&s);
        // A bridge, a quay or a boat may stand over the water; a building on its pad may not.
        for site in for_region(&s) {
            if site.ground().0 != GroundKind::Pad {
                continue;
            }
            checked.push(site.entry.id.as_str());
            for (i, j) in (0..=20).flat_map(|i| (0..=20).map(move |j| (i, j))) {
                let part = |n: i32| f64::from(n) / 10.0 - 1.0;
                let p = site.point(part(i) * site.half.x, part(j) * site.half.y);
                let wet = GroundFeature::gorge_water_at(&cuts, p.x as f32, p.y as f32);
                assert!(
                    wet.is_none(),
                    "{} stands in the river in {year}",
                    site.entry.id
                );
            }
        }
    }
    for id in ["berlin-berlin-cathedral", "berlin-pergamon-museum"] {
        assert!(checked.contains(&id), "{id} is checked");
    }
}

#[test]
fn a_river_fills_its_canyon_and_leaves_it_in_its_own_channel() {
    // Manicouagan 2's: 240 m wide on its floor, 3 m deep, walls 480 m wide either side.
    let gorge = shipped().iter().find(|g| g.id == "gdw-95").unwrap();
    let point = |i: usize| [gorge.points[i].lat(), gorge.points[i].lon()];
    let foot = gorge.waters[2].last;
    let s = spec(point(foot)[0], point(foot)[1], 2026);
    let cuts = records(&s);
    let wet_beside = |i: usize, off_m: f32| {
        let ([ax, az], [bx, bz]) = (local(&s, point(i)), local(&s, point(i + 1)));
        let along = (bx - ax).hypot(bz - az);
        let (nx, nz) = ((az - bz) / along, (bx - ax) / along);
        let (x, z) = (0.5 * (ax + bx) + nx * off_m, 0.5 * (az + bz) + nz * off_m);
        GroundFeature::gorge_water_at(&cuts, x, z).is_some()
    };
    let middle = (gorge.waters[2].first + foot) / 2;
    assert!(wet_beside(middle, 0.0) && wet_beside(middle, 400.0));
    assert!(wet_beside(foot - 1, 0.0) && !wet_beside(foot - 1, 200.0));
}

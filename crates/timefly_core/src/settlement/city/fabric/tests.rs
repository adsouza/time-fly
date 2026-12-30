use super::*;
use crate::geo::{geo_to_render, latlon_to_geo};
use crate::settlement::KitId;
use crate::settlement::city::footprint::density_per_ha;

/// A city footprint at London's point, `side` × `side` cells, built where `built` says.
fn footprint(style: Style, side: u32, built: impl Fn(u32, u32) -> u8) -> CityFootprint {
    footprint_at([51.51, -0.12], style, side, built)
}

/// [`footprint`] at `at` (latitude, longitude).
fn footprint_at(
    at: [f64; 2],
    style: Style,
    side: u32,
    built: impl Fn(u32, u32) -> u8,
) -> CityFootprint {
    let centre = geo_to_render(latlon_to_geo(at[0], at[1]));
    let mut cells = Vec::new();
    for j in 0..side {
        for i in 0..side {
            cells.push(built(i, j));
        }
    }
    CityFootprint {
        street_style: Default::default(),
        garden_suburbs: true,
        before_suburbs: Default::default(),
        name: "Test".into(),
        people: 500_000.0,
        people_per_ha: density_per_ha(style),
        style,
        frame: RegionFrame { center: centre }.basis(),
        seed: 7,
        cell_m: CELL_M,
        half: side / 2,
        cells,
        towers: Vec::new(),
        atlas: [None; 2],
    }
}

fn site(style: Style, district: District, seed: u32) -> Site {
    Site {
        origin: SiteOrigin::Fabric(district),
        tier: Tier::Town,
        kit: KitId(0),
        centre: geo_to_render(latlon_to_geo(51.51, -0.12)),
        seed,
        buildings: 0,
        city: false,
        farming: false,
        platform_top_m: None,
        setting: Setting::OPEN,
        style,
        room_m: None,
    }
}

fn full(style: Style) -> District {
    District {
        mask: (1 << 25) - 1,
        core: 128,
        cell_m: CELL_M as f32,
        turn: 0.0,
        per_ha: density_per_ha(style) as f32,
        main: Surface::Cobbles,
        lanes: Surface::Earth,
        temple: None,
        bazaars: 0,
        port: false,
        carthage: false,
        atlas: None,
        play: None,
        hospital: None,
        school: None,
        worship: None,
        station: None,
        water_tower: false,
        homesteads: false,
        compact: false,
        town: None,
    }
}

const STYLES: [Style; 10] = [
    Style::Medieval,
    Style::Wards,
    Style::Medina,
    Style::Tell,
    Style::Hippodamian,
    Style::Castrum,
    Style::Plaza,
    Style::Colonial,
    Style::Modern,
    Style::Lagoon,
];

#[test]
fn a_footprint_is_cut_into_districts_of_its_built_cells() {
    // 10 × 10 cells, the west half built: the two western districts whole, the eastern ones
    // empty.
    let fp = footprint(Style::Medieval, 10, |i, _| u8::from(i < 5) * 200);
    let ds = districts(&fp);
    assert_eq!(ds.len(), 2);
    for (ab, d) in &ds {
        assert_eq!(ab[0], 0);
        assert_eq!(d.mask, (1 << 25) - 1);
        assert_eq!(d.core, 200);
    }
    // Their centres lie 250 m west of the city's centre, 250 m north and south of it.
    for (ab, _) in &ds {
        let (x, z) = fp.frame.dir_to_local(district_centre(&fp, *ab)).unwrap();
        assert!((x + 250.0).abs() < 1e-3, "{x}");
        assert!((z.abs() - 250.0).abs() < 1e-3, "{z}");
        // Near the city's centre its frame and the district's agree.
        assert!(turn_at(&fp, district_centre(&fp, *ab)).unwrap().abs() < 1e-3);
    }
}

#[test]
fn every_style_fills_a_district_with_about_the_houses_its_people_need() {
    for style in STYLES {
        let d = full(style);
        let l = layout(d, &site(style, d, 11));
        let wanted = d.houses_wanted(style);
        let n = l.buildings.len() as f64;
        assert!(n > 100.0, "{style:?}: {n}");
        // Never more than wanted (a church aside); a packed grain may hold fewer slots.
        assert!(n <= 1.06 * wanted + 2.0, "{style:?}: {n} for {wanted}");
        assert!(n >= 0.5 * wanted, "{style:?}: {n} for {wanted}");
        // Every house stands in the district, off its main streets' middle lines.
        let half = d.side_m() / 2.0;
        for b in &l.buildings {
            let [x, z] = b.footprint.centre;
            assert!(x.abs() < half && z.abs() < half, "{style:?}: {x} {z}");
            assert!(b.height_m > 2.0, "{style:?}");
        }
    }
}

#[test]
fn carthage_varies_plots_inside_the_same_streets_in_both_eras() {
    for style in [Style::Hippodamian, Style::Castrum] {
        let mut city = footprint(style, 5, |_, _| 200);
        assert!(districts(&city).iter().all(|(_, d)| !d.carthage));
        city.name = "Carthage".into();
        let d = districts(&city)[0].1;
        assert!(d.carthage);
        let sample = site(style, d, 7);
        let (houses, owners, blocks, _) = grid(d, &sample, 0.);
        let (regular, _, streets, _) = grid(
            District {
                carthage: false,
                ..d
            },
            &sample,
            0.,
        );
        assert_eq!(blocks, streets);
        assert_eq!(houses.len(), regular.len());
        assert_eq!(houses, grid(d, &sample, 0.).0);
        let count = |form| houses.iter().filter(|b| b.form == form).count();
        assert!(count(FORM_HOUSE) > houses.len() / 10);
        assert!(count(FORM_COURTYARD_HOUSE) > houses.len() / 2);
        assert!(houses.iter().any(|b| b.material == MATERIAL_MUD_BRICK));
        for axis in [0, 1] {
            assert!(houses.windows(2).zip(owners.windows(2)).any(|(pair, ids)| {
                ids[0] == ids[1]
                    && (pair[0].footprint.half[axis] - pair[1].footprint.half[axis]).abs() > 1.
            }));
        }
        assert!(houses.iter().any(|b| b.height_m > 9.));
        assert!(houses.iter().any(|b| b.height_m < 5.5));
        for (i, a) in houses.iter().enumerate() {
            let f = a.footprint;
            for b in houses[i + 1..]
                .iter()
                .zip(&owners[i + 1..])
                .take_while(|(_, owner)| **owner == owners[i])
                .map(|(b, _)| b)
            {
                let g = b.footprint;
                assert!(
                    (0..2).any(|axis| (f.centre[axis] - g.centre[axis]).abs()
                        >= f.half[axis] + g.half[axis])
                );
            }
        }
    }
}

#[test]
fn houses_never_overlap() {
    for style in STYLES {
        let d = full(style);
        let l = layout(d, &site(style, d, 3));
        let bs = &l.buildings;
        for (i, a) in bs.iter().enumerate() {
            for b in &bs[i + 1..] {
                let corners_in = |p: &OrientedRect, q: &OrientedRect| {
                    p.corners().iter().any(|c| q.contains(c[0], c[1], -0.05))
                };
                let (pa, pb) = (&a.footprint, &b.footprint);
                assert!(
                    !corners_in(pa, pb) && !corners_in(pb, pa),
                    "{style:?}: {pa:?} {pb:?}"
                );
            }
        }
    }
}

#[test]
fn houses_stand_only_on_built_cells() {
    // Only the district's north-west cell is built.
    let d = District {
        mask: 1,
        ..full(Style::Medieval)
    };
    let l = layout(d, &site(Style::Medieval, d, 5));
    assert!(!l.buildings.is_empty());
    for b in &l.buildings {
        let [x, z] = b.footprint.centre;
        assert!(x < -150.0 && z < -150.0, "{x} {z}");
    }
}

#[test]
fn a_district_turned_to_its_city_turns_its_houses() {
    let style = Style::Wards;
    let flat = full(style);
    let turned = District { turn: 0.3, ..flat };
    let (a, b) = (
        layout(flat, &site(style, flat, 9)),
        layout(turned, &site(style, turned, 9)),
    );
    assert_eq!(a.buildings.len(), b.buildings.len());
    for (p, q) in a.buildings.iter().zip(&b.buildings) {
        assert!((q.footprint.yaw - p.footprint.yaw - 0.3).abs() < 1e-6);
        let [x, z] = p.footprint.centre;
        let (s, c) = f64::from(0.3f32).sin_cos();
        let want = [x * c + z * s, -x * s + z * c];
        assert!((q.footprint.centre[0] - want[0]).abs() < 1e-6);
        assert!((q.footprint.centre[1] - want[1]).abs() < 1e-6);
    }
}

#[test]
fn dense_rooflines_vary_between_blocks_and_within_them() {
    let style = Style::Modern;
    let d = full(style);
    let site = site(style, d, 3);
    let built = layout(d, &site);
    assert_eq!(built, layout(d, &site));

    // Relative standard deviation at both distances. Independent uniform
    // heights gave about 11% for houses and only 3% for whole blocks.
    let spread = |buildings: &[Building]| {
        let mean = buildings.iter().map(|b| b.height_m).sum::<f32>() / buildings.len() as f32;
        let variance = buildings
            .iter()
            .map(|b| (b.height_m / mean - 1.).powi(2))
            .sum::<f32>()
            / buildings.len() as f32;
        variance.sqrt()
    };
    assert!(spread(&built.buildings) > 0.13);
    assert!(spread(&built.masses) > 0.05);
    for block in &built.masses {
        let houses = built.buildings.iter().filter(|b| {
            let [x, z] = b.footprint.centre;
            block.footprint.contains(x, z, 0.)
        });
        let mean = houses.clone().map(|b| b.height_m).sum::<f32>() / houses.count() as f32;
        assert!((mean - block.height_m).abs() < 0.001);
    }
}

#[test]
fn the_core_stands_taller_than_the_edge() {
    let style = Style::Medieval;
    let mean = |core: u8| {
        let d = District {
            core,
            ..full(style)
        };
        let l = layout(d, &site(style, d, 2));
        l.buildings
            .iter()
            .map(|b| f64::from(b.height_m))
            .sum::<f64>()
            / l.buildings.len() as f64
    };
    assert!(mean(255) > 1.3 * mean(1), "{} {}", mean(255), mean(1));
}

/// A lagoon city's blocks are small islands each turned its own way, canals between them,
/// not rows on one grid (Venice at 1526, renders 2026-12-09).
#[test]
fn a_lagoon_citys_blocks_turn_every_way() {
    let style = Style::Lagoon;
    let d = full(style);
    let l = layout(d, &site(style, d, 5));
    let yaws: Vec<f64> = l.masses.iter().map(|m| m.footprint.yaw).collect();
    assert!(yaws.len() > 40, "{} blocks", yaws.len());
    let mean = yaws.iter().sum::<f64>() / yaws.len() as f64;
    let spread = (yaws.iter().map(|y| (y - mean).powi(2)).sum::<f64>() / yaws.len() as f64).sqrt();
    assert!(spread > 0.2, "blocks turn by {spread} rad");
    // The medieval town's blocks keep near the grid.
    let m = layout(
        full(Style::Medieval),
        &site(Style::Medieval, full(Style::Medieval), 5),
    );
    assert!(m.masses.iter().all(|b| b.footprint.yaw.abs() < 0.05));
    // Smaller than the medieval town's.
    let area = |l: &Layout| {
        l.masses
            .iter()
            .map(|b| 4.0 * b.footprint.half[0] * b.footprint.half[1])
            .sum::<f64>()
            / l.masses.len() as f64
    };
    assert!(area(&l) < 0.5 * area(&m), "{} {}", area(&l), area(&m));
}

#[test]
fn the_layout_is_a_pure_function_of_the_site() {
    let d = full(Style::Medina);
    let s = site(Style::Medina, d, 21);
    assert_eq!(layout(d, &s), layout(d, &s));
    assert_ne!(layout(d, &s), layout(d, &site(Style::Medina, d, 22)));
}

#[test]
fn streets_are_laid_by_style_and_year() {
    use Surface::*;
    assert_eq!(surfaces(Style::Medieval, YearCe(1526.0)), (Cobbles, Earth));
    assert_eq!(surfaces(Style::Medieval, YearCe(1776.0)), (Setts, Cobbles));
    assert_eq!(surfaces(Style::Modern, YearCe(1929.0)), (Macadam, Setts));
    assert_eq!(surfaces(Style::Wards, YearCe(1776.0)), (Earth, Earth));
    assert_eq!(surfaces(Style::Medina, YearCe(1776.0)), (Earth, Earth));
    assert_eq!(surfaces(Style::Castrum, YearCe(100.0)), (Stone, Stone));
    assert_eq!(surfaces(Style::Plaza, YearCe(1500.0)), (Plaster, Earth));
    assert_eq!(surfaces(Style::Colonial, YearCe(1700.0)), (Earth, Earth));
    assert_eq!(surfaces(Style::Grid, YearCe(1776.0)), (Earth, Earth));
    assert_eq!(surfaces(Style::Lagoon, YearCe(1526.0)), (Stone, Stone));
    let code = Surface::code(Setts, Cobbles, 11.0);
    assert_eq!((code & 15, code >> 4 & 15, code >> 8), (2, 1, 11));
}

#[test]
fn each_block_box_covers_its_houses_and_none_overlap() {
    for style in STYLES {
        let d = full(style);
        let l = layout(d, &site(style, d, 3));
        assert!(!l.masses.is_empty(), "{style:?}");
        // Far fewer boxes than houses: one per block.
        assert!(l.masses.len() * 4 < l.buildings.len(), "{style:?}");
        // Every house but the church lies inside a box.
        for b in l
            .buildings
            .iter()
            .filter(|b| b.material != MATERIAL_MONUMENT)
        {
            let inside = |m: &Building| {
                b.footprint
                    .corners()
                    .iter()
                    .all(|c| m.footprint.contains(c[0], c[1], 0.01))
            };
            assert!(l.masses.iter().any(inside), "{style:?}: {b:?}");
        }
        // Blocks have streets between them.
        for (i, a) in l.masses.iter().enumerate() {
            for b in &l.masses[i + 1..] {
                let corners_in = |p: &OrientedRect, q: &OrientedRect| {
                    p.corners().iter().any(|c| q.contains(c[0], c[1], -0.05))
                };
                let (pa, pb) = (&a.footprint, &b.footprint);
                assert!(
                    !corners_in(pa, pb) && !corners_in(pb, pa),
                    "{style:?}: {pa:?} {pb:?}"
                );
            }
        }
        // As tall as the houses on average.
        let mean = |bs: &[Building]| bs.iter().map(|b| b.height_m).sum::<f32>() / bs.len() as f32;
        let houses: Vec<Building> = l
            .buildings
            .iter()
            .copied()
            .filter(|b| b.material != MATERIAL_MONUMENT)
            .collect();
        assert!(
            (mean(&l.masses) - mean(&houses)).abs() < 0.25 * mean(&houses),
            "{style:?}"
        );
    }
}

#[test]
fn a_part_built_district_boxes_only_its_built_blocks() {
    let d = District {
        mask: 1,
        ..full(Style::Medieval)
    };
    let l = layout(d, &site(Style::Medieval, d, 5));
    assert!(!l.masses.is_empty());
    for m in &l.masses {
        let [x, z] = m.footprint.centre;
        assert!(x < -100.0 && z < -100.0, "{x} {z}");
    }
}

/// A temple town's city, 30 × 30 cells (3 km) all built, its great temple at `temple` in its
/// frame: each district with its temple, laid out, its houses carried back to the city's frame.
fn ringed_city(temple: [f64; 2]) -> Vec<(District, Layout, [f64; 2])> {
    let fp = footprint(Style::TempleTown, 30, |_, _| 200);
    districts(&fp)
        .into_iter()
        .map(|(ab, d)| {
            let d = District {
                temple: Some(temple_from(&fp, ab, temple)),
                ..d
            };
            let l = layout(d, &site(Style::TempleTown, d, 9));
            let (x, z) = fp.frame.dir_to_local(district_centre(&fp, ab)).unwrap();
            (d, l, [x, z])
        })
        .collect()
}

#[test]
fn a_temple_citys_houses_ring_its_temple() {
    use super::temple_town::{
        AXIAL_STREET_M, CAR_STREET_M, CITY_COURT_HALF_M, CITY_SANCTUM_HALF_M, city_band,
    };
    let temple = [130.0, -220.0];
    let city = ringed_city(temple);
    // One district holds the temple: its sanctum first, at the temple, its gateway second, on
    // the east axis inside the court.
    let holders: Vec<_> = city.iter().filter(|(d, ..)| d.holds_temple()).collect();
    assert_eq!(holders.len(), 1);
    let (_, l, at) = holders[0];
    let rel = |b: &Building| {
        [
            b.footprint.centre[0] + at[0] - temple[0],
            b.footprint.centre[1] + at[1] - temple[1],
        ]
    };
    let sanctum = &l.buildings[0];
    assert_eq!(sanctum.form, FORM_STEPPED);
    assert_eq!(sanctum.footprint.half, [CITY_SANCTUM_HALF_M; 2]);
    let [sx, sz] = rel(sanctum);
    assert!(sx.abs() < 0.01 && sz.abs() < 0.01, "{sx} {sz}");
    let [gx, gz] = rel(&l.buildings[1]);
    assert!(
        gx > 90.0 && gx < CITY_COURT_HALF_M && gz.abs() < 0.01,
        "{gx} {gz}"
    );
    // Every other district raises no landmark.
    for (d, l, _) in &city {
        if !d.holds_temple() {
            assert!(l.buildings.iter().all(|b| b.material != MATERIAL_MONUMENT));
        }
    }
    // The houses, in the temple's axes.
    let mut houses: Vec<Building> = Vec::new();
    for (_, l, at) in &city {
        for b in l
            .buildings
            .iter()
            .filter(|b| b.material != MATERIAL_MONUMENT)
        {
            let mut b = *b;
            b.footprint.centre = [
                b.footprint.centre[0] + at[0] - temple[0],
                b.footprint.centre[1] + at[1] - temple[1],
            ];
            houses.push(b);
        }
    }
    assert!(houses.len() > 2000, "{}", houses.len());
    let mut bands = std::collections::BTreeSet::new();
    for b in &houses {
        let corners = b.footprint.corners();
        // None in the court or on its first car street.
        let ring = |c: &[f64; 2]| c[0].abs().max(c[1].abs());
        assert!(
            corners
                .iter()
                .all(|c| ring(c) > CITY_COURT_HALF_M + CAR_STREET_M - 0.01),
            "{b:?}"
        );
        // None across an axial street.
        for axis in 0..2 {
            assert!(
                corners
                    .iter()
                    .all(|c| c[axis].abs() >= AXIAL_STREET_M / 2.0 - 0.01),
                "{b:?}"
            );
        }
        // Each in one band, square to the compass.
        let r = ring(&b.footprint.centre);
        let k = (0..100)
            .find(|&k| {
                let [a, o] = city_band(k);
                a - 0.01 <= r && r <= o + 0.01
            })
            .unwrap_or_else(|| panic!("{b:?} in no band at {r}"));
        bands.insert(k);
        let turn = b.footprint.yaw.rem_euclid(std::f64::consts::FRAC_PI_2);
        assert!(
            turn < 1e-9 || std::f64::consts::FRAC_PI_2 - turn < 1e-9,
            "{b:?}"
        );
    }
    assert!(bands.len() >= 10, "{bands:?}");
    // No two houses overlap, across the districts' edges too (by a grid of 50 m buckets).
    let mut grid: std::collections::HashMap<(i64, i64), Vec<usize>> = Default::default();
    for (i, b) in houses.iter().enumerate() {
        let [x, z] = b.footprint.centre;
        grid.entry(((x / 50.0).floor() as i64, (z / 50.0).floor() as i64))
            .or_default()
            .push(i);
    }
    let corners_in = |p: &OrientedRect, q: &OrientedRect| {
        p.corners().iter().any(|c| q.contains(c[0], c[1], -0.05))
    };
    for (i, a) in houses.iter().enumerate() {
        let [x, z] = a.footprint.centre;
        let (gx, gz) = ((x / 50.0).floor() as i64, (z / 50.0).floor() as i64);
        for dx in -1..=1 {
            for dz in -1..=1 {
                for &j in grid.get(&(gx + dx, gz + dz)).into_iter().flatten() {
                    if j <= i {
                        continue;
                    }
                    let (pa, pb) = (&a.footprint, &houses[j].footprint);
                    assert!(!corners_in(pa, pb) && !corners_in(pb, pa), "{pa:?} {pb:?}");
                }
            }
        }
    }
}

#[test]
fn a_ringed_citys_districts_keep_their_people_and_box_their_blocks() {
    for (d, l, _) in ringed_city([0.0, 0.0]) {
        let houses: Vec<&Building> = l
            .buildings
            .iter()
            .filter(|b| b.material != MATERIAL_MONUMENT)
            .collect();
        let wanted = d.houses_wanted(Style::TempleTown);
        assert!(
            houses.len() as f64 <= 1.06 * wanted + 2.0,
            "{} {wanted}",
            houses.len()
        );
        // A district wholly in the rings fills to about its people's need.
        if !d.holds_temple() {
            assert!(
                houses.len() as f64 >= 0.5 * wanted,
                "{} {wanted}",
                houses.len()
            );
        }
        for b in houses {
            assert!(
                l.masses.iter().any(|m| b
                    .footprint
                    .corners()
                    .iter()
                    .all(|c| m.footprint.contains(c[0], c[1], 0.01))),
                "{b:?}"
            );
        }
    }
}

#[test]
fn a_ringed_city_turned_to_its_district_turns_its_rings() {
    let fp = footprint(Style::TempleTown, 10, |_, _| 200);
    let (ab, d) = districts(&fp)[0];
    let flat = District {
        temple: Some(temple_from(&fp, ab, [0.0, 0.0])),
        ..d
    };
    let turned = District { turn: 0.3, ..flat };
    let a = layout(flat, &site(Style::TempleTown, flat, 4));
    let b = layout(turned, &site(Style::TempleTown, turned, 4));
    assert_eq!(a.buildings.len(), b.buildings.len());
    let (s, c) = f64::from(0.3f32).sin_cos();
    for (p, q) in a.buildings.iter().zip(&b.buildings) {
        let [u, v] = p.footprint.centre;
        let [x, z] = q.footprint.centre;
        assert!((x - (u * c + v * s)).abs() < 1e-6 && (z - (-u * s + v * c)).abs() < 1e-6);
        assert!((q.footprint.yaw - p.footprint.yaw - 0.3).abs() < 1e-6);
    }
}

#[test]
fn the_ringed_cities_are_recorded_and_their_temples_near_them() {
    use super::temple_town::CITY_TEMPLES;
    let cities = crate::settlement::recorded::shipped_cities();
    for (name, [lat, lon]) in CITY_TEMPLES {
        let city = cities
            .iter()
            .find(|c| c.name == name)
            .unwrap_or_else(|| panic!("{name} is not a recorded city"));
        // Within 3 km of its recorded point (Kumbakonam's lies 2.2 km east of the old town).
        let km_lat = (lat - city.lat_deg) * 111.0;
        let km_lon = (lon - city.lon_deg) * 111.0 * lat.to_radians().cos();
        assert!(km_lat.hypot(km_lon) < 3.0, "{name}: {km_lat} {km_lon}");
    }
}

/// A ringed city's field holds one square for its rings, centred on its temple and turned to
/// the city's axes, out over all its districts: every house its districts lay, carried to the
/// region and read in the square's axes, stands in one of the rings' blocks, so the paint that
/// lays the rings from the square (`terrain.wesl` `ring_cell`) leaves its streets where the
/// houses leave them.
#[test]
fn a_ringed_citys_field_squares_its_rings_on_its_temple() {
    use super::temple_town::city_ring_blocks;
    use crate::settlement::field::{SettlementField, SiteCarry};
    let fp = footprint(Style::TempleTown, 30, |_, _| 200);
    let temple = [130.0, -220.0];
    // A region centred off the city, so its frame turns against the city's.
    let basis = RegionFrame {
        center: fp.frame.local_to_dir(6_000.0, -4_000.0),
    }
    .basis();
    let sites: Vec<(Site, Layout)> = districts(&fp)
        .into_iter()
        .map(|(ab, d)| {
            let centre = district_centre(&fp, ab);
            let d = District {
                turn: turn_at(&fp, centre).unwrap(),
                temple: Some(temple_from(&fp, ab, temple)),
                ..d
            };
            let s = Site {
                centre,
                ..site(Style::TempleTown, d, 9)
            };
            (s, layout(d, &s))
        })
        .collect();
    let field = SettlementField::new(&basis, &sites);
    assert_eq!(field.rings().len(), 1);
    let ring = field.rings()[0];
    let (tx, tz) = basis
        .dir_to_local(fp.frame.local_to_dir(temple[0], temple[1]))
        .unwrap();
    assert!(
        (ring.centre[0] - tx).hypot(ring.centre[1] - tz) < 0.5,
        "{:?} {tx} {tz}",
        ring.centre
    );
    let blocks = city_ring_blocks(0.0, 3_000.0);
    let mut houses = 0;
    for (s, l) in &sites {
        let carry = SiteCarry::new(&basis, s).unwrap();
        for b in l
            .buildings
            .iter()
            .filter(|b| b.material != MATERIAL_MONUMENT)
        {
            let (x, z) = carry.point(&basis, b.footprint.centre).unwrap();
            let [u, v] = ring.to_local(x, z);
            assert!(
                u.abs() <= ring.half[0] && v.abs() <= ring.half[1],
                "a house outside the square: {u} {v}"
            );
            let inside = blocks.iter().any(|k| {
                let (lo, hi) = k.bounds();
                u > lo[0] - 0.5 && u < hi[0] + 0.5 && v > lo[1] - 0.5 && v < hi[1] + 0.5
            });
            assert!(inside, "a house off the rings' blocks: {u} {v}");
            houses += 1;
        }
    }
    assert!(houses > 1_000, "{houses}");
}

/// Vijayanagar's districts, all four bazaar streets laid out, each with its site at its own
/// centre.
fn vijayanagar() -> Vec<(Site, Layout)> {
    let fp = CityFootprint {
        street_style: Default::default(),
        garden_suburbs: true,
        before_suburbs: Default::default(),
        name: "Vijayanagar".into(),
        ..footprint_at([15.335, 76.462], Style::TempleTown, 50, |_, _| 200)
    };
    districts(&fp)
        .into_iter()
        .map(|(ab, d)| {
            let centre = district_centre(&fp, ab);
            let d = District {
                turn: turn_at(&fp, centre).unwrap(),
                bazaars: 0b1111,
                ..d
            };
            let s = Site {
                centre,
                ..site(Style::TempleTown, d, 3)
            };
            (s, layout(d, &s))
        })
        .collect()
}

/// Vijayanagar's bazaar streets: each temple's shrine and gateway raised once, by the district
/// on whose ground the shrine stands, first in its layout; every pavilion of both colonnades
/// raised once, facing its street; and no house on a street, under or beside a colonnade, or
/// in a temple's court, the rest of the city still built up.
#[test]
fn vijayanagars_bazaar_streets_are_lined_with_colonnades_and_kept_clear() {
    use super::temple_town::{BAZAAR_STREETS, COLONNADE_M, colonnades};
    let city = vijayanagar();
    let mut temples = 0;
    let mut pavilions = [0usize; 4];
    let mut houses = 0;
    for (s, l) in &city {
        let SiteOrigin::Fabric(d) = s.origin else {
            unreachable!()
        };
        let streets = site_bazaars(d, s);
        assert_eq!(streets.len(), 4);
        let held = temples_held(d, s);
        // The temples first: shrine, gateway, for each held.
        for (k, b) in l.buildings.iter().enumerate() {
            let temple_part = b.form == FORM_STEPPED && b.material == MATERIAL_MONUMENT;
            assert_eq!(temple_part, k < 2 * held, "building {k} of {held} temples");
        }
        for pair in l.buildings[..2 * held].chunks(2) {
            let street = streets
                .iter()
                .find(|b| {
                    let [x, z] = pair[0].footprint.centre;
                    (x - b.sanctum[0]).hypot(z - b.sanctum[1]) < 0.01
                })
                .expect("a shrine on its temple's point");
            let [x, z] = pair[1].footprint.centre;
            assert!((x - street.gate[0]).hypot(z - street.gate[1]) < 0.01);
        }
        temples += held;
        for b in &l.buildings[2 * held..] {
            let p = b.footprint.centre;
            if b.material == MATERIAL_MONUMENT {
                assert_eq!(b.form, FORM_HOUSE);
                // A pavilion: beside one street, along it.
                let (k, street) = streets
                    .iter()
                    .enumerate()
                    .find(|(_, st)| {
                        let [along, across] = st.along_across(p);
                        (0.0..=st.length_m).contains(&along)
                            && (across.abs() - (st.width_m + COLONNADE_M[1]) / 2.0).abs() < 0.01
                    })
                    .expect("a pavilion beside its street");
                let yaw = (-street.way[1]).atan2(street.way[0]);
                assert!((b.footprint.yaw - yaw).abs() < 1e-9);
                pavilions[k] += 1;
            } else {
                assert!(
                    streets.iter().all(|st| !st.keeps_clear(p)),
                    "a house in a bazaar street or a temple court at {p:?}"
                );
                houses += 1;
            }
        }
    }
    assert_eq!(temples, 4);
    for (k, b) in BAZAAR_STREETS.iter().enumerate() {
        assert_eq!(
            pavilions[k],
            colonnades(b.length_m, b.width_m).1.len(),
            "{}",
            b.temple
        );
    }
    assert!(houses > 5_000, "{houses}");
}

/// A bazaar street's pavilions: two rows facing each other across the open street, the first
/// [`COLONNADE_START_M`] from the gate, the last ending by the street's end, neighbours
/// [`COLONNADE_GAP_M`] apart, each about [`COLONNADE_M`] long.
#[test]
fn a_bazaar_streets_colonnades_face_each_other_and_keep_their_gaps() {
    use super::temple_town::{
        BAZAAR_STREETS, COLONNADE_GAP_M, COLONNADE_M, COLONNADE_START_M, colonnades,
    };
    for b in BAZAAR_STREETS {
        let (len, rows) = colonnades(b.length_m, b.width_m);
        assert!(
            (COLONNADE_M[0]..2.0 * COLONNADE_M[0]).contains(&len),
            "{len}"
        );
        let side = |sign: f64| {
            let mut a: Vec<f64> = rows
                .iter()
                .filter(|p| p[1] * sign > 0.0)
                .map(|p| p[0])
                .collect();
            a.sort_by(f64::total_cmp);
            a
        };
        let (left, right) = (side(-1.0), side(1.0));
        assert_eq!(left, right, "{}", b.temple);
        assert!((left[0] - len / 2.0 - COLONNADE_START_M).abs() < 1e-9);
        assert!(left.last().unwrap() + len / 2.0 <= b.length_m + 1e-9);
        for w in left.windows(2) {
            assert!((w[1] - w[0] - len - COLONNADE_GAP_M).abs() < 1e-9);
        }
        for p in &rows {
            assert!((p[1].abs() - (b.width_m + COLONNADE_M[1]) / 2.0).abs() < 1e-9);
        }
    }
}

/// The bazaar streets are recorded cities' and dated: their temples near the city's point,
/// each gateway in front of its shrine, the street running away from the shrine; laid out by
/// their dates.
#[test]
fn vijayanagars_bazaar_streets_are_recorded_and_dated() {
    use super::temple_town::{BAZAAR_STREETS, city_bazaars};
    let cities = crate::settlement::recorded::shipped_cities();
    let km = |a: [f64; 2], b: [f64; 2]| {
        let dn = (b[0] - a[0]) * 111.0;
        let de = (b[1] - a[1]) * 111.0 * a[0].to_radians().cos();
        (de, dn)
    };
    for b in BAZAAR_STREETS {
        let city = cities
            .iter()
            .find(|c| c.name == b.city)
            .unwrap_or_else(|| panic!("{} is not a recorded city", b.city));
        let (de, dn) = km([city.lat_deg, city.lon_deg], b.sanctum);
        assert!(de.hypot(dn) < 3.0, "{}: {de} {dn}", b.temple);
        // The gate within 150 m of the shrine, the street leading away from it.
        let (ge, gn) = km(b.sanctum, b.gate);
        assert!(ge.hypot(gn) < 0.15, "{}", b.temple);
        let (s, c) = b.bearing_deg.to_radians().sin_cos();
        assert!(
            ge * s + gn * c > 0.0,
            "{} runs back over its temple",
            b.temple
        );
    }
    assert_eq!(city_bazaars("Vijayanagar", YearCe(1400.0)), 0b0001);
    assert_eq!(city_bazaars("Vijayanagar", YearCe(1526.0)), 0b1011);
    assert_eq!(city_bazaars("Vijayanagar", YearCe(1560.0)), 0b1111);
    assert_eq!(city_bazaars("Madurai", YearCe(1560.0)), 0);
}

/// Vijayanagar's field holds one rect for each bazaar street, from its gateway to its end and
/// turned along it, however many districts the street crosses: every pavilion its districts
/// raise, carried to the region and read in the rect's axes, lies in a colonnade's band beside
/// the open street the paint finds from the rect alone (`terrain.wesl` `bazaar_cell`), and its
/// gateway at the rect's start.
#[test]
fn vijayanagars_field_holds_a_rect_for_each_bazaar_street() {
    use super::temple_town::{BAZAAR_CLEAR_M, BAZAAR_STREETS, COLONNADE_M, colonnades};
    use crate::settlement::field::{SettlementField, SiteCarry};
    let city = vijayanagar();
    let basis = RegionFrame {
        center: geo_to_render(latlon_to_geo(15.30, 76.50)),
    }
    .basis();
    let field = SettlementField::new(&basis, &city);
    let rects = field.bazaars();
    assert_eq!(rects.len(), BAZAAR_STREETS.len());
    let mut pavilions = vec![0usize; rects.len()];
    for (s, l) in &city {
        let carry = SiteCarry::new(&basis, s).unwrap();
        for b in l
            .buildings
            .iter()
            .filter(|b| b.material == MATERIAL_MONUMENT && b.form == FORM_HOUSE)
        {
            let (x, z) = carry.point(&basis, b.footprint.centre).unwrap();
            let k = rects
                .iter()
                .position(|r| r.contains(x, z, 0.0))
                .expect("a pavilion in its street's rect");
            let r = rects[k];
            let [u, v] = r.to_local(x, z);
            let half_open = r.half[1] - COLONNADE_M[1] - BAZAAR_CLEAR_M;
            assert!(
                (v.abs() - half_open - COLONNADE_M[1] / 2.0).abs() < 0.2,
                "pavilion {v} from the street's middle"
            );
            assert!(u > -r.half[0] && u < r.half[0]);
            pavilions[k] += 1;
        }
    }
    // Each rect holds all its street's pavilions, and its length and width are the street's.
    for (k, r) in rects.iter().enumerate() {
        let street = BAZAAR_STREETS
            .iter()
            .find(|b| (b.length_m - 2.0 * r.half[0]).abs() < 0.01)
            .expect("a street as long as the rect");
        let width = 2.0 * (r.half[1] - COLONNADE_M[1] - BAZAAR_CLEAR_M);
        assert!((width - street.width_m).abs() < 1e-9, "{}", street.temple);
        assert_eq!(
            pavilions[k],
            colonnades(street.length_m, street.width_m).1.len(),
            "{}",
            street.temple
        );
    }
}

#[test]
fn suburban_plans_are_post_war_and_preserve_dense_centres_and_special_plans() {
    let dense = District {
        core: 255,
        ..full(Style::Metro)
    };
    assert!(!dense.suburban(Style::Metro, YearCe(2026.), 300.));
    assert!(!dense.suburban(Style::Metro, YearCe(2026.), 4000.));
    let outer = District {
        core: 190,
        ..full(Style::Metro)
    };
    assert!(!outer.suburban(Style::Metro, YearCe(2026.), 300.));
    assert!(outer.suburban(Style::Metro, YearCe(2026.), 4000.));
    assert!(full(Style::Grid).suburban(Style::Grid, YearCe(2026.), 900.));
    for style in [Style::Lagoon, Style::TempleTown, Style::Medina] {
        assert!(!outer.suburban(style, YearCe(2026.), 4000.));
    }
    for year in [1900., 1929., 1949., 2027.] {
        assert!(!outer.suburban(Style::Metro, YearCe(year), 4000.));
    }
    // The 1991 stop's car suburbs, as the Present's.
    assert!(outer.suburban(Style::Metro, YearCe(1991.), 4000.));
    // Karachi's outskirts are as crowded as its centre (GHS-POP: 462 a hectare).
    let karachi = District {
        per_ha: 462.0,
        ..full(Style::Metro)
    };
    assert!(!karachi.suburban(Style::Metro, YearCe(2026.), 4000.));
    let new_york = District {
        per_ha: 103.0,
        ..full(Style::Metro)
    };
    assert!(new_york.suburban(Style::Metro, YearCe(2026.), 4000.));
}

#[test]
fn brownstones_follow_neighbourhoods_and_construction_eras() {
    use crate::settlement::architecture::brownstone_share;
    for (lat, lon) in [
        (40.667, -73.981),
        (40.684, -73.943),
        (40.747, -73.947),
        (40.705, -73.907),
        (40.806, -73.947),
        (40.722, -74.046),
        (42.342, -71.074),
        (42.653, -73.764),
        (39.948, -75.174),
        // Baltimore: Fells Point, Bolton Hill, Canton and Highlandtown.
        (39.283, -76.593),
        (39.307, -76.626),
        (39.282, -76.576),
        (39.286, -76.566),
    ] {
        assert!(brownstone_share(lat, lon, YearCe(2026.)) >= 0.3);
        assert_eq!(brownstone_share(lat, lon, YearCe(1830.)), 0.);
    }
    assert_eq!(brownstone_share(40.747, -73.947, YearCe(1860.)), 0.);
    for (lat, lon) in [
        (40.71, -73.76),
        (41.88, -87.63),
        (42., -73.),
        (51.51, -0.12),
    ] {
        assert_eq!(brownstone_share(lat, lon, YearCe(2026.)), 0.);
    }
}

#[test]
fn brownstone_blocks_face_out_and_keep_their_distant_mass() {
    use crate::{
        deep_time::YearsBp,
        settlement::architecture::{Design, regional_layout},
    };
    let mut d = full(Style::Modern);
    // Crowded enough to keep every house, short of a dense district's walk-ups (Brooklyn is
    // about 103 a hectare).
    d.per_ha = DENSE_MIN_PER_HA - 1.;
    let mut s = site(Style::Modern, d, 3);
    s.centre = geo_to_render(latlon_to_geo(40.667, -73.981));
    // Before their day the plots are the grid's own (`variety` picks what stands on each).
    let plots = |l: Layout| l.buildings.iter().map(|b| b.footprint).collect::<Vec<_>>();
    let before = regional_layout(&s, YearsBp::of_year(1800));
    assert!(
        before
            .buildings
            .iter()
            .all(|b| b.form != Design::Brownstone.form())
    );
    assert_eq!(plots(before), plots(layout(d, &s)));
    let built = regional_layout(&s, YearsBp::of_year(1900));
    let mut count = 0;
    for b in &built.buildings {
        if b.form != Design::Brownstone.form() {
            continue;
        }
        count += 1;
        let f = &b.footprint;
        let mass = built
            .masses
            .iter()
            .find(|m| m.footprint.contains(f.centre[0], f.centre[1], 0.))
            .unwrap();
        let [_, towards_centre] = f.to_local(mass.footprint.centre[0], mass.footprint.centre[1]);
        assert!(towards_centre < 0.);
        assert_eq!(mass.form, Design::Brownstone.form());
        assert!((mass.height_m - b.height_m).abs() < 0.001);
        assert!(
            f.corners()
                .iter()
                .all(|&[x, z]| mass.footprint.contains(x, z, 0.01))
        );
    }
    assert!(count > built.buildings.len() / 2);
}

#[test]
fn atlas_block_area_and_grid_share_affect_the_generated_streets() {
    let style = Style::Grid;
    let mut d = full(style);
    let s = site(style, d, 42);
    assert_eq!(district_grain(d, &s), grain(style));
    d.atlas = Some(BlockSurvey {
        hectares: 4.,
        grid_percent: 100,
    });
    let regular = district_grain(d, &s);
    assert!((regular.block_m[0] * regular.block_m[1] - 40_000.).abs() < 0.01);
    assert_eq!((regular.block_turn, regular.block_shift_m), (0., 0.));
    let large = grid(d, &s, 0.).2;
    d.atlas = Some(BlockSurvey {
        hectares: 1.,
        grid_percent: 0,
    });
    let irregular = district_grain(d, &s);
    assert!(irregular.block_turn > 0. && irregular.block_shift_m > 0.);
    let small = grid(d, &s, 0.).2;
    assert!(small.len() > large.len());
    assert_eq!(small, grid(d, &s, 0.).2);
}

/// A district with a playground keeps its houses off the park, which lies in one of its blocks
/// on built ground, mostly with its full lawn; one without has none.
#[test]
fn a_districts_playground_park_keeps_its_houses_off() {
    use crate::settlement::city::playgrounds::{Era, PARK_CLEAR_M, overlaps};
    let mut parks = 0;
    let mut tried = 0;
    for style in [
        Style::Medieval,
        Style::Modern,
        Style::Colonial,
        Style::Medina,
        Style::Wards,
    ] {
        for seed in 0..12 {
            let era = if seed % 2 == 0 {
                Era::Timber
            } else {
                Era::Painted
            };
            let d = District {
                play: Some(era),
                ..full(style)
            };
            tried += 1;
            let l = layout(d, &site(style, d, 100 + seed));
            let Some(p) = l.playgrounds.first() else {
                continue;
            };
            parks += 1;
            assert_eq!(l.playgrounds.len(), 1);
            assert_eq!(p.era, era);
            let pad = p.pad();
            assert!(pad.half[0].max(pad.half[1]) * 2.0 >= era.pad_m()[0] - 1e-9);
            let half = d.side_m() / 2.0;
            assert!(
                p.park
                    .corners()
                    .iter()
                    .all(|c| c[0].abs() < half && c[1].abs() < half)
            );
            for b in &l.buildings {
                assert!(
                    !overlaps(&p.park, &b.footprint, PARK_CLEAR_M - 0.05),
                    "{style:?} {seed}: a house in the park"
                );
            }
            // Its own houses still stand round it.
            assert!(l.buildings.len() > 50, "{style:?} {seed}");
        }
        let none = layout(full(style), &site(style, full(style), 100));
        assert!(none.playgrounds.is_empty());
    }
    // The seed's block is too small only now and then.
    assert!(parks * 10 >= tried * 7, "{parks} of {tried}");
}

/// The recorded cities' districts host playgrounds from 1929 on, at about the share of their
/// era, and none before.
#[test]
fn districts_host_playgrounds_by_their_year() {
    use crate::settlement::city::playgrounds::{Era, hosts};
    let fp = footprint(Style::Modern, 40, |_, _| 200);
    let n = districts(&fp).len();
    let hosted = |year: f64| {
        districts(&fp)
            .iter()
            .enumerate()
            .filter_map(|(k, _)| hosts(Style::Modern, YearCe(year), 31 * k as u32 + 5))
            .collect::<Vec<_>>()
    };
    assert!(hosted(1857.0).is_empty());
    let early = hosted(1929.0);
    assert!(early.iter().all(|&e| e == Era::Timber));
    let late = hosted(1991.0);
    assert!(late.iter().all(|&e| e == Era::Painted));
    assert!(
        early.len() * 2 < late.len(),
        "{} {} of {n}",
        early.len(),
        late.len()
    );
}

/// Karachi's districts (GHS-POP: 462 a hectare in 2020) pack painted walk-ups under flat roofs
/// on small blocks, where a thinner metro keeps its long terraces of brick (Tony's Karachi
/// shots, 2026-12-14: long dark slabs at 1991).
#[test]
fn dense_districts_pack_painted_walk_ups_on_small_blocks() {
    let karachi = District {
        per_ha: 462.0,
        ..full(Style::Metro)
    };
    assert!(karachi.dense(Style::Metro) && karachi.dense(Style::Modern));
    let thin = District {
        per_ha: 199.0,
        ..full(Style::Metro)
    };
    assert!(!thin.dense(Style::Metro));
    // The old cities' own grains stay theirs, however crowded.
    for style in [Style::Medina, Style::Wards, Style::TempleTown, Style::Grid] {
        assert!(!karachi.dense(style), "{style:?}");
    }
    let dense = layout(karachi, &site(Style::Metro, karachi, 3));
    let terraces = layout(thin, &site(Style::Metro, thin, 3));
    assert!(dense.buildings.len() > 500, "{}", dense.buildings.len());
    // Flat-roofed walk-ups in the family's two paints.
    assert!(dense.buildings.iter().all(|b| b.form == FORM_HOUSE));
    let painted = dense
        .buildings
        .iter()
        .filter(|b| b.material == MATERIAL_MUD_BRICK)
        .count() as f64
        / dense.buildings.len() as f64;
    assert!((0.25..0.65).contains(&painted), "{painted}");
    // Their heights wander from two storeys to five or more.
    let heights: Vec<f32> = dense.buildings.iter().map(|b| b.height_m).collect();
    let (lo, hi) = heights
        .iter()
        .fold((f32::MAX, f32::MIN), |(lo, hi), &h| (lo.min(h), hi.max(h)));
    assert!(lo < 9.0 && hi > 15.0, "{lo}..{hi}");
    // The far boxes are the small blocks, not the terraces' long slabs.
    let longest = |l: &Layout| {
        l.masses
            .iter()
            .map(|m| 2.0 * m.footprint.half[0].max(m.footprint.half[1]))
            .fold(0.0, f64::max)
    };
    assert!(longest(&dense) < 95.0, "{}", longest(&dense));
    // Seen from past a kilometre, where only the boxes stand, the blocks keep their two paints
    // and step up and down (Tony's Karachi shots are from 1,250 m up).
    let boxes_painted = dense
        .masses
        .iter()
        .filter(|m| m.material == MATERIAL_MUD_BRICK)
        .count() as f64
        / dense.masses.len() as f64;
    assert!((0.2..0.7).contains(&boxes_painted), "{boxes_painted}");
    let (low, high) = dense
        .masses
        .iter()
        .fold((f32::MAX, f32::MIN), |(lo, hi), m| {
            (lo.min(m.height_m), hi.max(m.height_m))
        });
    assert!(high > 1.6 * low, "{low}..{high}");
    assert!(
        terraces
            .masses
            .iter()
            .all(|m| m.material == MATERIAL_BAKED_BRICK)
    );
    assert!(longest(&terraces) > 110.0, "{}", longest(&terraces));
}

/// A central district with a square gives its middle block to it: paved, no lawn, every house
/// off it, the district's houses round it (Tony, 2026-12-18, "town-centre squares").
#[test]
fn a_central_districts_square_takes_its_middle_block() {
    use crate::settlement::city::playgrounds::{Era, PARK_CLEAR_M, overlaps};
    let mut squares = 0;
    for style in [Style::Modern, Style::Metro, Style::Grid] {
        for seed in 0..8 {
            let d = District {
                play: Some(Era::Plaza),
                core: 230,
                ..full(style)
            };
            let l = layout(d, &site(style, d, 300 + seed));
            let Some(p) = l.playgrounds.first() else {
                continue;
            };
            squares += 1;
            assert_eq!(p.era, Era::Plaza);
            assert_eq!(p.lawn_m, 0.0);
            assert!(p.park.half[0].min(p.park.half[1]) * 2.0 >= SQUARE_MIN_M);
            // Near the district's middle.
            assert!(p.park.centre[0].hypot(p.park.centre[1]) < 0.3 * d.side_m());
            for b in &l.buildings {
                assert!(
                    !overlaps(&p.park, &b.footprint, PARK_CLEAR_M - 0.05),
                    "{style:?} {seed}: a house in the square"
                );
            }
            assert!(l.buildings.len() > 50, "{style:?} {seed}");
        }
    }
    assert!(squares >= 18, "{squares} of 24");
}

/// Squares from 1880, only in a Modern, Metro or Grid city's central districts, at about
/// their share; hospitals in any of their districts from 1880, brick wards until 1960.
#[test]
fn squares_and_hospitals_by_style_year_and_core() {
    let n = 4_000u32;
    let share = |f: &dyn Fn(u32) -> bool| {
        (0..n).filter(|&s| f(s * 7_919 + 3)).count() as f64 / f64::from(n)
    };
    let got = share(&|s| square(Style::Modern, YearCe(1950.0), 230, s));
    assert!((got - SQUARE_SHARE).abs() < 0.03, "{got}");
    assert_eq!(
        share(&|s| square(Style::Modern, YearCe(1950.0), 100, s)),
        0.0
    );
    assert_eq!(
        share(&|s| square(Style::Modern, YearCe(1857.0), 230, s)),
        0.0
    );
    assert_eq!(
        share(&|s| square(Style::Medieval, YearCe(1950.0), 230, s)),
        0.0
    );
    let got = share(&|s| hospital(Style::Metro, YearCe(1991.0), s).is_some());
    assert!((got - HOSPITAL_SHARE).abs() < 0.015, "{got}");
    assert_eq!(
        share(&|s| hospital(Style::Wards, YearCe(1950.0), s).is_some()),
        0.0
    );
    assert_eq!(
        share(&|s| hospital(Style::Modern, YearCe(1857.0), s).is_some()),
        0.0
    );
    let design = |year| (0..n).find_map(|s| hospital(Style::Grid, year, s));
    assert_eq!(design(YearCe(1950.0)), Some(Design::WardHospital));
    assert_eq!(design(YearCe(1991.0)), Some(Design::Hospital));
}

/// A district with a hospital gives it a whole block on built ground: no house overlaps it,
/// and the district's houses stand round it.
#[test]
fn a_districts_hospital_takes_a_whole_block() {
    use crate::settlement::city::playgrounds::overlaps;
    let mut laid = 0;
    for style in [Style::Modern, Style::Metro, Style::Grid] {
        for (seed, design) in
            (0..8).zip([Design::Hospital, Design::WardHospital].into_iter().cycle())
        {
            let d = District {
                hospital: Some(design),
                ..full(style)
            };
            let l = layout(d, &site(style, d, 500 + seed));
            let hospitals: Vec<_> = l
                .buildings
                .iter()
                .filter(|b| b.form == design.form())
                .collect();
            assert!(hospitals.len() <= 1);
            let Some(h) = hospitals.first() else {
                continue;
            };
            laid += 1;
            assert!(h.footprint.half[0] * 2.0 >= HOSPITAL_MIN_M[0] - 1e-9);
            assert!(h.footprint.half[0] * 2.0 <= HOSPITAL_MAX_M[0] + 1e-9);
            for b in l.buildings.iter().filter(|b| b.form != design.form()) {
                assert!(
                    !overlaps(&h.footprint, &b.footprint, -0.05),
                    "{style:?} {seed}: a house in the hospital"
                );
            }
            assert!(l.buildings.len() > 50);
            // A ward hospital's court is lawn, inside its footprint; a modern one has none.
            let courts: Vec<_> = l
                .grounds
                .iter()
                .filter(|g| g.surface == Surface::Lawn)
                .collect();
            if design == Design::WardHospital {
                assert_eq!(courts.len(), 1);
                assert!(
                    courts[0]
                        .rect
                        .corners()
                        .iter()
                        .all(|p| h.footprint.contains(p[0], p[1], 1e-6))
                );
            } else {
                assert!(courts.is_empty());
            }
        }
    }
    assert!(laid >= 18, "{laid} of 24");
}

#[test]
fn worship_stations_and_water_towers_by_style_year_and_region() {
    let n = 4_000u32;
    let share = |f: &dyn Fn(u32) -> bool| {
        (0..n).filter(|&s| f(s * 7_919 + 3)).count() as f64 / f64::from(n)
    };
    let w = share(&|s| worship(Style::Modern, YearCe(1929.0), 40.73, -73.96, s).is_some());
    assert!((w - WORSHIP_SHARE).abs() < 0.03, "{w}");
    assert_eq!(
        share(&|s| worship(Style::Modern, YearCe(1650.0), 40.73, -73.96, s).is_some()),
        0.0
    );
    assert_eq!(
        share(&|s| worship(Style::Medieval, YearCe(1929.0), 48.86, 2.35, s).is_some()),
        0.0
    );

    let f = share(&|s| station(Style::Modern, YearCe(1857.0), s) == Some(Design::FireStation));
    let p = share(&|s| station(Style::Modern, YearCe(1857.0), s) == Some(Design::PoliceStation));
    assert!((f - FIRE_STATION_SHARE).abs() < 0.02, "{f}");
    assert!((p - POLICE_STATION_SHARE).abs() < 0.02, "{p}");
    assert_eq!(
        share(&|s| station(Style::Modern, YearCe(1840.0), s).is_some()),
        0.0
    );
    assert_eq!(
        share(&|s| station(Style::Medina, YearCe(1950.0), s).is_some()),
        0.0
    );

    let wt = share(&|s| district_water_tower(Style::Metro, YearCe(1991.0), 100, 40.73, -73.96, s));
    assert!((wt - MUNICIPAL_WATER_TOWER_SHARE).abs() < 0.015, "{wt}");
    assert_eq!(
        share(&|s| district_water_tower(Style::Metro, YearCe(1991.0), 220, 40.73, -73.96, s)),
        0.0
    );
    assert_eq!(
        share(&|s| district_water_tower(Style::Metro, YearCe(1857.0), 100, 40.73, -73.96, s)),
        0.0
    );
    assert_eq!(
        share(&|s| district_water_tower(Style::Metro, YearCe(1991.0), 100, 35.68, 139.77, s)),
        0.0
    );
}

#[test]
fn a_districts_worship_station_and_water_tower_take_separate_blocks() {
    use crate::settlement::city::playgrounds::overlaps;
    let d = District {
        worship: Some(Design::Mosque),
        station: Some(Design::FireStation),
        water_tower: true,
        ..full(Style::Modern)
    };
    let l = layout(d, &site(Style::Modern, d, 501));
    let find = |design: Design| l.buildings.iter().find(|b| b.form == design.form());
    let mosque = find(Design::Mosque).expect("mosque");
    let fire = find(Design::FireStation).expect("fire station");
    let wt = find(Design::WaterTower).expect("water tower");
    let civic = [mosque, fire, wt];
    for (i, a) in civic.iter().enumerate() {
        for b in &l.buildings {
            if civic
                .iter()
                .enumerate()
                .any(|(j, c)| j == i && std::ptr::eq(*c, b))
            {
                continue;
            }
            assert!(!overlaps(&a.footprint, &b.footprint, -0.05));
        }
    }
    assert!(l.grounds.iter().any(|g| g.surface == Surface::Plaza));
    assert!(l.grounds.iter().any(|g| g.surface == Surface::Concrete));
    assert!(l.grounds.iter().any(|g| g.surface == Surface::Lawn));
}

/// A paved district's blocks with houses carry their pavements: wider along the main streets at
/// the district's edges than along its lanes; an unpaved district's carry none.
#[test]
fn a_paved_districts_blocks_carry_their_pavements() {
    let d = District {
        main: Surface::Macadam,
        lanes: Surface::Setts,
        ..full(Style::Metro)
    };
    let laid = layout(d, &site(Style::Metro, d, 7));
    assert!(!laid.street_blocks.is_empty());
    let g = grain(Style::Metro);
    let main = super::super::street_detail::gap_sidewalk_m(g.main_m).unwrap() as f32;
    let lane = super::super::street_detail::gap_sidewalk_m(g.street_m).unwrap() as f32;
    let widths: Vec<f32> = laid
        .street_blocks
        .iter()
        .flat_map(|b| b.sidewalk_m)
        .collect();
    assert!(widths.iter().all(|&w| w == main || w == lane), "{widths:?}");
    assert!(
        widths.contains(&main) && widths.contains(&lane),
        "{main} {lane} {widths:?}"
    );
    // Every block with a pavement holds a house.
    for b in &laid.street_blocks {
        assert!(laid.buildings.iter().any(|h| {
            let [x, z] = b
                .rect
                .to_local(h.footprint.centre[0], h.footprint.centre[1]);
            x.abs() <= b.rect.half[0] && z.abs() <= b.rect.half[1]
        }));
    }
    let earth = full(Style::Medieval);
    let laid = layout(earth, &site(Style::Medieval, earth, 7));
    assert!(laid.street_blocks.is_empty());
}

/// A macadam district central enough for its era's signals lays them at its north-west corner,
/// where its main streets cross; an outer one only once signals have spread.
#[test]
fn central_districts_signal_their_corner_from_the_1920s() {
    let d = |core| District {
        main: Surface::Macadam,
        lanes: Surface::Setts,
        core,
        ..full(Style::Metro)
    };
    let s = site(Style::Metro, d(200), 7);
    let (at, dirs, half) = corner_signal(d(200), &s, YearCe(1929.0)).unwrap();
    let edge = d(200).side_m() / 2.0;
    assert_eq!(at, [-edge, -edge]);
    assert_eq!(dirs[0], [1.0, 0.0]);
    assert!((half - grain(Style::Metro).main_m / 2.0).abs() < 1e-9);
    assert!(corner_signal(d(200), &s, YearCe(1857.0)).is_none());
    assert!(corner_signal(d(120), &s, YearCe(1929.0)).is_none());
    assert!(corner_signal(d(120), &s, YearCe(1950.0)).is_some());
}

#[test]
fn dense_downtown_cores_stay_paved_beyond_1200m() {
    let make = |core| District {
        core,
        per_ha: 60.0,
        ..full(Style::Modern)
    };
    assert!(!make(211).suburban(Style::Modern, YearCe(2026.0), 6_880.0));
    assert!(!make(200).suburban(Style::Modern, YearCe(2026.0), 2_000.0));
    assert!(make(199).suburban(Style::Modern, YearCe(2026.0), 2_000.0));
    assert!(!make(180).suburban(Style::Modern, YearCe(2026.0), 800.0));
    assert!(make(140).suburban(Style::Modern, YearCe(2026.0), 400.0));
}

#[test]
fn yazd_unesco_core_stays_mud_brick_medina_in_1950_1991_and_2026() {
    use crate::deep_time::YearsBp;
    use crate::geo::geo_to_latlon;
    use crate::region::grid::{Field, RegionGrid, RegionSpec};
    use crate::region::{APRON_SIZE_M, REGION_SIZE_M};
    use crate::settlement::{KitId, Kits};

    let centre = geo_to_render(latlon_to_geo(31.9005, 54.3685));
    let field = |res: u32, size: f64| {
        let n = (res * res) as usize;
        Field::dry(res, size, vec![1200.0; n], vec![[0; 4]; n])
    };
    let mud_kit = KitId(42);
    let kits = Kits::single().with_families(vec![("near-east-mud-brick".into(), mud_kit)]);
    let tile = TileRect {
        min_m: [-4000.0, -4000.0],
        size_m: 8000.0,
    };

    for year in [1950, 1991, 2026] {
        let grid = RegionGrid {
            spec: RegionSpec {
                inner_res: 65,
                apron_res: 33,
                ..RegionSpec::new(centre, YearsBp::of_year(year), 1)
            },
            inner: field(65, REGION_SIZE_M),
            apron: field(33, APRON_SIZE_M),
            boulders: vec![],
        };
        let basis = grid.spec.frame().basis();
        let lu = |_: crate::geo::GeoDir| crate::landuse::LandUseSample::default();
        let inputs = SiteInputs {
            grid: &grid,
            hydro: None,
            landuse: &lu,
            kits: &kits,
            documented: &[],
            first_farming: None,
        };
        let sites = sites_in(&inputs, &basis, tile);
        let mut inside = 0usize;
        let mut outside_modern = 0usize;
        for s in sites {
            let (lat, lon) = geo_to_latlon(render_to_geo(s.centre));
            let SiteOrigin::Fabric(d) = s.origin else {
                continue;
            };
            if super::super::badgir::in_yazd_historic_core(lat, lon) {
                assert_eq!(s.style, Style::Medina, "year {year} at ({lat}, {lon})");
                assert_eq!(d.main, Surface::Earth, "year {year}");
                assert_eq!(d.lanes, Surface::Earth, "year {year}");
                assert_eq!(s.kit, mud_kit, "year {year}");
                inside += 1;
            } else if matches!(s.style, Style::Modern | Style::Metro) {
                outside_modern += 1;
            }
        }
        assert!(inside > 0, "expected Yazd core districts in {year}");
        if year >= 1991 {
            assert!(
                outside_modern > 0,
                "expected modern outer Yazd districts in {year}"
            );
        }
    }
}

#[test]
fn cairo_unesco_core_mosque_density_and_khedivial_downtown_across_eras() {
    use crate::deep_time::YearsBp;
    use crate::region::grid::{Field, RegionGrid, RegionSpec};
    use crate::region::{APRON_SIZE_M, REGION_SIZE_M};
    use crate::settlement::{KitId, Kits};

    let field = |res: u32, size: f64| {
        let n = (res * res) as usize;
        Field::dry(res, size, vec![25.0; n], vec![[0; 4]; n])
    };
    let egypt_kit = KitId(51);
    let modern_kit = KitId(52);
    let kits = Kits::single().with_families(vec![
        ("egyptian-mud-brick".into(), egypt_kit),
        ("metro-dense".into(), modern_kit),
    ]);
    let lu = |_: crate::geo::GeoDir| crate::landuse::LandUseSample::default();
    let tile = TileRect {
        min_m: [-4000.0, -4000.0],
        size_m: 8000.0,
    };

    // Medieval Mamluk Cairo (1526): Historic Cairo districts place dense neighbourhood mosques.
    let mut mosques = 0usize;
    let core_1526 = 80usize;
    for seed in 0..core_1526 as u32 {
        if worship(Style::Medina, YearCe(1526.0), 30.0457, 31.2627, seed)
            == Some(crate::settlement::architecture::Design::Mosque)
        {
            mosques += 1;
        }
    }
    assert!(
        mosques > core_1526 / 2,
        "expected dense mosque skyline in Mamluk Cairo, got {mosques}/{core_1526}"
    );

    // 1950, 1991, and 2026: Historic Cairo stays Style::Medina + egyptian-mud-brick.
    let core_centre = geo_to_render(latlon_to_geo(30.0457, 31.2627));
    for year in [1950, 1991, 2026] {
        let grid = RegionGrid {
            spec: RegionSpec {
                inner_res: 65,
                apron_res: 33,
                ..RegionSpec::new(core_centre, YearsBp::of_year(year), 1)
            },
            inner: field(65, REGION_SIZE_M),
            apron: field(33, APRON_SIZE_M),
            boulders: vec![],
        };
        let basis = grid.spec.frame().basis();
        let inputs = SiteInputs {
            grid: &grid,
            hydro: None,
            landuse: &lu,
            kits: &kits,
            documented: &[],
            first_farming: None,
        };
        let sites = sites_in(&inputs, &basis, tile);
        let mut inside = 0usize;
        for s in sites {
            let (lat, lon) = geo_to_latlon(render_to_geo(s.centre));
            if !matches!(s.origin, SiteOrigin::Fabric(_)) {
                continue;
            }
            if super::super::cairo::in_cairo_historic_core(lat, lon) {
                assert_eq!(s.style, Style::Medina, "year {year} at ({lat}, {lon})");
                assert_eq!(s.kit, egypt_kit, "year {year} at ({lat}, {lon})");
                inside += 1;
            }
        }
        assert!(inside > 0, "expected Historic Cairo districts in {year}");
    }

    // 1929: Khedivial Downtown shifts to Style::Modern + modern kit while Historic Cairo stays Medina.
    let dt_centre = geo_to_render(latlon_to_geo(30.0460, 31.2480));
    let grid = RegionGrid {
        spec: RegionSpec {
            inner_res: 65,
            apron_res: 33,
            ..RegionSpec::new(dt_centre, YearsBp::of_year(1929), 1)
        },
        inner: field(65, REGION_SIZE_M),
        apron: field(33, APRON_SIZE_M),
        boulders: vec![],
    };
    let basis = grid.spec.frame().basis();
    let inputs = SiteInputs {
        grid: &grid,
        hydro: None,
        landuse: &lu,
        kits: &kits,
        documented: &[],
        first_farming: None,
    };
    let sites = sites_in(&inputs, &basis, tile);
    let mut downtown = 0usize;
    let mut medina = 0usize;
    for s in sites {
        if !matches!(s.origin, SiteOrigin::Fabric(_)) {
            continue;
        }
        let (lat, lon) = geo_to_latlon(render_to_geo(s.centre));
        if super::super::cairo::in_cairo_khedivial_downtown(lat, lon) {
            assert_eq!(s.style, Style::Metro, "Downtown at ({lat}, {lon})");
            assert_eq!(s.kit, modern_kit, "Downtown at ({lat}, {lon})");
            downtown += 1;
        } else if super::super::cairo::in_cairo_historic_core(lat, lon) {
            assert_eq!(s.style, Style::Medina, "Historic core at ({lat}, {lon})");
            medina += 1;
        }
    }
    assert!(
        downtown > 0 && medina > 0,
        "downtown={downtown}, medina={medina}"
    );
}

#[test]
fn alexandria_and_damascus_fabric_across_eras() {
    use crate::deep_time::YearsBp;
    use crate::region::grid::{Field, RegionGrid, RegionSpec};
    use crate::region::{APRON_SIZE_M, REGION_SIZE_M};
    use crate::settlement::{KitId, Kits};

    let stone_kit = KitId(61);
    let egypt_kit = KitId(62);
    let near_east_kit = KitId(63);
    let dense_kit = KitId(64);
    let kits = Kits::single().with_families(vec![
        ("mediterranean-stone".into(), stone_kit),
        ("egyptian-mud-brick".into(), egypt_kit),
        ("near-east-mud-brick".into(), near_east_kit),
        (DENSE_FAMILY.into(), dense_kit),
    ]);
    let lu = |_: crate::geo::GeoDir| crate::landuse::LandUseSample::default();
    let tile = TileRect {
        min_m: [-6000.0, -6000.0],
        size_m: 12000.0,
    };
    let field = |res: u32, size: f64| {
        let n = (res * res) as usize;
        Field::dry(res, size, vec![10.0; n], vec![[0; 4]; n])
    };
    let sites_at = |lat: f64, lon: f64, year: i32| {
        let grid = RegionGrid {
            spec: RegionSpec {
                inner_res: 65,
                apron_res: 33,
                ..RegionSpec::new(
                    geo_to_render(latlon_to_geo(lat, lon)),
                    YearsBp::of_year(year),
                    1,
                )
            },
            inner: field(65, REGION_SIZE_M),
            apron: field(33, APRON_SIZE_M),
            boulders: vec![],
        };
        let basis = grid.spec.frame().basis();
        let inputs = SiteInputs {
            grid: &grid,
            hydro: None,
            landuse: &lu,
            kits: &kits,
            documented: &[],
            first_farming: None,
        };
        sites_in(&inputs, &basis, tile)
            .into_iter()
            .filter(|s| matches!(s.origin, SiteOrigin::Fabric(_)))
            .collect::<Vec<_>>()
    };

    // Alexandria: Hellenistic Hippodamian (-100) -> Roman Castrum (150) -> Corniche Metro (1929)
    // and Turkish Town Medina (1950/1991/2026).
    for (year, expected_style) in [(-100, Style::Hippodamian), (150, Style::Castrum)] {
        let mut hit = 0;
        for s in sites_at(31.2000, 29.9050, year) {
            let (lat, lon) = geo_to_latlon(render_to_geo(s.centre));
            if super::super::alexandria::in_alexandria_ancient_city(lat, lon) {
                assert_eq!(
                    s.style, expected_style,
                    "Alexandria {year} at ({lat},{lon})"
                );
                assert_eq!(s.kit, stone_kit, "Alexandria {year} at ({lat},{lon})");
                hit += 1;
            }
        }
        assert!(hit > 0, "Alexandria ancient districts in {year}");
    }
    let mut corniche = 0;
    for s in sites_at(31.2000, 29.9000, 1929) {
        let (lat, lon) = geo_to_latlon(render_to_geo(s.centre));
        if super::super::alexandria::in_alexandria_corniche_downtown(lat, lon) {
            assert_eq!(s.style, Style::Metro);
            assert_eq!(s.kit, dense_kit);
            corniche += 1;
        }
    }
    assert!(corniche > 0, "Alexandria Corniche Downtown in 1929");
    for year in [1950, 1991, 2026] {
        let mut turkish = 0;
        for s in sites_at(31.2050, 29.8850, year) {
            let (lat, lon) = geo_to_latlon(render_to_geo(s.centre));
            if super::super::alexandria::in_alexandria_turkish_town(lat, lon) {
                assert_eq!(s.style, Style::Medina, "Turkish Town {year}");
                assert_eq!(s.kit, egypt_kit, "Turkish Town {year}");
                turkish += 1;
            }
        }
        assert!(turkish > 0, "Alexandria Turkish Town in {year}");
    }

    // Damascus: Hellenistic (-100) -> Roman Castrum (150) -> Mandate boulevards (1929)
    // and UNESCO Old City preserved (1950/1991/2026).
    for (year, expected_style) in [(-100, Style::Hippodamian), (150, Style::Castrum)] {
        let mut hit = 0;
        for s in sites_at(33.5110, 36.3090, year) {
            let (lat, lon) = geo_to_latlon(render_to_geo(s.centre));
            if super::super::damascus::in_damascus_old_city(lat, lon) {
                assert_eq!(s.style, expected_style, "Damascus {year}");
                assert_eq!(s.kit, stone_kit, "Damascus {year}");
                hit += 1;
            }
        }
        assert!(hit > 0, "Damascus classical districts in {year}");
    }
    let mut blvd = 0;
    for s in sites_at(33.5110, 36.2980, 1929) {
        let (lat, lon) = geo_to_latlon(render_to_geo(s.centre));
        if super::super::damascus::in_damascus_modern_boulevards(lat, lon) {
            assert_eq!(s.style, Style::Metro);
            assert_eq!(s.kit, dense_kit);
            blvd += 1;
        }
    }
    assert!(blvd > 0, "Damascus modern boulevards in 1929");
    for year in [1950, 1991, 2026] {
        let mut old = 0;
        for s in sites_at(33.5110, 36.3090, year) {
            let (lat, lon) = geo_to_latlon(render_to_geo(s.centre));
            if super::super::damascus::in_damascus_old_city(lat, lon) {
                assert_eq!(s.style, Style::Medina, "Damascus Old City {year}");
                assert_eq!(s.kit, near_east_kit, "Damascus Old City {year}");
                old += 1;
            }
        }
        assert!(old > 0, "Damascus Old City in {year}");
    }
}

/// Great Zimbabwe in 1350 (owner, 2026-12-21: drawn as square blocks, not round huts): a
/// homestead city's districts are homesteads of round houses round their yards on the built
/// ground, as many as its people need, with no street blocks and no block boxes; a district of
/// streets at the same spot keeps its blocks.
#[test]
fn a_homestead_citys_districts_are_homesteads_of_round_houses() {
    use crate::settlement::layout::FORM_HOUSE;
    let zimbabwe = geo_to_render(latlon_to_geo(-20.27, 30.93));
    // The two western columns of cells built.
    let n = DISTRICT_CELLS;
    let mask = (0..n).map(|jj| 0b11 << (jj * n)).sum::<u32>();
    for style in [Style::Ring, Style::Homesteads] {
        let d = District {
            mask,
            turn: 0.3,
            homesteads: crate::settlement::africa::lays_compounds(
                style,
                latlon_to_geo(-20.27, 30.93),
                crate::deep_time::YearsBp::of_year(1350),
            ),
            ..full(style)
        };
        assert!(d.homesteads, "{style:?}");
        let mut s = site(style, d, 5);
        s.centre = zimbabwe;
        let l = layout(d, &s);
        assert!(l.masses.is_empty(), "{style:?}");
        assert!(l.street_blocks.is_empty(), "{style:?}");
        let wanted = d.houses_wanted(style);
        let got = l.buildings.len() as f64;
        assert!(
            got >= 0.85 * wanted && got <= wanted + 0.5,
            "{style:?}: {got} of {wanted}"
        );
        let (sin, cos) = f64::from(d.turn).sin_cos();
        let half = d.side_m() / 2.0;
        for b in &l.buildings {
            assert_eq!(b.form, FORM_HOUSE, "{style:?}");
            assert_eq!(b.footprint.half[0], b.footprint.half[1], "{style:?}: round");
            assert!(b.footprint.half[0] <= 2.8, "{style:?}: {b:?}");
            assert!(b.height_m <= 5.5, "{style:?}: {b:?}");
            for [x, z] in b.footprint.corners() {
                let (u, v) = (x * cos - z * sin, x * sin + z * cos);
                assert!(u.abs() < half && v.abs() < half, "{style:?}: {u} {v}");
                assert!(d.built_at(u, v), "{style:?}: {u} {v} unbuilt");
            }
        }
        // No two houses touch.
        for (i, a) in l.buildings.iter().enumerate() {
            for b in &l.buildings[i + 1..] {
                let [ax, az] = a.footprint.centre;
                let [bx, bz] = b.footprint.centre;
                let gap = (ax - bx).hypot(az - bz) - a.footprint.half[0] - b.footprint.half[0];
                assert!(gap > 0.5, "{style:?}: {a:?} {b:?}");
            }
        }
        // The homesteads' paths: streets between the lots and the yards' paths.
        assert!(l.paths.len() > l.buildings.len(), "{style:?}");
    }
    // A whole district's homesteads reach every edge (no strip left between districts) and
    // don't stand in straight lines (the render from 400 m showed rows and columns).
    let d = District {
        homesteads: true,
        ..full(Style::Ring)
    };
    let mut s = site(Style::Ring, d, 9);
    s.centre = zimbabwe;
    let l = layout(d, &s);
    let half = d.side_m() / 2.0;
    let edge = |f: fn(&[f64; 2]) -> f64| {
        l.buildings
            .iter()
            .map(|b| f(&b.footprint.centre))
            .fold(f64::MIN, f64::max)
    };
    for far in [
        edge(|c| c[0]),
        edge(|c| -c[0]),
        edge(|c| c[1]),
        edge(|c| -c[1]),
    ] {
        assert!(far > half - 25.0, "{far}");
    }
    let mut xs: Vec<i64> = l
        .buildings
        .iter()
        .map(|b| (b.footprint.centre[0] / 2.0).round() as i64)
        .collect();
    xs.sort_unstable();
    xs.dedup();
    assert!(xs.len() > 150, "{} distinct columns", xs.len());
    let d = full(Style::Medieval);
    let mut s = site(Style::Medieval, d, 5);
    s.centre = zimbabwe;
    assert!(!layout(d, &s).masses.is_empty());
}

/// Africa's homestead cities are homesteads until the colonial towns' streets come in: Ibadan
/// in 1857, not Nairobi or Johannesburg in 1929; nowhere outside Africa.
#[test]
fn homestead_cities_are_africas_before_the_colonial_towns() {
    use crate::deep_time::YearsBp;
    use crate::settlement::africa::lays_compounds;
    let at = |lat, lon| latlon_to_geo(lat, lon);
    let year = YearsBp::of_year;
    assert!(lays_compounds(
        Style::Homesteads,
        at(7.38, 3.94),
        year(1857)
    ));
    assert!(lays_compounds(Style::Ring, at(-20.27, 30.93), year(1450)));
    assert!(!lays_compounds(
        Style::Homesteads,
        at(-1.29, 36.82),
        year(1929)
    ));
    assert!(!lays_compounds(
        Style::Homesteads,
        at(-26.2, 28.05),
        year(1929)
    ));
    assert!(!lays_compounds(Style::Tell, at(12.0, 8.5), year(1857)));
    assert!(!lays_compounds(Style::Ring, at(-17.5, -149.6), year(1776)));
}

/// Rows of houses fill a block wall to wall: one deep, two back to back from twice the depth,
/// and across the ends too where they leave the room.
#[test]
fn rows_fill_a_block_wall_to_wall() {
    let house = [7.0, 12.0];
    let row = |slots: &[Slot], v: f64| {
        let mut us: Vec<[f64; 2]> = slots
            .iter()
            .filter(|s| s.yaw == 0.0 && (s.centre[1] - v).abs() < 1e-9)
            .map(|s| [s.centre[0] - s.half[0], s.centre[0] + s.half[0]])
            .collect();
        us.sort_by(|a, b| a[0].total_cmp(&b[0]));
        us
    };
    for (size, vs) in [
        ([60.0, 23.9], vec![0.0]),
        ([60.0, 24.0], vec![-6.0, 6.0]),
        ([25.0, 60.0], vec![-24.0, 24.0]),
    ] {
        let slots = rows(size, house);
        let mut seen = 0;
        for &v in &vs {
            let us = row(&slots, v);
            seen += us.len();
            assert_eq!(us.len(), (size[0] / house[0]) as usize, "{size:?}");
            assert!((us[0][0] + size[0] / 2.0 - PARTY_GAP_M / 2.0).abs() < 1e-9);
            assert!((us[us.len() - 1][1] - size[0] / 2.0 + PARTY_GAP_M / 2.0).abs() < 1e-9);
            for w in us.windows(2) {
                assert!((w[1][0] - w[0][1] - PARTY_GAP_M).abs() < 1e-9, "{us:?}");
            }
        }
        assert_eq!(seen, slots.len(), "{size:?}");
    }
    assert!(rows([60.0, 60.0], house).iter().any(|s| s.yaw != 0.0));
}

/// Each faith's building has its own size and height, varied by the seed and cut to its block.
#[test]
fn places_of_worship_keep_their_faiths_size() {
    for (design, half, height) in [
        (Design::Chapel, [10.0, 18.0], [22.0, 28.0]),
        (Design::Mosque, [18.0, 15.0], [20.0, 28.0]),
        (Design::Synagogue, [15.0, 14.0], [14.0, 18.0]),
        (Design::Vimana, [16.0, 14.0], [16.0, 24.0]),
    ] {
        let d = District {
            worship: Some(design),
            ..full(Style::Modern)
        };
        let (mut lo, mut hi, mut whole, mut built) = (f32::MAX, f32::MIN, 0, 0);
        for seed in 0..40 {
            let l = layout(d, &site(Style::Modern, d, seed * 97 + 5));
            let Some(b) = l.buildings.iter().find(|b| b.form == design.form()) else {
                continue;
            };
            built += 1;
            let got = b.footprint.half;
            assert!(got[0] >= 7.0 && got[1] >= 7.0, "{design:?}: {got:?}");
            assert!(
                got[0] <= half[0] && got[1] <= half[1],
                "{design:?}: {got:?}"
            );
            whole += usize::from(got == half);
            (lo, hi) = (lo.min(b.height_m), hi.max(b.height_m));
        }
        let spread = height[1] - height[0];
        assert!(built > 20, "{design:?}: {built}");
        assert!(
            lo >= height[0] && hi <= height[1],
            "{design:?}: {lo} to {hi}"
        );
        assert!(hi - lo > 0.6 * spread, "{design:?}: {lo} to {hi}");
        println!("{design:?}: {whole} of {built} at full size");
    }
}

/// Baltimore's rows stand on marble steps, New York's and Philadelphia's on brownstone stoops.
#[test]
fn baltimore_has_a_rowhouse_of_its_own() {
    use crate::settlement::architecture::{Design, brownstone_share, rowhouse_at};
    assert_eq!(rowhouse_at(39.283, -76.593), Design::MarbleRowhouse);
    for (lat, lon) in [(39.948, -75.174), (40.667, -73.981), (42.342, -71.074)] {
        assert_eq!(rowhouse_at(lat, lon), Design::Brownstone);
    }
    assert!(Design::MarbleRowhouse.is_rowhouse() && Design::Brownstone.is_rowhouse());
    // Washington and Annapolis have no rows here.
    for (lat, lon) in [(38.913, -77.032), (38.978, -76.489)] {
        assert_eq!(brownstone_share(lat, lon, YearCe(2026.)), 0.);
    }
}

/// Old Toronto's streets are of bay-and-gable houses from the 1870s; the suburbs have none.
#[test]
fn toronto_has_bay_and_gable_houses() {
    use crate::settlement::architecture::{Design, brownstone_share, rowhouse_at};
    for (name, lat, lon) in [
        ("Cabbagetown", 43.6668, -79.3668),
        ("The Annex", 43.669, -79.406),
        ("Kensington", 43.6548, -79.401),
        ("Riverdale", 43.668, -79.35),
    ] {
        assert_eq!(rowhouse_at(lat, lon), Design::BayHouse, "{name}");
        assert!(brownstone_share(lat, lon, YearCe(1900.)) > 0.7, "{name}");
        assert_eq!(brownstone_share(lat, lon, YearCe(1857.)), 0., "{name}");
    }
    // Downtown's banks, and Scarborough.
    for (lat, lon) in [(43.6480, -79.3800), (43.773, -79.258)] {
        assert_eq!(brownstone_share(lat, lon, YearCe(2026.)), 0.);
    }
}

/// A brownstone neighbourhood holds its share to two thirds of its radius and thins to nothing
/// at the edge.
#[test]
fn brownstones_thin_toward_a_neighbourhoods_edge() {
    use crate::settlement::architecture::brownstone_share;
    // Rittenhouse, 1.1 km in radius, alone in Philadelphia.
    let north = |of: f64| brownstone_share(39.948 + 1.1 * of / 111.2, -75.174, YearCe(1900.0));
    for (of, want) in [
        (0.0, 0.35),
        (0.6, 0.35),
        (5.0 / 6.0, 0.175),
        (0.95, 0.0525),
        (1.01, 0.0),
    ] {
        assert!((north(of) - want).abs() < 1e-3, "{of}: {}", north(of));
    }
}

/// The districts `fp` lays as garden suburbs in 1991, of how many.
fn suburbs_of(fp: &CityFootprint) -> (BTreeSet<[i32; 2]>, usize) {
    let districts = districts(fp);
    (
        suburbs(fp, &districts, crate::deep_time::YearsBp::of_year(1991)),
        districts.len(),
    )
}

/// A lone built-up district out among the houses joins them (Nairobi's red square, Tony,
/// 2026-12-23); a town centre of its own, and the city's, stay built up.
#[test]
fn no_lone_square_of_city_stands_among_the_garden_suburbs() {
    let n = DISTRICT_CELLS;
    // 20 x 20 districts of 500 m: the city's centre, then `knot`.
    let city = |knot: &[[u32; 2]]| {
        let knot = knot.to_vec();
        // Open country: no city's documented towers stand there.
        footprint_at([48.0, 10.0], Style::Metro, 20 * n, move |i, j| {
            let ab = [i / n, j / n];
            let centre = ab.iter().all(|k| (9..=10).contains(k));
            if centre || knot.contains(&ab) {
                230
            } else {
                120
            }
        })
    };
    let (houses, all) = suburbs_of(&city(&[]));
    assert_eq!((houses.len(), all), (396, 400));
    // A square near the centre, two, and a larger knot 4 km out.
    let (near, far) = ([5, 5], [2, 2]);
    let square = |[a, b]: [u32; 2]| [[a, b], [a + 1, b], [a, b + 1], [a + 1, b + 1]];
    let far = [square(far), square([3, 4])].concat();
    for knot in [&[near][..], &square(near), &far] {
        assert_eq!(suburbs_of(&city(knot)).0, houses, "{knot:?}");
    }
    let town = [[5, 5], [6, 5], [5, 6], [6, 6], [7, 6]];
    let (with_town, _) = suburbs_of(&city(&town));
    assert_eq!(with_town.len(), houses.len() - town.len());
    assert!(!with_town.contains(&[5, 5]));
    // An arm of the centre ends where the inner city does.
    let arm: Vec<[u32; 2]> = (0..9).map(|b| [9, b]).collect();
    let fp = {
        let mut fp = city(&arm);
        fp.cell_m *= 2.0;
        fp
    };
    let (with_arm, _) = suburbs_of(&fp);
    assert!(with_arm.contains(&[9, 0]) && with_arm.contains(&[9, 2]));
    assert!(!with_arm.contains(&[9, 3]) && !with_arm.contains(&[9, 8]));
    // No garden suburbs at all where none were built, or in a crowded city.
    for change in [
        |fp: &mut CityFootprint| fp.garden_suburbs = false,
        |fp: &mut CityFootprint| fp.people_per_ha = 300.0,
    ] {
        let mut fp = city(&[]);
        change(&mut fp);
        assert!(suburbs_of(&fp).0.is_empty());
    }
}

/// The ground a city covered in 1950 stays built up in 1991, however low its coreness: as much of
/// it as its people then filled, nearest its point and on its side of a broad river.
#[test]
fn what_stood_before_the_suburbs_stays_built_up() {
    let n = DISTRICT_CELLS;
    let named = |name: &str, at| {
        let fp = footprint_at(at, Style::Metro, 40 * n, |_, _| 120);
        CityFootprint {
            name: name.into(),
            cell_m: 300.0,
            ..fp
        }
    };
    let montreal = named("Montreal", [45.5046, -73.5566]);
    let all = districts(&montreal);
    let old = before_suburbs(&montreal, &all);
    // 1,242,000 people at 120 a hectare: 103.5 km² in districts of 2.25.
    assert_eq!(old.len(), 46);
    let (suburbs, _) = suburbs_of(&montreal);
    assert!(old.is_disjoint(&suburbs));
    assert!(suburbs.len() > 1_400, "{}", suburbs.len());
    let far = |ab: &[i32; 2]| {
        let [u, v] = district_local(&montreal, *ab);
        u.hypot(v)
    };
    assert!(old.iter().all(|ab| far(ab) < 7_500.0));
    // A river 1.5 km wide to the east keeps the far bank for the suburbs.
    let centre = 20 * n;
    let river = CityFootprint {
        cells: (0..montreal.cells.len() as u32)
            .map(|c| {
                if (centre + 5..centre + 10).contains(&(c % (40 * n))) {
                    0
                } else {
                    120
                }
            })
            .collect(),
        ..named("Montreal", [45.5046, -73.5566])
    };
    let old = before_suburbs(&river, &districts(&river));
    assert!(
        old.len() >= 46 && old.iter().all(|&[a, _]| a <= 21),
        "{old:?}"
    );
    // Neither a city of no record nor one of the same name elsewhere had any.
    for fp in [
        named("Test", [45.5046, -73.5566]),
        named("Montreal", [10.0, 10.0]),
    ] {
        assert!(before_suburbs(&fp, &districts(&fp)).is_empty());
    }
}

/// The streets round documented office towers are downtown, beside a centre the coreness puts
/// elsewhere: Montreal's of 1991 stood among detached houses.
#[test]
fn districts_with_documented_towers_are_no_garden_suburbs() {
    let n = DISTRICT_CELLS;
    let built = |i: u32, j: u32| {
        let centre = [i / n, j / n].iter().all(|k| (9..=10).contains(k));
        if centre { 230 } else { 120 }
    };
    let suburbs_at = |at| suburbs_of(&footprint_at(at, Style::Metro, 20 * n, built)).0;
    let (country, montreal) = (suburbs_at([48.0, 10.0]), suburbs_at([45.5088, -73.5542]));
    assert_eq!(country.len(), 396);
    assert!(montreal.len() < 385, "{}", montreal.len());
}

/// Where no garden suburbs were built, a thin city's district is rows along its streets, most of
/// them built, painted and flat-roofed like a dense one's, and no taller than a few storeys.
#[test]
fn compact_districts_line_their_streets_with_narrow_houses() {
    let compact = District {
        compact: true,
        ..full(Style::Metro)
    };
    let built = layout(compact, &site(Style::Metro, compact, 3));
    let thin = layout(
        full(Style::Metro),
        &site(Style::Metro, full(Style::Metro), 3),
    );
    assert!(
        built.buildings.len() > 2 * thin.buildings.len(),
        "{} {}",
        built.buildings.len(),
        thin.buildings.len()
    );
    assert!(built.buildings.iter().all(|b| b.form == FORM_HOUSE));
    assert!(built.buildings.iter().all(|b| b.footprint.half[0] < 4.0));
    assert!(built.buildings.iter().all(|b| b.height_m < 18.1));
    let painted = built
        .buildings
        .iter()
        .filter(|b| b.material == MATERIAL_MUD_BRICK)
        .count() as f64
        / built.buildings.len() as f64;
    assert!((0.25..0.65).contains(&painted), "{painted}");
}

/// Every country the table names is one a recorded city is in.
#[test]
fn the_garden_suburb_countries_are_real() {
    let cities = crate::settlement::recorded::shipped_cities();
    for country in GARDEN_SUBURB_COUNTRIES {
        assert!(cities.iter().any(|c| c.country == country), "{country}");
    }
    assert!(!builds_garden_suburbs("Thailand") && !builds_garden_suburbs("Kenya"));
}

/// Schools from 1870, so many to a square kilometre of built ground: brick with a cupola in
/// Europe, timber in Japan, plain slabs from 1955 with some old ones left; few elsewhere until
/// 1950, and none in a medieval town.
#[test]
fn schools_by_place_and_year() {
    use schools::{EARLY_PER_KM2_ELSEWHERE, KEPT_SHARE, SCHOOLS_PER_KM2, schools};
    const LONDON: [f64; 2] = [51.5, -0.1];
    const TOKYO: [f64; 2] = [35.7, 139.75];
    const LAGOS: [f64; 2] = [6.45, 3.4];
    let n = 4_000u32;
    // To a square kilometre, in districts of a small city's size and of a great one's.
    let density = |style, year, at, design: Design| {
        [0.25, 2.25].map(|km2| {
            (0..n)
                .filter_map(|s| schools(style, YearCe(year), at, km2, s * 7_919 + 3))
                .filter(|(d, _)| *d == design)
                .map(|(_, count)| f64::from(count))
                .sum::<f64>()
                / (f64::from(n) * km2)
        })
    };
    let near = |got: [f64; 2], want: f64| {
        for got in got {
            assert!((got - want).abs() < 0.12, "{got} for {want}");
        }
    };
    let kept = SCHOOLS_PER_KM2 * KEPT_SHARE;
    for (style, year, at, design, want) in [
        (
            Style::Modern,
            1900.0,
            LONDON,
            Design::BoardSchool,
            SCHOOLS_PER_KM2,
        ),
        (
            Style::Machi,
            1929.0,
            TOKYO,
            Design::WoodenSchool,
            SCHOOLS_PER_KM2,
        ),
        (
            Style::Modern,
            1900.0,
            LAGOS,
            Design::BoardSchool,
            EARLY_PER_KM2_ELSEWHERE,
        ),
        (
            Style::Metro,
            1991.0,
            TOKYO,
            Design::SchoolFront,
            SCHOOLS_PER_KM2,
        ),
        (
            Style::Metro,
            1991.0,
            LAGOS,
            Design::SchoolFront,
            SCHOOLS_PER_KM2,
        ),
        (Style::Metro, 1991.0, LONDON, Design::BoardSchool, kept),
        (
            Style::Metro,
            1991.0,
            LONDON,
            Design::SchoolFront,
            SCHOOLS_PER_KM2 - kept,
        ),
        (Style::Modern, 1857.0, LONDON, Design::BoardSchool, 0.0),
        (Style::Medieval, 1900.0, LONDON, Design::BoardSchool, 0.0),
    ] {
        near(density(style, year, at, design), want);
    }
}

/// A great city's district lays most of its schools, apart from each other.
#[test]
fn a_big_districts_schools_stand_apart() {
    let (mut laid, mut wanted) = (0, 0);
    for seed in 0..6 {
        let d = District {
            school: Some((Design::BoardSchool, 3)),
            cell_m: 300.0,
            ..full(Style::Modern)
        };
        let l = layout(d, &site(Style::Modern, d, 900 + seed));
        let at: Vec<_> = l
            .buildings
            .iter()
            .filter(|b| schools::is_school(b.form))
            .map(|b| b.footprint.centre)
            .collect();
        for (i, a) in at.iter().enumerate() {
            for b in &at[..i] {
                let apart = (a[0] - b[0]).hypot(a[1] - b[1]);
                assert!(apart > 200.0, "{seed}: {apart} m");
            }
        }
        laid += at.len();
        wanted += 3;
    }
    assert!(laid + 2 >= wanted, "{laid} of {wanted}");
}

/// A district's school takes a block of its own on built ground, in a yard inside the block,
/// with houses round it and none in its yard.
#[test]
fn a_districts_school_stands_in_its_yard() {
    use crate::settlement::city::playgrounds::overlaps;
    for (style, design) in [
        (Style::Modern, Design::BoardSchool),
        (Style::Grid, Design::BoardSchool),
        (Style::Colonial, Design::BoardSchool),
        (Style::Machi, Design::WoodenSchool),
        (Style::Metro, Design::SchoolFront),
    ] {
        let mut laid = 0;
        for seed in 0..8 {
            let d = District {
                school: Some((design, 1)),
                ..full(style)
            };
            let l = layout(d, &site(style, d, 700 + seed));
            let built: Vec<_> = l
                .buildings
                .iter()
                .filter(|b| schools::is_school(b.form))
                .collect();
            let [b] = built[..] else {
                assert!(built.is_empty(), "{style:?} {seed}: {}", built.len());
                continue;
            };
            laid += 1;
            assert_eq!(b.form, design.form());
            assert!(b.footprint.half[0] > b.footprint.half[1]);
            let yards: Vec<_> = l
                .grounds
                .iter()
                .filter(|g| g.rect.centre == b.footprint.centre)
                .collect();
            let [yard] = yards[..] else {
                panic!("{style:?} {seed}: {} yards", yards.len());
            };
            for house in l.buildings.iter().filter(|h| h.form != b.form) {
                assert!(
                    !overlaps(&yard.rect, &house.footprint, -0.05),
                    "{style:?} {seed}: a house in the yard"
                );
            }
            assert!(l.buildings.len() > 50, "{style:?} {seed}");
        }
        assert!(laid >= 6, "{style:?}: {laid} of 8");
    }
}

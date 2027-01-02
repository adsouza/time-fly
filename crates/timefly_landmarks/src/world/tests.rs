use super::*;
use crate::Seat;
use crate::models;
use crate::prelude::*;
use timefly_core::deep_time::YearsBp;
use timefly_core::landmarks::{Entry, standing_at, table::shipped};
pub(super) use timefly_landmarks_kit::test_models::occupied;

pub(super) fn at(id: &str, year: i32) -> Model {
    let e = shipped().entries.iter().find(|e| e.id == id).unwrap();
    let stage = standing_at(e, YearsBp::of_year(year)).unwrap();
    models::build(&stage.params, &Seat::default(), Lod::Full).unwrap()
}
/// Checks that each stage of `e` keeps to its footprint and its height, and gets no heavier far off.
fn fits_its_site(e: &Entry) {
    assert!(standing_at(e, (e.stages[0].from - 1).age()).is_none());
    // Vista Rock goes on past its footprint, over ground that the park levels: a footprint as
    // large as the rock would fill in the pond at its foot.
    let past = if e.id == "belvedere-castle" { 31. } else { 0. };
    let [l, w] = e.footprint.rect.map(|v| v as f32 + 2. * past);
    let mine = super::mouth(&e.id).is_some();
    for stage in &e.stages {
        if !stage.state.has_footprint() {
            continue;
        }
        assert_eq!(stage.params.site(), Some(e.id.as_str()));
        // Half a kilometre of hewn rock takes more than any building.
        let mut previous = if mine { 160_000 } else { 65_000 };
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let model = models::build(&stage.params, &Seat::default(), lod).unwrap();
            let mut count = 0;
            let mut top = 0_f32;
            for triangle in model.triangles() {
                count += 1;
                for p in triangle {
                    // A mine runs on from its mouth, under the ground.
                    if mine && (p.x > l / 2. || p.y < -5.) {
                        continue;
                    }
                    assert!(
                        p.is_finite() && p.x.abs() <= l / 2. && p.z.abs() <= w / 2.,
                        "{} {lod:?} {p}",
                        e.id
                    );
                    top = top.max(p.y);
                }
            }
            if let Some(height) = stage.top_m {
                assert!(
                    (top - height as f32).abs() < 1.5,
                    "{} {top} vs {height}",
                    e.id
                );
            }
            assert!(
                count > 0 && count <= previous,
                "{} {lod:?} {count} vs {previous}",
                e.id
            );
            assert!(
                !model.colliders.is_empty()
                    && model.colliders.iter().all(|b| b.centre.is_finite()
                        && b.half.is_finite()
                        && b.half.min_element() > 0.),
                "{}",
                e.id
            );
            previous = count;
        }
    }
}
#[test]
fn architecture_stages_fit_their_sites() {
    let sites: Vec<_> = shipped()
        .entries
        .iter()
        .filter(|e| e.stages[0].model() == "world_site")
        .collect();
    std::thread::scope(|scope| {
        for t in 0..4 {
            let share = sites.iter().skip(t).step_by(4);
            scope.spawn(move || share.for_each(|e| fits_its_site(e)));
        }
    });
    let ranks: std::collections::BTreeSet<_> = sites.iter().map(|e| e.rank).collect();
    assert_eq!(ranks.len(), 2902);
}
#[test]
fn xian_landmarks_evolve_across_their_historical_stages() {
    let top = |id: &str, year: i32| {
        at(id, year)
            .triangles()
            .flatten()
            .fold(0.0_f32, |acc, p| acc.max(p.y))
    };
    let absent = |id: &str, year: i32| {
        let e = shipped().entries.iter().find(|e| e.id == id).unwrap();
        standing_at(e, YearsBp::of_year(year)).is_none()
    };
    assert!(absent("banpo-neolithic-village", -4900));
    assert!(top("banpo-neolithic-village", -4000) > 6.0);
    assert!(top("banpo-neolithic-village", 100) < 3.0);
    assert!(top("banpo-neolithic-village", 2026) > 15.0);

    assert!(top("han-weiyang-palace", 1) > 30.0);
    assert!(top("han-weiyang-palace", 700) < 17.0);

    assert!(top("daming-palace", 700) > 34.0);
    assert!(top("daming-palace", 1200) < 17.0);
    assert!(top("daming-palace", 2026) > 23.0);

    assert!((top("giant-wild-goose-pagoda", 680) - 54.0).abs() < 1.5);
    assert!((top("giant-wild-goose-pagoda", 720) - 64.0).abs() < 1.5);
    assert!((top("small-wild-goose-pagoda", 1000) - 45.0).abs() < 1.5);
    assert!((top("small-wild-goose-pagoda", 1600) - 43.0).abs() < 1.5);

    assert!((top("xian-bell-tower", 1400) - 30.0).abs() < 1.5);
    assert!((top("xian-bell-tower", 1600) - 36.0).abs() < 1.5);
    assert!((top("xian-drum-tower", 1500) - 34.0).abs() < 1.5);

    assert!(top("terracotta-warriors-museum", 100) < 8.0);
    assert!((top("terracotta-warriors-museum", 2026) - 22.0).abs() < 1.5);
}
#[test]
fn hanoi_landmarks_evolve_across_their_historical_stages() {
    // Imperial Citadel: Kính Thiên palace intact in 1526, Flag Tower added 1812, palace cleared post-1894.
    assert!(occupied(
        &at("thang-long-imperial-citadel", 1526),
        14.0,
        14.0,
        0.0
    ));
    assert!(!occupied(
        &at("thang-long-imperial-citadel", 1526),
        -86.0,
        28.0,
        -52.0
    ));
    assert!(occupied(
        &at("thang-long-imperial-citadel", 1850),
        -86.0,
        28.0,
        -52.0
    ));
    assert!(!occupied(
        &at("thang-long-imperial-citadel", 1929),
        14.0,
        14.0,
        0.0
    ));
    // One Pillar Pagoda destroyed in 1954 and rebuilt in 1955.
    assert!(occupied(&at("one-pillar-pagoda", 1526), 0.0, 7.0, 0.0));
    assert!(!occupied(&at("one-pillar-pagoda", 1954), 0.0, 7.0, 0.0));
    assert!(occupied(&at("one-pillar-pagoda", 1955), 0.0, 7.0, 0.0));
    // Hoàn Kiếm: Turtle Tower added in 1886.
    assert!(!occupied(
        &at("hoan-kiem-turtle-tower", 1870),
        -40.0,
        8.0,
        0.0
    ));
    assert!(occupied(
        &at("hoan-kiem-turtle-tower", 1929),
        -40.0,
        8.0,
        0.0
    ));
    // St. Joseph's Cathedral (1886) replaces Báo Thiên Pagoda.
    assert!(occupied(
        &at("st-josephs-cathedral-hanoi", 1776),
        0.0,
        20.0,
        0.0
    ));
    assert!(occupied(
        &at("st-josephs-cathedral-hanoi", 1929),
        29.6,
        28.0,
        7.5
    ));
    // Ho Chi Minh Mausoleum rises on Ba Đình Square in 1975.
    assert!(!occupied(
        &at("ho-chi-minh-mausoleum", 1950),
        0.0,
        18.0,
        0.0
    ));
    assert!(occupied(&at("ho-chi-minh-mausoleum", 1991), 0.0, 18.0, 0.0));
}
#[test]
fn beijing_landmarks_evolve_across_their_historical_stages() {
    // Old Summer Palace: Xiyanglou palace intact in 1800, ruined archway in 1929.
    assert!(occupied(&at("old-summer-palace", 1800), 36.0, 26.0, 0.0));
    assert!(!occupied(&at("old-summer-palace", 1929), 36.0, 26.0, 0.0));
    assert!(occupied(&at("old-summer-palace", 1929), 34.0, 14.0, 0.0));

    // Tiananmen Square: monument only in 1958, flanking halls in 1965, Mao Hall in 1991.
    assert!(occupied(&at("tiananmen-square", 1958), 28.0, 20.0, 0.0));
    assert!(!occupied(&at("tiananmen-square", 1958), 0.0, 20.0, -172.0));
    assert!(occupied(&at("tiananmen-square", 1965), 0.0, 20.0, -172.0));
    assert!(!occupied(&at("tiananmen-square", 1965), -108.0, 20.0, 0.0));
    assert!(occupied(&at("tiananmen-square", 1991), -108.0, 20.0, 0.0));

    // Zhengyangmen: barbican stands in 1526, removed after 1915; towers burned in 1900.
    assert!(occupied(&at("zhengyangmen", 1526), 0.0, 8.0, 28.0));
    assert!(!occupied(&at("zhengyangmen", 1929), 0.0, 8.0, 28.0));
    assert!(!occupied(&at("zhengyangmen", 1905), 42.0, 25.0, 0.0));
    assert!(occupied(&at("zhengyangmen", 1929), 42.0, 25.0, 0.0));

    // Beihai White Dagoba crowns Qionghua Island from 1651 onward.
    assert!(!occupied(&at("beihai-white-dagoba", 1200), 0.0, 48.0, 0.0));
    assert!(occupied(&at("beihai-white-dagoba", 1776), 0.0, 48.0, 0.0));
}
#[test]
fn suzhou_landmarks_evolve_across_their_historical_stages() {
    assert!(occupied(&at("tiger-hill-pagoda", 26), 0.0, 4.0, -8.0));
    assert!(!occupied(&at("tiger-hill-pagoda", 26), 0.0, 40.0, -8.0));
    assert!(occupied(&at("tiger-hill-pagoda", 1026), -1.68, 40.0, -9.44));
    assert!(occupied(&at("beisi-pagoda", 1026), 0.0, 30.0, -14.0));
    assert!(!occupied(&at("beisi-pagoda", 1026), 0.0, 62.0, -14.0));
    assert!(occupied(&at("beisi-pagoda", 1229), 0.0, 62.0, -14.0));
    for year in [26, 1229, 1450] {
        let gate = at("panmen-gate", year);
        // No raised lawn projecting out into the moat, and no gap below the gate.
        assert!(!occupied(&gate, -180., 0.5, 60.));
        assert!(occupied(&gate, -148., 0.3, -8.));
    }
    assert!(!occupied(&at("panmen-gate", 26), 146.0, 25.0, 0.0));
    assert!(occupied(&at("panmen-gate", 1229), 146.0, 25.0, 0.0));
    assert!(!occupied(&at("panmen-gate", 1229), -142.0, 4.0, -52.0));
    assert!(occupied(&at("panmen-gate", 1526), -142.0, 4.0, -52.0));
    assert!(!occupied(&at("hanshan-temple", 1929), 42.0, 28.0, -6.0));
    assert!(occupied(&at("hanshan-temple", 2026), 42.0, 28.0, -6.0));
}

#[test]
fn cairo_monuments_evolve_accurately_across_eras() {
    // Babylon Fortress (100 CE Roman towers -> 690 CE Hanging Church & St. George rotunda).
    assert!(occupied(
        &at("babylon-fortress-old-cairo", 150),
        -22.0,
        12.0,
        -14.0
    ));
    assert!(!occupied(
        &at("babylon-fortress-old-cairo", 150),
        0.0,
        20.0,
        24.0
    ));
    assert!(occupied(
        &at("babylon-fortress-old-cairo", 750),
        0.0,
        20.0,
        24.0
    ));
    assert!(occupied(
        &at("babylon-fortress-old-cairo", 1526),
        22.0,
        22.0,
        -14.0
    ));

    // Citadel of Saladin (1176 Ayyubid -> 1318 Mamluk -> 1848 Muhammad Ali twin pencil minarets).
    assert!(occupied(&at("cairo-citadel", 1200), 0.0, 18.0, 10.0));
    assert!(!occupied(&at("cairo-citadel", 1200), -52.0, 70.0, -18.0));
    assert!(occupied(&at("cairo-citadel", 1526), 44.0, 28.0, -44.0));
    assert!(!occupied(&at("cairo-citadel", 1526), -52.0, 70.0, -18.0));
    assert!(occupied(&at("cairo-citadel", 1857), -52.0, 70.0, -18.0));
    assert!(occupied(&at("cairo-citadel", 2026), -24.0, 52.0, 12.0));

    // Sultan Hassan (1356) -> twin Al-Rifa'i Mosque (1912).
    assert!(occupied(
        &at("sultan-hassan-rifai", 1526),
        -60.0,
        68.0,
        -54.0
    ));
    assert!(!occupied(&at("sultan-hassan-rifai", 1526), 48.0, 18.0, 0.0));
    assert!(occupied(&at("sultan-hassan-rifai", 1929), 48.0, 18.0, 0.0));

    // Bab Zuwayla (1092) -> Al-Mu'ayyad twin minarets atop gate towers (1420).
    assert!(occupied(&at("bab-zuwayla-muayyad", 1120), -15.0, 15.0, 0.0));
    assert!(!occupied(
        &at("bab-zuwayla-muayyad", 1120),
        -15.0,
        50.0,
        0.0
    ));
    assert!(occupied(&at("bab-zuwayla-muayyad", 1526), -15.0, 50.0, 0.0));

    // Al-Azhar (972 Fatimid -> 1510 Mamluk minarets), Qaytbay (1411 -> 1474), Egyptian Museum (1902).
    assert!(!occupied(&at("al-azhar-mosque", 1120), -14.0, 38.0, 32.0));
    assert!(occupied(&at("al-azhar-mosque", 1526), -14.0, 38.0, 32.0));
    assert!(!occupied(
        &at("cairo-northern-cemetery-qaytbay", 1420),
        44.0,
        26.0,
        -2.0
    ));
    assert!(occupied(
        &at("cairo-northern-cemetery-qaytbay", 1526),
        44.0,
        26.0,
        -2.0
    ));
    assert!(occupied(
        &at("egyptian-museum-tahrir", 1929),
        0.0,
        28.0,
        -14.0
    ));
}

#[test]
fn goryokaku_office_leaves_and_returns() {
    for (year, present) in [(1866, true), (1929, false), (1991, false), (2026, true)] {
        assert_eq!(occupied(&at("goryokaku", year), 0., 5., 0.), present);
    }
}
#[test]
fn openings_are_flyable() {
    let m = at("cctv-headquarters", 2026);
    assert!(!occupied(&m, 0., 118., 47.));
    assert!(occupied(&m, 0., 198., 47.));
    let m = at("las-lajas", 2026);
    assert!(!occupied(&m, 0., 24., 0.));
    assert!(occupied(&m, 0., 43., 0.));
}

#[test]
fn later_palaces_and_island_buildings_follow_the_first_walls() {
    for (id, before, after, x, y, z) in [
        ("mehrangarh", 1526, 1929, 0., 52., 0.),
        ("suomenlinna", 1776, 1929, 522., 10., 7.),
        ("elmina", 1526, 1776, 0., 10., 0.),
    ] {
        assert!(!occupied(&at(id, before), x, y, z), "{id}");
        assert!(occupied(&at(id, after), x, y, z), "{id}");
    }
}

#[test]
fn bellver_retains_its_open_court_and_detached_tower() {
    let m = at("bellver", 1526);
    assert!(!occupied(&m, -17., 8., 0.));
    assert!(occupied(&m, 42., 25., 0.));
    assert!(!occupied(&m, 24., 5., 0.));
}

#[test]
fn late_spires_change_the_skyline() {
    for (id, year, x, y, z) in [
        ("saint-mary-sydney", 2000, -50., 60., 15.),
        ("cologne-cathedral", 1880, -58., 120., 18.),
    ] {
        assert!(!occupied(&at(id, year - 1), x, y, z));
        assert!(occupied(&at(id, year), x, y, z));
    }
}

#[test]
fn shukhov_keeps_the_radio_tower_hollow() {
    let m = at("shukhov", 1929);
    for h in [8., 27., 65., 86.] {
        assert!(!occupied(&m, 0., h, 0.));
    }
    assert!(occupied(&m, 0., 151., 0.));
}

#[test]
fn montjuic_gains_the_broadcast_mast() {
    assert!(!occupied(&at("montjuic-tower", 1991), 10., 120., 0.));
    assert!(occupied(&at("montjuic-tower", 1992), 10., 120., 0.));
}

#[test]
fn niteroi_gallery_floats_above_the_pool() {
    let m = at("mac-niteroi", 2026);
    assert!(occupied(&m, 7., 3., 0.));
    assert!(!occupied(&m, 20., 3., 0.));
    assert!(occupied(&m, 20., 13., 0.));
}

#[test]
fn masp_clears_the_square_and_hamburg_keeps_the_warehouse() {
    let m = at("masp", 1991);
    assert!(!occupied(&m, 0., 4., 0.));
    assert!(occupied(&m, 0., 12., 0.));
    for year in [1991, 2026] {
        let m = at("elbphilharmonie", year);
        assert!(occupied(&m, 0., 30., 0.));
        assert_eq!(occupied(&m, 0., 41., 0.), year == 2026);
    }
}
#[test]
fn samarra_loses_its_roof_and_liege_keeps_the_tracks_open() {
    assert!(occupied(&at("samarra", 1026), 62., 8., 0.));
    assert!(!occupied(&at("samarra", 1526), 62., 8., 0.));
    let station = at("liege-guillemins", 2026);
    assert!(!occupied(&station, 0., 6., 0.));
    assert!(occupied(&station, 0., 40., 0.));
}
#[test]
fn park_phases_keep_their_surviving_structures() {
    for year in [1991, 2026] {
        let deck = at("high-line", year);
        assert!(occupied(&deck, 0., 7., 0.));
        assert_eq!(occupied(&deck, 0., 8.9, 0.), year == 2026);
        assert!(!occupied(&deck, 6., 3., 0.));
    }
    for year in [1929, 1952, 1991] {
        assert_eq!(occupied(&at("kinkaku-ji", year), 0., 9., -3.), year != 1952);
    }
}
#[test]
fn kanazawa_gains_its_gate_but_keeps_the_passage() {
    for year in [1991, 2026] {
        let m = at("kanazawa", year);
        assert_eq!(occupied(&m, 0., 13.75, 50.), year == 2026);
        assert!(!occupied(&m, 0., 6., 50.));
    }
}
#[test]
fn bulguksa_keeps_the_pagodas_after_the_fire() {
    for year in [1526, 1600, 1776] {
        let m = at("bulguksa", year);
        assert!(occupied(&m, 8., 11., 6.));
        assert_eq!(occupied(&m, 22., 11., -23.), year != 1600);
    }
}
#[test]
fn philae_changes_islands() {
    for (year, expected) in [
        (1929, vec!["philae-original"]),
        (1978, vec![]),
        (1991, vec!["philae"]),
    ] {
        let sites: Vec<_> = shipped()
            .entries
            .iter()
            .filter(|e| e.group == "philae" && standing_at(e, YearsBp::of_year(year)).is_some())
            .map(|e| e.id.as_str())
            .collect();
        assert_eq!(sites, expected);
    }
}
#[test]
fn cordoba_gains_a_crossing_above_the_prayer_hall() {
    for (year, crossing) in [(1026, false), (1776, true)] {
        let m = at("cordoba", year);
        // Up close the cathedral is hollow: its nave's vault over the prayer hall's ceiling.
        assert_eq!(occupied(&m, 0., 28.2, -50.), crossing);
        assert!(occupied(&m, 48., 12.3, -27.));
    }
}
#[test]
fn tokyo_station_recovers_the_two_end_domes() {
    for year in [1929, 1991, 2026] {
        let station = at("tokyo-station", year);
        for x in [-118., 118.] {
            assert_eq!(occupied(&station, x, 30., 0.), year != 1991);
        }
    }
}
#[test]
fn registan_fills_three_sides_and_leaves_the_portals_open() {
    for year in [1526, 1636, 1776, 1991] {
        let m = at("registan", year);
        assert!(occupied(&m, -41., 26., 25.));
        assert_eq!(occupied(&m, 41., 26., 25.), year >= 1636);
        assert_eq!(occupied(&m, 0., 20., -13.), year >= 1660);
        assert_eq!(occupied(&m, -34.4, 26., -56.), year >= 1972);
        for x in [-41., 0., 41.] {
            assert!(!occupied(&m, x, 7., 25.));
        }
        assert!(!occupied(&m, 0., 7., -13.));
    }
}

#[test]
fn ta_prohm_restores_the_hall_without_removing_the_trees() {
    for year in [1200, 1929, 2026] {
        let m = at("ta-prohm", year);
        assert_eq!(occupied(&m, -34., 17., 54.), year != 1200);
        assert_eq!(occupied(&m, 40., 6.7, 15.), year != 1929);
        assert!(!occupied(&m, -56., 3., 0.));
    }
}

#[test]
fn bayon_terraces_and_konark_tower_have_distinct_profiles() {
    let bayon = at("bayon", 1526);
    assert!(occupied(&bayon, 0., 41., 0.));
    assert!(!occupied(&bayon, 0., 41., 26.));
    for year in [1526, 1837, 1929] {
        let m = at("konark", year);
        assert_eq!(occupied(&m, -34., 54., 0.), year == 1526);
        assert_eq!(occupied(&m, -45., 23., 0.), year != 1929);
        assert!(occupied(&m, 0., 30., 0.));
    }
}

#[test]
fn campus_roofs_change_after_fire_and_earthquake() {
    for (year, dome) in [(1866, true), (1895, false), (1898, true)] {
        let m = at("virginia-lawn", year);
        assert_eq!(occupied(&m, 0., 21., -110.), dome);
        assert!(!occupied(&m, 0., 5., 0.));
    }
    for (year, roof, tower) in [
        (1891, false, false),
        (1903, true, true),
        (1906, false, false),
        (1913, true, false),
    ] {
        let m = at("stanford-quad", year);
        assert_eq!(occupied(&m, 0., 23., -62.), roof);
        assert_eq!(occupied(&m, 0., 38., -62.), tower);
        assert!(!occupied(&m, 0., 3., 72.));
    }
}
#[test]
fn sydney_completes_the_quad_without_sealing_the_gate() {
    for year in [1862, 1966] {
        let m = at("sydney-quad", year);
        assert!(!occupied(&m, 0., 5., 41.));
        assert!(occupied(&m, 0., 20., 41.));
        assert_eq!(occupied(&m, 0., 9., -43.), year == 1966);
    }
}

#[test]
fn kings_court_and_glasgow_spire_arrive_in_stages() {
    for year in [1515, 1732, 1828] {
        let m = at("kings-cambridge", year);
        assert!(occupied(&m, 0., 20., -40.));
        assert_eq!(occupied(&m, -42., 10., 7.5), year >= 1732);
        assert_eq!(occupied(&m, 41., 10., 7.5), year >= 1828);
        assert!(!occupied(&m, 41., 3., 7.5));
    }
    for year in [1870, 1888] {
        let m = at("glasgow-gilmorehill", year);
        assert_eq!(occupied(&m, 0., 45., 46.), year == 1888);
        assert!(!occupied(&m, 44., 10., 0.));
    }
}

#[test]
fn park_landmarks_have_open_centres_and_separate_supports() {
    let epcot = at("epcot-sphere", 1982);
    assert!(!occupied(&epcot, 0., 2., 0.));
    assert!(occupied(&epcot, 0., 29., 0.));
    let roof = at("ferrari-world", 2010);
    assert!(!occupied(&roof, 0., 8., 0.));
    assert!(occupied(&roof, 48., 4., 0.));
    let entrance = at("efteling-entrance", 1996);
    assert!(!occupied(&entrance, 0., 4., 0.));
    assert!(occupied(&entrance, 39., 4., 0.));
    let coaster = at("islands-coaster", 1999);
    assert!(!occupied(&coaster, 10., 16., 13.));
    assert!(occupied(&coaster, 10., 30., 11.));
}

#[test]
fn bmo_stadium_leaves_the_pitch_open_between_the_canopies() {
    let m = at("losangeles-bmo-stadium", 2018);
    assert!(!occupied(&m, 0., 30., 0.));
    assert!(occupied(&m, 63., 30., 0.));
}

#[test]
fn museum_pavilion_opens_after_the_memorial_pools() {
    let e = shipped()
        .entries
        .iter()
        .find(|e| e.id == "newyorkcity-9-11-memorial-museum")
        .unwrap();
    assert!(standing_at(e, YearsBp::of_year(2013)).is_none());
    let m = at(&e.id, 2014);
    assert!(occupied(&m, 0., 7., 0.));
    assert!(!occupied(&m, 0., 21., 0.));
}

#[test]
fn bay_area_courtyard_and_shipping_channels_stay_open() {
    let park = at("sanfrancisco-apple-park", 2017);
    assert!(occupied(&park, 207., 8., 0.));
    assert!(!occupied(&park, 0., 8., 0.));
    let bridge = at("sanfrancisco-san-franciscooakland-bay-bridge", 1936);
    for x in [1478., 1550., 1602., 1652.] {
        assert!(occupied(&bridge, x, 62., -2.));
        assert!(!occupied(&bridge, x, 66., -2.));
        assert!(occupied(&bridge, x, 75., -2.));
    }
    for x in [-775., 775.] {
        assert!(occupied(&bridge, x, 61., 0.));
        assert!(!occupied(&bridge, x, 40., 0.));
    }
}

#[test]
fn pentagon_has_five_rings_and_an_open_court() {
    let m = at("washingtondc-the-pentagon", 1943);
    assert!(!occupied(&m, 0., 10., 0.));
    for i in 0..5 {
        assert!(occupied(&m, 104. + 35. * i as f32, 15., 0.));
    }
}

#[test]
fn berlin_memorial_has_an_individual_collider_per_stele() {
    let m = at("berlin-memorial-to-the-murdered-jews-of-europe", 2005);
    assert_eq!(m.colliders.len(), 2711);
}

#[test]
fn span_losses_leave_the_towers_and_clear_the_channel() {
    for (id, loss, restored, deck, tower) in [
        ("crossing-stari-most", 1993, 2004, 21., [19., 20., 5.]),
        ("crossing-vizcaya", 1937, 1941, 45.5, [80., 13.5, 0.]),
    ] {
        let gap = at(id, loss);
        assert!(occupied(&gap, tower[0], tower[1], tower[2]));
        assert!(!occupied(&gap, 0., deck, 0.));
        for year in [loss - 1, restored] {
            let bridge = at(id, year);
            assert!(occupied(&bridge, 0., deck, 0.));
            assert!(!occupied(&bridge, 0., 15., 0.));
        }
    }
}

#[test]
fn porto_gains_its_lower_deck_and_keeps_both_passages() {
    assert!(!occupied(&at("crossing-dom-luis", 1886), 0., 10., 0.));
    let both = at("crossing-dom-luis", 1888);
    for y in [10., 59.] {
        assert!(occupied(&both, 0., y, 0.));
    }
    for y in [5., 30.] {
        assert!(!occupied(&both, 0., y, 0.));
    }
}

#[test]
fn bridge_channels_and_intermediate_decks_have_room_for_flight() {
    for (id, deck, clear) in [
        ("crossing-bixby", 80., 50.),
        ("crossing-akashi", 78., 42.),
        ("crossing-huajiang", 624., 480.),
        ("crossing-oresund", 66., 40.),
        ("crossing-howrah", 11., 6.),
        ("crossing-nongriat", 7.6, 5.6),
    ] {
        let m = at(id, 2026);
        assert!(occupied(&m, 0., deck, 0.), "{id}");
        assert!(!occupied(&m, 0., clear, 0.), "{id}");
    }
}

#[test]
fn london_loses_the_houses_then_the_crossing() {
    let id = "crossing-old-london";
    assert!(occupied(&at(id, 1600), -136., 12., 4.));
    let street = at(id, 1761);
    assert!(!occupied(&street, -136., 12., 4.));
    assert!(occupied(&street, 0., 8.5, 0.));
    assert!(!occupied(&street, 0., 4., 0.));
    let e = shipped().entries.iter().find(|e| e.id == id).unwrap();
    assert!(standing_at(e, YearsBp::of_year(1832)).is_none());
}

#[test]
fn old_london_bridge_1526_is_flyable_through_the_street_and_under_arches() {
    let id = "crossing-old-london";
    let e = shipped().entries.iter().find(|e| e.id == id).unwrap();
    let stage = standing_at(e, YearsBp::of_year(1526)).unwrap();
    for lod in [Lod::Full, Lod::Mid, Lod::Far] {
        let m = models::build(&stage.params, &Seat::default(), lod).unwrap();
        // Continuous unobstructed street corridor between the houses and under gates/galleries.
        for x in -140..=140 {
            for z in [-2.0, 0.0, 2.0] {
                for y in [10.0, 12.0, 14.0] {
                    assert!(
                        !occupied(&m, x as f32, y, z),
                        "{lod:?} blocked street at ({x}, {y}, {z})"
                    );
                }
            }
        }
    }
    let m = at(id, 1526);
    // Bridge deck floor supports the entire roadway including the drawbridge.
    for x in [-133.0, -63.0, 0.0, 63.0, 133.0] {
        assert!(occupied(&m, x, 8.6, 0.0), "missing deck at x={x}");
    }
    // Gatehouses and cross-bridge galleries span overhead.
    for (x, y, label) in [
        (-126.0, 18.0, "Southwark Gate"),
        (-50.0, 19.0, "Drawbridge Gate Tower"),
        (-93.0, 18.0, "Cross-Bridge Gallery #1"),
        (56.0, 18.0, "Cross-Bridge Gallery #3"),
    ] {
        assert!(occupied(&m, x, y, 0.0), "missing {label}");
    }
    // Chapel of St Thomas, its spire, cantilevered houses, and boat-shaped starlings.
    assert!(occupied(&m, 14.0, 18.0, 8.0), "missing chapel nave");
    assert!(occupied(&m, 9.5, 31.0, 7.2), "missing chapel spire");
    assert!(occupied(&m, -105.0, 14.0, 6.5), "missing south-row house");
    assert!(
        occupied(&m, 40.0, 14.0, -6.5),
        "missing north-central house"
    );
    assert!(occupied(&m, 0.0, 1.0, 11.5), "missing downstream starling");
    assert!(occupied(&m, 0.0, 1.0, -11.5), "missing upstream starling");
    // Drawbridge bay has no flanking houses and arches remain open underneath.
    assert!(!occupied(&m, -63.0, 14.0, 4.0));
    assert!(!occupied(&m, -63.0, 4.0, 0.0));
    assert!(!occupied(&m, 7.0, 4.5, 0.0));
    // Surface-finished meshes must carry real model-space coordinates in UV_0 and UV_1.
    let mut saw_surface = false;
    for (look, mesh) in m.looks() {
        if matches!(look.finish, models::Finish::Matte | models::Finish::Glass) {
            continue;
        }
        saw_surface = true;
        let Some(bevy_mesh::VertexAttributeValues::Float32x3(pos)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("missing positions for {look:?}");
        };
        let Some(bevy_mesh::VertexAttributeValues::Float32x2(uv0)) =
            mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("missing UV_0 for {look:?}");
        };
        let Some(bevy_mesh::VertexAttributeValues::Float32x2(uv1)) =
            mesh.attribute(Mesh::ATTRIBUTE_UV_1)
        else {
            panic!("missing UV_1 for {look:?}");
        };
        assert_eq!(uv0.len(), pos.len());
        assert_eq!(uv1.len(), pos.len());
        assert!(
            uv0.iter().zip(pos).all(|(u, p)| *u == [p[0], p[1]]),
            "UV_0 mismatch for {look:?}"
        );
        assert!(
            uv1.iter().zip(pos).all(|(u, p)| *u == [p[2], 0.0]),
            "UV_1 mismatch for {look:?}"
        );
    }
    assert!(
        saw_surface,
        "expected textured finishes on Old London Bridge"
    );
}

#[test]
fn avignon_keeps_only_the_four_bays_next_to_the_chapel() {
    let full = at("crossing-avignon", 1400);
    let remnant = at("crossing-avignon", 2026);
    for i in 0..22 {
        let x = (i as f32 - 10.5) * 41.;
        assert!(occupied(&full, x, 13.5, 0.));
        assert_eq!(occupied(&remnant, x, 13.5, 0.), i >= 18);
    }
    assert!(occupied(&remnant, 369., 16., 5.));
}

#[test]
fn coronado_follows_the_bay_bend_and_descends_to_both_shores() {
    let m = at("sandiego-san-diegocoronado-bridge", 2026);
    let hit = |p: Vec3| {
        m.colliders.iter().any(|c| {
            let local = Quat::from_rotation_y(-c.yaw) * (p - c.centre);
            local.abs().cmple(c.half).all()
        })
    };
    for v in [
        Vec3::new(-1110., 6., -368.),
        Vec3::new(-502., 54., 361.),
        Vec3::new(-3., 60., 216.),
        Vec3::new(1181., 11., -196.),
    ] {
        assert!(hit(v), "{v}");
    }
    assert!(hit(Vec3::new(146., 30., 165.))); // midspan pier
    assert!(!hit(Vec3::new(109., 30., 178.))); // adjacent bay
    assert!(!hit(Vec3::new(0., 58., 0.)));
}

#[test]
fn circle_bridge_keeps_the_canal_open_between_the_piles() {
    let m = at("copenhagen-circle-bridge", 2026);
    for x in [-8., 8.] {
        assert!(occupied(&m, x, 1., -1.));
    }
    assert!(!occupied(&m, 0., 1., 0.));
    assert!(occupied(&m, 0., 2.5, 1.));
}

#[test]
fn millennium_footbridge_descends_to_the_south_bank() {
    let m = at("london-millennium-bridge", 2026);
    assert!(occupied(&m, -162., 9.5, 0.));
    assert!(!occupied(&m, -162., 11.5, 0.));
    assert!(occupied(&m, -136., 11.5, 0.));
    assert!(occupied(&m, 162., 11.5, 0.));
}

#[test]
fn suspension_approaches_have_supported_road_ends() {
    for (id, ends) in [
        (
            "newyorkcity-verrazzanonarrows-bridge",
            [(-1615., 32.), (1615., 19.)],
        ),
        (
            "sanfrancisco-san-franciscooakland-bay-bridge",
            [(-1925., 26.), (1550., 63.)],
        ),
        (
            "newyorkcity-george-washington-bridge",
            [(-725., 67.), (1050., 40.)],
        ),
        ("detroit-ambassador-bridge", [(-1040., 9.), (1040., 9.)]),
    ] {
        let m = at(id, 2026);
        for (x, y) in ends {
            assert!(occupied(&m, x, y - 1., 0.), "{id} at {x}");
        }
        assert!(!occupied(&m, 140., 20., 0.), "{id}");
    }
}

/// Berlin's war-damaged landmarks stand at each stop as they then stood (the 1950 stop plan).
#[test]
fn berlins_landmarks_carry_their_war_damage() {
    let top = |id: &str, year: i32| {
        at(id, year)
            .triangles()
            .flat_map(|t| t.into_iter().map(|p| p.y))
            .fold(0_f32, f32::max)
    };
    // The Reichstag: Wallot's dome, its bare frame, none, then Foster's.
    for (year, height) in [(1929, 74.), (1950, 68.), (1991, 36.), (2026, 47.)] {
        let t = top("berlin-reichstag-building", year);
        assert!((t - height).abs() < 1.5, "Reichstag {year}: {t}");
    }
    // The cathedral's dome burnt out from 1944 and came back 16 m lower.
    for (year, height) in [(1929, 114.), (1950, 84.), (1991, 84.), (2026, 98.)] {
        let t = top("berlin-berlin-cathedral", year);
        assert!((t - height).abs() < 1.5, "cathedral {year}: {t}");
    }
    // The Schauspielhaus: roofless, its Apollo group gone, from 1945 until 1984.
    for (year, height) in [(1929, 38.), (1950, 32.), (1991, 38.)] {
        let t = top("berlin-konzerthaus", year);
        assert!((t - height).abs() < 1.5, "Schauspielhaus {year}: {t}");
    }
}

#[test]
fn rialto_evolves_from_pontoon_and_timber_to_stone_arch() {
    let id = "crossing-rialto";
    let e = shipped().entries.iter().find(|e| e.id == id).unwrap();
    assert!(standing_at(e, YearsBp::of_year(1180)).is_none());

    let top = |m: &Model| {
        m.triangles()
            .flat_map(|t| t.into_iter().map(|p| p.y))
            .fold(0_f32, f32::max)
    };
    let pontoon = at(id, 1181);
    let timber = at(id, 1255);
    let timber_shops = at(id, 1526);
    let stone = at(id, 1591);
    assert!((top(&pontoon) - 3.1).abs() < 0.5, "{}", top(&pontoon));
    assert!((top(&timber) - 10.6).abs() < 0.5, "{}", top(&timber));
    assert!(
        (top(&timber_shops) - 11.5).abs() < 0.5,
        "{}",
        top(&timber_shops)
    );
    assert!((top(&stone) - 16.9).abs() < 0.5, "{}", top(&stone));

    // Navigable channel stays open under the drawbridge and stone arch.
    for m in [&timber, &timber_shops, &stone] {
        assert!(!occupied(m, 0., 4.0, 0.));
    }
    assert!(!occupied(&stone, 0., 6.5, 0.));

    // Stone bridge has open central walkway and porticos, 24 shops, and solid abutments.
    assert!(!occupied(&stone, 0., 10.5, 0.));
    for side in [-1., 1.] {
        assert!(!occupied(&stone, 0., 10.5, side * 5.3));
        assert!(occupied(&stone, 4.0, 10.0, side * 5.3));
        assert!(occupied(&stone, side * 24.0, 1.0, 0.));
        assert!(occupied(&stone, side * 20.0, 2.5, 0.));
    }
}

#[test]
fn yazd_monuments_and_badgirs_evolve_accurately_over_time() {
    let top = |id: &str, year: i32| {
        at(id, year)
            .triangles()
            .flat_map(|t| t.into_iter().map(|p| p.y))
            .fold(0_f32, f32::max)
    };
    let absent = |id: &str, year: i32| {
        let e = shipped().entries.iter().find(|e| e.id == id).unwrap();
        standing_at(e, YearsBp::of_year(year)).is_none()
    };

    // Dowlat Abad Garden: 33.8 m octagonal adobe badgir across all LODs.
    let e_dowlat = shipped()
        .entries
        .iter()
        .find(|e| e.id == "dowlat-abad-garden")
        .unwrap();
    for lod in [Lod::Full, Lod::Mid, Lod::Far] {
        let stage = standing_at(e_dowlat, YearsBp::of_year(2026)).unwrap();
        let m = models::build(&stage.params, &Seat::default(), lod).unwrap();
        let h = m
            .triangles()
            .flat_map(|t| t.into_iter().map(|p| p.y))
            .fold(0_f32, f32::max);
        assert!((h - 33.8).abs() < 0.25, "Dowlat Abad {lod:?}: {h}");
    }

    // Shesh Badgir Ab Anbar: 3 badgirs in 1850, expanded to 6 in 1865 (at 60°, 180°, 300°).
    let early = at("shesh-badgir-ab-anbar", 1850);
    let later = at("shesh-badgir-ab-anbar", 1870);
    for deg in [0.0f32, 120.0, 240.0] {
        let a = deg.to_radians();
        assert!(occupied(&early, a.sin() * 18.2, 8.0, a.cos() * 18.2));
        assert!(occupied(&later, a.sin() * 18.2, 8.0, a.cos() * 18.2));
    }
    for deg in [60.0f32, 180.0, 300.0] {
        let a = deg.to_radians();
        assert!(!occupied(&early, a.sin() * 18.2, 8.0, a.cos() * 18.2));
        assert!(occupied(&later, a.sin() * 18.2, 8.0, a.cos() * 18.2));
    }

    // Jameh Mosque: Kakuyid (15 m) -> Muzaffarid dome (28 m) -> Safavid minarets (52 m).
    for (year, expected) in [(1150, 15.0), (1400, 28.0), (1600, 52.0), (2026, 52.0)] {
        let h = top("jameh-mosque-yazd", year);
        assert!((h - expected).abs() < 0.5, "Jameh {year}: {h}");
    }

    // Amir Chakhmaq: Setti Fatemeh badgirs stand in 1526; Tekyeh facade appears in 1830.
    let timurid = at("amir-chakhmaq-complex", 1526);
    let qajar = at("amir-chakhmaq-complex", 1857);
    assert!(occupied(&timurid, 44.0, 10.0, -40.0));
    assert!(!occupied(&timurid, 36.0, 24.0, 7.2));
    assert!(occupied(&qajar, 36.0, 24.0, 7.2));
    assert!((top("amir-chakhmaq-complex", 1526) - 16.0).abs() < 0.5);
    assert!((top("amir-chakhmaq-complex", 1857) - 28.0).abs() < 0.5);

    // Fahadan: Ziya'iyya dome stands from 1234; double-tier Qajar badgir added in 1869.
    let med = at("fahadan-badgir-quarter", 1400);
    let qaj = at("fahadan-badgir-quarter", 1900);
    assert!(occupied(&med, -20.0, 12.0, -16.0));
    assert!(!occupied(&med, 35.0, 18.0, 5.0));
    assert!(occupied(&qaj, 35.0, 18.0, 5.0));
    assert!((top("fahadan-badgir-quarter", 1900) - 19.5).abs() < 0.5);

    // Towers of Silence: western dakhma added in 1856; interior ossuary wells stay open.
    let one = at("yazd-towers-of-silence", 1700);
    let two = at("yazd-towers-of-silence", 1860);
    assert!(occupied(&one, 76.0 + 16.0, 22.0, 0.0));
    assert!(!occupied(&one, -76.0 + 16.0, 22.0, 0.0));
    assert!(occupied(&two, -76.0 + 16.0, 22.0, 0.0));
    assert!(!occupied(&two, 76.0, 21.0, 0.0));
    assert!(!occupied(&two, -76.0, 21.0, 0.0));

    // Atash Behram: absent before 1934, standing in 1950 and 2026.
    assert!(absent("yazd-atash-behram", 1929));
    assert!((top("yazd-atash-behram", 1950) - 12.5).abs() < 0.5);
    assert!((top("yazd-atash-behram", 2026) - 12.5).abs() < 0.5);
}

#[test]
fn alexandria_monuments_evolve_accurately_across_eras() {
    let top = |id: &str, year: i32| {
        at(id, year)
            .triangles()
            .flatten()
            .fold(0.0f32, |hi, p| hi.max(p.y))
    };
    let stage_state = |id: &str, year: i32| {
        let e = shipped().entries.iter().find(|e| e.id == id).unwrap();
        standing_at(e, YearsBp::of_year(year)).map(|s| s.state)
    };

    // Pharos (-280 BCE, 112 m) -> Ruin (1323 CE) -> Citadel of Qaitbay (1477 CE, 26 m).
    assert!(stage_state("pharos-qaitbay", -300).is_none());
    assert!((top("pharos-qaitbay", -100) - 112.0).abs() < 1.5);
    assert!(top("pharos-qaitbay", 1400) < 30.0);
    assert!((top("pharos-qaitbay", 1526) - 26.0).abs() < 1.5);
    assert!(occupied(&at("pharos-qaitbay", 1526), 45.0, 12.0, -40.0));

    // Royal Library (-285 BCE -> 272 CE ruin -> gone 642 CE).
    assert!(occupied(
        &at("royal-library-alexandria", -100),
        0.0,
        14.0,
        -28.0
    ));
    assert!(!occupied(
        &at("royal-library-alexandria", 350),
        0.0,
        14.0,
        -28.0
    ));
    assert!(stage_state("royal-library-alexandria", 750).is_none());

    // Caesareum (-30 BCE temple -> 350 CE cathedral -> 912 CE lone obelisk -> gone 1880 CE).
    assert!(occupied(
        &at("caesareum-alexandria", 100),
        -22.0,
        16.0,
        26.0
    ));
    assert!(occupied(&at("caesareum-alexandria", 100), 22.0, 16.0, 26.0));
    assert!(occupied(
        &at("caesareum-alexandria", 1526),
        -16.0,
        16.0,
        22.0
    ));
    assert!(!occupied(
        &at("caesareum-alexandria", 1526),
        22.0,
        16.0,
        22.0
    ));
    assert!(stage_state("caesareum-alexandria", 1929).is_none());

    // Kom el-Dikka (150 baths -> 350 theatre -> 700 mound -> 1800 fort -> 1965 excavated).
    assert!(!occupied(
        &at("kom-el-dikka-alexandria", 150),
        -48.0,
        6.0,
        -26.0
    ));
    assert!(occupied(
        &at("kom-el-dikka-alexandria", 400),
        -48.0,
        6.0,
        -26.0
    ));
    assert!(occupied(
        &at("kom-el-dikka-alexandria", 1857),
        0.0,
        14.0,
        0.0
    ));
    assert!(occupied(
        &at("kom-el-dikka-alexandria", 2026),
        -48.0,
        6.0,
        -26.0
    ));

    // Abu al-Abbas al-Mursi (1307 shrine -> 1775 Ottoman -> 1943 Rossi 73 m).
    assert!(top("abu-al-abbas-al-mursi", 1526) < 22.0);
    assert!((top("abu-al-abbas-al-mursi", 1950) - 73.0).abs() < 1.5);

    // Ras el-Tin Palace (1847 -> 1925 Fuad dome).
    assert!(stage_state("ras-el-tin-palace", 1800).is_none());
    assert!(occupied(&at("ras-el-tin-palace", 1929), 0.0, 24.0, -14.0));
}

#[test]
fn damascus_monuments_evolve_accurately_across_eras() {
    let top = |id: &str, year: i32| {
        at(id, year)
            .triangles()
            .flatten()
            .fold(0.0f32, |hi, p| hi.max(p.y))
    };

    // Upgraded Umayyad precinct (-900 Hadad -> 15 Jupiter -> 391 Church -> 715 Umayyad -> 1488 Mamluk 77 m).
    assert!(occupied(&at("umayyad", -500), 0.0, 10.0, 0.0));
    assert!(occupied(&at("umayyad", 100), 58.0, 15.0, 0.0));
    assert!(!occupied(&at("umayyad", 100), 73.0, 60.0, -41.0));
    assert!(occupied(&at("umayyad", 500), -2.0, 14.0, -4.0));
    assert!(!occupied(&at("umayyad", 750), 73.0, 60.0, -41.0));
    assert!((top("umayyad", 1526) - 77.0).abs() < 1.5);
    assert!(occupied(&at("umayyad", 1526), 73.0, 60.0, -41.0));

    // Citadel of Damascus (1076 Seljuq -> 1203 Ayyubid bastions).
    assert!(!occupied(
        &at("citadel-of-damascus", 1120),
        -98.0,
        18.0,
        20.0
    ));
    assert!(occupied(
        &at("citadel-of-damascus", 1526),
        -98.0,
        18.0,
        20.0
    ));

    // Azem Palace (1749) & Khan As'ad Pasha (1752).
    assert!(occupied(&at("azem-palace-damascus", 1857), 0.0, 6.0, -24.0));
    assert!(occupied(&at("khan-asad-pasha", 1857), 0.0, 22.0, 0.0));

    // Bab Sharqi (200 Roman -> 1200 Ayyubid minaret).
    assert!(!occupied(
        &at("bab-sharqi-straight-street", 300),
        -18.0,
        22.0,
        -12.0
    ));
    assert!(occupied(
        &at("bab-sharqi-straight-street", 1526),
        -18.0,
        22.0,
        -12.0
    ));

    // Tekkiye Sulaymaniyya (1559 Sinan twin 44 m minarets -> 1566 Selim madrasa).
    assert!((top("tekkiye-sulaymaniyya", 1560) - 44.0).abs() < 1.5);
    assert!(!occupied(
        &at("tekkiye-sulaymaniyya", 1560),
        48.0,
        6.0,
        12.0
    ));
    assert!(occupied(&at("tekkiye-sulaymaniyya", 1857), 48.0, 6.0, 12.0));

    // Hejaz Railway Station (1913).
    assert!(occupied(
        &at("hejaz-railway-station-damascus", 1929),
        0.0,
        16.0,
        10.0
    ));
}

#[test]
fn istanbul_landmarks_and_crossings_evolve_across_eras() {
    let absent = |id, year| {
        let e = shipped().entries.iter().find(|e| e.id == id).unwrap();
        standing_at(e, YearsBp::of_year(year)).is_none()
    };
    let top = |id, year| {
        at(id, year)
            .triangles()
            .flatten()
            .fold(0.0_f32, |m, p| m.max(p.y))
    };

    // Hippodrome: stands & Serpent Column in 330, Obelisk of Theodosius in 390, stands gone by 1617.
    assert!(absent("istanbul-hippodrome", 329));
    assert!(!occupied(&at("istanbul-hippodrome", 330), -38., 10., 0.));
    assert!(occupied(&at("istanbul-hippodrome", 390), -38., 10., 0.));
    assert!(occupied(&at("istanbul-hippodrome", 390), -10., 8., 48.));
    assert!(!occupied(&at("istanbul-hippodrome", 1617), -10., 8., 48.));
    assert!(occupied(&at("istanbul-hippodrome", 1617), -38., 10., 0.));

    // Galata Tower: Genoese parapet in 1348, conical Ottoman roof reaching 63 m in 1832.
    assert!(absent("istanbul-galata-tower", 1347));
    assert!((top("istanbul-galata-tower", 1348) - 44.0).abs() < 0.5);
    assert!((top("istanbul-galata-tower", 1832) - 63.0).abs() < 0.5);

    // Fatih Mosque: original 1470, ruined 1766 earthquake, rebuilt 1771.
    assert!(absent("istanbul-fatih-mosque", 1469));
    assert!(top("istanbul-fatih-mosque", 1470) > 40.0);
    assert!(top("istanbul-fatih-mosque", 1766) < 20.0);
    assert!(top("istanbul-fatih-mosque", 1771) > 50.0);

    // Süleymaniye Mosque: foundation 1550, completed 1557 with 74 m minarets.
    assert!(top("istanbul-suleymaniye-mosque", 1550) < 10.0);
    assert!((top("istanbul-suleymaniye-mosque", 1557) - 74.0).abs() < 1.0);

    // Dolmabahçe Palace & Clock Tower (1856 / 1895).
    assert!(!occupied(
        &at("istanbul-dolmabahce-palace", 1856),
        -138.,
        15.,
        22.
    ));
    assert!(occupied(
        &at("istanbul-dolmabahce-palace", 1895),
        -138.,
        15.,
        22.
    ));

    // Haydarpaşa Station: 1909 built, 1917 explosion, 1933 restored, 2010 fire, 2022 restored.
    assert!(top("haydarpasa", 1909) > 55.0);
    assert!(top("haydarpasa", 1917) > 55.0);
    assert!(!occupied(&at("haydarpasa", 1917), 49., 45., 41.));
    assert!(occupied(&at("haydarpasa", 1933), 49., 45., 41.));
    assert!(!occupied(&at("haydarpasa", 2010), 0., 33., 34.));
    assert!(occupied(&at("haydarpasa", 2022), 0., 33., 34.));

    // Galata Bridge & three Bosphorus bridges.
    assert!(absent("crossing-galata", 1844));
    assert!(top("crossing-galata", 1994) > top("crossing-galata", 1845));
    assert!(absent("crossing-bosphorus", 1972));
    assert!((top("crossing-bosphorus", 1973) - 165.0).abs() < 1.5);
    assert!(absent("crossing-fsm", 1987));
    assert!((top("crossing-fsm", 1988) - 165.0).abs() < 1.5);
    assert!(absent("crossing-yss", 2015));
    assert!((top("crossing-yss", 2016) - 322.0).abs() < 1.5);
}

#[test]
fn lima_landmarks_evolve_accurately_over_time() {
    let e = |id: &str| shipped().entries.iter().find(|e| e.id == id).unwrap();
    assert!(standing_at(e("huaca-pucllana"), YearsBp::of_year(500)).is_some());
    assert!(standing_at(e("huaca-pucllana"), YearsBp::of_year(1000)).is_some());
    assert!(standing_at(e("pachacamac-sanctuary"), YearsBp::of_year(200)).is_some());
    assert!(standing_at(e("pachacamac-sanctuary"), YearsBp::of_year(1470)).is_some());
    assert!(standing_at(e("pachacamac-sanctuary"), YearsBp::of_year(1533)).is_some());
    assert!(standing_at(e("lima-cathedral"), YearsBp::of_year(1526)).is_none());
    assert!(standing_at(e("lima-cathedral"), YearsBp::of_year(1535)).is_some());
    assert!(standing_at(e("lima-cathedral"), YearsBp::of_year(1622)).is_some());
    assert!(standing_at(e("san-francisco-lima"), YearsBp::of_year(1672)).is_some());
    assert!(standing_at(e("palacio-de-gobierno-lima"), YearsBp::of_year(1535)).is_some());
    assert!(standing_at(e("palacio-de-gobierno-lima"), YearsBp::of_year(1938)).is_some());
    assert!(standing_at(e("real-felipe-fortress"), YearsBp::of_year(1774)).is_some());
    assert!(standing_at(e("huaca-mateo-salado"), YearsBp::of_year(1100)).is_some());
    assert!(standing_at(e("puente-de-piedra-lima"), YearsBp::of_year(1610)).is_some());
}

#[test]
fn delhi_landmarks_and_crossings_evolve_across_eras() {
    let absent = |id, year| {
        let e = shipped().entries.iter().find(|e| e.id == id).unwrap();
        standing_at(e, YearsBp::of_year(year)).is_none()
    };
    let top = |id, year| {
        at(id, year)
            .triangles()
            .flatten()
            .fold(0.0_f32, |m, p| m.max(p.y))
    };

    // Qutb Minar: Iron Pillar (400), lower storey (1193), 72.5 m crown (1369).
    assert!(absent("delhi-qutb-minar", 399));
    assert!(top("delhi-qutb-minar", 400) < 12.0);
    assert!(top("delhi-qutb-minar", 1193) > 28.0 && top("delhi-qutb-minar", 1193) < 35.0);
    assert!((top("delhi-qutb-minar", 1369) - 72.5).abs() < 1.0);

    // Humayun's Tomb (1570), Rashtrapati Bhavan (1929), India Gate (1931/1936).
    assert!(absent("delhi-humayuns-tomb", 1569));
    assert!(top("delhi-humayuns-tomb", 1570) > 40.0);
    assert!(absent("delhi-rashtrapati-bhavan", 1928));
    assert!((top("delhi-rashtrapati-bhavan", 1929) - 55.5).abs() < 1.0);
    assert!(!occupied(&at("delhi-india-gate", 1931), 62., 12., 0.));
    assert!(occupied(&at("delhi-india-gate", 1936), 62., 12., 0.));

    // Parliament House: old circular (1927), New Parliament triangle added (2023).
    assert!(!occupied(&at("delhi-parliament-house", 1927), 88., 10., 0.));
    assert!(occupied(&at("delhi-parliament-house", 2023), 88., 10., 0.));

    // Yamuna crossings: Old Yamuna Iron Bridge (1866), Signature Bridge (2018).
    assert!(absent("crossing-old-yamuna", 1865));
    assert!((top("crossing-old-yamuna", 1866) - 15.05).abs() < 0.1);
    assert!(absent("crossing-signature-bridge", 2017));
    assert!((top("crossing-signature-bridge", 2018) - 154.0).abs() < 2.0);
}

#[test]
fn ur_monuments_evolve_across_eras() {
    assert!(occupied(&at("ur-temenos-enunmah", -2000), -44.0, 8.0, 0.0));
    assert!(occupied(&at("ur-temenos-enunmah", -500), -47.0, 12.0, 0.0));
    assert!(!occupied(&at("ur-temenos-enunmah", 200), -47.0, 12.0, 0.0));
    assert!(occupied(&at("ur-giparu", -2000), -20.0, 8.0, 12.0));
    assert!(occupied(&at("ur-royal-cemetery", -2000), -18.0, 8.0, 0.0));
    assert!(!occupied(&at("ur-royal-cemetery", -2500), -18.0, 8.0, 0.0));
}

#[test]
fn uruk_monuments_evolve_across_eras() {
    assert!(occupied(&at("uruk-anu-ziggurat", -3000), -4.0, 18.0, 0.0));
    assert!(occupied(&at("uruk-anu-ziggurat", -200), -18.0, 21.0, 0.0));
    assert!(!occupied(&at("uruk-anu-ziggurat", 400), -18.0, 21.0, 0.0));
    assert!(occupied(
        &at("uruk-eanna-precinct", -2000),
        -26.0,
        24.0,
        -8.0
    ));
    assert!(!occupied(
        &at("uruk-eanna-precinct", 400),
        -26.0,
        24.0,
        -8.0
    ));
    assert!(occupied(
        &at("uruk-irigal-sanctuary", -200),
        -20.0,
        10.0,
        0.0
    ));
}

#[test]
fn babylon_monuments_evolve_across_eras() {
    let e = |id: &str| shipped().entries.iter().find(|e| e.id == id).unwrap();
    let top = |id, year| {
        at(id, year)
            .triangles()
            .flatten()
            .fold(0.0_f32, |m, p| m.max(p.y))
    };
    assert!(standing_at(e("babylon-esagila"), YearsBp::of_year(-1750)).is_some());
    assert!(standing_at(e("babylon-etemenanki"), YearsBp::of_year(-1200)).is_some());
    assert!((top("babylon-etemenanki", -1200) - 46.0).abs() < 1.5);
    assert!((top("babylon-etemenanki", -550) - 91.0).abs() < 1.5);
    assert!((top("babylon-etemenanki", -250) - 6.0).abs() < 1.5);
    assert!((top("babylon-esagila", -550) - 22.0).abs() < 1.5);
    assert!((top("babylon-ishtar-gate", -550) - 15.0).abs() < 1.5);
    assert!((top("babylon-ishtar-gate", 500) - 4.5).abs() < 1.5);
    assert!((top("babylon-ishtar-gate", 2000) - 12.0).abs() < 1.5);
    assert!((top("babylon-southern-palace", -550) - 20.0).abs() < 1.5);
    assert!((top("babylon-southern-palace", 2000) - 13.0).abs() < 1.5);
    assert!(standing_at(e("babylon-greek-theatre"), YearsBp::of_year(-550)).is_none());
    assert!((top("babylon-greek-theatre", -250) - 12.0).abs() < 1.5);
    // The highest terrace is 50 cubits up, with trees on it.
    assert!((33.0..38.0).contains(&top("babylon-hanging-gardens", -420)));
    assert!(top("babylon-hanging-gardens", 26) < 17.0);
}

/// The long sides of Babylon's monuments lie along the Processional Way, which runs a little west
/// of north, and the gardens open toward the palace.
#[test]
fn babylon_stands_along_its_processional_way() {
    use timefly_core::geo::{geo_to_render, latlon_to_geo};
    let e = |id: &str| shipped().entries.iter().find(|e| e.id == id).unwrap();
    for id in ["babylon-ishtar-gate", "babylon-southern-palace"] {
        assert_eq!(e(id).yaw_deg, 80.0, "{id}");
    }
    let at = |id: &str| {
        let [lat, lon] = e(id).anchor;
        geo_to_render(latlon_to_geo(lat, lon)).0
    };
    let garden = e("babylon-hanging-gardens");
    let north = geo_to_render(latlon_to_geo(garden.anchor[0] + 0.001, garden.anchor[1])).0
        - at("babylon-hanging-gardens");
    let east = geo_to_render(latlon_to_geo(garden.anchor[0], garden.anchor[1] + 0.001)).0
        - at("babylon-hanging-gardens");
    let (sin, cos) = garden.yaw_deg.to_radians().sin_cos();
    let front = north.normalize() * cos + east.normalize() * sin;
    // The gardens open toward the gate, across the way.
    let way = (at("babylon-ishtar-gate") - at("babylon-hanging-gardens")).normalize();
    assert!(front.dot(way) > 0.9);
}

#[test]
fn uqba_doors_stay_with_the_expanded_hall() {
    let original = at("uqba-mosque", 700);
    let expanded = at("uqba-mosque", 900);
    assert!(!occupied(&original, -23.4, 4., 32.));
    assert!(occupied(&expanded, -23.4, 4., 32.));
}

#[test]
fn nineveh_monuments_evolve_across_eras() {
    let e = |id: &str| shipped().entries.iter().find(|e| e.id == id).unwrap();
    let top = |id, year| {
        at(id, year)
            .triangles()
            .flatten()
            .fold(0.0_f32, |m, p| m.max(p.y))
    };
    assert!(standing_at(e("nineveh-sennacherib-palace"), YearsBp::of_year(-680)).is_some());
    assert!((top("nineveh-sennacherib-palace", -680) - 22.0).abs() < 1.5);
    assert!((top("nineveh-sennacherib-palace", -500) - 8.0).abs() < 1.5);
    assert!(standing_at(e("nineveh-ashurbanipal-palace"), YearsBp::of_year(-680)).is_none());
    assert!((top("nineveh-ashurbanipal-palace", -630) - 20.0).abs() < 1.5);
    assert!((top("nineveh-ashurbanipal-palace", -500) - 6.0).abs() < 1.5);
    assert!((top("nineveh-nebi-yunus", -680) - 18.0).abs() < 1.5);
    assert!((top("nineveh-nebi-yunus", -500) - 7.0).abs() < 1.5);
    assert!((top("nineveh-nebi-yunus", 1500) - 24.0).abs() < 1.5);
    assert!((top("nineveh-nebi-yunus", 2020) - 7.0).abs() < 1.5);
    assert!((top("nineveh-nergal-gate", -680) - 16.0).abs() < 1.5);
    assert!((top("nineveh-nergal-gate", -500) - 4.0).abs() < 1.5);
    assert!((top("nineveh-nergal-gate", 1980) - 14.0).abs() < 1.5);
}

#[test]
fn hattusa_thebes_zhengzhou_and_linzi_monuments_evolve_across_eras() {
    let e = |id: &str| shipped().entries.iter().find(|e| e.id == id).unwrap();
    let top = |id, year| {
        at(id, year)
            .triangles()
            .flatten()
            .fold(0.0_f32, |m, p| m.max(p.y))
    };
    assert!(standing_at(e("hattusa-buyukkale"), YearsBp::of_year(-1700)).is_none());
    assert!((top("hattusa-buyukkale", -1300) - 16.0).abs() < 1.5);
    assert!((top("hattusa-buyukkale", -1000) - 6.0).abs() < 1.5);
    assert!((top("hattusa-yerkapi", -1300) - 28.0).abs() < 1.5);
    assert!((top("hattusa-lion-gate", 2000) - 6.6).abs() < 1.5);
    assert!((top("thebes-luxor-temple", -1350) - 20.5).abs() < 1.5);
    assert!((top("thebes-luxor-temple", -1200) - 25.0).abs() < 1.5);
    assert!(standing_at(e("thebes-avenue-of-sphinxes"), YearsBp::of_year(-1000)).is_none());
    assert!((top("thebes-avenue-of-sphinxes", 1000) - 1.9).abs() < 1.5);
    assert!((top("thebes-ramesseum", -1200) - 22.0).abs() < 1.5);
    assert!((top("thebes-ramesseum", 0) - 14.0).abs() < 1.5);
    assert!(occupied(&at("thebes-medinet-habu", -1100), 146., 10., -11.));
    assert!(!occupied(&at("thebes-malkata", -1000), -60., 6., -20.));
    assert!(occupied(
        &at("zhengzhou-palace-platforms", -1500),
        -40.,
        1.,
        -30.
    ));
    assert!((top("linzi-huangongtai", 1000) - 14.0).abs() < 1.5);
    assert!(standing_at(e("linzi-jixia-academy"), YearsBp::of_year(-400)).is_none());
}

#[test]
fn mari_amarna_caral_and_knossos_monuments_evolve_across_eras() {
    let e = |id: &str| shipped().entries.iter().find(|e| e.id == id).unwrap();
    let top = |id, year| {
        at(id, year)
            .triangles()
            .flatten()
            .fold(0.0_f32, |m, p| m.max(p.y))
    };
    // Zimri-Lim's palace rises over the Early Dynastic one, then Hammurabi burns it.
    assert!((top("mari-royal-palace", -2400) - 9.0).abs() < 1.5);
    assert!((top("mari-royal-palace", -1780) - 12.0).abs() < 1.5);
    assert!((top("mari-royal-palace", -1500) - 4.5).abs() < 1.5);
    // Akhetaten stands for barely a generation.
    assert!(standing_at(e("amarna-great-aten-temple"), YearsBp::of_year(-1400)).is_none());
    assert!((top("amarna-great-aten-temple", -1340) - 10.0).abs() < 1.5);
    assert!((top("amarna-great-aten-temple", -1000) - 1.5).abs() < 1.5);
    assert!(occupied(&at("amarna-great-palace", -1340), 10., 8., 30.));
    assert!(!occupied(&at("amarna-great-palace", -1000), 10., 8., 30.));
    // Caral's pyramid climbs 28 m above its sunken circular plaza.
    assert!((top("caral-piramide-mayor", -2500) - 29.0).abs() < 1.5);
    assert!(standing_at(e("caral-galeria"), YearsBp::of_year(-2550)).is_none());
    // Knossos: the Neopalatial east wing, the ruin, then Evans's concrete.
    assert!((top("knossos-palace", -1800) - 8.0).abs() < 1.5);
    assert!((top("knossos-palace", -1500) - 14.0).abs() < 1.5);
    assert!((top("knossos-palace", 1900) - 3.5).abs() < 1.5);
    assert!((top("knossos-palace", 1950) - 9.5).abs() < 1.5);
    assert!((top("knossos-little-palace", -1500) - 8.0).abs() < 1.5);
}

#[test]
fn mycenae_nimrud_khorsabad_and_catalhoyuk_monuments_evolve_across_eras() {
    let e = |id: &str| shipped().entries.iter().find(|e| e.id == id).unwrap();
    let top = |id, year| {
        at(id, year)
            .triangles()
            .flatten()
            .fold(0.0_f32, |m, p| m.max(p.y))
    };
    // The Lion Gate's relief stands over the passage from about 1250 BCE.
    assert!(standing_at(e("mycenae-lion-gate"), YearsBp::of_year(-1300)).is_none());
    assert!(!occupied(&at("mycenae-lion-gate", -1200), 0., 2., 0.));
    assert!(occupied(&at("mycenae-lion-gate", -1200), 0., 4.2, 0.));
    assert!((top("mycenae-treasury-of-atreus", 2000) - 14.0).abs() < 1.5);
    assert!((top("mycenae-palace", -1300) - 9.0).abs() < 1.5);
    // Nimrud: Ashurnasirpal's throne room, the ruin, the rubble of 2015.
    assert!((top("nimrud-northwest-palace", -800) - 13.0).abs() < 1.5);
    assert!((top("nimrud-northwest-palace", 1950) - 3.5).abs() < 1.5);
    assert!((top("nimrud-northwest-palace", 2020) - 2.0).abs() < 1.5);
    // Khorsabad's palace terrace and its painted ziggurat.
    assert!((top("khorsabad-palace", -710) - 36.0).abs() < 1.5);
    assert!(occupied(&at("khorsabad-palace", -710), 0., 6., 0.));
    assert!((top("khorsabad-palace", 0) - 28.0).abs() < 1.5);
    // Çatalhöyük's East Mound grows house on house into its tell.
    assert!(top("catalhoyuk-east-mound", -7000) < top("catalhoyuk-east-mound", -6600));
    assert!((top("catalhoyuk-east-mound", -5000) - 20.0).abs() < 1.5);
    assert!((top("catalhoyuk-east-mound", 2020) - 26.0).abs() < 1.5);
    assert!(standing_at(e("catalhoyuk-west-mound"), YearsBp::of_year(-6500)).is_none());
}

#[test]
fn historic_quarters_change_shape_at_the_catalogue_boundaries() {
    // Probe one architectural feature on either side of each change.
    for (id, year, [x, y, z], added) in [
        ("uqba-mosque", 836, [57., 22., 0.], true),
        ("chua-cau", 1653, [0., 4., -4.], true),
        ("wat-xieng-thong", 1962, [-8., 8., 17.], true),
        ("fifty-five-windows", 1754, [-24., 6., 18.], true),
        ("jaisalmer-raj-mahal", 1700, [0., 18., -10.], true),
        ("rishengchang", 1823, [29., 6., 0.], true),
        ("hwangnyongsa", 1238, [-18., 50., 0.], false),
        ("ghadames-roofs", 1500, [10., 7., 7.], true),
        ("djenne-market", 1861, [0., 7., 8.], true),
        ("beit-al-ajaib", 2020, [8.6, 28., 21.], false),
        ("harar-jugol", 1900, [0., 8., -16.], true),
        ("sao-sebastiao", 1583, [0., 8., 32.], true),
        ("pont-faidherbe", 1897, [0., 4., 0.], true),
        ("ollanta-temple-hill", 1500, [47., 37., 1.], true),
        ("al-qarawiyyin", 1143, [0., 5., 38.], true),
        ("qorikancha", 1533, [0., 10., 23.], false),
        ("lamu-fort", 1821, [0., 9., 16.], true),
        ("taos-north", 1540, [3., 11., -10.], true),
        ("acoma-rows", 1599, [-12., 4., -32.], false),
        ("uxmal-magician", 950, [0., 24., 0.], true),
        ("palenque-palace", 750, [-11., 20., -11.], true),
        ("chan-chan-bandelier", 1470, [-141., 5., -108.], false),
        ("spruce-tree-house", 1290, [5., 1.4, 6.], false),
        ("tetitla", 650, [1., 5., 1.], false),
        ("tikal-central-acropolis", 950, [0., 17., -35.], false),
    ] {
        assert_eq!(
            occupied(&at(id, year - 1), x, y, z),
            !added,
            "{id} before {year}"
        );
        assert_eq!(occupied(&at(id, year), x, y, z), added, "{id} in {year}");
    }
}

#[test]
fn famous_buildings_keep_what_people_know_them_by() {
    // Pisa's tower, its foot at x = -29.1, leans south (-x), and was drawn 0.5 degrees back
    // upright by 2001.
    let lean = |year: i32| {
        let m = at("pisa-campo-dei-miracoli", year);
        let top = m.triangles().flatten();
        let top: Vec<_> = top.filter(|p| p.y > 54. && p.z > 90.).collect();
        -29.1 - top.iter().map(|p| p.x).sum::<f32>() / top.len() as f32
    };
    assert!(lean(1950) > lean(2026) + 0.2);
    assert!((3. ..5.).contains(&lean(2026)), "{}", lean(2026));
    // Filarete's tower over the Sforza gate is missing between 1521 and 1905.
    for (year, stands) in [(1510, true), (1700, false), (1991, true)] {
        let m = at("milan-sforza-castle", year);
        assert_eq!(occupied(&m, 1.7, 42., 80.6), stands, "{year}");
    }
    // The fly passes under the One Pillar Pagoda's shrine.
    assert!(!occupied(&at("one-pillar-pagoda", 2026), 2., 1.6, 0.));
    // The fallen front of the House of Wonders took its clock tower with it.
    assert!(occupied(&at("beit-al-ajaib", 2000), 8.6, 28., 21.));
}

#[test]
fn isfahans_square_is_open_ground_between_its_shops() {
    for (year, storeys) in [(1600, 1), (1655, 2), (2026, 2)] {
        let square = at("naqsh-e-jahan", year);
        // Nothing stands on the open ground between the rows of trees.
        for x in [-200., -100., 0., 100., 200.] {
            for z in [-40., 3.5, 40.] {
                assert!(!occupied(&square, x, 2., z), "{year} {x} {z}");
            }
        }
        // Shops on every side, two storeys of them once they were rebuilt.
        for [x, z] in [[-269., 60.], [256., 60.], [100., -84.], [100., 91.]] {
            assert!(occupied(&square, x, 3., z), "{year} {x} {z}");
            assert_eq!(occupied(&square, x, 8., z), storeys == 2, "{year} {x} {z}");
        }
    }
    // The Shah Mosque's gate stands in a gap in the south range, and the bazaar's gate looks
    // south: its arch is open towards the square and walled behind.
    let square = at("naqsh-e-jahan", 1655);
    assert!(occupied(&at("naqsh-e-jahan", 1600), -269., 3., 0.));
    assert!(!occupied(&square, -269., 3., 0.));
    assert!(!occupied(&square, 254.5, 4., 6.5) && occupied(&square, 260., 4., 6.5));
    // The palace's tower rises behind its terrace only in the second stage.
    assert!(occupied(&square, -67.5, 30., -92.));
    assert!(!occupied(&at("naqsh-e-jahan", 1600), -67.5, 30., -92.));
    let mosque = shipped()
        .entries
        .iter()
        .find(|e| e.id == "sheikh-lotfollah");
    assert!(standing_at(mosque.unwrap(), YearsBp::of_year(1600)).is_none());
    assert!(occupied(&at("sheikh-lotfollah", 1655), 0., 24., 1.));
}

use super::*;

/// A file of one box: `rows × cols` samples from `f(i, j)`.
fn file(
    south_as: i32,
    west_as: i32,
    step_as: u16,
    rows: u16,
    cols: u16,
    feather_m: f32,
    f: impl Fn(usize, usize) -> i16,
) -> Vec<u8> {
    let mut raw = Vec::new();
    for i in 0..rows as usize {
        for j in 0..cols as usize {
            raw.extend_from_slice(&f(i, j).to_le_bytes());
        }
    }
    let frame =
        ruzstd::encoding::compress_to_vec(&raw[..], ruzstd::encoding::CompressionLevel::Fastest);
    let mut out = b"TFRELIEF".to_vec();
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&1u32.to_le_bytes());
    out.push(4);
    out.extend_from_slice(b"test");
    out.extend_from_slice(&south_as.to_le_bytes());
    out.extend_from_slice(&west_as.to_le_bytes());
    out.extend_from_slice(&step_as.to_le_bytes());
    out.extend_from_slice(&rows.to_le_bytes());
    out.extend_from_slice(&cols.to_le_bytes());
    out.extend_from_slice(&feather_m.to_le_bytes());
    out.extend_from_slice(&(frame.len() as u32).to_le_bytes());
    out.extend_from_slice(&frame);
    out
}

#[test]
fn a_box_reads_bilinearly_and_fades_in_from_its_edge() {
    // 1° square at 10°N 20°E, 6′ steps, residual = 10 × row + col.
    let bytes = file(36_000, 72_000, 360, 11, 11, 3000.0, |i, j| {
        (10 * i + j) as i16
    });
    let r = FineRelief::parse(&bytes).expect("parses");
    let b = &r.boxes[0];
    assert_eq!((b.rows, b.cols, b.id.as_str()), (11, 11, "test"));
    assert!((b.north() - 11.0).abs() < 1e-12 && (b.east() - 21.0).abs() < 1e-12);
    // Well inside: the bilinear value, at full weight.
    let v = r.residual_m(10.55, 20.35);
    assert!((v - (55.0 + 3.5)).abs() < 1e-9, "{v}");
    // On the edge nothing; outside nothing; a feather's width in, all of it.
    assert_eq!(r.residual_m(10.0, 20.5), 0.0);
    assert_eq!(r.residual_m(9.99, 20.5), 0.0);
    let inside = 3000.0 / 111_195.0 + 1e-6;
    let v = r.residual_m(10.0 + inside, 20.5);
    assert!((v - (10.0 * inside / 0.1 + 5.0)).abs() < 1e-6, "{v}");
    let half = r.residual_m(10.0 + inside / 2.0, 20.5);
    assert!(half > 0.0 && half < 5.0 + 10.0 * inside / 0.2, "{half}");
    // The direction form agrees, and is 0 far away.
    let dir = |lat: f64, lon: f64| geo_to_render(latlon_to_geo(lat, lon));
    assert!((r.residual_at(dir(10.55, 20.35)) - 58.5).abs() < 1e-6);
    assert_eq!(r.residual_at(dir(-40.0, 100.0)), 0.0);
}

#[test]
fn a_bad_file_is_refused() {
    let good = file(0, 0, 6, 3, 3, 0.0, |_, _| 0);
    assert!(FineRelief::parse(&good).is_ok());
    let mut magic = good.clone();
    magic[0] = b'X';
    assert!(FineRelief::parse(&magic).is_err());
    assert!(FineRelief::parse(&good[..good.len() - 3]).is_err());
    let mut tail = good.clone();
    tail.push(0);
    assert!(FineRelief::parse(&tail).is_err());
    assert!(FineRelief::parse(&file(0, 0, 6, 1, 3, 0.0, |_, _| 0)).is_err());
}

/// The shipped Grand Canyon box lowers the Colorado's bed and raises the rims the
/// one-arcminute ground smoothed (GLO-30 against ETOPO 2022, 2026-12-11), and leaves the
/// plateau far from the canyon alone.
#[test]
fn the_grand_canyon_box_deepens_the_canyon_and_raises_its_rims() {
    let r = shipped();
    assert!(r.boxes.iter().any(|b| b.id == "grand-canyon"));
    let at = |lat, lon| r.residual_m(lat, lon);
    assert!(at(36.1006, -112.0950) < -200.0, "Colorado at Phantom Ranch");
    assert!(at(36.0657, -112.1175) > 250.0, "Yavapai Point");
    assert!(at(36.1977, -112.0526) > 250.0, "North Rim lodge");
    assert!(at(35.75, -112.5).abs() < 30.0, "Coconino Plateau");
    assert_eq!(at(40.0, -105.0), 0.0);
}

/// The Mount Olympus box raises the summit the one-arcminute ground smoothed into a dome and
/// cuts the deep valley north-west of it (GLO-30: 1,341 m, 2.8 km off).
#[test]
fn the_olympus_box_raises_the_summit_and_cuts_its_valleys() {
    let r = shipped();
    assert!(r.residual_m(40.0855, 22.3587) > 200.0, "Mytikas");
    assert!(r.residual_m(40.0817, 22.3500) > 300.0, "Skolio");
    assert!(r.residual_m(40.1033, 22.3267) < -200.0, "valley");
}

/// La Paz's box puts back the edge of El Alto's plateau, whose 400 m the one-arcminute ground
/// spread over 5 km, not 2 (GLO-30 against ETOPO 2022, 2026-12-24): the edge east of the airport
/// stands higher, the bowl under it lower, and the runway stays where it was.
#[test]
fn the_la_paz_box_raises_the_edge_of_el_alto_and_lowers_the_bowl() {
    let r = shipped();
    let at = |lat, lon| r.residual_m(lat, lon);
    assert!(at(-16.513, -68.155) > 100.0, "the plateau's edge");
    assert!(at(-16.513, -68.125) < -50.0, "the bowl below it");
    assert!(at(-16.5127, -68.2110).abs() < 5.0, "the runway's west end");
    assert!(at(-16.5139, -68.1735).abs() < 25.0, "its east end");
    assert!(at(-16.55, -68.27).abs() < 5.0, "the Altiplano");
}

/// The three Balkan boxes: Kotor's shore comes down to the sea under its mountains, the Drina's
/// bed down between its hills at Višegrad, and Gjirokastër's castle stands on a ridge.
#[test]
fn the_balkan_boxes_cut_the_bay_and_the_valleys() {
    let r = shipped();
    assert!(r.residual_m(42.4242, 18.7690) < -200.0, "Kotor's quay");
    assert!(
        r.residual_m(43.7822, 19.2880) < -80.0,
        "Drina at the bridge"
    );
    let ridge = r.residual_m(40.0733, 20.1400);
    assert!(
        ridge > r.residual_m(40.0760, 20.1375),
        "Gjirokastër's ridge"
    );
}

#[test]
fn the_caucasus_boxes_cut_the_gorges_and_lift_the_hills() {
    let r = shipped();
    assert!(r.residual_m(41.8384, 44.7334) > 40.0, "Jvari's hill");
    assert!(
        r.residual_m(41.8424, 44.7210) < -60.0,
        "Mtskheta by the rivers"
    );
    assert!(r.residual_m(40.14044, 44.8185) < -200.0, "Geghard's ravine");
    assert!(r.residual_m(42.9148, 43.0084) < -200.0, "Ushguli's valley");
}

#[test]
fn the_west_african_boxes_lift_the_plateaus() {
    let r = shipped();
    let sukur = r.residual_m(10.7344, 13.5727);
    assert!(sukur > r.residual_m(10.7344, 13.5400), "Sukur's plateau");
    assert!(r.residual_m(10.9015, 13.7933) != 0.0, "Diy-Gid-Biy's ridge");
}

#[test]
fn the_simien_box_drops_the_ground_below_the_edge() {
    let r = shipped();
    let (edge, foot) = (
        r.residual_m(13.2455, 38.0778),
        r.residual_m(13.2455, 38.0700),
    );
    assert!(foot < edge - 100.0, "Jinbar: {foot} m under {edge} m");
}

#[test]
fn the_indian_ocean_boxes_raise_their_hills() {
    let r = shipped();
    let le_morne = r.residual_m(-20.4545, 57.3235);
    assert!(le_morne > 60.0, "Le Morne Brabant: {le_morne} m");
    let rova = r.residual_m(-18.7605, 47.5623);
    assert!(rova > 60.0, "Ambohimanga: {rova} m");
}

#[test]
fn the_meintjieskop_box_raises_the_ridge_behind_the_union_buildings() {
    let r = shipped();
    let ridge = r.residual_m(-25.7385, 28.2119);
    assert!(ridge > 20.0, "Meintjieskop: {ridge} m");
}

/// The lake bed that Xochimilco's canals are dug in lies level, and the Gokase runs far below the
/// rim at Takachiho.
#[test]
fn the_boating_boxes_level_xochimilco_and_cut_the_takachiho_gorge() {
    let r = shipped();
    let lake_bed = r.residual_m(19.2665, -99.0940);
    assert!(lake_bed != 0.0, "Xochimilco: {lake_bed} m");
    let [river, rim] = [(32.7016, 131.3009), (32.7016, 131.3030)].map(|(a, o)| r.residual_m(a, o));
    assert!(rim - river > 25.0, "Takachiho: {river} m, {rim} m");
}

#[test]
fn the_fonserannes_box_gives_the_locks_their_slope() {
    let r = shipped();
    let [top, foot] = [(43.3300, 3.1983), (43.3313, 3.2015)].map(|(a, o)| r.residual_m(a, o));
    assert!(top - foot > 4.0, "Fonserannes: {top} m, {foot} m");
}

/// Boxes for a spur or a cliff in low country, where the coarse ground is out by less.
const LOW_HILLS: [&str; 9] = [
    "derbent",
    "bandiagara",
    "cidade-velha",
    "sukur",
    "ambohimanga",
    "le-morne",
    "port-louis",
    "moroni",
    "xochimilco",
];

/// Towns whose hills the coarse ground levels: their boxes raise more than they cut.
const HILL_TOWNS: [&str; 15] = [
    "barcelona",
    "hong-kong",
    "porto",
    "mecca",
    "xiamen",
    "chongqing",
    "nagasaki",
    "santander",
    "istanbul",
    "lisbon",
    "rome",
    "athens",
    "seoul",
    "bogota",
    "lake-texcoco",
];

/// Great waterfalls whose gorges are only as deep as their falls and rapids.
const LOW_FALLS: [&str; 46] = [
    "niagara",
    "iguazu",
    "hvita",
    "dettifoss",
    "rhine-falls",
    "murchison-falls",
    "kalandula",
    "epupa",
    "augrabies",
    "detian",
    "hukou",
    "khone-phapheng",
    "shoshone",
    "montmorency",
    "ruacana",
    "cornet",
    "shivanasamudra",
    "paulo-afonso",
    "zongo",
    "grand-falls",
    "kongou",
    "kiubo",
    "churchill-falls",
    "missouri-falls",
    "shawinigan-falls",
    "exploits-falls",
    "elizabeth-falls",
    "dynkur",
    "couto-magalhaes",
    "fundy-falls",
    "limestone-falls",
    "granite-falls",
    "sarpsfossen",
    "cohoes-falls",
    "jari-falls",
    "juanacatlan",
    "chunchanakatte",
    "minneapolis-falls",
    "potomac-falls",
    "willamette-falls",
    "parry-falls",
    "mbouto-falls",
    "eutobarima",
    "ngonye-falls",
    "awash-falls",
    "pit-falls",
];

/// Every shipped box deepens a canyon or valley by hundreds of metres somewhere, and meets the coarse
/// ground on its edge: its corners take nothing, so no box shows as a step.
#[test]
fn every_shipped_box_deepens_its_canyon_and_meets_the_ground_on_its_edge() {
    let r = shipped();
    assert_eq!(r.boxes.len(), 136);
    for b in &r.boxes {
        let deepest = b.resid().iter().copied().min().unwrap_or(0);
        let least = if LOW_HILLS.contains(&b.id.as_str()) {
            -90
        } else {
            -200
        };
        // A box may instead put back a ridge that the coarse ground smooths away.
        let highest = b.resid().iter().copied().max().unwrap_or(0);
        let ridge = matches!(b.id.as_str(), "meintjieskop" | "queribus") && highest > 150;
        // Or a gentle slope that eight locks stand on, where a few metres count.
        let slope = b.id == "fonserannes" && highest > 30;
        // Or a river's valley through a city on the plain, 50 m under its streets.
        let valley = b.id == "edmonton" && deepest < -50;
        let gorge = LOW_FALLS.contains(&b.id.as_str()) && deepest < -20;
        let hills = HILL_TOWNS.contains(&b.id.as_str()) && highest > 75;
        assert!(
            deepest < least || ridge || slope || valley || gorge || hills,
            "{}: deepest {deepest} m, highest {highest} m",
            b.id
        );
        for (lat, lon) in [
            (b.south, b.west),
            (b.south, b.east()),
            (b.north(), b.west),
            (b.north(), b.east()),
        ] {
            assert_eq!(r.residual_m(lat, lon), 0.0, "{} at {lat}, {lon}", b.id);
        }
    }
}

/// The North Saskatchewan runs far under Edmonton's downtown, whose edge drops to its flats.
#[test]
fn the_edmonton_box_cuts_the_river_valley_under_the_city() {
    let r = shipped();
    let river = r.residual_m(53.5310, -113.5107);
    let downtown = r.residual_m(53.5430, -113.4950);
    assert!(river < -30.0, "under the High Level Bridge: {river} m");
    assert!(downtown > 5.0, "Jasper Avenue: {downtown} m");
}

/// The hills Barcelona's outdoor escalators climb stand up from the plain again.
#[test]
fn the_barcelona_box_raises_the_hills_behind_the_city() {
    let r = shipped();
    let at = |lat, lon| r.residual_m(lat, lon);
    assert!(at(41.4186, 2.1617) > 60.0, "the Turó de la Rovira");
    assert!(at(41.4140, 2.1510) > 25.0, "Park Güell's hill");
    assert!(at(41.3890, 2.1650).abs() < 15.0, "the Eixample");
}

#[test]
fn the_track_5_city_hills_stand_above_the_coarse_ground() {
    let r = shipped();
    let at = |lat, lon| r.residual_m(lat, lon);
    assert!(at(-22.9519, -43.2105) > 200.0, "Corcovado");
    assert!(at(-22.9486, -43.1566) > 100.0, "Sugarloaf");
    assert!(at(41.0278, 29.0686) > 80.0, "Büyük Çamlıca");
    assert!(at(38.7139, -9.1334) > 35.0, "Castelo de São Jorge");
    assert!(at(41.9242, 12.4517) > 50.0, "Monte Mario");
    assert!(at(37.9818, 23.7433) > 80.0, "Mount Lycabettus");
    assert!(at(37.5512, 126.9882) > 120.0, "Namsan");
    assert!(at(-33.9628, 18.4098) > 300.0, "Table Mountain");
    assert!(at(4.6056, -74.0555) > 150.0, "Monserrate");
    assert!(at(19.4414, -99.0825) > 25.0, "Peñón de los Baños");
}

#[test]
fn a_region_reads_only_the_boxes_near_it_and_decodes_none_it_does_not_read() {
    let relief = FineRelief::parse_lazy(bytes()).unwrap();
    let at = |lat: f64, lon: f64| geo_to_render(latlon_to_geo(lat, lon));
    let id = |i: &usize| relief.boxes[*i].id.as_str();
    // The Alps (journey_bench's dive) reach their two waterfalls; the Grand Canyon's region its own box.
    let mut alps: Vec<&str> = relief
        .near(at(46.5, 10.0), 262_000.0)
        .iter()
        .map(id)
        .collect();
    alps.sort_unstable();
    assert_eq!(alps, ["doubs-falls", "krimml", "rhine-falls"]);
    assert!(relief.near(at(-30.0, -30.0), 262_000.0).is_empty());
    let gc: Vec<&str> = relief
        .near(at(36.1, -112.1), 262_000.0)
        .iter()
        .map(id)
        .collect();
    assert!(
        gc.contains(&"grand-canyon") && !gc.contains(&"verdon"),
        "{gc:?}"
    );
    // Nothing is decoded until a read lands in a box, and then only that box.
    assert!(relief.boxes.iter().all(|b| b.decoded.get().is_none()));
    let only = relief.near(at(36.1, -112.1), 262_000.0);
    assert_eq!(relief.residual_at_in(&only, at(46.5, 10.0)), 0.0);
    assert!(relief.boxes.iter().all(|b| b.decoded.get().is_none()));
    assert!(relief.residual_at_in(&only, at(36.1006, -112.095)) < -200.0);
    let decoded: Vec<&str> = relief
        .boxes
        .iter()
        .filter(|b| b.decoded.get().is_some())
        .map(|b| b.id.as_str())
        .collect();
    assert_eq!(decoded, ["grand-canyon"]);
}

/// Xochimilco's lake bed lies level at 2,240 m, where every mountain gets made-up ridges; a gorge
/// keeps its rough walls, and the lake bed's own box hands over to the hills round it.
#[test]
fn only_an_old_lake_bed_goes_without_the_mountains_detail() {
    let relief = FineRelief::parse_lazy(bytes()).unwrap();
    let levelled = |lat: f64, lon: f64| {
        let dir = geo_to_render(latlon_to_geo(lat, lon));
        relief.levelled_at_in(&relief.near(dir, 200_000.0), dir)
    };
    assert_eq!(levelled(19.2665, -99.094), 1.0, "the canals");
    assert_eq!(levelled(19.4326, -99.1332), 1.0, "Zócalo in lake-texcoco");
    assert_eq!(levelled(36.1006, -112.095), 0.0, "the Grand Canyon");
    assert_eq!(levelled(20.0, -99.094), 0.0, "off the box");
    for id in LAKE_BEDS {
        let b = relief.boxes.iter().find(|b| b.id == id).expect(id);
        assert_eq!(
            levelled(b.south, 0.5 * (b.west + b.east())),
            0.0,
            "{id}'s edge"
        );
    }
}

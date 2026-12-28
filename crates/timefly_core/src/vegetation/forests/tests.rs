use super::*;

const PRESENT: YearsBp = YearsBp(0.0);

fn age(year: i32) -> YearsBp {
    YearsBp::of_year(year)
}

/// The maps are the 1992 and 2020 ones, and the stops read the nearest within reach.
#[test]
fn stops_read_the_nearest_map_within_reach() {
    assert_eq!(map_years(), &[CalendarYear(1992), CalendarYear(2020)]);
    assert_eq!(map_for(age(1991)), Some(CalendarYear(1992)));
    assert_eq!(map_for(PRESENT), Some(CalendarYear(2020)));
    assert_eq!(map_for(age(1929)), None);
    assert_eq!(map_for(age(1776)), None);
}

/// Places whose forests everyone knows: the map holds them, and their kind of trees.
#[test]
fn named_forests_hold_their_cover_and_kind() {
    for year in [CalendarYear(1992), CalendarYear(2020)] {
        // The Black Forest's fir and spruce.
        let black = at(year, 48.2, 8.2);
        assert!(
            black.cover >= 0.6 && black.needle >= 0.6,
            "{year:?} {black:?}"
        );
        assert!(black.larch() < 0.1, "{year:?} {black:?}");
        // The Amazon between the Juruá and the Purus: closed evergreen broadleaf forest.
        let amazon = at(year, -5.0, -65.0);
        assert!(amazon.cover >= 0.8, "{year:?} {amazon:?}");
        assert!(
            amazon.needle < 0.1 && amazon.deciduous < 0.2,
            "{year:?} {amazon:?}"
        );
        // The larch taiga west of Yakutsk.
        let taiga = at(year, 61.0, 128.0);
        assert!(
            taiga.cover >= 0.3 && taiga.larch() >= 0.6,
            "{year:?} {taiga:?}"
        );
        // The Beauce's wheat and Iowa's maize: open fields.
        for (lat, lon) in [(48.3, 1.8), (42.0, -93.5)] {
            assert!(at(year, lat, lon).cover < 0.05, "{year:?} {lat} {lon}");
        }
        // The Sahara has no tile at all.
        assert_eq!(at(year, 23.0, 10.0), Forest::default());
    }
}

/// Rondônia's forest was cleared along its roads between the two maps.
#[test]
fn rondonia_loses_its_forest_between_the_maps() {
    let (then, now) = (
        at(CalendarYear(1992), -10.0, -62.5),
        at(CalendarYear(2020), -10.0, -62.5),
    );
    assert!(then.cover >= 0.6, "{then:?}");
    assert!(now.cover <= then.cover - 0.3, "{then:?} {now:?}");
}

/// A texel's bytes: the stop's own cover at a map's stop, the 1992 kind at older Holocene
/// stops, nothing before the Holocene.
#[test]
fn texels_carry_cover_at_map_stops_and_kind_through_the_holocene() {
    let (lat, lon) = (48.2, 8.2);
    let (now, flags) = of_texel(texel(PRESENT, lat, lon, 300.0));
    assert_eq!(flags, FOREST_COVER | FOREST_KIND);
    let map = at(CalendarYear(2020), lat, lon);
    assert!((now.cover - map.cover).abs() < 0.01, "{now:?} {map:?}");
    assert!((now.needle - map.needle).abs() < 0.01, "{now:?} {map:?}");

    let (old, flags) = of_texel(texel(age(1776), lat, lon, 300.0));
    assert_eq!(flags, FOREST_KIND);
    assert_eq!(old.cover, 0.0);
    assert!(old.needle >= 0.6, "{old:?}");

    assert_eq!(texel(YearsBp(20_000.0), lat, lon, 300.0), FOREST_NONE);
    // Open fields carry no kind to borrow.
    assert_eq!(of_texel(texel(age(1776), 48.3, 1.8, 300.0)).1, 0);
}

/// A texel carries its trees' height above the flags at every Holocene stop, whatever the
/// flags; the flags read back without it.
#[test]
fn texels_carry_the_trees_height_through_the_holocene() {
    use crate::vegetation::tree_heights;
    let (lat, lon) = (48.2, 8.2);
    let want = tree_heights::at(lat, lon)
        .expect("the Black Forest's trees")
        .round();
    for stop in [PRESENT, age(1776), YearsBp(9_000.0)] {
        let t = texel(stop, lat, lon, 300.0);
        assert_eq!(texel_height_m(t), Some(want), "{stop:?}");
        assert_eq!(of_texel(t).1 & !FOREST_FLAG_BITS, 0);
    }
    assert_eq!(
        texel_height_m(texel(YearsBp(20_000.0), lat, lon, 300.0)),
        None
    );
    // Tall stands clamp to what the byte holds.
    let tall = [0, 0, 0, FOREST_COVER | (u8::MAX << FOREST_HEIGHT_SHIFT)];
    assert_eq!(texel_height_m(tall), Some(FOREST_HEIGHT_MAX_M));
    assert_eq!(of_texel(tall).1, FOREST_COVER);
    const { assert!(FOREST_HEIGHT_MAX_M >= 60.0) };
}

/// The open share falls to none at a closed forest, and a cell's mean lies between its
/// texels' shares.
#[test]
fn open_ground_is_what_the_forest_leaves() {
    assert_eq!(open_share(0.0), 1.0);
    assert_eq!(open_share(CLOSED_COVER), 0.0);
    assert_eq!(open_share(0.9), 0.0);
    assert!((open_share(CLOSED_COVER / 2.0) - 0.5).abs() < 1e-9);
    let mut means = OpenMeans::new(CalendarYear(2020));
    assert!(means.at(-5.0, -65.0) < 0.1);
    assert!(means.at(48.3, 1.8) > 0.8);
    let rondonia = means.at(-10.0, -62.5);
    assert!((0.1..0.9).contains(&rondonia), "{rondonia}");
}

/// The bilinear read blends the cover and weights the kind by it, so a forest's edge keeps its
/// kind of trees.
#[test]
fn reads_blend_cover_and_keep_the_kind_at_edges() {
    let map = map();
    let m = &map.cells;
    let year = map.year_index(CalendarYear(2020));
    let n = m.per_deg as f64;
    // A forest cell beside open ground, west from the Black Forest into the Rhine plain.
    let (j, mut i) = (((48.2 + 90.0) * n) as i64, ((8.2 + 180.0) * n) as i64);
    let mut found = None;
    for _ in 0..120 {
        let (a, b) = (
            Forest::of_byte(m.byte(year, i, j)),
            Forest::of_byte(m.byte(year, i - 1, j)),
        );
        if a.cover >= 0.2 && b.cover < 0.05 {
            found = Some((b, a, i - 1));
            break;
        }
        i -= 1;
    }
    let (west, east, i) = found.expect("the Black Forest's western edge");
    // Halfway between the two cells' centres.
    let lon = (i as f64 + 1.0) / n - 180.0;
    let lat = (j as f64 + 0.5) / n - 90.0;
    let mid = map.at(year, lat, lon);
    let cover = (west.cover + east.cover) / 2.0;
    let needle = (west.cover * west.needle + east.cover * east.needle) / (2.0 * cover);
    assert!(
        (mid.cover - cover).abs() < 1e-6,
        "{mid:?} {west:?} {east:?}"
    );
    assert!(
        (mid.needle - needle).abs() < 1e-6,
        "{mid:?} {west:?} {east:?}"
    );
    // Half the forest, and the forest's own kind of trees.
    if west.cover == 0.0 {
        assert!(
            (mid.deciduous - east.deciduous).abs() < 1e-6,
            "{mid:?} {east:?}"
        );
    }
}

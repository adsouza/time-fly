//! Mapped buildings whose record is known to be wrong: their height, their form or
//! their year, or that they are buildings at all.
use timefly_core::deep_time::YearCe;

use super::{Layer, Row};

/// A church's form in the packs, under its own stone and roof.
const FORM_CHURCH: u8 = 5;

/// Put right the height or form of a building whose record holds another's.
///
/// - The Washington Hotel, 1 Broadway, New York (1854 to 1883): recorded with the 9 floors and
///   46 m of the Washington Building that replaced it. It was the Kennedy house of two tall
///   floors with two more added:
///   <https://daytoninmanhattan.blogspot.com/2012/07/lost-1745-kennedy-house-no-1-broadway.html>.
/// - St Paul's Chapel, New York (1766): a plain block 35 m tall, a height partway up its steeple.
///   18 m (estimated) is the ridge of the church.
/// - The four warehouses of the Matrix Global Logistics Park, Staten Island (2017 to 2019):
///   measured while they were being built, at 0, 2.4 and 4.3 m. They are let with 12.2 m (40 ft)
///   clear under the roof: <https://www.loopnet.com/Listing/586-Gulf-Ave-Staten-Island-NY/34585037>.
///   14 m (estimated) adds the roof and its parapet.
/// - Three houses in Ithaca, New York (1876): 15 floors, where the same survey gives 242 of their
///   neighbours 1.5.
pub(super) fn correct(row: &mut Row) {
    match row.id {
        10_785_694 => row.height = 16.,
        792_413_573 => (row.form, row.height) = (FORM_CHURCH, 18.),
        793_458_413 | 793_493_877 | 793_733_141 | 793_832_077 => row.height = 14.,
        8_454_671_404 | 8_454_671_640 | 8_454_671_716 => row.height = 4.5,
        _ => {}
    }
}

/// The height (m) of an ordinary house of old Paris that OpenHistoricalMap maps without one: the
/// 700 houses of the Île de la Cité and its bridges, from a plan of 1754. They had four and five
/// floors under a tiled roof, where a house of unknown height anywhere else stands 5 m tall.
pub(super) fn old_paris_m(row: &Row) -> Option<f32> {
    const WITHIN_E7: [[i32; 2]; 2] = [[23_200_000, 23_800_000], [488_400_000, 488_800_000]];
    let within = [row.lon, row.lat]
        .iter()
        .zip(WITHIN_E7)
        .all(|(at, [from, to])| (from..to).contains(at));
    // A yard's shed or privy stays low.
    const HOUSE_M2: f64 = 30.;
    (within && row.end < 1900. && row.height <= 0. && row.area_m2() >= HOUSE_M2).then(|| {
        let seed = (row.id ^ (row.id >> 32)) as u32;
        13. + 5. * timefly_core::settlement::sites::seed_unit_at(seed, 0, 1) as f32
    })
}

/// Whether a building's start date is not the year it was built, so that an early stop leaves it
/// out.
///
/// OpenStreetMap, before 1900: the Dutch building register writes 1005 where it knows no year,
/// which put 1,600 of Amsterdam's houses and warehouses, many of them on docks filled after 1857,
/// in the Middle Ages. Boston's First Church carries its congregation's year (1630) on the
/// building of 1868 in the Back Bay, which was water until then.
///
/// OpenHistoricalMap, before 1960: New York's and Ithaca's building surveys write 0 where they
/// know no year, which stood 730 of today's buildings, most of them on Staten Island and one of
/// them 65 m tall, there since Roman times.
pub(super) fn misdated(layer: Layer, row: &Row, year: YearCe) -> bool {
    const REGISTER_UNKNOWN_CE: YearCe = YearCe(1005.);
    const FIRST_CHURCH_BOSTON: u64 = 281_475_021_376_094;
    /// Dated to the first years BCE or CE by more than a bare 0: remains at Cartagena, and a
    /// monument in Slovakia.
    const ANCIENT: [u64; 4] = [795_198_781, 795_198_789, 795_198_793, 8_564_467_208];
    match layer {
        Layer::OsmBuildings => {
            year < YearCe(1900.0)
                && (YearCe(row.start) == REGISTER_UNKNOWN_CE || row.id == FIRST_CHURCH_BOSTON)
        }
        Layer::Buildings => {
            // One that ended in antiquity did stand in the year 0.
            year < YearCe(1960.0)
                && row.start == 0.
                && row.end > 1960.
                && !ANCIENT.contains(&row.id)
        }
        _ => false,
    }
}

/// Whether an OpenHistoricalMap "building" is no building: Berlin's fortress of 1650 is mapped as
/// two outlines of the whole belt of ramparts and bastions, 53 hectares, which would stand as two
/// flat-roofed blocks across the Spree (ways 198695171 and 198695172).
pub(super) fn earthwork(layer: Layer, row: &Row) -> bool {
    const WAY: u64 = 1;
    const BERLIN_FORTRESS: [u64; 2] = [198_695_171 * 4 + WAY, 198_695_172 * 4 + WAY];
    layer == Layer::Buildings && BERLIN_FORTRESS.contains(&row.id)
}

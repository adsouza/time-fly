//! Which crop a farm field grows at a place and date. Where and when each crop grew is in
//! `data/ecology/crops.json` (lat/lon boxes with dates, [`crate::ranges`]); the code keeps the
//! regional mixes (how often each crop wins). Wheat stands in for the other small grains
//! (barley, millet, sorghum).

use super::orchards::{FRUIT, packed};
use super::parcels::unit_hash;
use crate::deep_time::{YearCe, YearsBp};
use crate::geo::{geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo};
use crate::ranges::{Area, any};
use crate::region::frame::{EARTH_RADIUS_M, RegionFrame};
use serde::Deserialize;
use std::sync::LazyLock;

/// A field crop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Crop {
    Wheat,
    Corn,
    Rice,
    Sunflower,
    /// Bulb fields, a band of each colour ([`tulip_colour`]).
    Tulip,
    /// Damask roses, grown for their oil.
    Rose,
    /// Rapeseed, and India's mustard, in yellow flower.
    Rapeseed,
    /// Lavender and lavandin, in rows twice as far apart as other crops'.
    Lavender,
    /// Wheat run over with corn poppies.
    Poppy,
    /// Fruit trees in grass ([`super::orchards`]), and no rows sown.
    Orchard,
}

impl Crop {
    /// Every crop sown in rows, in discriminant order.
    pub const ALL: [Crop; 9] = [
        Crop::Wheat,
        Crop::Corn,
        Crop::Rice,
        Crop::Sunflower,
        Crop::Tulip,
        Crop::Rose,
        Crop::Rapeseed,
        Crop::Lavender,
        Crop::Poppy,
    ];

    /// Whether its grown fields are shown in flower.
    pub fn blooms(self) -> bool {
        !matches!(self, Crop::Wheat | Crop::Corn | Crop::Rice)
    }
}

/// `data/ecology/crops.json`: the places and dates of each crop.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CropTable {
    #[serde(rename = "about")]
    _about: String,
    pub farming: Vec<Area>,
    pub americas: Vec<Area>,
    pub native_maize: Vec<Area>,
    pub colonial_maize: Vec<Area>,
    pub colonial_wheat: Vec<Area>,
    pub no_farming_yet: Vec<Area>,
    pub paddy: Vec<Area>,
    pub old_world_maize: Vec<Area>,
    pub wheat: Vec<Area>,
    pub native_sunflower: Vec<Area>,
    pub sunflower: Vec<Area>,
    pub sunflower_belt: Vec<Area>,
    pub tulip: Vec<Area>,
    pub tulip_heart: Vec<Area>,
    pub rose: Vec<Area>,
    pub rapeseed: Vec<Area>,
    pub rapeseed_belt: Vec<Area>,
    pub lavender: Vec<Area>,
    pub poppy: Vec<Area>,
}

impl CropTable {
    /// Each list, named as in the file.
    pub fn lists(&self) -> [(&'static str, &[Area]); 19] {
        [
            ("farming", &self.farming),
            ("americas", &self.americas),
            ("native_maize", &self.native_maize),
            ("colonial_maize", &self.colonial_maize),
            ("colonial_wheat", &self.colonial_wheat),
            ("no_farming_yet", &self.no_farming_yet),
            ("paddy", &self.paddy),
            ("old_world_maize", &self.old_world_maize),
            ("wheat", &self.wheat),
            ("native_sunflower", &self.native_sunflower),
            ("sunflower", &self.sunflower),
            ("sunflower_belt", &self.sunflower_belt),
            ("tulip", &self.tulip),
            ("tulip_heart", &self.tulip_heart),
            ("rose", &self.rose),
            ("rapeseed", &self.rapeseed),
            ("rapeseed_belt", &self.rapeseed_belt),
            ("lavender", &self.lavender),
            ("poppy", &self.poppy),
        ]
    }
}

/// The shipped crop table, parsed once (a compiled-in table; its test checks it).
pub static CROPS: LazyLock<CropTable> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../../data/ecology/crops.json"))
        .unwrap_or_else(|e| panic!("data/ecology/crops.json: {e}"))
});

/// The seed of a field's `roll` for [`choose`], hashed with the field's key.
pub const SEED_CROP: u32 = 0xa7cc91;

/// Where in the regional mix's rolls the sunflower fields begin: past the maize, in what is
/// otherwise wheat's.
const SUNFLOWER_FROM: f32 = 0.65;
/// The share of the fields under sunflowers in the belts where they are a main crop (Ukraine,
/// southern Russia, the lower Danube, Thrace), where they are one crop among many, and in the
/// gardens of the peoples of North America before settlers came.
const SUNFLOWER_SHARES: [f32; 3] = [0.2, 0.08, 0.1];
/// The share of the fields under tulips in the strip behind the dunes from Leiden to Haarlem, and
/// where they are one crop among many. A third of them are in flower.
const TULIP_SHARES: [f32; 2] = [0.6, 0.25];
/// The share of the fields under roses in the valleys that grow them for their oil.
const ROSE_SHARE: f32 = 0.25;
/// The share of the fields under lavender on Provence's plateaus.
const LAVENDER_SHARE: f32 = 0.45;
/// Where in the rolls the rapeseed fields begin, clear of the sunflowers', and the share of the
/// fields under them where they are a main crop and where they are one among many.
const RAPESEED_FROM: f32 = 0.35;
const RAPESEED_SHARES: [f32; 2] = [0.28, 0.12];

/// Where in the rolls, among the last of the wheat's, the fields run over with poppies begin; the
/// share of them, and what weedkillers have left of it since [`WEEDKILLERS_FROM`].
const POPPY_FROM: f32 = 0.88;
const POPPY_SHARES: [f32; 2] = [0.1, 0.04];
const WEEDKILLERS_FROM: YearCe = YearCe(1950.0);

/// How far apart (m) the rows of lavender stand: every second row of a field.
pub const LAVENDER_ROW_M: f64 = 1.6;

/// How wide (m) a bulb field's bands of one colour are.
pub const TULIP_BAND_M: f64 = 16.0;
/// The colours a band of tulips comes in: red, yellow, pink, white, purple and orange.
pub const TULIP_COLOURS: usize = 6;
const SEED_TULIP: u32 = 0x7a11b5;

/// The contact table speaks from this year on: every American field before it is its own
/// people's.
const CONTACT_FROM: YearCe = YearCe(1500.0);

/// The colour (0 to [`TULIP_COLOURS`]) of the band of tulips `v` m across the rows of the field
/// of this `key`: `tulip_colour` in `terrain.wesl`.
pub fn tulip_colour(v: f64, key: [i32; 2]) -> usize {
    // Half a row (0.4 m) on, so that no row lies on the line between two bands.
    let band = ((v + 0.4) / TULIP_BAND_M).floor() as i32;
    let roll = unit_hash(
        [band.wrapping_add(key[0].wrapping_mul(31)), key[1]],
        SEED_TULIP,
    );
    ((roll * TULIP_COLOURS as f32) as usize).min(TULIP_COLOURS - 1)
}

/// The fields of `area` whose roll ([`SEED_CROP`]) falls in `rolls` are under `crop`, which
/// flowers, or are orchards.
#[derive(Clone, Copy, Debug)]
pub struct FlowerFields {
    pub crop: Crop,
    pub rolls: [f32; 2],
    pub area: &'static Area,
    /// An orchard's crowns' colour ([`packed`]).
    pub crowns: f32,
}

impl FlowerFields {
    fn grow(&self, lat: f64, lon: f64, roll: f32) -> bool {
        (self.rolls[0]..self.rolls[1]).contains(&roll) && self.area.covers(lat, lon)
    }
}

/// The orchards of the world at `age`, and its flower fields where `native` peoples of the
/// Americas or else settlers till the land. The first that a field falls in has it. Of the
/// flowers, none are on land that [`choose`] gives to rice.
pub fn flower_fields(age: YearsBp, native: bool) -> impl Iterator<Item = FlowerFields> {
    use Crop::*;
    let t = &*CROPS;
    let [belt, among, gardens] = SUNFLOWER_SHARES;
    let [heart, some] = TULIP_SHARES;
    let [main, minor] = RAPESEED_SHARES;
    let weedy = POPPY_SHARES[usize::from(age.date() >= WEEDKILLERS_FROM)];
    let sun = |share| [SUNFLOWER_FROM, SUNFLOWER_FROM + share];
    let rape = |share| [RAPESEED_FROM, RAPESEED_FROM + share];
    let orchards = FRUIT.orchards.iter().map(|o| FlowerFields {
        crop: Orchard,
        rolls: [0.0, o.share],
        area: &o.area,
        crowns: packed(o.crown()),
    });
    let flowers = [
        (Tulip, [0.0, heart], &t.tulip_heart, false),
        (Tulip, [0.0, some], &t.tulip, false),
        (Rose, [0.0, ROSE_SHARE], &t.rose, false),
        (Sunflower, sun(belt), &t.sunflower_belt, false),
        (Sunflower, sun(among), &t.sunflower, false),
        (Lavender, [0.0, LAVENDER_SHARE], &t.lavender, false),
        (Poppy, [POPPY_FROM, POPPY_FROM + weedy], &t.poppy, false),
        (Rapeseed, rape(main), &t.rapeseed_belt, false),
        (Rapeseed, rape(minor), &t.rapeseed, false),
        (Sunflower, sun(gardens), &t.native_sunflower, true),
    ]
    .into_iter()
    .filter(move |&(.., natives)| natives == native)
    .flat_map(|(crop, rolls, areas, _)| {
        areas.iter().map(move |area| FlowerFields {
            crop,
            rolls,
            area,
            crowns: 0.0,
        })
    });
    orchards.chain(flowers).filter(move |f| f.area.dated(age))
}

/// How far (m) from a region's centre its fields are painted in flower.
const PAINTED_M: f64 = 300_000.0;

/// Part of a region whose fields of the given rolls are under a flower, in local metres: its box
/// is `[west, north, east, south]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaintedFields {
    pub local_m: [f64; 4],
    pub rolls: [f32; 2],
    pub crop: Crop,
    /// An orchard's crowns' colour ([`packed`]).
    pub crowns: f32,
}

/// The part of `area` within [`PAINTED_M`] of `frame`'s centre in its local metres, `[west, north,
/// east, south]`, and how far off it is (m); `None` where there is none. It runs along the
/// meridians and parallels through its own middle and the centre.
pub(crate) fn box_near(frame: &RegionFrame, area: &Area) -> Option<([f64; 4], f64)> {
    let (lat, lon) = geo_to_latlon(render_to_geo(frame.center));
    let reach = (PAINTED_M / EARTH_RADIUS_M).to_degrees();
    let clip = |[lo, hi]: [f64; 2], at: f64, reach: f64| {
        let [lo, hi] = [lo.max(at - reach), hi.min(at + reach)];
        (lo < hi).then_some([lo, hi])
    };
    let [s, n] = clip(area.lat, lat, reach)?;
    let [w, e] = clip(area.lon, lon, reach / lat.to_radians().cos().max(0.2))?;
    let local = |lat, lon| frame.dir_to_local(geo_to_render(latlon_to_geo(lat, lon)));
    // The box's own middle, held to the part that is near.
    let (along, up) = ((w + e) / 2.0, (s + n) / 2.0);
    let [west, north, east, south] = [
        local(up, w)?.0,
        local(n, along)?.1,
        local(up, e)?.0,
        local(s, along)?.1,
    ];
    let away = f64::hypot(0f64.clamp(west, east), 0f64.clamp(north, south));
    Some(([west, north, east, south], away))
}

/// The orchards and flower fields of the region round `frame`'s centre at `age`, for the ground's
/// paint: the nearest `most`, and of two that meet the one first that [`choose`] puts first. Near
/// the edges of a box ([`box_near`]) it is out by a field or so from what [`choose`] says.
pub fn painted(frame: &RegionFrame, age: YearsBp, most: usize) -> Vec<PaintedFields> {
    let (lat, lon) = geo_to_latlon(render_to_geo(frame.center));
    let all = flower_fields(age, native_fields(age, lat, lon)).enumerate();
    let mut out: Vec<(f64, usize, PaintedFields)> = all
        .filter_map(|(first, f)| {
            let (local_m, away) = box_near(frame, f.area)?;
            let fields = PaintedFields {
                local_m,
                rolls: f.rolls,
                crop: f.crop,
                crowns: f.crowns,
            };
            Some((away, first, fields))
        })
        .collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out.truncate(most);
    out.sort_by_key(|&(_, first, _)| first);
    out.into_iter().map(|(.., fields)| fields).collect()
}

/// The key of a surveyed field of this `tint`, for its crop: the ground's paint knows no more of
/// it (`mapped_field` in `terrain.wesl`).
pub fn surveyed_key(tint: u8) -> [i32; 2] {
    [i32::from(tint), 0]
}

/// Whether the fields at `lat`, `lon` in the Americas are still their own peoples' at `age`.
pub fn native_fields(age: YearsBp, lat: f64, lon: f64) -> bool {
    any(&CROPS.americas, age, lat, lon)
        && (age.date() < CONTACT_FROM || !super::frontier::settled(lat, lon, age.date()))
}

/// The crop a field at `lat`, `lon` grows at `age`, with `roll` in `[0, 1)` picking within the
/// regional mix; `None` where nobody farmed yet. Stylised regional mixes on land already
/// cultivated at that age.
pub fn choose(age: YearsBp, lat: f64, lon: f64, roll: f32) -> Option<Crop> {
    pick(age, lat, lon, roll, true)
}

/// [`choose`] for a field sown in rows whatever the region plants: one round a village, or a
/// surveyed one. Orchards stand on the regional parcels only.
pub fn choose_sown(age: YearsBp, lat: f64, lon: f64, roll: f32) -> Option<Crop> {
    pick(age, lat, lon, roll, false)
}

fn pick(age: YearsBp, lat: f64, lon: f64, roll: f32, orchards: bool) -> Option<Crop> {
    use Crop::*;
    let t = &*CROPS;
    let at = |areas: &[Area]| any(areas, age, lat, lon);
    if !at(&t.farming) {
        return None;
    }
    // European wheat joins maize, and maize spreads past its old fields, only where and once
    // settlers farm.
    let native = native_fields(age, lat, lon);
    let mut flowers = flower_fields(age, native).filter(|f| orchards || f.crop != Orchard);
    if let Some(field) = flowers.find(|f| f.grow(lat, lon, roll)) {
        return Some(field.crop);
    }
    if at(&t.no_farming_yet) {
        return None;
    }
    if age.date() >= super::crops_grid::MODERN_CROPS_FROM
        && !native
        && let Some([wheat, corn, rice]) = super::crops_grid::shares(lat, lon)
    {
        let total = u16::from(wheat) + u16::from(corn) + u16::from(rice);
        if total > 0 {
            let q = (roll.clamp(0.0, 0.999_999) * f32::from(total)) as u16;
            if q < u16::from(rice) {
                return Some(Rice);
            }
            if q < u16::from(rice) + u16::from(corn) {
                return Some(Corn);
            }
            return Some(Wheat);
        }
    }
    if at(&t.americas) {
        if !native && at(&t.colonial_wheat) && roll >= 0.65 {
            return Some(Wheat);
        }
        return (at(&t.native_maize) || !native && at(&t.colonial_maize)).then_some(Corn);
    }
    if at(&t.paddy) && (roll < 0.72 || lat.abs() < 24.) {
        return Some(Rice);
    }
    if at(&t.old_world_maize) && roll < 0.3 {
        return Some(Corn);
    }
    at(&t.wheat).then_some(Wheat)
}

#[cfg(test)]
mod tests {
    use super::Crop::*;
    use super::*;

    #[test]
    fn the_crop_table_is_well_formed() {
        for (name, areas) in CROPS.lists() {
            assert!(!areas.is_empty(), "{name} is empty");
            crate::ranges::check_all(name, areas).unwrap();
        }
    }

    #[test]
    fn regional_crops_follow_the_snapshot() {
        assert_eq!(choose(YearsBp(1000.), 35., -90., 0.9), Some(Corn));
        assert_eq!(choose(YearsBp(1000.), 48., 3., 0.1), Some(Wheat));
        assert_eq!(choose(YearsBp(0.), 24., 101., 0.3), Some(Rice));
        assert_eq!(choose(YearsBp(15000.), 35., -90., 0.1), None);
    }

    #[test]
    fn sunflowers_follow_their_spread() {
        let share = |age: YearsBp, lat, lon| {
            let rolls = 1_000;
            let grown = (0..rolls)
                .filter(|k| {
                    choose(age, lat, lon, (*k as f32 + 0.5) / rolls as f32) == Some(Sunflower)
                })
                .count();
            grown as f32 / rolls as f32
        };
        let year = YearsBp::of_year;
        // Ukraine's steppe, a main crop from the nineteenth century on; none before.
        assert_eq!(share(year(1776), 48., 34.), 0.);
        assert!((share(YearsBp(0.), 48., 34.) - 0.2).abs() < 0.01);
        assert!((share(year(1929), 48., 34.) - 0.2).abs() < 0.01);
        // South-western France and Tuscany, La Mancha, the Dakotas: late, and one crop of many.
        for (lat, lon) in [(43.8, 1.), (43.3, 11.3), (39.5, -3.), (47., -99.)] {
            assert_eq!(share(year(1929), lat, lon), 0., "({lat}, {lon})");
            let now = share(YearsBp(0.), lat, lon);
            assert!((now - 0.08).abs() < 0.01, "({lat}, {lon}): {now}");
        }
        // The Tennessee valley's first gardens grew them before maize came, and beside it.
        assert_eq!(share(YearsBp(5_500.), 35.5, -87.), 0.);
        assert!((share(YearsBp(3_000.), 35.5, -87.) - 0.1).abs() < 0.01);
        assert!((share(YearsBp(500.), 35.5, -87.) - 0.1).abs() < 0.01);
        assert_eq!(share(year(1929), 35.5, -87.), 0.);
        // Never in England's fields, nor a paddy.
        assert_eq!(share(YearsBp(0.), 52., -1.), 0.);
        assert_eq!(share(YearsBp(0.), 24., 101.), 0.);
    }

    #[test]
    fn tulips_roses_and_lavender_keep_to_their_fields() {
        let share = |crop, year, lat, lon| {
            let rolls = 1_000;
            let grown = (0..rolls)
                .filter(|k| {
                    let roll = (*k as f32 + 0.5) / rolls as f32;
                    choose(YearsBp::of_year(year), lat, lon, roll) == Some(crop)
                })
                .count();
            grown as f32 / rolls as f32
        };
        // Lisse, once the growers moved there; the Noordoostpolder, once it was dry.
        assert_eq!(share(Tulip, 1776, 52.26, 4.55), 0.);
        assert!((share(Tulip, 1929, 52.26, 4.55) - 0.6).abs() < 0.01);
        assert_eq!(share(Tulip, 1929, 52.7, 5.75), 0.);
        assert!((share(Tulip, 1991, 52.7, 5.75) - 0.25).abs() < 0.01);
        // Kazanlak's valley, and Isparta after it.
        assert_eq!(share(Rose, 1526, 42.6, 25.4), 0.);
        assert!((share(Rose, 1776, 42.6, 25.4) - 0.25).abs() < 0.01);
        assert_eq!(share(Rose, 1857, 37.8, 30.5), 0.);
        assert!((share(Rose, 1929, 37.8, 30.5) - 0.25).abs() < 0.01);
        // Sault, once the wild lavender was planted out; Valensole, with the lavandin.
        assert_eq!(share(Lavender, 1857, 44.09, 5.41), 0.);
        assert!((share(Lavender, 1929, 44.09, 5.41) - 0.45).abs() < 0.01);
        assert_eq!(share(Lavender, 1929, 43.84, 5.98), 0.);
        assert!((share(Lavender, 1991, 43.84, 5.98) - 0.45).abs() < 0.01);
        // Not in Kent, nor in Utrecht.
        for crop in [Tulip, Rose, Lavender] {
            assert_eq!(share(crop, 1991, 51.2, 0.7), 0.);
            assert_eq!(share(crop, 1991, 52.09, 5.3), 0.);
        }
    }

    #[test]
    fn rapeseed_turns_the_fields_yellow_where_it_was_grown() {
        let share = |year, lat, lon| {
            let rolls = (0..1_000).map(|k| (k as f32 + 0.5) / 1_000.);
            let grown =
                rolls.filter(|&r| choose(YearsBp::of_year(year), lat, lon, r) == Some(Rapeseed));
            grown.count() as f32 / 1_000.
        };
        let close = |a: f32, b: f32| (a - b).abs() < 0.01;
        // Saskatchewan and Picardy since their booms, Lincolnshire once Britain joined in.
        assert_eq!(share(1929, 52.5, -106.), 0.);
        assert!(close(share(1991, 52.5, -106.), 0.28));
        assert!(close(share(1991, 49.5, 2.5), 0.12) && close(share(1991, 53., -0.3), 0.12));
        assert_eq!(share(1929, 53., -0.3), 0.);
        // Flanders pressed it for its lamps until mineral oil came.
        assert!(close(share(1776, 51., 3.5), 0.12));
        assert_eq!(share(1929, 51., 3.5), 0.);
        // Rajasthan's mustard, long since.
        assert!(close(share(1526, 27.5, 75.5), 0.28) && close(share(2020, 27.5, 75.5), 0.28));
        assert_eq!(share(2020, 40., -3.7), 0.);
    }

    #[test]
    fn poppies_run_over_the_wheat_until_the_weedkillers_came() {
        let share = |age, lat, lon| {
            let rolls = (0..1_000).map(|k| (k as f32 + 0.5) / 1_000.);
            let grown = rolls.filter(|&r| choose(age, lat, lon, r) == Some(Poppy));
            grown.count() as f32 / 1_000.
        };
        let close = |a: f32, b: f32| (a - b).abs() < 0.01;
        assert!(close(share(YearsBp(5_000.), 50., 3.), 0.1));
        assert!(close(share(YearsBp::of_year(1857), 43., 12.6), 0.1));
        assert!(close(share(YearsBp(0.), 43., 12.6), 0.04));
        assert_eq!(share(YearsBp(0.), 40., -95.), 0.);
    }

    #[test]
    fn the_painted_flower_fields_are_the_planted_ones() {
        let year = YearsBp::of_year;
        for (age, lat, lon) in [
            (YearsBp(0.), 52.3, 4.7),
            (YearsBp(0.), 48.3, 33.2),
            (year(1929), 42.6, 25.4),
            (YearsBp(500.), 35.5, -87.),
            (YearsBp(0.), 48.4, -122.4),
            (YearsBp(0.), 52.5, -106.),
            (year(1991), 49.5, 2.5),
            (year(1776), 28., 75.),
            (YearsBp(0.), 43.9, 5.9),
            (YearsBp(3_000.), 43., 12.6),
        ] {
            let frame = RegionFrame::at(lat, lon);
            let painted = painted(&frame, age, 8);
            assert!(!painted.is_empty(), "({lat}, {lon})");
            for (i, j) in (0..81).map(|k| (k % 9 - 4, k / 9 - 4)) {
                let (x, z) = (f64::from(i) * 7_310., f64::from(j) * 7_310.);
                // Off a box's edge, where the two may tell the box apart.
                let edge = painted.iter().any(|f| {
                    let [w, n, e, s] = f.local_m;
                    [x - w, x - e, z - n, z - s]
                        .iter()
                        .any(|d| d.abs() < 1_200.)
                });
                if edge {
                    continue;
                }
                let (lat, lon) = geo_to_latlon(render_to_geo(frame.local_to_dir(x, z)));
                for roll in (0..20).map(|k| k as f32 / 20. + 0.012) {
                    let paint = painted.iter().find(|f| {
                        let [w, n, e, s] = f.local_m;
                        (w..e).contains(&x)
                            && (n..s).contains(&z)
                            && (f.rolls[0]..f.rolls[1]).contains(&roll)
                    });
                    let planted = choose(age, lat, lon, roll).filter(|c| c.blooms());
                    assert_eq!(paint.map(|f| f.crop), planted, "({lat}, {lon}) {roll}");
                }
            }
        }
    }

    #[test]
    fn flower_fields_lie_clear_of_the_paddies() {
        let t = &*CROPS;
        let flowers = [
            &t.sunflower,
            &t.sunflower_belt,
            &t.native_sunflower,
            &t.tulip,
            &t.tulip_heart,
            &t.rose,
            &t.rapeseed,
            &t.rapeseed_belt,
            &t.lavender,
            &t.poppy,
        ];
        let apart = |a: [f64; 2], b: [f64; 2]| a[1] <= b[0] || b[1] <= a[0];
        for f in flowers.into_iter().flatten() {
            for other in t.paddy.iter().chain(&t.no_farming_yet) {
                assert!(
                    apart(f.lat, other.lat) || apart(f.lon, other.lon),
                    "{f:?} meets {other:?}"
                );
            }
        }
    }

    #[test]
    fn a_bulb_field_has_bands_of_every_colour() {
        let mut seen = std::collections::HashSet::new();
        for band in 0..60 {
            let v = f64::from(band) * TULIP_BAND_M;
            let colour = tulip_colour(v, [3, -8]);
            // One colour from side to side.
            for row in 1..20 {
                assert_eq!(tulip_colour(v + 0.8 * f64::from(row), [3, -8]), colour);
            }
            seen.insert(colour);
        }
        assert_eq!(seen.len(), TULIP_COLOURS);
    }

    #[test]
    fn maize_and_rice_follow_their_spread() {
        let all = |age, lat, lon| [0.1, 0.5, 0.9].map(|r| choose(YearsBp(age), lat, lon, r));
        // The 1526 stop, before colonial wheat: Tenochtitlan, Cahokia, Cusco.
        for (lat, lon) in [(19.4, -99.1), (38.6, -90.1), (-13.5, -72.)] {
            assert_eq!(all(500., lat, lon), [Some(Corn); 3], "({lat}, {lon})");
        }
        // Mexico at 9 ka, but not yet the Ohio valley or the Andes.
        assert_eq!(choose(YearsBp(9000.), 19.4, -99.1, 0.5), Some(Corn));
        assert_eq!(choose(YearsBp(5000.), 40., -83., 0.5), None);
        assert_eq!(choose(YearsBp(8000.), -13.5, -72., 0.5), None);
        assert_eq!(choose(YearsBp(1000.), 40., -83., 0.5), Some(Corn));
        // Colonial wheat after 1550 in temperate America.
        assert_eq!(choose(YearsBp(97.), 40., -95., 0.9), Some(Wheat));
        // The Ohio valley is maize alone until its settlers come (1790), Virginia until 1607,
        // and California has no fields until 1769.
        let in_year = |year, lat, lon| all(YearsBp::of_year(year).0, lat, lon);
        for year in [1600, 1655, 1728, 1776] {
            assert_eq!(in_year(year, 40., -83.), [Some(Corn); 3], "{year}");
            assert_eq!(
                in_year(year, 37.5, -77.3).contains(&Some(Wheat)),
                year > 1607,
                "{year}"
            );
            assert_eq!(
                in_year(year, 36.7, -119.8)[0].is_some(),
                year > 1769,
                "{year}"
            );
        }
        assert!(in_year(1857, 40., -83.).contains(&Some(Wheat)));
        // Harappan, Yellow River and Jomon fields are not paddies.
        for (age, lat, lon) in [
            (4500., 23.9, 70.2),
            (4500., 30.6, 72.9),
            (6000., 34.8, 111.2),
            (5000., 35.7, 139.7),
        ] {
            assert!(!all(age, lat, lon).contains(&Some(Rice)), "({lat}, {lon})");
        }
        // The Yangtze at 8 ka, the Ganges at 3 ka and Japan at 1 ka are.
        for (age, lat, lon) in [
            (8000., 30.5, 114.3),
            (3000., 25.6, 85.1),
            (1000., 35., 135.8),
        ] {
            assert_eq!(
                choose(YearsBp(age), lat, lon, 0.1),
                Some(Rice),
                "({lat}, {lon})"
            );
        }
    }

    #[test]
    fn modern_staples_follow_cropgrids_and_preserve_history() {
        let share = |age: YearsBp, lat: f64, lon: f64, crop: Crop| {
            let rolls = 1_000;
            let grown = (0..rolls)
                .filter(|k| choose(age, lat, lon, (*k as f32 + 0.5) / rolls as f32) == Some(crop))
                .count();
            grown as f32 / rolls as f32
        };
        for age in [YearsBp(0.), YearsBp::of_year(1991)] {
            assert!(share(age, 42.0, -93.5, Corn) > 0.80, "Iowa corn");
            assert!(share(age, 38.5, -98.5, Wheat) > 0.60, "Kansas wheat");
            // Mekong delta reserves 20% of regional parcels for fruit orchards (`fruit_trees.json`),
            // so `choose` yields ~79% rice while `choose_sown` yields ~99%.
            assert!(share(age, 10.0, 105.5, Rice) > 0.75, "Mekong rice");
            let sown_rice = (0..1_000)
                .filter(|k| {
                    choose_sown(age, 10.0, 105.5, (*k as f32 + 0.5) / 1_000.0) == Some(Rice)
                })
                .count() as f32
                / 1_000.0;
            assert!(sown_rice > 0.90, "Mekong sown rice={sown_rice}");
            assert!(share(age, 30.5, 75.5, Wheat) > 0.40, "Punjab wheat");
            assert!(share(age, 30.5, 75.5, Rice) > 0.20, "Punjab rice");
            assert!(share(age, 48.5, 1.5, Wheat) > 0.55, "France wheat");
        }
        // Historical stops remain on crops.json rules.
        assert_eq!(choose(YearsBp::of_year(1950), 38.5, -98.5, 0.1), Some(Corn));
        assert_eq!(choose(YearsBp::of_year(1929), 38.5, -98.5, 0.1), Some(Corn));
        assert_eq!(choose(YearsBp::of_year(1526), 19.4, -99.1, 0.9), Some(Corn));
        assert_eq!(choose(YearsBp(1000.), 48., 3., 0.1), Some(Wheat));
    }
}

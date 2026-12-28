//! China's small towns and villages from 200 BCE to 1950: each region's own mix of houses. Every
//! one of them was the same white hall under a grey hipped roof until 2026-12-28 (the owner, on
//! Sichuan in 1857: "I would like it varied").
//!
//! The walls follow the farm survey of 1929-33 that Knapp quotes (2000, ch. 3): adobe or tamped
//! earth on nearly half of China's farm buildings, fired brick on 17% in the northern wheat lands,
//! 23% in the southern rice lands and only 4-5% in the south-west, where nearly two thirds of the
//! houses had walls of woven bamboo or stalks, daubed and in Sichuan whitewashed. Towns stood
//! richer than farms, so each [`Zone`]'s town has more brick, tile and whitewash than the survey's
//! villages; how much more is a bounded art direction, as are the zones' edges:
//!
//! - **Dry north** ([`Zone::DryNorth`]): low earth houses under flat roofs of beaten earth, the
//!   ell and its walled yard to the front ([`Design::EarthHouse`]); grey brick under tile.
//! - **Cold north** ([`Zone::ColdNorth`]): Shandong and Manchuria, earth walls under thick thatch.
//! - **South-west** ([`Zone::Southwest`]): white daub between timber posts, under tile or thatch,
//!   the towns' shops two storeys high ([`Design::ShopHouse`]).
//! - **Yangtze** ([`Zone::Yangtze`]): whitewashed brick and shops along the water.
//! - **South** ([`Zone::South`]): grey-green brick, and lime plaster.
//!
//! Brick came to ordinary houses under the Ming ([`BRICK_FROM`]) and the open street of shops
//! under the Song ([`SHOPS_FROM`]). The recorded cities take their mix from [`super::variety`].

use super::architecture::Design;
use super::coverage::family_at;
use super::layout::{
    FORM_COURTYARD_HOUSE, FORM_HOUSE, FormId, Layout, MATERIAL_BAKED_BRICK, MATERIAL_MUD_BRICK,
    MATERIAL_STONE, MaterialId,
};
use super::sites::seed_unit_at;
use super::{Site, SiteOrigin, Tier};
use crate::deep_time::{YearCe, YearsBp};
use crate::geo::{geo_to_latlon, render_to_geo};

/// The year brick walls and tile spread from halls and mansions to ordinary houses.
pub const BRICK_FROM: YearCe = YearCe(1400.0);
/// The share of the later brick houses that stood before [`BRICK_FROM`]; the rest were earth.
const EARLY_BRICK: f64 = 0.35;
/// The year shops opened onto the streets of market towns, once the walled markets had gone.
pub const SHOPS_FROM: YearCe = YearCe(960.0);

/// The kit whose materials the [`Shares`] are drawn in.
const FAMILY: &str = "chinese-earth-timber";

/// The regions whose ordinary houses differed.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Zone {
    /// Hebei, Henan's north, Shanxi, Shaanxi and Gansu: little rain, flat roofs.
    DryNorth,
    /// Shandong and the north-east: thatch.
    ColdNorth,
    /// Sichuan, Guizhou and Yunnan.
    Southwest,
    /// The middle and lower Yangtze.
    Yangtze,
    /// Guangdong, Guangxi and southern Fujian.
    South,
}

impl Zone {
    pub const ALL: [Self; 5] = [
        Self::DryNorth,
        Self::ColdNorth,
        Self::Southwest,
        Self::Yangtze,
        Self::South,
    ];

    /// The zone at (`lat`, `lon`) in degrees.
    pub fn at(lat: f64, lon: f64) -> Self {
        if lat >= 34.3 {
            if lon < 117.0 && lat < 42.0 {
                Self::DryNorth
            } else {
                Self::ColdNorth
            }
        } else if lon < 110.3 && lat >= 22.5 {
            Self::Southwest
        } else if lat < 25.8 {
            Self::South
        } else {
            Self::Yangtze
        }
    }
}

/// The share of a site's houses built each way; [`Shares::ways`] says what each is.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Shares {
    /// Earth walls under a flat roof of beaten earth.
    pub earth: f64,
    /// Earth walls under thatch.
    pub thatch: f64,
    /// Whitewashed walls under tile.
    pub white: f64,
    /// Grey brick under tile.
    pub brick: f64,
    /// A shop below, rooms above.
    pub shop: f64,
    /// A better family's hall, its roof hipped.
    pub hall: f64,
    /// Rooms round a closed court.
    pub court: f64,
}

/// One way of building: its share, form, material, and height (m) from the plot's `h`:
/// `[a, b]` for `a + b * h`.
type Way = (f64, FormId, MaterialId, [f32; 2]);

impl Shares {
    /// A market town of `zone` under the Ming, the Qing and the Republic.
    const fn town(zone: Zone) -> Self {
        let [earth, thatch, white, brick, shop, hall, court] = match zone {
            Zone::DryNorth => [0.38, 0.12, 0.06, 0.24, 0.0, 0.1, 0.1],
            Zone::ColdNorth => [0.1, 0.44, 0.06, 0.22, 0.0, 0.1, 0.08],
            Zone::Southwest => [0.0, 0.3, 0.26, 0.04, 0.22, 0.14, 0.04],
            Zone::Yangtze => [0.0, 0.18, 0.26, 0.18, 0.2, 0.12, 0.06],
            Zone::South => [0.0, 0.18, 0.22, 0.32, 0.14, 0.08, 0.06],
        };
        Self {
            earth,
            thatch,
            white,
            brick,
            shop,
            hall,
            court,
        }
    }

    /// The shares of a `town` or a village of `zone` in `year`.
    pub fn at(zone: Zone, town: bool, year: YearCe) -> Self {
        let mut s = Self::town(zone);
        // A plainer house stands in for each kind the place or the year did not have.
        let keep = |share: &mut f64, kept: f64| {
            let lost = *share * (1.0 - kept);
            *share -= lost;
            lost
        };
        let plain = if zone == Zone::DryNorth {
            &mut s.earth
        } else {
            &mut s.thatch
        };
        if !town {
            *plain += keep(&mut s.court, 0.25) + keep(&mut s.hall, 0.5) + keep(&mut s.brick, 0.6);
        }
        if year < BRICK_FROM {
            *plain += keep(&mut s.brick, EARLY_BRICK) + keep(&mut s.white, 0.6);
        }
        if !town || year < SHOPS_FROM {
            let shops = keep(&mut s.shop, 0.0);
            *plain += 0.5 * shops;
            s.white += 0.5 * shops;
        }
        s
    }

    /// Each way of building and its share.
    fn ways(self) -> [Way; 7] {
        const AS_LAID: [f32; 2] = [0.0, 1.0];
        let [earth, shop, hall] =
            [Design::EarthHouse, Design::ShopHouse, Design::ChineseHouse].map(Design::form);
        [
            (self.earth, earth, MATERIAL_MUD_BRICK, [1.8, 0.35]),
            (self.white, FORM_HOUSE, MATERIAL_STONE, AS_LAID),
            (self.thatch, FORM_HOUSE, MATERIAL_MUD_BRICK, [1.0, 0.75]),
            (self.shop, shop, MATERIAL_STONE, [4.8, 0.45]),
            (self.brick, FORM_HOUSE, MATERIAL_BAKED_BRICK, [0.3, 1.0]),
            (self.hall, hall, MATERIAL_STONE, [0.8, 1.0]),
            (
                self.court,
                FORM_COURTYARD_HOUSE,
                MATERIAL_BAKED_BRICK,
                AS_LAID,
            ),
        ]
    }
}

const STREAM_HOUSE: u32 = 83;
/// The golden ratio's fractional part.
const GOLDEN: f64 = 0.618_033_988_749_894_9;

/// Gives each [`Design::ChineseHouse`] of a small town or a village its region's way of building
/// at `age` ([`Shares::at`]), where it is built of China's own kit. Landmarks and the recorded cities' districts are left alone.
pub fn mix(site: &Site, age: YearsBp, out: &mut Layout) {
    let one = Design::ChineseHouse.form();
    if matches!(site.origin, SiteOrigin::Fabric(_)) || !out.buildings.iter().any(|b| b.form == one)
    {
        return;
    }
    let geo = render_to_geo(site.centre);
    // The steppe's towns among them keep their own kit, whose house is a tent.
    if family_at(geo, age, site.tier, site.style) != FAMILY {
        return;
    }
    let (lat, lon) = geo_to_latlon(geo);
    let town = site.tier >= Tier::MarketTown;
    let ways = Shares::at(Zone::at(lat, lon), town, age.date()).ways();
    // An even sequence from a random start: each share holds in a small village too.
    let start = seed_unit_at(site.seed, STREAM_HOUSE, 0);
    let houses = out.buildings.iter_mut().filter(|b| b.form == one);
    for (k, b) in houses.enumerate() {
        let mut roll = (start + k as f64 * GOLDEN).fract();
        let way = ways.iter().find(|w| {
            roll -= w.0;
            roll < 0.0
        });
        let &(_, form, material, [base, rise]) = way.unwrap_or(&ways[1]);
        b.form = form;
        b.material = material;
        b.height_m = base + rise * b.height_m;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::{geo_to_render, latlon_to_geo};
    use crate::settlement::architecture::regional_layout;
    use crate::settlement::layout::Building;
    use crate::settlement::{KitId, Setting, Style};
    use std::collections::BTreeMap;

    fn site(lat: f64, lon: f64, tier: Tier, buildings: u32, seed: u32) -> Site {
        Site {
            origin: SiteOrigin::Documented(0),
            tier,
            kit: KitId(0),
            centre: geo_to_render(latlon_to_geo(lat, lon)),
            seed,
            buildings,
            city: false,
            farming: false,
            platform_top_m: None,
            setting: Setting::OPEN,
            style: Style::Wards,
            room_m: None,
        }
    }

    #[test]
    fn zones_hold_the_places_they_are_named_for() {
        for (lat, lon, zone) in [
            (38.0, 114.5, Zone::DryNorth),    // Shijiazhuang
            (36.6, 109.5, Zone::DryNorth),    // Yan'an
            (36.7, 119.1, Zone::ColdNorth),   // Weifang
            (43.9, 125.3, Zone::ColdNorth),   // Changchun
            (30.14, 104.69, Zone::Southwest), // Ziyang
            (25.0, 102.7, Zone::Southwest),   // Kunming
            (31.0, 120.6, Zone::Yangtze),     // Wujiang
            (28.2, 112.9, Zone::Yangtze),     // Changsha
            (23.1, 113.3, Zone::South),       // Guangzhou
            (24.9, 118.6, Zone::South),       // Quanzhou
        ] {
            assert_eq!(Zone::at(lat, lon), zone, "{lat},{lon}");
        }
    }

    #[test]
    fn every_zones_shares_add_up_at_every_date() {
        for zone in Zone::ALL {
            for town in [false, true] {
                for year in [-200.0, 750.0, 1200.0, 1857.0, 1929.0] {
                    let ways = Shares::at(zone, town, YearCe(year)).ways();
                    let sum: f64 = ways.iter().map(|w| w.0).sum();
                    assert!((sum - 1.0).abs() < 1e-9, "{zone:?} {town} {year}: {sum}");
                    assert!(ways.iter().all(|w| w.0 >= 0.0));
                }
            }
        }
        // The survey's order: most brick in the south, least in the south-west.
        let brick = |zone| Shares::at(zone, false, YearCe(1929.0)).brick;
        assert!(brick(Zone::South) > brick(Zone::DryNorth));
        assert!(brick(Zone::DryNorth) > 3.0 * brick(Zone::Southwest));
        // No shops before the Song, and little brick before the Ming.
        let at = |year| Shares::at(Zone::Yangtze, true, YearCe(year));
        assert_eq!(at(750.0).shop, 0.0);
        assert!(at(1200.0).shop > 0.1 && at(1200.0).brick < 0.5 * at(1450.0).brick);
    }

    /// No small town or village of China is one house repeated, and each region has its own.
    #[test]
    fn small_places_mix_their_regions_houses() {
        let looks = |lat, lon, tier, n, year| {
            let laid = regional_layout(&site(lat, lon, tier, n, 7), YearsBp::of_year(year));
            let mut looks = BTreeMap::new();
            for b in &laid.buildings {
                *looks.entry((b.form.0, b.material.0)).or_insert(0usize) += 1;
            }
            (looks, laid.buildings)
        };
        for (lat, lon) in [
            (38.0, 114.5),
            (36.7, 119.1),
            (30.14, 104.69),
            (31.0, 120.6),
            (23.3, 113.3),
        ] {
            for (tier, n, most, kinds) in [
                (Tier::MarketTown, 200, 0.5, 4),
                (Tier::Village, 40, 0.75, 3),
            ] {
                let (looks, built) = looks(lat, lon, tier, n, 1857);
                let top = *looks.values().max().unwrap() as f64 / built.len() as f64;
                assert!(
                    top < most,
                    "{lat},{lon} {tier:?}: {top:.2} alike, {looks:?}"
                );
                assert!(looks.len() >= kinds, "{lat},{lon} {tier:?}: {looks:?}");
            }
        }
        let share = |built: &[Building], design: Design| {
            let n = built.iter().filter(|b| b.form == design.form()).count();
            n as f64 / built.len() as f64
        };
        let hebei = looks(38.0, 114.5, Tier::MarketTown, 200, 1857).1;
        let sichuan = looks(30.14, 104.69, Tier::MarketTown, 200, 1857).1;
        assert!(share(&hebei, Design::EarthHouse) > 0.3);
        assert_eq!(share(&hebei, Design::ShopHouse), 0.0);
        assert_eq!(share(&sichuan, Design::EarthHouse), 0.0);
        assert!(share(&sichuan, Design::ShopHouse) > 0.15);
        // A shop's two storeys stand over the low houses beside it.
        for b in &sichuan {
            if b.form == Design::ShopHouse.form() {
                assert!((6.0..8.0).contains(&b.height_m), "{}", b.height_m);
            }
        }
    }
}

//! The shop names in each language that a sign may be in, and the region whose shops a place has.

mod ar;
mod bn;
mod de;
mod el;
mod es;
mod fa;
mod fr;
mod hi;
mod id;
mod it;
mod ja;
mod ko;
mod la;
mod nl;
mod pl;
mod pt;
mod ru;
mod sa;
mod sw;
mod th;
mod tr;
mod vi;
mod zh_hans;
mod zh_hant;

use timefly_core::geo::{GeoDir, geo_to_latlon};
use timefly_core::settlement::city::sign_language::SignLanguage;
use timefly_core::settlement::languages::in_australia;
use timefly_core::settlement::recorded::shipped_cities;

use super::{ANCIENT_SHOP_START, SHOP_COUNT, ShopRegions};

const TABLES: [&[&str; SHOP_COUNT]; 22] = [
    &es::NAMES,
    &fr::NAMES,
    &pt::NAMES,
    &de::NAMES,
    &it::NAMES,
    &nl::NAMES,
    &pl::NAMES,
    &tr::NAMES,
    &id::NAMES,
    &vi::NAMES,
    &sw::NAMES,
    &ru::NAMES,
    &el::NAMES,
    &ar::NAMES,
    &fa::NAMES,
    &hi::NAMES,
    &bn::NAMES,
    &zh_hans::NAMES,
    &zh_hant::NAMES,
    &ja::NAMES,
    &ko::NAMES,
    &th::NAMES,
];

/// Returns the translated signboard name for shop `id` in `lang`.
/// Classical languages (`Latin`, `Sanskrit`) return `""` for modern shop indices.
pub fn shop_name(id: u16, lang: SignLanguage) -> &'static str {
    let idx = usize::from(id) % SHOP_COUNT;
    match lang {
        SignLanguage::English => super::SHOPS[idx].name,
        SignLanguage::Latin => idx
            .checked_sub(ANCIENT_SHOP_START)
            .and_then(|k| la::ANCIENT_NAMES.get(k).copied())
            .unwrap_or(""),
        SignLanguage::Sanskrit => idx
            .checked_sub(ANCIENT_SHOP_START)
            .and_then(|k| sa::ANCIENT_NAMES.get(k).copied())
            .unwrap_or(""),
        _ => TABLES[lang as usize - 1][idx],
    }
}

const COUNTRY_REGIONS: &[(&str, ShopRegions)] = &[
    // North America
    ("Canada", ShopRegions::NORTH_AMERICA),
    ("United States of America", ShopRegions::NORTH_AMERICA),
    // Latin America
    ("Argentina", ShopRegions::LATIN_AMERICA),
    ("Belize", ShopRegions::LATIN_AMERICA),
    ("Bolivia", ShopRegions::LATIN_AMERICA),
    ("Brazil", ShopRegions::LATIN_AMERICA),
    ("Chile", ShopRegions::LATIN_AMERICA),
    ("Colombia", ShopRegions::LATIN_AMERICA),
    ("Costa Rica", ShopRegions::LATIN_AMERICA),
    ("Cuba", ShopRegions::LATIN_AMERICA),
    ("Dominican Republic", ShopRegions::LATIN_AMERICA),
    ("Ecuador", ShopRegions::LATIN_AMERICA),
    ("El Salvador", ShopRegions::LATIN_AMERICA),
    ("Guatemala", ShopRegions::LATIN_AMERICA),
    ("Guyana", ShopRegions::LATIN_AMERICA),
    ("Haiti", ShopRegions::LATIN_AMERICA),
    ("Honduras", ShopRegions::LATIN_AMERICA),
    ("Jamaica", ShopRegions::LATIN_AMERICA),
    ("Mexico", ShopRegions::LATIN_AMERICA),
    ("Nicaragua", ShopRegions::LATIN_AMERICA),
    ("Panama", ShopRegions::LATIN_AMERICA),
    ("Paraguay", ShopRegions::LATIN_AMERICA),
    ("Peru", ShopRegions::LATIN_AMERICA),
    ("Puerto Rico", ShopRegions::LATIN_AMERICA),
    ("Suriname", ShopRegions::LATIN_AMERICA),
    ("Trinidad and Tobago", ShopRegions::LATIN_AMERICA),
    ("Uraguay", ShopRegions::LATIN_AMERICA),
    ("Venezuela", ShopRegions::LATIN_AMERICA),
    // Frangistan
    ("Albania", ShopRegions::FRANGISTAN),
    ("Austria", ShopRegions::FRANGISTAN),
    ("Belgium", ShopRegions::FRANGISTAN),
    ("Bosnia and Herzegovina", ShopRegions::FRANGISTAN),
    ("Britain", ShopRegions::FRANGISTAN),
    ("Bulgaria", ShopRegions::FRANGISTAN),
    ("Croatia", ShopRegions::FRANGISTAN),
    ("Cyprus", ShopRegions::FRANGISTAN),
    ("Czech Republic", ShopRegions::FRANGISTAN),
    ("Denmark", ShopRegions::FRANGISTAN),
    ("Estonia", ShopRegions::FRANGISTAN),
    ("Finland", ShopRegions::FRANGISTAN),
    ("France", ShopRegions::FRANGISTAN),
    ("Germany", ShopRegions::FRANGISTAN),
    ("Greece", ShopRegions::FRANGISTAN),
    ("Hungary", ShopRegions::FRANGISTAN),
    ("Ireland", ShopRegions::FRANGISTAN),
    ("Italy", ShopRegions::FRANGISTAN),
    ("Latvia", ShopRegions::FRANGISTAN),
    ("Lithuania", ShopRegions::FRANGISTAN),
    ("Malta", ShopRegions::FRANGISTAN),
    ("Netherlands", ShopRegions::FRANGISTAN),
    ("North Macedonia", ShopRegions::FRANGISTAN),
    ("Norway", ShopRegions::FRANGISTAN),
    ("Poland", ShopRegions::FRANGISTAN),
    ("Portugal", ShopRegions::FRANGISTAN),
    ("Republic of Moldova", ShopRegions::FRANGISTAN),
    ("Romania", ShopRegions::FRANGISTAN),
    ("Serbia", ShopRegions::FRANGISTAN),
    ("Slovakia", ShopRegions::FRANGISTAN),
    ("Slovenia", ShopRegions::FRANGISTAN),
    ("Spain", ShopRegions::FRANGISTAN),
    ("Sweden", ShopRegions::FRANGISTAN),
    ("Switzerland", ShopRegions::FRANGISTAN),
    ("United Kingdom", ShopRegions::FRANGISTAN),
    ("Wales", ShopRegions::FRANGISTAN),
    // MENA
    ("Afghanistan", ShopRegions::MENA),
    ("Algeria", ShopRegions::MENA),
    ("Algiers", ShopRegions::MENA),
    ("Egypt", ShopRegions::MENA),
    ("Iran", ShopRegions::MENA),
    ("Iraq", ShopRegions::MENA),
    ("Israel", ShopRegions::MENA),
    ("Jordan", ShopRegions::MENA),
    ("Kuwait", ShopRegions::MENA),
    ("Lebanon", ShopRegions::MENA),
    ("Libya", ShopRegions::MENA),
    ("Mauritania", ShopRegions::MENA),
    ("Morocco", ShopRegions::MENA),
    ("Oman", ShopRegions::MENA),
    ("Palestine", ShopRegions::MENA),
    ("Saudi Arabia", ShopRegions::MENA),
    ("Sudan", ShopRegions::MENA),
    ("Sumer", ShopRegions::MENA),
    ("Syria", ShopRegions::MENA),
    ("Syria/Turkey", ShopRegions::MENA),
    ("Tunisia", ShopRegions::MENA),
    ("Turkey", ShopRegions::MENA),
    ("Turkey/Syria", ShopRegions::MENA),
    ("Yemen", ShopRegions::MENA),
    // Sub-Saharan Africa
    ("Angola", ShopRegions::SUB_SAHARAN_AFRICA),
    ("Benin", ShopRegions::SUB_SAHARAN_AFRICA),
    ("Burkina Faso", ShopRegions::SUB_SAHARAN_AFRICA),
    ("Chad", ShopRegions::SUB_SAHARAN_AFRICA),
    ("Congo", ShopRegions::SUB_SAHARAN_AFRICA),
    ("Cote D'Ivoire", ShopRegions::SUB_SAHARAN_AFRICA),
    (
        "Democratic Republic of the Congo",
        ShopRegions::SUB_SAHARAN_AFRICA,
    ),
    ("Ethiopia", ShopRegions::SUB_SAHARAN_AFRICA),
    ("Ghana", ShopRegions::SUB_SAHARAN_AFRICA),
    ("Guinea", ShopRegions::SUB_SAHARAN_AFRICA),
    ("Kenya", ShopRegions::SUB_SAHARAN_AFRICA),
    ("Madagascar", ShopRegions::SUB_SAHARAN_AFRICA),
    ("Mali", ShopRegions::SUB_SAHARAN_AFRICA),
    ("Mauritius", ShopRegions::SUB_SAHARAN_AFRICA),
    ("Mozambique", ShopRegions::SUB_SAHARAN_AFRICA),
    ("Niger", ShopRegions::SUB_SAHARAN_AFRICA),
    ("Nigeria", ShopRegions::SUB_SAHARAN_AFRICA),
    ("Senegal", ShopRegions::SUB_SAHARAN_AFRICA),
    ("Sierra Leone", ShopRegions::SUB_SAHARAN_AFRICA),
    ("South Africa", ShopRegions::SUB_SAHARAN_AFRICA),
    ("Tanzania", ShopRegions::SUB_SAHARAN_AFRICA),
    ("Uganda", ShopRegions::SUB_SAHARAN_AFRICA),
    ("Zambia", ShopRegions::SUB_SAHARAN_AFRICA),
    ("Zimbabwe", ShopRegions::SUB_SAHARAN_AFRICA),
    // South Asia
    ("Bangladesh", ShopRegions::SOUTH_ASIA),
    ("India", ShopRegions::SOUTH_ASIA),
    ("Nepal", ShopRegions::SOUTH_ASIA),
    ("Pakistan", ShopRegions::SOUTH_ASIA),
    ("Sri Lanka", ShopRegions::SOUTH_ASIA),
    // East Asia
    ("China", ShopRegions::EAST_ASIA),
    ("Dem. People's Republic of Korea", ShopRegions::EAST_ASIA),
    ("Japan", ShopRegions::EAST_ASIA),
    ("Mongolia", ShopRegions::EAST_ASIA),
    ("Republic of Korea", ShopRegions::EAST_ASIA),
    ("Taiwan", ShopRegions::EAST_ASIA),
    // Southeast Asia
    ("Brunei", ShopRegions::SOUTHEAST_ASIA),
    ("Cambodia", ShopRegions::SOUTHEAST_ASIA),
    ("Indonesia", ShopRegions::SOUTHEAST_ASIA),
    (
        "Lao People's Democratic Republic",
        ShopRegions::SOUTHEAST_ASIA,
    ),
    ("Malaysia", ShopRegions::SOUTHEAST_ASIA),
    ("Myanmar", ShopRegions::SOUTHEAST_ASIA),
    ("Philippines", ShopRegions::SOUTHEAST_ASIA),
    ("Singapore", ShopRegions::SOUTHEAST_ASIA),
    ("Thailand", ShopRegions::SOUTHEAST_ASIA),
    ("Vietnam", ShopRegions::SOUTHEAST_ASIA),
    // Oceania
    ("Australia", ShopRegions::OCEANIA),
    ("New Zealand", ShopRegions::OCEANIA),
    // Eurasia
    ("Armenia", ShopRegions::EURASIA),
    ("Azerbaijan", ShopRegions::EURASIA),
    ("Belarus", ShopRegions::EURASIA),
    ("Crimea", ShopRegions::EURASIA),
    ("Georgia", ShopRegions::EURASIA),
    ("Kazakhstan", ShopRegions::EURASIA),
    ("Kyrgyzstan", ShopRegions::EURASIA),
    ("Russian Federation", ShopRegions::EURASIA),
    ("Tajikistan", ShopRegions::EURASIA),
    ("Turkmenistan", ShopRegions::EURASIA),
    ("Ukraine", ShopRegions::EURASIA),
    ("Uzbekistan", ShopRegions::EURASIA),
];

/// Returns the cultural storefront region for `geo`.
pub fn shop_region(geo: GeoDir) -> ShopRegions {
    let (lat, lon) = geo_to_latlon(geo);
    if in_australia(geo) || ((-48.0..=-33.0).contains(&lat) && (165.0..=180.0).contains(&lon)) {
        return ShopRegions::OCEANIA;
    }
    // Baja California / Tijuana lies just south of 32.53°N where the nearest shipped city is San Diego.
    if (22.8..32.53).contains(&lat) && (-117.2..=-114.7).contains(&lon) {
        return ShopRegions::LATIN_AMERICA;
    }
    let Some(city) = shipped_cities()
        .iter()
        .max_by(|a, b| a.centre.0.dot(geo.0).total_cmp(&b.centre.0.dot(geo.0)))
    else {
        return ShopRegions::GLOBAL;
    };
    COUNTRY_REGIONS
        .iter()
        .find(|&&(name, _)| name == city.country)
        .map_or(ShopRegions::FRANGISTAN, |&(_, region)| region)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shopfronts::{ANCIENT_SHOP_END, SHOPS, SOLE_MATES_COBBLER, SOLE_MATES_FISH};
    use timefly_core::geo::latlon_to_geo;

    #[test]
    fn every_language_table_is_complete_clean_and_preserves_sole_mates() {
        assert_eq!(TABLES.len() + 3, SignLanguage::ALL.len());
        assert_eq!(
            shop_name(SOLE_MATES_FISH, SignLanguage::English),
            shop_name(SOLE_MATES_COBBLER, SignLanguage::English),
            "English Sole Mates pair mismatch"
        );
        for lang in SignLanguage::ALL {
            if lang.is_classical() {
                for id in (0..ANCIENT_SHOP_START).chain(ANCIENT_SHOP_END..SHOP_COUNT) {
                    assert_eq!(
                        shop_name(id as u16, lang),
                        "",
                        "classical language {lang:?} must be empty for non-ancient shop {id}"
                    );
                }
            }
            let (start, end) = if lang.is_classical() {
                (ANCIENT_SHOP_START as u16, ANCIENT_SHOP_END as u16)
            } else {
                (0, SHOP_COUNT as u16)
            };
            for id in start..end {
                let s = shop_name(id, lang);
                assert!(!s.is_empty(), "empty name in {lang:?} at {id}");
                assert_eq!(s.trim(), s, "untrimmed name {s:?} in {lang:?} at {id}");
                assert!(
                    !s.chars().any(char::is_control),
                    "control char in {s:?} ({lang:?} at {id})"
                );
            }
        }
    }

    #[test]
    fn translations_use_expected_scripts_and_differ_from_english() {
        let has_range = |s: &str, f: fn(char) -> bool| s.chars().any(f);
        let is_cyrillic = |c: char| ('\u{0400}'..='\u{04FF}').contains(&c);
        let is_greek = |c: char| ('\u{0370}'..='\u{03FF}').contains(&c);
        let is_arabic = |c: char| ('\u{0600}'..='\u{06FF}').contains(&c);
        let is_devanagari = |c: char| ('\u{0900}'..='\u{097F}').contains(&c);
        let is_bengali = |c: char| ('\u{0980}'..='\u{09FF}').contains(&c);
        let is_thai = |c: char| ('\u{0E00}'..='\u{0E7F}').contains(&c);
        let is_han = |c: char| ('\u{4E00}'..='\u{9FFF}').contains(&c);
        let is_ja = |c: char| {
            ('\u{3040}'..='\u{30FF}').contains(&c) || ('\u{4E00}'..='\u{9FFF}').contains(&c)
        };
        let is_hangul = |c: char| ('\u{AC00}'..='\u{D7AF}').contains(&c);

        type ScriptCheck = (SignLanguage, fn(char) -> bool);
        let checks: &[ScriptCheck] = &[
            (SignLanguage::Russian, is_cyrillic),
            (SignLanguage::Greek, is_greek),
            (SignLanguage::Arabic, is_arabic),
            (SignLanguage::Persian, is_arabic),
            (SignLanguage::Hindi, is_devanagari),
            (SignLanguage::Sanskrit, is_devanagari),
            (SignLanguage::Bengali, is_bengali),
            (SignLanguage::Thai, is_thai),
            (SignLanguage::ChineseSimplified, is_han),
            (SignLanguage::ChineseTraditional, is_han),
            (SignLanguage::Japanese, is_ja),
            (SignLanguage::Korean, is_hangul),
        ];
        for &(lang, pred) in checks {
            let (start, end) = if lang.is_classical() {
                (ANCIENT_SHOP_START as u16, ANCIENT_SHOP_END as u16)
            } else {
                (0, SHOP_COUNT as u16)
            };
            for id in start..end {
                let s = shop_name(id, lang);
                assert!(has_range(s, pred), "{lang:?}[{id}] = {s:?} missing script");
            }
        }
        for lang in SignLanguage::ALL {
            if lang == SignLanguage::English {
                continue;
            }
            let (start, end) = if lang.is_classical() {
                (ANCIENT_SHOP_START, ANCIENT_SHOP_END)
            } else {
                (0, SHOP_COUNT)
            };
            let total = end - start;
            let same = (start..end)
                .filter(|&i| shop_name(i as u16, lang) == SHOPS[i].name)
                .count();
            assert!(
                same <= total / 20,
                "{lang:?} has too many untranslated entries: {same}"
            );
        }
    }

    #[test]
    fn every_shipped_city_country_maps_to_a_region_and_borders_match() {
        for city in shipped_cities() {
            assert!(
                COUNTRY_REGIONS
                    .iter()
                    .any(|&(name, _)| name == city.country),
                "unmapped country {:?} (city {:?})",
                city.country,
                city.name
            );
        }
        let region_at = |lat: f64, lon: f64| shop_region(latlon_to_geo(lat, lon));
        for (label, lat, lon, want) in [
            ("New York", 40.71, -74.01, ShopRegions::NORTH_AMERICA),
            ("San Diego", 32.72, -117.16, ShopRegions::NORTH_AMERICA),
            ("Tijuana", 32.51, -117.04, ShopRegions::LATIN_AMERICA),
            ("Mexico City", 19.43, -99.13, ShopRegions::LATIN_AMERICA),
            ("Sao Paulo", -23.55, -46.63, ShopRegions::LATIN_AMERICA),
            ("Paris", 48.86, 2.35, ShopRegions::FRANGISTAN),
            ("Athens", 37.98, 23.73, ShopRegions::FRANGISTAN),
            ("London", 51.51, -0.13, ShopRegions::FRANGISTAN),
            ("Istanbul", 41.01, 28.98, ShopRegions::MENA),
            ("Cairo", 30.04, 31.24, ShopRegions::MENA),
            ("Tehran", 35.69, 51.39, ShopRegions::MENA),
            ("Nairobi", -1.29, 36.82, ShopRegions::SUB_SAHARAN_AFRICA),
            ("Lagos", 6.45, 3.40, ShopRegions::SUB_SAHARAN_AFRICA),
            ("Delhi", 28.65, 77.23, ShopRegions::SOUTH_ASIA),
            ("Dhaka", 23.71, 90.41, ShopRegions::SOUTH_ASIA),
            ("Tokyo", 35.68, 139.76, ShopRegions::EAST_ASIA),
            ("Beijing", 39.90, 116.41, ShopRegions::EAST_ASIA),
            ("Bangkok", 13.75, 100.50, ShopRegions::SOUTHEAST_ASIA),
            ("Kupang", -10.17, 123.58, ShopRegions::SOUTHEAST_ASIA),
            ("Darwin", -12.46, 130.84, ShopRegions::OCEANIA),
            ("Sydney", -33.87, 151.21, ShopRegions::OCEANIA),
            ("Auckland", -36.85, 174.76, ShopRegions::OCEANIA),
            ("Moscow", 55.75, 37.62, ShopRegions::EURASIA),
            ("Tashkent", 41.30, 69.24, ShopRegions::EURASIA),
        ] {
            assert_eq!(region_at(lat, lon), want, "{label}");
        }
    }

    #[test]
    fn sole_mates_pun_is_gated_to_languages_with_wordplay() {
        let pun_langs: Vec<_> = SignLanguage::ALL
            .into_iter()
            .filter(|l| l.has_sole_mates_pun())
            .collect();
        assert_eq!(
            pun_langs,
            vec![
                SignLanguage::English,
                SignLanguage::Portuguese,
                SignLanguage::German,
                SignLanguage::Italian,
                SignLanguage::Dutch,
            ]
        );
    }
}

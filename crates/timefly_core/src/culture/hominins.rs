//! Archaic hominins and early *Homo sapiens*: geographic and temporal ranges, deterministic
//! species selection for overlap zones, arrival captions, and skin/behaviour traits.

use crate::deep_time::YearsBp;
use crate::hydrology::coastmask;

/// A hominin lineage represented in Time Fly.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Hominin {
    #[default]
    Sapiens,
    Neanderthal,
    Denisovan,
    Erectus,
    Floresiensis,
    Australopithecus,
}

impl Hominin {
    /// Every hominin lineage in the game.
    pub const ALL: [Hominin; 6] = [
        Hominin::Sapiens,
        Hominin::Neanderthal,
        Hominin::Denisovan,
        Hominin::Erectus,
        Hominin::Floresiensis,
        Hominin::Australopithecus,
    ];

    /// The five extinct hominin lineages players can discover.
    pub const ARCHAIC: [Hominin; 5] = [
        Hominin::Neanderthal,
        Hominin::Denisovan,
        Hominin::Erectus,
        Hominin::Floresiensis,
        Hominin::Australopithecus,
    ];

    /// Singular display name.
    pub fn name(self) -> &'static str {
        match self {
            Hominin::Sapiens => "Homo sapiens",
            Hominin::Neanderthal => "Neanderthal",
            Hominin::Denisovan => "Denisovan",
            Hominin::Erectus => "Homo erectus",
            Hominin::Floresiensis => "Homo floresiensis",
            Hominin::Australopithecus => "Australopithecus",
        }
    }

    /// Population name for arrival captions.
    pub fn plural(self) -> &'static str {
        match self {
            Hominin::Sapiens => "Early Homo sapiens",
            Hominin::Neanderthal => "Neanderthals",
            Hominin::Denisovan => "Denisovans",
            Hominin::Erectus => "Homo erectus",
            Hominin::Floresiensis => "Homo floresiensis",
            Hominin::Australopithecus => "Australopithecus",
        }
    }

    /// Stable sighting ID for the tally (`None` for modern *Homo sapiens*).
    pub fn discovery_id(self) -> Option<&'static str> {
        match self {
            Hominin::Sapiens => None,
            Hominin::Neanderthal => Some("hominin/neanderthal"),
            Hominin::Denisovan => Some("hominin/denisovan"),
            Hominin::Erectus => Some("hominin/erectus"),
            Hominin::Floresiensis => Some("hominin/floresiensis"),
            Hominin::Australopithecus => Some("hominin/australopithecus"),
        }
    }

    /// Whether this lineage built seasonal camps and shelters.
    pub fn builds_camps(self) -> bool {
        !matches!(self, Hominin::Australopithecus)
    }

    /// Whether this lineage controlled fire.
    pub fn has_fire(self) -> bool {
        !matches!(self, Hominin::Australopithecus)
    }

    /// Approximate skin-tone percent band `[light, dark]` (`None` defers to `settlement::skins`).
    pub fn skin_band(self, lat: f64, _lon: f64) -> Option<[u8; 2]> {
        match self {
            Hominin::Sapiens => None,
            Hominin::Neanderthal => Some([8, 42]),
            Hominin::Denisovan => Some(if lat < 22.0 { [46, 82] } else { [26, 62] }),
            Hominin::Erectus => Some(if lat.abs() < 24.0 { [66, 98] } else { [48, 82] }),
            Hominin::Floresiensis => Some([60, 92]),
            Hominin::Australopithecus => Some([66, 94]),
        }
    }
}

/// First age (BP) at which archaic hominins appear.
pub const ARCHAIC_MIN_AGE_BP: f64 = 38_000.0;
/// Oldest age (BP) at which hominins appear (*Australopithecus* at 3 Ma).
pub const HOMININ_MAX_AGE_BP: f64 = 4_200_000.0;

const SAPIENS: &[Hominin] = &[Hominin::Sapiens];
const NEANDERTHAL: &[Hominin] = &[Hominin::Neanderthal];
const DENISOVAN: &[Hominin] = &[Hominin::Denisovan];
const ERECTUS: &[Hominin] = &[Hominin::Erectus];
const FLORESIENSIS: &[Hominin] = &[Hominin::Floresiensis];
const AUSTRALOPITHECUS: &[Hominin] = &[Hominin::Australopithecus];
const NEANDERTHAL_SAPIENS: &[Hominin] = &[Hominin::Neanderthal, Hominin::Sapiens];
const DENISOVAN_NEANDERTHAL: &[Hominin] = &[Hominin::Denisovan, Hominin::Neanderthal];
const DENISOVAN_SAPIENS: &[Hominin] = &[Hominin::Denisovan, Hominin::Sapiens];
const ERECTUS_DENISOVAN: &[Hominin] = &[Hominin::Erectus, Hominin::Denisovan];

fn in_flores(lat: f64, lon: f64) -> bool {
    (-9.2..=-7.8).contains(&lat) && (119.6..=123.5).contains(&lon)
}

fn in_java(lat: f64, lon: f64) -> bool {
    (-9.0..=-5.5).contains(&lat) && (105.0..=115.0).contains(&lon)
}

fn in_java_sunda(lat: f64, lon: f64) -> bool {
    (-9.0..=6.0).contains(&lat) && (95.0..=119.5).contains(&lon)
}

fn in_europe(lat: f64, lon: f64) -> bool {
    let iberia = (36.0..=44.0).contains(&lat) && (-10.0..=0.0).contains(&lon);
    let mainland = (37.5..=62.0).contains(&lat) && (-11.0..=45.0).contains(&lon);
    let south_med = (35.0..=38.0).contains(&lat) && (12.0..=33.0).contains(&lon);
    iberia || mainland || south_med
}

fn in_levant(lat: f64, lon: f64) -> bool {
    (28.0..=36.0).contains(&lat) && (33.0..=40.0).contains(&lon)
}

fn in_levant_zagros_caucasus(lat: f64, lon: f64) -> bool {
    (27.0..=44.0).contains(&lat) && (33.0..=58.0).contains(&lon)
}

fn in_europe_west_asia(lat: f64, lon: f64) -> bool {
    in_europe(lat, lon) || ((28.0..=62.0).contains(&lat) && (33.0..=60.0).contains(&lon))
}

fn in_altai_corridor(lat: f64, lon: f64, min_lat: f64, max_lat: f64) -> bool {
    (min_lat..=max_lat).contains(&lat) && (58.0..=98.0).contains(&lon)
}

fn in_east_southeast_asia(lat: f64, lon: f64) -> bool {
    (-10.0..=50.0).contains(&lat) && (90.0..=145.0).contains(&lon)
}

fn in_south_east_asia(lat: f64, lon: f64) -> bool {
    (-10.0..=50.0).contains(&lat) && (68.0..=145.0).contains(&lon)
}

fn in_africa(lat: f64, lon: f64) -> bool {
    (-36.0..=37.5).contains(&lat) && (-18.0..=52.0).contains(&lon)
}

fn in_africa_arabia(lat: f64, lon: f64) -> bool {
    (-36.0..=37.5).contains(&lat) && (-18.0..=60.0).contains(&lon)
}

fn in_south_asia(lat: f64, lon: f64) -> bool {
    (5.0..=36.0).contains(&lat) && (60.0..=92.0).contains(&lon)
}

fn in_sahul(lat: f64, lon: f64) -> bool {
    (-45.0..=0.0).contains(&lat) && (112.0..=156.0).contains(&lon)
}

fn in_tibet(lat: f64, lon: f64) -> bool {
    (27.0..=40.0).contains(&lat) && (78.0..=104.0).contains(&lon)
}

fn in_australopithecus_africa(lat: f64, lon: f64) -> bool {
    (-34.5..=18.0).contains(&lat) && (12.0..=48.0).contains(&lon)
}

fn in_erectus_eurasia(lat: f64, lon: f64) -> bool {
    (-10.0..=52.0).contains(&lat) && (-11.0..=125.0).contains(&lon)
}

fn range_50ka(lat: f64, lon: f64) -> &'static [Hominin] {
    if in_flores(lat, lon) {
        FLORESIENSIS
    } else if in_europe(lat, lon) || in_levant_zagros_caucasus(lat, lon) {
        NEANDERTHAL_SAPIENS
    } else if in_altai_corridor(lat, lon, 42.0, 58.0) {
        DENISOVAN_NEANDERTHAL
    } else if in_east_southeast_asia(lat, lon) {
        DENISOVAN_SAPIENS
    } else if in_africa_arabia(lat, lon) || in_south_asia(lat, lon) || in_sahul(lat, lon) {
        SAPIENS
    } else {
        &[]
    }
}

fn range_100ka(lat: f64, lon: f64) -> &'static [Hominin] {
    if in_flores(lat, lon) {
        FLORESIENSIS
    } else if in_java(lat, lon) {
        ERECTUS_DENISOVAN
    } else if in_levant(lat, lon) {
        NEANDERTHAL_SAPIENS
    } else if in_europe_west_asia(lat, lon) {
        NEANDERTHAL
    } else if in_altai_corridor(lat, lon, 38.0, 58.0) {
        DENISOVAN_NEANDERTHAL
    } else if in_south_east_asia(lat, lon) {
        DENISOVAN
    } else if in_africa_arabia(lat, lon) {
        SAPIENS
    } else {
        &[]
    }
}

fn range_300ka(lat: f64, lon: f64) -> &'static [Hominin] {
    if in_flores(lat, lon) {
        FLORESIENSIS
    } else if in_java_sunda(lat, lon) {
        ERECTUS
    } else if in_europe_west_asia(lat, lon) && lat <= 58.0 {
        NEANDERTHAL
    } else if in_altai_corridor(lat, lon, 38.0, 56.0) {
        DENISOVAN_NEANDERTHAL
    } else if (6.0..=48.0).contains(&lat) && (68.0..=135.0).contains(&lon) {
        DENISOVAN
    } else if in_africa(lat, lon) {
        SAPIENS
    } else {
        &[]
    }
}

/// The hominin lineages present near `(lat, lon)` at `age`.
pub fn hominins_at(lat: f64, lon: f64, age: YearsBp) -> &'static [Hominin] {
    if age.0 < ARCHAIC_MIN_AGE_BP {
        return SAPIENS;
    }
    if age.0 < 60_000.0 {
        range_50ka(lat, lon)
    } else if age.0 < 130_000.0 {
        range_100ka(lat, lon)
    } else if age.0 < 400_000.0 {
        range_300ka(lat, lon)
    } else if age.0 < 2_000_000.0 {
        if in_africa(lat, lon) || in_erectus_eurasia(lat, lon) || in_flores(lat, lon) {
            ERECTUS
        } else {
            &[]
        }
    } else if age.0 < HOMININ_MAX_AGE_BP && in_australopithecus_africa(lat, lon) {
        AUSTRALOPITHECUS
    } else {
        &[]
    }
}

fn mix_seed(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^ (x >> 16)
}

/// Deterministically pick one lineage from [`hominins_at`] for a camp or band seeded by `seed`.
pub fn pick_at(lat: f64, lon: f64, age: YearsBp, seed: u32) -> Option<Hominin> {
    let list = hominins_at(lat, lon, age);
    if list.is_empty() {
        return None;
    }
    let idx = mix_seed(seed ^ 0x51a7_9f13) as usize % list.len();
    Some(list[idx])
}

fn on_land(lat: f64, lon: f64) -> bool {
    [
        (0.0, 0.0),
        (0.04, 0.0),
        (-0.04, 0.0),
        (0.0, 0.04),
        (0.0, -0.04),
    ]
    .iter()
    .any(|&(dy, dx)| coastmask::land_at(lat + dy, lon + dx))
}

fn region_label(lat: f64, lon: f64, here: &[Hominin]) -> &'static str {
    match here {
        [Hominin::Australopithecus] => {
            if lat < -18.0 {
                "Australopithecus · Southern Africa"
            } else if lon < 26.0 {
                "Australopithecus · Central Africa"
            } else {
                "Australopithecus · East Africa"
            }
        }
        [Hominin::Erectus] => {
            if in_flores(lat, lon) {
                "Homo erectus · Flores"
            } else if in_java_sunda(lat, lon) {
                "Homo erectus · Java and Sunda"
            } else if in_africa(lat, lon) && !in_europe(lat, lon) && !in_levant(lat, lon) {
                "Homo erectus · Africa"
            } else {
                "Homo erectus · Eurasia"
            }
        }
        [Hominin::Floresiensis] => "Homo floresiensis · Flores",
        [Hominin::Erectus, Hominin::Denisovan] => "Homo erectus and Denisovans · Java",
        [Hominin::Denisovan, Hominin::Neanderthal] => {
            "Neanderthals and Denisovans · Altai and Central Asia"
        }
        _ => region_label_late(lat, lon, here),
    }
}

fn region_label_late(lat: f64, lon: f64, here: &[Hominin]) -> &'static str {
    match here {
        [Hominin::Neanderthal] => {
            if in_europe(lat, lon) {
                "Neanderthals · Europe"
            } else {
                "Neanderthals · West Asia"
            }
        }
        [Hominin::Neanderthal, Hominin::Sapiens] => {
            if in_europe(lat, lon) {
                "Neanderthals and early Homo sapiens · Europe"
            } else if in_levant(lat, lon) {
                "Neanderthals and early Homo sapiens · Levant"
            } else {
                "Neanderthals and early Homo sapiens · West Asia"
            }
        }
        [Hominin::Denisovan] => {
            if in_tibet(lat, lon) {
                "Denisovans · Tibetan Plateau"
            } else if lat < 22.0 {
                "Denisovans · Southeast Asia"
            } else {
                "Denisovans · East Asia"
            }
        }
        [Hominin::Denisovan, Hominin::Sapiens] => {
            if in_tibet(lat, lon) {
                "Denisovans and early Homo sapiens · Tibetan Plateau"
            } else if lat < 22.0 {
                "Denisovans and early Homo sapiens · Southeast Asia"
            } else {
                "Denisovans and early Homo sapiens · East Asia"
            }
        }
        [Hominin::Sapiens] => {
            if in_africa(lat, lon) {
                "Early Homo sapiens · Africa"
            } else if in_south_asia(lat, lon) {
                "Early Homo sapiens · South Asia"
            } else if in_sahul(lat, lon) {
                "Early Homo sapiens · Sahul"
            } else {
                "Early Homo sapiens · Arabia"
            }
        }
        _ => "",
    }
}

/// Arrival caption naming the hominin population(s) at `(lat, lon)` and `age`.
pub fn caption_at(lat: f64, lon: f64, age: YearsBp) -> Option<&'static str> {
    if !(ARCHAIC_MIN_AGE_BP..HOMININ_MAX_AGE_BP).contains(&age.0) {
        return None;
    }
    let here = hominins_at(lat, lon, age);
    if here.is_empty() || !on_land(lat, lon) {
        return None;
    }
    let label = region_label(lat, lon, here);
    (!label.is_empty()).then_some(label)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges_match_key_fossil_sites_and_eras() {
        let bp = YearsBp;
        // 3 Ma: Australopithecus only in Africa.
        assert_eq!(
            hominins_at(11.1, 40.5, bp(3.0e6)),
            [Hominin::Australopithecus]
        ); // Hadar
        assert_eq!(
            hominins_at(-2.99, 35.35, bp(3.0e6)),
            [Hominin::Australopithecus]
        ); // Olduvai
        assert_eq!(
            hominins_at(-26.01, 27.73, bp(3.0e6)),
            [Hominin::Australopithecus]
        ); // Sterkfontein
        assert!(hominins_at(48.8, 2.3, bp(3.0e6)).is_empty());
        assert!(hominins_at(40.0, -74.0, bp(3.0e6)).is_empty());

        // 1 Ma: Homo erectus across Africa, Eurasia, Java, Flores.
        assert_eq!(hominins_at(-2.99, 35.35, bp(1.0e6)), [Hominin::Erectus]);
        assert_eq!(hominins_at(-7.44, 110.83, bp(1.0e6)), [Hominin::Erectus]); // Sangiran
        assert_eq!(hominins_at(-8.53, 120.44, bp(1.0e6)), [Hominin::Erectus]); // Flores
        assert_eq!(hominins_at(41.33, 44.20, bp(1.0e6)), [Hominin::Erectus]); // Dmanisi

        // 300 ka: Sapiens in Africa, Neanderthals in Europe, Denisovan/Neanderthal in Altai,
        // Floresiensis on Flores, Erectus on Java.
        assert_eq!(hominins_at(31.86, -8.87, bp(300_000.0)), [Hominin::Sapiens]); // Jebel Irhoud
        assert_eq!(
            hominins_at(36.12, -5.34, bp(300_000.0)),
            [Hominin::Neanderthal]
        ); // Gibraltar
        assert_eq!(
            hominins_at(51.40, 84.68, bp(300_000.0)),
            [Hominin::Denisovan, Hominin::Neanderthal]
        ); // Denisova Cave
        assert_eq!(
            hominins_at(-8.53, 120.44, bp(300_000.0)),
            [Hominin::Floresiensis]
        );
        assert_eq!(
            hominins_at(-7.44, 110.83, bp(300_000.0)),
            [Hominin::Erectus]
        );

        // 100 ka: Mount Carmel overlap, Europe Neanderthals, Altai overlap, Flores.
        assert_eq!(
            hominins_at(32.67, 34.97, bp(100_000.0)),
            [Hominin::Neanderthal, Hominin::Sapiens]
        );
        assert_eq!(
            hominins_at(48.8, 2.3, bp(100_000.0)),
            [Hominin::Neanderthal]
        );
        assert_eq!(
            hominins_at(36.83, 44.22, bp(100_000.0)),
            [Hominin::Neanderthal]
        ); // Shanidar
        assert_eq!(
            hominins_at(51.40, 84.68, bp(100_000.0)),
            [Hominin::Denisovan, Hominin::Neanderthal]
        );
        assert_eq!(
            hominins_at(-8.53, 120.44, bp(100_000.0)),
            [Hominin::Floresiensis]
        );

        // 50 ka: Europe overlap, Altai overlap, Flores, East Asia overlap.
        assert_eq!(
            hominins_at(48.8, 2.3, bp(50_000.0)),
            [Hominin::Neanderthal, Hominin::Sapiens]
        );
        assert_eq!(
            hominins_at(36.12, -5.34, bp(50_000.0)),
            [Hominin::Neanderthal, Hominin::Sapiens]
        );
        assert_eq!(
            hominins_at(51.40, 84.68, bp(50_000.0)),
            [Hominin::Denisovan, Hominin::Neanderthal]
        );
        assert_eq!(
            hominins_at(-8.53, 120.44, bp(50_000.0)),
            [Hominin::Floresiensis]
        );
        assert_eq!(
            hominins_at(35.0, 110.0, bp(50_000.0)),
            [Hominin::Denisovan, Hominin::Sapiens]
        );

        // < 38 ka: Sapiens only.
        assert_eq!(hominins_at(48.8, 2.3, bp(21_000.0)), [Hominin::Sapiens]);
        assert_eq!(hominins_at(-8.53, 120.44, bp(0.0)), [Hominin::Sapiens]);
    }

    #[test]
    fn pick_at_is_deterministic_and_covers_overlap_zones() {
        let mut seen = std::collections::HashSet::new();
        for seed in 0..32 {
            let pick = pick_at(51.40, 84.68, YearsBp(100_000.0), seed).unwrap();
            assert_eq!(
                pick,
                pick_at(51.40, 84.68, YearsBp(100_000.0), seed).unwrap()
            );
            seen.insert(pick);
        }
        assert!(seen.contains(&Hominin::Denisovan));
        assert!(seen.contains(&Hominin::Neanderthal));
        assert_eq!(pick_at(40.0, -74.0, YearsBp(3.0e6), 1), None);
    }

    #[test]
    fn captions_stay_silent_in_ocean_and_modern_eras() {
        assert_eq!(caption_at(-45.0, -20.0, YearsBp(300_000.0)), None);
        assert_eq!(caption_at(48.8, 2.3, YearsBp(21_000.0)), None);
        assert_eq!(caption_at(48.8, 2.3, YearsBp(0.0)), None);
        assert_eq!(
            caption_at(11.1, 40.5, YearsBp(3.0e6)),
            Some("Australopithecus · East Africa")
        );
        assert_eq!(
            caption_at(-26.01, 27.73, YearsBp(3.0e6)),
            Some("Australopithecus · Southern Africa")
        );
        assert_eq!(
            caption_at(-8.53, 120.44, YearsBp(100_000.0)),
            Some("Homo floresiensis · Flores")
        );
        assert_eq!(
            caption_at(51.40, 84.68, YearsBp(100_000.0)),
            Some("Neanderthals and Denisovans · Altai and Central Asia")
        );
        assert_eq!(
            caption_at(32.67, 34.97, YearsBp(100_000.0)),
            Some("Neanderthals and early Homo sapiens · Levant")
        );
    }

    #[test]
    fn plural_names_cover_every_lineage() {
        let plurals: Vec<&str> = Hominin::ALL.into_iter().map(Hominin::plural).collect();
        assert_eq!(
            plurals,
            vec![
                "Early Homo sapiens",
                "Neanderthals",
                "Denisovans",
                "Homo erectus",
                "Homo floresiensis",
                "Australopithecus",
            ]
        );
    }

    #[test]
    fn region_label_late_covers_every_overlap_and_region() {
        // Neanderthal alone
        assert_eq!(
            region_label_late(48.8, 2.3, NEANDERTHAL),
            "Neanderthals · Europe"
        );
        assert_eq!(
            region_label_late(36.83, 44.22, NEANDERTHAL),
            "Neanderthals · West Asia"
        );
        // Neanderthal + Sapiens
        assert_eq!(
            region_label_late(48.8, 2.3, NEANDERTHAL_SAPIENS),
            "Neanderthals and early Homo sapiens · Europe"
        );
        assert_eq!(
            region_label_late(32.67, 34.97, NEANDERTHAL_SAPIENS),
            "Neanderthals and early Homo sapiens · Levant"
        );
        assert_eq!(
            region_label_late(36.83, 44.22, NEANDERTHAL_SAPIENS),
            "Neanderthals and early Homo sapiens · West Asia"
        );
        // Denisovan alone
        assert_eq!(
            region_label_late(33.0, 92.0, DENISOVAN),
            "Denisovans · Tibetan Plateau"
        );
        assert_eq!(
            region_label_late(15.0, 105.0, DENISOVAN),
            "Denisovans · Southeast Asia"
        );
        assert_eq!(
            region_label_late(35.0, 110.0, DENISOVAN),
            "Denisovans · East Asia"
        );
        // Denisovan + Sapiens
        assert_eq!(
            region_label_late(33.0, 92.0, DENISOVAN_SAPIENS),
            "Denisovans and early Homo sapiens · Tibetan Plateau"
        );
        assert_eq!(
            region_label_late(15.0, 105.0, DENISOVAN_SAPIENS),
            "Denisovans and early Homo sapiens · Southeast Asia"
        );
        assert_eq!(
            region_label_late(35.0, 110.0, DENISOVAN_SAPIENS),
            "Denisovans and early Homo sapiens · East Asia"
        );
        // Sapiens alone
        assert_eq!(
            region_label_late(0.0, 20.0, SAPIENS),
            "Early Homo sapiens · Africa"
        );
        assert_eq!(
            region_label_late(20.0, 78.0, SAPIENS),
            "Early Homo sapiens · South Asia"
        );
        assert_eq!(
            region_label_late(-25.0, 135.0, SAPIENS),
            "Early Homo sapiens · Sahul"
        );
        assert_eq!(
            region_label_late(22.0, 56.0, SAPIENS),
            "Early Homo sapiens · Arabia"
        );
        assert_eq!(region_label_late(0.0, 0.0, &[]), "");
    }

    #[test]
    fn australopithecus_neither_builds_camps_nor_makes_fire() {
        assert!(!Hominin::Australopithecus.builds_camps());
        assert!(!Hominin::Australopithecus.has_fire());
        for kind in [
            Hominin::Sapiens,
            Hominin::Neanderthal,
            Hominin::Denisovan,
            Hominin::Erectus,
            Hominin::Floresiensis,
        ] {
            assert!(kind.builds_camps());
            assert!(kind.has_fire());
        }
    }
}

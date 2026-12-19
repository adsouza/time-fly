//! Parts of present-day countries that the colony table (`colonies`) tells
//! apart, and the Ottoman vassal principalities on the Danube.
//!
//! Europe's still-held conquests (Tony, 17 December 2026): Catalonia,
//! Valencia and the Balearics from the Nueva Planta decrees, Upper Navarre
//! from 1512, the Basque provinces from the abolition of their fueros in
//! 1876, Northern Catalonia from 1659 and Corsica from 1769, each to the
//! present. Elsewhere, the colonies the survey's present-day countries hide:
//! British Somaliland, the Italian Dodecanese, French Hatay, Kwangchowan and
//! Nosy Be. In eastern Europe (the same day): the partitions of Poland,
//! the Russian Baltic and Finland, Crimea, Bessarabia, Lombardy–Venetia, and
//! Western Ukraine and Belarus under Poland and then the Soviet Union, each
//! until independence. In the south (the same day): Spanish Naples,
//! Aragonese and Spanish Sardinia, Venetian Crete and Cyprus, British
//! Gibraltar until its 1967 referendum, and Italian South Tyrol until the
//! 1972 autonomy statute. Overseas (the same day, "colonial years only"):
//! France's Caribbean and Indian Ocean colonies until they became
//! departments in 1946, Mayotte until its 1976 vote, New Caledonia until
//! the 1998 Nouméa Accord vote, French Polynesia until the 1958 vote, and
//! Puerto Rico until the 1952 commonwealth. Dates and sources in
//! data/culture/political/README.md.

mod blanks;
mod outlines;

use super::empires::inside;
use super::territories::date;
use crate::deep_time::YearCe;
use outlines::*;

/// Colony-table name, the name it reads by, and its outlines.
type Part = (&'static str, &'static str, &'static [&'static [[f64; 2]]]);

const PARTS: &[Part] = &[
    ("Catalonia", "Catalonia", &[CATALONIA]),
    ("Valencia", "Valencia", &[VALENCIA_0, VALENCIA_1]),
    ("Menorca", "Menorca", &[MENORCA]),
    (
        "Majorca",
        "Balearic Islands",
        &[MAJORCA, IBIZA, FORMENTERA, CABRERA],
    ),
    ("Navarre", "Navarre", &[NAVARRE_0, NAVARRE_1]),
    ("Basque Country", "Basque Country", &[BASQUE]),
    (
        "Northern Catalonia",
        "Northern Catalonia",
        &[NORTHERN_CATALONIA],
    ),
    ("Corsica", "Corsica", &[CORSICA]),
    (
        "British Somaliland",
        "British Somaliland",
        &[BRITISH_SOMALILAND],
    ),
    ("Dodecanese", "Dodecanese", &[DODECANESE]),
    ("Hatay", "Hatay", &[HATAY]),
    ("Kwangchowan", "Kwangchowan", &[KWANGCHOWAN]),
    ("Nosy Be", "Nosy Be", &[NOSY_BE]),
    ("Crimea", "Crimea", &[CRIMEA]),
    ("Eastern Galicia", "Eastern Galicia", &[EAST_GALICIA]),
    ("Volhynia", "Volhynia", &[VOLHYNIA]),
    ("Western Belarus", "Western Belarus", &[WESTERN_BELARUS]),
    ("Kraków", "Galicia", &[KRAKOW]),
    ("Galicia", "Galicia", &[GALICIA]),
    ("Congress Poland", "Kingdom of Poland", &[CONGRESS_POLAND]),
    ("Gdańsk", "Pomerelia", &[GDANSK]),
    ("Pomerelia", "Pomerelia", &[POMERELIA]),
    ("Greater Poland", "Greater Poland", &[GREATER_POLAND]),
    ("Bessarabia", "Bessarabia", &[BESSARABIA]),
    ("Lithuania", "Lithuania", &[LITHUANIA_RUSSIAN]),
    ("Courland", "Courland", &[COURLAND]),
    ("Livonia", "Livonia", &[LIVONIA_LV]),
    ("Latgale", "Latgale", &[LATGALE]),
    (
        "Estonia",
        "Estonia",
        &[
            REVAL_0,
            REVAL_1,
            REVAL_2,
            LIVONIA_EE_0,
            LIVONIA_EE_1,
            LIVONIA_EE_2,
            LIVONIA_EE_3,
        ],
    ),
    ("Old Finland", "Finland", &[OLD_FINLAND]),
    ("Lombardy", "Lombardy", &[LOMBARDY]),
    ("Venetia", "Venetia", &[VENETIA]),
    ("Naples", "Kingdom of Naples", &[NAPLES_0, NAPLES_1]),
    ("Sardinia", "Sardinia", &[SARDINIA]),
    ("Crete", "Crete", &[CRETE_0, CRETE_1]),
    ("South Tyrol", "South Tyrol", &[SOUTH_TYROL]),
    ("French Guiana", "French Guiana", &[FRENCH_GUIANA]),
    ("Guadeloupe", "Guadeloupe", &[GUADELOUPE]),
    ("Martinique", "Martinique", &[MARTINIQUE]),
    ("Réunion", "Réunion", &[REUNION]),
    ("Mayotte", "Mayotte", &[MAYOTTE]),
    ("New Caledonia", "New Caledonia", &[NEW_CALEDONIA]),
    ("French Polynesia", "French Polynesia", &[FRENCH_POLYNESIA]),
    ("Puerto Rico", "Puerto Rico", &[PUERTO_RICO_ISLAND]),
];

fn part(lon: f64, lat: f64) -> Option<&'static Part> {
    PARTS
        .iter()
        .find(|(_, _, outlines)| outlines.iter().any(|o| inside(o, lon, lat)))
}

/// The colony-table name for a part the survey's present-day country does
/// not tell apart.
pub(super) fn region(lon: f64, lat: f64) -> Option<&'static str> {
    part(lon, lat).map(|(name, _, _)| *name)
}

/// The name a part reads by where its line names nothing else once the
/// occupier's own state is dropped, as Barcelona's "Spain".
pub(super) fn own_name(country: &str) -> Option<&'static str> {
    PARTS
        .iter()
        .find(|(name, _, _)| *name == country)
        .map(|(_, own, _)| *own)
}

/// A principality under Ottoman overlordship: its name, outline and years.
type Vassal = (&'static str, &'static [[f64; 2]], YearCe, YearCe);

/// The Danubian principalities and Serbia, which kept their own princes
/// under the sultan: Wallachia from Mircea's tribute (1417), Moldavia from
/// Petru Aron's (1456), Serbia from Miloš Obrenović's recognition as
/// prince (1817), the United Principalities from Cuza's double election
/// (1859), all until the Treaty of Berlin (1878). Southern Bukovina left
/// with Austria in 1775 and Bessarabia with Russia in 1812.
const VASSALS: &[Vassal] = &[
    (
        "Principality of Wallachia",
        WALLACHIA,
        YearCe(1417.),
        UNITED,
    ),
    ("United Principalities", WALLACHIA, UNITED, BERLIN),
    ("Principality of Moldavia", MOLDAVIA, YearCe(1456.), UNITED),
    ("United Principalities", MOLDAVIA, UNITED, BERLIN),
    (
        "Principality of Moldavia",
        SUCEAVA,
        YearCe(1456.),
        date(1775, 5, 7),
    ),
    (
        "Principality of Moldavia",
        BESSARABIA,
        YearCe(1456.),
        date(1812, 5, 28),
    ),
    ("Principality of Serbia", SERBIA, date(1817, 11, 6), BERLIN),
];

/// Cuza's election in Wallachia united the principalities.
const UNITED: YearCe = date(1859, 1, 24);
/// The Treaty of Berlin made Romania and Serbia independent.
const BERLIN: YearCe = date(1878, 7, 13);

/// Name a vassal principality where the survey reads the Ottoman Empire:
/// the principality, then "Ottoman overlordship", as with the Ryūkyū
/// Kingdom under Satsuma.
pub(super) fn fill(labels: Vec<String>, (lon, lat, year): (f64, f64, YearCe)) -> Vec<String> {
    let labels = blanks::fill(
        cyprus_tribute(puerto_rico(labels, (lon, lat, year)), (lon, lat, year)),
        (lon, lat, year),
    );
    let Some(&(name, ..)) = VASSALS.iter().find(|(_, outline, from, until)| {
        *from <= year && year < *until && inside(outline, lon, lat)
    }) else {
        return labels;
    };
    let mut labels: Vec<String> = labels
        .into_iter()
        .filter(|l| l != "Ottoman Empire")
        .collect();
    if !labels.iter().any(|l| l == name) {
        labels.insert(0, name.to_owned());
    }
    labels.push("Ottoman overlordship".to_owned());
    labels
}

/// Puerto Rico, with Vieques and Culebra.
const PUERTO_RICO: [f64; 4] = [-67.95, 17.85, -65.2, 18.55];
/// Mexico's independence ended the Viceroyalty of New Spain.
const MEXICO: YearCe = date(1821, 9, 27);

/// The survey keeps Puerto Rico in the Viceroyalty of New Spain after
/// Mexico's independence; it was the Captaincy General of Puerto Rico.
fn puerto_rico(labels: Vec<String>, (lon, lat, year): (f64, f64, YearCe)) -> Vec<String> {
    let [w, s, e, n] = PUERTO_RICO;
    if year < MEXICO || !(w <= lon && lon <= e && s <= lat && lat <= n) {
        return labels;
    }
    labels
        .into_iter()
        .map(|l| match l.as_str() {
            "Viceroyalty of New Spain" => "Captaincy General of Puerto Rico".to_owned(),
            _ => l,
        })
        .collect()
}

/// Cyprus.
const CYPRUS: [f64; 4] = [32.2, 34.5, 34.7, 35.75];
/// The Ottoman conquest of Egypt passed the Mamluks' tribute from Venetian
/// Cyprus to the sultan.
const MAMLUKS_FALL: YearCe = date(1517, 1, 22);
/// Famagusta's surrender ended Venetian Cyprus.
const FAMAGUSTA: YearCe = date(1571, 8, 5);

/// Venice paid the sultan tribute for Cyprus from 1517 but held and ruled
/// it; the survey's "Ottoman Empire" there names the overlord, not the
/// ruler, so the Venetian occupation line stands alone.
fn cyprus_tribute(labels: Vec<String>, (lon, lat, year): (f64, f64, YearCe)) -> Vec<String> {
    let [w, s, e, n] = CYPRUS;
    if !(MAMLUKS_FALL..FAMAGUSTA).contains(&year) || !(w <= lon && lon <= e && s <= lat && lat <= n)
    {
        return labels;
    }
    labels
        .into_iter()
        .filter(|l| l != "Ottoman Empire")
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_parts_are_told_apart() {
        assert_eq!(region(2.17, 41.39), Some("Catalonia"), "Barcelona");
        assert_eq!(region(-0.38, 39.47), Some("Valencia"));
        assert_eq!(region(-0.48, 38.35), Some("Valencia"), "Alicante");
        assert_eq!(region(2.65, 39.57), Some("Majorca"), "Palma");
        assert_eq!(region(4.27, 39.89), Some("Menorca"), "Mahón");
        assert_eq!(region(1.43, 38.91), Some("Majorca"), "Ibiza");
        assert_eq!(region(-1.64, 42.81), Some("Navarre"), "Pamplona");
        assert_eq!(region(-2.93, 43.26), Some("Basque Country"), "Bilbao");
        assert_eq!(
            region(-1.98, 43.32),
            Some("Basque Country"),
            "San Sebastián"
        );
        assert_eq!(region(-2.67, 42.85), Some("Basque Country"), "Vitoria");
        assert_eq!(region(2.9, 42.7), Some("Northern Catalonia"), "Perpignan");
        assert_eq!(region(8.74, 41.92), Some("Corsica"), "Ajaccio");
        assert_eq!(region(-1.47, 43.49), None, "Bayonne is French Basque");
        assert_eq!(region(-0.88, 41.65), None, "Zaragoza");
        assert_eq!(region(44.06, 9.56), Some("British Somaliland"), "Hargeisa");
        assert_eq!(region(47.37, 10.62), Some("British Somaliland"), "Erigavo");
        assert_eq!(region(48.48, 8.4), None, "Garowe was Italian");
        assert_eq!(region(28.22, 36.43), Some("Dodecanese"), "Rhodes");
        assert_eq!(region(36.16, 36.2), Some("Hatay"), "Antakya");
        assert_eq!(region(110.36, 21.27), Some("Kwangchowan"), "Zhanjiang");
        assert_eq!(region(48.27, -13.33), Some("Nosy Be"));
        assert_eq!(region(14.25, 40.85), Some("Naples"));
        assert_eq!(region(16.87, 41.12), Some("Naples"), "Bari");
        assert_eq!(region(15.65, 38.11), Some("Naples"), "Reggio Calabria");
        assert_eq!(region(13.4, 42.35), Some("Naples"), "L'Aquila");
        assert_eq!(region(12.5, 41.9), None, "Rome");
        assert_eq!(region(13.36, 38.12), None, "Palermo");
        assert_eq!(region(9.11, 39.22), Some("Sardinia"), "Cagliari");
        assert_eq!(region(8.32, 40.56), Some("Sardinia"), "Alghero");
        assert_eq!(region(25.13, 35.34), Some("Crete"), "Heraklion");
        assert_eq!(region(24.02, 35.51), Some("Crete"), "Chania");
        assert_eq!(region(11.35, 46.5), Some("South Tyrol"), "Bolzano");
        assert_eq!(region(11.66, 46.72), Some("South Tyrol"), "Brixen");
        assert_eq!(region(11.12, 46.07), None, "Trento");
        assert_eq!(region(-52.33, 4.94), Some("French Guiana"), "Cayenne");
        assert_eq!(region(-54.4, 5.62), None, "Moengo is in Suriname");
        assert_eq!(region(-61.53, 16.24), Some("Guadeloupe"));
        assert_eq!(region(-61.39, 15.3), None, "Dominica");
        assert_eq!(region(-61.07, 14.6), Some("Martinique"));
        assert_eq!(region(55.45, -20.88), Some("Réunion"));
        assert_eq!(region(45.23, -12.78), Some("Mayotte"));
        assert_eq!(region(166.44, -22.27), Some("New Caledonia"), "Nouméa");
        assert_eq!(region(-149.57, -17.54), Some("French Polynesia"));
        assert_eq!(region(-66.1, 18.45), Some("Puerto Rico"), "San Juan");
    }

    #[test]
    fn vassals_name_their_principality_under_the_sultan() {
        let line = |lon, lat, year| fill(vec!["Ottoman Empire".to_owned()], (lon, lat, year));
        let bucharest = (26.1, 44.43);
        assert_eq!(
            line(bucharest.0, bucharest.1, YearCe(1526.)),
            ["Principality of Wallachia", "Ottoman overlordship"]
        );
        assert_eq!(
            line(bucharest.0, bucharest.1, YearCe(1857.)),
            ["Principality of Wallachia", "Ottoman overlordship"]
        );
        assert_eq!(
            line(27.59, 47.16, YearCe(1860.)),
            ["United Principalities", "Ottoman overlordship"],
            "Iași"
        );
        assert_eq!(line(26.1, 44.43, YearCe(1880.)), ["Ottoman Empire"]);
        assert_eq!(
            line(20.46, 44.81, YearCe(1857.)),
            ["Principality of Serbia", "Ottoman overlordship"],
            "Belgrade"
        );
        assert_eq!(line(21.9, 43.32, YearCe(1857.)), ["Ottoman Empire"], "Niš");
        assert_eq!(line(20.46, 44.81, YearCe(1776.)), ["Ottoman Empire"]);
        assert_eq!(
            line(28.86, 47.01, YearCe(1776.)).len(),
            2,
            "Chișinău was Moldavian"
        );
        assert_eq!(line(28.86, 47.01, YearCe(1857.)), ["Ottoman Empire"]);
    }
}

//! Long runs of occupation that neither the colony table nor the empire
//! borders date well: Palestine from Babylon to the British Mandate, and
//! Malta from Carthage to independence (Tony, survey doc D8, 17 December
//! 2026). See data/culture/political/README.md.

use super::palestine;
use crate::deep_time::YearCe;

/// One era: from when, and who held the land then. An empty occupier is a
/// state of the people's own, or a conquest whose state became their own
/// (the Arab caliphates in Palestine), which ends a run.
type Era = (YearCe, &'static str);

/// Palestine before the British Mandate ended. Astronomical years: 1 BCE
/// is zero, so 586 BCE is −585.
const PALESTINE: &[Era] = &[
    (YearCe(-585.), "Babylonian"),
    (YearCe(-538.), "Achaemenid"),
    (YearCe(-331.), "Macedonian"),
    (YearCe(-300.), "Ptolemaic"),
    (YearCe(-199.), "Seleucid"),
    // The Hasmonean kingdom from Simon Thassi.
    (YearCe(-139.), ""),
    (YearCe(-62.), "Roman"),
    // The Parthians' client Antigonus, until Herod took Jerusalem.
    (YearCe(-39.), "Parthian"),
    (YearCe(-36.), "Roman"),
    (YearCe(395.), "Byzantine"),
    (YearCe(614.4), "Sasanian"),
    (YearCe(629.), "Byzantine"),
    // The Arab conquest from Yarmouk: the caliphates, and the Seljuk
    // sultans who ruled in the Abbasid caliph's name, are not occupation.
    (YearCe(636.6), ""),
    (YearCe(1099.54), "Crusader"),
    (YearCe(1187.75), "Ayyubid"),
    (YearCe(1260.7), "Mamluk"),
    (YearCe(1516.9), "Ottoman"),
    (YearCe(1917.85), "British"),
];

/// The Mandate's end; the lines after it are Palestine's own (palestine.rs).
const MANDATE_ENDS: YearCe = YearCe(1948. + 134. / 366.);

/// Acre fell to Saladin with Jerusalem, but the Third Crusade took it back in July 1191 and it
/// was the Crusaders' capital until the Mamluks took it in May 1291.
const ACRE_RETAKEN: YearCe = YearCe(1191.53);
const ACRE_FALLS: YearCe = YearCe(1291.38);
const ACRE_BOX: [f64; 4] = [35.03, 32.85, 35.15, 33.0];

/// Malta until independence. The Phoenicians settled among the islanders
/// from about 700 BCE; the run starts when Carthage ruled them.
const MALTA: &[Era] = &[
    (YearCe(-549.), "Carthaginian"),
    (YearCe(-217.), "Roman"),
    (YearCe(535.), "Byzantine"),
    (YearCe(870.6), "Aghlabid"),
    (YearCe(909.), "Fatimid"),
    (YearCe(1091.), "Norman"),
    (YearCe(1194.9), "Hohenstaufen"),
    (YearCe(1266.15), "Angevin"),
    (YearCe(1283.5), "Aragonese"),
    (YearCe(1530.2), "Hospitaller"),
    (YearCe(1798.45), "French"),
    (YearCe(1800.68), "British"),
    (YearCe(1964.72), ""),
];

/// Malta, Gozo and Comino.
const MALTA_BOX: [f64; 4] = [14.15, 35.78, 14.6, 36.1];

/// Where a run of eras applies: its eras, until when, the land's own name
/// for a line that names nothing else, and the survey's names for the
/// holding states, which the occupation replaces.
struct Land {
    eras: &'static [Era],
    until: YearCe,
    name: &'static str,
    holders: &'static [&'static str],
}

const PALESTINE_LAND: Land = Land {
    eras: PALESTINE,
    until: MANDATE_ENDS,
    name: "Palestine",
    holders: &[],
};

const MALTA_LAND: Land = Land {
    eras: MALTA,
    until: YearCe::INFINITY,
    name: "Malta",
    holders: &[
        "Carthage",
        "Roman Republic",
        "Aghlabid Emirate",
        "Fatimid Caliphate",
        "Emirate of Sicily",
        "Kingdom of Sicily",
        "Crown of Aragon",
        "Spain",
        "Spanish Empire",
        "Knights Hospitaller",
        "France",
        "French Republic",
        "United Kingdom",
    ],
};

fn at_acre(lon: f64, lat: f64) -> bool {
    let [w, s, e, n] = ACRE_BOX;
    (w..=e).contains(&lon) && (s..=n).contains(&lat)
}

fn land(lon: f64, lat: f64, year: YearCe) -> Option<&'static Land> {
    let [w, s, e, n] = MALTA_BOX;
    let land = if palestine::area(lon, lat).is_some() {
        &PALESTINE_LAND
    } else if (w..=e).contains(&lon) && (s..=n).contains(&lat) {
        &MALTA_LAND
    } else {
        return None;
    };
    let first = land
        .eras
        .first()
        .map_or(YearCe::INFINITY, |(from, _)| *from);
    (first <= year && year < land.until).then_some(land)
}

/// Whether the eras here speak for `year`: the colony table and the empire
/// borders then stay silent, and the empire borders' own start dates are
/// not used.
pub(super) fn covers(lon: f64, lat: f64, year: YearCe) -> bool {
    land(lon, lat, year).is_some()
}

/// Labels that name a holder or a period, which the occupation line
/// replaces.
fn replaced(label: &str, land: &Land) -> bool {
    land.holders.contains(&label)
        || super::empires::names_empire(label)
        || [
            " occupation",
            " period",
            " transition",
            " administration",
            " conquests",
            " claim",
        ]
        .iter()
        .any(|end| label.ends_with(end))
}

/// The line for a land the eras cover: the survey's own names for the
/// place, then the occupation. A line in an era of the people's own state
/// stays as the survey has it.
pub(super) fn with_occupier(
    labels: Vec<String>,
    (lon, lat, year): (f64, f64, YearCe),
) -> Vec<String> {
    let Some(land) = land(lon, lat, year) else {
        return labels;
    };
    let who = land
        .eras
        .iter()
        .rev()
        .find(|(from, _)| *from <= year)
        .map_or("", |(_, who)| *who);
    let who = if at_acre(lon, lat) && ACRE_RETAKEN <= year && year < ACRE_FALLS {
        "Crusader"
    } else {
        who
    };
    if who.is_empty() {
        return labels;
    }
    let mut labels: Vec<String> = labels.into_iter().filter(|l| !replaced(l, land)).collect();
    if labels.is_empty() {
        labels.push(land.name.to_owned());
    }
    labels.push(format!("{who} occupation"));
    labels
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(labels: &[&str], (lon, lat, year): (f64, f64, f64)) -> Vec<String> {
        with_occupier(
            labels.iter().map(|&l| l.to_owned()).collect(),
            (lon, lat, YearCe(year)),
        )
    }

    #[test]
    fn palestine_reads_each_era_and_its_own_states_end_a_run() {
        let jerusalem = |year| (35.23, 31.78, year);
        assert_eq!(
            line(&["Province of Judaea", "Roman Empire"], jerusalem(26.)),
            ["Province of Judaea", "Roman occupation"]
        );
        assert_eq!(
            line(&["Palestine", "Crusader period"], jerusalem(1150.)),
            ["Palestine", "Crusader occupation"]
        );
        assert_eq!(
            line(&[], jerusalem(1700.)),
            ["Palestine", "Ottoman occupation"]
        );
        assert_eq!(
            line(&["Palestine"], (35.08, 32.93, 1200.)),
            ["Palestine", "Crusader occupation"]
        );
        // The Hasmonean kingdom and the caliphates are the people's own.
        assert_eq!(
            line(&["Hasmonean Kingdom"], jerusalem(-100.)),
            ["Hasmonean Kingdom"]
        );
        assert_eq!(
            line(&["Umayyad Caliphate"], jerusalem(700.)),
            ["Umayyad Caliphate"]
        );
        // From the Mandate's end palestine.rs writes the line.
        assert!(!covers(35.23, 31.78, YearCe(1950.)));
    }

    #[test]
    fn malta_reads_occupation_from_carthage_to_independence() {
        let valletta = |year| (14.51, 35.9, year);
        assert_eq!(
            line(&["Knights Hospitaller"], valletta(1776.)),
            ["Malta", "Hospitaller occupation"]
        );
        assert_eq!(
            line(
                &["Crown Colony of Malta", "British occupation"],
                valletta(1929.)
            ),
            ["Crown Colony of Malta", "British occupation"]
        );
        assert_eq!(line(&["Malta"], valletta(1991.)), ["Malta"]);
        assert!(!covers(14.51, 35.9, YearCe(-700.)));
    }
}

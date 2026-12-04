//! The geologic time scale for captions: the epoch shown at a deep-time age (owner, 2026-12-04:
//! "captions for the prehistoric eras/periods, e.g. Late Cretaceous, Early Jurassic").
//!
//! Units are the International Commission on Stratigraphy's epochs (series), from the ICS
//! International Chronostratigraphic Chart v2026/06 and its change log; the Ediacaran, which has
//! no epochs, stands in as a period for the slider's oldest 1.2 million years. Ages are the
//! chart's: millions of years before 1950, except the Holocene's base, which is 11,700 years
//! before 2000.
//!
//! The Holocene never captions: it holds all of history, and the culture captions cover it.

use crate::deep_time::{BP_REFERENCE_YEAR_CE, PRESENT_YEAR_CE, YearsBp};

/// One epoch: its name, the larger unit it belongs to, and its base (oldest edge).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Epoch {
    /// *Late Cretaceous*.
    pub name: &'static str,
    /// The period, or the era when the name already holds the period: *Mesozoic era*.
    pub within: &'static str,
    /// The base, in millions of years before 1950.
    pub base_ma: f64,
    /// The base as the chart prints it, in millions of years, or in years under a million.
    pub base_text: &'static str,
}

const fn epoch(
    name: &'static str,
    within: &'static str,
    base_ma: f64,
    base_text: &'static str,
) -> Epoch {
    Epoch {
        name,
        within,
        base_ma,
        base_text,
    }
}

/// The Holocene's base: 11,700 years before 2000, in millions of years before 1950.
pub const HOLOCENE_BASE_MA: f64 = 0.011_65;
const HOLOCENE_BASE_TEXT: &str = "11,700";

/// The epochs from the youngest captioned one to the slider's oldest age, youngest first. Each
/// one's top is the base of the one before it (the Holocene's for the first).
pub const EPOCHS: [Epoch; 40] = [
    epoch("Late Pleistocene", "Quaternary period", 0.129, "129,000"),
    epoch("Middle Pleistocene", "Quaternary period", 0.774, "774,000"),
    epoch("Early Pleistocene", "Quaternary period", 2.58, "2.58"),
    epoch("Pliocene", "Neogene period", 5.333, "5.33"),
    epoch("Miocene", "Neogene period", 23.04, "23"),
    epoch("Oligocene", "Paleogene period", 33.9, "33.9"),
    epoch("Eocene", "Paleogene period", 56.0, "56"),
    epoch("Paleocene", "Paleogene period", 66.0, "66"),
    epoch("Late Cretaceous", "Mesozoic era", 100.5, "100.5"),
    epoch("Early Cretaceous", "Mesozoic era", 143.1, "143.1"),
    epoch("Late Jurassic", "Mesozoic era", 161.5, "161.5"),
    epoch("Middle Jurassic", "Mesozoic era", 174.7, "174.7"),
    epoch("Early Jurassic", "Mesozoic era", 201.4, "201.4"),
    epoch("Late Triassic", "Mesozoic era", 237.0, "237"),
    epoch("Middle Triassic", "Mesozoic era", 247.0, "247"),
    epoch("Early Triassic", "Mesozoic era", 251.902, "251.9"),
    epoch("Lopingian", "Permian period", 259.857, "259.9"),
    epoch("Guadalupian", "Permian period", 274.4, "274.4"),
    epoch("Cisuralian", "Permian period", 298.9, "298.9"),
    epoch("Late Pennsylvanian", "Carboniferous period", 307.0, "307"),
    epoch(
        "Middle Pennsylvanian",
        "Carboniferous period",
        315.2,
        "315.2",
    ),
    epoch(
        "Early Pennsylvanian",
        "Carboniferous period",
        323.4,
        "323.4",
    ),
    epoch("Late Mississippian", "Carboniferous period", 330.3, "330.3"),
    epoch(
        "Middle Mississippian",
        "Carboniferous period",
        346.7,
        "346.7",
    ),
    epoch(
        "Early Mississippian",
        "Carboniferous period",
        358.86,
        "358.9",
    ),
    epoch("Late Devonian", "Paleozoic era", 382.31, "382.3"),
    epoch("Middle Devonian", "Paleozoic era", 393.47, "393.5"),
    epoch("Early Devonian", "Paleozoic era", 419.62, "419.6"),
    epoch("Pridoli", "Silurian period", 422.7, "422.7"),
    epoch("Ludlow", "Silurian period", 426.7, "426.7"),
    epoch("Wenlock", "Silurian period", 432.9, "432.9"),
    epoch("Llandovery", "Silurian period", 443.1, "443.1"),
    epoch("Late Ordovician", "Paleozoic era", 458.2, "458.2"),
    epoch("Middle Ordovician", "Paleozoic era", 471.3, "471.3"),
    epoch("Early Ordovician", "Paleozoic era", 486.85, "486.9"),
    epoch("Furongian", "Cambrian period", 497.0, "497"),
    epoch("Miaolingian", "Cambrian period", 506.5, "506.5"),
    epoch("Cambrian Series 2", "Paleozoic era", 521.0, "521"),
    epoch("Terreneuvian", "Cambrian period", 538.8, "538.8"),
    epoch("Ediacaran period", "Neoproterozoic era", 635.0, "635"),
];

/// How close to a boundary an age counts as on it: a ten-thousandth of the boundary's age (6,600
/// years at 66 Ma, about a year at the Holocene's base).
const ON_BOUNDARY: f64 = 1.0e-4;

/// The index into [`EPOCHS`] of the epoch at `age`, or `None` in the Holocene. An age on a
/// boundary is the older epoch's last moment: the 66 Ma world is the Late Cretaceous's end.
pub fn epoch_at(age: YearsBp) -> Option<usize> {
    let ma = (age.0 - (PRESENT_YEAR_CE - BP_REFERENCE_YEAR_CE) as f64) / 1.0e6;
    let past = |boundary: f64| ma > boundary * (1.0 - ON_BOUNDARY);
    if !past(HOLOCENE_BASE_MA) {
        return None;
    }
    EPOCHS.iter().position(|e| !past(e.base_ma))
}

/// The epoch's caption: *Late Cretaceous · Mesozoic era · 100.5 to 66 million years ago*.
pub fn epoch_caption(index: usize) -> String {
    let e = &EPOCHS[index];
    let (top_ma, top_text) = match index.checked_sub(1) {
        Some(i) => (EPOCHS[i].base_ma, EPOCHS[i].base_text),
        None => (HOLOCENE_BASE_MA, HOLOCENE_BASE_TEXT),
    };
    let span = match (e.base_ma >= 1.0, top_ma >= 1.0) {
        (true, true) => format!("{} to {} million years ago", e.base_text, top_text),
        (true, false) => format!("{} million to {} years ago", e.base_text, top_text),
        _ => format!("{} to {} years ago", e.base_text, top_text),
    };
    format!("{} · {} · {span}", e.name, e.within)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn myr(m: f64) -> YearsBp {
        YearsBp::from_myr(m)
    }

    fn name_at(age: YearsBp) -> Option<&'static str> {
        epoch_at(age).map(|i| EPOCHS[i].name)
    }

    #[test]
    fn the_epochs_run_oldest_downward_without_gaps() {
        let mut top = HOLOCENE_BASE_MA;
        for e in EPOCHS {
            assert!(e.base_ma > top, "{e:?}");
            top = e.base_ma;
        }
        assert!(
            top * 1.0e6 > crate::deep_time::MAX_YEARS_BP,
            "the slider's end is covered"
        );
    }

    #[test]
    fn every_snapshot_names_its_epoch() {
        let expect = [
            (0.0, None),
            (1e3, None),
            (1e4, None),
            (2.1e4, Some("Late Pleistocene")),
            (5e4, Some("Late Pleistocene")),
            (1e5, Some("Late Pleistocene")),
            (1e6, Some("Early Pleistocene")),
            (5e6, Some("Pliocene")),
            (1e7, Some("Miocene")),
            (2e7, Some("Miocene")),
            (3.5e7, Some("Eocene")),
            (5e7, Some("Eocene")),
            (6.6e7, Some("Late Cretaceous")),
            (1e8, Some("Late Cretaceous")),
            (1.5e8, Some("Late Jurassic")),
            (2e8, Some("Early Jurassic")),
            (2.5e8, Some("Early Triassic")),
            (3e8, Some("Late Pennsylvanian")),
            (4e8, Some("Early Devonian")),
            (5.4e8, Some("Ediacaran period")),
        ];
        for (years, name) in expect {
            assert_eq!(name_at(YearsBp(years)), name, "at {years} years");
        }
    }

    #[test]
    fn boundaries_belong_to_the_older_epoch() {
        assert_eq!(name_at(myr(65.9)), Some("Paleocene"));
        assert_eq!(name_at(myr(66.0)), Some("Late Cretaceous"));
        assert_eq!(name_at(myr(201.4)), Some("Late Triassic"));
        assert_eq!(name_at(myr(201.0)), Some("Early Jurassic"));
        // The Holocene began 11,700 years before 2000: 11,726 before the game's present.
        assert_eq!(name_at(YearsBp(11_700.0)), None);
        assert_eq!(name_at(YearsBp(11_740.0)), Some("Late Pleistocene"));
    }

    #[test]
    fn captions_name_the_epoch_its_unit_and_its_span() {
        let at = |age| epoch_caption(epoch_at(age).expect("an epoch"));
        assert_eq!(
            at(myr(100.0)),
            "Late Cretaceous · Mesozoic era · 100.5 to 66 million years ago"
        );
        assert_eq!(
            at(myr(200.0)),
            "Early Jurassic · Mesozoic era · 201.4 to 174.7 million years ago"
        );
        assert_eq!(
            at(myr(50.0)),
            "Eocene · Paleogene period · 56 to 33.9 million years ago"
        );
        assert_eq!(
            at(myr(1.0)),
            "Early Pleistocene · Quaternary period · 2.58 million to 774,000 years ago"
        );
        assert_eq!(
            at(YearsBp(21_000.0)),
            "Late Pleistocene · Quaternary period · 129,000 to 11,700 years ago"
        );
        assert_eq!(
            at(myr(540.0)),
            "Ediacaran period · Neoproterozoic era · 635 to 538.8 million years ago"
        );
    }
}

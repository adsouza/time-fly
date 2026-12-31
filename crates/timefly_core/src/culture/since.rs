//! When an occupation began, read from the caption's own history: the line
//! names the year the current occupier's run began, and in brackets every
//! earlier occupier or claim of the unbroken hold, oldest first, as in
//! "Australian occupation since 1901 (British since 1788)" or
//! "Canadian occupation since 1975 (British claim since 1707, Canadian claim
//! since 1870)". See data/culture/political/README.md.
use crate::deep_time::YearCe;

const OCCUPATION: &str = " occupation";
const CLAIM: &str = " claim";

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Hold {
    Occupation,
    Claim,
}

/// How far apart the backward probes are, in years. A gap in the occupation
/// shorter than this is read as part of it.
const STEP: f64 = 2.;

/// How far back the probes look before they give up on a start.
const REACH: f64 = 1_000.;

/// The bisection's precision, about a day.
const DAY: f64 = 1. / 365.;

/// The occupier a caption line names, such as "British" in "British occupation".
pub(super) fn occupier(labels: &[String]) -> Option<&str> {
    labels
        .iter()
        .find_map(|label| label.strip_suffix(OCCUPATION))
}

/// The power and kind of hold a caption line names: an occupation takes
/// precedence over a claim. Charter labels such as "Virginia charter claim"
/// are not power claims.
fn hold(labels: &[String]) -> Option<(&str, Hold)> {
    occupier(labels)
        .map(|who| (who, Hold::Occupation))
        .or_else(|| {
            labels.iter().find_map(|label| {
                label
                    .strip_suffix(CLAIM)
                    .filter(|&who| who != "Virginia charter")
                    .map(|who| (who, Hold::Claim))
            })
        })
}

/// The earliest time in (`before`, `after`] at which `holds` is still true,
/// given that it is false at `before` and true at `after`.
fn edge(mut before: YearCe, mut after: YearCe, holds: &mut impl FnMut(YearCe) -> bool) -> YearCe {
    while after - before > DAY {
        let mid = YearCe((before.0 + after.0) / 2.);
        if holds(mid) {
            after = mid;
        } else {
            before = mid;
        }
    }
    after
}

/// The year a run that holds at `year` began, found by probing back.
fn run_start(year: YearCe, holds: &mut impl FnMut(YearCe) -> bool) -> YearCe {
    let mut after = year;
    while year - after < REACH {
        let before = after - STEP;
        // A probe that lands on a one-day hole between two survey records
        // looks a day further back before it calls the run ended.
        if !holds(before) && !holds(before - DAY) {
            return edge(before, after, holds);
        }
        after = before;
    }
    after
}

/// How many earlier occupiers the date walks back through.
const LINKS: usize = 12;

/// A year as captions write it: "1788", or "63 BCE" for astronomical year −62.
fn year_text(year: YearCe) -> String {
    let year = year.0.floor();
    if year < 1. {
        format!("{} BCE", 1. - year)
    } else {
        format!("{year}")
    }
}

/// The start of `who`'s run of `kind` through `year`. `start` may know an
/// occupation's start outright (an empire's borders record it); it is used when
/// the caption agrees, else the caption is probed back.
fn run_of(
    who: &str,
    kind: Hold,
    year: YearCe,
    at: &mut impl FnMut(YearCe) -> Vec<String>,
    start: &mut impl FnMut(&str, YearCe) -> Option<YearCe>,
) -> YearCe {
    let mut same = |y: YearCe| hold(&at(y)) == Some((who, kind));
    match (kind == Hold::Occupation)
        .then(|| start(who, year))
        .flatten()
    {
        Some(known) if known <= year && same(known) => known,
        _ => run_start(year, &mut same),
    }
}

/// The runs of the unbroken occupation or claim that includes the run starting
/// at `since`, latest first: who held it, whether as occupation or claim, and
/// when each run began. A gap shorter than `STEP` does not break it.
fn runs(
    current: &str,
    since: YearCe,
    at: &mut impl FnMut(YearCe) -> Vec<String>,
    start: &mut impl FnMut(&str, YearCe) -> Option<YearCe>,
) -> Vec<(String, Hold, YearCe)> {
    let mut runs = vec![(current.to_owned(), Hold::Occupation, since)];
    let mut began = since;
    for _ in 0..LINKS {
        let before = [began - DAY, began - STEP]
            .into_iter()
            .find_map(|y| hold(&at(y)).map(|(who, kind)| (who.to_owned(), kind, y)));
        let Some((who, kind, y)) = before else { break };
        let from = run_of(&who, kind, y, at, start);
        if from >= began {
            break;
        }
        runs.push((who, kind, from));
        began = from;
    }
    runs
}

/// Each `(who, kind)` of the runs once, at the start of its first run, oldest
/// first.
fn holds(runs: Vec<(String, Hold, YearCe)>) -> Vec<(String, Hold, YearCe)> {
    let mut firsts: Vec<(String, Hold, YearCe)> = Vec::new();
    for (who, kind, from) in runs.into_iter().rev() {
        if !firsts.iter().any(|(w, k, _)| *w == who && *k == kind) {
            firsts.push((who, kind, from));
        }
    }
    firsts
}

/// Date the occupation line in `labels` at `year`. `at` gives the caption's
/// labels at another time, so the dates follow what the caption itself says;
/// `start` gives a run's start where the data records it.
pub(super) fn dated(
    mut labels: Vec<String>,
    year: YearCe,
    mut at: impl FnMut(YearCe) -> Vec<String>,
    mut start: impl FnMut(&str, YearCe) -> Option<YearCe>,
) -> Vec<String> {
    let Some(current) = occupier(&labels).map(str::to_owned) else {
        return labels;
    };
    let since = run_of(&current, Hold::Occupation, year, &mut at, &mut start);
    // A return to an earlier occupier, as Russia after the Soviet Union,
    // dates from its first occupation run (never from an earlier claim).
    let (mine, earlier): (Vec<_>, Vec<_>) = holds(runs(&current, since, &mut at, &mut start))
        .into_iter()
        .partition(|(who, kind, _)| *who == current && *kind == Hold::Occupation);
    let since = mine.first().map_or(since, |(_, _, from)| *from);
    let occupied_years: Vec<(String, String)> =
        std::iter::once((current.clone(), year_text(since)))
            .chain(
                earlier
                    .iter()
                    .filter(|(_, kind, _)| *kind == Hold::Occupation)
                    .map(|(who, _, from)| (who.clone(), year_text(*from))),
            )
            .collect();
    let earlier: Vec<_> = earlier
        .into_iter()
        .filter(|(who, kind, from)| {
            *kind == Hold::Occupation
                || !occupied_years
                    .iter()
                    .any(|(w, y)| w == who && *y == year_text(*from))
        })
        .collect();
    let mut text = format!("{current}{OCCUPATION} since {}", year_text(since));
    if !earlier.is_empty() {
        text.push_str(&format!(" ({})", bracket(&earlier)));
    }
    if let Some(label) = labels.iter_mut().find(|l| l.ends_with(OCCUPATION)) {
        *label = text;
    }
    labels
}

/// The earlier occupiers and claims, oldest first, all of them (Tony, 17
/// December 2026: no cap).
fn bracket(earlier: &[(String, Hold, YearCe)]) -> String {
    earlier
        .iter()
        .map(|(who, kind, from)| match kind {
            Hold::Occupation => format!("{who} since {}", year_text(*from)),
            Hold::Claim => format!("{who} claim since {}", year_text(*from)),
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// A caption label as the screen shows it (Tony, 17 December 2026): the
/// label without its bracket, and each earlier occupier the bracket names,
/// oldest first, for a line of its own.
pub(super) fn split(label: &str) -> (&str, Vec<&str>) {
    let bracket = label
        .find(concat!(" occupation", " since "))
        .and_then(|at| label[at..].find(" (").map(|open| at + open))
        .filter(|_| label.ends_with(')'));
    match bracket {
        Some(open) => (
            &label[..open],
            label[open + 2..label.len() - 1].split(", ").collect(),
        ),
        None => (label, Vec::new()),
    }
}

/// A caption line without its occupation dates, for tests of the wording.
#[cfg(test)]
pub(super) fn undated(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(i) = rest.find(" since ") {
        out.push_str(&rest[..i]);
        let tail = &rest[i + " since ".len()..];
        let digits = tail
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(tail.len());
        rest = tail[digits..]
            .strip_prefix(" BCE")
            .unwrap_or(&tail[digits..]);
        if let Some(close) = rest.strip_prefix(" (").and_then(|r| r.find(')')) {
            rest = &rest[close + 3..];
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(year: YearCe) -> Vec<String> {
        let who = if year >= YearCe(1901.0) {
            "Australian occupation"
        } else if year >= YearCe(1788.07) {
            "British occupation"
        } else {
            "Eora Country"
        };
        vec!["Sydney".to_owned(), who.to_owned()]
    }

    #[test]
    fn undated_drops_both_years() {
        assert_eq!(
            undated("NSW · Australian occupation since 1901 (British since 1788) · x"),
            "NSW · Australian occupation · x"
        );
        assert_eq!(
            undated("Estonia · Soviet occupation since 1940 (Nazi German since 1941)"),
            "Estonia · Soviet occupation"
        );
    }

    #[test]
    fn an_occupation_names_its_start_and_the_first_occupiers() {
        assert_eq!(
            dated(line(YearCe(2026.5)), YearCe(2026.5), line, |_, _| None),
            [
                "Sydney",
                "Australian occupation since 1901 (British since 1788)"
            ]
        );
        assert_eq!(
            dated(line(YearCe(1850.)), YearCe(1850.), line, |_, _| None),
            ["Sydney", "British occupation since 1788"]
        );
        assert_eq!(
            dated(line(YearCe(1700.)), YearCe(1700.), line, |_, _| None),
            ["Sydney", "Eora Country"]
        );
    }

    #[test]
    fn the_same_occupier_again_names_the_first_start_and_the_others_between() {
        let at = |year: YearCe| {
            let who = if (YearCe(1922.99)..YearCe(1991.99)).contains(&year) {
                "Soviet"
            } else if year >= YearCe(1632.5) {
                "Russian"
            } else {
                return vec!["Sakha lands".to_owned()];
            };
            vec!["Sakha lands".to_owned(), format!("{who} occupation")]
        };
        assert_eq!(
            dated(at(YearCe(2026.)), YearCe(2026.), at, |_, _| None),
            [
                "Sakha lands",
                "Russian occupation since 1632 (Soviet since 1922)"
            ]
        );
        assert_eq!(
            dated(at(YearCe(1950.)), YearCe(1950.), at, |_, _| None),
            [
                "Sakha lands",
                "Soviet occupation since 1922 (Russian since 1632)"
            ]
        );
    }

    #[test]
    fn the_screen_puts_each_earlier_occupier_on_a_line_of_its_own() {
        assert_eq!(
            split("Spanish occupation since 1782 (British since 1708, French since 1756)"),
            (
                "Spanish occupation since 1782",
                vec!["British since 1708", "French since 1756"]
            )
        );
        assert_eq!(
            split("Australian occupation since 1901 (British since 1788)"),
            (
                "Australian occupation since 1901",
                vec!["British since 1788"]
            )
        );
        assert_eq!(
            split("Roman occupation since 27 BCE (Achaemenid since 337 BCE)"),
            (
                "Roman occupation since 27 BCE",
                vec!["Achaemenid since 337 BCE"]
            )
        );
        assert_eq!(
            split("British occupation since 1800"),
            ("British occupation since 1800", vec![])
        );
        // Only an occupation's bracket splits.
        assert_eq!(
            split("Duchy of Warsaw (1807)"),
            ("Duchy of Warsaw (1807)", vec![])
        );
    }

    #[test]
    fn a_long_run_names_every_earlier_occupier() {
        let at = |y: YearCe| {
            let who = match y {
                y if y >= YearCe(1950.0) => "E",
                y if y >= YearCe(1900.0) => "D",
                y if y >= YearCe(1850.0) => "C",
                y if y >= YearCe(1800.0) => "B",
                y if y >= YearCe(1750.0) => "A",
                _ => return vec!["Land".to_owned()],
            };
            vec![format!("{who} occupation")]
        };
        assert_eq!(
            dated(at(YearCe(1960.)), YearCe(1960.), at, |_, _| None),
            ["E occupation since 1950 (A since 1750, B since 1800, C since 1850, D since 1900)"]
        );
        assert_eq!(
            dated(at(YearCe(1910.)), YearCe(1910.), at, |_, _| None),
            ["D occupation since 1900 (A since 1750, B since 1800, C since 1850)"]
        );
    }

    #[test]
    fn known_starts_skip_the_probe_and_early_years_read_bce() {
        // Roman rule over Egypt from 30 BCE (astronomical −29), Ptolemaic
        // from 305 BCE (−304); the borders give both starts outright.
        let egypt = |y: YearCe| {
            let who = if y >= YearCe(-29.0) {
                "Roman occupation"
            } else if y >= YearCe(-304.0) {
                "Ptolemaic occupation"
            } else {
                "Egypt"
            };
            vec![who.to_owned()]
        };
        let mut probes = 0;
        let line = dated(
            egypt(YearCe(300.)),
            YearCe(300.),
            |y| {
                probes += 1;
                egypt(y)
            },
            |who, _| match who {
                "Roman" => Some(YearCe(-29.)),
                "Ptolemaic" => Some(YearCe(-304.)),
                _ => None,
            },
        );
        assert_eq!(
            line,
            ["Roman occupation since 30 BCE (Ptolemaic since 305 BCE)"]
        );
        assert!(probes < 10, "{probes} probes");
        assert_eq!(undated(&line[0]), "Roman occupation");
    }

    #[test]
    fn prior_claims_appear_without_pulling_back_the_occupation_year() {
        let nunavik = |y: YearCe| {
            let label = if y >= YearCe(1975.86) {
                "Canadian occupation"
            } else if y >= YearCe(1870.5) {
                "Canadian claim"
            } else if y >= YearCe(1707.33) {
                "British claim"
            } else if y >= YearCe(1670.33) {
                "English claim"
            } else {
                return vec!["Inuit Nunangat".to_owned()];
            };
            vec!["Quebec".to_owned(), label.to_owned()]
        };
        let line = dated(nunavik(YearCe(2026.)), YearCe(2026.), nunavik, |_, _| None);
        assert_eq!(
            line,
            [
                "Quebec",
                "Canadian occupation since 1975 (English claim since 1670, British claim since 1707, Canadian claim since 1870)"
            ]
        );
        assert_eq!(
            split(&line[1]),
            (
                "Canadian occupation since 1975",
                vec![
                    "English claim since 1670",
                    "British claim since 1707",
                    "Canadian claim since 1870"
                ]
            )
        );
        // A current claim line stays undated.
        assert_eq!(
            dated(nunavik(YearCe(1950.)), YearCe(1950.), nunavik, |_, _| None),
            ["Quebec", "Canadian claim"]
        );
    }

    #[test]
    fn claim_then_occupation_by_the_same_power_keeps_both_when_years_differ() {
        let at = |y: YearCe| {
            let label = if y >= YearCe(1901.0) {
                "Australian occupation"
            } else if y >= YearCe(1835.0) {
                "British occupation"
            } else if y >= YearCe(1788.07) {
                "British claim"
            } else {
                return vec!["Wurundjeri Country".to_owned()];
            };
            vec![label.to_owned()]
        };
        assert_eq!(
            dated(at(YearCe(1950.)), YearCe(1950.), at, |_, _| None),
            ["Australian occupation since 1901 (British claim since 1788, British since 1835)"]
        );
    }

    #[test]
    fn same_year_claim_and_occupation_omits_the_redundant_claim() {
        let dakhla = |y: YearCe| {
            let label = if y >= YearCe(1884.98) {
                "Spanish occupation"
            } else if y >= YearCe(1884.0) {
                "Spanish claim"
            } else {
                return vec!["Western Sahara".to_owned()];
            };
            vec!["Western Sahara".to_owned(), label.to_owned()]
        };
        assert_eq!(
            dated(dakhla(YearCe(1929.)), YearCe(1929.), dakhla, |_, _| None),
            ["Western Sahara", "Spanish occupation since 1884"]
        );
    }

    #[test]
    fn virginia_charter_claim_is_ignored() {
        let at = |y: YearCe| {
            if y >= YearCe(1620.0) {
                vec!["English occupation".to_owned()]
            } else {
                vec!["Virginia charter claim".to_owned()]
            }
        };
        assert_eq!(
            dated(at(YearCe(1630.)), YearCe(1630.), at, |_, _| None),
            ["English occupation since 1620"]
        );
    }

    /// A caption that has always held began as far back as the search goes, no further.
    #[test]
    fn a_run_without_a_start_ends_at_the_reach() {
        let mut probes = 0;
        let start = run_start(YearCe(2000.), &mut |_| {
            probes += 1;
            true
        });
        assert!((2000. - start.0 - REACH).abs() <= STEP, "{start}");
        assert!(f64::from(probes) <= REACH / STEP + 2., "{probes}");
    }

    /// A one-day hole between two survey records does not end a run, a longer one does.
    #[test]
    fn a_run_steps_over_a_one_day_hole() {
        let hole = 2000. - 3. * STEP;
        let start = |width: f64| {
            run_start(YearCe(2000.), &mut |y: YearCe| {
                y >= YearCe(1900.0) && !(y > YearCe(hole) - width && y <= YearCe(hole))
            })
        };
        assert!(
            (start(DAY * 0.9).0 - 1900.).abs() < 0.01,
            "{}",
            start(DAY * 0.9)
        );
        assert!(
            (start(DAY * 3.).0 - hole).abs() < 0.01,
            "{}",
            start(DAY * 3.)
        );
    }

    #[test]
    fn a_year_reads_as_bce_from_astronomical_zero_back() {
        assert_eq!(year_text(YearCe(1.)), "1");
        assert_eq!(year_text(YearCe(1788.9)), "1788");
        assert_eq!(year_text(YearCe(0.5)), "1 BCE");
        assert_eq!(year_text(YearCe(-62.)), "63 BCE");
    }

    /// A start the borders know is used only for the occupier shown, and only if it is past.
    #[test]
    fn a_known_start_needs_the_caption_to_agree() {
        let mut at = |y: YearCe| line(y);
        let mut run = |known: f64| {
            run_of(
                "Australian",
                Hold::Occupation,
                YearCe(2000.),
                &mut at,
                &mut |_, _| Some(YearCe(known)),
            )
        };
        assert_eq!(run(1950.), YearCe(1950.));
        assert!(
            (run(1850.).0 - 1901.).abs() < 0.01,
            "the British held it then"
        );
        assert!((run(2010.).0 - 1901.).abs() < 0.01, "not begun yet");
    }
}

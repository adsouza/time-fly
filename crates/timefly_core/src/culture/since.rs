//! When an occupation began, read from the caption's own history: the line
//! names the year the current occupier's run began, and in brackets every
//! earlier occupier of the unbroken occupation, oldest first, as in
//! "Australian occupation since 1901 (British since 1788)". See
//! data/culture/political/README.md.

const OCCUPATION: &str = " occupation";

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

/// The earliest time in (`before`, `after`] at which `holds` is still true,
/// given that it is false at `before` and true at `after`.
fn edge(mut before: f64, mut after: f64, holds: &mut impl FnMut(f64) -> bool) -> f64 {
    while after - before > DAY {
        let mid = (before + after) / 2.;
        if holds(mid) {
            after = mid;
        } else {
            before = mid;
        }
    }
    after
}

/// The year a run that holds at `year` began, found by probing back.
fn run_start(year: f64, holds: &mut impl FnMut(f64) -> bool) -> f64 {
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
fn year_text(year: f64) -> String {
    let year = year.floor();
    if year < 1. {
        format!("{} BCE", 1. - year)
    } else {
        format!("{year}")
    }
}

/// The start of `who`'s run of occupation through `year`. `start` may know
/// it outright (an empire's borders record it); it is used when the caption
/// agrees, else the caption is probed back.
fn run_of(
    who: &str,
    year: f64,
    at: &mut impl FnMut(f64) -> Vec<String>,
    start: &mut impl FnMut(&str, f64) -> Option<f64>,
) -> f64 {
    let mut same = |y: f64| occupier(&at(y)) == Some(who);
    match start(who, year) {
        Some(known) if known <= year && same(known) => known,
        _ => run_start(year, &mut same),
    }
}

/// The runs of the unbroken occupation that includes the run starting at
/// `since`, latest first: who held it and when each run began. A gap
/// shorter than `STEP` does not break it.
fn runs(
    current: &str,
    since: f64,
    at: &mut impl FnMut(f64) -> Vec<String>,
    start: &mut impl FnMut(&str, f64) -> Option<f64>,
) -> Vec<(String, f64)> {
    let mut runs = vec![(current.to_owned(), since)];
    let mut began = since;
    for _ in 0..LINKS {
        let before = [began - DAY, began - STEP]
            .into_iter()
            .find_map(|y| occupier(&at(y)).map(|who| (who.to_owned(), y)));
        let Some((who, y)) = before else { break };
        let from = run_of(&who, y, at, start);
        if from >= began {
            break;
        }
        runs.push((who, from));
        began = from;
    }
    runs
}

/// Each occupier of the runs once, at the start of its first run, oldest
/// first.
fn occupiers(runs: Vec<(String, f64)>) -> Vec<(String, f64)> {
    let mut firsts: Vec<(String, f64)> = Vec::new();
    for (who, from) in runs.into_iter().rev() {
        if !firsts.iter().any(|(w, _)| *w == who) {
            firsts.push((who, from));
        }
    }
    firsts
}

/// Date the occupation line in `labels` at `year`. `at` gives the caption's
/// labels at another time, so the dates follow what the caption itself says;
/// `start` gives a run's start where the data records it.
pub(super) fn dated(
    mut labels: Vec<String>,
    year: f64,
    mut at: impl FnMut(f64) -> Vec<String>,
    mut start: impl FnMut(&str, f64) -> Option<f64>,
) -> Vec<String> {
    let Some(current) = occupier(&labels).map(str::to_owned) else {
        return labels;
    };
    let since = run_of(&current, year, &mut at, &mut start);
    // A return to an earlier occupier, as Russia after the Soviet Union,
    // dates from its first run.
    let (mine, earlier): (Vec<_>, Vec<_>) = occupiers(runs(&current, since, &mut at, &mut start))
        .into_iter()
        .partition(|(who, _)| *who == current);
    let since = mine.first().map_or(since, |(_, from)| *from);
    let mut text = format!("{current}{OCCUPATION} since {}", year_text(since));
    if !earlier.is_empty() {
        text.push_str(&format!(" ({})", bracket(&earlier)));
    }
    if let Some(label) = labels.iter_mut().find(|l| l.ends_with(OCCUPATION)) {
        *label = text;
    }
    labels
}

/// The earlier occupiers, oldest first, all of them (Tony, 17 December
/// 2026: no cap).
fn bracket(earlier: &[(String, f64)]) -> String {
    earlier
        .iter()
        .map(|(who, from)| format!("{who} since {}", year_text(*from)))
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

    fn line(year: f64) -> Vec<String> {
        let who = if year >= 1901. {
            "Australian occupation"
        } else if year >= 1788.07 {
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
            dated(line(2026.5), 2026.5, line, |_, _| None),
            [
                "Sydney",
                "Australian occupation since 1901 (British since 1788)"
            ]
        );
        assert_eq!(
            dated(line(1850.), 1850., line, |_, _| None),
            ["Sydney", "British occupation since 1788"]
        );
        assert_eq!(
            dated(line(1700.), 1700., line, |_, _| None),
            ["Sydney", "Eora Country"]
        );
    }

    #[test]
    fn the_same_occupier_again_names_the_first_start_and_the_others_between() {
        let at = |year: f64| {
            let who = if (1922.99..1991.99).contains(&year) {
                "Soviet"
            } else if year >= 1632.5 {
                "Russian"
            } else {
                return vec!["Sakha lands".to_owned()];
            };
            vec!["Sakha lands".to_owned(), format!("{who} occupation")]
        };
        assert_eq!(
            dated(at(2026.), 2026., at, |_, _| None),
            [
                "Sakha lands",
                "Russian occupation since 1632 (Soviet since 1922)"
            ]
        );
        assert_eq!(
            dated(at(1950.), 1950., at, |_, _| None),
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
        let at = |y: f64| {
            let who = match y {
                y if y >= 1950. => "E",
                y if y >= 1900. => "D",
                y if y >= 1850. => "C",
                y if y >= 1800. => "B",
                y if y >= 1750. => "A",
                _ => return vec!["Land".to_owned()],
            };
            vec![format!("{who} occupation")]
        };
        assert_eq!(
            dated(at(1960.), 1960., at, |_, _| None),
            ["E occupation since 1950 (A since 1750, B since 1800, C since 1850, D since 1900)"]
        );
        assert_eq!(
            dated(at(1910.), 1910., at, |_, _| None),
            ["D occupation since 1900 (A since 1750, B since 1800, C since 1850)"]
        );
    }

    #[test]
    fn known_starts_skip_the_probe_and_early_years_read_bce() {
        // Roman rule over Egypt from 30 BCE (astronomical −29), Ptolemaic
        // from 305 BCE (−304); the borders give both starts outright.
        let egypt = |y: f64| {
            let who = if y >= -29. {
                "Roman occupation"
            } else if y >= -304. {
                "Ptolemaic occupation"
            } else {
                "Egypt"
            };
            vec![who.to_owned()]
        };
        let mut probes = 0;
        let line = dated(
            egypt(300.),
            300.,
            |y| {
                probes += 1;
                egypt(y)
            },
            |who, _| match who {
                "Roman" => Some(-29.),
                "Ptolemaic" => Some(-304.),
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
}

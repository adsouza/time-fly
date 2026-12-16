//! When an occupation began, read from the caption's own history: the line
//! names the year the current occupier's run began, and where an earlier
//! occupier began the occupation, that one too, as in "Australian occupation
//! since 1901 (British since 1788)". See data/culture/political/README.md.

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
        if !holds(before) {
            return edge(before, after, holds);
        }
        after = before;
    }
    after
}

/// Date the occupation line in `labels` at `year`. `at` gives the caption's
/// labels at another time, so the dates follow what the caption itself says.
pub(super) fn dated(
    mut labels: Vec<String>,
    year: f64,
    mut at: impl FnMut(f64) -> Vec<String>,
) -> Vec<String> {
    let Some(current) = occupier(&labels).map(str::to_owned) else {
        return labels;
    };
    let mut same = |y: f64| occupier(&at(y)) == Some(current.as_str());
    let since = run_start(year, &mut same);
    let mut any = |y: f64| occupier(&at(y)).is_some();
    let began = run_start(since, &mut any);
    let first = occupier(&at(began)).map(str::to_owned);
    let text = match first {
        // A return to the first occupier, as Russia after the Soviet Union,
        // dates from the first run.
        Some(first) if first == current => format!("{current}{OCCUPATION} since {}", began.floor()),
        Some(first) if began < since => format!(
            "{current}{OCCUPATION} since {} ({first} since {})",
            since.floor(),
            began.floor()
        ),
        _ => format!("{current}{OCCUPATION} since {}", since.floor()),
    };
    if let Some(label) = labels.iter_mut().find(|l| l.ends_with(OCCUPATION)) {
        *label = text;
    }
    labels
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
        rest = &tail[digits..];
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
            undated("Estonia · Soviet occupation since 1940"),
            "Estonia · Soviet occupation"
        );
    }

    #[test]
    fn an_occupation_names_its_start_and_the_first_occupiers() {
        assert_eq!(
            dated(line(2026.5), 2026.5, line),
            [
                "Sydney",
                "Australian occupation since 1901 (British since 1788)"
            ]
        );
        assert_eq!(
            dated(line(1850.), 1850., line),
            ["Sydney", "British occupation since 1788"]
        );
        assert_eq!(dated(line(1700.), 1700., line), ["Sydney", "Eora Country"]);
    }

    #[test]
    fn the_same_occupier_again_names_the_first_start() {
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
            dated(at(2026.), 2026., at),
            ["Sakha lands", "Russian occupation since 1632"]
        );
        assert_eq!(
            dated(at(1950.), 1950., at),
            [
                "Sakha lands",
                "Soviet occupation since 1922 (Russian since 1632)"
            ]
        );
    }
}

//! Hand-kept geographic ranges read from the tables in `data/ecology`: boxes
//! of present-day latitude and longitude, each optionally limited in time.
//! Dates are either years before present (`since`, `until`) or calendar years
//! (`since_ce`, `until_ce`), and every limit is inclusive.
use crate::deep_time::{YearCe, YearsBp};
use crate::table_read::{Fault, ReadError};
use serde::Deserialize;

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Area {
    /// South and north edges in degrees.
    pub lat: [f64; 2],
    /// West and east edges in degrees; boxes never cross the antimeridian.
    pub lon: [f64; 2],
    /// Present at ages up to this many years before present.
    #[serde(default)]
    pub since: Option<f64>,
    /// Present at ages of at least this many years before present.
    #[serde(default)]
    pub until: Option<f64>,
    /// Present from this calendar year on.
    #[serde(default)]
    pub since_ce: Option<YearCe>,
    /// Present up to and including this calendar year.
    #[serde(default)]
    pub until_ce: Option<YearCe>,
    /// Smaller boxes cut out of this one (their dates are ignored).
    #[serde(default)]
    pub except: Vec<Area>,
    /// Free text for reviewers: what the box covers and why.
    #[serde(default)]
    pub note: Option<String>,
}

impl Area {
    /// Whether `lat`, `lon` (degrees) falls inside the box and outside its cut-outs.
    pub fn covers(&self, lat: f64, lon: f64) -> bool {
        let inside =
            |a: &Area| (a.lat[0]..=a.lat[1]).contains(&lat) && (a.lon[0]..=a.lon[1]).contains(&lon);
        inside(self) && !self.except.iter().any(inside)
    }

    /// Whether `age` is within the box's dates.
    pub fn dated(&self, age: YearsBp) -> bool {
        let year = age.date();
        self.since.is_none_or(|y| age.0 <= y)
            && self.until.is_none_or(|y| age.0 >= y)
            && self.since_ce.is_none_or(|y| year >= y)
            && self.until_ce.is_none_or(|y| year <= y)
    }

    pub fn contains(&self, age: YearsBp, lat: f64, lon: f64) -> bool {
        self.dated(age) && self.covers(lat, lon)
    }

    /// Describes the first malformed edge or date, for the table tests.
    pub fn check(&self) -> Result<(), Fault> {
        let [s, n] = self.lat;
        let [w, e] = self.lon;
        if !(-90. ..=90.).contains(&s) || !(-90. ..=90.).contains(&n) || s > n {
            return Err(Fault::rule(format!("latitude {s}..{n}")));
        }
        if !(-180. ..=180.).contains(&w) || !(-180. ..=180.).contains(&e) || w > e {
            return Err(Fault::rule(format!("longitude {w}..{e}")));
        }
        if let (Some(a), Some(b)) = (self.since, self.until)
            && a < b
        {
            return Err(Fault::rule(format!(
                "since {a} is more recent than until {b}"
            )));
        }
        if let (Some(a), Some(b)) = (self.since_ce, self.until_ce)
            && a > b
        {
            return Err(Fault::rule(format!("since_ce {a} is after until_ce {b}")));
        }
        self.except.iter().try_for_each(Area::check)
    }
}

/// Whether any of `areas` holds `lat`, `lon` at `age`.
pub fn any(areas: &[Area], age: YearsBp, lat: f64, lon: f64) -> bool {
    areas.iter().any(|a| a.contains(age, lat, lon))
}

/// Checks every box in `areas`, naming the table in the error.
pub fn check_all(name: &str, areas: &[Area]) -> Result<(), ReadError> {
    areas
        .iter()
        .enumerate()
        .try_for_each(|(i, a)| a.check().map_err(|f| f.at(format_args!("{name}[{i}]"))))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(json: &str) -> Area {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn boxes_dates_and_cut_outs() {
        let a = area(
            r#"{"lat":[-1.09,0.19],"lon":[-91.69,-90.73],"since":21000,"until":100,
                "except":[{"lat":[-0.51,-0.23],"lon":[-91.73,-91.39]}]}"#,
        );
        assert!(a.contains(YearsBp(500.), -0.8, -91.));
        assert!(!a.contains(YearsBp(500.), -0.4, -91.5), "cut out");
        assert!(!a.contains(YearsBp(50.), -0.8, -91.), "after `until`");
        assert!(!a.contains(YearsBp(30000.), -0.8, -91.), "before `since`");
        assert!(
            a.contains(YearsBp(100.), -1.09, -90.73),
            "edges are inclusive"
        );
        let ce = area(r#"{"lat":[-26,26],"lon":[-180,180],"since_ce":1550,"until_ce":1700}"#);
        let age = YearsBp::of_year;
        assert!(!ce.dated(age(1549)));
        assert!(ce.dated(age(1550)) && ce.dated(age(1700)));
        assert!(!ce.dated(age(1701)));
    }

    #[test]
    fn malformed_boxes_and_keys_are_refused() {
        assert!(area(r#"{"lat":[10,5],"lon":[0,1]}"#).check().is_err());
        assert!(area(r#"{"lat":[0,1],"lon":[170,190]}"#).check().is_err());
        assert!(
            area(r#"{"lat":[0,1],"lon":[0,1],"since":100,"until":200}"#)
                .check()
                .is_err()
        );
        assert!(serde_json::from_str::<Area>(r#"{"lat":[0,1],"lon":[0,1],"snice":1}"#).is_err());
        let bad = [
            area(r#"{"lat":[0,1],"lon":[0,1]}"#),
            area(r#"{"lat":[1,0],"lon":[0,1]}"#),
        ];
        assert_eq!(
            check_all("t", &bad).unwrap_err().to_string(),
            "t[1]: latitude 1..0"
        );
    }
}

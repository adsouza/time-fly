//! Dated captions as tables. A table's rows are read in order, and the first row that holds for
//! an area at a place and date gives the caption ([`first`]). The rows stand in for a match on
//! the area with guards, read the same way: the first arm that matches decides.

use super::territories::Area;
use crate::deep_time::YearCe;

/// What a row is asked about.
#[derive(Clone, Copy)]
pub(super) struct At {
    pub area: Area,
    pub lon: f64,
    pub lat: f64,
    /// The date (fractional years CE, [`super::territories::date`]).
    pub y: YearCe,
    /// Whether the caption is for the place itself (a local view), not the wider country.
    pub local: bool,
}

/// A row's caption.
#[derive(Clone, Copy)]
pub(super) enum Says {
    Text(&'static str),
    /// The caption for a local view, and the one otherwise.
    Local(&'static str, &'static str),
    /// A rule of its own, final once the row holds (`None`: no caption).
    By(fn(At) -> Option<&'static str>),
}

#[derive(Clone, Copy)]
pub(super) struct Row {
    pub areas: &'static [Area],
    /// From this date (inclusive) until that one (exclusive).
    pub from: YearCe,
    pub until: YearCe,
    /// The longitude and latitude spans (inclusive).
    pub lon: (f64, f64),
    pub lat: (f64, f64),
    /// Only for a local view.
    pub local_only: bool,
    /// A further test of the place (lon, lat).
    pub place: Option<fn(f64, f64) -> bool>,
    pub says: Says,
}

const ANY: (f64, f64) = (f64::NEG_INFINITY, f64::INFINITY);

/// A row for `areas` from `from` on, anywhere in them.
pub(super) const fn since(areas: &'static [Area], from: YearCe, says: Says) -> Row {
    Row {
        areas,
        from,
        until: YearCe::INFINITY,
        lon: ANY,
        lat: ANY,
        local_only: false,
        place: None,
        says,
    }
}

/// A row for `areas` at any date.
pub(super) const fn always(areas: &'static [Area], says: Says) -> Row {
    since(areas, YearCe::NEG_INFINITY, says)
}

/// Just below `x`: a strict `<` bound as an inclusive one.
pub(super) const fn below(x: f64) -> f64 {
    x.next_down()
}

/// Unbounded on that side of a span.
pub(super) const NO: f64 = f64::INFINITY;

impl Row {
    /// Until `until` (exclusive).
    pub(super) const fn until(mut self, until: YearCe) -> Row {
        self.until = until;
        self
    }

    /// Only between these longitudes (inclusive; [`NO`] for none).
    pub(super) const fn lon(mut self, west: f64, east: f64) -> Row {
        self.lon = (west, east);
        self
    }

    /// Only between these latitudes (inclusive; [`NO`] for none).
    pub(super) const fn lat(mut self, south: f64, north: f64) -> Row {
        self.lat = (south, north);
        self
    }

    /// Only for a local view.
    pub(super) const fn local(mut self) -> Row {
        self.local_only = true;
        self
    }

    /// Only where `test(lon, lat)` holds.
    pub(super) const fn place(mut self, test: fn(f64, f64) -> bool) -> Row {
        self.place = Some(test);
        self
    }

    fn holds(&self, at: At) -> bool {
        self.areas.contains(&at.area)
            && self.from <= at.y
            && at.y < self.until
            && (self.lon.0..=self.lon.1).contains(&at.lon)
            && (self.lat.0..=self.lat.1).contains(&at.lat)
            && (at.local || !self.local_only)
            && self.place.is_none_or(|test| test(at.lon, at.lat))
    }
}

/// The caption of the first row that holds: `None` when no row does, `Some(None)` when the row
/// that holds gives none.
pub(super) fn first(rows: &[Row], at: At) -> Option<Option<&'static str>> {
    let row = rows.iter().find(|r| r.holds(at))?;
    Some(match row.says {
        Says::Text(text) => Some(text),
        Says::Local(local, otherwise) => Some(if at.local { local } else { otherwise }),
        Says::By(rule) => rule(at),
    })
}

/// Every dated row of this module's tables, for the check that a stop shows it: name, from, until.
#[cfg(test)]
pub(super) fn dated_rows() -> Vec<(String, YearCe, YearCe)> {
    use super::{africa, homelands, occupations};
    africa::ROWS
        .iter()
        .flat_map(|(_, rows)| *rows)
        .chain(homelands::REGIONAL_ROWS)
        .chain(occupations::ROWS)
        .map(|r| {
            let says = match r.says {
                Says::Text(s) => s.to_owned(),
                _ => "a computed line".to_owned(),
            };
            (says, r.from, r.until)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A table's rows each name areas, run forwards in time and keep to real spans.
    fn check(name: &str, rows: &[Row]) {
        for (n, row) in rows.iter().enumerate() {
            assert!(!row.areas.is_empty(), "{name} row {n}: no area");
            assert!(row.from < row.until, "{name} row {n}: dates");
            assert!(
                row.lon.0 <= row.lon.1 && row.lat.0 <= row.lat.1,
                "{name} row {n}: box"
            );
        }
    }

    #[test]
    fn rows_bound_dates_and_places_as_the_guards_did() {
        let row = since(&[Area::Hawaii], YearCe(1795.), Says::Text("x"))
            .until(YearCe(1810.))
            .lon(-NO, below(-159.));
        let at = |lon, y| At {
            area: Area::Hawaii,
            lon,
            lat: 21.,
            y,
            local: false,
        };
        assert_eq!(first(&[row], at(-160., YearCe(1795.))), Some(Some("x")));
        assert_eq!(first(&[row], at(-160., YearCe(1810.))), None);
        assert_eq!(first(&[row], at(-159., YearCe(1800.))), None);
        assert_eq!(first(&[row.local()], at(-160., YearCe(1800.))), None);
    }

    #[test]
    fn every_table_is_well_formed() {
        check("historical lines", super::super::occupations::ROWS);
        for (name, rows) in super::super::africa::ROWS {
            check(name, rows);
        }
        check("regional cultures", super::super::homelands::REGIONAL_ROWS);
    }
}

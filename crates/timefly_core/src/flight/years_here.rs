//! Which years a nymph may travel to from where it is (nymph mode): in the sea every one, in a
//! river, a lake or a canal only those in which that same water exists. The time slider and its
//! keys offer the open stops alone.

use crate::deep_time::{StopCatalog, YearsBp, years_to_slider};
use crate::geo::RenderDir;

/// The stops open to the player, and where each takes the nymph.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum YearsHere {
    /// Every one: in the air and in the sea.
    #[default]
    Every,
    /// In a river, a lake or a canal: the stops whose terrain is today's, the present first, each
    /// with where that water is then, or `None` where there is no such water.
    Only(Vec<(YearsBp, Option<RenderDir>)>),
    /// None but the one it is: this water can't be told from others at any other time.
    Shut,
}

fn same(a: YearsBp, b: YearsBp) -> bool {
    (a.0 - b.0).abs() < 0.5
}

impl YearsHere {
    /// Of the stops `places`: [`YearsHere::Shut`] if there are none.
    pub fn only(places: Vec<(YearsBp, Option<RenderDir>)>) -> YearsHere {
        if places.is_empty() {
            YearsHere::Shut
        } else {
            YearsHere::Only(places)
        }
    }

    /// Whether the player may pick the stop `age`.
    pub fn open(&self, age: YearsBp) -> bool {
        match self {
            YearsHere::Every => true,
            YearsHere::Only(_) => self.place(age).is_some(),
            YearsHere::Shut => false,
        }
    }

    /// Where the nymph's water is at `age`, if that is known and open.
    pub fn place(&self, age: YearsBp) -> Option<RenderDir> {
        let YearsHere::Only(places) = self else {
            return None;
        };
        places.iter().find(|(stop, _)| same(*stop, age))?.1
    }

    fn open_stops(&self) -> impl Iterator<Item = YearsBp> {
        let stops = StopCatalog::shipped().stops().iter().map(|s| s.age);
        stops.filter(|age| self.open(*age))
    }

    /// The next open stop after `from`, older or younger; `None` at the end.
    pub fn next(&self, from: YearsBp, older: bool) -> Option<YearsBp> {
        if older {
            self.open_stops().find(|s| s.0 > from.0)
        } else {
            self.open_stops().filter(|s| s.0 < from.0).last()
        }
    }

    /// The open stop nearest `age` in slider position, the younger on a tie; `None` if none is.
    pub fn nearest(&self, age: YearsBp) -> Option<YearsBp> {
        let s = years_to_slider(age);
        let away = |stop: &YearsBp| (years_to_slider(*stop) - s).abs();
        self.open_stops().min_by(|a, b| away(a).total_cmp(&away(b)))
    }

    /// The oldest age on the time slider: a river's, a lake's and a canal's ends where their
    /// stops do, and takes up the whole length.
    pub fn oldest_shown(&self) -> Option<YearsBp> {
        match self {
            YearsHere::Only(places) => places.last().map(|(stop, _)| *stop),
            YearsHere::Every | YearsHere::Shut => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy_math::DVec3;

    use super::*;

    const HERE: Option<RenderDir> = Some(RenderDir(DVec3::X));

    fn river() -> YearsHere {
        YearsHere::only(vec![
            (YearsBp(0.0), HERE),
            (YearsBp(35.0), None),
            (YearsBp(97.0), HERE),
            (YearsBp(1e5), None),
        ])
    }

    #[test]
    fn closed_stops_are_skipped() {
        let years = river();
        assert_eq!(years.next(YearsBp(0.0), true), Some(YearsBp(97.0)));
        assert_eq!(years.next(YearsBp(97.0), true), None);
        assert_eq!(years.next(YearsBp(97.0), false), Some(YearsBp(0.0)));
        assert_eq!(years.next(YearsBp(0.0), false), None);
        assert_eq!(years.nearest(YearsBp(35.0)), Some(YearsBp(0.0)));
        assert_eq!(years.nearest(YearsBp(1e6)), Some(YearsBp(97.0)));
        assert_eq!(years.oldest_shown(), Some(YearsBp(1e5)));
        assert!(!years.open(YearsBp(35.0)) && years.open(YearsBp(97.0)));
    }

    #[test]
    fn the_sea_and_the_air_have_every_stop_and_unknown_water_none() {
        let catalog = StopCatalog::shipped();
        for stop in catalog.stops().iter().map(|s| s.age) {
            let (older, younger) = (catalog.next(stop), catalog.prev(stop));
            let next = |older| YearsHere::Every.next(stop, older).unwrap_or(stop);
            assert_eq!((next(true), next(false)), (older, younger));
            assert_eq!(YearsHere::Every.nearest(stop), Some(stop));
            assert!(!YearsHere::Shut.open(stop));
        }
        assert_eq!(YearsHere::only(Vec::new()), YearsHere::Shut);
        assert_eq!(YearsHere::Shut.nearest(YearsBp(0.0)), None);
    }
}

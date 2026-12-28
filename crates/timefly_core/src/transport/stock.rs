//! Rolling stock: which cars run on a line at a date. Representative services, not a
//! timetable. Classes come from the urban and mainline bakes (`data/railways/traffic.bin`,
//! keyed by each rail tile's digest); the cars' shapes are the shell's.
use super::{MAX_TILE_BYTES, TILE_HEADER};
use crate::deep_time::CalendarYear;
use std::{collections::BTreeMap, io::Read, sync::LazyLock};

/// A car of a consist. The engine (or cab) leads; a consist that ends with its engine runs
/// either way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Car {
    Pioneer,
    American,
    Pacific,
    Tender,
    Saloon,
    Coach,
    Diesel,
    Electric,
    Hood,
    Boxcar,
    Tank,
    Bullet,
    Express,
    Trailer,
    Lisbon,
    StCharles,
    Canal,
    Trolley,
    Pcc,
    Toronto,
    Tram,
    Joint,
    Centre,
    ChicagoCab,
    Chicago,
    NewYorkCab,
    NewYork,
    SkyTrainCab,
    SkyTrain,
    MetroCab,
    Metro,
    LightCab,
    MonoCab,
    Mono,
    HangingCab,
    Hanging,
}
use Car::*;

// Modern urban service classes from bake_urban_rail.py.
pub const SUBWAY: u8 = 6;
pub const LIGHT_RAIL: u8 = 7;
pub const STRADDLE: u8 = 8;
pub const SUSPENDED: u8 = 9;
/// Set on top of a dated edge's class where the line ran above the street on iron columns
/// (`data/railways/elevated.json`). Today's lines carry their own surveyed decks.
pub const ELEVATED: u8 = 16;
/// As [`ELEVATED`], where the line ran on masonry arches.
pub const ARCHES: u8 = 32;

/// Set on top of an edge's class where its line runs into a tunnel at the edge's first end. The
/// tiles hold no tunnels.
pub const MOUTH_FIRST: u8 = 64;
/// As [`MOUTH_FIRST`], at its last end.
pub const MOUTH_LAST: u8 = 128;
/// Every mark set on top of a class.
pub const MARKS: u8 = ELEVATED | ARCHES | MOUTH_FIRST | MOUTH_LAST;

/// Each edge's service class in a rail tile (with its [`MARKS`] where they apply),
/// for exactly this revision of its geometry: the bake keys each frame by the raw tile's digest,
/// so a class never lands on different track.
/// Empty when the tile has no classes.
pub fn classes(raw: &[u8]) -> Vec<u8> {
    let hash = crate::sha256::sha256(raw);
    let mut data = include_bytes!("../../../../data/railways/traffic.bin").as_slice();
    while let Some((header, rest)) = data.split_at_checked(36) {
        let n = u32::from_le_bytes(header[32..].try_into().unwrap()) as usize;
        let Some((frame, tail)) = rest.split_at_checked(n) else {
            break;
        };
        data = tail;
        if header[..32] != hash {
            continue;
        }
        let count = (raw.len() - TILE_HEADER) / 12;
        let mut classes = Vec::with_capacity(count);
        if let Ok(reader) =
            ruzstd::decoding::StreamingDecoder::new_with_max_window_size(frame, MAX_TILE_BYTES)
            && reader.take(count as u64 + 1).read_to_end(&mut classes).ok() == Some(count)
        {
            return classes;
        }
        break;
    }
    Vec::new()
}

/// A subway's cars, by city: the survey bake's city boxes, tested on the track.
pub fn metro((lat, lon): (f64, f64)) -> &'static [Car] {
    static BOXES: LazyLock<BTreeMap<String, [f64; 4]>> = LazyLock::new(|| {
        serde_json::from_str(include_str!("../../../../data/railways/boxes.json")).unwrap()
    });
    let inside = |city: &str| {
        let [west, south, east, north] = BOXES[city];
        (west..=east).contains(&lon) && (south..=north).contains(&lat)
    };
    if inside("Chicago") {
        &[ChicagoCab, Chicago, Chicago, ChicagoCab]
    } else if inside("NewYork") {
        &[NewYorkCab, NewYork, NewYork, NewYorkCab]
    } else if inside("Vancouver") {
        &[SkyTrainCab, SkyTrain, SkyTrain, SkyTrainCab]
    } else {
        &[MetroCab, Metro, Metro, MetroCab]
    }
}

/// A train or streetcar's service: its cars, engine first, and its cruising speed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Service {
    pub consist: &'static [Car],
    /// Cruising speed (m/s).
    pub cruise_mps: f32,
}

impl Service {
    pub fn engine(self) -> Car {
        self.consist[0]
    }
}

/// The service on a line of class `class` at `location` (degrees) in `year`. `freight` picks a
/// freight train where a mainline class carries both.
pub fn service(
    tram: bool,
    year: CalendarYear,
    class: u8,
    freight: bool,
    location: (f64, f64),
) -> Service {
    let (cruise_mps, consist): (f32, &'static [Car]) = if tram {
        match (year.get(), class) {
            (_, 8) => (5., &[Lisbon]),
            (_, 10) => (6., &[StCharles]),
            (_, 11) => (6., &[Canal]),
            (..=1939, _) => (5., &[Trolley]),
            (_, 9) | (1940..=1989, _) | (..=2013, 7) => (7., &[Pcc]),
            (_, 7) => (9., &[Toronto, Joint, Centre, Joint, Toronto]),
            _ => (9., &[Tram, Joint, Centre, Joint, Tram]),
        }
    } else {
        match (year.get(), class) {
            (_, SUBWAY) => (19., metro(location)),
            (_, LIGHT_RAIL) => (14., &[LightCab, LightCab]),
            (_, STRADDLE) => (16., &[MonoCab, Mono, MonoCab]),
            (_, SUSPENDED) => (12., &[HangingCab, Hanging, HangingCab]),
            (..=1859, _) => (8., &[Pioneer, Saloon, Saloon, Saloon]),
            (1860..=1910, _) => (14., &[American, Tender, Saloon, Saloon, Saloon, Saloon]),
            (1964.., 5) => (
                if year < 1992 { 56. } else { 75. },
                &[Bullet, Trailer, Trailer, Trailer, Bullet],
            ),
            (1981.., 2) => (72., &[Express, Trailer, Trailer, Trailer, Express]),
            (..=1954, _) => (23., &[Pacific, Tender, Coach, Coach, Coach]),
            (_, 3) | (_, 1) if freight || class == 3 => {
                (19., &[Hood, Boxcar, Tank, Tank, Boxcar, Boxcar, Tank])
            }
            (_, 4) => (39., &[Electric, Coach, Coach, Coach, Coach]),
            _ => (30., &[Diesel, Coach, Coach, Coach]),
        }
    };
    Service {
        consist,
        cruise_mps,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subways_take_their_city_s_cars() {
        assert_eq!(
            metro((3.09061, 101.74053)),
            &[MetroCab, Metro, Metro, MetroCab]
        );
        for (location, expected) in [
            ((41.88574, -87.62783), ChicagoCab),
            ((40.74766, -73.88370), NewYorkCab),
            ((49.25682, -123.06916), SkyTrainCab),
            ((49.17262, -123.13651), SkyTrainCab),
        ] {
            let s = service(false, CalendarYear(2026), SUBWAY, false, location);
            assert_eq!(s.engine(), expected);
            assert_eq!(s.consist, &[expected, s.consist[1], s.consist[1], expected]);
        }
    }

    #[test]
    fn mainline_stock_follows_the_era() {
        let engine =
            |year, class| service(false, CalendarYear(year), class, false, (0., 0.)).engine();
        assert_eq!(engine(1850, 1), Pioneer);
        assert_eq!(engine(1900, 1), American);
        assert_eq!(engine(1950, 1), Pacific);
        assert_eq!(engine(1970, 5), Bullet);
        assert_eq!(engine(1985, 2), Express);
        assert_eq!(engine(1990, 4), Electric);
        assert_eq!(engine(1990, 1), Diesel);
        assert_eq!(
            service(false, CalendarYear(1990), 1, true, (0., 0.)).engine(),
            Hood
        );
        let tram = |year, class| service(true, CalendarYear(year), class, false, (0., 0.)).engine();
        assert_eq!(tram(1930, 0), Trolley);
        assert_eq!(tram(1960, 0), Pcc);
        assert_eq!(tram(2000, 0), Tram);
    }
}

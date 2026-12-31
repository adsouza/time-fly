//! Mapped grounds (Tony, 2026-12-17: suburbs need strip malls, schools, parks and gas stations
//! too; he chose generated lots first, then "real mapped grounds"): the car parks, sports pitches
//! and schoolyards OpenStreetMap maps between the buildings of the present-day building surveys.
//! The game paints them at the Present stop where it draws those surveys' buildings (the shell's
//! settlement tiles), as the generated civic lots' grounds are painted ([`super::civic::Ground`]):
//! asphalt with a kerb, a mown pitch with its white line, concrete.
//!
//! - **The data** (`data/buildings/modern/grounds.bin`, `tools/bakers/bake_metro_grounds.py`): up to
//!   three rectangles per mapped area (an L-shaped car park is two), each shrunk until it lies
//!   nearly all inside the area, sorted by latitude. © OpenStreetMap contributors (ODbL 1.0), via
//!   Overture.
//! - **Cemeteries** (`data/buildings/modern/cemeteries.bin`, `tools/bakers/bake_metro_cemeteries.py`,
//!   the same layout): up to eight rectangles per mapped cemetery, painted as lawn in rows of
//!   headstones. Unlike the paved grounds they clear no trees: Green-Wood is wooded.
//! - **Plazas** (`tools/bakers/bake_metro_plazas.py`, kind 6 in `grounds.bin`): the car parks of
//!   city centres, paved as plazas instead (Tony, 2026-12-18: no infrastructure for private cars
//!   in new work, and plazas over parking lots in city cores; 2026-12-22: small centres such as
//!   Kitchener's too; the suburbs keep theirs). A centre is where the surveyed buildings round
//!   the lot hold a floor area ratio of at least 2, or of 0.4 by a city's or town's own point.
//! - **Ball fields** (`tools/bakers/bake_metro_ballfields.py`, kinds 7–10 in `grounds.bin`): the
//!   pitches mapped as baseball or softball, with the corner home plate stands in, painted with
//!   their diamond and mound (Tony, 2026-12-22: "Can the baseball fields actually have the diamond
//!   & mound visible on them?").
//! - **Soccer and cricket fields** (`tools/bakers/bake_metro_fields.py`, kinds 11 and 12 in
//!   `grounds.bin`): the pitches mapped as either, painted with that sport's lines (Tony,
//!   2026-12-31: "Are futbol (soccer) & cricket fields painted to show their field markings (and
//!   the cricket pitches)?"). A pitch mapped with no sport keeps its plain white edge.
//! - **Courts**: the tennis, basketball and handball pitches have a table of their own
//!   ([`super::courts`]), and none here.
//! - The surveys carry no building use, so a mapped school or supermarket is a plain footprint;
//!   its car park and playing fields are what show what it is.

use std::sync::OnceLock;

use super::civic::{Ground, HomePlate, Marks, Wicket};
use super::fabric::Surface;
use super::mapped_playgrounds::{in_band, placed};
use crate::region::frame::FrameBasis;
use crate::table_read::{Fault, ReadError, packed_rows};

const MAGIC: &str = "TGR1";
const ROW_BYTES: usize = 15;

/// What a mapped ground is.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    /// An `amenity=parking` area.
    CarPark = 1,
    /// A `leisure=pitch`.
    Pitch = 2,
    /// A schoolyard.
    Schoolyard = 3,
    /// A cemetery (`landuse=cemetery`, `amenity=grave_yard`; `cemeteries.bin`), painted with
    /// rows of headstones and left to its trees (Tony, 2026-12-18).
    Cemetery = 4,
    /// A city centre's car park drawn as a plaza (`tools/bakers/bake_metro_plazas.py`: Tony,
    /// 2026-12-18, "I'd prefer not to depict infrastructure dedicated to private automobiles"
    /// and "use plazas over parking lots in city cores"; the suburbs' keep their asphalt):
    /// stone paving with a few planting beds, the shell's trees, benches and fountain on it.
    Plaza = 6,
    /// A ball field (`sport=baseball`, `softball`), by the corner of its rectangle home plate
    /// stands in: the near or the far end of its long side, on its left or its right.
    BallNearLeft = 7,
    BallFarLeft = 8,
    BallNearRight = 9,
    BallFarRight = 10,
    /// A soccer field (`sport=soccer`), its goals at the ends of its long side.
    Soccer = 11,
    /// A cricket ground (`sport=cricket`), or a pitch mapped alone.
    Cricket = 12,
}

impl Kind {
    fn from_byte(b: u8) -> Option<Kind> {
        match b {
            1 => Some(Kind::CarPark),
            2 => Some(Kind::Pitch),
            3 => Some(Kind::Schoolyard),
            4 => Some(Kind::Cemetery),
            6 => Some(Kind::Plaza),
            7 => Some(Kind::BallNearLeft),
            8 => Some(Kind::BallFarLeft),
            9 => Some(Kind::BallNearRight),
            10 => Some(Kind::BallFarRight),
            11 => Some(Kind::Soccer),
            12 => Some(Kind::Cricket),
            _ => None,
        }
    }

    /// The surface the paint lays.
    pub fn surface(self) -> Surface {
        match self {
            Kind::CarPark => Surface::Asphalt,
            Kind::Pitch
            | Kind::BallNearLeft
            | Kind::BallFarLeft
            | Kind::BallNearRight
            | Kind::BallFarRight
            | Kind::Soccer
            | Kind::Cricket => Surface::Pitch,
            Kind::Schoolyard => Surface::Concrete,
            Kind::Cemetery => Surface::Graves,
            Kind::Plaza => Surface::Plaza,
        }
    }

    /// The corner a ball field's home plate stands in.
    pub fn home(self) -> Option<HomePlate> {
        let (far_end, right) = match self {
            Kind::BallNearLeft => (false, false),
            Kind::BallFarLeft => (true, false),
            Kind::BallNearRight => (false, true),
            Kind::BallFarRight => (true, true),
            _ => return None,
        };
        Some(HomePlate { far_end, right })
    }
}

/// One mapped ground as the table holds it (16 bytes: the table has a few hundred thousand):
/// its rectangle's centre (1e-7 degree), half length and half width (cm), its long side's
/// bearing (counter-clockwise from east, 1/65536 of a half turn) and its kind.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct MappedGround {
    lat_e7: i32,
    lon_e7: i32,
    half_cm: [u16; 2],
    bearing: u16,
    pub kind: Kind,
}

impl MappedGround {
    /// Its centre's latitude and longitude (degrees).
    pub fn lat_lon(&self) -> (f64, f64) {
        (f64::from(self.lat_e7) * 1e-7, f64::from(self.lon_e7) * 1e-7)
    }

    /// Its half length and half width (m).
    pub fn half(&self) -> [f64; 2] {
        self.half_cm.map(|h| f64::from(h) * 0.01)
    }

    /// Its long side's bearing (radians counter-clockwise from east).
    pub fn bearing(&self) -> f64 {
        f64::from(self.bearing) / 65536.0 * std::f64::consts::PI
    }

    /// Its painted ground in the region of `basis` (local metres), or `None` off its frame. The
    /// mapped area is the ground itself, so it has no verge.
    pub fn in_region(&self, basis: &FrameBasis) -> Option<Ground> {
        let (lat, lon) = self.lat_lon();
        let rect = placed(basis, lat, lon, self.half(), self.bearing())?;
        Some(Ground {
            rect,
            surface: self.kind.surface(),
            verge_m: 0.0,
            marks: match self.kind {
                Kind::Soccer => Some(Marks::Soccer),
                Kind::Cricket => Some(Marks::Cricket(Wicket::of(&rect))),
                kind => kind.home().map(Marks::Ball),
            },
        })
    }
}

/// The grounds in a `TGR1` table (module docs), sorted by latitude.
pub fn parse(bytes: &[u8]) -> Result<Vec<MappedGround>, ReadError> {
    let raw = packed_rows::<ROW_BYTES>(bytes, MAGIC)?;
    let i32_at = |r: &[u8], k: usize| i32::from_le_bytes(r[k..k + 4].try_into().unwrap());
    let u16_at = |r: &[u8], k: usize| u16::from_le_bytes(r[k..k + 2].try_into().unwrap());
    let rows = raw
        .iter()
        .map(|r| {
            Ok(MappedGround {
                lat_e7: i32_at(r, 0),
                lon_e7: i32_at(r, 4),
                half_cm: [u16_at(r, 8), u16_at(r, 10)],
                bearing: u16_at(r, 12),
                kind: Kind::from_byte(r[14]).ok_or(Fault::Unknown {
                    field: "kind",
                    name: r[14].to_string(),
                })?,
            })
        })
        .collect::<Result<Vec<_>, Fault>>()?;
    if !rows.is_sorted_by(|a, b| a.lat_e7 <= b.lat_e7) {
        return Err(Fault::Order("the rows (latitude)").into());
    }
    Ok(rows)
}

/// The shipped tables (module docs): the car parks, pitches and schoolyards, and the
/// cemeteries (`tools/bakers/bake_metro_cemeteries.py`), one list sorted by latitude.
pub fn shipped() -> &'static [MappedGround] {
    static ROWS: OnceLock<Vec<MappedGround>> = OnceLock::new();
    ROWS.get_or_init(|| {
        let mut rows = parse(crate::packed::packed_bytes!("buildings/modern/grounds.bin"))
            .expect("the shipped mapped grounds parse");
        rows.extend(
            parse(crate::packed::packed_bytes!(
                "buildings/modern/cemeteries.bin"
            ))
            .expect("the shipped mapped cemeteries parse"),
        );
        rows.sort_by_key(|r| r.lat_e7);
        rows
    })
}

/// The grounds of `rows` whose centres lie within `reach_m` of the centre of the region of
/// `basis` (east and north), in its frame.
pub fn region_grounds(rows: &[MappedGround], basis: &FrameBasis, reach_m: f64) -> Vec<Ground> {
    in_band(rows, basis, reach_m, |r| r.lat_lon().0)
        .iter()
        .filter_map(|r| r.in_region(basis))
        .filter(|g| g.rect.centre[0].abs() <= reach_m && g.rect.centre[1].abs() <= reach_m)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::civic::BALL_FIELD;
    use super::super::fabric::STREET_OVER;
    use super::super::mapped_playgrounds::DEGREE_M;
    use super::*;
    use crate::geo::{geo_to_render, latlon_to_geo};
    use crate::region::frame::RegionFrame;

    fn frame_at(lat: f64, lon: f64) -> FrameBasis {
        RegionFrame {
            center: geo_to_render(latlon_to_geo(lat, lon)),
        }
        .basis()
    }

    fn table(rows: &[(f64, f64, u16, u16, u16, u8)]) -> Vec<u8> {
        let mut body = Vec::new();
        for &(lat, lon, a, b, bearing, kind) in rows {
            body.extend(((lat * 1e7).round() as i32).to_le_bytes());
            body.extend(((lon * 1e7).round() as i32).to_le_bytes());
            body.extend(a.to_le_bytes());
            body.extend(b.to_le_bytes());
            body.extend(bearing.to_le_bytes());
            body.push(kind);
        }
        let mut out = MAGIC.as_bytes().to_vec();
        out.extend((rows.len() as u32).to_le_bytes());
        out.extend(ruzstd::encoding::compress_to_vec(
            body.as_slice(),
            ruzstd::encoding::CompressionLevel::Fastest,
        ));
        out
    }

    /// A table reads back; a car park 100 m north-east of the centre, its long side running
    /// north-east, lands there as asphalt laid over the district, with no verge.
    #[test]
    fn a_mapped_car_park_lands_where_it_is_mapped() {
        let (lat, lon): (f64, f64) = (51.5, -0.1);
        let dlat = 100.0 * std::f64::consts::FRAC_1_SQRT_2 / DEGREE_M;
        let dlon = dlat / lat.to_radians().cos();
        let rows = parse(&table(&[
            (lat - 2.0, lon, 3000, 2000, 0, 2),
            (lat + dlat, lon + dlon, 4000, 1500, 16384, 1),
        ]))
        .unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].kind, Kind::Pitch);
        let near = region_grounds(&rows, &frame_at(lat, lon), 5_000.0);
        assert_eq!(near.len(), 1, "the far row is left out");
        let g = near[0];
        let [x, z] = g.rect.centre;
        assert!((x - 70.7).abs() < 0.5 && (z + 70.7).abs() < 0.5, "{x} {z}");
        assert!((g.rect.yaw - std::f64::consts::FRAC_PI_4).abs() < 0.01);
        assert_eq!(g.rect.half, [40.0, 15.0]);
        assert_eq!(g.surface, Surface::Asphalt);
        assert_eq!(
            g.code(),
            Surface::code(Surface::Lawn, Surface::Asphalt, 0.0) | STREET_OVER
        );
    }

    #[test]
    fn a_bad_table_is_refused() {
        assert!(parse(b"TGR0\0\0\0\0").is_err());
        let mut t = table(&[(1.0, 1.0, 1, 1, 1, 1)]);
        t[4] = 2;
        assert!(parse(&t).is_err());
        assert!(parse(&table(&[(2.0, 1.0, 1, 1, 1, 1), (1.0, 1.0, 1, 1, 1, 1)])).is_err());
        assert!(parse(&table(&[(1.0, 1.0, 1, 1, 1, 13)])).is_err());
    }

    /// The shipped table parses and holds car parks and pitches in the metro surveys (London's
    /// approach), and schoolyards.
    #[test]
    fn the_shipped_table_has_londons_grounds() {
        let rows = shipped();
        assert!(rows.len() > 10_000, "{}", rows.len());
        let london = region_grounds(rows, &frame_at(51.51, -0.09), 3_000.0);
        for kind in [Surface::Asphalt, Surface::Pitch] {
            assert!(
                london.iter().filter(|g| g.surface == kind).count() > 5,
                "{kind:?}"
            );
        }
        assert!(
            rows.iter()
                .all(|r| r.half_cm[0] >= r.half_cm[1] && r.half_cm[1] >= 240)
        );
        assert_eq!(std::mem::size_of::<MappedGround>(), 16);
        // Schoolyards are mapped as such far more rarely: a thousand or so in all.
        assert!(rows.iter().filter(|r| r.kind == Kind::Schoolyard).count() > 500);
    }

    /// The Great Lawn's ball fields in Central Park keep their diamonds, home plate in a corner of
    /// each, and the table's ball fields are thousands, their home plates in every corner.
    #[test]
    fn central_parks_ball_fields_have_home_plates() {
        let rows = shipped();
        let park = region_grounds(rows, &frame_at(40.7815, -73.9665), 1_500.0);
        let fields: Vec<_> = park.iter().filter(|g| g.is_ball_field()).collect();
        assert!(fields.len() >= 20, "{}", fields.len());
        for g in fields {
            assert_eq!(g.surface, Surface::Pitch);
            assert_ne!(g.code() & BALL_FIELD, 0);
        }
        for kind in [
            Kind::BallNearLeft,
            Kind::BallFarLeft,
            Kind::BallNearRight,
            Kind::BallFarRight,
        ] {
            assert!(
                rows.iter().filter(|r| r.kind == kind).count() > 1_000,
                "{kind:?}"
            );
        }
    }

    /// The car parks of a city's centre are plazas (`bake_metro_plazas.py`), a small one's too
    /// (Tony, 2026-12-22: Kitchener's lots showed as grass with lanes across it); a suburban
    /// mall's keep their asphalt, as do most car parks.
    #[test]
    fn a_city_centres_car_parks_are_plazas() {
        let rows = shipped();
        for (name, lat, lon, reach, centre) in [
            ("Houston", 29.758, -95.366, 1_000.0, true),
            ("Kitchener", 43.4513, -80.4928, 700.0, true),
            ("Waterloo", 43.4653, -80.5223, 700.0, true),
            ("Conestoga Mall", 43.498, -80.526, 1_000.0, false),
        ] {
            let near = region_grounds(rows, &frame_at(lat, lon), reach);
            let count = |s: Surface| near.iter().filter(|g| g.surface == s).count();
            let (plazas, car_parks) = (count(Surface::Plaza), count(Surface::Asphalt));
            assert!(plazas + car_parks > 50, "{name}: {plazas} and {car_parks}");
            if centre {
                assert!(plazas > 9 * car_parks, "{name}: {plazas} and {car_parks}");
            } else {
                assert_eq!(plazas, 0, "{name}");
            }
        }
        let plazas = rows.iter().filter(|r| r.kind == Kind::Plaza).count();
        let car_parks = rows.iter().filter(|r| r.kind == Kind::CarPark).count();
        assert!(
            plazas > 50_000 && plazas * 2 < car_parks,
            "{plazas} of {car_parks}"
        );
    }
}

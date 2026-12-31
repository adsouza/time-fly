//! A garden suburb's buildings that aren't houses (Tony, 2026-12-17: "strip malls, schools,
//! parks, playgrounds, churches, gas stations"): a few lots a district, each one building and
//! the ground round it painted over the lawns ([`Ground`]).
//!
//! - **Shops**: in North America and Australasia a strip mall, a long low row of shops set back
//!   behind its car park, the car suburb's ([`car_suburbs`]); elsewhere a parade, two storeys of
//!   shops with flats over them on the street line, parking behind.
//! - **School**: a flat-roofed L of classrooms, its playground's tarmac beside it and its
//!   playing field behind.
//! - **Church**: a gabled hall with a steeple at its front and its car park beside it.
//! - **Fuel**: a filling station's canopy over its pumps and its kiosk behind, on a concrete
//!   forecourt.
//! - **Hospital**: a ward wing along the front with a taller block behind, its entrance's
//!   drop-off on a paved forecourt (no car park: Tony, 2026-12-18, "I'd prefer not to depict
//!   infrastructure dedicated to private automobiles"), a garden behind and, at some, a
//!   helicopter pad in the garden. Real hospitals in the surveyed windows are the mapped
//!   buildings `super::building_uses` restyles.
//!
//! Each [`Lot`] is laid in its own frame: local `+z` its front, toward the street. The shell
//! (`timefly_settlement::suburbs`) finds room for them in a district before its lanes and
//! houses, which keep off them; its playground's park stays as it is.
//!
//! How often: about one school and one church in a district of eight (two square kilometres,
//! [`SHARES`]), shops about as often, a filling station a little less, a hospital in about
//! one district of fifty (one for every twelve square kilometres or so). A district takes at
//! most [`MAX_LOTS`] of them, so it stays mostly houses.

use super::courts::Courts;
use super::fabric::{STREET_OVER, Surface};
use super::worship::{Faith, design_for};
use crate::settlement::architecture::Design;
use crate::settlement::layout::{
    Building, MATERIAL_BAKED_BRICK, MATERIAL_MUD_BRICK, MaterialId, OrientedRect,
};
use crate::settlement::sites::seed_unit_at;

/// The kinds of lot, in the order a district tries them.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    School,
    Shops,
    Church,
    Fuel,
    Hospital,
    FireStation,
    PoliceStation,
    WaterTower,
}

impl Kind {
    pub const ALL: [Kind; 8] = [
        Kind::School,
        Kind::Shops,
        Kind::Church,
        Kind::Fuel,
        Kind::Hospital,
        Kind::FireStation,
        Kind::PoliceStation,
        Kind::WaterTower,
    ];
}

/// The share of districts that lay each kind ([`Kind::ALL`]'s order).
pub const SHARES: [f64; 8] = [0.13, 0.15, 0.14, 0.11, 0.02, 0.05, 0.03, 0.04];
/// The share of generated hospitals with a helicopter pad in their garden.
pub const HELIPAD_SHARE: f64 = 0.4;
/// The share of generated schools' fields marked for baseball, where it is played.
const BALL_FIELD_SHARE: f64 = 0.5;
/// The share of generated schools' fields that are cricket grounds, where it is played.
const CRICKET_SHARE: f64 = 0.4;
/// The most lots a district lays.
pub const MAX_LOTS: usize = 2;
/// The seed stream a district draws its lots from (one per kind, then their sizes).
const STREAM: u32 = 60;

/// The corner of a ball field's rect that home plate stands in: at the far end of its long axis
/// (local `+x`) or the near, and to the right of it (local `+z`) or the left.
#[derive(Copy, Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct HomePlate {
    pub far_end: bool,
    pub right: bool,
}

/// The paint code's bits (above [`STREET_OVER`], where a playground has its tone) that draw a
/// [`Surface::Pitch`] as a ball field: the infield's clay, bases and mound; home plate at the far
/// end; home plate on the right; and a full-size infield, not a youth one.
pub const BALL_FIELD: u32 = 1 << 17;
pub const BALL_FAR_END: u32 = 1 << 18;
pub const BALL_RIGHT: u32 = 1 << 19;
pub const BALL_FULL_SIZE: u32 = 1 << 20;
/// The least shorter side (m) of a field with the full 90 feet between its bases; a smaller one
/// has the 60 feet of youth baseball and softball.
pub const FULL_SIZE_FIELD_M: f64 = 70.0;

/// The paint code's bits that draw a [`Surface::Pitch`] as a soccer field, or with
/// [`SPORT_CRICKET`] a cricket ground, whose [`Wicket`] stands in the byte from [`WICKET_SHIFT`].
/// Courts ([`super::courts::COURT`]) use the same bits for their looks.
pub const SPORT_FIELD: u32 = 1 << 22;
pub const SPORT_CRICKET: u32 = 1 << 23;
pub const WICKET_SHIFT: u32 = 24;
/// The least half width (m) of a cricket ground with a boundary, painted as the oval in its rect; a
/// smaller one is a pitch alone.
pub const CRICKET_OVAL_M: f64 = 16.0;

/// The direction of a cricket pitch: 1/256 of a half turn from its ground's first axis (local
/// `+x`) toward its second (`+z`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Wicket(pub u8);

impl Wicket {
    /// The pitch along its ground's long side.
    pub const ALONG: Wicket = Wicket(0);

    /// The pitch from north to south, as nearly all are laid so that no batter faces a low sun, on a
    /// ground turned `yaw` ([`OrientedRect::yaw`]).
    pub fn north(yaw: f64) -> Wicket {
        let turn = (yaw / std::f64::consts::PI + 0.5).rem_euclid(1.0);
        Wicket(((turn * 256.0).round() as u32 % 256) as u8)
    }

    /// The pitch of a ground on `rect`: from north to south, but a pitch mapped alone lies as it is
    /// mapped.
    pub fn of(rect: &OrientedRect) -> Wicket {
        let [long, short] = rect.half;
        if short < CRICKET_OVAL_M && long >= 2.0 * short {
            Wicket::ALONG
        } else {
            Wicket::north(rect.yaw)
        }
    }
}

/// A lot's painted ground: its rect, the surface inside it, and a band of lawn (m) along its
/// edge, a verge or the field's surround, and what is marked out on it.
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Ground {
    pub rect: OrientedRect,
    pub surface: Surface,
    pub verge_m: f64,
    pub marks: Option<Marks>,
}

/// What a [`Ground`] is marked out for.
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Marks {
    /// A ball field, on a [`Surface::Pitch`].
    Ball(HomePlate),
    /// Courts, over a [`Surface::Concrete`].
    Courts(Courts),
    /// A soccer field, on a [`Surface::Pitch`], its goals at the ends of the long side.
    Soccer,
    /// A cricket ground, on a [`Surface::Pitch`].
    Cricket(Wicket),
}

impl Ground {
    /// The paint's code ([`Surface::code`]): the verge's lawn as the "main street" along the
    /// edge (the paint lays it within half the main street's width), the surface within, laid
    /// over the district ([`STREET_OVER`]).
    pub fn code(&self) -> u32 {
        let marks = match self.marks {
            None => 0,
            Some(Marks::Ball(home)) => self.ball_code(home),
            Some(Marks::Courts(courts)) => courts.code(),
            Some(Marks::Soccer) => SPORT_FIELD,
            Some(Marks::Cricket(Wicket(turn))) => {
                SPORT_FIELD | SPORT_CRICKET | u32::from(turn) << WICKET_SHIFT
            }
        };
        Surface::code(Surface::Lawn, self.surface, 2.0 * self.verge_m) | STREET_OVER | marks
    }

    fn ball_code(&self, home: HomePlate) -> u32 {
        let short_m = 2.0 * (self.rect.half[0].min(self.rect.half[1]) - self.verge_m);
        BALL_FIELD
            | if home.far_end { BALL_FAR_END } else { 0 }
            | if home.right { BALL_RIGHT } else { 0 }
            | if short_m >= FULL_SIZE_FIELD_M {
                BALL_FULL_SIZE
            } else {
                0
            }
    }

    /// Whether it is a ball field.
    pub fn is_ball_field(&self) -> bool {
        matches!(self.marks, Some(Marks::Ball(_)))
    }

    /// The same ground carried to another frame: its centre at `centre`, turned by `turn` more.
    pub fn moved(&self, centre: [f64; 2], turn: f64) -> Ground {
        Ground {
            rect: OrientedRect {
                centre,
                yaw: self.rect.yaw + turn,
                ..self.rect
            },
            ..*self
        }
    }
}

/// One lot laid out: the ground it takes (for the houses and lanes to keep off), its buildings
/// and its painted grounds.
#[derive(Clone, Debug, PartialEq)]
pub struct Lot {
    pub kind: Kind,
    pub outline: OrientedRect,
    pub buildings: Vec<Building>,
    pub grounds: Vec<Ground>,
}

/// Whether suburbs at `(lat, lon)` (degrees) are the car suburbs of North America and
/// Australasia, whose shops stand in strip malls behind their car parks; elsewhere a parade.
pub fn car_suburbs(lat: f64, lon: f64) -> bool {
    let north_america = (14.0..72.0).contains(&lat) && (-170.0..-50.0).contains(&lon);
    let australasia = (-48.0..-10.0).contains(&lat) && (110.0..180.0).contains(&lon);
    north_america || australasia
}

/// Whether schools at `(lat, lon)` (degrees) play baseball or softball: North America and the
/// Caribbean, Japan and Korea.
fn plays_baseball(lat: f64, lon: f64) -> bool {
    let north_america = (8.0..72.0).contains(&lat) && (-170.0..-52.0).contains(&lon);
    let japan_korea = (30.0..46.0).contains(&lat) && (126.0..146.0).contains(&lon);
    north_america || japan_korea
}

/// Whether schools at `(lat, lon)` (degrees) play cricket as well as soccer: South Asia, Australia,
/// New Zealand, southern Africa, Britain and the English-speaking Caribbean.
fn plays_cricket(lat: f64, lon: f64) -> bool {
    [
        (5.0..36.0, 61.0..92.5),
        (-48.0..-10.0, 112.0..179.0),
        (-35.0..-15.5, 16.0..33.0),
        (50.0..59.0, -6.0..1.8),
        (10.0..18.5, -78.5..-59.0),
    ]
    .iter()
    .any(|(lats, lons)| lats.contains(&lat) && lons.contains(&lon))
}

/// The kinds a district with `seed` lays, in order, at most [`MAX_LOTS`]; skips
/// [`Kind::WaterTower`] when `!water_towers`.
pub fn chosen(seed: u32, water_towers: bool) -> Vec<Kind> {
    Kind::ALL
        .iter()
        .zip(SHARES)
        .enumerate()
        .filter(|&(i, (&kind, share))| {
            (water_towers || kind != Kind::WaterTower)
                && seed_unit_at(seed, STREAM + i as u32, 0) < share
        })
        .map(|(_, (&k, _))| k)
        .take(MAX_LOTS)
        .collect()
}

/// The rect `half` about the point `(x, z)` of a lot's own frame (`+z` its front) whose centre
/// is `centre` and yaw `yaw`.
fn part(centre: [f64; 2], yaw: f64, x: f64, z: f64, half: [f64; 2]) -> OrientedRect {
    // `OrientedRect::corners`' axes: local x along (cos, −sin), z along (sin, cos).
    let (s, c) = yaw.sin_cos();
    OrientedRect {
        centre: [centre[0] + x * c + z * s, centre[1] - x * s + z * c],
        half,
        yaw,
    }
}

/// Its outline's half sides (m) for a lot of `kind` whose size draw is `unit` (0..1,
/// [`size_unit`]), so the shell can look for room before laying it: a school not `deep` has no
/// playing field behind it, a hospital no garden.
pub fn half_of(kind: Kind, car: bool, deep: bool, unit: f64) -> [f64; 2] {
    match kind {
        Kind::Shops if car => [34.0 + 12.0 * unit, 36.0],
        Kind::Shops => [24.0 + 10.0 * unit, 22.0],
        Kind::School if deep => [68.0, 70.0],
        Kind::School => [40.0, 26.0],
        Kind::Church => [26.0, 24.0],
        Kind::Fuel => [20.0, 17.0],
        Kind::Hospital if deep => [50.0, 44.0],
        Kind::Hospital => [44.0, 28.0],
        Kind::FireStation => [22.0, 20.0],
        Kind::PoliceStation => [20.0, 18.0],
        Kind::WaterTower => [13.0, 13.0],
    }
}

/// The size draw (0..1) of a lot laid with `seed` ([`half_of`]).
pub fn size_unit(seed: u32) -> f64 {
    seed_unit_at(seed, STREAM + 10, 0)
}

/// The lot of `kind` centred on `centre`, its front turned `yaw` (as [`OrientedRect::yaw`]):
/// `car` for a strip mall rather than a parade, `deep` for a school with its playing field;
/// `faith` and `(lat, lon)` select the place of worship's design; `seed` picks its size and
/// materials.
#[allow(clippy::too_many_arguments)]
pub fn lay(
    kind: Kind,
    car: bool,
    deep: bool,
    faith: Faith,
    lat: f64,
    lon: f64,
    centre: [f64; 2],
    yaw: f64,
    seed: u32,
) -> Lot {
    let unit = |stream: u32| seed_unit_at(seed, STREAM + 10 + stream, 0);
    let half = half_of(kind, car, deep, size_unit(seed));
    let at = |x, z, h| part(centre, yaw, x, z, h);
    let brick = |k: u32| -> MaterialId {
        if unit(k) < 0.5 {
            MATERIAL_BAKED_BRICK
        } else {
            MATERIAL_MUD_BRICK
        }
    };
    let building = |rect: OrientedRect, design: Design, height_m: f64, material| Building {
        footprint: rect,
        height_m: height_m as f32,
        form: design.form(),
        material,
    };
    let mut buildings = Vec::new();
    let mut grounds = Vec::new();
    match kind {
        Kind::Shops if car => {
            // The row at the back of the lot, its car park in front out to the street.
            let w = half[0] - 4.0;
            buildings.push(building(
                at(0.0, -half[1] + 10.0, [w, 9.0]),
                Design::StripMall,
                5.5 + unit(1),
                brick(2),
            ));
            grounds.push(Ground {
                rect: at(0.0, 9.5, [half[0], half[1] - 9.5]),
                surface: Surface::Asphalt,
                verge_m: 2.5,
                marks: None,
            });
        }
        Kind::Shops => {
            // A parade on the street line, two storeys, its yard and parking behind.
            buildings.push(building(
                at(0.0, half[1] - 7.0, [half[0], 7.0]),
                Design::StripMall,
                8.5 + unit(1),
                brick(2),
            ));
            grounds.push(Ground {
                rect: at(0.0, -7.0, [half[0], half[1] - 7.0]),
                surface: Surface::Asphalt,
                verge_m: 1.0,
                marks: None,
            });
        }
        Kind::School => {
            // The classrooms at the front, the tarmac beside them, the field behind (if deep;
            // a shallow lot's classrooms are shorter, its tarmac narrower).
            let (block, yard) = if deep {
                ([-18.0, 44.0], [46.0, 20.0])
            } else {
                ([-10.0, 28.0], [30.0, 9.0])
            };
            buildings.push(building(
                at(block[0], half[1] - 26.0, [block[1], 22.0]),
                Design::School,
                7.0 + unit(1),
                brick(2),
            ));
            grounds.push(Ground {
                rect: at(yard[0], half[1] - 24.0, [yard[1], 22.0]),
                surface: Surface::Concrete,
                verge_m: 1.0,
                marks: None,
            });
            if deep {
                let rect = at(0.0, -half[1] + 46.0, [half[0], 46.0]);
                let marks = if plays_baseball(lat, lon) && unit(4) < BALL_FIELD_SHARE {
                    Marks::Ball(HomePlate {
                        far_end: unit(5) < 0.5,
                        right: unit(6) < 0.5,
                    })
                } else if plays_cricket(lat, lon) && unit(4) < CRICKET_SHARE {
                    Marks::Cricket(Wicket::of(&rect))
                } else {
                    Marks::Soccer
                };
                grounds.push(Ground {
                    rect,
                    surface: Surface::Pitch,
                    verge_m: 5.0,
                    marks: Some(marks),
                });
            }
        }
        Kind::Church => {
            // A place of worship (church, mosque, temple or synagogue) with a paved forecourt and
            // lawn behind — no private-car parking lot.
            let design = design_for(faith, lat, lon);
            let (offset, b_half, height_m) = match design {
                Design::Chapel => ([-4.0, -3.0], [9.0, 18.0], 19.0 + 6.0 * unit(1)),
                Design::Synagogue => ([0.0, -4.0], [16.0, 14.0], 14.0 + 4.0 * unit(1)),
                _ => ([0.0, -4.0], [16.0, 14.0], 16.0 + 8.0 * unit(1)),
            };
            buildings.push(building(
                at(offset[0], offset[1], b_half),
                design,
                height_m,
                if unit(2) < 0.5 {
                    MATERIAL_BAKED_BRICK
                } else {
                    MATERIAL_MUD_BRICK
                },
            ));
            grounds.push(Ground {
                rect: at(0.0, 19.5, [16.0, 4.0]),
                surface: Surface::Concrete,
                verge_m: 1.0,
                marks: None,
            });
            if design != Design::Chapel {
                grounds.push(Ground {
                    rect: at(0.0, -21.0, [22.0, 2.5]),
                    surface: Surface::Lawn,
                    verge_m: 1.0,
                    marks: None,
                });
            }
        }
        Kind::FireStation => {
            // Brick engine house set back behind its concrete apparatus apron.
            buildings.push(building(
                at(0.0, -7.0, [16.0, 10.0]),
                Design::FireStation,
                17.0 + 3.0 * unit(1),
                MATERIAL_BAKED_BRICK,
            ));
            grounds.push(Ground {
                rect: at(0.0, 12.0, [19.0, 7.0]),
                surface: Surface::Concrete,
                verge_m: 1.0,
                marks: None,
            });
        }
        Kind::PoliceStation => {
            // Two-storey municipal station behind a concrete forecourt.
            buildings.push(building(
                at(0.0, -5.5, [15.0, 9.5]),
                Design::PoliceStation,
                9.5 + 2.5 * unit(1),
                MATERIAL_MUD_BRICK,
            ));
            grounds.push(Ground {
                rect: at(0.0, 11.5, [17.0, 5.5]),
                surface: Surface::Concrete,
                verge_m: 1.0,
                marks: None,
            });
        }
        Kind::WaterTower => {
            // Elevated municipal steel water tower centered on a grassy utility lot.
            buildings.push(building(
                at(0.0, 0.0, [5.5, 5.5]),
                Design::WaterTower,
                28.0 + 10.0 * unit(1),
                MATERIAL_MUD_BRICK,
            ));
            grounds.push(Ground {
                rect: at(0.0, 0.0, [12.0, 12.0]),
                surface: Surface::Lawn,
                verge_m: 1.0,
                marks: None,
            });
        }
        Kind::Fuel => {
            // The forecourt over the whole lot, the canopy over its pumps and the kiosk behind.
            buildings.push(building(
                at(0.0, -1.0, [13.0, 13.0]),
                Design::FuelStation,
                5.5,
                MATERIAL_BAKED_BRICK,
            ));
            grounds.push(Ground {
                rect: at(0.0, 0.0, half),
                surface: Surface::Concrete,
                verge_m: 1.5,
                marks: None,
            });
        }
        Kind::Hospital => {
            // The drop-off's paving at the front, the wards behind it, their garden (if deep)
            // at the back with, at some, the helicopter pad on its lawn.
            let front = half[1] - 6.0;
            grounds.push(Ground {
                rect: at(0.0, front, [24.0, 6.0]),
                surface: Surface::Concrete,
                verge_m: 1.5,
                marks: None,
            });
            let depth = if deep { 23.0 } else { 20.0 };
            let centre = front - 8.0 - depth;
            buildings.push(building(
                at(0.0, centre, [40.0, depth]),
                Design::Hospital,
                if deep { 22.0 } else { 16.0 } + 8.0 * unit(1),
                MATERIAL_MUD_BRICK,
            ));
            if deep {
                let garden = centre - depth - 2.0;
                let garden_half = (garden + half[1]) * 0.5;
                let garden_at = garden - garden_half;
                grounds.push(Ground {
                    rect: at(0.0, garden_at, [half[0] - 2.0, garden_half]),
                    surface: Surface::Lawn,
                    verge_m: 2.0,
                    marks: None,
                });
                if unit(3) < HELIPAD_SHARE {
                    buildings.push(building(
                        at(half[0] - 16.0, garden_at, [11.0, 11.0]),
                        Design::Helipad,
                        0.5,
                        MATERIAL_MUD_BRICK,
                    ));
                }
            }
        }
    }
    Lot {
        kind,
        outline: at(0.0, 0.0, half),
        buildings,
        grounds,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settlement::city::playgrounds::overlaps;

    fn inside(outer: &OrientedRect, inner: &OrientedRect) -> bool {
        inner
            .corners()
            .iter()
            .all(|p| outer.contains(p[0], p[1], 1e-6))
    }

    /// Every lot keeps its buildings and grounds inside its outline, its buildings off each
    /// other, and its paint laid over the district.
    #[test]
    fn a_lot_keeps_its_buildings_and_grounds_inside_it() {
        for kind in Kind::ALL {
            for (car, deep) in [(false, true), (true, true), (false, false)] {
                for yaw in [0.0, 0.7, 2.0] {
                    let lot = lay(
                        kind,
                        car,
                        deep,
                        Faith::Church,
                        40.7,
                        -74.0,
                        [120.0, -40.0],
                        yaw,
                        7,
                    );
                    assert!(!lot.buildings.is_empty(), "{kind:?}");
                    for b in &lot.buildings {
                        assert!(inside(&lot.outline, &b.footprint), "{kind:?} {car} {yaw}");
                        assert!(Design::from_form(b.form).is_some());
                    }
                    for g in &lot.grounds {
                        assert!(inside(&lot.outline, &g.rect), "{kind:?} {car} {yaw}");
                        assert_ne!(g.code() & STREET_OVER, 0);
                    }
                }
            }
        }
    }

    /// Half of the schools' fields where baseball is played are ball fields, the code naming home
    /// plate's corner and the infield's size; elsewhere none is.
    #[test]
    fn some_school_fields_are_ball_fields_where_baseball_is_played() {
        let fields = |lat, lon| -> Vec<Ground> {
            (0..200)
                .flat_map(|seed| {
                    lay(
                        Kind::School,
                        true,
                        true,
                        Faith::Church,
                        lat,
                        lon,
                        [0.0; 2],
                        0.0,
                        seed,
                    )
                    .grounds
                })
                .filter(Ground::is_ball_field)
                .collect()
        };
        let ohio = fields(40.0, -83.0);
        assert!((60..140).contains(&ohio.len()), "{}", ohio.len());
        for g in &ohio {
            let Some(Marks::Ball(home)) = g.marks else {
                unreachable!("only ball fields are kept")
            };
            let code = g.code();
            assert_eq!(g.surface, Surface::Pitch);
            assert_ne!(code & BALL_FIELD, 0);
            assert_eq!(code & BALL_FAR_END != 0, home.far_end);
            assert_eq!(code & BALL_RIGHT != 0, home.right);
            assert_ne!(
                code & BALL_FULL_SIZE,
                0,
                "82 m of field takes 90-foot bases"
            );
        }
        assert!(fields(48.0, 8.0).is_empty());
    }

    /// Every other school field is marked for soccer or, where it is played, cricket, its pitch
    /// from north to south however the school is turned.
    #[test]
    fn other_school_fields_are_marked_for_soccer_or_cricket() {
        let fields = |lat, lon| -> Vec<Ground> {
            (0..100)
                .flat_map(|seed| {
                    let yaw = f64::from(seed) * 0.1;
                    lay(
                        Kind::School,
                        true,
                        true,
                        Faith::Church,
                        lat,
                        lon,
                        [0.0; 2],
                        yaw,
                        seed,
                    )
                    .grounds
                })
                .filter(|g| g.surface == Surface::Pitch)
                .collect()
        };
        let bavaria = fields(48.0, 11.0);
        assert_eq!(bavaria.len(), 100);
        assert!(bavaria.iter().all(|g| g.marks == Some(Marks::Soccer)));
        assert_eq!(bavaria[0].code() >> 17, SPORT_FIELD >> 17);
        let pune = fields(18.5, 73.9);
        let mut cricket = 0;
        for g in &pune {
            let Some(Marks::Cricket(Wicket(turn))) = g.marks else {
                assert_eq!(g.marks, Some(Marks::Soccer));
                continue;
            };
            cricket += 1;
            assert_eq!(g.code() >> WICKET_SHIFT, u32::from(turn));
            // The pitch's direction in the region: local x is (cos, -sin), z (sin, cos).
            let (s, c) = (f64::from(turn) / 256.0 * std::f64::consts::PI).sin_cos();
            let east = c * g.rect.yaw.cos() + s * g.rect.yaw.sin();
            assert!(east.abs() < 0.01, "{turn} {}: {east}", g.rect.yaw);
        }
        assert!((20..60).contains(&cricket), "{cricket}");
    }

    /// A school's field, a strip mall's car park and a hospital's forecourt and garden don't
    /// lie under their buildings (a hospital's pad stands on its garden: skipped).
    #[test]
    fn fields_and_car_parks_keep_off_their_buildings() {
        for (kind, car) in [
            (Kind::School, true),
            (Kind::Shops, true),
            (Kind::Shops, false),
            (Kind::Hospital, true),
            (Kind::Church, true),
            (Kind::FireStation, true),
            (Kind::PoliceStation, true),
        ] {
            let lot = lay(
                kind,
                car,
                true,
                Faith::Mosque,
                41.0,
                29.0,
                [0.0, 0.0],
                0.4,
                3,
            );
            for g in &lot.grounds {
                for b in lot
                    .buildings
                    .iter()
                    .filter(|b| b.form != Design::Helipad.form())
                {
                    assert!(!overlaps(&g.rect, &b.footprint, -0.5), "{kind:?}");
                }
            }
        }
    }

    /// About the shares' rate of districts lay each kind, and none more than [`MAX_LOTS`].
    #[test]
    fn districts_lay_a_few_lots_at_about_the_shares() {
        let n = 20_000;
        let mut counts = [0usize; Kind::ALL.len()];
        for seed in 0..n {
            let kinds = chosen(seed * 7919 + 13, true);
            assert!(kinds.len() <= MAX_LOTS);
            for k in kinds {
                counts[Kind::ALL.iter().position(|&a| a == k).unwrap()] += 1;
            }
        }
        for (i, share) in SHARES.iter().enumerate() {
            let got = counts[i] as f64 / f64::from(n);
            assert!((got - share).abs() < 0.03, "{:?}: {got}", Kind::ALL[i]);
        }
        assert!((0..500).all(|s| !chosen(s * 7919 + 13, false).contains(&Kind::WaterTower)));
    }

    /// A hospital has no car park: paving only at its front, a garden behind, and a pad at
    /// about [`HELIPAD_SHARE`] of them (on the garden, so only when deep).
    #[test]
    fn a_hospital_has_a_forecourt_and_a_garden_and_no_car_park() {
        let mut pads = 0;
        let n = 400;
        for seed in 0..n {
            let lot = lay(
                Kind::Hospital,
                true,
                true,
                Faith::Church,
                40.7,
                -74.0,
                [0.0, 0.0],
                0.0,
                seed * 31 + 7,
            );
            assert!(lot.grounds.iter().all(|g| g.surface != Surface::Asphalt));
            let paved: Vec<_> = lot
                .grounds
                .iter()
                .filter(|g| g.surface == Surface::Concrete)
                .collect();
            assert_eq!(paved.len(), 1);
            // The paving lies in the lot's front fifth, toward the street (+z).
            assert!(paved[0].rect.centre[1] > lot.outline.half[1] * 0.6);
            assert!(lot.grounds.iter().any(|g| g.surface == Surface::Lawn));
            let hospital = lot
                .buildings
                .iter()
                .find(|b| b.form == Design::Hospital.form())
                .expect("the wards");
            assert!(hospital.height_m >= 22.0);
            pads += lot
                .buildings
                .iter()
                .filter(|b| b.form == Design::Helipad.form())
                .count();
            let shallow = lay(
                Kind::Hospital,
                true,
                false,
                Faith::Church,
                40.7,
                -74.0,
                [0.0, 0.0],
                0.0,
                seed * 31 + 7,
            );
            assert!(
                shallow
                    .buildings
                    .iter()
                    .all(|b| b.form != Design::Helipad.form())
            );
        }
        let share = pads as f64 / f64::from(n);
        assert!((share - HELIPAD_SHARE).abs() < 0.08, "{share}");
    }

    /// Strip malls in Houston, Sydney and Toronto; parades in London and Paris.
    #[test]
    fn strip_malls_stand_in_the_car_suburbs() {
        for (lat, lon, car) in [
            (29.8, -95.7, true),
            (-33.9, 151.0, true),
            (43.7, -79.4, true),
            (51.4, 0.0, false),
            (48.8, 2.3, false),
        ] {
            assert_eq!(car_suburbs(lat, lon), car, "{lat} {lon}");
        }
    }

    /// Each kind's lot is the size the module says: a car-age strip mall wider and deeper than a
    /// shop row, both growing with the draw, and a deep lot (its field or garden) over a shallow.
    #[test]
    fn lots_grow_with_the_car_the_draw_and_the_depth_of_their_block() {
        let half = |kind, car, deep, unit| half_of(kind, car, deep, unit);
        assert_eq!(half(Kind::Shops, true, false, 0.0), [34.0, 36.0]);
        assert_eq!(half(Kind::Shops, true, false, 0.5), [40.0, 36.0]);
        assert_eq!(half(Kind::Shops, false, false, 0.0), [24.0, 22.0]);
        assert_eq!(half(Kind::Shops, false, true, 0.5), [29.0, 22.0]);
        for (kind, deep, shallow) in [
            (Kind::School, [68.0, 70.0], [40.0, 26.0]),
            (Kind::Hospital, [50.0, 44.0], [44.0, 28.0]),
        ] {
            assert_eq!(half(kind, false, true, 0.3), deep);
            assert_eq!(half(kind, true, false, 0.3), shallow);
        }
    }
}

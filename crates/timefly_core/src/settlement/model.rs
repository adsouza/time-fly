//! Shared leaf settlement model types, constants, and pure helpers with no dependencies on
//! sibling settlement modules.

use crate::deep_time::YearsBp;
use crate::geo::{GeoDir, geo_to_latlon};
use crate::region::noise::hash3;

/// Base hash seed for settlement generation.
pub const SETTLEMENT_SEED: u32 = 0x5E77_1E00;

/// An independent uniform value in `(0, 1)` from a site seed, a stream and an index (layouts
/// draw many values per stream).
pub fn seed_unit_at(seed: u32, stream: u32, k: u64) -> f64 {
    let h = hash3([seed as i32, stream as i32, k as i32], SETTLEMENT_SEED);
    (f64::from(h >> 8) + 0.5) / f64::from(1u32 << 24)
}

pub const METRO_FROM: YearsBp = YearsBp(56.0);

pub const STYLE_CELL_DEG: f64 = 0.01;

/// A site's [`STYLE_CELL_DEG`] cell (the lookup's cache key) at `geo`.
pub(crate) fn style_cell(geo: GeoDir) -> (i32, i32) {
    let (lat, lon) = geo_to_latlon(geo);
    (
        (lat / STYLE_CELL_DEG).floor() as i32,
        (lon / STYLE_CELL_DEG).floor() as i32,
    )
}

pub const SPHERE_DIAMETER_M: [f64; 2] = [0.8, 2.5];
pub const METRO_CENTRE: f64 = 0.3;
pub const METRO_CENTRE_M: [f32; 2] = [6.5, 14.0];

macro_rules! designs {
    ($($name:ident),+ $(,)?) => {
        #[derive(
            Debug, Copy, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
        )]
        #[repr(u16)]
        pub enum Design { $($name),+ }
        impl Design {
            pub const ALL: &[Self] = &[$(Self::$name),+];
            pub const fn name(self) -> &'static str {
                match self { $(Self::$name => stringify!($name)),+ }
            }
        }
    };
}
designs!(
    Minka,
    Pagoda,
    TempleHall,
    Shrine,
    Torii,
    CastleKeep,
    ChineseHouse,
    Pavilion,
    Palace,
    Gatehouse,
    Hanok,
    StonePagoda,
    PalaceGate,
    Stupa,
    Shikhara,
    Gopuram,
    Mughal,
    Khmer,
    Bagan,
    SplitGate,
    Meru,
    Borobudur,
    Pyramid,
    Pylon,
    Obelisk,
    Maya,
    Aztec,
    BallCourt,
    Kancha,
    Terrace,
    GreekTemple,
    Theatre,
    Basilica,
    Arena,
    Aqueduct,
    Pantheon,
    Iwan,
    WindTower,
    Byzantine,
    Ottoman,
    Banco,
    SahelHouse,
    Gothic,
    Romanesque,
    Castle,
    TimberFrame,
    Stave,
    Longhouse,
    Turf,
    Pueblo,
    EarthLodge,
    Mound,
    WoodlandHouse,
    RockChurch,
    RoundChurch,
    Stele,
    Enclosure,
    ConicalTower,
    Granary,
    Barn,
    Silo,
    Hayrick,
    Stockyard,
    Vimana,
    Factory,
    Brownstone,
    StripMall,
    School,
    Chapel,
    FuelStation,
    Mausoleum,
    ParkHouse,
    Helipad,
    Hospital,
    WardHospital,
    Mosque,
    Synagogue,
    FireStation,
    PoliceStation,
    WaterTower,
    RoofWaterTower,
    RoofBadgir,
    Friary,
    Greyfriars,
    TerraceHouse,
    ParapetHouse,
    GableHouse,
    JettyHouse,
    MansardHouse,
    TileHouse,
    ParishChurch,
    MarbleRowhouse,
    MayaHouse,
    MayaRange,
    EarthHouse,
    ShopHouse,
    FalseFront,
    FrontierHotel,
    Saloon,
    Livery,
    HitchingRail,
    BayHouse,
    BayPair,
    SlabFlats,
    BoardSchool,
    WoodenSchool,
    SchoolFront,
    SchoolWing,
    ChurchWall,
    ChurchHall,
    ChurchTower,
    ChurchSpire,
    ChurchDome,
);

impl Design {
    /// Whether it is a church of today's cities or one part of it (`city::building_uses`).
    pub fn is_church(self) -> bool {
        matches!(
            self,
            Self::Chapel
                | Self::ParishChurch
                | Self::ChurchWall
                | Self::ChurchHall
                | Self::ChurchTower
                | Self::ChurchSpire
                | Self::ChurchDome
        )
    }

    // Reserve the low ids for the shared layout roles.
    const FIRST: u16 = 64;
    pub fn form(self) -> FormId {
        FormId(Self::FIRST + self as u16)
    }
    pub fn from_form(form: FormId) -> Option<Self> {
        Self::ALL
            .get(usize::from(form.0.checked_sub(Self::FIRST)?))
            .copied()
    }
    /// Whether this design is a house of a row whose steps come down to the street
    /// ([`brownstone_share`]).
    pub fn is_rowhouse(self) -> bool {
        matches!(self, Self::Brownstone | Self::MarbleRowhouse)
    }
    /// Whether this design is a bay-and-gable house of Toronto, or a pair of them under one roof.
    pub fn is_bay_and_gable(self) -> bool {
        matches!(self, Self::BayHouse | Self::BayPair)
    }
    /// Whether this design is a standing civic or religious landmark (never thinned out or
    /// replaced by a street-block box).
    pub fn is_civic_landmark(self) -> bool {
        matches!(
            self,
            Self::Chapel
                | Self::ParishChurch
                | Self::Mosque
                | Self::Synagogue
                | Self::TempleHall
                | Self::Shikhara
                | Self::Vimana
                | Self::FireStation
                | Self::PoliceStation
                | Self::WaterTower
                | Self::Hospital
                | Self::WardHospital
                | Self::Friary
                | Self::Greyfriars
                | Self::BoardSchool
                | Self::WoodenSchool
                | Self::SchoolFront
                | Self::SchoolWing
                | Self::ChurchWall
                | Self::ChurchHall
                | Self::ChurchTower
                | Self::ChurchSpire
                | Self::ChurchDome
        )
    }
}

/// How a playground is built ([`era`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Era {
    /// Timber posts and beams, plank seats on ropes or chains, a sand pit, a picket fence, on
    /// sand and gravel.
    Timber,
    /// Painted steel tube and moulded plastic: a play tower with a slide, swings, a roundabout,
    /// spring riders, a climbing dome, a railing, on a rubber safety surface.
    Painted,
    /// No play equipment: a city core's plaza where a mapped car park was (Tony, 2026-12-18:
    /// "use plazas over parking lots in city cores", "adding benches to them would be a nice
    /// touch"), its whole park paved ([`super::mapped_grounds`] paints it), the shell's trees in
    /// rows with benches beside them; also a 20th-century town's square
    /// ([`super::fabric::SQUARES_FROM_CE`]). [`era`] never returns it.
    Plaza,
}

/// A playground (module docs), in its site's frame.
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Playground {
    /// The whole park: the play area and the lawn round it.
    pub park: OrientedRect,
    /// The lawn's width (m) round the play area.
    pub lawn_m: f64,
    pub era: Era,
    /// For the shell's equipment.
    pub seed: u32,
}

/// What a city's streets are laid with (Tony asked for cobbles, 2026-12-09), drawn by the
/// terrain paint under the district's houses near the camera.
#[derive(Copy, Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum Surface {
    /// Packed earth: most streets of most cities before the 1800s, and every hutong and medina
    /// lane.
    Earth = 0,
    /// Rounded cobbles: Europe's main streets from the Middle Ages.
    Cobbles = 1,
    /// Squared setts: London's Westminster Paving Act of 1762 and the European cities after it.
    Setts = 2,
    /// Fitted stone slabs: the Roman street.
    Stone = 3,
    /// Macadam and then asphalt, from the late 1800s.
    Macadam = 4,
    /// Lime plaster: the Mesoamerican plaza and causeway.
    Plaster = 5,
    /// Ground between detached houses. Street strips have their own geometry.
    Garden = 6,
    /// A green street: pale paving with planting beds where the cars have gone (Barcelona's
    /// superblocks and green axes, [`super::skyline`]).
    Greenway = 7,
    /// A park's mown lawn, a pale path along its edge ([`super::playgrounds`]).
    Lawn = 8,
    /// A playground's sand and gravel, before painted steel.
    Sand = 9,
    /// A playground's rubber safety surface, poured or in tiles.
    Rubber = 10,
    /// A car park's asphalt, its bays marked ([`super::civic`]).
    Asphalt = 11,
    /// A school's playing field: mown turf, a white line round it.
    Pitch = 12,
    /// Poured concrete: a filling station's forecourt, a school's playground.
    Concrete = 13,
    /// A cemetery's lawn in rows of headstones ([`super::mapped_grounds`]).
    Graves = 14,
    /// A city core's plaza where a car park was ([`super::mapped_grounds`]): stone slabs in a
    /// warm mid grey, a few planting beds.
    Plaza = 15,
}

/// A paved city district's block with houses standing in it, and the width (m) of the pavement
/// along each of its sides outside it (in [`OrientedRect::corners`] order: side `k` runs from
/// corner `k` to the next), 0 for none: wider on the main streets along the district's edges
/// than on its lanes ([`super::street_detail::gap_sidewalk_m`]). The shell lays them from
/// [`super::street_detail::SIDEWALKS_FROM_CE`] (Tony, 2026-12-18: older years by era).
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StreetBlock {
    pub rect: OrientedRect,
    pub sidewalk_m: [f32; 4],
}

/// What is played on a block's courts.
#[derive(Copy, Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CourtLayout {
    Tennis = 0,
    Basketball = 1,
    /// Half a basketball court, its one hoop at the block's start.
    HalfCourt = 2,
    /// One-wall handball, its wall at the block's start.
    Handball = 3,
    /// Two one-wall courts back to back, the wall across the block's middle.
    HandballPair = 4,
    /// Team handball, with two goals.
    TeamHandball = 5,
    /// A swimming pool in its deck ([`DECK_M`]), and one for small children.
    Pool = 6,
    PaddlingPool = 7,
}

/// The colours a court is painted in: inside its lines, and round them.
#[derive(Copy, Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CourtLook {
    Green = 0,
    /// Blue in green, as the US Open's.
    Blue = 1,
    GreenOnRed = 2,
    RedClay = 3,
    /// The crushed green stone American clubs and Central Park call clay.
    GreenClay = 4,
    Grass = 5,
    Asphalt = 6,
    Concrete = 7,
}

/// The courts of one block.
#[derive(Copy, Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Courts {
    pub layout: CourtLayout,
    pub look: CourtLook,
    /// How many there are end to end (at most 7), and side by side (at most 15).
    pub count: [u8; 2],
    /// Whether the map says a fence stands round them.
    pub fenced: bool,
}

/// The corner of a ball field's rect that home plate stands in: at the far end of its long axis
/// (local `+x`) or the near, and to the right of it (local `+z`) or the left.
#[derive(Copy, Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct HomePlate {
    pub far_end: bool,
    pub right: bool,
}

/// The direction of a cricket pitch: 1/256 of a half turn from its ground's first axis (local
/// `+x`) toward its second (`+z`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Wicket(pub u8);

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

/// A lot's painted ground: its rect, the surface inside it, and a band of lawn (m) along its
/// edge, a verge or the field's surround, and what is marked out on it.
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CivicGround {
    pub rect: OrientedRect,
    pub surface: Surface,
    pub verge_m: f64,
    pub marks: Option<Marks>,
}

/// A building form (Task 12's kit forms).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct FormId(pub u16);
/// A building material (Task 12's kit materials).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct MaterialId(pub u16);

pub const FORM_COURTYARD_HOUSE: FormId = FormId(0);
pub const FORM_HOUSE: FormId = FormId(1);
pub const FORM_SHELTER: FormId = FormId(2);
/// A solid platform in shrinking tiers, flat on top: a ziggurat, a temple platform, a stepped
/// pyramid or a platform mound.
pub const FORM_STEPPED: FormId = FormId(3);
/// A raised mound of mud brick behind a battered baked-brick revetment, flat on top: a
/// Harappan city's citadel ([`super::city::harappan`]), the buildings on it seated on its top.
pub const FORM_MOUND: FormId = FormId(4);
/// A stone sphere resting on the ground, as wide as it is tall: the Diquís spheres
/// ([`Style::Spheres`]).
pub const FORM_SPHERE: FormId = FormId(5);
/// A stretch of palisade: a wall of upright posts sharpened at the top, as long as its
/// footprint, round a stockaded town ([`Style::Stockade`]).
pub const FORM_PALISADE: FormId = FormId(6);
pub const MATERIAL_BAKED_BRICK: MaterialId = MaterialId(0);
pub const MATERIAL_MUD_BRICK: MaterialId = MaterialId(1);
pub const MATERIAL_REED: MaterialId = MaterialId(2);
/// A carved stone monument's stone (the Diquís spheres' granodiorite), or a present-day town's
/// concrete and glass ([`Style::Metro`]'s towers and flats); a kit without one draws it as its
/// baked brick.
pub const MATERIAL_MONUMENT: MaterialId = MaterialId(3);
/// Pale dressed stone: the limestone, granite and pale terracotta of a tower from before glass
/// curtain walls ([`super::city::skyline::CURTAIN_WALL_FROM_CE`]; Tony, 2026-12-17: "pale
/// limestone instead of brick for early stone towers like the Royal York"); a kit without one
/// draws it as its baked brick.
pub const MATERIAL_STONE: MaterialId = MaterialId(4);

/// A rectangle turned `yaw` radians (counter-clockwise seen from above, from `+x` towards
/// `−z`) about its centre.
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct OrientedRect {
    pub centre: [f64; 2],
    pub half: [f64; 2],
    pub yaw: f64,
}

impl OrientedRect {
    /// The point `(x, z)` in the rectangle's own axes.
    pub fn to_local(&self, x: f64, z: f64) -> [f64; 2] {
        let (dx, dz) = (x - self.centre[0], z - self.centre[1]);
        let (s, c) = self.yaw.sin_cos();
        [dx * c - dz * s, dx * s + dz * c]
    }

    /// Whether `(x, z)` lies within `margin` of the rectangle.
    pub fn contains(&self, x: f64, z: f64, margin: f64) -> bool {
        let [u, v] = self.to_local(x, z);
        u.abs() <= self.half[0] + margin && v.abs() <= self.half[1] + margin
    }

    /// Its four corners.
    pub fn corners(&self) -> [[f64; 2]; 4] {
        let (s, c) = self.yaw.sin_cos();
        [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|[a, b]| {
            let (u, v) = (a * self.half[0], b * self.half[1]);
            [
                self.centre[0] + u * c + v * s,
                self.centre[1] - u * s + v * c,
            ]
        })
    }
}

#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Building {
    pub footprint: OrientedRect,
    pub height_m: f32,
    pub form: FormId,
    pub material: MaterialId,
}

/// A path: a polyline (site-local metres) with a width.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Path {
    pub points: Vec<[f64; 2]>,
    pub width_m: f64,
}

/// A field round a farming site.
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FieldPatch {
    /// Zero on candidate plots. A fitted farm has a lane along its long axis.
    pub lane_m: f64,
    /// The crop strips' pitch; zero on a field track (a lane alone, out from
    /// the village into the painted fields).
    pub strip_m: f64,
    pub area: OrientedRect,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Layout {
    pub buildings: Vec<Building>,
    /// For each building, the centre of the tallest piece of the one it is a piece of: its own
    /// where it stands alone. Pieces of one building look alike. Empty where every building
    /// stands alone.
    pub wholes: Vec<[f64; 2]>,
    pub paths: Vec<Path>,
    pub fields: Vec<FieldPatch>,
    /// Where its boats moor, for a village or town at water ([`super::sites::add_landing`]).
    pub landing: Option<Landing>,
    /// A city district's middle band ([`super::city::fabric`]): one box per street block over its
    /// houses, drawn in their place where they are too far to draw one by one.
    pub masses: Vec<Building>,
    /// Its playgrounds' parks ([`super::city::playgrounds`]): a city district's, or a suburb's.
    pub playgrounds: Vec<Playground>,
    /// Its civic lots' painted grounds ([`CivicGround`]): a suburb's car parks,
    /// forecourts and playing fields.
    pub grounds: Vec<CivicGround>,
    /// A suburb's driveways and patios ([`HardStanding`]), beside its detached houses.
    pub hard_standing: Vec<HardStanding>,
    /// A paved city district's blocks with houses and the pavements round them
    /// ([`StreetBlock`]).
    pub street_blocks: Vec<StreetBlock>,
}

/// A pad of poured concrete beside a detached house: its driveway out to the street, or its
/// patio behind. The ground paint once laid hard standing as noise patches anywhere on a
/// suburb's lawn, houses or none, which read from the air as pale stains (Katy, 1991 renders,
/// 2026-12-17); each pad now belongs to a house.
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct HardStanding {
    /// Its house's footprint centre (site-local): the pad is laid only where its house stands.
    pub house: [f64; 2],
    pub rect: OrientedRect,
}

/// A settlement's landing (site-local): the shore point where water a boat can lie in begins,
/// the unit direction out over the water, and whether that water stands (the sea or a lake) or
/// flows (a river).
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Landing {
    pub at: [f64; 2],
    pub out: [f64; 2],
    pub standing: bool,
}

/// Depth above terrain (m) counted as drawn water by settlement placement and level courts.
pub(super) const WET_M: f32 = 0.05;

/// Whether region-local `(x, z)` lies under drawn water, and the water's level there.
pub fn drawn_water(grid: &crate::region::grid::RegionGrid, x: f64, z: f64) -> Option<f32> {
    let level = crate::terrain::blended_surface_m(grid, x, z);
    (level > crate::terrain::blended_height_m(grid, x, z) + WET_M).then_some(level)
}

/// The great-circle distance (m) between unit vectors.
pub fn angle_m(a: bevy_math::DVec3, b: bevy_math::DVec3) -> f64 {
    2.0 * (0.5 * (a - b).length()).min(1.0).asin() * crate::region::frame::EARTH_RADIUS_M
}

/// The distance from `p` to the segment `ab`.
pub(crate) fn segment_distance(a: [f64; 2], b: [f64; 2], p: [f64; 2]) -> f64 {
    let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
    let len2 = dx * dx + dz * dz;
    let t = if len2 > 0.0 {
        (((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p[0] - a[0] - t * dx).hypot(p[1] - a[1] - t * dz)
}

/// Number of footprint cells per side of a city district.
pub const DISTRICT_CELLS: u32 = 5;

/// Whether `p` (in a district site's frame) lies on its half-open square of cells.
pub fn on_square(turn: f32, cell_m: f32, p: [f64; 2]) -> bool {
    let (s, c) = f64::from(turn).sin_cos();
    let [u, v] = [p[0] * c - p[1] * s, p[0] * s + p[1] * c];
    let half = f64::from(cell_m) * f64::from(DISTRICT_CELLS) / 2.0;
    (-half..half).contains(&u) && (-half..half).contains(&v)
}

/// Block statistics for the period when this part of a city was developed.
#[derive(Copy, Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct BlockSurvey {
    pub hectares: f32,
    pub grid_percent: u8,
}

/// How a block's houses stand.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Fill {
    /// In rows along the block's sides, wall to wall, the yards behind them open.
    Rows,
    /// Plots filling the whole block.
    Packed,
}

/// A style's city grain: its blocks, streets and houses.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Grain {
    /// A block's length along the city's east and its depth (m, before the district's span
    /// spreads them evenly).
    pub block_m: [f64; 2],
    pub street_m: f64,
    /// The main streets along the district's edges.
    pub main_m: f64,
    /// A house's frontage on its street and its depth (m).
    pub house_m: [f64; 2],
    pub fill: Fill,
    /// The most a block turns off the grid (radians), and its row's cross lanes shift along it
    /// (m): the crooked lanes.
    pub block_turn: f64,
    pub block_shift_m: f64,
    pub height_m: [f32; 2],
    pub form: FormId,
    pub material: MaterialId,
    /// Whether the core's houses rise above the edge's (`CORE_RISE`).
    pub rises: bool,
}

/// One city's baked modern footprint.
#[derive(Clone, Debug, PartialEq)]
pub struct ModernCity {
    pub name: String,
    /// Its recorded, regional or metro anchor, as `[lat, lon]` (degrees).
    pub at: [f64; 2],
    pub cell_m: f64,
    pub half: u32,
    /// Each cell's coreness, row by row (`j × 2 half + i`, `j` south, `i` east): 0 unbuilt.
    pub cells: Vec<u8>,
}

/// Centre (m) of grid cell `(i, j)` in a footprint grid of half-width `half`.
pub(in crate::settlement) fn cell_centre(cell_m: f64, half: u32, i: u32, j: u32) -> (f64, f64) {
    (
        (f64::from(i) - f64::from(half) + 0.5) * cell_m,
        (f64::from(j) - f64::from(half) + 0.5) * cell_m,
    )
}

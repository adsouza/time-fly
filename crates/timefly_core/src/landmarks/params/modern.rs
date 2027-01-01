//! Modern landmarks drawn from their own measurements: towers in setbacks, lattice towers,
//! shell roofs, parks, stadiums, a radio telescope, open pits and the landmarks whose stages
//! differ by a few switches.
use crate::landmarks::park_trees::TreeMap;
use crate::landmarks::{lighthouses, stadiums};
use serde::Deserialize;

fn yes() -> bool {
    true
}

/// A building in setbacks, or a site of several (`setback_tower`).
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SetbackTower {
    /// Each `[x0, x1, z0, z1, y0, y1]`, and a hipped roof's height as a seventh.
    #[serde(default)]
    pub tiers: Vec<Vec<f32>>,
    #[serde(default)]
    pub facade: Option<Cladding>,
    /// The window bays' spacing; none, no windows.
    #[serde(default)]
    pub bay_m: Option<f32>,
    /// The floors' height, for punched windows.
    #[serde(default)]
    pub floor_m: Option<f32>,
    /// Each `[x, z, y0, y1, r0, r1]`.
    #[serde(default)]
    pub spires: Vec<[f32; 6]>,
    /// Glass towers, each `[x, z, y0, y1, side0, side1, deg0, deg1]`.
    #[serde(default)]
    pub twists: Vec<[f32; 8]>,
    /// Memorial pools, each `[x, z, side, void]`.
    #[serde(default)]
    pub pools: Vec<[f32; 4]>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Cladding {
    Limestone,
    RedBrick,
    Aluminium,
    Rubble,
    Hoarding,
}

/// A wrought-iron lattice tower (the Eiffel Tower, Tokyo Tower, Blackpool's).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LatticeTower {
    /// The outline's half-width by height, `[y, half]` rising.
    pub outer_m: Vec<[f32; 2]>,
    /// The legs' depth by height, `[y, depth]` rising.
    pub leg_m: Vec<[f32; 2]>,
    pub braced_from_m: f32,
    /// Each floor `[height, half-width, depth, frieze]`.
    pub floors_m: Vec<[f32; 4]>,
    /// The arches under the first floor `[spring, crown]` (none or one).
    #[serde(default)]
    pub arch_m: Vec<[f32; 2]>,
    pub top_m: f32,
    /// What rises over the top, each `[base, top, radius]`.
    #[serde(default)]
    pub masts_m: Vec<[f32; 3]>,
    /// The third floor's cabin `[floor, height, half-width]` (none or one).
    #[serde(default)]
    pub cabin_m: Vec<[f32; 3]>,
    /// How high it stands while being built.
    #[serde(default)]
    pub built_m: Option<f32>,
    #[serde(default)]
    pub staging: bool,
    pub paint: LatticePaint,
    #[serde(default)]
    pub aviation_bands: Option<u8>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LatticePaint {
    AviationOrange,
    VenetianRed,
    OchreBrown,
    GradedYellow,
    YellowBrown,
    RedBrown,
    EiffelBrown,
    GoldenBrown,
}

/// The Sydney Opera House and the fort and tram depot before it (`shell_house`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ShellHouse {
    #[serde(default)]
    pub site: ShellSite,
    pub podium_m: Vec<[f32; 2]>,
    /// Bennelong Point's outline.
    #[serde(default)]
    pub point_m: Option<Vec<[f32; 2]>>,
    pub podium_height_m: f32,
    pub sphere_radius_m: f32,
    pub halls: Vec<ShellHall>,
    pub shells: Vec<Shell>,
    /// The fort or depot `[x, z]` and its `[length, width]`.
    #[serde(default)]
    pub old_at_m: Option<[f32; 2]>,
    #[serde(default)]
    pub old_size_m: Option<[f32; 2]>,
    /// The shares of the podium and of the roofs built (0 to 1).
    #[serde(default)]
    pub podium_built: Option<f32>,
    #[serde(default)]
    pub shells_built: Option<f32>,
    #[serde(default = "yes")]
    pub glass: bool,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ShellSite {
    #[default]
    House,
    Fort,
    Depot,
}

/// A hall's axis.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ShellHall {
    pub at_m: [f32; 2],
    pub yaw_deg: f32,
}

/// One pair of shell halves over a hall.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Shell {
    pub hall: u32,
    pub ridge_m: [f32; 2],
    pub heights_m: [f32; 2],
    pub pedestal_m: [f32; 2],
    #[serde(default)]
    pub mouth: Mouth,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Mouth {
    #[default]
    Glass,
    Louvre,
}

/// A city park (Central Park, Hyde Park).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Park {
    pub half_m: [f32; 2],
    #[serde(default)]
    pub seed: u32,
    /// Where its trees stand.
    #[serde(default)]
    pub trees: Option<TreeMap>,
    #[serde(default)]
    pub waters: Vec<[f32; 6]>,
    #[serde(default)]
    pub lawns: Vec<[f32; 4]>,
    #[serde(default)]
    pub water_outlines: Vec<Outline>,
    #[serde(default)]
    pub lawn_outlines: Vec<Outline>,
}

/// A surveyed outline in a park.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Outline {
    #[serde(default)]
    pub name: Option<String>,
    pub ring: Vec<[f32; 2]>,
    /// A stone rim round a pond.
    #[serde(default)]
    pub rim: bool,
    /// How deep (m) a water is dug that the nymph can dive into ([`crate::landmarks::pools`]);
    /// without it the water is only drawn.
    #[serde(default)]
    pub depth_m: Option<f64>,
    /// What a dug water's shore is made of.
    #[serde(default)]
    pub banks: Banks,
    /// The islands in a dug water: their shores, as `ring`.
    #[serde(default)]
    pub islands: Vec<Vec<[f32; 2]>>,
}

impl Outline {
    /// Whether `at` is in the water, and not on an island in it.
    pub fn wet(&self, at: [f32; 2]) -> bool {
        within(&self.ring, at) && !self.islands.iter().any(|island| within(island, at))
    }
}

/// Whether a point lies in a ring of points.
fn within(ring: &[[f32; 2]], [x, z]: [f32; 2]) -> bool {
    (0..ring.len()).fold(false, |inside, i| {
        let ([ax, az], [bx, bz]) = (ring[i], ring[(i + 1) % ring.len()]);
        let crosses = (az > z) != (bz > z) && x < ax + (bx - ax) * (z - az) / (bz - az);
        inside != crosses
    })
}

/// The shore of a park's dug water ([`crate::landmarks::pools`]).
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Banks {
    /// Rocks side by side, where turtles sun themselves.
    #[default]
    Rocks,
    /// A low bank of trodden earth, which animals walk down into the water.
    Earth,
    /// A stone edge.
    Quay,
}

/// The lattice (m) a light's drawn ground is sampled on.
pub const LIGHTHOUSE_GROUND_STEP_M: f32 = 10.0;

/// A coastal light, from the survey of lights ([`lighthouses::entry`]).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Lighthouse {
    pub style: lighthouses::Style,
    pub era: lighthouses::Era,
    /// How many towers show a light, or lanterns on a ship.
    pub lights: u8,
    /// How far its light is seen (nautical miles).
    #[serde(default)]
    pub range_nmi: Option<f32>,
    /// The lantern's height above the sea (m), not above the ground.
    #[serde(default)]
    pub lantern_m: Option<f32>,
    #[serde(default)]
    pub seed: u32,
}

/// A stadium, from the stadium table ([`stadiums::entry`]) or a landmark stage.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Stadium {
    /// The venue's id, for its surveyed plan.
    #[serde(default)]
    pub venue: String,
    pub style: stadiums::Style,
    pub state: StadiumState,
    pub length_m: f32,
    pub width_m: f32,
    #[serde(default)]
    pub seed: u32,
    #[serde(default)]
    pub capacity: Option<u32>,
    /// The ground as first built, before a remodelling.
    #[serde(default)]
    pub original: bool,
    /// A surveyed dome's overall height.
    #[serde(default)]
    pub height_m: Option<f32>,
    /// The superellipse power that fits a dome's outline to the mapped area.
    #[serde(default)]
    pub outline_power: Option<f32>,
    /// How far (degrees, clockwise from above) a ballpark's centre field lies round from the
    /// length axis.
    #[serde(default)]
    pub field_turn_deg: Option<f32>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StadiumState {
    Standing,
    Ruined,
    /// Pulled down (the stage the region leaves out).
    Gone,
}

/// A radio telescope's dish hung in a karst sinkhole (Arecibo).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Reflector {
    pub radius_m: f32,
    pub sag_m: f32,
    pub focus_m: f32,
    pub towers: u32,
    #[serde(default)]
    pub collapsed: bool,
    #[serde(default)]
    pub gregorian: bool,
    /// The karst sinkhole the core grades the ground into: `[radius, rim, natural floor, dug
    /// floor]` (m).
    #[serde(default)]
    pub karst_basin_m: Option<[f32; 4]>,
    pub tower_sites_m: Vec<[f32; 2]>,
}

/// An open-pit mine.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct OpenPit {
    /// Half-length, half-width and surveyed depth.
    pub pit_m: [f32; 3],
    #[serde(default)]
    pub rock: Option<PitRock>,
    #[serde(default)]
    pub excavator: bool,
    /// Surveyed radii of the worked benches.
    #[serde(default)]
    pub work_radii: Option<Vec<f32>>,
    /// An old pit whose walls fall in one sweep, with no benches: round, so its half-length and
    /// half-width are the same.
    #[serde(default)]
    pub sheer: Option<SheerPit>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PitRock {
    Copper,
    Lignite,
}

/// How far an old pit without benches has come.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SheerPit {
    pub works: PitWorks,
    /// How far (m) below the rim water stands in it.
    #[serde(default)]
    pub water_m: Option<f32>,
}

/// What stands round and in an old pit, and the rock it is dug in.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PitWorks {
    /// Falun: windlasses on the rim, and fires set against the rock.
    Windlasses,
    /// Falun since the slide of 1687: ledges and galleries in the wall, and a stair down it.
    Slide,
    /// Kimberley: ropeways for the blue ground, and the headgears of the shafts beside the pit.
    Headgears,
    /// Kimberley with its works gone.
    Idle,
    /// Kimberley's platform for visitors.
    Platform,
}

/// The Place de l'Étoile.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Etoile {
    pub avenues: bool,
    pub tomb: bool,
}

/// The Chrysler Building, rising or completed.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Chrysler {
    pub completed: bool,
}

/// A great Buddha in its hall (Nara, Kamakura).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Daibutsu {
    pub hall_width_m: f32,
    #[serde(default)]
    pub nara: bool,
    #[serde(default)]
    pub damaged: bool,
}

/// The Ponte Vecchio.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PonteVecchio {
    #[serde(default)]
    pub timber: bool,
    #[serde(default)]
    pub corridor: bool,
}

/// The Guggenheim in New York.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GuggenheimNy {
    pub annex_m: f32,
    #[serde(default)]
    pub lobby: bool,
}

/// The lattice (m) an oil rig's drawn ground is sampled on.
pub const OIL_RIG_GROUND_STEP_M: f32 = 10.0;

fn default_rig_size() -> u8 {
    2
}

/// Archetype for a generic onshore or offshore oil & gas rig.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum OilRigStyle {
    WoodenDerrick,
    Pumpjack,
    LandRig,
    OffshorePier,
    OffshoreJacket,
    OffshoreGravityBase,
    OffshoreFloating,
}

impl OilRigStyle {
    /// Whether this rig stands over water (`GroundKind::Fixed` at sea level).
    pub fn offshore(self) -> bool {
        matches!(
            self,
            Self::OffshorePier
                | Self::OffshoreJacket
                | Self::OffshoreGravityBase
                | Self::OffshoreFloating
        )
    }
}

/// Typed parameters for a generic oil rig (`oil_rig`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct OilRig {
    pub style: OilRigStyle,
    #[serde(default = "default_rig_size")]
    pub size: u8,
    #[serde(default)]
    pub water_m: Option<f32>,
    #[serde(default)]
    pub flare: bool,
    #[serde(default)]
    pub seed: u32,
}

/// What a generic power plant is built as. The baked table numbers them in this order.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum PowerPlantStyle {
    /// A brick hall with chimneys, as they were built before the Second World War.
    Brick,
    /// Coal: a turbine hall, tall boiler houses, filters, chimneys and the coal yard.
    Coal,
    /// Oil or gas under boilers: the same, lower, with tanks for the coal.
    Steam,
    /// Gas turbines whose exhaust makes steam for another.
    CombinedCycle,
    /// A row of gas turbines or engines by themselves.
    GasTurbine,
    /// Reactors under round domes.
    Nuclear,
    Geothermal,
    /// Wood, straw or the town's rubbish.
    Biomass,
    /// The powerhouse of a dam or a river.
    Hydro,
    /// Reactors in tall square buildings: those that boil their water, or are cooled by gas.
    Boxed,
}

impl PowerPlantStyle {
    pub const ALL: [Self; 10] = [
        Self::Brick,
        Self::Coal,
        Self::Steam,
        Self::CombinedCycle,
        Self::GasTurbine,
        Self::Nuclear,
        Self::Geothermal,
        Self::Biomass,
        Self::Hydro,
        Self::Boxed,
    ];
}

/// Typed parameters for a generic power plant (`power_plant`), in metres from the footprint's
/// middle along and across its axes.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PowerPlant {
    pub style: PowerPlantStyle,
    /// The middle of the works, and their length and width.
    pub at_m: [f32; 2],
    pub works_m: [f32; 2],
    /// Its capacity, and how many boilers, reactors or turbines share it.
    pub mw: f32,
    pub units: u8,
    /// How many low cooling cells with fans stand beside it.
    #[serde(default)]
    pub cells: u8,
    /// Its great cooling towers: where each stands and how wide its foot is.
    #[serde(default)]
    pub towers_m: Vec<[f32; 3]>,
    #[serde(default)]
    pub seed: u32,
}

impl PowerPlant {
    /// How high the cooling tower whose foot is `across` metres wide stands.
    pub fn tower_height_m(across: f32) -> f32 {
        (1.25 * across).clamp(45., 190.)
    }
}

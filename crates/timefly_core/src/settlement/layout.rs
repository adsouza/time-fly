//! A site's layout (D7): a street or path skeleton, building footprints along it and field
//! patches round it. A pure function of the site (its seed, tier, kit and building count), in
//! the site's own tangent frame (metres east `x` and south `z` of its centre), so overlapping
//! regions agree on every footprint. It reads no ground (ruling R18): the shell seats each
//! building on the drawn ground.
//!
//! - **Towns, market towns and cities:** a street grid near the cardinal directions (as the
//!   Harappan towns' were), blocks of four house plots, each plot on a street; a spur path
//!   joins each house to its street.
//! - **Villages and hamlets:** rows of plots along lanes, looser and turned further.
//! - **The ground:** a site whose [`Setting`](super::Setting) has an axis turns its grid to it
//!   (give or take [`AXIS_JITTER`]) and stretches it that way. Plots are taken by that stretched
//!   distance scaled by two slow waves round the centre, so outlines are ragged, not round, and
//!   each street runs only as far as its plots and the spine across it.
//! - **Styles** ([`Style`]): packed terraces two houses deep (the early Near East, pueblos),
//!   long houses all turned the same way in rows (Linear Pottery and after), and houses in
//!   rings round an open centre ([`ring`]: Trypillia, Bantu, Amazonian, early Chinese).
//!   Tell towns keep the grid but turn each block a little its own way and leave some plots
//!   open, a large temple in the central block. The planned towns hold their grid near the
//!   cardinal directions whatever the ground: long Greek blocks round an agora, square Roman
//!   blocks round a forum, and Chinese wards on broad streets with a palace compound in the
//!   block north of the centre. Plaza towns (Mesoamerica, the Andes, the Mississippian towns)
//!   leave the central block open with a stepped pyramid or mound north of it, lower
//!   platforms on its sides in a larger town, among house lots with yards. Medieval villages
//!   line one street or face a green ([`medieval_village`]); medieval towns are burgage plots
//!   on their streets round a market place and church; medinas pack courtyard houses round
//!   the great mosque. Colonial towns lay lots with detached houses on the compass round a
//!   square with its church or courthouse; modern towns pack blocks of several storeys wall
//!   to wall along wide streets. Diquís villages are rings with stone spheres in a line
//!   across the plaza ([`SPHERE_DIAMETER_M`]); Tairona towns are rows of round houses along the
//!   slope (the shell sets each on its own stone terrace). A landmark takes the place of one house, only in a town of at
//!   least `LANDMARK_MIN_BUILDINGS` buildings.
//! - **Chosen cities** ([`super::city::harappan`]): a citadel mound to the west with the great
//!   buildings on it, and a lower town of superblocks split by uneven lanes into houses of
//!   every size, wall to wall (the Harappan cities, the only ones in the table so far).
//! - **Camps:** shelters round a hearth, in a ring, a crescent or a loose cluster by the seed,
//!   joined to the hearth by paths.
//!
//! Each plot holds at most one building, smaller than the plot, so footprints never overlap;
//! every street reaches a spine that crosses all the others, so the paths form one network.

use super::sites::seed_unit_at;
use super::{Site, Style, Tier};
use crate::geo::{geo_to_latlon, render_to_geo};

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
    pub playgrounds: Vec<super::city::Playground>,
    /// Its civic lots' painted grounds ([`super::city::CivicGround`]): a suburb's car parks,
    /// forecourts and playing fields.
    pub grounds: Vec<super::city::CivicGround>,
    /// A suburb's driveways and patios ([`HardStanding`]), beside its detached houses.
    pub hard_standing: Vec<HardStanding>,
    /// A paved city district's blocks with houses and the pavements round them
    /// ([`super::city::StreetBlock`]).
    pub street_blocks: Vec<super::city::StreetBlock>,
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

/// The layout's seed streams.
const STREAM_YAW: u32 = 10;
const STREAM_PLOT: u32 = 11;
const STREAM_FIELDS: u32 = 12;
const STREAM_OUTLINE: u32 = 13;
pub(super) const STREAM_CAMP: u32 = 14;
const STREAM_EMPTY: u32 = 15;
const STREAM_BLOCK: u32 = 16;
const STREAM_PALISADE: u32 = 17;
const STREAM_MAIN_STREET: u32 = 18;

/// A stockade's palisade: its stretches' length, thickness and height (m), how far outside the
/// houses' corners it runs (m), and its gates (gaps of one stretch, evenly round it). The
/// Iroquoian palisades stood 4 to 6 m, of one to three rows of posts (Snow 1994; Garoga's
/// postmolds, Funk & Kuhn 2003).
const PALISADE_STRETCH_M: f64 = 6.0;
const PALISADE_THICK_M: f64 = 0.5;
const PALISADE_HEIGHT_M: f32 = 4.5;
const PALISADE_CLEAR_M: f64 = 8.0;
const PALISADE_GATES: usize = 2;
/// A stockade's longhouse turns up to this much (radians) off its row.
const STOCKADE_HOUSE_TURN: f64 = 0.09;

/// A plaza's pyramid's height (m), in a village and in a town, and the side platforms' height.
const PLAZA_PYRAMID_M: [f32; 2] = [6.0, 20.0];
const PLAZA_SIDE_M: f32 = 7.0;
/// A medieval cottage's frontage and depth (m, each ±15% by the seed) and its ridge height.
const COTTAGE_M: [f64; 2] = [8.0, 11.0];
const COTTAGE_HEIGHT_M: [f32; 2] = [5.0, 7.0];
/// A medieval village's frontage per house along its street or lane, the street's width, and
/// the houses' setback from it (m).
const VILLAGE_FRONTAGE_M: f64 = 14.0;
const VILLAGE_STREET_M: f64 = 4.0;
const VILLAGE_SETBACK_M: f64 = 3.0;
/// The most houses a street village has (more take a green).
const STREET_VILLAGE_MAX: usize = 30;
/// A green's length to width, and its least half-length (m).
const GREEN_RATIO: f64 = 2.5;
const GREEN_MIN_M: f64 = 40.0;
/// The most houses round a green (a green about 150 m long); the rest line the road through,
/// beyond the green's ends.
const GREEN_MAX_HOUSES: usize = 24;
/// A market town's church: length, width and ridge height (m).
const MARKET_CHURCH_M: [f64; 3] = [30.0, 12.0, 16.0];
/// The fewest buildings a site needs before platforms close its plaza's sides.
const PLAZA_SIDES_MIN_BUILDINGS: usize = 80;
/// The fewest buildings a town needs before its central block holds a landmark.
const LANDMARK_MIN_BUILDINGS: usize = 20;

/// A crescent camp's arc (degrees), open on the rest of the turn.
const CAMP_ARC_DEG: f64 = 200.0;
/// The least spacing (m) between neighbouring shelters in a crescent or cluster camp.
const CAMP_SPACING_M: f64 = 8.0;

/// A ring village's houses (m, before a ±10 % jitter): length across the ring and width along
/// it.
const RING_HOUSE_M: [f64; 2] = [11.0, 7.0];
/// The gap (m) between neighbouring houses' inner ends, and between rings.
const RING_GAP_M: f64 = 3.0;
const RING_LANE_M: f64 = 3.0;
/// The open centre's radius (m) before it grows with the root of the house count.
const RING_CENTRE_M: f64 = 18.0;
const RING_HEIGHT_M: [f32; 2] = [3.5, 5.5];

/// A Diquís sphere's diameter (m): from under a metre to the largest known, 2.57 m (Lothrop
/// 1963; Quilter & Hoopes 2003).
pub const SPHERE_DIAMETER_M: [f64; 2] = [0.8, 2.5];
/// The fewest buildings a Diquís village needs before spheres stand in its plaza, and how many
/// buildings each sphere comes with (they take the place of houses), up to [`SPHERES_MAX`].
const SPHERES_MIN_BUILDINGS: usize = 8;
const BUILDINGS_PER_SPHERE: usize = 8;
const SPHERES_MAX: usize = 6;
/// The spacing (m) of the spheres along their line, centre to centre.
const SPHERE_SPACING_M: f64 = 4.0;

/// The most a lined-up site turns off its setting's axis (radians).
const AXIS_JITTER: f64 = 0.1;
/// The depth of each wave in a site's outline (a share of its radius).
const LOBE_DEPTH: f64 = 0.12;

/// How a tier lays out its plots.
struct Grid {
    /// Plot sides (m): along the lanes (u) and across them (v).
    plot_m: [f64; 2],
    /// Streets every this many plots (2: every plot on a street).
    plots_per_block: usize,
    street_m: f64,
    /// Largest turn from the cardinal directions (radians).
    max_yaw: f64,
    /// A turn every site of the style shares, give or take its second value (radians),
    /// ignoring the setting.
    fixed_yaw: Option<(f64, f64)>,
    /// Building size as a share of the plot, along u and across: `[lo, hi]`.
    fill: [f64; 2],
    fill_v: [f64; 2],
    height_m: [f32; 2],
    form: FormId,
    material: MaterialId,
    /// Lanes along one axis only (villages).
    rows_only: bool,
    /// The cross street runs in the gap between blocks, not through the middle of one
    /// (where buildings fill their plots).
    cross_in_gap: bool,
    /// What a town puts in its central block instead of houses.
    centre: Centre,
    /// The most each block's buildings turn off the grid (radians), all the block's alike.
    block_turn: f64,
    /// The share of plots left open (yards, gardens, waste ground).
    empty_share: f64,
    /// Kept near the cardinal directions and unstretched, whatever the ground.
    cardinal: bool,
}

/// What a town's central block holds.
#[derive(Copy, Clone, PartialEq)]
enum Centre {
    /// Houses, like any other block.
    Houses,
    /// One large temple (a tell town's).
    Temple,
    /// An open square with a basilica along one side (a Roman forum).
    Forum,
    /// An open square with a stoa along one side (a Greek agora).
    Agora,
    /// A walled palace compound in the block north of the centre (a Chinese capital's).
    Palace,
    /// An open plaza in the central block, a stepped pyramid or platform mound facing it from
    /// the north, and in a larger town lower platforms on its east and west (Mesoamerica, the
    /// Andes, the Mississippian towns).
    Plaza,
    /// A market place opening off the main street, the church at its head (a medieval
    /// market town's).
    Market,
    /// The congregational mosque round its courtyard in the central block (a medina's).
    Mosque,
    /// An open square in the central block, the church or courthouse in its middle (a
    /// colonial town's).
    Square,
}

/// A town grid of `form`, before a style's other changes. The form is every style's own to name:
/// the Harappan courtyard house was the default here, and each style that forgot to change it
/// built Harappan towns (seven regions, 2026-12-16; Tony, 2026-12-28: "Why do they keep turning
/// up everywhere!?").
fn town_grid(form: FormId) -> Grid {
    Grid {
        plot_m: [18.0, 18.0],
        plots_per_block: 2,
        street_m: 6.0,
        max_yaw: 8f64.to_radians(),
        fixed_yaw: None,
        fill: [0.6, 0.85],
        fill_v: [0.6, 0.85],
        height_m: [4.0, 7.0],
        form,
        material: MATERIAL_BAKED_BRICK,
        rows_only: false,
        cross_in_gap: false,
        centre: Centre::Houses,
        block_turn: 0.0,
        empty_share: 0.0,
        cardinal: false,
    }
}

/// A village grid's defaults.
fn village_grid() -> Grid {
    Grid {
        plot_m: [22.0, 22.0],
        plots_per_block: 2,
        street_m: 3.0,
        max_yaw: 25f64.to_radians(),
        fixed_yaw: None,
        fill: [0.4, 0.6],
        fill_v: [0.4, 0.6],
        height_m: [2.5, 4.0],
        form: FORM_HOUSE,
        material: MATERIAL_MUD_BRICK,
        rows_only: true,
        cross_in_gap: false,
        centre: Centre::Houses,
        block_turn: 0.0,
        empty_share: 0.0,
        cardinal: false,
    }
}

/// The villages of houses alone, whatever the tier: packed huts, the longhouse villages and
/// their stockaded towns.
fn house_village_grid(style: Style) -> Grid {
    match style {
        Style::Packed => Grid {
            plot_m: [6.5, 6.5],
            street_m: 2.0,
            fill: [0.9, 1.0],
            fill_v: [0.9, 1.0],
            height_m: [2.5, 4.0],
            cross_in_gap: true,
            ..village_grid()
        },
        // Fewer, longer houses than the open longhouse villages, each turned a little its own
        // way, on a rise above the fields (Garoga: nine or more longhouses of 20 to 60 m in
        // 1.8 ha; Snow 1994, Funk & Kuhn 2003).
        Style::Stockade => Grid {
            plot_m: [48.0, 15.0],
            street_m: 5.0,
            max_yaw: 25f64.to_radians(),
            fill: [0.45, 0.95],
            fill_v: [0.42, 0.48],
            height_m: [5.5, 7.0],
            form: FORM_SHELTER,
            material: MATERIAL_REED,
            cross_in_gap: true,
            block_turn: 0.18,
            empty_share: 0.12,
            ..village_grid()
        },
        Style::Longhouses => Grid {
            plot_m: [34.0, 12.0],
            street_m: 4.0,
            max_yaw: 0.0,
            // North-west to south-east, as the Linear Pottery houses mostly ran.
            fixed_yaw: Some((0.75 * std::f64::consts::PI, 0.3)),
            fill: [0.5, 0.85],
            fill_v: [0.42, 0.5],
            height_m: [5.0, 7.0],
            form: FORM_SHELTER,
            material: MATERIAL_REED,
            cross_in_gap: true,
            ..village_grid()
        },
        _ => village_grid(),
    }
}

/// A town of today or of the last centuries: its streets are wide and its walls brick.
fn modern_town_grid(style: Style) -> Grid {
    match style {
        // Dense blocks wall to wall along the streets, several storeys, flat roofs.
        Style::Modern => Grid {
            plot_m: [10.0, 20.0],
            street_m: 12.0,
            max_yaw: 10f64.to_radians(),
            fill: [0.96, 1.0],
            fill_v: [0.6, 0.8],
            height_m: [10.0, 20.0],
            material: MATERIAL_BAKED_BRICK,
            ..town_grid(FORM_HOUSE)
        },
        // The present-day town on wide lots: its zones (centre, suburbs) are worked out
        // plot by plot ([`metro_zone`]); these are its suburbs'.
        _ => Grid {
            plot_m: [12.0, 20.0],
            street_m: 12.0,
            max_yaw: 10f64.to_radians(),
            fill: [0.55, 0.7],
            fill_v: [0.38, 0.48],
            height_m: [6.0, 8.5],
            material: MATERIAL_BAKED_BRICK,
            ..town_grid(FORM_HOUSE)
        },
    }
}

fn grid_for(site: &Site) -> Grid {
    let town = matches!(site.tier, Tier::Town | Tier::MarketTown);
    match site.style {
        Style::Packed | Style::Stockade | Style::Longhouses => house_village_grid(site.style),
        // Lanes that wander block by block, yards and waste plots between, and in a town a
        // temple at the core.
        Style::Tell => {
            let base = if town {
                town_grid(FORM_COURTYARD_HOUSE)
            } else {
                village_grid()
            };
            Grid {
                fill: [0.55, 0.78],
                fill_v: [0.55, 0.78],
                material: MATERIAL_MUD_BRICK,
                centre: if town { Centre::Temple } else { Centre::Houses },
                block_turn: 0.12,
                empty_share: 0.12,
                ..base
            }
        }
        // Long blocks of houses back to back on a near-cardinal grid round an agora.
        Style::Hippodamian if town => Grid {
            plot_m: [24.0, 15.0],
            max_yaw: 4f64.to_radians(),
            centre: Centre::Agora,
            cardinal: true,
            ..town_grid(FORM_COURTYARD_HOUSE)
        },
        // Insulae round a forum where the two main streets cross.
        Style::Castrum if town => Grid {
            plot_m: [20.0, 20.0],
            max_yaw: 3f64.to_radians(),
            centre: Centre::Forum,
            cardinal: true,
            ..town_grid(FORM_COURTYARD_HOUSE)
        },
        // Walled wards of courtyard houses, square to the compass, the palace to the north.
        Style::Wards if town => Grid {
            street_m: 7.5,
            max_yaw: 1f64.to_radians(),
            height_m: [3.5, 6.0],
            centre: Centre::Palace,
            cardinal: true,
            ..town_grid(FORM_COURTYARD_HOUSE)
        },
        // House lots with yards round a plaza and its pyramid or mound, loosely aligned.
        Style::Plaza => {
            let base = if town {
                Grid {
                    street_m: 4.0,
                    ..town_grid(FORM_HOUSE)
                }
            } else {
                village_grid()
            };
            Grid {
                fill: [0.35, 0.55],
                fill_v: [0.35, 0.55],
                height_m: [3.0, 5.0],
                material: MATERIAL_MUD_BRICK,
                centre: Centre::Plaza,
                block_turn: 0.1,
                empty_share: 0.12,
                ..base
            }
        }
        // Burgage plots: narrow frontages on the streets, the houses wall to wall along them,
        // long yards behind; a market place off the main street with the church.
        Style::Medieval if town => Grid {
            plot_m: [9.0, 34.0],
            street_m: 6.0,
            max_yaw: 25f64.to_radians(),
            fill: [0.82, 0.96],
            fill_v: [0.3, 0.42],
            height_m: [6.0, 9.0],
            material: MATERIAL_MUD_BRICK,
            rows_only: true,
            cross_in_gap: true,
            centre: Centre::Market,
            ..town_grid(FORM_SHELTER)
        },
        // Courtyard houses wall to wall on narrow lanes that wander block by block, the great
        // mosque at the centre.
        Style::Medina => {
            let base = Grid {
                plot_m: [13.0, 13.0],
                street_m: 2.5,
                fill: [0.9, 1.0],
                fill_v: [0.9, 1.0],
                material: MATERIAL_MUD_BRICK,
                cross_in_gap: true,
                block_turn: 0.12,
                empty_share: 0.03,
                ..village_grid()
            };
            if town {
                Grid {
                    form: FORM_COURTYARD_HOUSE,
                    height_m: [4.0, 7.0],
                    centre: Centre::Mosque,
                    rows_only: false,
                    ..base
                }
            } else {
                base
            }
        }
        // Lots with detached gabled houses set back from wide streets, on the compass, round
        // a square with its church or courthouse.
        Style::Colonial => Grid {
            plot_m: [12.0, 26.0],
            street_m: 8.0,
            max_yaw: 2f64.to_radians(),
            fill: [0.55, 0.75],
            fill_v: [0.3, 0.42],
            height_m: [6.0, 8.5],
            form: FORM_SHELTER,
            material: MATERIAL_MUD_BRICK,
            rows_only: false,
            centre: Centre::Square,
            cardinal: true,
            ..village_grid()
        },
        Style::Modern | Style::Metro if town => modern_town_grid(site.style),
        // Round houses in rows along the slope, each on its terrace (the shell walls it), on
        // stone paths; a town only has more rows (Ciudad Perdida's 169 terraces).
        Style::Terraces => Grid {
            plot_m: [15.0, 15.0],
            street_m: 2.5,
            max_yaw: 30f64.to_radians(),
            fill: [0.5, 0.62],
            fill_v: [0.5, 0.62],
            height_m: [4.0, 6.0],
            form: FORM_HOUSE,
            material: MATERIAL_MUD_BRICK,
            rows_only: true,
            ..village_grid()
        },
        Style::Malagasy => malagasy_grid(site, town),
        Style::Kampong => kampong_grid(town),
        Style::Machi => machi_grid(town),
        // The Harappan town alone.
        Style::Grid if town => town_grid(FORM_COURTYARD_HOUSE),
        Style::Plain | Style::Lagoon if town => plain_town_grid(),
        // Villages of a town's style, and the styles with a layout of their own ([`layout`]).
        Style::Grid
        | Style::Plain
        | Style::Lagoon
        | Style::Hippodamian
        | Style::Castrum
        | Style::Wards
        | Style::Medieval
        | Style::Modern
        | Style::Metro
        | Style::Ring
        | Style::Spheres
        | Style::Homesteads
        | Style::Frontier
        | Style::TempleTown => village_grid(),
    }
}

/// A town where no plan is known ([`Style::Plain`]): houses each on its own plot along lanes.
fn plain_town_grid() -> Grid {
    Grid {
        plot_m: [14.0, 16.0],
        street_m: 5.0,
        fill: [0.5, 0.7],
        fill_v: [0.45, 0.6],
        height_m: [3.5, 6.0],
        rows_only: false,
        cross_in_gap: true,
        block_turn: 0.06,
        empty_share: 0.1,
        ..village_grid()
    }
}

/// Madagascar's grid ([`Style::Malagasy`]): gabled houses each on its own plot, gardens
/// between, along lanes; in the highlands tall houses of two storeys all turned north–south
/// with the door to the west, on the coasts low houses of one storey along the shore or the
/// river.
fn malagasy_grid(site: &Site, town: bool) -> Grid {
    let base = Grid {
        form: FORM_HOUSE,
        material: MATERIAL_MUD_BRICK,
        block_turn: 0.04,
        empty_share: 0.12,
        rows_only: !town,
        cross_in_gap: town,
        ..village_grid()
    };
    if super::madagascar::highland(site) {
        Grid {
            plot_m: [14.0, 12.0],
            street_m: if town { 5.0 } else { 3.0 },
            fixed_yaw: Some((super::madagascar::HIGHLAND_YAW, 0.1)),
            fill: [0.55, 0.72],
            fill_v: [0.45, 0.58],
            height_m: if town { [7.0, 9.5] } else { [5.5, 8.0] },
            ..base
        }
    } else {
        Grid {
            plot_m: [15.0, 13.0],
            street_m: if town { 5.0 } else { 3.0 },
            fill: [0.45, 0.6],
            fill_v: [0.4, 0.55],
            height_m: if town { [4.0, 6.5] } else { [3.5, 5.0] },
            ..base
        }
    }
}

/// Southeast Asia's grid ([`Style::Kampong`]): houses each on its own plot among gardens and
/// fruit trees along lanes, the rows along the river, canal or shore nearby; a town's plots
/// are narrower toward its centre's shophouses (`southeast_asia::mix`).
/// Japan's grid ([`Style::Machi`]): a town's *machiya* two storeys high, wall to wall along
/// the street on lots deep and narrow, gardens behind, on a grid nearly square to the
/// compass (the castle towns); a village's farmhouses each on its own plot among the paddies,
/// some plots left open.
fn machi_grid(town: bool) -> Grid {
    if town {
        Grid {
            plot_m: [7.5, 28.0],
            street_m: 6.0,
            max_yaw: 0.1,
            fill: [0.86, 0.98],
            fill_v: [0.35, 0.5],
            height_m: [6.0, 8.0],
            material: MATERIAL_BAKED_BRICK,
            rows_only: true,
            cross_in_gap: true,
            ..town_grid(FORM_SHELTER)
        }
    } else {
        Grid {
            plot_m: [24.0, 22.0],
            street_m: 3.0,
            max_yaw: 20f64.to_radians(),
            fill: [0.4, 0.55],
            fill_v: [0.4, 0.55],
            height_m: [5.5, 7.5],
            form: FORM_HOUSE,
            material: MATERIAL_MUD_BRICK,
            block_turn: 0.05,
            empty_share: 0.2,
            rows_only: true,
            ..village_grid()
        }
    }
}

fn kampong_grid(town: bool) -> Grid {
    Grid {
        plot_m: if town { [12.0, 16.0] } else { [16.0, 14.0] },
        street_m: if town { 6.0 } else { 3.0 },
        max_yaw: 25f64.to_radians(),
        fill: [0.45, 0.62],
        fill_v: [0.4, 0.55],
        height_m: if town { [5.0, 7.5] } else { [4.0, 6.0] },
        form: FORM_HOUSE,
        material: MATERIAL_MUD_BRICK,
        block_turn: 0.04,
        empty_share: 0.1,
        rows_only: !town,
        cross_in_gap: town,
        ..village_grid()
    }
}

/// Favour the shorter and taller houses in the local range. Smoothstep keeps
/// the same mean and limits while making adjacent rooflines more distinct.
pub(super) fn house_height([lo, hi]: [f32; 2], draw: f64) -> f32 {
    let t = draw as f32;
    lo + (hi - lo) * (t * t * (3.0 - 2.0 * t))
}

/// The share of a present-day town's plots, nearest the centre first, in the main street's
/// shops and flats at its centre; the rest are suburbs ([`metro_zone`]).
pub const METRO_CENTRE: f64 = 0.3;
/// Those blocks' height (m): two to four storeys. These towns are the lattice's small ones,
/// some thousand people each; the cities with towers draw their own ground
/// ([`super::city`]). One plot in 17 used to be a tower, up to 112 m tall in a town of 300
/// buildings, so high-rises stood among Bagan's temples (2026-12-24).
pub const METRO_CENTRE_M: [f32; 2] = [6.5, 14.0];
/// The least height (m) of a plain flat-roofed block there: three storeys, past the tallest
/// house drawn with a porch.
const METRO_BLOCK_LEAST_M: f32 = 9.5;
/// The most height (m) of a shop with its own roof there: three storeys.
const METRO_SHOP_MOST_M: f32 = 11.0;

/// How a plot's building is drawn: its fill along and across the plot, height range (m), form
/// and material.
#[derive(Copy, Clone, Debug, PartialEq)]
struct Zone {
    fill: [f64; 2],
    fill_v: [f64; 2],
    height_m: [f32; 2],
    form: FormId,
    material: MaterialId,
}

/// A present-day town's plot `share` of the way out (0 at the centre): a building of its main
/// street, shops below and flats over them, wall to wall with its neighbour on the street with
/// a yard behind, built `way` ([`super::variety::main_street`]); `None` in the suburbs, a
/// detached house in its garden (the grid's own).
fn metro_zone(share: f64, way: impl FnOnce() -> super::variety::Way) -> Option<Zone> {
    if share >= METRO_CENTRE {
        return None;
    }
    let way = way();
    let [lo, hi] = METRO_CENTRE_M;
    Some(Zone {
        fill: [0.94, 1.0],
        fill_v: [0.55, 0.8],
        // A plain block of storeys stands taller than a suburb's house with its porch.
        height_m: if way.form == FORM_HOUSE {
            [METRO_BLOCK_LEAST_M, hi]
        } else {
            [lo, METRO_SHOP_MOST_M]
        },
        form: way.form,
        material: way.material,
    })
}

/// A building of a town's own in place of a block's houses: its centre and size in grid axes
/// (metres), the lane line its door fronts, its form and height.
struct Landmark {
    u: f64,
    v: f64,
    w: f64,
    d: f64,
    line: i64,
    form: FormId,
    height_m: f32,
}

/// The landmarks of a grid site of `n` buildings with block pitches `pitch`, and the blocks
/// that hold no houses (theirs, and a plaza's). None below [`LANDMARK_MIN_BUILDINGS`].
fn landmarks(g: &Grid, tier: Tier, n: usize, pitch: [f64; 2]) -> (Vec<Landmark>, Vec<(i64, i64)>) {
    if g.centre == Centre::Houses || n < LANDMARK_MIN_BUILDINGS {
        return (Vec::new(), Vec::new());
    }
    let [pu, pv] = g.plot_m;
    let k = g.plots_per_block as f64;
    // Block (bi, bj)'s centre; its lane lines are bj (low v side) and bj + 1 (high v side).
    let centre = |bi: i64, bj: i64| {
        [
            bi as f64 * pitch[0] - pitch[0] / 2.0 + g.street_m + k * pu / 2.0,
            bj as f64 * pitch[1] - pitch[1] / 2.0 + g.street_m + k * pv / 2.0,
        ]
    };
    let block_v0 = |bj: i64| bj as f64 * pitch[1] - pitch[1] / 2.0 + g.street_m;
    let town = matches!(tier, Tier::Town | Tier::MarketTown);
    let at = |bi: i64, bj: i64, w: f64, d: f64, v: f64, line: i64, form, height_m| Landmark {
        u: centre(bi, bj)[0],
        v,
        w,
        d,
        line,
        form,
        height_m,
    };
    let [_, c0] = centre(0, 0);
    let [_, cn] = centre(0, -1);
    match g.centre {
        Centre::Houses => unreachable!(),
        // The temple fills the central block, its door on the lane to the north (the spine).
        Centre::Temple => (
            vec![at(0, 0, 1.7 * pu, 1.7 * pv, c0, 0, FORM_STEPPED, 13.0)],
            vec![(0, 0)],
        ),
        // The basilica along the forum's north side, the square open south of it.
        Centre::Forum => (
            vec![at(
                0,
                0,
                1.8 * pu,
                0.8 * pv,
                block_v0(0) + 0.5 * pv,
                0,
                FORM_HOUSE,
                9.0,
            )],
            vec![(0, 0)],
        ),
        // The stoa along the agora's north side.
        Centre::Agora => (
            vec![at(
                0,
                0,
                1.9 * pu,
                0.5 * pv,
                block_v0(0) + 0.3 * pv,
                0,
                FORM_HOUSE,
                9.0,
            )],
            vec![(0, 0)],
        ),
        // The palace compound north of the centre, its gate on the spine to the south.
        Centre::Palace => (
            vec![at(
                0,
                -1,
                1.8 * pu,
                1.8 * pv,
                cn,
                0,
                FORM_COURTYARD_HOUSE,
                9.0,
            )],
            vec![(0, -1)],
        ),
        // The pyramid north of the open plaza, facing it across the spine; in a larger town
        // lower platforms close the plaza's east and west sides.
        Centre::Plaza => {
            let height = if town {
                PLAZA_PYRAMID_M[1]
            } else {
                PLAZA_PYRAMID_M[0]
            };
            let mut marks = vec![at(0, -1, 1.7 * pu, 1.7 * pv, cn, 0, FORM_STEPPED, height)];
            let mut open = vec![(0, -1), (0, 0)];
            if n >= PLAZA_SIDES_MIN_BUILDINGS {
                for bi in [-1, 1] {
                    marks.push(at(
                        bi,
                        0,
                        1.2 * pu,
                        1.2 * pv,
                        c0,
                        0,
                        FORM_STEPPED,
                        PLAZA_SIDE_M,
                    ));
                    open.push((bi, 0));
                }
            }
            (marks, open)
        }
        // The church along the head of the market place, its door on the main street; the
        // market opens off the street across three blocks.
        Centre::Market => {
            let u = centre(0, 0)[0] + pitch[0] / 2.0;
            let v = block_v0(0) + MARKET_CHURCH_M[1] / 2.0 + 2.0;
            (
                vec![Landmark {
                    u,
                    v,
                    w: MARKET_CHURCH_M[0],
                    d: MARKET_CHURCH_M[1],
                    line: 0,
                    form: FORM_SHELTER,
                    height_m: MARKET_CHURCH_M[2] as f32,
                }],
                vec![(-1, 0), (0, 0), (1, 0)],
            )
        }
        Centre::Square => (
            vec![at(
                0,
                0,
                k * pu * 0.7,
                k * pv * 0.35,
                c0,
                0,
                FORM_HOUSE,
                12.0,
            )],
            vec![(0, 0)],
        ),
        Centre::Mosque => (
            vec![at(
                0,
                0,
                1.85 * pu,
                1.85 * pv,
                c0,
                0,
                FORM_COURTYARD_HOUSE,
                9.0,
            )],
            vec![(0, 0)],
        ),
    }
}

/// How many of the first buildings of `site`'s grid are its landmarks (its temple, mosque,
/// palace or church), not houses.
pub(super) fn landmarks_first(site: &Site) -> usize {
    let n = site.buildings.max(1) as usize;
    landmarks(&grid_for(site), site.tier, n, [1.0; 2]).0.len()
}

/// The layout of `site` (module docs).
pub fn layout(site: &Site) -> Layout {
    if let Some(layout) = super::city::layout(site) {
        return layout;
    }
    if site.tier == Tier::Camp {
        return camp(site);
    }
    if matches!(site.style, Style::Ring | Style::Spheres) {
        return ring(site);
    }
    if site.style == Style::Frontier {
        return super::frontier_town::layout(site);
    }
    if site.style == Style::Homesteads {
        return super::africa::homesteads(site);
    }
    if site.style == Style::TempleTown && site.tier >= Tier::MarketTown {
        return super::temple_town::layout(site);
    }
    if site.style == Style::Medieval && !matches!(site.tier, Tier::Town | Tier::MarketTown) {
        return medieval_village(site);
    }
    if site.style == Style::Stockade {
        let mut out = grid_layout(site);
        // Each longhouse turned a little its own way: the houses of a palisaded town were
        // rebuilt one by one and never quite parallel.
        for (k, b) in out.buildings.iter_mut().enumerate() {
            b.footprint.yaw += STOCKADE_HOUSE_TURN
                * (2.0 * seed_unit_at(site.seed, STREAM_PALISADE, 1 + k as u64) - 1.0);
        }
        palisade(site, &mut out);
        return out;
    }
    grid_layout(site)
}

/// A stockade's palisade round `out`'s houses: the outline a [`PALISADE_CLEAR_M`] outside their
/// corners' convex hull (each corner rounded), cut into stretches of about
/// [`PALISADE_STRETCH_M`] along it, with [`PALISADE_GATES`] stretches left open as gates.
fn palisade(site: &Site, out: &mut Layout) {
    use std::f64::consts::TAU;
    let corners: Vec<[f64; 2]> = out
        .buildings
        .iter()
        .flat_map(|b| b.footprint.corners())
        .collect();
    if corners.is_empty() {
        return;
    }
    // The outline: for each outward direction, the farthest corner that way pushed out by the
    // clearance (the hull grown by a disc), sampled finely enough to round its corners.
    const DIRECTIONS: usize = 180;
    let outline: Vec<[f64; 2]> = (0..DIRECTIONS)
        .map(|k| {
            let a = TAU * k as f64 / DIRECTIONS as f64;
            let (s, c) = a.sin_cos();
            let far = corners
                .iter()
                .copied()
                .max_by(|p, q| (p[0] * c + p[1] * s).total_cmp(&(q[0] * c + q[1] * s)))
                .expect("a corner");
            [far[0] + PALISADE_CLEAR_M * c, far[1] + PALISADE_CLEAR_M * s]
        })
        .collect();
    let mut along = vec![0.0];
    for k in 0..DIRECTIONS {
        let (p, q) = (outline[k], outline[(k + 1) % DIRECTIONS]);
        along.push(along[k] + (q[0] - p[0]).hypot(q[1] - p[1]));
    }
    let total = along[DIRECTIONS];
    let stretches = ((total / PALISADE_STRETCH_M).round() as usize).max(8);
    let at = |d: f64| -> [f64; 2] {
        let d = d.rem_euclid(total);
        let k = along
            .partition_point(|&x| x <= d)
            .saturating_sub(1)
            .min(DIRECTIONS - 1);
        let t = (d - along[k]) / (along[k + 1] - along[k]).max(1e-9);
        let (p, q) = (outline[k], outline[(k + 1) % DIRECTIONS]);
        [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t]
    };
    let first_gate = (seed_unit_at(site.seed, STREAM_PALISADE, 0) * stretches as f64) as usize;
    let gates: Vec<usize> = (0..PALISADE_GATES)
        .map(|g| (first_gate + g * stretches / PALISADE_GATES) % stretches)
        .collect();
    let step = total / stretches as f64;
    for j in (0..stretches).filter(|j| !gates.contains(j)) {
        let (p, q) = (at(j as f64 * step), at((j + 1) as f64 * step));
        let (dx, dz) = (q[0] - p[0], q[1] - p[1]);
        let len = dx.hypot(dz);
        if len < 0.5 {
            continue;
        }
        out.buildings.push(Building {
            footprint: OrientedRect {
                centre: [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0],
                // A hair longer, so the stretches meet without a chink at the bends.
                half: [len / 2.0 + PALISADE_THICK_M / 2.0, PALISADE_THICK_M / 2.0],
                yaw: -dz.atan2(dx),
            },
            height_m: PALISADE_HEIGHT_M,
            form: FORM_PALISADE,
            material: MATERIAL_REED,
        });
    }
}

/// A grid layout ([`grid_for`]): blocks of plots along streets, the outline ragged.
fn grid_layout(site: &Site) -> Layout {
    let g = grid_for(site);
    let unit = |stream: u32, k: u64| seed_unit_at(site.seed, stream, k);
    let (yaw, stretch) = grid_yaw(&g, site);
    let n = site.buildings.max(1) as usize;
    let per_block = (g.plots_per_block * g.plots_per_block) as f64;
    let [pu, pv] = g.plot_m;
    let pitch_u = pu * g.plots_per_block as f64 + g.street_m;
    let pitch_v = pv * g.plots_per_block as f64 + g.street_m;
    let (landmarks, open_blocks) = landmarks(&g, site.tier, n, [pitch_u, pitch_v]);
    let houses = n - landmarks.len();
    // A rectangle of blocks, `stretch` times longer along u than v (in metres), with room to
    // spare for the ragged outline below.
    let need = n as f64 / per_block;
    let span = |share: f64| ((need * share).sqrt().ceil() as i64 + 2) | 1;
    let (half_u, half_v) = (
        span(stretch * pitch_v / pitch_u) / 2,
        span(pitch_u / pitch_v / stretch) / 2,
    );
    // The outline: plots are taken by an elliptical distance (stretched along u) scaled by a
    // few slow waves round the centre, so no two sites share a round or square edge.
    let lobes: [(f64, f64, f64); 2] = [2.0, 3.0].map(|m| {
        let k = m as u64;
        (
            m,
            LOBE_DEPTH * unit(STREAM_OUTLINE, 2 * k),
            std::f64::consts::TAU * unit(STREAM_OUTLINE, 2 * k + 1),
        )
    });
    let sq = stretch.sqrt();
    let key = |u: f64, v: f64| {
        let (eu, ev) = (u / sq, v * sq);
        let a = ev.atan2(eu);
        let wave: f64 = lobes
            .iter()
            .map(|&(m, depth, phase)| depth * (m * a - phase).cos())
            .sum();
        eu.hypot(ev) * (1.0 + wave)
    };
    let mut plots: Vec<Plot> = Vec::new();
    for bj in -half_v..=half_v {
        for bi in -half_u..=half_u {
            for pj in 0..g.plots_per_block {
                for pi in 0..g.plots_per_block {
                    // Plot centre in grid axes: the block's street on its low sides.
                    let u =
                        bi as f64 * pitch_u - pitch_u / 2.0 + g.street_m + (pi as f64 + 0.5) * pu;
                    let v =
                        bj as f64 * pitch_v - pitch_v / 2.0 + g.street_m + (pj as f64 + 0.5) * pv;
                    plots.push((key(u, v), bj, bi, pj, pi, [u, v]));
                }
            }
        }
    }
    plots.sort_by(|a, b| {
        a.0.total_cmp(&b.0)
            .then((a.1, a.2, a.3, a.4).cmp(&(b.1, b.2, b.3, b.4)))
    });
    plots.retain(|&(_, bj, bi, pj, pi, _)| {
        !open_blocks.contains(&(bi, bj))
            && unit(STREAM_EMPTY, 4 * block_key(bi, bj) + (2 * pj + pi) as u64) >= g.empty_share
    });
    plots.truncate(houses);
    let (sin, cos) = yaw.sin_cos();
    let frame = GridFrame {
        g: &g,
        yaw,
        sin,
        cos,
        pitch: [pitch_u, pitch_v],
    };
    let mut out = Layout::default();
    frame.streets(&plots, &landmarks, &mut out);
    let mut extent: f64 = 0.0;
    for m in &landmarks {
        extent = extent.max(frame.landmark(m, &mut out));
    }
    let main_street = (site.style == Style::Metro
        && matches!(site.tier, Tier::Town | Tier::MarketTown))
    .then(|| {
        let (lat, lon) = geo_to_latlon(render_to_geo(site.centre));
        super::variety::main_street(lat, lon)
    });
    let plot_count = plots.len().max(1);
    for (k, plot) in plots.iter().enumerate() {
        let zone = main_street.as_ref().and_then(|ways| {
            metro_zone(k as f64 / plot_count as f64, || {
                super::variety::pick(ways, unit(STREAM_MAIN_STREET, k as u64))
            })
        });
        extent = extent.max(frame.house(site, k as u64, plot, zone, &mut out));
    }
    if site.farming {
        out.fields = fields(site, extent + pitch_u.max(pitch_v));
    }
    out
}

/// A grid plot: its outline key, its block's row and column, its own row and column in the
/// block, and its centre in grid axes.
type Plot = (f64, i64, i64, usize, usize, [f64; 2]);

/// The block a plot belongs to, as a seed key.
fn block_key(bi: i64, bj: i64) -> u64 {
    ((bi + 4096) as u64) << 16 | (bj + 4096) as u64
}

/// A grid's turn and its stretch along its u axis.
fn grid_yaw(g: &Grid, site: &Site) -> (f64, f64) {
    let turn = 2.0 * seed_unit_at(site.seed, STREAM_YAW, 0) - 1.0;
    match (g.fixed_yaw, site.setting.axis_yaw) {
        (Some((base, jitter)), _) => (base + turn * jitter, 1.0),
        _ if g.cardinal => (turn * g.max_yaw, 1.0),
        (None, Some(axis)) => (axis + turn * AXIS_JITTER, site.setting.stretch.max(1.0)),
        (None, None) => (turn * g.max_yaw, site.setting.stretch.max(1.0)),
    }
}

/// A grid laid out at `yaw`: its axes and its block lines.
struct GridFrame<'g> {
    g: &'g Grid,
    yaw: f64,
    sin: f64,
    cos: f64,
    pitch: [f64; 2],
}

impl GridFrame<'_> {
    /// Grid axes to the site's frame.
    fn rot(&self, u: f64, v: f64) -> [f64; 2] {
        [u * self.cos + v * self.sin, -u * self.sin + v * self.cos]
    }

    /// The block lines (streets) at index k lie at k * pitch - pitch / 2 + street / 2: lanes
    /// (along u) at v = line_v(k), cross streets (along v) at u = line_u(k).
    fn line_u(&self, k: i64) -> f64 {
        k as f64 * self.pitch[0] - self.pitch[0] / 2.0 + self.g.street_m / 2.0
    }

    fn line_v(&self, k: i64) -> f64 {
        k as f64 * self.pitch[1] - self.pitch[1] / 2.0 + self.g.street_m / 2.0
    }

    fn street(&self, out: &mut Layout, a: [f64; 2], b: [f64; 2]) {
        out.paths.push(Path {
            points: vec![self.rot(a[0], a[1]), self.rot(b[0], b[1])],
            width_m: self.g.street_m,
        })
    }

    /// Streets run only as far as the plots along them, and each reaches the spine across it,
    /// so the paths form one network. A plot fronts the lane (along u) at line bj + pj, and a
    /// town's plot the street (along v) at line bi + pi.
    fn streets(&self, plots: &[Plot], landmarks: &[Landmark], out: &mut Layout) {
        let g = self.g;
        let reach = |lo: f64, hi: f64, spine: f64| [lo.min(spine), hi.max(spine)];
        let (half_pu, half_pv) = (g.plot_m[0] / 2.0, g.plot_m[1] / 2.0);
        let mut lanes: std::collections::BTreeMap<i64, [f64; 2]> = Default::default();
        let mut cross: std::collections::BTreeMap<i64, [f64; 2]> = Default::default();
        for &(_, bj, bi, pj, pi, [u, v]) in plots {
            let e = lanes.entry(bj + pj as i64).or_insert([f64::MAX, f64::MIN]);
            *e = [e[0].min(u - half_pu), e[1].max(u + half_pu)];
            let e = cross.entry(bi + pi as i64).or_insert([f64::MAX, f64::MIN]);
            *e = [e[0].min(v - half_pv), e[1].max(v + half_pv)];
        }
        for m in landmarks {
            let e = lanes.entry(m.line).or_insert([f64::MAX, f64::MIN]);
            *e = [e[0].min(m.u - m.w / 2.0), e[1].max(m.u + m.w / 2.0)];
        }
        // The spines: the cross street at u = 0 in a village (or in the gap between blocks
        // where the plots fill their blocks), the street lines nearest the centre in a town.
        let (spine_u, spine_v) = if g.rows_only && !g.cross_in_gap {
            (0.0, self.line_v(0))
        } else {
            (self.line_u(0), self.line_v(0))
        };
        let span = |lines: Vec<f64>, spine: f64| {
            [
                lines.iter().copied().fold(spine, f64::min),
                lines.iter().copied().fold(spine, f64::max),
            ]
        };
        let lane_span = span(lanes.keys().map(|&k| self.line_v(k)).collect(), spine_v);
        let cross_span = span(cross.keys().map(|&k| self.line_u(k)).collect(), spine_u);
        for (&k, &[lo, hi]) in &lanes {
            let [lo, hi] = if self.line_v(k) == spine_v && !g.rows_only {
                reach(lo.min(cross_span[0]), hi.max(cross_span[1]), spine_u)
            } else {
                reach(lo, hi, spine_u)
            };
            self.street(out, [lo, self.line_v(k)], [hi, self.line_v(k)]);
        }
        if g.rows_only {
            // A cross street joins the lanes even in a village.
            self.street(out, [spine_u, lane_span[0]], [spine_u, lane_span[1]]);
            return;
        }
        for (&k, &[lo, hi]) in &cross {
            let [lo, hi] = if self.line_u(k) == spine_u {
                reach(lo.min(lane_span[0]), hi.max(lane_span[1]), spine_v)
            } else {
                reach(lo, hi, spine_v)
            };
            self.street(out, [self.line_u(k), lo], [self.line_u(k), hi]);
        }
        if !cross.contains_key(&0) {
            self.street(out, [spine_u, lane_span[0]], [spine_u, lane_span[1]]);
        }
        if !lanes.contains_key(&0) {
            self.street(out, [cross_span[0], spine_v], [cross_span[1], spine_v]);
        }
    }

    /// Lays a landmark and the path from its door to its lane; its reach from the centre.
    fn landmark(&self, m: &Landmark, out: &mut Layout) -> f64 {
        out.buildings.push(Building {
            footprint: OrientedRect {
                centre: self.rot(m.u, m.v),
                half: [m.w / 2.0, m.d / 2.0],
                yaw: self.yaw,
            },
            height_m: m.height_m,
            form: m.form,
            material: self.g.material,
        });
        let lane = self.line_v(m.line);
        let door = if lane < m.v {
            m.v - m.d / 2.0
        } else {
            m.v + m.d / 2.0
        };
        out.paths.push(Path {
            points: vec![self.rot(m.u, door), self.rot(m.u, lane)],
            width_m: 1.5,
        });
        (m.u.abs() + m.w / 2.0).max(m.v.abs() + m.d / 2.0)
    }

    /// Lays plot `k`'s house (in `zone`, else the grid's own) and its door's spur to the
    /// street; the plot's reach from the centre.
    fn house(&self, site: &Site, k: u64, plot: &Plot, zone: Option<Zone>, out: &mut Layout) -> f64 {
        let g = self.g;
        let &(_, bj, bi, pj, _, [u, v]) = plot;
        let [pu, pv] = g.plot_m;
        let Zone {
            fill,
            fill_v,
            height_m,
            form,
            material,
        } = zone.unwrap_or(Zone {
            fill: g.fill,
            fill_v: g.fill_v,
            height_m: g.height_m,
            form: g.form,
            material: g.material,
        });
        let unit = |stream: u32, k: u64| seed_unit_at(site.seed, stream, k);
        let pick = |i: u64| unit(STREAM_PLOT, 4 * k + i);
        let side = pu * (fill[0] + (fill[1] - fill[0]) * pick(0));
        let depth = pv * (fill_v[0] + (fill_v[1] - fill_v[0]) * pick(1));
        let block_yaw = if g.block_turn > 0.0 {
            (2.0 * unit(STREAM_BLOCK, block_key(bi, bj)) - 1.0) * g.block_turn
        } else {
            0.0
        };
        // Set back against the plot's street side (its low v edge for row pj = 0, high for 1),
        // keeping clear of the plot's edge however the block turns.
        let (bs, bc) = block_yaw.abs().sin_cos();
        // A turned building shrinks until its corners stay within its plot.
        let fit = (pu / (side * bc + depth * bs))
            .min(pv / (side * bs + depth * bc))
            .min(1.0);
        let (side, depth) = (side * fit, depth * fit);
        let turned = side / 2.0 * bs + depth / 2.0 * (bc - 1.0);
        let street_side = if pj == 0 { -1.0 } else { 1.0 };
        let cv = v + street_side * ((pv - depth) / 2.0 - turned).max(0.0) * 0.8;
        // Its front (+z) looks onto the street. Older towns' plans keep every house one way.
        let faces = if street_side < 0.0 && matches!(site.style, Style::Modern | Style::Metro) {
            std::f64::consts::PI
        } else {
            0.0
        };
        out.buildings.push(Building {
            footprint: OrientedRect {
                centre: self.rot(u, cv),
                half: [side / 2.0, depth / 2.0],
                yaw: self.yaw + block_yaw + faces,
            },
            height_m: house_height(height_m, pick(2)),
            form,
            material,
        });
        // A spur from the door to the street line on that side.
        let street_v = v + street_side * pv / 2.0 + street_side * g.street_m / 2.0;
        let door_v = cv + street_side * depth / 2.0;
        out.paths.push(Path {
            points: vec![self.rot(u, door_v), self.rot(u, street_v)],
            width_m: 1.5,
        });
        (u.abs() + pu / 2.0).max(v.abs() + pv / 2.0)
    }
}

/// A ring village (Cucuteni–Trypillia, Bantu homesteads, Amazonian and early Chinese
/// villages): houses in rings round an open centre, each with its long side across the ring
/// and a path from its inner end to the lane inside the ring; four radial lanes run out from
/// the centre through gaps left in every ring, so the paths form one network. A hamlet's few
/// houses spread evenly round its one ring.
fn ring(site: &Site) -> Layout {
    use std::f64::consts::{PI, TAU};
    let n = site.buildings.max(1) as usize;
    let unit = |stream: u32, k: u64| seed_unit_at(site.seed, stream, k);
    let turn = TAU * unit(STREAM_YAW, 0);
    let (len, wid) = (RING_HOUSE_M[0], RING_HOUSE_M[1]);
    let lane = RING_LANE_M;
    let radials: Vec<f64> = (0..4).map(|k| turn + k as f64 * PI / 2.0).collect();
    let mut out = Layout::default();
    let mut lane_radii = Vec::new();
    let mut r_lane = RING_CENTRE_M + 2.0 * (n as f64).sqrt();
    let mut placed = 0;
    let mut reach: f64 = 0.0;
    // A Diquís village's spheres take the place of some of its houses.
    let spheres = if site.style == Style::Spheres && n >= SPHERES_MIN_BUILDINGS {
        (n / BUILDINGS_PER_SPHERE).min(SPHERES_MAX)
    } else {
        0
    };
    let houses = n - spheres;
    while placed < houses {
        let r_in = r_lane + lane / 2.0;
        // Slots round the ring, spaced for the houses' inner ends; those a radial lane passes
        // through stay empty.
        let slots = ((TAU * r_in / (wid + RING_GAP_M)).floor() as usize).max(4);
        let clear = (wid / 2.0 + lane / 2.0 + 0.5) / r_in;
        let usable: Vec<f64> = (0..slots)
            .map(|j| turn + (j as f64 + 0.5) * TAU / slots as f64)
            .filter(|a| {
                radials.iter().all(|r| {
                    let d = (a - r).rem_euclid(TAU);
                    d.min(TAU - d) >= clear
                })
            })
            .collect();
        let take = usable.len().min(houses - placed);
        for i in 0..take {
            let a = usable[i * usable.len() / take];
            let k = placed as u64;
            let (c, s) = (a.cos(), a.sin());
            let size = |i: u64| 0.9 + 0.2 * unit(STREAM_PLOT, 4 * k + i);
            let (l, w) = (len * size(0), wid * size(1));
            out.buildings.push(Building {
                footprint: OrientedRect {
                    centre: [(r_in + l / 2.0) * c, (r_in + l / 2.0) * s],
                    half: [l / 2.0, w / 2.0],
                    yaw: -a,
                },
                height_m: house_height(RING_HEIGHT_M, unit(STREAM_PLOT, 4 * k + 2)),
                form: FORM_SHELTER,
                material: MATERIAL_REED,
            });
            out.paths.push(Path {
                points: vec![[r_in * c, r_in * s], [r_lane * c, r_lane * s]],
                width_m: 1.5,
            });
            reach = reach.max(r_in + l);
            placed += 1;
        }
        lane_radii.push(r_lane);
        r_lane = r_in + len * 1.1 + RING_GAP_M + lane / 2.0;
    }
    // The ring lanes, as closed polylines close enough to the circle (0.3 m) that the paths
    // ending on them meet them.
    for &r in &lane_radii {
        let segments = ((PI / (1.0 - 0.3 / r).acos()).ceil() as usize).max(24);
        out.paths.push(Path {
            points: (0..=segments)
                .map(|j| {
                    let a = turn + TAU * j as f64 / segments as f64;
                    [r * a.cos(), r * a.sin()]
                })
                .collect(),
            width_m: lane,
        });
    }
    let outer = lane_radii.last().copied().unwrap_or(0.0);
    for &a in &radials {
        out.paths.push(Path {
            points: vec![[0.0, 0.0], [outer * a.cos(), outer * a.sin()]],
            width_m: lane,
        });
    }
    if spheres > 0 {
        sphere_line(site, spheres, turn + PI / 4.0, &mut out);
    }
    if site.farming {
        out.fields = fields(site, reach + 20.0);
    }
    out
}

/// A Diquís village's `count` spheres in a line across its plaza along `angle`, between the
/// radial lanes, alternately either side of the centre (the alignments at Finca 6 and Palmar
/// Sur: Quilter & Hoopes 2003), on a cobbled walk through the centre.
fn sphere_line(site: &Site, count: usize, angle: f64, out: &mut Layout) {
    let unit = |k: u64| seed_unit_at(site.seed, STREAM_PLOT, 0x5f00 + k);
    let (c, s) = (angle.cos(), angle.sin());
    // Far enough out that the largest sphere clears the radial lanes, 45 degrees off the line.
    let first = (RING_LANE_M / 2.0 + SPHERE_DIAMETER_M[1] / 2.0 + 0.5) * std::f64::consts::SQRT_2;
    let mut along: Vec<f64> = (0..count)
        .map(|k| {
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            side * (first + (k / 2) as f64 * SPHERE_SPACING_M)
        })
        .collect();
    for (k, &t) in along.iter().enumerate() {
        let [lo, hi] = SPHERE_DIAMETER_M;
        let d = lo + (hi - lo) * unit(k as u64).powi(2);
        out.buildings.push(Building {
            footprint: OrientedRect {
                centre: [t * c, t * s],
                half: [d / 2.0, d / 2.0],
                yaw: -angle,
            },
            height_m: d as f32,
            form: FORM_SPHERE,
            material: MATERIAL_MONUMENT,
        });
    }
    along.push(0.0);
    along.sort_by(f64::total_cmp);
    out.paths.push(Path {
        points: along.iter().map(|&t| [t * c, t * s]).collect(),
        width_m: 1.5,
    });
}

/// A medieval village, one of two by the seed (a small one always the first): a street
/// village, its houses along both sides of one street; or a green village, its houses round
/// a long green, facing it across the lane that circles it. Cottages with gabled roofs of
/// thatch, each with a path to the street or lane; the street runs along the site's axis.
fn medieval_village(site: &Site) -> Layout {
    use std::f64::consts::{PI, TAU};
    let n = site.buildings.max(1) as usize;
    let unit = |stream: u32, k: u64| seed_unit_at(site.seed, stream, k);
    let turn = 2.0 * unit(STREAM_YAW, 0) - 1.0;
    let yaw = match site.setting.axis_yaw {
        Some(axis) => axis + turn * AXIS_JITTER,
        None => turn * PI,
    };
    let (s, c) = yaw.sin_cos();
    let rot = |u: f64, v: f64| [u * c + v * s, -u * s + v * c];
    let [w0, d0] = COTTAGE_M;
    let size = |k: usize| {
        let k = k as u64;
        let w = w0 * (0.85 + 0.3 * unit(STREAM_PLOT, 4 * k));
        let d = d0 * (0.85 + 0.3 * unit(STREAM_PLOT, 4 * k + 1));
        let h = house_height(COTTAGE_HEIGHT_M, unit(STREAM_PLOT, 4 * k + 2));
        (w, d, h)
    };
    let mut out = Layout::default();
    let mut reach: f64 = 0.0;
    let street = n <= STREET_VILLAGE_MAX && unit(STREAM_CAMP, 0) < 0.5;
    if street {
        // Plots alternate sides along the street, FRONTAGE_M apart on each side.
        let per_side = n.div_ceil(2);
        let half_len = per_side as f64 * VILLAGE_FRONTAGE_M / 2.0;
        for k in 0..n {
            let (w, d, h) = size(k);
            let side = if k % 2 == 0 { -1.0 } else { 1.0 };
            let slot = (k / 2) as f64;
            let u = -half_len + (slot + 0.5) * VILLAGE_FRONTAGE_M + side * VILLAGE_FRONTAGE_M / 4.0;
            let front = VILLAGE_STREET_M / 2.0 + VILLAGE_SETBACK_M;
            let v = side * (front + d / 2.0);
            out.buildings.push(Building {
                footprint: OrientedRect {
                    centre: rot(u, v),
                    half: [w / 2.0, d / 2.0],
                    yaw,
                },
                height_m: h,
                form: FORM_SHELTER,
                material: MATERIAL_REED,
            });
            out.paths.push(Path {
                points: vec![rot(u, side * front), rot(u, 0.0)],
                width_m: 1.5,
            });
            reach = reach.max(u.abs().hypot(v.abs() + d / 2.0) + w / 2.0);
        }
        let end = half_len + VILLAGE_FRONTAGE_M;
        out.paths.push(Path {
            points: vec![rot(-end, 0.0), rot(end, 0.0)],
            width_m: VILLAGE_STREET_M,
        });
        reach = reach.max(end);
    } else {
        // The lane round the green: an ellipse GREEN_RATIO times longer than wide, long enough
        // for the frontage of the houses round it (at most GREEN_MAX_HOUSES), the houses set
        // back from it facing in. The rest line the road through, beyond the green's ends.
        let ring = n.min(GREEN_MAX_HOUSES);
        let need = ring as f64 * VILLAGE_FRONTAGE_M;
        let ellipse_perimeter =
            |a: f64, b: f64| PI * (3.0 * (a + b) - ((3.0 * a + b) * (a + 3.0 * b)).sqrt());
        let ratio = GREEN_RATIO;
        let mut a = GREEN_MIN_M;
        while ellipse_perimeter(a, a / ratio) < need {
            a += 2.0;
        }
        let b = (a / ratio).max(GREEN_MIN_M / ratio);
        // Arc length along the lane, sampled finely, to space the houses evenly by it.
        const SAMPLES: usize = 720;
        let point = |t: f64| [a * t.cos(), b * t.sin()];
        let mut arc = vec![0.0f64; SAMPLES + 1];
        for j in 1..=SAMPLES {
            let (p, q) = (
                point(TAU * (j - 1) as f64 / SAMPLES as f64),
                point(TAU * j as f64 / SAMPLES as f64),
            );
            arc[j] = arc[j - 1] + (q[0] - p[0]).hypot(q[1] - p[1]);
        }
        let total = arc[SAMPLES];
        let phase = unit(STREAM_OUTLINE, 0);
        for k in 0..ring {
            let (w, d, h) = size(k);
            let target = total * ((k as f64 + phase) / ring as f64);
            let j = arc.partition_point(|&x| x < target).clamp(1, SAMPLES);
            let along = (target - arc[j - 1]) / (arc[j] - arc[j - 1]).max(1e-9);
            let t = TAU * (j as f64 - 1.0 + along.clamp(0.0, 1.0)) / SAMPLES as f64;
            let p = point(t);
            // The outward normal of the ellipse at t.
            let (nx, ny) = (b * t.cos(), a * t.sin());
            let len = nx.hypot(ny);
            let (nx, ny) = (nx / len, ny / len);
            let front = VILLAGE_STREET_M / 2.0 + VILLAGE_SETBACK_M;
            let r = front + d / 2.0;
            let centre = [p[0] + nx * r, p[1] + ny * r];
            // Facing the green: the footprint's depth (v) along the normal.
            let a_n = ny.atan2(nx);
            let house_yaw = yaw - (a_n - PI / 2.0);
            out.buildings.push(Building {
                footprint: OrientedRect {
                    centre: rot(centre[0], centre[1]),
                    half: [w / 2.0, d / 2.0],
                    yaw: house_yaw,
                },
                height_m: h,
                form: FORM_SHELTER,
                material: MATERIAL_REED,
            });
            out.paths.push(Path {
                points: vec![rot(p[0] + nx * front, p[1] + ny * front), rot(p[0], p[1])],
                width_m: 1.5,
            });
            reach = reach.max(centre[0].hypot(centre[1]) + w.hypot(d) / 2.0);
        }
        // The lane as a closed polyline through the ellipse's samples, close enough (well
        // under 0.3 m) that the paths ending on it meet it.
        out.paths.push(Path {
            points: (0..=SAMPLES)
                .map(|j| {
                    let p = point(TAU * j as f64 / SAMPLES as f64);
                    rot(p[0], p[1])
                })
                .collect(),
            width_m: VILLAGE_STREET_M,
        });
        // The houses along the road through: alternate ends, then alternate sides, clear of
        // the houses round the green's ends.
        let front = VILLAGE_STREET_M / 2.0 + VILLAGE_SETBACK_M;
        let start = a + front + d0 * 1.15 + VILLAGE_SETBACK_M;
        let mut slots = 0usize;
        for k in ring..n {
            let (w, d, h) = size(k);
            let j = k - ring;
            let end_sign = if j.is_multiple_of(2) { 1.0 } else { -1.0 };
            let side = if (j / 2).is_multiple_of(2) { 1.0 } else { -1.0 };
            let slot = j / 4;
            slots = slots.max(slot + 1);
            let u = end_sign * (start + (slot as f64 + 0.5) * VILLAGE_FRONTAGE_M);
            let v = side * (front + d / 2.0);
            out.buildings.push(Building {
                footprint: OrientedRect {
                    centre: rot(u, v),
                    half: [w / 2.0, d / 2.0],
                    yaw,
                },
                height_m: h,
                form: FORM_SHELTER,
                material: MATERIAL_REED,
            });
            out.paths.push(Path {
                points: vec![rot(u, side * front), rot(u, 0.0)],
                width_m: 1.5,
            });
            reach = reach.max(u.abs().hypot(v.abs() + d / 2.0) + w / 2.0);
        }
        // The road through the village, along its length.
        let end = if slots == 0 {
            a + d0 + VILLAGE_FRONTAGE_M
        } else {
            start + (slots as f64 + 1.0) * VILLAGE_FRONTAGE_M
        };
        out.paths.push(Path {
            points: vec![rot(-end, 0.0), rot(-a, 0.0)],
            width_m: VILLAGE_STREET_M,
        });
        out.paths.push(Path {
            points: vec![rot(a, 0.0), rot(end, 0.0)],
            width_m: VILLAGE_STREET_M,
        });
        reach = reach.max(end);
    }
    if site.farming {
        out.fields = fields(site, reach + 20.0);
    }
    out
}

/// A camp: shelters round a hearth at the centre, laid out one of three ways by the seed, as
/// forager camps are recorded: a ring facing the hearth, a crescent open to one side (to the
/// view, the water or the wind), or a loose cluster.
fn camp(site: &Site) -> Layout {
    use std::f64::consts::{PI, TAU};
    let n = site.buildings.max(1) as usize;
    let unit = |stream: u32, k: u64| seed_unit_at(site.seed, stream, k);
    let turn = TAU * unit(STREAM_YAW, 0);
    let shape = unit(STREAM_CAMP, 0);
    // Each shelter's centre, its turn, and where its path from the hearth (or its neighbour)
    // begins.
    let mut spots: Vec<([f64; 2], f64, [f64; 2])> = Vec::with_capacity(n);
    if shape < 2.0 / 3.0 {
        let (radius, arc) = if shape < 1.0 / 3.0 {
            (6.0 + 2.5 * n as f64, TAU)
        } else {
            let arc = CAMP_ARC_DEG.to_radians();
            (
                f64::max(8.0, CAMP_SPACING_M * n.saturating_sub(1) as f64 / arc),
                arc,
            )
        };
        for k in 0..n {
            let a = if arc >= TAU {
                turn + TAU * k as f64 / n as f64
            } else if n == 1 {
                turn + PI
            } else {
                turn + PI + arc * (k as f64 / (n - 1) as f64 - 0.5)
            };
            spots.push(([radius * a.cos(), radius * a.sin()], a, [0.0, 0.0]));
        }
    } else {
        // A sunflower spiral round the hearth, jittered: neighbours stay at least
        // CAMP_SPACING_M apart before the jitter, which moves each at most a metre each way.
        let golden = PI * (3.0 - 5f64.sqrt());
        let step = CAMP_SPACING_M / 1.6;
        for k in 0..n {
            let r = step * (k as f64 + 1.5).sqrt();
            let a = turn + golden * k as f64;
            let jitter = |i: u64| 2.0 * unit(STREAM_CAMP, 1 + 2 * k as u64 + i) - 1.0;
            let centre = [r * a.cos() + jitter(0), r * a.sin() + jitter(1)];
            // Its path joins the nearest shelter nearer the hearth, or the hearth itself.
            let from = spots
                .iter()
                .map(|&(c, _, _)| c)
                .filter(|c| c[0].hypot(c[1]) < centre[0].hypot(centre[1]))
                .min_by(|p, q| {
                    let d = |c: &[f64; 2]| (c[0] - centre[0]).hypot(c[1] - centre[1]);
                    d(p).total_cmp(&d(q))
                })
                .unwrap_or([0.0, 0.0]);
            spots.push((centre, a, from));
        }
    }
    let mut out = Layout::default();
    let mut reach: f64 = 0.0;
    for (k, &(centre, yaw, from)) in spots.iter().enumerate() {
        let size = 2.0 + 1.5 * unit(STREAM_PLOT, k as u64);
        let r = centre[0].hypot(centre[1]);
        reach = reach.max(r);
        out.buildings.push(Building {
            footprint: OrientedRect {
                centre,
                half: [size / 2.0, size / 2.0],
                yaw,
            },
            height_m: 1.8 + 0.8 * unit(STREAM_PLOT, 100 + k as u64) as f32,
            form: FORM_SHELTER,
            material: MATERIAL_REED,
        });
        // In a ring or crescent a path from the hearth stops at the shelter's edge; in a
        // cluster paths run centre to centre (under the shelters), so they join.
        let to = if shape < 2.0 / 3.0 {
            let t = (1.0 - size / 2.0 / r.max(size)).max(0.0);
            [centre[0] * t, centre[1] * t]
        } else {
            centre
        };
        out.paths.push(Path {
            points: vec![from, to],
            width_m: 1.0,
        });
    }
    if site.farming {
        out.fields = fields(site, reach + 20.0);
    }
    out
}

/// Field patches in a ring outside `inner_m`.
pub(super) fn fields(site: &Site, inner_m: f64) -> Vec<FieldPatch> {
    let count = match site.tier {
        Tier::Camp => 2,
        Tier::Hamlet => 4,
        Tier::Village => 8,
        Tier::MarketTown | Tier::Town => 12,
    };
    (0..count)
        .map(|k| {
            let u = |i: u64| seed_unit_at(site.seed, STREAM_FIELDS, 4 * k + i);
            let a = std::f64::consts::TAU * (k as f64 + 0.3 * u(0)) / count as f64;
            let half = [40.0 + 35.0 * u(1), 30.0 + 30.0 * u(2)];
            let r = inner_m + 20.0 + half[0].max(half[1]) * std::f64::consts::SQRT_2;
            FieldPatch {
                lane_m: 0.,
                strip_m: 0.,
                area: OrientedRect {
                    centre: [r * a.cos(), r * a.sin()],
                    half,
                    yaw: -a,
                },
            }
        })
        .collect()
}

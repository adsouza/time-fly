//! The settlement forms' meshes, generated in code as the plants' are (M5 plan D7, Task 12).
//!
//! - **Unit forms.** Every form stands on a unit footprint, `x` and `z` in [−½, ½], from `y = 0`
//!   up to 1; an instance scales it by its footprint and height and turns it by its yaw
//!   ([`building_transform`]), so one mesh per form draws every building of that form.
//! - **Closed solids.** Each mesh is a closed, outward-wound solid (every edge shared by exactly
//!   two triangles in opposite directions), so shadows and the depth never show a gap.
//! - **Parts** ([`Part`], `COLOR.r × 255`): walls and roofs, so a kit gives each its own
//!   surface (a brick wall under a mud-plastered roof). `COLOR.g` is 1 on the block tier's box,
//!   which draws each part's mean colour instead of its texture.
//! - **World-scale UVs.** `UV_0` is the vertex's place on its face in the unit form's own
//!   coordinates, along the face's two axes ([`face_axes`]); the shader multiplies it by the
//!   instance's scale along those axes ([`face_uv_scale`]), so a texture's courses keep their
//!   size on every building and meet at the corners.
//!
//! The forms (`timefly_core::settlement::layout`'s form ids):
//! - **Courtyard house** ([`FORM_COURTYARD_HOUSE`]): rooms round an open square courtyard, a
//!   flat roof over them and nearly blank walls outside, as the Harappan house (Kenoyer 1998):
//!   a doorway on the lane side and small high windows ([`Openings`]). One storey, or two for
//!   the taller ones (`settlement.wesl` puts their outer windows upstairs only).
//! - **House** ([`FORM_HOUSE`]): one block under a flat roof sunk within a low parapet, with the
//!   same doorway and windows.
//! - **Shelter** ([`FORM_SHELTER`]): low walls under a gabled roof of reed or thatch, a low
//!   doorway and no windows.
//! - **Stepped platform** ([`FORM_STEPPED`]): [`STEPS`] solid tiers, each smaller than the
//!   one below, flat terraces between and a flat top: the ziggurats and temple platforms of
//!   the tell towns, the Mesoamerican and Andean pyramids, the platform mounds. Blank walls.
//! - **Mound** ([`FORM_MOUND`]): a Harappan citadel's mound, flat-topped, its blank brick
//!   revetment battered in by [`MOUND_BATTER`] of each side; the shell seats the buildings on
//!   it on its top.
//! - **Sphere** ([`FORM_SPHERE`]): a ball faceted in [`SPHERE_SIDES`] round and
//!   [`SPHERE_LATITUDES`] up, its foot cut flat where it sits a little into the ground: the
//!   Diquís stone spheres. One surface all over.
//! - **Palisade** ([`FORM_PALISADE`]): a stretch of upright posts, [`PALISADE_POSTS`] to the
//!   stretch, each sharpened to a point: a stockade's wall. The wall part all over.

pub mod balconies;
mod brownstone;
pub mod frontier;
mod regional;
mod town;
pub use regional::Solid;
pub use town::{STRETCH_MEAN, Skyline, TOWN_HOUSES, street_block, town_house};

/// Lower faces of the two sloping stones forming each arch, in mesh coordinates.
pub fn arch_soffits() -> impl Iterator<Item = [Vec3; 4]> {
    [-0.29, 0., 0.29].into_iter().flat_map(|x| {
        [(-0.083, 0.001, 0.51, 0.69), (-0.001, 0.083, 0.69, 0.51)].map(|(a, b, y, z)| {
            [
                Vec3::new(x + a, y, 0.135),
                Vec3::new(x + b, z, 0.135),
                Vec3::new(x + b, z, -0.135),
                Vec3::new(x + a, y, -0.135),
            ]
        })
    })
}

use bevy_asset::RenderAssetUsages;
use bevy_math::Quat;
use bevy_math::{Vec2, Vec3};
use bevy_mesh::{Indices, Mesh, PrimitiveTopology};
use bevy_transform::components::Transform;
pub use brownstone::{Stoop, brownstone, stoop};
use timefly_core::settlement::architecture::Design;
use timefly_core::settlement::layout::{
    FORM_COURTYARD_HOUSE, FORM_HOUSE, FORM_MOUND, FORM_PALISADE, FORM_SHELTER, FORM_SPHERE,
    FORM_STEPPED,
};
use timefly_core::settlement::{Building, FormId};

/// What a wall face has painted on it (`COLOR.b × 255`; `settlement.wesl`'s openings), drawn
/// as dark recesses in metres on the face, so they keep their size on every building:
/// Harappan houses turned nearly blank walls to the street, with the door on a lane and a few
/// small windows set high, often screened by a lattice (Kenoyer 1998; Marshall 1931).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum Openings {
    /// Nothing: roofs, floors, parapets, gables and the block tier.
    #[default]
    None = 0,
    /// The doorway, on the house's lane side (its +z wall), and small high windows beside it.
    Door = 1,
    /// Small high windows with lattice screens, about one a room (the other outer walls).
    Windows = 2,
    /// Windows onto the courtyard, closer together, on nearly every wall (its inner walls).
    Courtyard = 3,
    /// A shelter's doorway, lower, under its eaves; reed walls have no windows.
    ShelterDoor = 4,
    /// A present-day tower's curtain wall with glazed bands between floors.
    Curtain = 5,
    /// A present-day block of flats: a glazed window to each room on every floor.
    Flats = 6,
    /// A city street block's top (the block tier's [`city_block_mesh`]): its houses' roofs and
    /// yards seen from above (`settlement.wesl`'s `city_roofs`).
    CityBlock = 7,
    /// Seven bays across the entire frontage, including the inset panels.
    Recessed = 8,
    Projecting = 9,
    BalconySlab = 10,
    BalconyRail = 11,
    BrownstoneFront = 12,
    BrownstoneRear = 13,
    Sandstone = 14,
    Iron = 15,
    Cornice = 16,
    /// Tall nave windows set below a chapel's roofline (`settlement.wesl`).
    Chapel = 17,
    /// A town house's street front: storeys of sash windows and a door or a shop, and its back.
    SashFront = 18,
    SashRear = 19,
    /// Timber framing with plaster between and casements in it.
    TimberWall = 20,
    /// Tall round-headed lights, below the wall's top.
    ChurchWindow = 21,
    /// A mansard's dormer: one window, framed.
    Dormer = 22,
    /// A distant street block's rows and the yards within them ([`town::street_block`]).
    StreetBlock = 23,
    StreetYard = 24,
    /// A distant packed block's roofs and walls, plot by plot.
    PackedRoof = 25,
    PackedWall = 26,
    /// A house's wall at aerial distances ([`aerial_meshes`]): its windows as they read from there.
    AerialWall = 27,
    /// The street front of a rowhouse of brick, trimmed in marble, and its marble steps.
    MarbleFront = 28,
    MarbleStep = 29,
    /// The foundation of a building on a slope ([`foundation_mesh`]): no openings, and concrete
    /// under a modern kit's.
    Foundation = 30,
    /// A school's walls: a broad bank of windows to each classroom, on storeys of about four
    /// metres of the whole form's height, whatever its kit's houses have.
    Classrooms = 31,
}

/// A face's part, for its surface.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Part {
    Wall = 0,
    Roof = 1,
}

/// The forms the layout names (its roles), in mesh order ([`form_index`]): the first meshes of
/// [`MESHES`], each a role's default mesh.
pub const FORMS: [FormId; 7] = [
    FORM_COURTYARD_HOUSE,
    FORM_HOUSE,
    FORM_SHELTER,
    FORM_STEPPED,
    FORM_MOUND,
    FORM_SPHERE,
    FORM_PALISADE,
];

/// Every mesh a kit family can draw a role with, by its `kits.json` name, in mesh order: the
/// roles' own ([`FORMS`]) first, then the families' (Task 17).
const BASE_MESHES: [&str; 24] = [
    "courtyard_house",
    "house",
    "shelter",
    "stepped",
    "mound",
    "sphere",
    "palisade",
    "hide_tent",
    "brush_hut",
    "pit_house",
    "gabled_house",
    "thatched_house",
    "round_house",
    "yurt",
    "stilt_house",
    "tower",
    "flats",
    "porch_house",
    "bark_longhouse",
    "earth_lodge",
    "plank_house",
    "pueblo_block",
    "pueblo_court",
    "veranda_house",
];

/// A solid measured wing with windows on every storey. The source footprint defines its yard.
pub const LOW_RISE_MESH: u16 = (BASE_MESHES.len() + Design::ALL.len()) as u16;

/// The tallest (m) a house with a porch is drawn: two storeys and its attic. Its mesh stretches
/// to a building's height, porch and all, so a five-storey terrace stood on four thin posts
/// (Kitchener, 2026-12-22).
const PORCH_MAX_M: f32 = 9.0;

/// The mesh a building of `height_m` draws with where its kit gives it `mesh`: a house too tall
/// for its porch is a plain block of windowed storeys.
pub fn at_height(mesh: u16, height_m: f32) -> u16 {
    if height_m > PORCH_MAX_M && MESHES[usize::from(mesh)] == "porch_house" {
        LOW_RISE_MESH
    } else {
        mesh
    }
}

const SMALL_COURT: u16 = LOW_RISE_MESH + 1;
const LIME_TERRACE: u16 = LOW_RISE_MESH + 2;
/// Venice's house: windows on every storey under a low hipped roof of tile.
pub const HIPPED_MESH: u16 = LOW_RISE_MESH + 3;
/// The least (m) a hipped house is drawn tall: a floor with its door and windows under the eaves.
/// Lower ones (sheds, and heights the survey guessed) seemed roofs without walls.
pub const HIPPED_LEAST_M: f32 = 3.6;
const SMALL_SHARE: f32 = 0.29;
const LARGE_SHARE: f32 = 0.51;

pub const MESHES: [&str; HIPPED_MESH as usize + 1] = {
    let mut names = [""; HIPPED_MESH as usize + 1];
    let mut i = 0;
    while i < names.len() {
        names[i] = if i < BASE_MESHES.len() {
            BASE_MESHES[i]
        } else if i == LOW_RISE_MESH as usize {
            "low_rise"
        } else if i == SMALL_COURT as usize {
            "small_court"
        } else if i == LIME_TERRACE as usize {
            "lime_terrace"
        } else if i == HIPPED_MESH as usize {
            "hipped_house"
        } else {
            Design::ALL[i - BASE_MESHES.len()].name()
        };
        i += 1;
    }
    names
};

pub fn regional_index(design: Design) -> u16 {
    BASE_MESHES.len() as u16 + design as u16
}

/// The design `mesh` draws, where it is a regional one ([`regional_index`]).
pub fn mesh_design(mesh: u16) -> Option<Design> {
    let index = usize::from(mesh).checked_sub(BASE_MESHES.len())?;
    Design::ALL.get(index).copied()
}

/// The index in [`MESHES`] of the mesh named `name`.
pub fn mesh_index(name: &str) -> Option<usize> {
    MESHES.iter().position(|&m| m == name)
}

/// Fraction of a host building's height where a flat-roofed attachment (water tank, helipad)
/// seats, or `None` for sloping, stepped, or otherwise unsuitable roof meshes.
pub(crate) fn rooftop_seat_frac(mesh: u16) -> Option<f32> {
    match MESHES.get(usize::from(mesh)).copied()? {
        "low_rise" | "flats" | "small_court" | "lime_terrace" | "SlabFlats" => Some(1.0),
        "house" => Some(1.0 - PARAPET_HEIGHT),
        // On a glazed tower the outer shaft stops below the inset mechanical penthouse; corner
        // attachments rest on the shaft ledge rather than floating level with the penthouse top.
        "tower" => Some(1.0 - TOWER_CROWN),
        _ => None,
    }
}

/// The roof a water tank stands on in the open: its share of the host's height, and the share of
/// the host's footprint it covers. A tower's is its plant floor's: the ledge round that is
/// narrower than a tank on any but the widest tower, so a tank there cut into the plant floor.
pub(crate) fn water_tank_roof(mesh: u16) -> Option<(f32, f64)> {
    let seat = rooftop_seat_frac(mesh)?;
    Some(if MESHES[usize::from(mesh)] == "tower" {
        (1.0, 1.0 - 2.0 * f64::from(TOWER_CROWN_INSET))
    } else {
        (seat, 1.0)
    })
}

/// Fraction of a host building's height where a rooftop badgir seats, plus whether the host is
/// a courtyard annulus (so the badgir stays over one outer wing).
pub(crate) fn badgir_seat_frac(mesh: u16) -> Option<(f32, bool)> {
    match MESHES.get(usize::from(mesh)).copied()? {
        "courtyard_house" | "small_court" | "lime_terrace" | "flats" => Some((1.0, true)),
        "house" => Some((1.0 - PARAPET_HEIGHT, false)),
        "low_rise" => Some((1.0, false)),
        _ => None,
    }
}

/// The sides of a round form (a tent, a hut): an octagon whose faces touch the unit square,
/// one facing each way along the axes and one along each diagonal.
const ROUND_SIDES: usize = 8;
/// A brush hut's dome: where its steep sides meet its rounded top (share of its height) and
/// how far in (share of the footprint's half side).
const HUT_SHOULDER_Y: f32 = 0.6;
const HUT_SHOULDER_IN: f32 = 0.78;
/// A pit house's ridge, as a share of the footprint's side along x.
const PIT_RIDGE: f32 = 0.35;
/// A bark longhouse's walls (share of its height) and the segments of its arched roof: walls
/// about 2.5 m high under a round roof rising to 6 m (Snow 1994).
const LONGHOUSE_WALL: f32 = 0.4;
const LONGHOUSE_ARCH_STEPS: usize = 6;
/// A palisade stretch's posts, and how far down its height their points start (a share of it).
/// The layout's stretches are about 6 m long, so a post is about 0.7 m across: the teeth read
/// from the air, within the triangle cap ([`MAX_FORM_TRIANGLES`]).
const PALISADE_POSTS: usize = 9;
const PALISADE_POINT: f32 = 0.1;
/// An earth lodge's dome: its depth along z (share of the footprint, the rest its entry
/// passage on +z), its rings (height, share of the full width), the smoke hole's platform at
/// the top (share of the width), and the passage's half width, height and inner end.
const LODGE_DEPTH: f32 = 0.8;
const LODGE_RINGS: [(f32, f32); 2] = [(0.4, 0.92), (0.75, 0.6)];
const LODGE_TOP: f32 = 0.2;
const LODGE_PASSAGE: [f32; 3] = [0.09, 0.32, 0.15];

/// The most triangles a form's mesh may have.
pub const MAX_FORM_TRIANGLES: usize = 160;

/// The courtyard's side, as a share of the house's.
pub const COURTYARD_SHARE: f32 = 0.4;
/// Ridge height as a fraction of the factory chimney height.
pub const FACTORY_ROOF: f32 = 0.75;
/// The parapet's height (share of the house's height) and thickness (share of its side).
const PARAPET_HEIGHT: f32 = 0.12;
const PARAPET_THICK: f32 = 0.06;
/// A shelter's eaves, as a share of its height.
const SHELTER_EAVES: f32 = 0.5;
/// A gabled house's eaves, as a share of its height: a roof of about 25 degrees over a house
/// as tall as it is deep, the pitch of Mediterranean tile.
const GABLED_EAVES: f32 = 0.75;
/// A thatched house's eaves, as a share of its height: low walls under a roof of about 45
/// degrees, as steep as thatch must be to shed the rain.
const THATCH_EAVES: f32 = 0.45;
/// A round house's wall (share of the footprint's side) and eaves (share of its height): a
/// cylinder of mud or wattle under a conical thatch that overhangs it to the footprint's edge.
const ROUND_WALL: f32 = 0.82;
const ROUND_EAVES: f32 = 0.42;
/// Keep the eaves above a usable doorway even on the uphill side of the footprint.
pub fn round_house_height(layout_height: f32, uphill_m: f32) -> f32 {
    layout_height.max((1.65 + uphill_m.max(0.0)) / ROUND_EAVES)
}

/// A yurt's wall, as a share of its height: a lattice wall about 1.5 m high under a roof
/// rising to the crown at about 2.7 m.
const YURT_EAVES: f32 = 0.55;
/// A stilt house's floor and eaves (shares of its height), and its posts' side and inset
/// (shares of the footprint's side): a floor a man's height up on four corner posts.
pub const STILT_FLOOR: f32 = 0.3;
/// A stilt house is drawn this many times its layout's height, so that its floor stands a man's
/// height up under a steep roof: at a village house's 2.5–4 m it read as a low slab on short
/// posts (the Mac's Ban Chiang render, 2026-12-04).
pub const STILT_HEIGHT_SCALE: f32 = 1.8;

/// How many times its layout's height mesh `mesh` (an index in [`MESHES`]) is drawn.
pub fn height_scale(mesh: u16) -> f32 {
    if MESHES[usize::from(mesh)] == "stilt_house" {
        STILT_HEIGHT_SCALE
    } else {
        1.0
    }
}
/// Where a regional form's roof overhangs its walls ([`eaves`]): the walls' half extents at
/// the ground (shares of the unit footprint, at most ½ on each axis), and the lowest point of
/// anything beyond them (a share of the height): the eaves' underside.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eaves {
    pub walls_half: [f32; 2],
    pub underside: f32,
}

/// The eaves of mesh `mesh` (an index in [`MESHES`]), read off the form's mesh itself so its
/// colliders follow what is drawn: a regional form's, or a kit family's house whose roof
/// overhangs its walls (the gabled, thatched and round houses). `None` for the other forms and
/// the measured wings, and where the walls reach the footprint's edges or something stands
/// beyond them on the ground.
pub fn eaves(mesh: u16) -> Option<Eaves> {
    static EAVES: std::sync::OnceLock<Vec<Option<Eaves>>> = std::sync::OnceLock::new();
    EAVES
        .get_or_init(|| {
            form_meshes()
                .iter()
                .take(usize::from(LOW_RISE_MESH))
                .map(eaves_of)
                .collect()
        })
        .get(usize::from(mesh))
        .copied()
        .flatten()
}

/// The solids of mesh `mesh` (an index in [`MESHES`]) when it is a form the fly can pass into
/// or through between its parts: the porch house's veranda ([`porch_solids`]) or a regional
/// form's ([`regional::open_solids`]), for its colliders.
pub fn open_solids(mesh: u16) -> Option<&'static [Solid]> {
    static SOLIDS: std::sync::OnceLock<Vec<Option<Vec<Solid>>>> = std::sync::OnceLock::new();
    SOLIDS
        .get_or_init(|| {
            let base = BASE_MESHES.iter().map(|&name| match name {
                "porch_house" => Some(porch_solids(GABLED_EAVES, None)),
                "veranda_house" => Some(porch_solids(VERANDA_EAVES, Some(VERANDA_FLOOR))),
                "pueblo_court" => Some(PUEBLO_COURT.to_vec()),
                _ => None,
            });
            base.chain(Design::ALL.iter().map(|&d| regional::open_solids(d)))
                .collect()
        })
        .get(usize::from(mesh))?
        .as_deref()
}

/// [`eaves`] of one unit form.
fn eaves_of(mesh: &Mesh) -> Option<Eaves> {
    use bevy_mesh::VertexAttributeValues::{Float32x3, Float32x4};
    let (Some(Float32x3(positions)), Some(Float32x4(colours))) = (
        mesh.attribute(Mesh::ATTRIBUTE_POSITION),
        mesh.attribute(Mesh::ATTRIBUTE_COLOR),
    ) else {
        return None;
    };
    // A wall's foot: within a hair of the ground.
    let foot = positions
        .iter()
        .zip(colours)
        .filter(|(p, c)| p[1] < 1e-3 && (c[0] * 255.0).round() as u8 == Part::Wall as u8);
    let walls_half = foot.fold(None, |half: Option<[f32; 2]>, (p, _)| {
        let [x, z] = half.unwrap_or([0.0; 2]);
        Some([x.max(p[0].abs()), z.max(p[2].abs())])
    })?;
    if walls_half.iter().all(|&h| h > 0.5 - EAVES_MIN_OVERHANG) {
        return None;
    }
    let beyond =
        |p: &&[f32; 3]| p[0].abs() > walls_half[0] + 1e-4 || p[2].abs() > walls_half[1] + 1e-4;
    let underside = positions
        .iter()
        .filter(beyond)
        .map(|p| p[1])
        .fold(f32::INFINITY, f32::min);
    (underside.is_finite() && underside > EAVES_MIN_CLEARANCE).then_some(Eaves {
        walls_half,
        underside,
    })
}

/// The least overhang (a share of the footprint's side, on one axis at least) and clearance
/// under it (a share of the height) that [`eaves`] counts: less is the thickness of a wall's
/// render or a step, not room for the fly.
const EAVES_MIN_OVERHANG: f32 = 0.02;
const EAVES_MIN_CLEARANCE: f32 = 0.1;

/// Share of each side left open. The mesh and the four collision wings use the same value.
pub fn courtyard_share(mesh: u16) -> Option<f32> {
    match MESHES[usize::from(mesh)] {
        "courtyard_house" | "flats" => Some(COURTYARD_SHARE),
        "small_court" => Some(SMALL_SHARE),
        "lime_terrace" => Some(LARGE_SHARE),
        _ => None,
    }
}

pub fn carthage_court(whitewashed: bool, narrow: bool) -> u16 {
    if whitewashed {
        LIME_TERRACE
    } else if narrow {
        SMALL_COURT
    } else {
        form_index(FORM_COURTYARD_HOUSE) as u16
    }
}
const STILT_EAVES: f32 = 0.6;
pub const STILT_POST: f32 = 0.08;
pub const STILT_POST_INSET: f32 = ROOF_OVERHANG;
/// A stepped platform's tiers, and how far each steps in from the one below on every side
/// (share of the footprint's side).
pub const STEPS: usize = 4;
const STEP_INSET: f32 = 0.09;
/// How far a mound's top steps in from its foot on every side (share of the side): about 4 m
/// and 8 m on Mohenjo-daro's 200 m by 400 m citadel, inside the edge its buildings keep
/// (`timefly_core::settlement::city::harappan::MOUND_EDGE_M`).
pub const MOUND_BATTER: f32 = 0.02;

/// A sphere's facets: sides round, and the latitudes (degrees) of its rings from the flat foot
/// (where it sits [`SPHERE_FOOT`] of its height into the ground) to the cap round the pole.
pub const SPHERE_SIDES: usize = 12;
pub const SPHERE_LATITUDES: [f32; 4] = [-30.0, 0.0, 30.0, 60.0];
const SPHERE_FOOT: f32 = 0.04;

/// The index in [`FORMS`] of `form`, or the house for an unknown form.
pub fn form_index(form: FormId) -> usize {
    FORMS.iter().position(|&f| f == form).unwrap_or(1)
}

/// The two axes a face of normal `normal` (in the unit form) maps its UVs along: the
/// horizontal one first, as `(axis index, axis index)` into `xyz`: a wall facing ±x runs along
/// z and up, one facing ±z along x and up, a roof or floor along x and z.
pub fn face_axes(normal: Vec3) -> (usize, usize) {
    let a = normal.abs();
    if a.y >= a.x && a.y >= a.z {
        (0, 2)
    } else if a.x >= a.z {
        (2, 1)
    } else {
        (0, 1)
    }
}

/// What a vertex's `UV_0` is multiplied by for an instance of `scale` (m along x, y and z) to
/// give metres along its face: `settlement.wesl`'s `face_uv_scale`.
pub fn face_uv_scale(normal: Vec3, scale: Vec3) -> Vec2 {
    let (a, b) = face_axes(normal);
    Vec2::new(scale[a], scale[b])
}

/// A building's instance transform: its footprint's centre (region-local metres, y the
/// ground's height `ground_m`), its yaw, and the unit form scaled to its footprint and height.
pub fn building_transform(b: &Building, ground_m: f32) -> Transform {
    Transform {
        translation: Vec3::new(
            b.footprint.centre[0] as f32,
            ground_m,
            b.footprint.centre[1] as f32,
        ),
        rotation: Quat::from_rotation_y(b.footprint.yaw as f32),
        scale: Vec3::new(
            2.0 * b.footprint.half[0] as f32,
            b.height_m,
            2.0 * b.footprint.half[1] as f32,
        ),
    }
}

/// A mesh being built: flat-shaded quads and triangles.
#[derive(Default)]
struct Builder {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    colours: Vec<[f32; 4]>,
    indices: Vec<u32>,
    /// The openings drawn on the polygons added next ([`Openings`]).
    openings: Openings,
    /// How high on their building (a share of its height) the windows of those polygons may
    /// reach: `COLOR.g` past the block flag, [`HEAD_CODE`] of it.
    head: f32,
}

/// A wall's window height is coded in `COLOR.g` as this share of it, under the half that would
/// read as the block tier's flag.
pub const HEAD_CODE: f32 = 0.49;

impl Builder {
    /// A planar polygon (convex, counter-clockwise seen from outside) as a fan.
    fn polygon(&mut self, corners: &[Vec3], part: Part, block: bool) {
        let normal = (corners[1] - corners[0])
            .cross(corners[2] - corners[0])
            .normalize();
        let (a, b) = face_axes(normal);
        let base = self.positions.len() as u32;
        // The face's half width along its first axis (its UVs are centred on the axis).
        let half = corners.iter().map(|c| c[a].abs()).fold(0.0f32, f32::max);
        for c in corners {
            self.positions.push(c.to_array());
            self.normals.push(normal.to_array());
            self.uvs.push([c[a], c[b]]);
            self.colours.push([
                part as u8 as f32 / 255.0,
                f32::from(u8::from(block)) + HEAD_CODE * self.head,
                self.openings as u8 as f32 / 255.0,
                half,
            ]);
        }
        for k in 1..corners.len() as u32 - 1 {
            self.indices.extend([base, base + k, base + k + 1]);
        }
    }

    /// An axis-aligned box from `lo` to `hi`, walls of `wall`, top and bottom of `top`.
    fn cuboid(&mut self, lo: Vec3, hi: Vec3, wall: Part, top: Part, block: bool) {
        self.lidded_walls(lo, hi, wall, top, block);
        let v = |x: f32, z: f32| Vec3::new(x, lo.y, z);
        self.polygon(
            &[v(lo.x, lo.z), v(hi.x, lo.z), v(hi.x, hi.z), v(lo.x, hi.z)],
            top,
            block,
        );
    }

    /// A [`cuboid`](Self::cuboid) without its underside, for one that stands on the ground.
    fn lidded_walls(&mut self, lo: Vec3, hi: Vec3, wall: Part, top: Part, block: bool) {
        let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let (x0, y0, z0, x1, y1, z1) = (lo.x, lo.y, lo.z, hi.x, hi.y, hi.z);
        // +x, −x, +z, −z walls (counter-clockwise from outside).
        self.polygon(
            &[v(x1, y0, z1), v(x1, y0, z0), v(x1, y1, z0), v(x1, y1, z1)],
            wall,
            block,
        );
        self.polygon(
            &[v(x0, y0, z0), v(x0, y0, z1), v(x0, y1, z1), v(x0, y1, z0)],
            wall,
            block,
        );
        self.polygon(
            &[v(x0, y0, z1), v(x1, y0, z1), v(x1, y1, z1), v(x0, y1, z1)],
            wall,
            block,
        );
        self.polygon(
            &[v(x1, y0, z0), v(x0, y0, z0), v(x0, y1, z0), v(x1, y1, z0)],
            wall,
            block,
        );
        self.polygon(
            &[v(x0, y1, z0), v(x0, y1, z1), v(x1, y1, z1), v(x1, y1, z0)],
            top,
            block,
        );
    }

    fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colours)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// A square annulus prism: the square of side 1 less the centred square of side `inner`, from
/// 0 to 1, outer walls facing out and inner walls facing the hole, with its `openings` on the
/// outer walls, the outer +z (front) wall and the inner walls.
fn annulus(b: &mut Builder, inner: f32, openings: [Openings; 3], (wall, top): (Part, Part)) {
    let [outer, front, court] = openings;
    let (o, y0, y1) = (0.5, 0.0, 1.0);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    // Outer walls: the door on the +z side, high windows on the rest.
    b.openings = outer;
    b.polygon(
        &[v(o, y0, o), v(o, y0, -o), v(o, y1, -o), v(o, y1, o)],
        wall,
        false,
    );
    b.polygon(
        &[v(-o, y0, -o), v(-o, y0, o), v(-o, y1, o), v(-o, y1, -o)],
        wall,
        false,
    );
    b.openings = front;
    b.polygon(
        &[v(-o, y0, o), v(o, y0, o), v(o, y1, o), v(-o, y1, o)],
        wall,
        false,
    );
    b.openings = outer;
    b.polygon(
        &[v(o, y0, -o), v(-o, y0, -o), v(-o, y1, -o), v(o, y1, -o)],
        wall,
        false,
    );
    court_and_roof(b, inner, court, wall, top);
}

fn court_and_roof(b: &mut Builder, inner: f32, court: Openings, wall: Part, top: Part) {
    let (o, i, y0, y1) = (0.5, inner / 2.0, 0.0, 1.0);
    let v = Vec3::new;
    // Inner walls, facing the courtyard.
    b.openings = court;
    b.polygon(
        &[v(i, y0, -i), v(i, y0, i), v(i, y1, i), v(i, y1, -i)],
        wall,
        false,
    );
    b.polygon(
        &[v(-i, y0, i), v(-i, y0, -i), v(-i, y1, -i), v(-i, y1, i)],
        wall,
        false,
    );
    b.polygon(
        &[v(i, y0, i), v(-i, y0, i), v(-i, y1, i), v(i, y1, i)],
        wall,
        false,
    );
    b.polygon(
        &[v(-i, y0, -i), v(i, y0, -i), v(i, y1, -i), v(-i, y1, -i)],
        wall,
        false,
    );
    // Top and bottom: four quads each, round the hole.
    b.openings = Openings::None;
    for (y, up) in [(y1, true), (y0, false)] {
        let rings = [
            [v(-o, y, -o), v(-o, y, o), v(-i, y, i), v(-i, y, -i)],
            [v(-o, y, o), v(o, y, o), v(i, y, i), v(-i, y, i)],
            [v(o, y, o), v(o, y, -o), v(i, y, -i), v(i, y, i)],
            [v(o, y, -o), v(-o, y, -o), v(-i, y, -i), v(i, y, -i)],
        ];
        for mut q in rings {
            if !up {
                q.reverse();
            }
            b.polygon(&q, top, false);
        }
    }
}

/// The courtyard house: an annulus of rooms under a flat roof.
fn courtyard_house(inner: f32, roof: Part) -> Mesh {
    let mut b = Builder::default();
    annulus(
        &mut b,
        inner,
        [Openings::Windows, Openings::Door, Openings::Courtyard],
        (Part::Wall, roof),
    );
    b.mesh()
}

/// The house: a block under a flat roof sunk within a parapet, one closed solid: the outer
/// walls up to 1, the parapet's top, its inner faces down to the roof, the roof and the floor.
fn house() -> Mesh {
    let mut b = Builder::default();
    let (o, i, top) = (0.5, 0.5 - PARAPET_THICK, 1.0 - PARAPET_HEIGHT);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let wall = Part::Wall;
    b.openings = Openings::Windows;
    b.polygon(
        &[v(o, 0.0, o), v(o, 0.0, -o), v(o, 1.0, -o), v(o, 1.0, o)],
        wall,
        false,
    );
    b.polygon(
        &[v(-o, 0.0, -o), v(-o, 0.0, o), v(-o, 1.0, o), v(-o, 1.0, -o)],
        wall,
        false,
    );
    b.openings = Openings::Door;
    b.polygon(
        &[v(-o, 0.0, o), v(o, 0.0, o), v(o, 1.0, o), v(-o, 1.0, o)],
        wall,
        false,
    );
    b.openings = Openings::Windows;
    b.polygon(
        &[v(o, 0.0, -o), v(-o, 0.0, -o), v(-o, 1.0, -o), v(o, 1.0, -o)],
        wall,
        false,
    );
    // The parapet's inner faces, its top, the roof and the floor: plain.
    b.openings = Openings::None;
    b.polygon(
        &[v(i, top, -i), v(i, top, i), v(i, 1.0, i), v(i, 1.0, -i)],
        wall,
        false,
    );
    b.polygon(
        &[v(-i, top, i), v(-i, top, -i), v(-i, 1.0, -i), v(-i, 1.0, i)],
        wall,
        false,
    );
    b.polygon(
        &[v(i, top, i), v(-i, top, i), v(-i, 1.0, i), v(i, 1.0, i)],
        wall,
        false,
    );
    b.polygon(
        &[v(-i, top, -i), v(i, top, -i), v(i, 1.0, -i), v(-i, 1.0, -i)],
        wall,
        false,
    );
    for q in [
        [v(-o, 1.0, -o), v(-o, 1.0, o), v(-i, 1.0, i), v(-i, 1.0, -i)],
        [v(-o, 1.0, o), v(o, 1.0, o), v(i, 1.0, i), v(-i, 1.0, i)],
        [v(o, 1.0, o), v(o, 1.0, -o), v(i, 1.0, -i), v(i, 1.0, i)],
        [v(o, 1.0, -o), v(-o, 1.0, -o), v(-i, 1.0, -i), v(i, 1.0, -i)],
    ] {
        b.polygon(&q, wall, false);
    }
    b.polygon(
        &[v(-i, top, -i), v(-i, top, i), v(i, top, i), v(i, top, -i)],
        Part::Roof,
        false,
    );
    b.polygon(
        &[v(-o, 0.0, -o), v(o, 0.0, -o), v(o, 0.0, o), v(-o, 0.0, o)],
        wall,
        false,
    );
    b.mesh()
}

/// The shelter: low walls under a gable roof whose ridge runs along x.
fn shelter() -> Mesh {
    gabled(
        SHELTER_EAVES,
        THATCH_THICK,
        Openings::ShelterDoor,
        Openings::None,
    )
}

/// The gabled house: walls of stone, brick or timber up to [`GABLED_EAVES`] under a gable
/// roof of tile or thatch whose ridge runs along x, the doorway on its +z side and windows on
/// the others (Greek and Roman village houses, Europe's and China's, the modern town's).
fn gabled_house() -> Mesh {
    gabled(GABLED_EAVES, TILE_THICK, Openings::Door, Openings::Windows)
}

/// The thatched house: low walls of wattle and daub or timber up to [`THATCH_EAVES`] under a
/// steep thatched gable whose ridge runs along x, the doorway in its +z side, a loft window
/// high in the gables (the Linear Pottery longhouse drawn on a long plot, the medieval
/// cottage and longhouse, the Mapuche ruka).
fn thatched_house() -> Mesh {
    gabled(
        THATCH_EAVES,
        THATCH_THICK,
        Openings::Door,
        Openings::Windows,
    )
}

/// A stilt house: a house of bamboo or planks raised on four corner posts to
/// [`STILT_FLOOR`], walls to [`STILT_EAVES`] under a steep thatched gable whose ridge runs
/// along x (Southeast Asia, Lapita; Waterson 1990). Its door is up a ladder at floor level,
/// which the openings can't draw, so its long walls are plain and the gables carry windows.
fn stilt_house() -> Mesh {
    let mut b = Builder::default();
    gabled_into(
        &mut b,
        STILT_FLOOR,
        STILT_EAVES,
        THATCH_THICK,
        Openings::None,
        Openings::Windows,
        0.0,
    );
    b.openings = Openings::None;
    let (lo, hi) = (0.5 - STILT_POST_INSET - STILT_POST, 0.5 - STILT_POST_INSET);
    for (sx, sz) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
        let (x0, x1) = if sx > 0.0 { (lo, hi) } else { (-hi, -lo) };
        let (z0, z1) = if sz > 0.0 { (lo, hi) } else { (-hi, -lo) };
        b.cuboid(
            Vec3::new(x0, 0.0, z0),
            Vec3::new(x1, STILT_FLOOR, z1),
            Part::Wall,
            Part::Wall,
            false,
        );
    }
    b.mesh()
}

/// The hipped house: a solid measured wing's walls up to [`GABLED_EAVES`], a door on its +z side
/// and windows on every storey, under four slopes of tile up to a short ridge along x. No eaves
/// overhang: its neighbours stand wall to wall with it.
fn hipped_house() -> Mesh {
    let mut b = Builder::default();
    let v = Vec3::new;
    let (o, e, r) = (0.5, GABLED_EAVES, HIP_RIDGE);
    for (openings, wall) in [
        (
            Openings::Door,
            [v(-o, 0., o), v(o, 0., o), v(o, e, o), v(-o, e, o)],
        ),
        (
            Openings::Windows,
            [v(o, 0., -o), v(-o, 0., -o), v(-o, e, -o), v(o, e, -o)],
        ),
        (
            Openings::Windows,
            [v(o, 0., o), v(o, 0., -o), v(o, e, -o), v(o, e, o)],
        ),
        (
            Openings::Windows,
            [v(-o, 0., -o), v(-o, 0., o), v(-o, e, o), v(-o, e, -o)],
        ),
    ] {
        b.openings = openings;
        b.polygon(&wall, Part::Wall, false);
    }
    b.openings = Openings::None;
    b.polygon(
        &[v(-o, e, o), v(o, e, o), v(r, 1., 0.), v(-r, 1., 0.)],
        Part::Roof,
        false,
    );
    b.polygon(
        &[v(o, e, -o), v(-o, e, -o), v(-r, 1., 0.), v(r, 1., 0.)],
        Part::Roof,
        false,
    );
    b.polygon(&[v(o, e, o), v(o, e, -o), v(r, 1., 0.)], Part::Roof, false);
    b.polygon(
        &[v(-o, e, -o), v(-o, e, o), v(-r, 1., 0.)],
        Part::Roof,
        false,
    );
    b.polygon(
        &[v(-o, 0., -o), v(o, 0., -o), v(o, 0., o), v(-o, 0., o)],
        Part::Wall,
        false,
    );
    b.mesh()
}

/// Half a hipped roof's ridge, as a share of the footprint's side along x.
const HIP_RIDGE: f32 = 0.22;
/// How far a gable roof overhangs its walls on every side (share of the footprint's side):
/// eaves along the long walls and verges over the gable ends, about 0.4 m on a 6 m house.
const ROOF_OVERHANG: f32 = 0.06;
/// A gable roof's thickness, as a share of the house's height: tiles or boards on rafters,
/// and thatch about a third of a metre thick.
const TILE_THICK: f32 = 0.035;
const THATCH_THICK: f32 = 0.08;
/// How far a house's walls reach up into its roof, so no seam shows under the eaves.
const ROOF_EMBED: f32 = 0.01;

/// Walls under a gable roof whose ridge runs along x at 1 and whose eaves (the roof's lower
/// edge) are at `e`: the +z wall carrying `front`, the others `rest`. The roof is its own
/// closed slab `thick` deep that overhangs the walls by [`ROOF_OVERHANG`] all round.
fn gabled(e: f32, thick: f32, front: Openings, rest: Openings) -> Mesh {
    let mut b = Builder::default();
    gabled_into(&mut b, 0.0, e, thick, front, rest, 0.0);
    b.mesh()
}

/// [`gabled`] into `b`, its floor raised to `y0`, its +z wall set back `porch` under the roof
/// behind a porch (none at 0): a deck along that side and [`PORCH_POSTS`] posts holding the
/// eaves.
fn gabled_into(
    b: &mut Builder,
    y0: f32,
    e: f32,
    thick: f32,
    front: Openings,
    rest: Openings,
    porch: f32,
) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let w = 0.5 - ROOF_OVERHANG;
    let wf = w - porch;
    // The roof's fall per unit across, and where its underside meets the walls and the ridge.
    let fall = (1.0 - e) / 0.5;
    let under = |z: f32| 1.0 - thick - fall * z + ROOF_EMBED;
    let (top, top_f, apex) = (under(w), under(wf), 1.0 - thick + ROOF_EMBED);
    // Long walls (±z) up into the roof.
    b.openings = front;
    b.polygon(
        &[
            v(-w, y0, wf),
            v(w, y0, wf),
            v(w, top_f, wf),
            v(-w, top_f, wf),
        ],
        Part::Wall,
        false,
    );
    b.openings = rest;
    b.polygon(
        &[v(w, y0, -w), v(-w, y0, -w), v(-w, top, -w), v(w, top, -w)],
        Part::Wall,
        false,
    );
    // Gable ends (±x): pentagons up under the ridge.
    b.polygon(
        &[
            v(w, y0, wf),
            v(w, y0, -w),
            v(w, top, -w),
            v(w, apex, 0.0),
            v(w, top_f, wf),
        ],
        Part::Wall,
        false,
    );
    b.polygon(
        &[
            v(-w, y0, -w),
            v(-w, y0, wf),
            v(-w, top_f, wf),
            v(-w, apex, 0.0),
            v(-w, top, -w),
        ],
        Part::Wall,
        false,
    );
    // The walls' own top, hidden in the roof, and the floor: plain.
    b.openings = Openings::None;
    b.polygon(
        &[
            v(-w, top_f, wf),
            v(w, top_f, wf),
            v(w, apex, 0.0),
            v(-w, apex, 0.0),
        ],
        Part::Roof,
        false,
    );
    b.polygon(
        &[
            v(w, top, -w),
            v(-w, top, -w),
            v(-w, apex, 0.0),
            v(w, apex, 0.0),
        ],
        Part::Roof,
        false,
    );
    b.polygon(
        &[v(-w, y0, -w), v(w, y0, -w), v(w, y0, wf), v(-w, y0, wf)],
        Part::Wall,
        false,
    );
    roof_slab(b, e, thick);
    if porch <= 0.0 {
        return;
    }
    // The porch: its deck from the wall to the eaves' line, and its posts up into the roof.
    let edge = 0.5 - PORCH_POST;
    // (It starts a little inside the wall, so its edges are its own.)
    b.cuboid(
        Vec3::new(-w, y0, wf - ROOF_EMBED),
        Vec3::new(w, y0 + PORCH_DECK, edge),
        Part::Wall,
        Part::Wall,
        false,
    );
    let h = PORCH_POST / 2.0;
    for k in 0..PORCH_POSTS {
        let x = -w + h + (2.0 * (w - h)) * k as f32 / (PORCH_POSTS - 1) as f32;
        let z = edge - 1.5 * h;
        b.cuboid(
            Vec3::new(x - h, y0 + PORCH_DECK, z - h),
            Vec3::new(x + h, under(z - h), z + h),
            Part::Wall,
            Part::Wall,
            false,
        );
    }
}

/// A porch's depth under the roof (share of the footprint), its deck's height and its posts'
/// side (share of the height and footprint) and number: a veranda about 1.3 m deep along a
/// house's front, on four posts.
const PORCH_DEPTH: f32 = 0.2;
const PORCH_DECK: f32 = 0.03;
const PORCH_POST: f32 = 0.035;
const PORCH_POSTS: usize = 4;

/// The porch house's solids, for its colliders: the house behind the porch up into its roof,
/// the deck, the posts, and the roof over the whole footprint from the eaves' underside, so
/// the fly passes between the posts and reaches the front wall. A roof with its eaves at `e`;
/// an upper floor's balcony deck at `upper` (a veranda house's).
fn porch_solids(e: f32, upper: Option<f32>) -> Vec<Solid> {
    let w = 0.5 - ROOF_OVERHANG;
    let wf = w - PORCH_DEPTH;
    let edge = 0.5 - PORCH_POST;
    let h = PORCH_POST / 2.0;
    let mut s = vec![
        Solid::new([0.0, (wf - w) / 2.0], [w, (wf + w) / 2.0], [0.0, 1.0]),
        Solid::new(
            [0.0, (wf - ROOF_EMBED + edge) / 2.0],
            [w, (edge - wf + ROOF_EMBED) / 2.0],
            [0.0, PORCH_DECK],
        ),
        Solid::new([0.0; 2], [0.5; 2], [e - TILE_THICK, 1.0]),
    ];
    if let Some(y) = upper {
        s.push(Solid::new(
            [0.0, (wf - ROOF_EMBED + edge) / 2.0],
            [w, (edge - wf + ROOF_EMBED) / 2.0],
            [y, y + PORCH_DECK],
        ));
    }
    for k in 0..PORCH_POSTS {
        let x = -w + h + (2.0 * (w - h)) * k as f32 / (PORCH_POSTS - 1) as f32;
        s.push(Solid::new([x, edge - 1.5 * h], [h; 2], [0.0, 1.0]));
    }
    s
}

/// The porch house: the gabled house with its front wall set back [`PORCH_DEPTH`] behind a
/// veranda under the eaves, on posts (a present-day suburb's front porch; a Chinese hall's
/// front gallery of columns under the eaves).
fn porch_house() -> Mesh {
    let mut b = Builder::default();
    gabled_into(
        &mut b,
        0.0,
        GABLED_EAVES,
        TILE_THICK,
        Openings::Door,
        Openings::Windows,
        PORCH_DEPTH,
    );
    b.mesh()
}

/// A veranda house's eaves (share of its height): a steep roof of about 45 degrees over two
/// storeys, and its upper floor's height, where the balcony runs along the veranda.
const VERANDA_EAVES: f32 = 0.62;
const VERANDA_FLOOR: f32 = 0.31;

/// The veranda house (the Malagasy highlands' *trano gasy*, from the 1870s): two storeys of
/// brick under a steep gable, the front wall set back [`PORCH_DEPTH`] behind a veranda on
/// columns with a balcony along it at the upper floor (Acquier 1997; Nativel 2005).
fn veranda_house() -> Mesh {
    let mut b = Builder::default();
    gabled_into(
        &mut b,
        0.0,
        VERANDA_EAVES,
        TILE_THICK,
        Openings::Door,
        Openings::Windows,
        PORCH_DEPTH,
    );
    let w = 0.5 - ROOF_OVERHANG;
    let (wf, edge) = (w - PORCH_DEPTH, 0.5 - PORCH_POST);
    b.openings = Openings::None;
    b.cuboid(
        Vec3::new(-w, VERANDA_FLOOR, wf - ROOF_EMBED),
        Vec3::new(w, VERANDA_FLOOR + PORCH_DECK, edge),
        Part::Wall,
        Part::Wall,
        false,
    );
    b.mesh()
}

/// A gable roof over the whole footprint as one closed slab: its slopes from the ridge (along
/// x at 1) down to the eaves at `e` on ±z, `thick` deep, with a fascia along each eave and the
/// slab's ends over the gables.
fn roof_slab(b: &mut Builder, e: f32, thick: f32) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let o = 0.5;
    let (ridge, under) = (1.0, 1.0 - thick);
    let (eave, soffit) = (e, e - thick);
    for d in [1.0f32, -1.0] {
        // The slope on the side d (±z), its underside, and its fascia, wound to face out.
        let mut slope = [
            v(-o, eave, o * d),
            v(o, eave, o * d),
            v(o, ridge, 0.0),
            v(-o, ridge, 0.0),
        ];
        let mut below = [
            v(-o, soffit, o * d),
            v(-o, under, 0.0),
            v(o, under, 0.0),
            v(o, soffit, o * d),
        ];
        let mut fascia = [
            v(-o, soffit, o * d),
            v(o, soffit, o * d),
            v(o, eave, o * d),
            v(-o, eave, o * d),
        ];
        if d < 0.0 {
            for q in [&mut slope, &mut below, &mut fascia] {
                q.reverse();
                q.rotate_right(1);
            }
        }
        b.polygon(&slope, Part::Roof, false);
        b.polygon(&below, Part::Roof, false);
        b.polygon(&fascia, Part::Roof, false);
        // The slab's ends over the gables (±x), one quad each side of the ridge.
        for x in [o, -o] {
            let mut end = [
                v(x, soffit, o * d),
                v(x, under, 0.0),
                v(x, ridge, 0.0),
                v(x, eave, o * d),
            ];
            // Outward: +x seen from +x runs counter-clockwise from the +z side.
            if (x > 0.0) != (d > 0.0) {
                end.reverse();
            }
            b.polygon(&end, Part::Roof, false);
        }
    }
}

/// A present-day tower's plant floor (its share of the height) and its inset from the shaft's
/// walls (its share of the footprint), above the roof of the glazed shaft.
const TOWER_CROWN: f32 = 0.05;
const TOWER_CROWN_INSET: f32 = 0.12;

/// The present-day tower, one closed solid: a shaft of curtain walls, the roof round its plant
/// floor (the roof part), the plant floor's plain walls, its top and the floor.
fn tower() -> Mesh {
    let mut b = Builder::default();
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let shaft = 1.0 - TOWER_CROWN;
    let crown = 0.5 - TOWER_CROWN_INSET;
    for (h, y0, y1, openings) in [
        (0.5, 0.0, shaft, Openings::Curtain),
        (crown, shaft, 1.0, Openings::None),
    ] {
        b.openings = openings;
        b.polygon(
            &[v(h, y0, h), v(h, y0, -h), v(h, y1, -h), v(h, y1, h)],
            Part::Wall,
            false,
        );
        b.polygon(
            &[v(-h, y0, -h), v(-h, y0, h), v(-h, y1, h), v(-h, y1, -h)],
            Part::Wall,
            false,
        );
        b.polygon(
            &[v(-h, y0, h), v(h, y0, h), v(h, y1, h), v(-h, y1, h)],
            Part::Wall,
            false,
        );
        b.polygon(
            &[v(h, y0, -h), v(-h, y0, -h), v(-h, y1, -h), v(h, y1, -h)],
            Part::Wall,
            false,
        );
    }
    b.openings = Openings::None;
    let (o, i, y) = (0.5, crown, shaft);
    for q in [
        [v(-o, y, -o), v(-o, y, o), v(-i, y, i), v(-i, y, -i)],
        [v(-o, y, o), v(o, y, o), v(i, y, i), v(-i, y, i)],
        [v(o, y, o), v(o, y, -o), v(i, y, -i), v(i, y, i)],
        [v(o, y, -o), v(-o, y, -o), v(-i, y, -i), v(i, y, -i)],
    ] {
        b.polygon(&q, Part::Roof, false);
    }
    b.polygon(
        &[v(-i, 1.0, -i), v(-i, 1.0, i), v(i, 1.0, i), v(i, 1.0, -i)],
        Part::Roof,
        false,
    );
    b.polygon(
        &[v(-o, 0.0, -o), v(o, 0.0, -o), v(o, 0.0, o), v(-o, 0.0, o)],
        Part::Wall,
        false,
    );
    b.mesh()
}

/// The present-day block of flats round its yard: the courtyard house's annulus under a flat
/// roof, a glazed window to every room on each floor, inside and out.
fn flats() -> Mesh {
    let mut b = Builder::default();
    annulus(
        &mut b,
        COURTYARD_SHARE,
        [Openings::Flats; 3],
        (Part::Wall, Part::Roof),
    );
    b.mesh()
}

/// The stepped platform, one closed solid: each tier's walls, the terrace round the next tier
/// (the roof part), the top and the floor.
fn stepped() -> Mesh {
    let mut b = Builder::default();
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let half = |k: usize| 0.5 - STEP_INSET * k as f32;
    let rise = 1.0 / STEPS as f32;
    for k in 0..STEPS {
        let (h, y0, y1) = (half(k), k as f32 * rise, (k + 1) as f32 * rise);
        b.polygon(
            &[v(h, y0, h), v(h, y0, -h), v(h, y1, -h), v(h, y1, h)],
            Part::Wall,
            false,
        );
        b.polygon(
            &[v(-h, y0, -h), v(-h, y0, h), v(-h, y1, h), v(-h, y1, -h)],
            Part::Wall,
            false,
        );
        b.polygon(
            &[v(-h, y0, h), v(h, y0, h), v(h, y1, h), v(-h, y1, h)],
            Part::Wall,
            false,
        );
        b.polygon(
            &[v(h, y0, -h), v(-h, y0, -h), v(-h, y1, -h), v(h, y1, -h)],
            Part::Wall,
            false,
        );
        if k + 1 < STEPS {
            // The terrace: four quads round the next tier's foot.
            let (o, i, y) = (h, half(k + 1), y1);
            for q in [
                [v(-o, y, -o), v(-o, y, o), v(-i, y, i), v(-i, y, -i)],
                [v(-o, y, o), v(o, y, o), v(i, y, i), v(-i, y, i)],
                [v(o, y, o), v(o, y, -o), v(i, y, -i), v(i, y, i)],
                [v(o, y, -o), v(-o, y, -o), v(-i, y, -i), v(i, y, -i)],
            ] {
                b.polygon(&q, Part::Roof, false);
            }
        }
    }
    let t = half(STEPS - 1);
    b.polygon(
        &[v(-t, 1.0, -t), v(-t, 1.0, t), v(t, 1.0, t), v(t, 1.0, -t)],
        Part::Roof,
        false,
    );
    b.polygon(
        &[
            v(-0.5, 0.0, -0.5),
            v(0.5, 0.0, -0.5),
            v(0.5, 0.0, 0.5),
            v(-0.5, 0.0, 0.5),
        ],
        Part::Wall,
        false,
    );
    b.mesh()
}

/// The citadel mound: a frustum, its walls battered in by [`MOUND_BATTER`], a flat top.
fn mound() -> Mesh {
    let mut b = Builder::default();
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let (o, t) = (0.5, 0.5 - MOUND_BATTER);
    b.polygon(
        &[v(o, 0.0, o), v(o, 0.0, -o), v(t, 1.0, -t), v(t, 1.0, t)],
        Part::Wall,
        false,
    );
    b.polygon(
        &[v(-o, 0.0, -o), v(-o, 0.0, o), v(-t, 1.0, t), v(-t, 1.0, -t)],
        Part::Wall,
        false,
    );
    b.polygon(
        &[v(-o, 0.0, o), v(o, 0.0, o), v(t, 1.0, t), v(-t, 1.0, t)],
        Part::Wall,
        false,
    );
    b.polygon(
        &[v(o, 0.0, -o), v(-o, 0.0, -o), v(-t, 1.0, -t), v(t, 1.0, -t)],
        Part::Wall,
        false,
    );
    b.polygon(
        &[v(-t, 1.0, -t), v(-t, 1.0, t), v(t, 1.0, t), v(t, 1.0, -t)],
        Part::Roof,
        false,
    );
    b.polygon(
        &[v(-o, 0.0, -o), v(o, 0.0, -o), v(o, 0.0, o), v(-o, 0.0, o)],
        Part::Wall,
        false,
    );
    b.mesh()
}

/// The octagon's corners at height `y`, `scale` of the full size, counter-clockwise seen from
/// above (from +z towards +x), starting at the +z face's corner on the +x side, so the +z face
/// runs from the last corner to the first.
fn octagon(y: f32, scale: f32) -> [Vec3; ROUND_SIDES] {
    let step = std::f32::consts::TAU / ROUND_SIDES as f32;
    let r = 0.5 * scale / (step / 2.0).cos();
    let h = 0.5 * scale;
    std::array::from_fn(|k| {
        let a = (k as f32 + 0.5) * step;
        Vec3::new((r * a.sin()).clamp(-h, h), y, (r * a.cos()).clamp(-h, h))
    })
}

/// The octagon's floor, facing down.
fn octagon_floor(b: &mut Builder, part: Part) {
    let mut ring = octagon(0.0, 1.0);
    ring.reverse();
    b.openings = Openings::None;
    b.polygon(&ring, part, false);
}

/// A hide tent: a cone of hide on poles over an octagon, its doorway on the +z face (the
/// conical tents of the reindeer and steppe hunters, the tipi, the chum; Faegre 1979).
fn hide_tent() -> Mesh {
    let mut b = Builder::default();
    let ring = octagon(0.0, 1.0);
    let apex = Vec3::new(0.0, 1.0, 0.0);
    for k in 0..ROUND_SIDES {
        let next = (k + 1) % ROUND_SIDES;
        // The face from the last corner to the first faces +z: the door.
        b.openings = if next == 0 {
            Openings::ShelterDoor
        } else {
            Openings::None
        };
        b.polygon(&[ring[k], ring[next], apex], Part::Wall, false);
    }
    octagon_floor(&mut b, Part::Wall);
    b.mesh()
}

/// A round house: an octagonal wall of mud, daub or reed up to [`ROUND_EAVES`] under a
/// conical thatch overhanging it to the footprint's edge, its doorway on the +z face (the
/// round houses of the savanna, the Sahel and the Bantu homestead; Denyer 1978).
fn round_house() -> Mesh {
    round_hut(ROUND_WALL, ROUND_EAVES)
}

/// A yurt: a round lattice wall of felt the footprint's full width up to [`YURT_EAVES`],
/// under a low cone of roof poles and felt, its door on the +z face (the Mongol ger, the
/// Kazakh kiyiz üy; Andrews 1999).
fn yurt() -> Mesh {
    round_hut(1.0, YURT_EAVES)
}

/// An octagonal wall `wall` of the footprint's side up to `eaves`, under a cone to the apex
/// at 1 whose foot spans the footprint, closed by the cone's underside where it overhangs
/// the wall; the doorway on the +z face.
fn round_hut(wall: f32, eaves: f32) -> Mesh {
    let mut b = Builder::default();
    round_hut_into(&mut b, wall, eaves);
    b.mesh()
}

/// [`round_hut`]'s faces, added to `b`.
fn round_hut_into(b: &mut Builder, wall: f32, eaves: f32) {
    let foot = octagon(0.0, wall);
    let wall_top = octagon(eaves, wall);
    let eave = octagon(eaves, 1.0);
    let apex = Vec3::new(0.0, 1.0, 0.0);
    for k in 0..ROUND_SIDES {
        let j = (k + 1) % ROUND_SIDES;
        // The face from the last corner to the first faces +z: the door.
        b.openings = if j == 0 {
            Openings::ShelterDoor
        } else {
            Openings::None
        };
        b.polygon(
            &[foot[k], foot[j], wall_top[j], wall_top[k]],
            Part::Wall,
            false,
        );
        b.openings = Openings::None;
        if wall < 1.0 {
            b.polygon(
                &[wall_top[k], wall_top[j], eave[j], eave[k]],
                Part::Roof,
                false,
            );
        }
        b.polygon(&[eave[k], eave[j], apex], Part::Roof, false);
    }
    let mut ring = foot;
    ring.reverse();
    b.polygon(&ring, Part::Wall, false);
}

/// A brush hut: a low dome of bent poles under brush, grass or bark, steep sides drawn in to a
/// rounded top (the wurley and gunyah, the wickiup; Memmott 2007).
fn brush_hut() -> Mesh {
    let mut b = Builder::default();
    let foot = octagon(0.0, 1.0);
    let shoulder = octagon(HUT_SHOULDER_Y, HUT_SHOULDER_IN);
    let apex = Vec3::new(0.0, 1.0, 0.0);
    b.openings = Openings::None;
    for k in 0..ROUND_SIDES {
        let j = (k + 1) % ROUND_SIDES;
        b.polygon(
            &[foot[k], foot[j], shoulder[j], shoulder[k]],
            Part::Roof,
            false,
        );
        b.polygon(&[shoulder[k], shoulder[j], apex], Part::Roof, false);
    }
    octagon_floor(&mut b, Part::Roof);
    b.mesh()
}

/// A pit house: a hipped roof of poles under earth and thatch rising straight from the ground
/// over its sunken floor, the ridge along x (the pit houses of the Jōmon, the Basketmakers and
/// the plateau; Habu 2004; Nabokov & Easton 1989).
fn pit_house() -> Mesh {
    let mut b = Builder::default();
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let r = PIT_RIDGE / 2.0;
    b.openings = Openings::None;
    // The long slopes (±z) and the hipped ends (±x).
    b.polygon(
        &[
            v(-0.5, 0.0, 0.5),
            v(0.5, 0.0, 0.5),
            v(r, 1.0, 0.0),
            v(-r, 1.0, 0.0),
        ],
        Part::Roof,
        false,
    );
    b.polygon(
        &[
            v(0.5, 0.0, -0.5),
            v(-0.5, 0.0, -0.5),
            v(-r, 1.0, 0.0),
            v(r, 1.0, 0.0),
        ],
        Part::Roof,
        false,
    );
    b.polygon(
        &[v(0.5, 0.0, 0.5), v(0.5, 0.0, -0.5), v(r, 1.0, 0.0)],
        Part::Roof,
        false,
    );
    b.polygon(
        &[v(-0.5, 0.0, -0.5), v(-0.5, 0.0, 0.5), v(-r, 1.0, 0.0)],
        Part::Roof,
        false,
    );
    b.polygon(
        &[
            v(-0.5, 0.0, -0.5),
            v(0.5, 0.0, -0.5),
            v(0.5, 0.0, 0.5),
            v(-0.5, 0.0, 0.5),
        ],
        Part::Roof,
        false,
    );
    b.mesh()
}

/// Adds the convex polygon `corners` facing away from `inside` (a point within the solid).
fn outward(b: &mut Builder, mut corners: Vec<Vec3>, inside: Vec3, part: Part) {
    let normal = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
    let mid = corners.iter().copied().sum::<Vec3>() / corners.len() as f32;
    if normal.dot(mid - inside) < 0.0 {
        corners.reverse();
    }
    b.polygon(&corners, part, false);
}

/// A palisade stretch: along x, [`PALISADE_POSTS`] posts side by side, each sharpened to a
/// point over its top [`PALISADE_POINT`] of the height, the wall part all over. Drawn as one
/// wall of the stretch's thickness whose top runs in teeth: each post's point is a ridge
/// across the wall.
fn palisade() -> Mesh {
    let mut b = Builder {
        openings: Openings::None,
        ..Default::default()
    };
    let notch = 1.0 - PALISADE_POINT;
    let face = |b: &mut Builder, corners: Vec<Vec3>, out: Vec3| {
        let mid = corners.iter().copied().sum::<Vec3>() / corners.len() as f32;
        outward(b, corners, mid - out, Part::Wall);
    };
    let x_at = |k: usize| -0.5 + k as f32 / PALISADE_POSTS as f32;
    for k in 0..PALISADE_POSTS {
        let (x0, x1) = (x_at(k), x_at(k + 1));
        let xm = (x0 + x1) / 2.0;
        // Each half post: its two sides up to the slope, and the slope between them.
        for (xa, ya, xb, yb) in [(x0, notch, xm, 1.0), (xm, 1.0, x1, notch)] {
            for z in [-0.5f32, 0.5] {
                face(
                    &mut b,
                    vec![
                        Vec3::new(xa, 0.0, z),
                        Vec3::new(xb, 0.0, z),
                        Vec3::new(xb, yb, z),
                        Vec3::new(xa, ya, z),
                    ],
                    Vec3::Z * z.signum(),
                );
            }
            let up = Vec3::new(-(yb - ya), xb - xa, 0.0).normalize();
            face(
                &mut b,
                vec![
                    Vec3::new(xa, ya, -0.5),
                    Vec3::new(xb, yb, -0.5),
                    Vec3::new(xb, yb, 0.5),
                    Vec3::new(xa, ya, 0.5),
                ],
                up,
            );
            // The foot, cut as the sides are so every edge meets one other.
            face(
                &mut b,
                vec![
                    Vec3::new(xa, 0.0, -0.5),
                    Vec3::new(xb, 0.0, -0.5),
                    Vec3::new(xb, 0.0, 0.5),
                    Vec3::new(xa, 0.0, 0.5),
                ],
                Vec3::NEG_Y,
            );
        }
    }
    // The stretch's ends.
    for x in [-0.5f32, 0.5] {
        face(
            &mut b,
            vec![
                Vec3::new(x, 0.0, -0.5),
                Vec3::new(x, 0.0, 0.5),
                Vec3::new(x, notch, 0.5),
                Vec3::new(x, notch, -0.5),
            ],
            Vec3::X * x.signum(),
        );
    }
    b.mesh()
}

/// A bark longhouse: low walls along x under a round arched roof of bark that runs its whole
/// length, its doors in the end walls (the Haudenosaunee, Wendat, Lenape and Powhatan
/// longhouses, 20–60 m long, 6–7 m wide and as high: Snow 1994; Nabokov & Easton 1989).
fn bark_longhouse() -> Mesh {
    use std::f32::consts::PI;
    let mut b = Builder::default();
    let inside = Vec3::new(0.0, 0.3, 0.0);
    // The cross-section (z, y), from the +z wall's foot over the roof to the −z wall's foot.
    let mut profile = vec![(0.5, 0.0)];
    profile.extend((0..=LONGHOUSE_ARCH_STEPS).map(|k| {
        let a = PI * k as f32 / LONGHOUSE_ARCH_STEPS as f32;
        (
            0.5 * a.cos(),
            LONGHOUSE_WALL + (1.0 - LONGHOUSE_WALL) * a.sin(),
        )
    }));
    profile.push((-0.5, 0.0));
    let at = |x: f32, (z, y): (f32, f32)| Vec3::new(x, y, z);
    b.openings = Openings::None;
    for pair in profile.windows(2) {
        let part = if pair[0].1.min(pair[1].1) > LONGHOUSE_WALL - 1e-4 {
            Part::Roof
        } else {
            Part::Wall
        };
        outward(
            &mut b,
            vec![
                at(-0.5, pair[0]),
                at(0.5, pair[0]),
                at(0.5, pair[1]),
                at(-0.5, pair[1]),
            ],
            inside,
            part,
        );
    }
    // The floor.
    outward(
        &mut b,
        vec![
            at(-0.5, (-0.5, 0.0)),
            at(0.5, (-0.5, 0.0)),
            at(0.5, (0.5, 0.0)),
            at(-0.5, (0.5, 0.0)),
        ],
        inside,
        Part::Wall,
    );
    // The end walls, each with its door.
    b.openings = Openings::ShelterDoor;
    for x in [-0.5, 0.5] {
        outward(
            &mut b,
            profile.iter().map(|&p| at(x, p)).collect(),
            inside,
            Part::Wall,
        );
    }
    b.mesh()
}

/// An earth lodge: a dome of earth and sod over a timber frame, [`LODGE_DEPTH`] of the
/// footprint deep, a flat platform round its smoke hole at the top, its covered entry passage
/// running out to the footprint's +z edge (the Mandan, Hidatsa, Arikara and Pawnee lodges,
/// 10–15 m across: Wilson 1934). Earth all over: every face is the roof part.
fn earth_lodge() -> Mesh {
    let mut b = Builder::default();
    let centre_z = LODGE_DEPTH / 2.0 - 0.5;
    let ring = |y: f32, scale: f32| -> Vec<Vec3> {
        octagon(y, scale)
            .iter()
            .map(|v| Vec3::new(v.x, v.y, v.z * LODGE_DEPTH + centre_z))
            .collect()
    };
    let inside = Vec3::new(0.0, 0.3, centre_z);
    let mut rings = vec![ring(0.0, 1.0)];
    rings.extend(LODGE_RINGS.iter().map(|&(y, s)| ring(y, s)));
    rings.push(ring(1.0, LODGE_TOP));
    b.openings = Openings::None;
    for pair in rings.windows(2) {
        let (lo, hi) = (&pair[0], &pair[1]);
        for k in 0..ROUND_SIDES {
            let j = (k + 1) % ROUND_SIDES;
            outward(&mut b, vec![lo[k], lo[j], hi[j], hi[k]], inside, Part::Roof);
        }
    }
    outward(&mut b, rings[rings.len() - 1].clone(), inside, Part::Roof);
    outward(&mut b, rings[0].clone(), inside, Part::Roof);
    let [half, height, start] = LODGE_PASSAGE;
    b.cuboid(
        Vec3::new(-half, 0.0, start),
        Vec3::new(half, height, 0.5),
        Part::Roof,
        Part::Roof,
        false,
    );
    b.mesh()
}

/// The stone sphere: rings of [`SPHERE_SIDES`] facets at its [`SPHERE_LATITUDES`] between a
/// flat foot and a cap of triangles round the pole, every face wall (the kit's monument
/// stone), flat-shaded as every form is.
pub fn sphere() -> Mesh {
    use std::f32::consts::{FRAC_PI_2, TAU};
    // Just inside the unit footprint, so the equator's rounding stays on it.
    let radius = 0.4999;
    let foot = (2.0 * SPHERE_FOOT - 1.0).asin();
    let ring = |lat: f32| -> Vec<Vec3> {
        (0..SPHERE_SIDES)
            .map(|k| {
                let a = TAU * k as f32 / SPHERE_SIDES as f32;
                Vec3::new(
                    radius * lat.cos() * a.cos(),
                    0.5 + 0.5 * lat.sin(),
                    radius * lat.cos() * a.sin(),
                )
            })
            .collect()
    };
    let mut b = Builder::default();
    // Each face wound to face out from the centre.
    let face = |b: &mut Builder, mut corners: Vec<Vec3>| {
        let normal = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
        let mid = corners.iter().copied().sum::<Vec3>() / corners.len() as f32;
        if normal.dot(mid - Vec3::new(0.0, 0.5, 0.0)) < 0.0 {
            corners.reverse();
        }
        b.polygon(&corners, Part::Wall, false);
    };
    let mut rings = vec![ring(foot)];
    rings.extend(SPHERE_LATITUDES.iter().map(|d| ring(d.to_radians())));
    face(&mut b, rings[0].clone());
    for pair in rings.windows(2) {
        let (lo, hi) = (&pair[0], &pair[1]);
        for k in 0..SPHERE_SIDES {
            let j = (k + 1) % SPHERE_SIDES;
            face(&mut b, vec![lo[k], lo[j], hi[j], hi[k]]);
        }
    }
    let top = rings.last().expect("rings");
    let pole = Vec3::new(0.0, 0.5 + 0.5 * FRAC_PI_2.sin(), 0.0);
    for k in 0..SPHERE_SIDES {
        face(&mut b, vec![top[k], top[(k + 1) % SPHERE_SIDES], pole]);
    }
    b.mesh()
}

/// Low cedar-plank roof and a house post with relief bands alongside the door.
fn plank_house() -> Mesh {
    let mut b = Builder::default();
    gabled_into(
        &mut b,
        0.0,
        0.82,
        TILE_THICK,
        Openings::Door,
        Openings::None,
        0.0,
    );
    for (lo, hi, width) in [(0.0, 0.79, 0.039), (0.34, 0.42, 0.05), (0.65, 0.75, 0.048)] {
        b.cuboid(
            Vec3::new(0.24 - width, lo, 0.454 - width * 0.7),
            Vec3::new(0.24 + width, hi, 0.454 + width * 0.7),
            Part::Wall,
            Part::Wall,
            false,
        );
    }
    b.mesh()
}

/// Terraced masonry rooms with a roof-access ladder on the lower terrace.
fn pueblo_block() -> Mesh {
    let mut b = Builder::default();
    let mut room = |lo, hi| b.cuboid(lo, hi, Part::Wall, Part::Roof, false);
    room(Vec3::new(-0.5, 0.0, -0.5), Vec3::new(0.5, 0.48, 0.5));
    room(Vec3::new(-0.5, 0.48, -0.5), Vec3::new(0.30, 0.92, 0.03));
    for x in [-0.12, 0.02] {
        room(Vec3::new(x, 0.48, 0.055), Vec3::new(x + 0.018, 1.0, 0.073));
    }
    for y in [0.55, 0.65, 0.75, 0.85] {
        room(
            Vec3::new(-0.12, y, 0.056),
            Vec3::new(0.038, y + 0.016, 0.072),
        );
    }
    b.mesh()
}

/// The pueblo court's solids ([`pueblo_court`]): its row of rooms, and the kiva.
const PUEBLO_COURT: [Solid; 2] = [
    Solid::new([0.0, -0.31], [0.5, 0.19], [0.0, 1.0]),
    Solid::new([0.0, 0.19], [0.275; 2], [0.0, 0.18]),
];

/// A plaza kiva with a central roof opening in front of a row of rooms.
fn pueblo_court() -> Mesh {
    let mut b = Builder::default();
    b.cuboid(
        Vec3::new(-0.5, 0.0, -0.5),
        Vec3::new(0.5, 1.0, -0.12),
        Part::Wall,
        Part::Roof,
        false,
    );
    let ring = |y, scale| octagon(y, scale).map(|p| p + Vec3::Z * 0.19);
    let foot = ring(0.0, 0.55);
    let roof = ring(0.18, 0.55);
    let opening = ring(0.18, 0.13);
    let floor = ring(0.03, 0.13);
    // Follow the exterior up, across the roof and down the open hatch.
    for (low, high, part) in [
        (&foot, &roof, Part::Wall),
        (&roof, &opening, Part::Roof),
        (&opening, &floor, Part::Wall),
    ] {
        for i in 0..ROUND_SIDES {
            let j = (i + 1) % ROUND_SIDES;
            b.polygon(&[low[i], low[j], high[j], high[i]], part, false);
        }
    }
    let mut bottom = foot;
    bottom.reverse();
    b.polygon(&bottom, Part::Wall, false);
    b.polygon(&floor, Part::Roof, false);
    b.mesh()
}

/// Every mesh, in [`MESHES`] order (the roles' own first, in [`FORMS`] order).
pub fn form_meshes() -> Vec<Mesh> {
    let mut shapes = vec![
        courtyard_house(COURTYARD_SHARE, Part::Roof),
        house(),
        shelter(),
        stepped(),
        mound(),
        sphere(),
        palisade(),
        hide_tent(),
        brush_hut(),
        pit_house(),
        gabled_house(),
        thatched_house(),
        round_house(),
        yurt(),
        stilt_house(),
        tower(),
        flats(),
        porch_house(),
        bark_longhouse(),
        earth_lodge(),
        plank_house(),
        pueblo_block(),
        pueblo_court(),
        veranda_house(),
    ];
    shapes.extend(Design::ALL.iter().copied().map(regional::mesh));
    shapes.push(regional::mesh(Design::SlabFlats));
    shapes.push(courtyard_house(SMALL_SHARE, Part::Roof));
    // The whitewash continues over the broad flat terrace.
    shapes.push(courtyard_house(LARGE_SHARE, Part::Wall));
    shapes.push(hipped_house());
    shapes
}

/// A chimney stack ([`crate::chimneys`]), a unit wide, deep and high: masonry is its wall, and its
/// clay pot its roof.
pub fn chimney_mesh() -> Mesh {
    let mut b = Builder::default();
    for (middle, size, pot) in crate::tile_types::PARTS {
        let (middle, half) = (Vec3::from(middle), Vec3::from(size) / 2.0);
        let part = if pot { Part::Roof } else { Part::Wall };
        b.cuboid(middle - half, middle + half, part, part, false);
    }
    b.mesh()
}

/// Polygon surveys batch many buildings into a single mesh. Give each wall
/// its own coordinates in metres, including diagonal edges and inner rings.
/// The negative height in COLOR.g distinguishes these from instanced forms.
/// COLOR.r/b/a store the seed, metro material index and half width.
#[derive(Default)]
pub struct SurveyWalls(Builder);

/// A wall's two triangles, by its corners.
const WALL_INDICES: [u32; 6] = [0, 1, 2, 0, 2, 3];

impl SurveyWalls {
    pub fn push(&mut self, corners: [Vec3; 4], base: f32, seed: u32, material: u16) {
        let [a, b, c, d] = corners;
        let half = 0.5 * a.distance(d);
        let height = b.y - base;
        let Some(normal) = (b - a).cross(c - a).try_normalize() else {
            return;
        };
        let start = self.0.positions.len() as u32;
        for (p, x) in [(a, -half), (b, -half), (c, half), (d, half)] {
            self.0.positions.push(p.to_array());
            self.0.normals.push(normal.to_array());
            self.0.uvs.push([x, p.y - base]);
            self.0
                .colours
                .push([(seed & 0xffffff) as f32, -height, f32::from(material), half]);
        }
        self.0.indices.extend(WALL_INDICES.map(|i| start + i));
    }

    /// How many walls there are.
    pub fn len(&self) -> usize {
        self.0.indices.len() / WALL_INDICES.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.indices.is_empty()
    }

    /// Shows the `walls` of a `mesh` made of these, or hides them.
    pub fn show(mesh: &mut Mesh, walls: std::ops::Range<usize>, shown: bool) {
        let Some(Indices::U32(all)) = mesh.indices_mut() else {
            return;
        };
        for wall in walls {
            let from = wall * WALL_INDICES.len();
            let Some(own) = all.get_mut(from..from + WALL_INDICES.len()) else {
                return;
            };
            for (index, k) in own.iter_mut().zip(WALL_INDICES) {
                *index = 4 * wall as u32 + if shown { k } else { 0 };
            }
        }
    }

    pub fn finish(self) -> Option<Mesh> {
        (!self.0.positions.is_empty()).then(|| self.0.mesh())
    }
}

/// The block and far tiers' box: the unit footprint up to 1, every face the roof part, flagged
/// as the block (mean colours).
pub fn block_mesh() -> Mesh {
    let mut b = Builder::default();
    b.cuboid(
        Vec3::new(-0.5, 0.0, -0.5),
        Vec3::new(0.5, 1.0, 0.5),
        Part::Roof,
        Part::Roof,
        true,
    );
    b.mesh()
}

/// A porch house at aerial distances. Keep the gable silhouette and the block
/// tier's shading and fade, dropping the porch and posts. Keep the door and window codes.
pub fn detached_mesh() -> Mesh {
    let mut b = Builder::default();
    gabled_into(
        &mut b,
        0.,
        GABLED_EAVES,
        TILE_THICK,
        Openings::Door,
        Openings::Windows,
        0.,
    );
    for colour in &mut b.colours {
        colour[1] = 1.;
    }
    b.mesh()
}

/// The most triangles a form may have and still be drawn as itself in the middle band.
const AERIAL_TRIANGLES: usize = 50;

/// The houses of a city's middle band, between the full houses and the street blocks, by their
/// form's index in [`MESHES`]: each its own walls, roof and court, without the undersides nobody
/// sees from above, flagged as the block tier (mean colours). A form with too much carpentry for
/// a whole city keeps only its outline. The forms a box stands in for well have none: the round
/// ones, the present day's flat-roofed blocks and the town houses with their own.
///
/// Tony, 2026-12-23, of 1820 London: "most of the buildings looking like featureless boxes".
pub fn aerial_meshes() -> Vec<(u16, Mesh)> {
    let forms = form_meshes();
    let named = |name| MESHES.iter().position(|m| *m == name).unwrap_or_default();
    let own = TOWN_HOUSES.map(regional_index);
    (0u16..)
        .zip(&forms)
        .filter(|(at, _)| {
            !own.contains(at)
                && !matches!(MESHES[usize::from(*at)], "flats" | "low_rise" | "SlabFlats")
        })
        .filter_map(|(at, form)| {
            let skyline = Skyline::over(at, false)?;
            let triangles = form.indices().map_or(0, |i| i.len() / 3);
            let drawn = if triangles <= AERIAL_TRIANGLES {
                form.clone()
            } else if skyline == Skyline::Pitched {
                detached_mesh()
            } else {
                forms[named("house")].clone()
            };
            // The Andes' walled compounds are blank outside.
            let blank = MESHES[usize::from(at)] == "Kancha";
            Some((at, seen_from_above(drawn, blank)))
        })
        .collect()
}

/// `form` without the faces that look down, flagged as the block tier, its walls coded
/// [`Openings::AerialWall`] unless it is `blank` outside.
fn seen_from_above(mut form: Mesh, blank: bool) -> Mesh {
    use bevy_mesh::VertexAttributeValues::{Float32x3, Float32x4};
    let up: Vec<f32> = match form.attribute(Mesh::ATTRIBUTE_NORMAL) {
        Some(Float32x3(normals)) => normals.iter().map(|n| n[1]).collect(),
        _ => return form,
    };
    if let Some(indices) = form.indices() {
        let all: Vec<u32> = indices.iter().map(|i| i as u32).collect();
        let kept = all
            .as_chunks::<3>()
            .0
            .iter()
            .filter(|t| up[t[0] as usize] >= -0.5)
            .flatten()
            .copied()
            .collect();
        form.insert_indices(Indices::U32(kept));
    }
    if let Some(Float32x4(colours)) = form.attribute_mut(Mesh::ATTRIBUTE_COLOR) {
        for (c, up) in colours.iter_mut().zip(&up) {
            let wall = c[0] == f32::from(Part::Wall as u8) && up.abs() < 0.5;
            let code = if wall && !blank {
                Openings::AerialWall
            } else {
                Openings::None
            };
            c[1] = 1.0;
            c[2] = f32::from(code as u8) / 255.0;
        }
    }
    form
}

/// The meshes whose block tier is [`round_block_mesh`], not the box: round houses and yurts.
pub const ROUND_BLOCK_MESHES: [&str; 2] = ["round_house", "yurt"];

/// A round house at aerial distances (owner, 2026-12-21: Great Zimbabwe's huts turned to boxes
/// past the full range): [`round_house`]'s wall and cone, flagged as the block tier (mean
/// colours, no doorway), so a homestead's huts keep their cones out to the block range.
pub fn round_block_mesh() -> Mesh {
    let mut b = Builder::default();
    round_hut_into(&mut b, ROUND_WALL, ROUND_EAVES);
    for colour in &mut b.colours {
        colour[1] = 1.;
        colour[2] = 0.;
    }
    b.mesh()
}

/// A city street block's box (city fabric, the middle band): [`block_mesh`] with its top
/// flagged [`Openings::CityBlock`], so the shader draws its houses' roofs and yards there.
pub fn city_block_mesh() -> Mesh {
    let mut b = Builder::default();
    b.cuboid(
        Vec3::new(-0.5, 0.0, -0.5),
        Vec3::new(0.5, 1.0, 0.5),
        Part::Roof,
        Part::Roof,
        true,
    );
    // The top is the cuboid's fifth face: four corners after the four walls'.
    let top = 4 * 4;
    for c in &mut b.colours[..top] {
        c[2] = Openings::Windows as u8 as f32 / 255.0;
    }
    for c in &mut b.colours[top..top + 4] {
        c[2] = Openings::CityBlock as u8 as f32 / 255.0;
    }
    b.mesh()
}

/// A raised building's mud-brick platform: the unit footprint up to 1, brick sides with nothing
/// painted on them, a roof-part top (the beaten floor round the house).
pub fn platform_mesh() -> Mesh {
    let mut b = Builder::default();
    b.cuboid(
        Vec3::new(-0.5, 0.0, -0.5),
        Vec3::new(0.5, 1.0, 0.5),
        Part::Wall,
        Part::Roof,
        false,
    );
    b.mesh()
}

/// The foundation a building on a slope stands on, a unit box of plain wall; `block` for the
/// block tier's.
pub fn foundation_mesh(block: bool) -> Mesh {
    let mut b = Builder {
        openings: Openings::Foundation,
        ..Default::default()
    };
    b.cuboid(
        Vec3::new(-0.5, 0.0, -0.5),
        Vec3::new(0.5, 1.0, 0.5),
        Part::Wall,
        Part::Wall,
        block,
    );
    b.mesh()
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use bevy_mesh::VertexAttributeValues;

    use super::*;

    fn attribute3(mesh: &Mesh, a: bevy_mesh::MeshVertexAttribute) -> Vec<Vec3> {
        match mesh.attribute(a) {
            Some(VertexAttributeValues::Float32x3(v)) => v.iter().map(|p| Vec3::from(*p)).collect(),
            _ => panic!("no attribute"),
        }
    }

    /// An open form's solids hold everything it draws, so its colliders leave none of it out.
    #[test]
    fn open_forms_solids_hold_all_they_draw() {
        let mut forms = 0;
        for (i, mesh) in form_meshes().iter().enumerate() {
            let Some(solids) = open_solids(i as u16) else {
                continue;
            };
            let design = MESHES[i];
            forms += 1;
            for v in attribute3(mesh, Mesh::ATTRIBUTE_POSITION) {
                let held = solids.iter().any(|s| {
                    let (sin, cos) = s.turn.sin_cos();
                    let [dx, dz] = [v.x - s.centre[0], v.z - s.centre[1]];
                    // Along the solid's own x (cos, −sin) and z (sin, cos) axes.
                    let local = [dx * cos - dz * sin, dx * sin + dz * cos];
                    (0..2).all(|k| local[k].abs() <= s.half[k] + 1e-4)
                        && (s.y[0] - 1e-4..=s.y[1] + 1e-4).contains(&v.y)
                });
                assert!(held, "{design:?}: {v:?} outside its solids");
            }
        }
        assert_eq!(forms, 24);
    }

    fn triangles(mesh: &Mesh) -> Vec<[usize; 3]> {
        let Some(Indices::U32(i)) = mesh.indices() else {
            panic!("no indices")
        };
        i.chunks(3)
            .map(|t| [t[0] as usize, t[1] as usize, t[2] as usize])
            .collect()
    }

    #[test]
    fn surveyed_wall_uvs_follow_the_edge_and_start_above_the_foundation() {
        let mut walls = SurveyWalls::default();
        let a = Vec3::new(12., 4., -7.);
        let b = a + Vec3::Y * 11.;
        let edge = Vec3::new(6., 0., 8.);
        walls.push([a, b, b, a], 5., 0, 0);
        walls.push([a, b, b + edge, a + edge], 5., 0xab123456, 3);
        let mesh = walls.finish().unwrap();
        assert_eq!(triangles(&mesh), [[0, 1, 2], [0, 2, 3]]);
        let Some(VertexAttributeValues::Float32x2(uv)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("missing face coordinates");
        };
        assert_eq!(uv, &[[-5., -1.], [-5., 10.], [5., 10.], [5., -1.]]);
        let Some(VertexAttributeValues::Float32x4(c)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("missing wall metadata");
        };
        assert_eq!(c, &[[0x123456 as f32, -10., 3., 5.]; 4]);
    }

    #[test]
    fn distant_detached_houses_keep_front_doors_and_side_windows_off_the_roof() {
        let mesh = detached_mesh();
        let Some(VertexAttributeValues::Float32x4(c)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("missing openings");
        };
        let mut sides = 0;
        for (colour, normal) in c.iter().zip(attribute3(&mesh, Mesh::ATTRIBUTE_NORMAL)) {
            let expected = if colour[0] == 0. && normal.y.abs() < 0.01 {
                sides += 1;
                if normal.z > 0.99 {
                    Openings::Door
                } else {
                    Openings::Windows
                }
            } else {
                Openings::None
            };
            assert_eq!(colour[1], 1.);
            assert_eq!((colour[2] * 255.).round() as u8, expected as u8);
        }
        assert_eq!(sides, 18);
    }

    fn all_meshes() -> Vec<(String, Mesh)> {
        let mut out: Vec<(String, Mesh)> = MESHES
            .iter()
            .zip(form_meshes())
            .map(|(f, m)| (f.to_string(), m))
            .collect();
        out.push(("block".to_string(), block_mesh()));
        out.push(("round block".to_string(), round_block_mesh()));
        out.push(("platform".to_string(), platform_mesh()));
        out
    }

    /// A round house's block tier keeps its wall and cone (the full mesh's positions), every
    /// vertex flagged as the block tier and nothing painted on it.
    #[test]
    fn the_round_block_is_the_round_house_in_mean_colours() {
        let block = round_block_mesh();
        let full = &form_meshes()[mesh_index("round_house").unwrap()];
        assert_eq!(
            attribute3(&block, Mesh::ATTRIBUTE_POSITION),
            attribute3(full, Mesh::ATTRIBUTE_POSITION)
        );
        let Some(VertexAttributeValues::Float32x4(c)) = block.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("no colours")
        };
        assert!(c.iter().all(|c| c[1] == 1.0 && c[2] == 0.0));
        // Both parts, so the wall and the thatch keep their own mean colours.
        for part in [Part::Wall, Part::Roof] {
            assert!(c.iter().any(|c| (c[0] * 255.0).round() as u8 == part as u8));
        }
        assert!(ROUND_BLOCK_MESHES.iter().all(|m| mesh_index(m).is_some()));
    }

    /// Every edge (by position) is met by exactly one triangle in each direction.
    #[test]
    fn every_form_is_closed() {
        for (name, mesh) in all_meshes() {
            let p = attribute3(&mesh, Mesh::ATTRIBUTE_POSITION);
            let key = |v: Vec3| (v * 1e4).round().as_ivec3().to_array();
            let mut edges: HashMap<([i32; 3], [i32; 3]), i32> = HashMap::new();
            for t in triangles(&mesh) {
                for k in 0..3 {
                    let (a, b) = (key(p[t[k]]), key(p[t[(k + 1) % 3]]));
                    *edges.entry((a, b)).or_default() += 1;
                }
            }
            // Split edges (a long edge met by two shorter ones) would break this; the forms have
            // none.
            for (&(a, b), &n) in &edges {
                assert_eq!(n, 1, "{name}: edge {a:?}→{b:?} used {n} times");
                assert_eq!(
                    edges.get(&(b, a)),
                    Some(&1),
                    "{name}: edge {a:?}→{b:?} open"
                );
            }
        }
    }

    /// Positive volume (outward winding), every vertex normal along its triangle's winding, and
    /// the triangle cap.
    #[test]
    fn every_form_has_positive_volume_and_outward_normals() {
        for (name, mesh) in all_meshes() {
            let p = attribute3(&mesh, Mesh::ATTRIBUTE_POSITION);
            let n = attribute3(&mesh, Mesh::ATTRIBUTE_NORMAL);
            let tris = triangles(&mesh);
            // A pair of houses under one roof has more to draw than one.
            let pair = if name == Design::BayPair.name() {
                40
            } else {
                0
            };
            assert!(
                tris.len() <= MAX_FORM_TRIANGLES + pair,
                "{name}: {}",
                tris.len()
            );
            let volume: f32 = tris
                .iter()
                .map(|t| p[t[0]].dot(p[t[1]].cross(p[t[2]])) / 6.0)
                .sum();
            // The stockyard is an open post-and-rail fence, thin by design.
            let least = if name == Design::Stockyard.name() {
                0.002
            } else {
                0.1
            };
            assert!(volume > least && volume <= 1.0 + 1e-4, "{name}: {volume}");
            for t in &tris {
                let w = (p[t[1]] - p[t[0]]).cross(p[t[2]] - p[t[0]]).normalize();
                for &k in t {
                    assert!(n[k].dot(w) > 0.999, "{name}: {:?} vs {w:?}", n[k]);
                }
            }
            // Everything on the unit footprint, from the ground up to 1.
            for v in &p {
                assert!(v.x.abs() <= 0.5 && v.z.abs() <= 0.5 && (0.0..=1.0).contains(&v.y));
            }
        }
        // Geometry and collision wings must agree about the area left open.
        let shapes = form_meshes();
        for id in [0, SMALL_COURT, LIME_TERRACE] {
            let mesh = &shapes[usize::from(id)];
            let p = attribute3(mesh, Mesh::ATTRIBUTE_POSITION);
            let volume: f32 = triangles(mesh)
                .iter()
                .map(|t| p[t[0]].dot(p[t[1]].cross(p[t[2]])) / 6.0)
                .sum();
            let share = courtyard_share(id).unwrap();
            assert!((volume - (1.0 - share * share)).abs() < 1e-5);
        }
    }

    /// UVs times the instance's scale along the face's axes are metres on the face: for any
    /// building size, two vertices of an axis-aligned face are as far apart in those UVs as in
    /// the world.
    #[test]
    fn uvs_are_world_scale() {
        let scale = Vec3::new(7.5, 3.2, 11.0);
        for (name, mesh) in all_meshes() {
            let p = attribute3(&mesh, Mesh::ATTRIBUTE_POSITION);
            let n = attribute3(&mesh, Mesh::ATTRIBUTE_NORMAL);
            let Some(VertexAttributeValues::Float32x2(uv)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
            else {
                panic!("{name}: no UVs")
            };
            let mut checked = 0;
            for t in triangles(&mesh) {
                let normal = n[t[0]];
                // Axis-aligned faces only (a mound's battered walls lean a little).
                if normal.abs().max_element() < 1.0 - 1e-6 {
                    continue;
                }
                let s = face_uv_scale(normal, scale);
                for (a, b) in [(t[0], t[1]), (t[1], t[2])] {
                    let world = ((p[a] - p[b]) * scale).length();
                    let in_uv = ((Vec2::from(uv[a]) - Vec2::from(uv[b])) * s).length();
                    assert!((world - in_uv).abs() < 1e-4, "{name}: {world} vs {in_uv}");
                    checked += 1;
                }
            }
            assert!(checked > 0, "{name}");
        }
    }

    /// A school's walls end on a whole storey of its classroom windows (`settlement.wesl` lays
    /// them about four metres apart on the form's whole height) at every height it is built.
    #[test]
    fn a_schools_eaves_stand_on_a_whole_storey() {
        for (design, heights) in [
            (Design::School, [7.0, 8.0]),
            (Design::BoardSchool, [22.5, 25.5]),
            (Design::WoodenSchool, [10.8, 11.8]),
            (Design::SchoolFront, [12.0, 16.0]),
            (Design::SchoolWing, [4.0, 24.0]),
        ] {
            let mesh = regional::mesh(design);
            let p = attribute3(&mesh, Mesh::ATTRIBUTE_POSITION);
            let Some(VertexAttributeValues::Float32x4(c)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
            else {
                panic!("no colours")
            };
            let mut walls = 0;
            for (at, c) in p.iter().zip(c) {
                if (c[2] * 255.0).round() as u8 != Openings::Classrooms as u8 {
                    continue;
                }
                walls += 1;
                for height in heights {
                    let storeys = at.y * (height / 4.0f32).round();
                    let over = storeys - storeys.round();
                    assert!(
                        (-1e-3..0.05).contains(&over),
                        "{design:?} {height}: {storeys}"
                    );
                }
            }
            assert!(walls >= 16, "{design:?}");
        }
    }

    /// The openings each face carries (COLOR.b × 255) and its half width (COLOR.a): the door on
    /// a house's +z wall, windows on its other outer walls and round the courtyard, nothing on
    /// roofs, parapets, floors or the block, and a reed shelter's door with no windows.
    #[test]
    fn walls_carry_their_openings() {
        let faces = |mesh: &Mesh| -> Vec<(Vec3, f32, u8, f32)> {
            let p = attribute3(mesh, Mesh::ATTRIBUTE_POSITION);
            let n = attribute3(mesh, Mesh::ATTRIBUTE_NORMAL);
            let Some(VertexAttributeValues::Float32x4(c)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
            else {
                panic!("no colours")
            };
            (0..p.len())
                .map(|k| {
                    (
                        n[k],
                        p[k].x.abs().max(p[k].z.abs()),
                        (c[k][2] * 255.0).round() as u8,
                        c[k][3],
                    )
                })
                .collect()
        };
        let [courtyard, house, shelter] = [&form_meshes()[0], &form_meshes()[1], &form_meshes()[2]];
        for (name, mesh) in [("courtyard", courtyard), ("house", house)] {
            for (n, r, code, half) in faces(mesh) {
                let outer = r > 0.499 && n.y.abs() < 0.5;
                let expected = if !outer {
                    None
                } else if n.z > 0.5 {
                    Some(Openings::Door)
                } else {
                    Some(Openings::Windows)
                };
                match expected {
                    Some(o) => {
                        assert_eq!(code, o as u8, "{name}: {n:?}");
                        assert!((half - 0.5).abs() < 1e-6, "{name}: {half}");
                    }
                    None if name == "courtyard" && n.y.abs() < 0.5 => {
                        // Inner walls, facing the courtyard.
                        assert_eq!(code, Openings::Courtyard as u8);
                        assert!((half - COURTYARD_SHARE / 2.0).abs() < 1e-6, "{half}");
                    }
                    None => assert_eq!(code, Openings::None as u8, "{name}: {n:?} at {r}"),
                }
            }
        }
        for (n, r, code, _) in faces(shelter) {
            // The door wall, inside the roof's overhang (its fascia faces +z too).
            let door = n.z > 0.99 && r < 0.5 - ROOF_OVERHANG + 1e-6;
            let expected = if door {
                Openings::ShelterDoor
            } else {
                Openings::None
            };
            assert_eq!(code, expected as u8, "shelter: {n:?}");
        }
        assert!(faces(&block_mesh()).iter().all(|f| f.2 == 0));
        // The tower's shaft is glazed on every side, its plant floor and roofs plain; the flats
        // have windows on every wall, inside and out.
        let all = form_meshes();
        let mesh = |name| &all[mesh_index(name).unwrap()];
        for (n, r, code, _) in faces(mesh("tower")) {
            let shaft = r > 0.499 && n.y.abs() < 0.5;
            let expected = if shaft {
                Openings::Curtain
            } else {
                Openings::None
            };
            assert_eq!(code, expected as u8, "tower: {n:?} at {r}");
        }
        let low_rise = mesh("low_rise");
        assert!(courtyard_share(LOW_RISE_MESH).is_none());
        assert_eq!(triangles(low_rise).len(), 12);
        for (n, _, code, _) in faces(low_rise) {
            if n.y.abs() < 0.5 {
                assert_eq!(code, Openings::Flats as u8);
            }
        }
        for (n, _, code, _) in faces(mesh("flats")) {
            let wall = n.y.abs() < 0.5;
            let expected = if wall {
                Openings::Flats
            } else {
                Openings::None
            };
            assert_eq!(code, expected as u8, "flats: {n:?}");
        }
    }

    #[test]
    fn faces_map_along_their_own_axes() {
        assert_eq!(face_axes(Vec3::X), (2, 1));
        assert_eq!(face_axes(Vec3::NEG_Z), (0, 1));
        assert_eq!(face_axes(Vec3::Y), (0, 2));
        assert_eq!(
            face_uv_scale(Vec3::Z, Vec3::new(2.0, 3.0, 4.0)),
            Vec2::new(2.0, 3.0)
        );
        assert_eq!(form_index(FORM_SHELTER), 2);
        assert_eq!(form_index(FORM_STEPPED), 3);
        assert_eq!(form_index(FORM_MOUND), 4);
        assert_eq!(form_index(FormId(99)), 1);
        // The roles' meshes come first, under their own names.
        for (k, &f) in FORMS.iter().enumerate() {
            assert_eq!(form_index(f), k);
        }
        assert_eq!(mesh_index("shelter"), Some(2));
        assert_eq!(form_index(FORM_SPHERE), 5);
        assert_eq!(mesh_index("sphere"), Some(5));
        assert_eq!(form_index(FORM_PALISADE), 6);
        assert_eq!(mesh_index("palisade"), Some(6));
        assert_eq!(mesh_index("hide_tent"), Some(7));
        assert_eq!(mesh_index("glass_tower"), None);
        assert_eq!(form_meshes().len(), MESHES.len());
    }

    /// The camps' round forms: a tent's door on its +z face only, nothing painted on a hut or a
    /// pit house; every face of a tent the wall part (its hide) and of a hut or a pit house the
    /// roof part (brush, earth and thatch to the ground).
    #[test]
    fn the_camp_forms_carry_their_parts_and_door() {
        for (name, door_faces, part) in [
            ("hide_tent", 1, Part::Wall),
            ("brush_hut", 0, Part::Roof),
            ("pit_house", 0, Part::Roof),
        ] {
            let mesh = &form_meshes()[mesh_index(name).unwrap()];
            let n = attribute3(mesh, Mesh::ATTRIBUTE_NORMAL);
            let Some(VertexAttributeValues::Float32x4(c)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
            else {
                panic!("no colours")
            };
            let mut doors = std::collections::HashSet::new();
            for (k, c) in c.iter().enumerate() {
                assert_eq!((c[0] * 255.0).round() as u8, part as u8, "{name}");
                if (c[2] * 255.0).round() as u8 == Openings::ShelterDoor as u8 {
                    assert!(n[k].z > 0.5 && n[k].y > 0.0, "{name}: {:?}", n[k]);
                    doors.insert((n[k] * 1e3).round().as_ivec3().to_array());
                }
            }
            assert_eq!(doors.len(), door_faces, "{name}");
        }
    }

    /// The gabled house: its doorway on the +z wall, windows on the other walls, the roof
    /// the roof part with nothing painted on it, and its eaves at [`GABLED_EAVES`] out at the
    /// footprint's edge.
    /// The porch house's door wall stands back under the roof behind a deck and posts that
    /// reach up into the eaves, all inside its plot.
    #[test]
    fn only_a_low_house_keeps_its_porch() {
        let porch = mesh_index("porch_house").unwrap() as u16;
        let flats = mesh_index("flats").unwrap() as u16;
        // The tallest suburban house is 8.4 m; Kitchener's terraces stood 15 m on their posts.
        assert_eq!(at_height(porch, 8.4), porch);
        assert_eq!(at_height(porch, 15.0), LOW_RISE_MESH);
        assert_eq!(at_height(flats, 15.0), flats);
    }

    #[test]
    fn the_porch_house_has_a_deck_and_posts_under_its_eaves() {
        let mesh = &form_meshes()[mesh_index("porch_house").unwrap()];
        let n = attribute3(mesh, Mesh::ATTRIBUTE_NORMAL);
        let p = attribute3(mesh, Mesh::ATTRIBUTE_POSITION);
        let Some(VertexAttributeValues::Float32x4(c)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("no colours")
        };
        let front = 0.5 - ROOF_OVERHANG - PORCH_DEPTH;
        let door: Vec<_> = (0..p.len())
            .filter(|&k| (c[k][2] * 255.0).round() as u8 == Openings::Door as u8)
            .collect();
        assert!(!door.is_empty());
        assert!(
            door.iter()
                .all(|&k| (p[k].z - front).abs() < 1e-6 && n[k].z > 0.99)
        );
        // Posts: wall faces near the eaves' line that rise above the deck.
        let posts = (0..p.len())
            .filter(|&k| p[k].z > 0.44 && p[k].y > 0.5 && n[k].y.abs() < 0.5)
            .count();
        assert!(posts >= 4 * PORCH_POSTS, "{posts}");
    }

    #[test]
    fn the_gabled_house_has_its_door_windows_and_tile_roof() {
        let mesh = &form_meshes()[mesh_index("gabled_house").unwrap()];
        let n = attribute3(mesh, Mesh::ATTRIBUTE_NORMAL);
        let p = attribute3(mesh, Mesh::ATTRIBUTE_POSITION);
        let Some(VertexAttributeValues::Float32x4(c)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("no colours")
        };
        let mut roof_low = f32::MAX;
        for (k, c) in c.iter().enumerate() {
            let part = (c[0] * 255.0).round() as u8;
            let code = (c[2] * 255.0).round() as u8;
            let up = n[k].y;
            if up > 0.1 {
                assert_eq!(part, Part::Roof as u8, "{:?}", n[k]);
                if p[k].z.abs() > 0.5 - 1e-6 {
                    roof_low = roof_low.min(p[k].y);
                }
            } else if part == Part::Roof as u8 {
                // The roof's underside, fascias and ends.
                assert_eq!(code, Openings::None as u8);
            } else if up < -0.5 {
                assert_eq!(code, Openings::None as u8);
            } else if n[k].z > 0.5 {
                assert_eq!(code, Openings::Door as u8);
            } else {
                assert_eq!(code, Openings::Windows as u8, "{:?}", n[k]);
            }
        }
        assert!((roof_low - GABLED_EAVES).abs() < 1e-6);
    }

    /// The thatched house is the gabled house with low walls: its roof starts at
    /// [`THATCH_EAVES`].
    #[test]
    fn the_thatched_house_has_low_walls_under_a_steep_roof() {
        let mesh = &form_meshes()[mesh_index("thatched_house").unwrap()];
        let n = attribute3(mesh, Mesh::ATTRIBUTE_NORMAL);
        let p = attribute3(mesh, Mesh::ATTRIBUTE_POSITION);
        let roof_low = (0..p.len())
            .filter(|&k| n[k].y > 0.1 && p[k].z.abs() > 0.5 - 1e-6)
            .map(|k| p[k].y)
            .fold(f32::MAX, f32::min);
        assert!((roof_low - THATCH_EAVES).abs() < 1e-6);
        // About 45 degrees on a house as deep as it is tall.
        let slope = n.iter().find(|v| v.y > 0.1).unwrap();
        let pitch = slope.y.acos().to_degrees();
        assert!((40.0..=60.0).contains(&pitch), "{pitch}");
    }

    #[test]
    fn the_round_house_keeps_a_doorway_above_the_uphill_ground() {
        for uphill in [0.0, 0.3, 1.1] {
            let height = round_house_height(2.5, uphill);
            assert!(height * ROUND_EAVES - uphill >= 1.65 - 1e-5);
        }
        assert_eq!(round_house_height(6.0, 0.3), 6.0);
    }

    /// The round house: a wall ring with its door facing +z, a thatch underside over the wall
    /// facing down, and the cone, all inside the footprint.
    #[test]
    fn the_round_house_has_a_wall_eaves_and_cone() {
        let mesh = &form_meshes()[mesh_index("round_house").unwrap()];
        let n = attribute3(mesh, Mesh::ATTRIBUTE_NORMAL);
        let p = attribute3(mesh, Mesh::ATTRIBUTE_POSITION);
        let Some(VertexAttributeValues::Float32x4(c)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("no colours")
        };
        let (mut doors, mut underside) = (0, 0);
        for k in 0..p.len() {
            let part = (c[k][0] * 255.0).round() as u8;
            if (c[k][2] * 255.0).round() as u8 == Openings::ShelterDoor as u8 {
                assert!(n[k].z > 0.9, "{:?}", n[k]);
                doors += 1;
            }
            if part == Part::Roof as u8 && n[k].y < -0.9 {
                assert!((p[k].y - ROUND_EAVES).abs() < 1e-6);
                underside += 1;
            }
            if part == Part::Wall as u8 && n[k].y.abs() < 0.1 {
                assert!(p[k].x.abs().max(p[k].z.abs()) <= 0.5 * ROUND_WALL + 1e-6);
            }
        }
        assert_eq!(doors, 4);
        assert_eq!(underside, 4 * ROUND_SIDES);
    }

    /// The yurt: its wall the footprint's full width up to [`YURT_EAVES`], no underside, a
    /// low cone and the door on +z.
    #[test]
    fn the_yurt_has_a_full_width_wall_under_a_low_cone() {
        let mesh = &form_meshes()[mesh_index("yurt").unwrap()];
        let n = attribute3(mesh, Mesh::ATTRIBUTE_NORMAL);
        let p = attribute3(mesh, Mesh::ATTRIBUTE_POSITION);
        // Only the floor faces down: the octagon's eight corners.
        assert_eq!(n.iter().filter(|v| v.y < -0.9).count(), ROUND_SIDES);
        let wall_top = (0..p.len())
            .filter(|&k| n[k].y.abs() < 0.1)
            .map(|k| p[k].y)
            .fold(0.0f32, f32::max);
        assert!((wall_top - YURT_EAVES).abs() < 1e-6);
        let cone = n.iter().find(|v| v.y > 0.1).unwrap();
        let pitch = cone.y.acos().to_degrees();
        assert!(pitch < 45.0, "{pitch}");
    }

    /// The bark longhouse: low walls under a round roof, a door in each end wall and nowhere
    /// else; the earth lodge: earth all over, its passage out to the +z edge.
    #[test]
    fn the_longhouse_has_end_doors_and_the_earth_lodge_its_passage() {
        let all = form_meshes();
        let mesh = |name| &all[mesh_index(name).unwrap()];
        let parts = |m: &Mesh| -> Vec<(Vec3, Vec3, u8, u8)> {
            let p = attribute3(m, Mesh::ATTRIBUTE_POSITION);
            let n = attribute3(m, Mesh::ATTRIBUTE_NORMAL);
            let Some(VertexAttributeValues::Float32x4(c)) = m.attribute(Mesh::ATTRIBUTE_COLOR)
            else {
                panic!("no colours")
            };
            (0..p.len())
                .map(|k| {
                    (
                        p[k],
                        n[k],
                        (c[k][0] * 255.0).round() as u8,
                        (c[k][2] * 255.0).round() as u8,
                    )
                })
                .collect()
        };
        for (p, n, part, opening) in parts(mesh("bark_longhouse")) {
            let end = n.x.abs() > 0.99;
            assert_eq!(opening == Openings::ShelterDoor as u8, end, "{n:?}");
            if p.y > LONGHOUSE_WALL + 1e-3 && !end {
                assert_eq!(part, Part::Roof as u8, "{p:?}");
            }
        }
        let lodge = parts(mesh("earth_lodge"));
        assert!(
            lodge
                .iter()
                .all(|&(_, _, part, _)| part == Part::Roof as u8)
        );
        let front = lodge.iter().map(|q| q.0.z).fold(f32::MIN, f32::max);
        assert!((front - 0.5).abs() < 1e-6);
        let passage_top = lodge
            .iter()
            .filter(|q| q.0.z > 0.45)
            .map(|q| q.0.y)
            .fold(0.0f32, f32::max);
        assert!((passage_top - LODGE_PASSAGE[1]).abs() < 1e-6);
    }

    /// Only the stilt house is drawn taller than its layout's height.
    #[test]
    fn only_the_stilt_house_stands_taller() {
        for (i, name) in MESHES.iter().enumerate() {
            let want = if *name == "stilt_house" {
                STILT_HEIGHT_SCALE
            } else {
                1.0
            };
            assert_eq!(height_scale(i as u16), want, "{name}");
        }
        // A floor a man's height up, even at a village house's lowest.
        const { assert!(STILT_HEIGHT_SCALE * STILT_FLOOR * 2.5 >= 1.3) };
    }

    /// The stilt house: its floor raised to [`STILT_FLOOR`] over four posts, nothing else
    /// below it.
    #[test]
    fn the_stilt_house_stands_on_four_posts() {
        let mesh = &form_meshes()[mesh_index("stilt_house").unwrap()];
        let p = attribute3(mesh, Mesh::ATTRIBUTE_POSITION);
        let low: Vec<&Vec3> = p.iter().filter(|q| q.y < STILT_FLOOR - 1e-6).collect();
        // Below the floor only the posts: their corners sit in the footprint's corners.
        assert!(!low.is_empty());
        for q in &low {
            assert!(
                q.x.abs() >= 0.5 - STILT_POST_INSET - STILT_POST - 1e-6,
                "{q:?}"
            );
            assert!(
                q.z.abs() >= 0.5 - STILT_POST_INSET - STILT_POST - 1e-6,
                "{q:?}"
            );
        }
    }

    /// A city's middle band draws each house with its own outline and windows, cheaply: no
    /// tradition's houses turn to blank boxes there.
    #[test]
    fn the_middle_bands_houses_keep_their_outlines() {
        let forms = form_meshes();
        let aerial = aerial_meshes();
        for name in [
            "house",
            "courtyard_house",
            "gabled_house",
            "ChineseHouse",
            "SahelHouse",
        ] {
            let at = MESHES.iter().position(|m| *m == name).expect("a mesh") as u16;
            assert!(aerial.iter().any(|(k, _)| *k == at), "{name}");
        }
        for (at, mesh) in &aerial {
            let name = MESHES[usize::from(*at)];
            assert!(triangles(mesh).len() <= AERIAL_TRIANGLES, "{name}");
            let top = |m: &Mesh| {
                let p = attribute3(m, Mesh::ATTRIBUTE_POSITION);
                p.iter().fold(0f32, |h, p| h.max(p.y))
            };
            assert!(
                (top(mesh) - top(&forms[usize::from(*at)])).abs() < 0.01,
                "{name}"
            );
            let Some(VertexAttributeValues::Float32x4(colours)) =
                mesh.attribute(Mesh::ATTRIBUTE_COLOR)
            else {
                panic!("no colours");
            };
            let code = |c: &[f32; 4]| (c[2] * 255.0).round() as u8;
            assert!(
                colours.iter().all(|c| c[1] == 1.0),
                "{name}: in the block tier"
            );
            let windows = colours
                .iter()
                .any(|c| code(c) == Openings::AerialWall as u8);
            assert_eq!(windows, name != "Kancha", "{name}");
            let n = attribute3(mesh, Mesh::ATTRIBUTE_NORMAL);
            assert!(triangles(mesh).iter().all(|t| n[t[0]].y >= -0.5), "{name}");
        }
    }
}

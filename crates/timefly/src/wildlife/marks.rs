//! Marks that show rare animals and boats from the air: penguin colonies and walrus haulouts
//! and paddocks ([`super::colonies`]), rare land animals of every era ([`super::sightings`]), the sea's animals
//! ([`super::aquatic`], and [`super::roamers`] under it, for the nymph too) and the boats on coasts
//! and sea lanes ([`crate::ships`]).
//!
//! Wildlife exists only within a few hundred metres of the camera and draws only within about
//! 110 m (sea animals 1.4 km, boats 8 km), so from the air they are invisible or lost on the
//! even ground or water around them. Their marks ([`draw`]) are gizmos of their
//! own on the terrain's layer: a cluster of dots, or dashes along the heading for long large
//! animals, in each animal's own colour with a grey shadow cast away from the sun. Far off they
//! keep a constant size on screen ([`SPREAD_DEG`], [`DOT_DEG`]) out to [`FAR_M`]; over the last
//! stretch of a descent ([`GROW_FROM`]) they swell into small blobs the size and shape of the
//! animals, and fade out as the animals themselves fade in. How many marks a cluster has tells a
//! colony from a herd from a lone animal.

use super::*;
use crate::application::dive::DiveState;
use crate::night::Night;
use crate::scene::{REGION_SUN_DIRECTION, TerrainSun};
use crate::ships::{SHIP_FADE_M, SHIP_RANGE_M, Ship, Ships, boat_pose};
use std::sync::Arc;
use timefly_core::fauna::haulouts::Herd;
use timefly_core::maritime::{Water, shipped_vessels};
use timefly_core::region::grid::RegionGrid;
use timefly_ships::kits;
use timefly_ships::submarine::{FEATHER_M, is_submarine};

/// An animal's size on the ground, as its blob ends: half its length and half its width (m). A
/// body longer than it is wide is a dash.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub half_len_m: f64,
    pub half_width_m: f64,
}

impl Body {
    pub fn dash(self) -> bool {
        self.half_len_m > self.half_width_m
    }
}

/// How a spot's marks look: how many, the cluster's least radius (m), the animal's colour and
/// body, and the distances over which the marks fade (m): fully there beyond `fade_m`, where the
/// animal starts to draw, and gone by `near_m`, where it is fully drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub dots: usize,
    pub floor_m: f64,
    pub color: Srgba,
    pub body: Body,
    pub near_m: f64,
    pub fade_m: f64,
}

/// Where most animals fade in: the wildlife's `Size::fade` for anything under 4 m long.
pub const ANIMAL_NEAR_M: f64 = 85.0;
pub const ANIMAL_FADE_M: f64 = 110.0;

/// A penguin colony: a black crowd, never smaller than a real colony's few tens of metres.
pub const COLONY: Look = Look {
    dots: 18,
    floor_m: 25.0,
    color: Srgba::new(0.02, 0.02, 0.03, 0.95),
    body: Body {
        half_len_m: 0.35,
        half_width_m: 0.35,
    },
    near_m: ANIMAL_NEAR_M,
    fade_m: ANIMAL_FADE_M,
};

/// A walrus haulout: the brown dashes of a wandering group, more and wider spread for a haulout
/// known for a larger herd.
pub fn haulout_look(herd: Herd) -> Look {
    let (dots, floor_m) = [(6, 6.0), (8, 10.0), (11, 15.0), (15, 20.0), (18, 25.0)][herd as usize];
    Look {
        dots,
        floor_m,
        ..sightings::WALRUSES
    }
}

/// `look` for one animal at its own place: a herd whose every place is known shows as it stands.
pub fn alone(look: Look) -> Look {
    Look {
        dots: 1,
        floor_m: 0.0,
        ..look
    }
}

/// A submarine far off: the short pale streak of foam at its periscope, taking over where that
/// grows too small to see. It is lost in the distance as the sea's animals are.
const FEATHER: Look = Look {
    dots: 1,
    floor_m: 0.0,
    color: Srgba::new(0.90, 0.94, 0.95, 0.8),
    body: Body {
        half_len_m: FEATHER_M as f64 / 2.0,
        half_width_m: 1.0,
    },
    near_m: 700.0,
    fade_m: 1_000.0,
};

/// How a boat at sea looks from the air, by its index into [`shipped_vessels`]: a dash along its
/// heading the length and beam of its hull, in the colour that covers most of it seen from
/// above (its sails if it has any, else its largest deckhouse, else its hull), fading out as the
/// boat fades in at [`SHIP_RANGE_M`]. None for river and lake boats, and types without a kit.
pub fn ship_look(vessel: usize) -> Option<Look> {
    static LOOKS: std::sync::OnceLock<Vec<Option<Look>>> = std::sync::OnceLock::new();
    LOOKS
        .get_or_init(|| {
            shipped_vessels()
                .iter()
                .map(|v| {
                    if !matches!(v.water, Water::Coast { .. } | Water::SeaLane { .. }) {
                        return None;
                    }
                    if is_submarine(&v.type_id) {
                        return Some(FEATHER);
                    }
                    let kit = kits::kit(&v.type_id)?;
                    let rigged = kit.masts.iter().any(|m| m.rig != kits::Rig::None);
                    let deckhouse = kit
                        .cabins
                        .iter()
                        .max_by(|a, b| {
                            (a.length_share * a.beam_share)
                                .total_cmp(&(b.length_share * b.beam_share))
                        })
                        .map(|c| c.colour);
                    let paint = if rigged {
                        kit.sail_colour
                    } else {
                        deckhouse.unwrap_or(kit.hull_colour)
                    };
                    let [r, g, b] = kit.colours[paint].srgb;
                    Some(Look {
                        dots: 1,
                        floor_m: 0.0,
                        color: Srgba::new(r, g, b, 0.95),
                        body: Body {
                            half_len_m: v.hull.length_m / 2.0,
                            half_width_m: v.hull.beam_m / 2.0,
                        },
                        near_m: f64::from(SHIP_RANGE_M - SHIP_FADE_M),
                        fade_m: f64::from(SHIP_RANGE_M),
                    })
                })
                .collect()
        })
        .get(vessel)
        .copied()
        .flatten()
}

/// A far dash runs this many dot radii either side of its centre: two dots long.
const DASH_HALF_RADII: f64 = 2.0;
/// Marks start to swell into the animals' blobs this many times their `fade_m` away.
pub const GROW_FROM: f64 = 3.0;

/// Every mark's dots, from this far away (m).
pub const FAR_M: f64 = 60_000.0;
/// The cluster's radius as seen from the eye (degrees), so it keeps its size on screen...
pub const SPREAD_DEG: f64 = 0.7;
/// ...and each dot's (degrees), drawn as a gizmo circle [`DOT_WIDTH_PX`] wide.
pub const DOT_DEG: f64 = 0.05;
pub const DOT_WIDTH_PX: f32 = 4.0;
/// About one pixel as seen from the eye (degrees): a blob is filled with lines this many pixels
/// apart, and its shadow falls this far beside it.
const PX_DEG: f64 = 0.055;
const FILL_STEP_PX: f64 = 3.0;
const SHADOW_PX: f64 = 2.5;
/// Distance (m) over which aerial sea-animal marks fade smoothly out instead of remaining opaque
/// to [`FAR_M`].
pub const SEA_FADE_START_M: f64 = 2_500.0;
pub const SEA_FADE_END_M: f64 = 5_500.0;
/// Maximum number of aerial sea-animal pod leaders marked at once beyond close range.
pub const MAX_AERIAL_SEA_MARKS: usize = 24;

/// Softens the water/ground shadow under each mark.
pub const SHADOW: Srgba = Srgba::new(0.38, 0.38, 0.4, 0.35);
/// The marks draw this far toward the eye in depth, as the landing mark does, so far terrain
/// drawn coarser than the finest LOD doesn't hide them; the colour a little nearer than its
/// shadow.
const SHADOW_DEPTH_BIAS: f32 = -0.05;
const DOT_DEPTH_BIAS: f32 = -0.055;
/// The most fill lines one blob draws.
const MAX_FILL: usize = 40;
/// The dots' places in the cluster (unit disc), loosely clumped like animals on the ice; a look
/// with fewer dots takes the first, nearest the middle.
const DOTS: [[f64; 2]; 18] = [
    [0.0, 0.0],
    [0.32, 0.12],
    [-0.28, 0.2],
    [0.1, -0.34],
    [-0.12, -0.18],
    [0.55, -0.1],
    [-0.5, -0.3],
    [0.22, 0.48],
    [-0.36, 0.56],
    [0.7, 0.32],
    [-0.74, 0.08],
    [0.44, -0.52],
    [-0.08, 0.82],
    [0.02, -0.7],
    [0.86, -0.36],
    [-0.62, -0.66],
    [0.6, 0.7],
    [-0.9, 0.4],
];

/// The marks' own gizmo groups, colour and shadow, so their line settings and layer touch no
/// other gizmos.
#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct MarkGizmos;
#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct MarkShadowGizmos;

/// Draws the marks; needs the gizmo plugin, so headless apps leave it out.
pub struct WildlifeMarkPlugin;
impl Plugin for WildlifeMarkPlugin {
    #[tracing::instrument(name = "WildlifeMarkPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        let config = |depth_bias| {
            let mut config = GizmoConfig {
                render_layers: RenderLayers::layer(TERRAIN_LAYER),
                depth_bias,
                ..default()
            };
            config.line.width = DOT_WIDTH_PX;
            config
        };
        app.insert_gizmo_config(MarkGizmos, config(DOT_DEPTH_BIAS));
        app.insert_gizmo_config(MarkShadowGizmos, config(SHADOW_DEPTH_BIAS));
        app.add_systems(PostUpdate, draw.after(RenderOriginSystems));
    }
}

/// One stroke of a mark (region-local m): a ring facing the eye, or a line on the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stroke {
    Ring { centre: DVec3, radius: f64 },
    Line { a: DVec3, b: DVec3 },
}

impl Stroke {
    fn moved(self, by: DVec3) -> Self {
        match self {
            Stroke::Ring { centre, radius } => Stroke::Ring {
                centre: centre + by,
                radius,
            },
            Stroke::Line { a, b } => Stroke::Line {
                a: a + by,
                b: b + by,
            },
        }
    }
}

/// How far toward its blob a mark `d` metres away has swelled: 0 at [`GROW_FROM`] × `fade_m`
/// and beyond, 1 at `fade_m` and nearer, eased between.
pub fn growth(look: Look, d: f64) -> f64 {
    let from = GROW_FROM * look.fade_m;
    let t = ((from - d) / (from - look.fade_m)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How opaque a mark `d` metres away is: whole beyond `fade_m`, gone by `near_m`.
pub fn opacity(look: Look, d: f64) -> f64 {
    ((d - look.near_m) / (look.fade_m - look.near_m)).clamp(0.0, 1.0)
}

/// Smooth far-distance fade for aerial sea-animal marks: 1 up to [`SEA_FADE_START_M`], fading to
/// 0 by [`SEA_FADE_END_M`].
pub fn sea_far_opacity(d: f64) -> f64 {
    let t = ((SEA_FADE_END_M - d) / (SEA_FADE_END_M - SEA_FADE_START_M)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A spot's marks seen from `eye` (region-local m), the animals heading `yaw` (the models'
/// facing, +X turned about +Y): every stroke, and how opaque they are. None nearer than the
/// look's `near_m` or farther than [`FAR_M`].
pub fn strokes(
    spot: DVec3,
    eye: DVec3,
    look: Look,
    yaw: f32,
    ground: impl Fn(f64, f64) -> f64,
) -> (Vec<Stroke>, f64) {
    let d = eye.distance(spot);
    if !(look.near_m..=FAR_M).contains(&d) {
        return (Vec::new(), 0.0);
    }
    let t = growth(look, d);
    let px = d * PX_DEG.to_radians().tan();
    let step = FILL_STEP_PX * px;
    let spread = (d * SPREAD_DEG.to_radians().tan()).max(look.floor_m);
    let dot = d * DOT_DEG.to_radians().tan();
    let mut out = Vec::new();
    for (i, &[u, v]) in DOTS.iter().take(look.dots).enumerate() {
        let (x, z) = (spot.x + u * spread, spot.z + v * spread);
        let lift = 0.05 * spread * (1.0 - t) + dot;
        let centre = DVec3::new(x, ground(x, z) + lift, z);
        if !look.body.dash() {
            // A disc: rings from its edge inward, a pixel or so apart.
            let radius = dot + (look.body.half_len_m - dot).max(0.0) * t;
            let rings = ((radius / step).ceil() as usize).clamp(1, MAX_FILL);
            out.extend((0..rings).map(|k| Stroke::Ring {
                centre,
                radius: radius * (1.0 - k as f64 / rings as f64),
            }));
            continue;
        }
        // A dash, widening into an oval of lines along the heading.
        let far_half = DASH_HALF_RADII * dot;
        let half_len = far_half + (look.body.half_len_m - far_half).max(0.0) * t;
        let half_w = look.body.half_width_m * t;
        let dir = heading(yaw, i);
        let side = DVec3::new(-dir.z, 0.0, dir.x);
        let lines = (((2.0 * half_w) / step).floor() as usize + 1).min(MAX_FILL);
        for k in 0..lines {
            // Each line in the middle of its strip across the body, so two or three lines
            // still run most of its length (on its very edges they were stubs).
            let o = half_w * ((2 * k + 1) as f64 / lines as f64 - 1.0);
            let along = if half_w > 0.0 {
                half_len * (1.0 - (o / half_w).powi(2)).max(0.0).sqrt().max(0.3)
            } else {
                half_len
            };
            let c = centre + side * o;
            out.push(Stroke::Line {
                a: c - dir * along,
                b: c + dir * along,
            });
        }
    }
    (out, opacity(look, d))
}

/// Half the length and half the height of a far mark that faces the eye (degrees).
const FACING_DEG: [f64; 2] = [0.45, 0.2];

/// The mark at `spot` seen from `eye` at about its own height, where one lying flat would show
/// only its edge: a lens of level lines turned to the eye, and how opaque it is. It keeps its size
/// on screen, then swells to the animal's.
pub fn facing(spot: DVec3, eye: DVec3, look: Look) -> (Vec<Stroke>, f64) {
    let d = eye.distance(spot);
    let t = growth(look, d);
    let half = |deg: f64, body: f64| {
        let far = d * deg.to_radians().tan();
        far + (body - far).max(0.0) * t
    };
    let long = half(FACING_DEG[0], look.body.half_len_m);
    let high = half(FACING_DEG[1], look.body.half_width_m);
    let step = FILL_STEP_PX * d * PX_DEG.to_radians().tan();
    let to_eye = (eye - spot).normalize_or(DVec3::Z);
    let across = DVec3::Y.cross(to_eye).normalize_or(DVec3::X);
    let up = to_eye.cross(across);
    let lines = ((2.0 * high / step).ceil() as usize).clamp(1, MAX_FILL);
    let strokes = (0..lines).map(|k| {
        // Each in the middle of its strip, as those of a dash.
        let o = (2 * k + 1) as f64 / lines as f64 - 1.0;
        let (c, half) = (
            spot + up * (high * o),
            across * (long * (1.0 - o * o).sqrt()),
        );
        Stroke::Line {
            a: c - half,
            b: c + half,
        }
    });
    (strokes.collect(), opacity(look, d))
}

pub use timefly_wildlife::herds::heading;

/// Where a mark's shadow falls from it, `px` metres to a pixel, with the sun toward `sun`: along
/// the ground away from the sun (straight south when it is overhead).
pub fn shadow_offset(sun: Vec3, px: f64) -> DVec3 {
    let away = -DVec2::new(f64::from(sun.x), f64::from(sun.z));
    let away = away.try_normalize().unwrap_or(DVec2::Y);
    DVec3::new(away.x, 0.0, away.y) * SHADOW_PX * px
}

/// Draws one stroke: a ring turned to face the eye (`eye_render`), or a line.
fn put<G: GizmoConfigGroup>(
    g: &mut Gizmos<G>,
    origin: &RenderOrigin,
    eye_render: Vec3,
    stroke: Stroke,
    color: Srgba,
) {
    match stroke {
        Stroke::Ring { centre, radius } => {
            let at = origin.to_render(centre);
            let facing = Quat::from_rotation_arc(Vec3::Z, (eye_render - at).normalize_or(Vec3::Y));
            g.circle(Isometry3d::new(at, facing), radius as f32, color)
                .resolution(12);
        }
        Stroke::Line { a, b } => g.line(origin.to_render(a), origin.to_render(b), color),
    }
}

/// The things marked this frame: the colonies, the rare animals, the sea's animals and the boats
/// at sea, read together so the mark system keeps few parameters.
#[derive(bevy::ecs::system::SystemParam)]
struct Marked<'w, 's> {
    models: Option<Res<'w, Models>>,
    colonies: Res<'w, colonies::Colonies>,
    sightings: Res<'w, sightings::Sightings>,
    sea: Option<Res<'w, aquatic::SeaSightings>>,
    roamers: Option<Res<'w, roamers::Roamers>>,
    roaming: Query<'w, 's, &'static roaming::Roaming>,
    ships: Option<Res<'w, Ships>>,
    boats: Query<'w, 's, &'static Ship>,
    time: Res<'w, Time<Virtual>>,
}

/// One mark: its spot (region-local m), look and heading, the level it lies at on water (on
/// land it follows the ground), and its opacity: the look's own fade with distance, or a set
/// opacity and no shadow (a diving animal's shape under the water).
struct Mark {
    at: DVec3,
    look: Look,
    yaw: f32,
    level: Option<f64>,
    under: Option<f64>,
    far_fade: bool,
    /// Whether it faces the eye and casts no shadow, as under the water ([`facing`]).
    faces: bool,
}

impl Mark {
    fn on_land(at: DVec3, look: Look, yaw: f32) -> Self {
        Mark {
            at,
            look,
            yaw,
            level: None,
            under: None,
            far_fade: false,
            faces: false,
        }
    }

    fn on_water(at: DVec3, look: Look, yaw: f32) -> Self {
        Mark {
            level: Some(at.y),
            ..Mark::on_land(at, look, yaw)
        }
    }
}

impl Marked<'_, '_> {
    /// Every mark on `grid` (the shown region) seen from `eye`.
    fn all(&self, grid: &Arc<RegionGrid>, eye: DVec3) -> Vec<Mark> {
        let elapsed = self.time.elapsed_secs_f64();
        let mut marks: Vec<Mark> = self
            .colonies
            .spots
            .iter()
            .map(|&s| Mark::on_land(s, COLONY, 0.0))
            .collect();
        marks.extend((self.colonies.haulouts.iter()).filter_map(|h| {
            let spot = *h.groups.first()?;
            Some(Mark::on_land(spot, haulout_look(h.herd), 0.0))
        }));
        if let Some(models) = &self.models {
            marks.extend(self.colonies.penned.iter().filter_map(|p| {
                let kind = model_index(timefly_core::fauna::Creature::Fossil(p.animal));
                Some(Mark::on_land(p.at, alone(models.land_mark(kind)?), p.yaw))
            }));
            for s in self.sightings.all() {
                // A herd or a caravan that has set out shows as it stands, each in its own coat.
                let herd = sightings::sets_out(s.sight)
                    .then(|| self.roaming.iter().find_map(|r| r.herd_at(s.at.xz())))
                    .flatten();
                match herd {
                    Some(herd) => marks.extend(herd.into_iter().filter_map(|(kind, at, yaw)| {
                        Some(Mark::on_land(at, alone(models.land_mark(kind)?), yaw))
                    })),
                    None => {
                        if let Some(look) = sightings::look(s.sight, models) {
                            marks.push(Mark::on_land(s.at, look, s.yaw));
                        }
                    }
                }
            }
        }
        if let Some(sea) = &self.sea {
            for (e, level) in select_sea_marks(sea.on(grid), eye, elapsed) {
                push_animal(&mut marks, &e, level, eye, elapsed);
            }
        }
        if let Some(roamers) = &self.roamers {
            let parties = roamers.on(grid);
            for m in roamers::marked(parties, eye, elapsed, MAX_AERIAL_SEA_MARKS) {
                push_roamer(&mut marks, &m, eye);
            }
        }
        if let Some(ships) = self
            .ships
            .as_deref()
            .filter(|s| s.grid().is_some_and(|g| Arc::ptr_eq(g, grid)))
        {
            self.push_boats(&mut marks, ships, grid, elapsed);
        }
        marks
    }

    /// The marks for a nymph at `eye` that sees `sight_m`: the large rare animals, where they swim.
    fn under_water(&self, grid: &Arc<RegionGrid>, eye: DVec3, sight_m: f64) -> Vec<Mark> {
        let elapsed = self.time.elapsed_secs_f64();
        let parties = self.roamers.iter().flat_map(|r| r.on(grid));
        roamers::marked(parties, eye, elapsed, MAX_AERIAL_SEA_MARKS)
            .into_iter()
            .filter_map(|m| {
                let look = roamers::from_under(m.kind, sight_m, eye.distance(m.at))?;
                Some(Mark {
                    faces: true,
                    ..Mark::on_land(m.at, look, m.yaw)
                })
            })
            .collect()
    }

    /// The marks of the boats on the region's routes.
    fn push_boats(&self, marks: &mut Vec<Mark>, ships: &Ships, grid: &RegionGrid, elapsed: f64) {
        let vessels = shipped_vessels();
        for ship in &self.boats {
            let Some(shown) = ships.shown().get(ship.route) else {
                continue;
            };
            let Some(look) = ship_look(shown.vessel) else {
                continue;
            };
            let pose = boat_pose(grid, &shown.path, &vessels[shown.vessel], ship, elapsed);
            let at = pose.at_m.with_y(f64::from(pose.level_m));
            marks.push(Mark {
                far_fade: is_submarine(&vessels[shown.vessel].type_id),
                ..Mark::on_water(at, look, pose.yaw())
            });
        }
    }
}

/// Selects which sea-animal encounters get marks: all pod members up close (`d <= look.fade_m`),
/// and at aerial range (`look.fade_m < d < SEA_FADE_END_M`) only pod leaders, nearest first,
/// capped at [`MAX_AERIAL_SEA_MARKS`].
fn select_sea_marks<'a>(
    encounters: impl IntoIterator<Item = &'a (timefly_core::maritime::wildlife::Encounter, f64)>,
    eye: DVec3,
    elapsed: f64,
) -> Vec<(timefly_core::maritime::wildlife::Encounter, f64)> {
    let mut out = Vec::new();
    let mut aerial = Vec::new();
    for &(e, level) in encounters {
        let p = e.pose(elapsed);
        let d = eye.distance(DVec3::new(p.position.x, level, p.position.y));
        let fade_m = aquatic::look(e.animal).fade_m;
        if d <= fade_m {
            out.push((e, level));
        } else if d < SEA_FADE_END_M && e.member == 0 {
            aerial.push((d, e, level));
        }
    }
    aerial.sort_by(|a, b| a.0.total_cmp(&b.0));
    out.extend(
        aerial
            .into_iter()
            .take(MAX_AERIAL_SEA_MARKS)
            .map(|(_, e, level)| (e, level)),
    );
    out
}

/// The mark of a sea animal met in encounter `e` on water at `level` (m), seen from `eye`. Where
/// the dash has faded for the animal, its shape shows under the water while it is down.
fn push_animal(
    marks: &mut Vec<Mark>,
    e: &timefly_core::maritime::wildlife::Encounter,
    level: f64,
    eye: DVec3,
    elapsed: f64,
) {
    let p = e.pose(elapsed);
    let at = DVec3::new(p.position.x, level, p.position.y);
    let yaw = (-p.heading.y).atan2(p.heading.x) as f32;
    let look = aquatic::look(e.animal);
    if let Some(shape) = aquatic::under(e.animal) {
        let shown =
            (1.0 - opacity(look, eye.distance(at))) * aquatic::submerged(e.animal, p.height);
        if shown > 0.01 {
            marks.push(Mark {
                under: Some(shown),
                far_fade: true,
                ..Mark::on_water(at, shape, yaw)
            });
        }
    }
    marks.push(Mark {
        far_fade: true,
        ..Mark::on_water(at, look, yaw)
    });
}

/// The mark of a large animal that keeps under the water: its dash from afar, and its shape once
/// that has faded.
fn push_roamer(marks: &mut Vec<Mark>, m: &roamers::Marked, eye: DVec3) {
    let look = roamers::look(m.kind);
    let at = m.at.with_y(m.level_m);
    let shown = 1.0 - opacity(look, eye.distance(at));
    let shape = Mark {
        under: Some(shown),
        ..Mark::on_water(at, roamers::under(m.kind), m.yaw)
    };
    marks.extend((shown > 0.01).then_some(shape));
    marks.push(Mark {
        far_fade: true,
        ..Mark::on_water(at, look, m.yaw)
    });
}

/// Effective opacity for `mark` seen from `eye`, or `None` once its far fade drops out.
fn mark_opacity(mark: &Mark, eye: DVec3, opacity: f64) -> Option<f32> {
    let far = if mark.far_fade {
        sea_far_opacity(eye.distance(mark.at))
    } else {
        1.0
    };
    (far > 0.001).then_some((mark.under.unwrap_or(opacity) * far) as f32)
}

fn draw_mark(
    mark: &Mark,
    eye: DVec3,
    ground: &impl Fn(f64, f64) -> f64,
    render: (&RenderOrigin, Vec3),
    (sun, night): (Vec3, Night),
    gizmos: &mut Gizmos<MarkGizmos>,
    shadows: &mut Gizmos<MarkShadowGizmos>,
) {
    let (strokes, opacity) = mark_strokes(mark, eye, ground);
    if strokes.is_empty() {
        return;
    }
    let Some(opacity) = mark_opacity(mark, eye, opacity) else {
        return;
    };
    let fade = |c: Srgba| c.with_alpha(c.alpha * opacity);
    if mark.under.is_none() && !mark.faces {
        let px = eye.distance(mark.at) * PX_DEG.to_radians().tan();
        let away = shadow_offset(sun, px);
        let moved = strokes.iter().map(|s| s.moved(away));
        put_all(shadows, render, moved, fade(SHADOW));
    }
    put_all(
        gizmos,
        render,
        strokes.into_iter(),
        fade(by_night(mark.look.color, night)),
    );
}

/// A mark's colour in the `night`: gizmos escape the camera's lowered exposure, so a mark dims
/// itself, down to a quarter of its light, where it still stands out from the dark ground.
fn by_night(color: Srgba, night: Night) -> Srgba {
    let dimmed = LinearRgba::from(color) * (1.0 - 0.75 * night.0);
    Srgba::from(dimmed.with_alpha(color.alpha))
}

/// Draws every mark for the region camera. Under the water, whose murk doesn't dim them, only the
/// large rare animals have one.
fn draw(
    dive: Option<Res<DiveState>>,
    marked: Marked,
    view: Option<Res<PlantView>>,
    origin: Res<RenderOrigin>,
    (suns, night): (Query<&GlobalTransform, With<TerrainSun>>, Res<Night>),
    mut gizmos: Gizmos<MarkGizmos>,
    mut shadows: Gizmos<MarkShadowGizmos>,
) {
    let Some(view) = view else {
        return;
    };
    let eye = view.camera_local_m;
    let ground = |x: f64, z: f64| f64::from(drawn_ground_m(&view.grid, &view.settings, x, z, 0));
    let render = (&*origin, origin.to_render(eye));
    // A directional light shines along its forward axis; the sun lies the other way.
    let sun = suns
        .iter()
        .next()
        .map_or(REGION_SUN_DIRECTION, |t| -t.forward().as_vec3());
    let marks = match dive.filter(|d| d.submerged()) {
        None => marked.all(&view.grid, eye),
        Some(dive) => dive.view().map_or_else(Vec::new, |water| {
            marked.under_water(&view.grid, eye, water.murk.sight_m)
        }),
    };
    for mark in marks {
        draw_mark(
            &mark,
            eye,
            &ground,
            render,
            (sun, *night),
            &mut gizmos,
            &mut shadows,
        );
    }
}

/// A mark's strokes and opacity, standing on its water level or on the drawn `ground`.
fn mark_strokes(mark: &Mark, eye: DVec3, ground: &impl Fn(f64, f64) -> f64) -> (Vec<Stroke>, f64) {
    let (spot, look, yaw) = (mark.at, mark.look, mark.yaw);
    if mark.faces {
        return facing(spot, eye, look);
    }
    match mark.level {
        Some(level) => strokes(spot, eye, look, yaw, |x, z| {
            let d = DVec2::new(eye.x, eye.z).distance(DVec2::new(x, z));
            level - timefly_core::terrain::curvature_drop_m(d)
        }),
        None => strokes(spot, eye, look, yaw, ground),
    }
}

/// Draws `strokes` in `color` for the eye at `eye_render`.
fn put_all<G: GizmoConfigGroup>(
    g: &mut Gizmos<G>,
    (origin, eye_render): (&RenderOrigin, Vec3),
    strokes: impl Iterator<Item = Stroke>,
    color: Srgba,
) {
    for stroke in strokes {
        put(g, origin, eye_render, stroke, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::fauna::swimmers::Swimmer;

    const FLAT: f64 = 20.;
    fn flat(_: f64, _: f64) -> f64 {
        FLAT
    }
    fn rings(s: &[Stroke]) -> Vec<(DVec3, f64)> {
        s.iter()
            .filter_map(|s| match *s {
                Stroke::Ring { centre, radius } => Some((centre, radius)),
                Stroke::Line { .. } => None,
            })
            .collect()
    }

    #[test]
    fn marks_dim_in_a_polar_night() {
        assert_eq!(by_night(COLONY.color, Night(0.0)).alpha, COLONY.color.alpha);
        let day = by_night(Srgba::new(0.9, 0.5, 0.2, 0.95), Night(0.0));
        let night = by_night(Srgba::new(0.9, 0.5, 0.2, 0.95), Night(1.0));
        assert!((LinearRgba::from(night).red - 0.25 * LinearRgba::from(day).red).abs() < 1e-5);
        assert_eq!(night.alpha, day.alpha);
    }

    #[test]
    fn far_dots_keep_their_size_on_screen() {
        let spot = DVec3::new(100., FLAT, -50.);
        assert!(
            strokes(spot, spot + DVec3::Y * 70_000., COLONY, 0., flat)
                .0
                .is_empty()
        );
        let (near, a) = strokes(spot, spot + DVec3::Y * 2_000., COLONY, 0., flat);
        let (far, _) = strokes(spot, spot + DVec3::Y * 20_000., COLONY, 0., flat);
        assert_eq!(a, 1.);
        let (near, far) = (rings(&near), rings(&far));
        assert_eq!(near.len(), DOTS.len());
        // Ten times as far, ten times as big: the same size on screen.
        let ratio = far[0].1 / near[0].1;
        assert!((ratio - 10.).abs() < 1e-6, "{ratio}");
        // The cluster stays round the spot and above the ground.
        for (p, r) in &far {
            assert!(p.y > FLAT + r);
            assert!((p.xz() - spot.xz()).length() <= 20_000. * SPREAD_DEG.to_radians().tan() + 1.);
        }
    }

    #[test]
    fn a_mark_under_the_water_faces_the_eye() {
        let look = roamers::from_under(Swimmer::MantaRay, 30.0, 300.0).expect("in reach");
        let spot = DVec3::new(4.0, -6.0, 9.0);
        // Its width and height on screen (degrees), from a nymph as deep as it is.
        let size = |away: f64| {
            let eye = spot + DVec3::new(0.6, 0.0, 0.8) * away;
            let (lines, opaque) = facing(spot, eye, look);
            assert_eq!(opaque, 1.0);
            let ends = lines.iter().flat_map(|s| match *s {
                Stroke::Line { a, b } => [a, b],
                Stroke::Ring { .. } => unreachable!("lines only"),
            });
            let ends: Vec<_> = ends.map(|p| p - spot).collect();
            assert!(ends.iter().all(|p| p.dot(eye - spot).abs() < 1e-6 * away));
            let most = |of: &dyn Fn(&DVec3) -> f64| ends.iter().map(of).fold(0.0, f64::max);
            let half = [most(&|p| p.xz().length()), most(&|p| p.y)];
            half.map(|m| (2.0 * m / away).atan().to_degrees())
        };
        let (near, far) = (size(200.0), size(600.0));
        assert!((near[0] - far[0]).abs() < 1e-3 && (near[1] - far[1]).abs() < 1e-3);
        assert!(far[0] > 0.8 && far[1] > 0.2, "{far:?}");
        // As wide as the ray where it comes in sight.
        assert!(size(29.0)[0] > 6.0);
    }

    #[test]
    fn marks_swell_into_blobs_and_fade_as_the_animals_draw() {
        let spot = DVec3::new(0., FLAT, 0.);
        let at = |d: f64| strokes(spot, spot + DVec3::new(0., 0., d), COLONY, 0., flat);
        // Untouched until GROW_FROM × fade_m, fully grown and opaque at fade_m.
        assert_eq!(growth(COLONY, 400.), 0.);
        assert_eq!(growth(COLONY, ANIMAL_FADE_M), 1.);
        let (grown, a) = at(ANIMAL_FADE_M);
        assert_eq!(a, 1.);
        let grown = rings(&grown);
        let outer = grown.iter().map(|r| r.1).fold(0., f64::max);
        assert!((outer - COLONY.body.half_len_m).abs() < 0.05, "{outer}");
        // Filled: rings inside the edge.
        assert!(grown.iter().filter(|r| r.0 == grown[0].0).count() > 1);
        // Half faded halfway into the animals' fade, gone where they are whole.
        assert!((at(97.5).1 - 0.5).abs() < 1e-9);
        assert!(at(ANIMAL_NEAR_M - 1.).0.is_empty());
    }

    #[test]
    fn larger_haulouts_show_more_dashes() {
        let looks = Herd::ALL.map(haulout_look);
        assert!(
            looks
                .windows(2)
                .all(|w| w[0].dots < w[1].dots && w[0].floor_m < w[1].floor_m)
        );
        assert!(looks.iter().all(|l| l.dots <= DOTS.len() && l.body.dash()));
        assert_eq!(looks[0], sightings::WALRUSES);
    }

    #[test]
    fn dashes_grow_into_ovals_along_the_heading() {
        let walrus = Look {
            dots: 1,
            floor_m: 0.,
            body: Body {
                half_len_m: 1.6,
                half_width_m: 0.6,
            },
            ..COLONY
        };
        let spot = DVec3::new(5., FLAT, -3.);
        let lines = |d: f64| {
            strokes(spot, spot + DVec3::new(0., d, 0.), walrus, 0., flat)
                .0
                .into_iter()
                .map(|s| match s {
                    Stroke::Line { a, b } => (a, b),
                    Stroke::Ring { .. } => panic!("a dash draws lines"),
                })
                .collect::<Vec<_>>()
        };
        // Far off, one line two dots long along +X.
        let far = lines(3_000.);
        assert_eq!(far.len(), 1);
        let (a, b) = far[0];
        let dot = 3_000. * DOT_DEG.to_radians().tan();
        assert!((a.distance(b) - 2. * DASH_HALF_RADII * dot).abs() < 1e-6);
        assert!((b - a).normalize().dot(DVec3::X) > 0.999);
        assert!((a.y - b.y).abs() < 1e-9);
        // Close, an oval: several lines across, the middle the body's length.
        let near = lines(ANIMAL_FADE_M);
        assert!(near.len() > 2);
        let longest = near.iter().map(|(a, b)| a.distance(*b)).fold(0., f64::max);
        assert!((longest - 3.2).abs() < 0.2, "{longest}");
        let across = near.iter().map(|(a, _)| a.z).fold(f64::MIN, f64::max)
            - near.iter().map(|(a, _)| a.z).fold(f64::MAX, f64::min);
        assert!(across <= 1.2 + 1e-6 && across > 0.6, "{across}");
        // Herd members turn at most about 20° from the heading.
        for i in 0..18 {
            assert!(heading(0., i).dot(DVec3::X) > 0.93, "{i}");
        }
    }

    #[test]
    fn shadows_fall_away_from_the_sun() {
        let sun = Vec3::new(-0.72, 0.42, 0.52);
        let off = shadow_offset(sun, 1.0);
        assert_eq!(off.y, 0.);
        assert!(off.x > 0. && off.z < 0.);
        assert!((off.length() - SHADOW_PX).abs() < 1e-9);
        assert!(shadow_offset(Vec3::Y, 1.0).z > 0.);
    }

    #[test]
    fn boats_at_sea_are_dashes_in_the_colour_seen_from_above() {
        let vessels = shipped_vessels();
        let mut sea = 0;
        for (i, v) in vessels.iter().enumerate() {
            let at_sea = matches!(v.water, Water::Coast { .. } | Water::SeaLane { .. });
            let Some(look) = ship_look(i) else {
                assert!(!at_sea || kits::kit(&v.type_id).is_none(), "{}", v.type_id);
                continue;
            };
            assert!(at_sea, "{} is marked off the sea", v.type_id);
            sea += 1;
            assert!(look.body.dash(), "{}", v.type_id);
            if is_submarine(&v.type_id) {
                assert_eq!(look, FEATHER);
                continue;
            }
            assert_eq!(look.body.half_len_m, v.hull.length_m / 2.);
            assert_eq!(look.fade_m, f64::from(SHIP_RANGE_M));
            assert!(look.near_m < look.fade_m);
            // A rigged boat shows its sails.
            let kit = kits::kit(&v.type_id).unwrap();
            if kit.masts.iter().any(|m| m.rig != kits::Rig::None) {
                let [r, g, b] = kit.colours[kit.sail_colour].srgb;
                assert_eq!(look.color, Srgba::new(r, g, b, 0.95), "{}", v.type_id);
            }
        }
        assert!(sea > 20, "{sea}");
    }

    #[test]
    fn marks_on_water_lie_at_its_level() {
        let level = -0.4;
        let spot = DVec3::new(0., level, 0.);
        let whale = aquatic::look(timefly_core::maritime::wildlife::Animal::Whale);
        let (lines, a) = strokes(
            spot,
            spot + DVec3::new(0., 3_000., 0.),
            whale,
            0.,
            |_, _| level,
        );
        assert_eq!(a, 1.);
        for s in lines {
            let Stroke::Line { a, b } = s else {
                panic!("a whale is a dash");
            };
            assert!(a.y > level && a.y < level + 20., "{}", a.y);
            assert_eq!(a.y, b.y);
        }
    }

    #[test]
    fn sea_animal_marks_fade_out_by_five_and_a_half_km() {
        assert_eq!(sea_far_opacity(1_000.0), 1.0);
        assert_eq!(sea_far_opacity(SEA_FADE_START_M), 1.0);
        let mid = sea_far_opacity((SEA_FADE_START_M + SEA_FADE_END_M) * 0.5);
        assert!((mid - 0.5).abs() < 1e-6, "{mid}");
        assert_eq!(sea_far_opacity(SEA_FADE_END_M), 0.0);
        assert_eq!(sea_far_opacity(20_000.0), 0.0);
    }

    #[test]
    fn select_sea_marks_keeps_all_members_close_and_caps_aerial_leaders() {
        use timefly_core::maritime::wildlife::{Animal, Encounter};
        let eye = DVec3::ZERO;
        let mut all = Vec::new();
        // Close pod (within dolphin fade_m): both leader and follower stay.
        for member in [0u8, 1] {
            all.push((
                Encounter {
                    animal: Animal::Dolphin,
                    member,
                    centre: DVec2::new(40.0, 0.0),
                    seed: 1,
                    raised_m: 0.,
                },
                0.0,
            ));
        }
        // 30 aerial pods (beyond fade_m = 1400 m, inside SEA_FADE_END_M), each with 2 members.
        for i in 0..30u32 {
            let x = 1_600.0 + f64::from(i) * 100.0;
            for member in [0u8, 1] {
                all.push((
                    Encounter {
                        animal: Animal::Dolphin,
                        member,
                        centre: DVec2::new(x, 0.0),
                        seed: 100 + i,
                        raised_m: 0.,
                    },
                    0.0,
                ));
            }
        }
        let chosen = select_sea_marks(&all, eye, 0.0);
        let close: Vec<_> = chosen.iter().filter(|(e, _)| e.seed == 1).collect();
        let aerial: Vec<_> = chosen.iter().filter(|(e, _)| e.seed >= 100).collect();
        assert_eq!(close.len(), 2);
        assert_eq!(aerial.len(), MAX_AERIAL_SEA_MARKS);
        assert!(aerial.iter().all(|(e, _)| e.member == 0));
    }

    #[test]
    fn mark_opacity_applies_far_fade_and_submerged_override() {
        let land = Mark::on_land(DVec3::ZERO, COLONY, 0.0);
        assert_eq!(
            mark_opacity(&land, DVec3::new(20_000.0, 0.0, 0.0), 0.75),
            Some(0.75)
        );

        let sea = Mark {
            far_fade: true,
            ..Mark::on_water(DVec3::ZERO, COLONY, 0.0)
        };
        assert_eq!(
            mark_opacity(&sea, DVec3::new(SEA_FADE_START_M - 10.0, 0.0, 0.0), 0.75),
            Some(0.75)
        );
        assert_eq!(
            mark_opacity(&sea, DVec3::new(SEA_FADE_END_M + 10.0, 0.0, 0.0), 0.75),
            None
        );

        let submerged = Mark {
            under: Some(0.4),
            ..sea
        };
        assert_eq!(
            mark_opacity(
                &submerged,
                DVec3::new(SEA_FADE_START_M - 10.0, 0.0, 0.0),
                0.9
            ),
            Some(0.4)
        );
    }

    #[test]
    fn marked_all_collects_colonies_haulouts_and_penned_herds() {
        use bevy::ecs::system::RunSystemOnce;
        use timefly_core::deep_time::YearsBp;
        use timefly_core::fauna::cenozoic::Species;
        use timefly_core::fauna::haulouts::HauledOut;
        use timefly_core::fauna::paddocks::Penned;
        use timefly_core::geo::RenderDir;
        use timefly_core::region::grid::{Field, RegionSpec};
        let field = Field::dry(4, 1000.0, vec![0.0; 16], vec![[0; 4]; 16]);
        let grid = Arc::new(RegionGrid {
            spec: RegionSpec::new(RenderDir(DVec3::Y), YearsBp(0.0), 0),
            inner: field.clone(),
            apron: field,
            boulders: Vec::new(),
        });
        let mut world = World::new();
        world.init_resource::<Time<Virtual>>();
        world.insert_resource(colonies::Colonies {
            grid: Some(Arc::downgrade(&grid)),
            spots: vec![DVec3::new(10.0, 0.0, 20.0)],
            haulouts: vec![HauledOut {
                herd: Herd::Few,
                groups: vec![DVec3::new(-5.0, 0.0, 8.0)],
            }],
            penned: [30.0, 41.0]
                .map(|x| Penned {
                    animal: Species::Bison,
                    at: DVec3::new(x, 0.0, 0.0),
                    yaw: 0.5,
                    seed: 1,
                })
                .to_vec(),
            looked_for: 0,
        });
        world.insert_resource(Models::with_land_marks(vec![
            haulout_look(Herd::Tens);
            drinking::BASE
        ]));
        world.init_resource::<sightings::Sightings>();
        world.init_resource::<Ships>();
        let g = grid.clone();
        let marks = world
            .run_system_once(move |marked: Marked| marked.all(&g, DVec3::new(0.0, 500.0, 0.0)))
            .unwrap();
        assert_eq!(marks.len(), 4);
        assert_eq!(marks[0].at, DVec3::new(10.0, 0.0, 20.0));
        assert_eq!(marks[0].look, COLONY);
        assert_eq!(marks[1].at, DVec3::new(-5.0, 0.0, 8.0));
        assert_eq!(marks[1].look, haulout_look(Herd::Few));
        // Each animal of a penned herd has one mark, where it stands and as it is turned.
        for (mark, x) in marks[2..].iter().zip([30.0, 41.0]) {
            assert_eq!((mark.at.x, mark.yaw), (x, 0.5));
            assert_eq!(mark.look, alone(haulout_look(Herd::Tens)));
            assert_eq!((mark.look.dots, mark.look.floor_m), (1, 0.0));
        }
    }
}

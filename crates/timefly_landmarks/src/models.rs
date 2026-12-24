//! Landmark generators (landmark plan D5, B4): each stage's `model` and `params` become a mesh
//! in three levels of detail and the boxes the fly bounces off.
//!
//! Model space: `+x` along the footprint's length axis, `+z` across it (the region frame's
//! [`timefly_core::landmarks::Placed::point`] `across`), `+y` up from the footprint's base.
//! Colours are per part, generated, with no image files (O16); each colour and finish draws as
//! its own mesh and material ([`Model::looks`]).

use std::collections::HashMap;

use super::Seat;
use crate::prelude::*;
use bevy_math::{DQuat, DVec3};
use timefly_core::flight::obstacles::{Obstacle, ShellPiece};
use timefly_core::flight::underground::Room;
use timefly_core::landmarks::params::Params;
use timefly_core::landmarks::params::monuments::{Casing, Pyramid, Sphinx, SphinxSand};

use crate::geometry::Builder;

use super::beckon::WayIn;
use super::doors::{Door, Lamp};
use super::paintings::Painting;
use super::parts::face;

/// A level of detail (plan D5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Lod {
    /// Close-up parts, within [`FULL_RANGE_M`].
    Full,
    /// Massing and the major parts, within [`MID_RANGE_M`].
    Mid,
    /// The silhouette, out to [`far_range_m`].
    Far,
}

/// The lowest top (m) of a surface a model lays over its ground (water, paving, a lawn, an
/// arena floor). A landmark on a pad is seated [`super::EMBED_M`] (0.3 m) below the drawn ground,
/// so a surface lower than that lies under the pad, and one just over it fights the pad for the
/// depth test at range: Angkor's moat water at 0.3 m drew as bare pad from 800 m (2026-12-10).
/// The World Trade Center's pools found the same margin first.
pub const GROUND_TOP_M: f32 = 0.55;

/// Full detail within this distance (m) of the footprint.
pub const FULL_RANGE_M: f64 = 900.0;
/// Mid detail within this distance (m).
pub const MID_RANGE_M: f64 = 4_000.0;

/// How far (m) a landmark of longest side `size_m` draws its far tier (plan D9): to
/// 150 times its size, at least the mid range and at most 60 km.
pub fn far_range_m(size_m: f64) -> f64 {
    (size_m * 150.0).clamp(MID_RANGE_M, 60_000.0)
}

/// The tier to draw at distance `d` (m) from the footprint, with full/mid thresholds scaled by
/// `lod_scale` (clamped to `[0, 1]`) while keeping [`far_range_m`] unchanged.
pub fn lod_at_scaled(d: f64, size_m: f64, lod_scale: f64) -> Option<Lod> {
    let s = lod_scale.clamp(0.0, 1.0);
    if d <= FULL_RANGE_M * s {
        Some(Lod::Full)
    } else if d <= MID_RANGE_M * s {
        Some(Lod::Mid)
    } else if d <= far_range_m(size_m) {
        Some(Lod::Far)
    } else {
        None
    }
}

/// The tier to draw at distance `d` (m) from the footprint, if any.
pub fn lod_at(d: f64, size_m: f64) -> Option<Lod> {
    lod_at_scaled(d, size_m, 1.0)
}

/// A box the fly bounces off, in model space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Collider {
    /// Rotation around +Y in the model frame, in Bevy radians.
    pub yaw: f32,
    pub centre: Vec3,
    pub half: Vec3,
    /// The leaning piece of a round shell that it holds, if it is not the whole box.
    pub shell: Option<ShellPiece>,
}

impl Collider {
    /// What the fly meets, with the box's middle at `centre_m` and its `+x` turned to `yaw`.
    pub fn obstacle(&self, centre_m: DVec3, yaw: f32) -> Obstacle {
        let Some(piece) = self.shell else {
            return Obstacle::OrientedBox {
                centre_m,
                half_m: self.half,
                yaw,
            };
        };
        let out = DQuat::from_rotation_y(f64::from(yaw)) * DVec3::X;
        Obstacle::Shell {
            axis_m: centre_m - out * f64::from(piece.bounds().0),
            yaw,
            piece,
        }
    }

    /// Whether a ball of `radius` at `p` touches it, in model space.
    #[cfg(test)]
    pub(crate) fn hits(&self, p: Vec3, radius: f32) -> bool {
        self.obstacle(self.centre.as_dvec3(), self.yaw)
            .holds(p.as_dvec3(), f64::from(radius))
    }
}

/// How daylight dies away in a mine: its matte parts take the light of its lamps alone beyond
/// the mouth.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dusk {
    /// A point in the mouth, and the unit vector in through it: along a tunnel, or down a shaft.
    pub mouth: Vec3,
    pub inward: Vec3,
    /// How far in (m) daylight falls to 1/e.
    pub fade_m: f32,
}

/// How a part's surface takes the light.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Finish {
    /// Stone, brick, metal, paint: rough, lit by the sun and the sky's ambient light alone.
    #[default]
    Matte,
    /// A glass curtain wall: the part's colour is the glass's body seen through its face, and
    /// the face mirrors the sky (tinted by that colour) more strongly toward grazing views, so
    /// each facet reads its own share of the sky.
    Glass,
    /// Coursed stone masonry (kit `Surface::Stone`).
    Stone,
    /// Weathered brickwork in English bond (kit `Surface::BakedBrick`).
    Brick,
    /// Hand-trowelled lime/mud plaster (kit `Surface::MudPlaster`).
    Plaster,
    /// Bright limewash plaster (kit `Surface::Whitewash`).
    Whitewash,
    /// Timber planks and framing (kit `Surface::Timber`), the grain upright.
    Timber,
    /// The same timber laid level, its grain along `x`: a ship's sides and deck.
    Planking,
    /// Fired clay roof tiles (kit `Surface::RoofTile`).
    RoofTile,
    /// Falling water: white strands that run down the part as time goes by, over darker water. On
    /// a level face it boils, as at a fall's foot. Its colour is the white water's.
    Falls,
    /// A lake's surface: small ripples that drift over it and mirror the sky at a low view. Its
    /// colour is the deep water's.
    Pond,
}

/// What one of a model's meshes is drawn with: its colour (sRGB) and finish.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Look {
    pub colour: [u8; 3],
    pub finish: Finish,
}

impl Look {
    pub const fn matte(colour: [u8; 3]) -> Self {
        Look {
            colour,
            finish: Finish::Matte,
        }
    }
}

/// One generated model: its coloured parts and its colliders.
#[derive(Default)]
pub struct Model {
    /// Each part's builder, look, and whether it is smooth shaded.
    parts: Vec<(Builder, Look, bool)>,
    pub colliders: Vec<Collider>,
    /// The doors that open for the fly ([`super::doors`]), drawn and collided with apart from the
    /// parts and colliders, and the lamps that light the rooms behind them.
    pub doors: Vec<Door>,
    pub lamps: Vec<Lamp>,
    /// Its entrances from outside ([`super::beckon`]).
    pub ways_in: Vec<WayIn>,
    /// The pictures on its walls ([`super::paintings`]), drawn apart from the parts.
    pub paintings: Vec<Painting>,
    /// Its rooms under the ground, where the fly is held over their floors and not the hill
    /// ([`timefly_core::flight::underground`]), in model space.
    pub rooms: Vec<Room>,
    /// How daylight dies away in them.
    pub dusk: Option<Dusk>,
    /// Default finish applied to subsequent [`Model::part`] calls.
    finish: Finish,
}

impl Model {
    pub(super) fn set_finish(&mut self, finish: Finish) -> Finish {
        std::mem::replace(&mut self.finish, finish)
    }

    pub(super) fn part(&mut self, colour: [u8; 3]) -> &mut Builder {
        let look = Look {
            colour,
            finish: self.finish,
        };
        self.parts.push((Builder::default(), look, false));
        &mut self.parts.last_mut().expect("just pushed").0
    }

    /// A part of glass ([`Finish::Glass`]): a curtain wall of `colour`, flat shaded so each
    /// facet mirrors its own share of the sky.
    pub(super) fn glass_part(&mut self, colour: [u8; 3]) -> &mut Builder {
        let look = Look {
            colour,
            finish: Finish::Glass,
        };
        self.parts.push((Builder::default(), look, false));
        &mut self.parts.last_mut().expect("just pushed").0
    }

    /// A part shaded smooth across its facets (a carved or drifted surface), keeping creases
    /// sharper than 70°.
    pub(super) fn smooth_part(&mut self, colour: [u8; 3]) -> &mut Builder {
        self.parts
            .push((Builder::default(), Look::matte(colour), true));
        &mut self.parts.last_mut().expect("just pushed").0
    }

    /// A part of the current finish shaded round across its facets (a dome, a drum, a vault),
    /// keeping creases sharper than 70°.
    pub(super) fn round_part(&mut self, colour: [u8; 3]) -> &mut Builder {
        let look = Look {
            colour,
            finish: self.finish,
        };
        self.parts.push((Builder::default(), look, true));
        &mut self.parts.last_mut().expect("just pushed").0
    }

    /// Give each colour one finish, the one most of its triangles were drawn in, so that it
    /// stays one mesh.
    pub(super) fn one_finish_a_colour(&mut self) {
        let mut drawn: HashMap<Look, usize> = HashMap::new();
        for (b, look, _) in &self.parts {
            *drawn.entry(*look).or_default() += b.mesh().count_vertices();
        }
        let mut chosen: HashMap<[u8; 3], (usize, Finish)> = HashMap::new();
        for (_, look, _) in &self.parts {
            let n = drawn[look];
            let best = chosen.entry(look.colour).or_insert((n, look.finish));
            if n > best.0 {
                *best = (n, look.finish);
            }
        }
        for (_, look, _) in &mut self.parts {
            look.finish = chosen[&look.colour].1;
        }
    }

    /// Take in `other`'s parts and colliders, its doors and its lamps.
    pub fn extend(&mut self, other: Model) {
        self.parts.extend(other.parts);
        self.colliders.extend(other.colliders);
        self.doors.extend(other.doors);
        self.lamps.extend(other.lamps);
        self.ways_in.extend(other.ways_in);
        self.paintings.extend(other.paintings);
        self.rooms.extend(other.rooms);
        self.dusk = self.dusk.or(other.dusk);
    }

    /// Take in `other`'s parts and colliders turned by `yaw` (radians, from `+x` toward `+z`)
    /// about `about` in the ground plane. Keep each box in its own axes.
    pub(super) fn extend_turned(&mut self, other: Model, about: Vec2, yaw: f32) {
        let back = Vec2::from_angle(yaw).rotate(about);
        self.extend_placed(other, about - back, yaw);
    }

    /// Take in `other`'s parts and colliders, its doors and its lamps, turned by `yaw` (radians,
    /// from `+x` toward `+z`) about the origin and shifted to `origin` in the ground plane.
    pub(super) fn extend_placed(&mut self, other: Model, origin: Vec2, yaw: f32) {
        let (sin, cos) = yaw.sin_cos();
        let place = |p: Vec3| {
            Vec3::new(
                origin.x + p.x * cos - p.z * sin,
                p.y,
                origin.y + p.x * sin + p.z * cos,
            )
        };
        // The model's +x toward +z is negative yaw about Bevy's +Y.
        let place_box = |c: Collider| Collider {
            centre: place(c.centre),
            yaw: c.yaw - yaw,
            ..c
        };
        for (b, look, smooth) in other.parts {
            let mut t = Builder::default();
            t.append_with(&b, place);
            self.parts.push((t, look, smooth));
        }
        self.colliders
            .extend(other.colliders.into_iter().map(place_box));
        let flat = |p: Vec2| place(p.extend(0.0).xzy()).xz();
        self.doors
            .extend(other.doors.into_iter().map(|d| d.placed(flat)));
        self.ways_in
            .extend(other.ways_in.into_iter().map(|w| WayIn {
                at: flat(w.at),
                inward: Vec2::from_angle(yaw).rotate(w.inward),
                ..w
            }));
        self.paintings
            .extend(other.paintings.into_iter().map(|p| p.placed(place)));
        self.rooms.extend(other.rooms.into_iter().map(|r| Room {
            ends: r.ends.map(|e| place(e.as_vec3()).as_dvec3()),
            ..r
        }));
        self.dusk = self.dusk.or(other.dusk.map(|d| Dusk {
            mouth: place(d.mouth),
            inward: place(d.inward) - place(Vec3::ZERO),
            ..d
        }));
        self.lamps.extend(other.lamps.into_iter().map(|l| Lamp {
            at: place(l.at),
            room: place_box(l.room),
            ..l
        }));
    }

    /// Take in `other`'s parts through `place`, which may tip or stretch them. Its colliders stay
    /// behind: a tipped shaft's boxes are the caller's to step along its lean.
    pub(super) fn extend_tipped(&mut self, other: Model, place: impl Fn(Vec3) -> Vec3) {
        for (b, look, smooth) in other.parts {
            let mut t = Builder::default();
            t.append_with(&b, &place);
            self.parts.push((t, look, smooth));
        }
    }

    /// Lift every part and collider by `y`. Its doors and lamps stay: hang them afterwards.
    pub(super) fn raise(&mut self, y: f32) {
        for (b, ..) in &mut self.parts {
            let mut t = Builder::default();
            t.append_shifted(b, Vec3::Y * y);
            *b = t;
        }
        for c in &mut self.colliders {
            c.centre.y += y;
        }
    }

    /// Batch flat, matching materials before converting a compound's parts into GPU meshes.
    pub(super) fn batch_flat_parts(&mut self) {
        let mut combined = Vec::<(Builder, Look, bool)>::new();
        for (builder, look, smooth) in self.parts.drain(..) {
            if !smooth
                && let Some((dest, _, _)) = combined.iter_mut().find(|(_, l, s)| *l == look && !*s)
            {
                dest.append_shifted(&builder, Vec3::ZERO);
            } else {
                combined.push((builder, look, smooth));
            }
        }
        self.parts = combined;
    }

    pub(super) fn collide(&mut self, centre: Vec3, size: Vec3) {
        self.colliders.push(Collider {
            shell: None,
            yaw: 0.,
            centre,
            half: size / 2.0,
        });
    }

    /// Every part's triangles, in model space, for checks.
    pub fn triangles(&self) -> impl Iterator<Item = [Vec3; 3]> + '_ {
        self.parts.iter().flat_map(|(b, _, _)| b.faces())
    }

    /// The parts as meshes, flat shaded unless made smooth, one per look (colour and finish), in
    /// the order the looks first appear. Each look draws with its own material, whose emissive
    /// keeps the shade floor the boats, birds and settlements keep: faces turned from the sun are
    /// not black.
    pub fn looks(&self) -> Vec<(Look, Mesh)> {
        let mut out: Vec<(Look, Mesh)> = Vec::new();
        for (b, look, smooth) in &self.parts {
            if b.is_empty() {
                continue;
            }
            let is_surface = !matches!(look.finish, Finish::Matte | Finish::Glass);
            let m = if *smooth {
                let mut m = b.smooth_mesh();
                if !is_surface {
                    // The flat matte/glass meshes carry no second UV set: drop it so the two merge.
                    m.remove_attribute(Mesh::ATTRIBUTE_UV_1);
                }
                m
            } else {
                let mut m = b.mesh();
                if is_surface
                    && let Some(bevy_mesh::VertexAttributeValues::Float32x3(pos)) =
                        m.attribute(Mesh::ATTRIBUTE_POSITION)
                {
                    let uv0: Vec<[f32; 2]> = pos.iter().map(|q| [q[0], q[1]]).collect();
                    let uv1: Vec<[f32; 2]> = pos.iter().map(|q| [q[2], 0.0]).collect();
                    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv0);
                    m.insert_attribute(Mesh::ATTRIBUTE_UV_1, uv1);
                }
                m
            };
            match out.iter_mut().find(|(l, _)| l == look) {
                Some((_, o)) => o.merge(&m).expect("landmark parts share attributes"),
                None => out.push((*look, m)),
            }
        }
        out
    }

    /// Every part in one mesh, its colours in the vertices: for something small that moves, drawn
    /// with one material.
    pub fn painted(&self) -> Mesh {
        let mut layers = self.parts.iter().filter(|(b, ..)| !b.is_empty()).map(
            |(b, Look { colour, .. }, smooth)| {
                let mut m = if *smooth { b.smooth_mesh() } else { b.mesh() };
                m.remove_attribute(Mesh::ATTRIBUTE_UV_1);
                let [r, g, b] = *colour;
                let value = Color::srgb_u8(r, g, b).to_linear().to_f32_array();
                m.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![value; m.count_vertices()]);
                m
            },
        );
        let mut mesh = layers.next().expect("a model with parts");
        for layer in layers {
            mesh.merge(&layer).expect("parts share attributes");
        }
        mesh
    }

    /// [`Model::looks`] by colour alone, for the checks and the colour-keyed passes (a glass
    /// part and a matte part of one colour stay two meshes).
    pub fn meshes(&self) -> Vec<([u8; 3], Mesh)> {
        self.looks()
            .into_iter()
            .map(|(look, m)| (look.colour, m))
            .collect()
    }
}

/// A frustum of a square pyramid's ring between half-sizes `s0` at `y0` and `s1` at `y1`,
/// centred on the axis: four quads facing out.
fn ring(b: &mut Builder, y0: f32, y1: f32, s0: Vec2, s1: Vec2) {
    let corners = |y: f32, s: Vec2| {
        [
            Vec3::new(-s.x, y, -s.y),
            Vec3::new(s.x, y, -s.y),
            Vec3::new(s.x, y, s.y),
            Vec3::new(-s.x, y, s.y),
        ]
    };
    let (lo, hi) = (corners(y0, s0), corners(y1, s1));
    for k in 0..4 {
        let j = (k + 1) % 4;
        b.add(&[lo[k], lo[j], hi[j], hi[k]], &[[0, 2, 1], [0, 3, 2]]);
    }
}

/// A flat square of half-size `s` at height `y`, facing up (or down where `up` is false).
fn cap(b: &mut Builder, y: f32, s: Vec2, up: bool) {
    let p = [
        Vec3::new(-s.x, y, -s.y),
        Vec3::new(s.x, y, -s.y),
        Vec3::new(s.x, y, s.y),
        Vec3::new(-s.x, y, s.y),
    ];
    if up {
        b.add(&p, &[[0, 2, 1], [0, 3, 2]]);
    } else {
        b.add(&p, &[[0, 1, 2], [0, 2, 3]]);
    }
}

/// A colour jittered by up to ±`amount` per channel, from `seed`.
pub(super) fn jitter([r, g, b]: [u8; 3], seed: u32, amount: i32) -> [u8; 3] {
    let h = seed.wrapping_mul(0x9E37_79B9).rotate_left(13) ^ 0x85EB_CA6B;
    let d = (h % (2 * amount as u32 + 1)) as i32 - amount;
    [r, g, b].map(|c| (i32::from(c) + d).clamp(0, 255) as u8)
}

/// Dressed Tura limestone, the pyramids' casing.
const CASING: [u8; 3] = [226, 214, 186];
/// The weathered core blocks.
const CORE: [u8; 3] = [184, 162, 126];
/// Aswan granite.
const GRANITE: [u8; 3] = [148, 92, 80];
/// Wind-blown sand, matched to the desert ground it drifts from as drawn in sun (the 2026-12-08
/// renders found [216, 186, 134] read paler than the ground beside it).
const SAND: [u8; 3] = [200, 163, 101];
/// The Sphinx's yellow limestone.
const SPHINX_STONE: [u8; 3] = [158, 134, 100];
/// The Sphinx's head and nemes: the harder, paler upper bed.
const SPHINX_HEAD: [u8; 3] = [190, 172, 136];
/// The paws and the lower body's casing blocks, restored in later stone.
const SPHINX_PAWS: [u8; 3] = [148, 124, 92];

/// The generator for a stage's model, given its typed parameters and where the shell seats it
/// (`seat`: the street ends and drawn ground some models fit to), or `None` where the
/// parameters don't describe a drawable landmark.
pub fn build(params: &Params, seat: &Seat, lod: Lod) -> Option<Model> {
    use Params as P;
    match params {
        P::Pyramid(p) => pyramid(p, lod),
        P::ChannelTerminal(p) => super::channel_terminals::build(p, seat, lod),
        P::EuropeanMonument(p) => super::european_castles::build(p, seat, lod),
        P::SurveyedMound(p) => super::surveyed_mound::build(p, lod),
        P::PudongWaterfront(p) => super::pudong_waterfront::build(p, lod),
        P::TerracedWater(p) => compact(super::terraces::build(&p.site, lod)?),
        P::SemucChampey(_) => compact(super::semuc::pools(lod)),
        P::Carthage(p) => compact(super::carthage::build(p, lod)?),
        P::CulturalSite(p) => super::cultural_sites::build(p, lod),
        P::Sphinx(p) => sphinx(p, lod),
        P::StoneCircle(p) => super::stones::stone_circle(p, lod),
        P::Stadium(p) => super::stadium::stadium(p, lod),
        P::ArchBridge(p) => super::arches::arch_bridge(p, seat, lod),
        P::SuspensionBridge(p) => super::bridges::suspension_bridge(p, seat, lod),
        P::CantileverBridge(p) => super::cantilevers::cantilever_bridge(p, seat, lod),
        P::BasculeBridge(p) => super::bascules::bascule_bridge(p, seat, lod),
        P::CliffNiches(p) => super::carvings::cliff_niches(p, lod),
        P::MoaiRow(p) => super::moai::moai_row(p, lod),
        P::SummitHeads(p) => super::carvings::summit_heads(p, lod),
        P::RockTemple(p) => super::temples::rock_temple(p, lod),
        P::Lighthouse(p) => super::lighthouses::lighthouse(p, seat, lod),
        P::LockFlight(p) => super::locks::lock_flight(p, lod),
        P::Liberty(p) => super::statues::liberty(p, lod),
        P::SetbackTower(p) => super::towers::setback_tower(p, lod),
        P::FootprintBlocks(p) => super::blocks::footprint_blocks(p, lod),
        P::NarrowIsland(p) => super::blocks::narrow_island(p),
        P::ShellHouse(p) => super::shells::shell_house(p, lod),
        P::Park(p) => super::park::park(p, lod),
        P::LondonEye(_) => Some(super::london_eye::build(lod)),
        P::LatticeTower(p) => super::lattice::lattice_tower(p, lod),
        P::AbbeyMount(_) | P::Monastery(_) => abbey(params, lod),
        P::Causeway(p) => super::causeways::causeway(p, seat, lod),
        P::Dam(p) => super::dams::dam(p, lod),
        P::Mughal(p) => super::mughal::mughal(p, lod),
        P::KhmerTemple(p) => super::khmer::khmer_temple(p, lod),
        P::Colosseum(p) => super::colosseum::colosseum(p, lod),
        P::StPeters(p) => super::basilica::st_peters(p, lod),
        P::Terraces(p) => super::inca::terraces(p, lod),
        P::SagradaFamilia(p) => super::gaudi::sagrada_familia(p, lod),
        P::PuebloGreatHouse(p) => super::earthworks::pueblo(p, lod),
        P::PovertyPoint(p) => super::earthworks::poverty_point(p, lod),
        P::TaludTablero(p) => super::mesoamerica::talud_tablero(p, lod),
        P::GravityDam(p) => super::gorges::gravity_dam(p, lod),
        P::ShipLift(p) => super::gorges::ship_lift(p, lod),
        P::RockCitadel(p) => super::sinhala::rock_citadel(p, lod),
        P::PalaceHalls(p) => super::imperial::palace_halls(p, lod),
        P::TempleField(p) => super::pagan::temple_field(p, seat, lod),
        P::RiverMonument(p) => super::river_temples::build(p, seat, lod),
        P::FortifiedHalls(p) => super::castles::build(p, lod),
        P::SteppedEarthwork(p) => super::ancient_monuments::build(p, seat, lod),
        P::NubianCemetery(p) => super::nubian::cemetery(p, lod),
        P::RomanMilecastle(p) => super::milecastle::build(p, lod),
        P::SultanahmetPrecinct(p) => super::sultanahmet::build(p, seat, lod),
        P::StoneMonument(p) => super::stone_monuments::build(p, seat, lod),
        P::HistoricSanctuary(p) => super::historic_sanctuaries::build(p, seat, lod),
        P::HistoricPrecinct(p) => super::precincts::precinct(p, lod),
        P::SurveyedLandscape(p) => super::landscapes::landscape(p, seat, lod),
        P::PotalaPalace(p) => super::tibetan::palace(p, lod),
        P::PillarEnclosures(p) => super::enclosures::enclosures(p, lod),
        P::DoricTemple(p) => super::doric::temple(p, lod),
        P::ForthBridge(_) => super::modern_spans::forth(lod),
        P::MillauViaduct(_) => super::modern_spans::millau(lod),
        P::UnityStatue(_) => super::modern_spans::unity(lod),
        P::LujiazuiTower(p) => super::lujiazui::tower(p, lod),
        P::Westminster(p) => super::engineering::westminster(p, lod),
        P::Chrysler(p) => compact(super::city_towers::chrysler(lod, p.completed)),
        P::Petronas(_) => compact(super::city_towers::petronas(lod)),
        P::CnTower(_) => compact(super::city_towers::cn(lod)),
        P::Taipei101(_) => compact(super::city_towers::taipei(lod)),
        P::TokyoSkytree(_) => compact(super::city_towers::skytree(lod)),
        P::Daibutsu(p) => compact(super::modern_sites::daibutsu(
            p.nara,
            p.hall_width_m,
            p.damaged,
            lod,
        )),
        P::PonteVecchio(p) => compact(super::modern_sites::ponte(p.timber, p.corridor, lod)),
        P::Neuschwanstein(p) => compact(super::modern_sites::castle(p.year, lod)),
        P::MarinaBaySands(_) => compact(super::modern_sites::sands(lod)),
        P::GuggenheimNy(p) => compact(super::guggenheim::manhattan(lod, p.annex_m, p.lobby)),
        P::GuggenheimAbuDhabi(_) => compact(super::guggenheim::abu_dhabi(lod)),
        P::Reflector(p) => super::engineering::reflector(p, lod),
        P::OpenPit(p) => super::engineering::open_pit(p, lod),
        P::NationalMall(p) => super::engineering::mall(p, lod),
        P::ReclaimedShores(p) => super::engineering::shores(p, lod),
        P::KansaiTerminal(_) => super::engineering::terminal(lod),
        P::Etoile(p) => super::engineering::etoile(p, lod),
        P::MonksMound(p) => super::kofun::monks_mound(p, lod),
        P::Kofun(p) => super::kofun::kofun(p, lod),
        P::FormalGarden(p) => super::baroque::formal_garden(p, lod),
        P::CliffBuddha(p) => super::buddha::cliff_buddha(p, lod),
        P::SummitStatue(p) => super::redeemer::summit_statue(p, lod),
        P::SurveyedParts(p) => super::domes::surveyed_parts(p, lod),
        P::WorldSite(p) => compact(super::world::build(
            &p.site,
            p.phase.as_deref(),
            seat.approach_end_m,
            lod,
        )?),
    }
}

/// A Cistercian abbey of the monasteries' table, or an abbey mount.
fn abbey(params: &Params, lod: Lod) -> Option<Model> {
    match params {
        Params::Monastery(p) => super::world::abbey(p, lod),
        Params::AbbeyMount(p) => super::abbey::abbey_mount(p, lod),
        _ => None,
    }
}

#[cfg(test)]
#[path = "models_json_tests.rs"]
mod json;
#[cfg(test)]
pub(crate) use json::{ShippedJson, from_json, parse};

/// `params` as its variant `$v`, for tests: panics, naming the model, where it is another.
#[cfg(test)]
macro_rules! typed {
    ($params:expr, $v:ident) => {
        match &$params {
            timefly_core::landmarks::params::Params::$v(p) => p,
            other => panic!("expected {}, got {}", stringify!($v), other.model()),
        }
    };
}
#[cfg(test)]
pub(crate) use typed;

/// Combine the repeated material colours of a compound into a single mesh per colour.
fn compact(mut model: Model) -> Option<Model> {
    model.batch_flat_parts();
    (!model.parts.is_empty()).then_some(model)
}

/// A square pyramid (Giza): `base_m`, `height_m` (as it stands at this stage), `casing` one of
/// `smooth`, `stripped` (stepped core), `cap` (casing left near the apex, Khafre) or
/// `granite_base` (Menkaure's granite lower courses); `gash` cuts the north face (Menkaure, 1196).
fn pyramid(p: &Pyramid, lod: Lod) -> Option<Model> {
    let (base, height, casing) = (p.base_m, p.height_m, p.casing);
    let gash = p.gash.is_some();
    let mut m = Model::default();
    let half = base / 2.0;
    if casing == Casing::Steps {
        step_pyramid(&mut m, half, height, p.steps.map_or(4.0, |n| n as f32), lod);
        pyramid_colliders(&mut m, |y| half * (1.0 - y / height), height);
        return Some(m);
    }
    // The faces keep the built slope (Khufu about 51.8°), so a lowered top leaves a platform.
    let slope = match casing {
        Casing::Smooth | Casing::GraniteBase if !gash => half / height,
        _ => half / (height * 1.06),
    };
    let size_at = |y: f32| (half - y * slope).max(0.0);
    let granite_top = if casing == Casing::GraniteBase {
        0.17 * height
    } else {
        0.0
    };
    let cap_from = if casing == Casing::Cap {
        0.78 * height
    } else {
        height
    };
    let stepped = matches!(casing, Casing::Stripped | Casing::Cap) || gash;
    let top = size_at(height);
    if lod == Lod::Far || !stepped {
        // Smooth faces: granite below, then the casing to the apex or the platform.
        if granite_top > 0.0 {
            ring(
                m.part(GRANITE),
                0.0,
                granite_top,
                Vec2::splat(half),
                Vec2::splat(size_at(granite_top)),
            );
        }
        let colour = if stepped { CORE } else { CASING };
        let b = m.part(colour);
        ring(
            b,
            granite_top,
            height,
            Vec2::splat(size_at(granite_top)),
            Vec2::splat(top),
        );
        if top > 0.0 {
            cap(b, height, Vec2::splat(top), true);
        }
    } else {
        // Stepped core: one course a metre close up, five a step at mid range.
        let course = if lod == Lod::Full { 1.0 } else { 5.0 };
        let inset = 1.6;
        let mut y = 0.0;
        let mut i = 0u32;
        while y < cap_from - 1e-3 {
            let next = (y + course).min(cap_from);
            let s = Vec2::splat((size_at(y) - if y < granite_top { 0.0 } else { inset }).max(0.5));
            let s_next = Vec2::splat((size_at(next) - inset).max(0.5));
            let colour = if y < granite_top {
                jitter(GRANITE, i, 6)
            } else {
                jitter(CORE, i, 9)
            };
            let b = m.part(colour);
            ring(b, y, next, s, s);
            if gash && y >= 0.07 * height && next <= 0.57 * height {
                // Al-Aziz Uthman's 1196 cut: a scar down the north (-x) face, dark on each
                // course's riser and tread.
                let b = m.part([124, 102, 74]);
                let (out, back, w) = (s.x + 0.05, s_next.x.min(s.x) + 0.05, base * 0.06);
                let quad = |x0: f32, y0: f32, x1: f32, y1: f32| {
                    [
                        Vec3::new(-x0, y0, -w),
                        Vec3::new(-x0, y0, w),
                        Vec3::new(-x1, y1, w),
                        Vec3::new(-x1, y1, -w),
                    ]
                };
                let lip = next + 0.05;
                face(b, &quad(out, y, out, lip), Vec3::NEG_X);
                face(b, &quad(out, lip, back, lip), Vec3::Y);
            }
            let b = m.part(colour);
            if next < cap_from - 1e-3 || casing != Casing::Cap {
                ring(b, next, next, s, s_next.min(s));
            }
            y = next;
            i += 1;
        }
        if casing == Casing::Cap {
            let b = m.part(CASING);
            ring(
                b,
                cap_from,
                height,
                Vec2::splat(size_at(cap_from) - 0.4),
                Vec2::splat(top),
            );
            if top > 0.0 {
                cap(b, height, Vec2::splat(top), true);
            }
        } else {
            cap(
                m.part(jitter(CORE, i, 9)),
                cap_from,
                Vec2::splat((size_at(cap_from) - inset).max(0.5)),
                true,
            );
        }
    }
    cap(m.part(CORE), 0.0, Vec2::splat(half), false);
    pyramid_colliders(&mut m, size_at, height);
    Some(m)
}

/// A step pyramid of `steps` platforms (Giza's G3-b and G3-c), each a vertical tier whose outer
/// edge follows the line from the base to the apex; smooth faces in the far tier.
fn step_pyramid(m: &mut Model, half: f32, height: f32, steps: f32, lod: Lod) {
    let n = steps.round().max(1.0) as u32;
    let b = m.part(CORE);
    if lod == Lod::Far {
        ring(b, 0.0, height, Vec2::splat(half), Vec2::ZERO);
        cap(b, 0.0, Vec2::splat(half), false);
        return;
    }
    let rise = height / n as f32;
    for k in 0..n {
        let (y0, y1) = (k as f32 * rise, (k + 1) as f32 * rise);
        // Tier k stands at the slope line's width halfway up it.
        let s = Vec2::splat(half * (1.0 - (k as f32 + 0.5) / n as f32));
        let above = Vec2::splat(half * (1.0 - (k as f32 + 1.5) / n as f32)).max(Vec2::ZERO);
        ring(b, y0, y1, s, s);
        if k + 1 < n {
            ring(b, y1, y1, s, above);
        } else {
            cap(b, y1, s, true);
        }
    }
    // The ground course out to the full base, and the underside.
    ring(
        b,
        0.0,
        0.0,
        Vec2::splat(half),
        Vec2::splat(half * (1.0 - 0.5 / n as f32)),
    );
    cap(b, 0.0, Vec2::splat(half), false);
}

/// Colliders for a pyramid whose half-size at height `y` is `half_at(y)`: horizontal slices, so
/// the fly climbs the faces step by step.
fn pyramid_colliders(m: &mut Model, half_at: impl Fn(f32) -> f32, height: f32) {
    let slices = 16;
    for k in 0..slices {
        let (y0, y1) = (
            height * k as f32 / slices as f32,
            height * (k + 1) as f32 / slices as f32,
        );
        let s = 2.0 * half_at(0.5 * (y0 + y1));
        m.collide(
            Vec3::new(0.0, 0.5 * (y0 + y1), 0.0),
            Vec3::new(s, y1 - y0, s),
        );
    }
}

/// The Great Sphinx, generated in code (plan B4; no openly licensed scan is used yet): a
/// crouching lion `length_m` long (head towards `+x`), `height_m` to the top of the head,
/// `width_m` across the haunches; `sand` one of `clear`, `front` (paws dug out), `shoulders`;
/// `nose` whether it still has one; `roman_stair` the stair before the paws.
fn sphinx(p: &Sphinx, lod: Lod) -> Option<Model> {
    let (length, height, width) = (p.length_m, p.height_m, p.width_m);
    let mut m = Model::default();
    let x0 = -length / 2.0;
    let at = |t: f32| x0 + t * length;
    let w = 0.5 * width;
    // The lion's body, rump to chest: elliptical sections sunk a third below the ground, so the
    // flanks stand near vertical where they meet it. The rounded haunch at the rear, a waist
    // drawn in behind the ribs, and the deeper chest and shoulders under the head give the
    // lion's line from the side. `[t along, top / height, half-width / w]`.
    let body: [[f32; 3]; 11] = [
        [0.0, 0.16, 0.36],
        [0.015, 0.34, 0.74],
        [0.045, 0.47, 0.92],
        [0.11, 0.54, 1.0],
        [0.2, 0.5, 0.94],
        [0.33, 0.43, 0.74],
        [0.46, 0.45, 0.76],
        [0.58, 0.55, 0.9],
        [0.68, 0.63, 0.98],
        [0.76, 0.6, 0.88],
        [0.8, 0.46, 0.7],
    ];
    let sections: Vec<[f32; 4]> = body
        .iter()
        .map(|&[t, top, half]| {
            let top = top * height;
            [at(t), 0.35 * top, 0.65 * top, half * w]
        })
        .collect();
    let sections = if lod == Lod::Far {
        vec![
            sections[0],
            sections[3],
            sections[5],
            sections[8],
            sections[10],
        ]
    } else {
        sections
    };
    crate::geometry::profile(m.smooth_part(SPHINX_STONE), &sections, 0.0);
    if lod != Lod::Far {
        // The hind legs folded along the lower flanks: the thigh swelling out of the haunch, and
        // the shin and paw lying forward along the ground beside the waist, so the haunch reads
        // from the side. `[t along, centre / height, vertical radius / height, half-thickness / w]`.
        let thigh = [
            [0.02, 0.16, 0.08, 0.08],
            [0.07, 0.2, 0.24, 0.17],
            [0.15, 0.19, 0.26, 0.19],
            [0.23, 0.12, 0.15, 0.14],
            [0.3, 0.05, 0.06, 0.08],
        ];
        let shin = [
            [0.2, 0.04, 0.05, 0.09],
            [0.3, 0.045, 0.06, 0.1],
            [0.4, 0.035, 0.05, 0.09],
            [0.44, 0.02, 0.02, 0.05],
        ];
        for side in [-1.0, 1.0] {
            for (limb, z) in [(&thigh[..], 0.97), (&shin[..], 0.86)] {
                let sections: Vec<[f32; 4]> = limb
                    .iter()
                    .map(|&[t, y, r, half]| [at(t), y * height, r * height, half * w])
                    .collect();
                crate::geometry::profile(m.smooth_part(SPHINX_STONE), &sections, side * z * w);
            }
        }
    }
    // The head under the nemes, and the neck below it: the harder, paler bed (Member III).
    let head_x = at(0.76);
    {
        let b = m.part(SPHINX_HEAD);
        // The neck, and the nemes flaring out over the shoulders behind the head.
        b.cuboid(
            Vec3::new(head_x, 0.62 * height, 0.0),
            Vec3::new(0.08 * length, 0.24 * height, 0.28 * width),
            Quat::IDENTITY,
        );
        crate::geometry::profile(
            b,
            &[
                [
                    head_x - 0.06 * length,
                    0.66 * height,
                    0.06 * height,
                    0.24 * width,
                ],
                [
                    head_x - 0.035 * length,
                    0.78 * height,
                    0.16 * height,
                    0.24 * width,
                ],
                [
                    head_x + 0.01 * length,
                    0.83 * height,
                    0.17 * height,
                    0.22 * width,
                ],
                [
                    head_x + 0.045 * length,
                    0.81 * height,
                    0.15 * height,
                    0.17 * width,
                ],
            ],
            0.0,
        );
    }
    if lod != Lod::Far {
        // Forelegs and paws, stretched forward (refaced in later stone, a shade darker).
        let b = m.part(SPHINX_PAWS);
        for side in [-1.0, 1.0] {
            b.cuboid(
                Vec3::new(at(0.9), 0.1 * height, side * 0.24 * width),
                Vec3::new(0.24 * length, 0.2 * height, 0.2 * width),
                Quat::IDENTITY,
            );
        }
        // The nemes' lappets either side of the face.
        let b = m.part(SPHINX_HEAD);
        for side in [-1.0, 1.0] {
            b.cuboid(
                Vec3::new(head_x + 0.035 * length, 0.66 * height, side * 0.19 * width),
                Vec3::new(0.03 * length, 0.26 * height, 0.06 * width),
                Quat::IDENTITY,
            );
        }
        // The face, and the nose where it survives.
        let face_x = head_x + 0.055 * length;
        b.cuboid(
            Vec3::new(face_x, 0.78 * height, 0.0),
            Vec3::new(0.012 * length, 0.2 * height, 0.2 * width),
            Quat::IDENTITY,
        );
        if p.nose {
            b.cuboid(
                Vec3::new(face_x + 0.012 * length, 0.76 * height, 0.0),
                Vec3::new(0.015 * length, 0.06 * height, 0.05 * width),
                Quat::IDENTITY,
            );
        }
        if p.roman_stair {
            let s = m.part([186, 160, 120]);
            for k in 0..6 {
                s.cuboid(
                    Vec3::new(
                        length / 2.0 + 6.0 + k as f32 * 1.5,
                        0.25 + k as f32 * 0.5,
                        0.0,
                    ),
                    Vec3::new(1.5, 0.5 + k as f32 * 1.0, 12.0),
                    Quat::IDENTITY,
                );
            }
        }
    }
    let body_h = 0.5 * height;
    // Sand banked against it: to the shoulders over the whole body, or the rear only once the
    // front was dug out.
    match p.sand {
        SphinxSand::Shoulders => sand(&mut m, x0 - 8.0, length / 2.0 + 8.0, 0.75 * height, width),
        SphinxSand::Front => sand(&mut m, x0 - 8.0, x0 + 0.62 * length, 0.75 * height, width),
        SphinxSand::Clear => {}
    }
    m.collide(
        Vec3::new(x0 + 0.4 * length, 0.4 * body_h, 0.0),
        Vec3::new(0.8 * length, 0.8 * body_h, width),
    );
    m.collide(
        Vec3::new(x0 + 0.74 * length, 0.5 * (body_h + height), 0.0),
        Vec3::new(0.14 * length, height - body_h, 0.45 * width),
    );
    m.collide(
        Vec3::new(x0 + 0.9 * length, 0.12 * height, 0.0),
        Vec3::new(0.24 * length, 0.24 * height, 0.7 * width),
    );
    Some(m)
}

/// A drift of sand from `x0` to `x1`, `depth` deep at the body, sloping out on every side.
fn sand(m: &mut Model, x0: f32, x1: f32, depth: f32, width: f32) {
    // A rounded drift: elliptical sections sunk well below the ground, so the top is a low dome
    // and the flanks run out into the desert; the ends taper over `spread`.
    let spread = 1.6 * depth;
    let half = 0.5 * width + 6.0 + spread;
    let (sink, radius) = (0.9 * depth, 1.9 * depth);
    let section = |x: f32, share: f32| [x, -sink * share, radius * share, half * share.sqrt()];
    let sections = [
        section(x0 - spread, 0.2),
        section(x0, 0.85),
        section(x0 + 0.25 * (x1 - x0), 1.0),
        section(x1 - 0.25 * (x1 - x0), 1.0),
        section(x1, 0.85),
        section(x1 + spread, 0.2),
    ];
    crate::geometry::profile(m.smooth_part(SAND), &sections, 0.0);
    let mid = Vec3::new(0.5 * (x0 + x1), 0.0, 0.0);
    m.collide(
        mid + Vec3::Y * depth / 2.0,
        Vec3::new(x1 - x0, depth, width + 12.0),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::landmarks::table::shipped;

    /// The signed volume of a closed, outward-wound triangle soup.
    fn volume(m: &Model) -> f32 {
        m.triangles().map(|[a, b, c]| a.dot(b.cross(c)) / 6.0).sum()
    }

    #[test]
    fn every_shipped_stage_builds_at_every_lod() {
        for e in &shipped().entries {
            // A moved stage is never drawn at its old footprint.
            let drawn = e.stages.iter().filter(|s| s.state.has_footprint());
            for s in drawn {
                for lod in [Lod::Full, Lod::Mid, Lod::Far] {
                    let m = build(&s.params, &Seat::default(), lod)
                        .unwrap_or_else(|| panic!("{} {} {lod:?}", e.id, s.model()));
                    assert!(m.triangles().all(|t| t.iter().all(|p| p.is_finite())));
                    // A mine's faces look into its halls, not out of a solid.
                    if m.rooms.is_empty() {
                        assert!(volume(&m) > 0.0, "{} {} {lod:?}", e.id, s.from);
                    }
                    // A surveyed turf mesh supplies its own triangle-interpolated flight floor, and
                    // a park's trees stand on trunks the shell plants.
                    if !matches!(s.model(), "surveyed_mound" | "park") {
                        assert!(!m.colliders.is_empty(), "{} {} {lod:?}", e.id, s.from);
                    }
                    let meshes = m.meshes();
                    assert!(!meshes.is_empty());
                    assert!(meshes.iter().all(|(_, mesh)| mesh.count_vertices() > 0));
                    // One mesh per colour.
                    for (i, (c, _)) in meshes.iter().enumerate() {
                        assert!(
                            meshes[..i].iter().all(|(d, _)| d != c),
                            "{} {} {c:?}",
                            e.id,
                            s.from
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn every_fixed_stage_builds_with_its_street_ends() {
        // On fixed ground the shell seats the model with the drawn ground's height at the
        // footprint's two ends (`Seat::approach_end_m`): every model still builds with them.
        let mut refused = Vec::new();
        for e in &shipped().entries {
            if e.ground.kind == timefly_core::landmarks::GroundKind::Pad {
                continue;
            }
            for s in e.stages.iter() {
                if !s.state.has_footprint() {
                    continue;
                }
                let seat = Seat {
                    approach_end_m: Some([0.5, 12.0]),
                    ground: None,
                };
                if build(&s.params, &seat, Lod::Full).is_none() {
                    refused.push(format!("{} {} {}", e.id, s.model(), s.from));
                }
            }
        }
        assert!(refused.is_empty(), "{refused:#?}");
    }

    #[test]
    fn surfaces_over_a_pad_clear_the_seat() {
        // The seat sinks a pad's landmark EMBED_M below the ground, so a level surface laid
        // just over its base (water, paving, a lawn) lies under the pad or fights it at range.
        assert!(f64::from(GROUND_TOP_M) >= crate::EMBED_M + 0.25 - 1e-6);
        let mut low = Vec::new();
        for e in &shipped().entries {
            if e.ground.kind != timefly_core::landmarks::GroundKind::Pad {
                continue;
            }
            for s in e.stages.iter() {
                if !s.state.has_footprint() {
                    continue;
                }
                // The outer turf of a surveyed mound blends continuously into its seat.
                if s.model() == "surveyed_mound" {
                    continue;
                }
                let Some(m) = build(&s.params, &Seat::default(), Lod::Mid) else {
                    continue;
                };
                let area: f32 = m
                    .triangles()
                    .filter(|[a, b, c]| {
                        // Level and facing up: a laid surface, not a hill's gentle flank.
                        let up = (b - a).cross(c - a).y > 0.0;
                        let level = (a.y - b.y).abs().max((a.y - c.y).abs()) < 1e-3;
                        up && level && a.y > 0.01 && a.y < GROUND_TOP_M - 1e-3
                    })
                    .map(|[a, b, c]| (b - a).cross(c - a).length() / 2.0)
                    .sum();
                if area > 25.0 {
                    low.push(format!("{} {} ({area:.0} m²)", e.id, s.from));
                }
            }
        }
        assert!(low.is_empty(), "{low:#?}");
    }

    #[test]
    fn a_step_pyramid_climbs_in_its_platforms() {
        let p = parse(
            "pyramid",
            serde_json::json!({"base_m": 31.24, "height_m": 21.2, "casing": "steps", "steps": 4}),
        );
        let m = build(&p, &Seat::default(), Lod::Full).unwrap();
        // Horizontal faces at the ground, the three ledges and the top.
        let mut ledges: Vec<i32> = m
            .triangles()
            .filter(|[a, b, c]| (b - a).cross(c - a).normalize().y > 0.99)
            .map(|[a, _, _]| (a.y * 10.0).round() as i32)
            .collect();
        ledges.sort_unstable();
        ledges.dedup();
        assert_eq!(ledges, [0, 53, 106, 159, 212]);
        // Inside the slope line: never wider than the base, the top tier an eighth of it.
        let widest = m
            .triangles()
            .flatten()
            .map(|v| v.x.abs())
            .fold(0.0, f32::max);
        assert!((widest - 15.62).abs() < 0.01);
        assert!(volume(&m) > 0.0);
    }

    #[test]
    fn a_smooth_pyramid_has_the_volume_of_a_pyramid() {
        let p = parse(
            "pyramid",
            serde_json::json!({"base_m": 230.3, "height_m": 146.6, "casing": "smooth"}),
        );
        let m = build(&p, &Seat::default(), Lod::Full).unwrap();
        let expected = 230.3f32 * 230.3 * 146.6 / 3.0;
        assert!((volume(&m) / expected - 1.0).abs() < 1e-3, "{}", volume(&m));
    }

    #[test]
    fn the_stripped_core_steps_and_stays_inside_the_casing() {
        let khufu = shipped()
            .entries
            .iter()
            .find(|e| e.id == "giza-khufu")
            .unwrap();
        let [smooth, stripped] = [0, 1].map(|i| &khufu.stages[i]);
        let a = build(&smooth.params, &Seat::default(), Lod::Full).unwrap();
        let b = build(&stripped.params, &Seat::default(), Lod::Full).unwrap();
        assert!(volume(&b) < volume(&a));
        let top = |m: &Model| m.triangles().flatten().map(|p| p.y).fold(0.0, f32::max);
        assert!((top(&a) - 146.6).abs() < 0.01);
        assert!((top(&b) - 138.5).abs() < 0.01);
        // About one riser a metre, four quads each.
        assert!(b.triangles().count() > 4 * 2 * 130);
        let far = build(&stripped.params, &Seat::default(), Lod::Far).unwrap();
        assert!(far.triangles().count() < 20);
    }

    #[test]
    fn the_sphinx_shows_its_stages() {
        let sphinx = shipped()
            .entries
            .iter()
            .find(|e| e.id == "giza-sphinx")
            .unwrap();
        let tris = |i: usize| {
            let s = &sphinx.stages[i];
            build(&s.params, &Seat::default(), Lod::Full)
                .unwrap()
                .triangles()
                .count()
        };
        let by_sand = |sand: SphinxSand| {
            sphinx
                .stages
                .iter()
                .position(|s| matches!(&s.params, Params::Sphinx(p) if p.sand == sand))
                .unwrap()
        };
        // Sand adds a drift; the clear stage has none.
        assert!(tris(by_sand(SphinxSand::Shoulders)) > tris(by_sand(SphinxSand::Clear)));
    }

    #[test]
    fn tiers_follow_distance() {
        assert_eq!(lod_at(10.0, 230.0), Some(Lod::Full));
        assert_eq!(lod_at(2_000.0, 230.0), Some(Lod::Mid));
        assert_eq!(lod_at(20_000.0, 230.0), Some(Lod::Far));
        assert_eq!(lod_at(40_000.0, 230.0), None);
        assert_eq!(lod_at(5_000.0, 20.0), None);
    }

    mod properties {
        use super::*;
        use proptest::prelude::*;

        fn rank(lod: Option<Lod>) -> u8 {
            match lod {
                Some(Lod::Full) => 0,
                Some(Lod::Mid) => 1,
                Some(Lod::Far) => 2,
                None => 3,
            }
        }

        proptest! {
            #[test]
            fn lod_at_is_monotone_and_respects_range_bounds(
                s1 in 0.0f64..5_000.0,
                ds in 0.0f64..5_000.0,
                d1 in 0.0f64..100_000.0,
                dd in 0.0f64..100_000.0,
            ) {
                let s2 = s1 + ds;
                let (r1, r2) = (far_range_m(s1), far_range_m(s2));
                prop_assert!((MID_RANGE_M..=60_000.0).contains(&r1));
                prop_assert!((MID_RANGE_M..=60_000.0).contains(&r2));
                prop_assert!(r1 <= r2);
                prop_assert!(rank(lod_at(d1, s1)) <= rank(lod_at(d1 + dd, s1)));
                prop_assert!(rank(lod_at_scaled(d1, s1, 1.0)) <= rank(lod_at_scaled(d1, s1, 0.5)));
                prop_assert_eq!(
                    lod_at_scaled(far_range_m(s1), s1, 0.3),
                    Some(Lod::Far)
                );
            }

            #[test]
            fn extend_turned_preserves_heights_radii_and_collider_extents(
                cx in -20.0f32..20.0,
                cy in -5.0f32..20.0,
                cz in -20.0f32..20.0,
                sx in 0.5f32..10.0,
                sy in 0.5f32..10.0,
                sz in 0.5f32..10.0,
                ax in -20.0f32..20.0,
                az in -20.0f32..20.0,
                yaw in -std::f32::consts::PI..std::f32::consts::PI,
            ) {
                let about = Vec2::new(ax, az);
                let centre = Vec3::new(cx, cy, cz);
                let size = Vec3::new(sx, sy, sz);
                let mut child = Model::default();
                child.part([200, 180, 150]).cuboid(centre, size, Quat::IDENTITY);
                child.collide(centre, size);
                let orig_verts: Vec<Vec3> = child.triangles().flatten().collect();
                let orig_half = child.colliders[0].half;

                let mut parent = Model::default();
                parent.extend_turned(child, about, yaw);
                let turned_verts: Vec<Vec3> = parent.triangles().flatten().collect();
                prop_assert_eq!(turned_verts.len(), orig_verts.len());
                for (a, b) in orig_verts.iter().zip(&turned_verts) {
                    prop_assert!((a.y - b.y).abs() <= 1e-4);
                    let ra = Vec2::new(a.x, a.z).distance(about);
                    let rb = Vec2::new(b.x, b.z).distance(about);
                    prop_assert!((ra - rb).abs() <= 1e-3, "{ra} vs {rb}");
                }
                let c = parent.colliders[0];
                prop_assert_eq!(c.half, orig_half);
                let (sin, cos) = yaw.sin_cos();
                let d = Vec2::new(cx - ax, cz - az);
                let expected = Vec3::new(ax + d.x * cos - d.y * sin, cy, az + d.x * sin + d.y * cos);
                prop_assert!(c.centre.distance(expected) <= 1e-3);
            }
        }
    }
}

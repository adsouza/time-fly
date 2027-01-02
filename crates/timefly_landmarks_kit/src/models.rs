//! Landmark generators (landmark plan D5, B4): each stage's `model` and `params` become a mesh
//! in three levels of detail and the boxes the fly bounces off.
//!
//! Model space: `+x` along the footprint's length axis, `+z` across it (the region frame's
//! [`timefly_core::landmarks::Placed::point`] `across`), `+y` up from the footprint's base.
//! Colours are per part, generated, with no image files (O16); each colour and finish draws as
//! its own mesh and material ([`Model::looks`]).

use std::collections::HashMap;

use crate::prelude::*;
use bevy_math::{DQuat, DVec3};
use timefly_core::flight::obstacles::{Obstacle, ShellPiece};
use timefly_core::flight::underground::Room;

use crate::geometry::Builder;

use crate::difference_engine::Engine;
use crate::doors::{Door, Lamp};
use crate::flags::Flag;
use crate::fountains::Jet;
use crate::power::Plume;
use crate::whirls::Whirl;
use timefly_people::bathers::Bather;
use timefly_people::caulkers::Caulker;
use timefly_people::swings::Swing;

/// An entrance from outside: a doorway, or the open end of a hall that has no doors.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct WayIn {
    /// Its middle (`x`, `z`), and the unit vector in through it.
    pub at: Vec2,
    pub inward: Vec2,
    /// Its foot and head (m).
    pub y: [f32; 2],
}

/// A picture on the surface it is painted on.
#[derive(Clone, Debug, PartialEq)]
pub struct Painting {
    /// Its name in [`crate::paintings::PICTURES`].
    pub picture: &'static str,
    pub corners: Vec<Corner>,
    pub triangles: Vec<[u32; 3]>,
}

/// A point of a painted surface.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Corner {
    pub at: Vec3,
    /// The way the surface faces.
    pub out: Vec3,
    /// Where it lies on the picture, from its top left corner to (1, 1).
    pub uv: Vec2,
}

/// A baseball infield by the rules' measures: home plate at `plate`, centre field towards the
/// unit vector `out`, every length times `scale` where the ground is too small for it, and foul
/// lines `foul_m` long.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BallField {
    pub plate: Vec2,
    pub out: Vec2,
    pub scale: f32,
    pub foul_m: f32,
}

/// A ball field as it was laid in a model, for those who play on it: they are drawn apart from the
/// model's parts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Infield {
    pub field: BallField,
    /// The height (m) in the model that it was laid at.
    pub y: f32,
    /// How much lower (m) the turf round it is.
    pub drop_m: f32,
}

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
/// arena floor). A landmark on a pad is seated [`0.3`] (0.3 m) below the drawn ground,
/// so a surface lower than that lies under the pad, and one just over it fights the pad for the
/// depth test at range: Angkor's moat water at 0.3 m drew as bare pad from 800 m (2026-12-10).
/// The World Trade Center's pools found the same margin first.
pub const GROUND_TOP_M: f32 = 0.55;

/// Full detail within this distance (m) of the footprint.
pub const FULL_RANGE_M: f64 = 900.0;
/// Mid detail within this distance (m).
pub const MID_RANGE_M: f64 = 4_000.0;

/// The radius (m) of the ball that [`Finish::Screen`] covers: the Sphere's widest, 157 m across
/// (<https://en.wikipedia.org/wiki/Sphere_(venue)>).
pub const SCREEN_RADIUS_M: f32 = 78.5;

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
    pub fn hits(&self, p: Vec3, radius: f32) -> bool {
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

/// The side of a church's wall that its stained glass is seen from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Side {
    Inside,
    Outside,
}

impl Side {
    /// How bright (a share of its sRGB colour) stained glass is from this side by day: from
    /// outside, with a dark church behind it, it is dull.
    pub const fn daylit(self) -> f32 {
        match self {
            Self::Inside => 1.0,
            Self::Outside => 0.6,
        }
    }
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
    /// A pane of stained glass ([`crate::stained`]): inside, its colour glows with the day behind
    /// it; outside it is dull by day and glows at night with the lamps in the church.
    Stained(Side),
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
    /// Riveted steel plates under paint (kit `Surface::PaintedSteel`).
    PaintedSteel,
    /// A road's stone chips in tar (kit `Surface::Asphalt`).
    Asphalt,
    /// Falling water: white strands that run down the part as time goes by, over darker water. On
    /// a level face it boils, as at a fall's foot. Its colour is the white water's.
    Falls,
    /// A lake's surface: small ripples that drift over it and mirror the sky at a low view. Its
    /// colour is the deep water's.
    Pond,
    /// A swimming pool's: the same over what is under it, which shows through.
    Pool,
    /// The skin of Las Vegas's Sphere: a ball that is one screen of lights, showing one picture
    /// after another. Its colour is the dark between the lights.
    Screen,
    /// An emissive gas flare flame that glows brightly day and night without a Bevy point light.
    Flare,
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
    /// The doors that open for the fly ([`crate::doors`]), drawn and collided with apart from the
    /// parts and colliders, and the lamps that light the rooms behind them.
    pub doors: Vec<Door>,
    pub lamps: Vec<Lamp>,
    /// Its entrances from outside ([`crate::beckon`]).
    pub ways_in: Vec<WayIn>,
    /// The pictures on its walls ([`crate::paintings`]), drawn apart from the parts.
    pub paintings: Vec<Painting>,
    /// The signs with the power company's logo on it ([`crate::power`]), and the steam and smoke that
    /// rise from it, drawn apart from the parts.
    pub logos: Vec<Painting>,
    pub plumes: Vec<Plume>,
    /// Its dancing jets of water ([`crate::fountains`]), drawn apart from the parts.
    pub jets: Vec<Jet>,
    /// Its wind-waving flags ([`crate::flags`]), drawn apart from the parts.
    pub flags: Vec<Flag>,
    /// The seats of its swings, which move ([`timefly_people::swings`]), drawn apart from the parts.
    pub swings: Vec<Swing>,
    /// The people at work on a ship in it ([`timefly_people::caulkers`]), drawn apart from the parts.
    pub crew: Vec<Caulker>,
    /// The people at its swimming pools ([`timefly_people::bathers`]), drawn apart from the parts.
    pub bathers: Vec<Bather>,
    /// Its ball fields that can be seen ([`crate::stadium`]), on which teams play who are drawn
    /// apart from the parts.
    pub infields: Vec<Infield>,
    /// Its calculating engines at work ([`crate::difference_engine`]), whose moving parts are
    /// drawn apart from the parts.
    pub engines: Vec<Engine>,
    /// What turns by the clock ([`crate::whirls`]), drawn apart from the parts.
    pub whirls: Vec<Whirl>,
    /// Its rooms under the ground, where the fly is held over their floors and not the hill
    /// ([`timefly_core::flight::underground`]), in model space.
    pub rooms: Vec<Room>,
    /// How daylight dies away in them.
    pub dusk: Option<Dusk>,
    /// Whether they are a tomb: it beckons as a building does, not as a mine.
    pub tomb: bool,
    /// Default finish applied to subsequent [`Model::part`] calls.
    finish: Finish,
}

impl Model {
    pub fn has_parts(&self) -> bool {
        !self.parts.is_empty()
    }

    pub fn set_finish(&mut self, finish: Finish) -> Finish {
        std::mem::replace(&mut self.finish, finish)
    }

    pub fn part(&mut self, colour: [u8; 3]) -> &mut Builder {
        let look = Look {
            colour,
            finish: self.finish,
        };
        self.parts.push((Builder::default(), look, false));
        &mut self.parts.last_mut().expect("just pushed").0
    }

    /// A flat shaded part of `finish`, whatever the current one is.
    pub fn finished_part(&mut self, finish: Finish, colour: [u8; 3]) -> &mut Builder {
        self.parts
            .push((Builder::default(), Look { colour, finish }, false));
        &mut self.parts.last_mut().expect("just pushed").0
    }

    /// A part of glass ([`Finish::Glass`]): a curtain wall of `colour`, flat shaded so each
    /// facet mirrors its own share of the sky.
    pub fn glass_part(&mut self, colour: [u8; 3]) -> &mut Builder {
        let look = Look {
            colour,
            finish: Finish::Glass,
        };
        self.parts.push((Builder::default(), look, false));
        &mut self.parts.last_mut().expect("just pushed").0
    }

    /// A part shaded smooth across its facets (a carved or drifted surface), keeping creases
    /// sharper than 70°.
    pub fn smooth_part(&mut self, colour: [u8; 3]) -> &mut Builder {
        self.parts
            .push((Builder::default(), Look::matte(colour), true));
        &mut self.parts.last_mut().expect("just pushed").0
    }

    /// A part of the current finish shaded round across its facets (a dome, a drum, a vault),
    /// keeping creases sharper than 70°.
    pub fn round_part(&mut self, colour: [u8; 3]) -> &mut Builder {
        let look = Look {
            colour,
            finish: self.finish,
        };
        self.parts.push((Builder::default(), look, true));
        &mut self.parts.last_mut().expect("just pushed").0
    }

    /// Give each colour one finish, the one most of its triangles were drawn in, so that it
    /// stays one mesh.
    pub fn one_finish_a_colour(&mut self) {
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

    /// Give each part left matte the finish of its colour.
    pub fn finish_matte(&mut self, finish_of: impl Fn([u8; 3]) -> Finish) {
        for (_, look, _) in &mut self.parts {
            if look.finish == Finish::Matte {
                look.finish = finish_of(look.colour);
            }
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
        self.logos.extend(other.logos);
        self.plumes.extend(other.plumes);
        self.jets.extend(other.jets);
        self.flags.extend(other.flags);
        self.swings.extend(other.swings);
        self.crew.extend(other.crew);
        self.bathers.extend(other.bathers);
        self.infields.extend(other.infields);
        self.engines.extend(other.engines);
        self.whirls.extend(other.whirls);
        self.rooms.extend(other.rooms);
        self.dusk = self.dusk.or(other.dusk);
        self.tomb |= other.tomb;
    }

    /// Take in `other`'s parts and colliders turned by `yaw` (radians, from `+x` toward `+z`)
    /// about `about` in the ground plane. Keep each box in its own axes.
    pub fn extend_turned(&mut self, other: Model, about: Vec2, yaw: f32) {
        let back = Vec2::from_angle(yaw).rotate(about);
        self.extend_placed(other, about - back, yaw);
    }

    /// Take in `other`'s parts and colliders, its doors and its lamps, turned by `yaw` (radians,
    /// from `+x` toward `+z`) about the origin and shifted to `origin` in the ground plane.
    pub fn extend_placed(&mut self, other: Model, origin: Vec2, yaw: f32) {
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
        self.logos
            .extend(other.logos.into_iter().map(|p| p.placed(place)));
        self.plumes.extend(other.plumes.into_iter().map(|p| Plume {
            foot: place(p.foot),
            ..p
        }));
        self.jets.extend(other.jets.into_iter().map(|j| Jet {
            foot: place(j.foot),
            sways: Vec2::from_angle(yaw).rotate(j.sways),
            ..j
        }));
        self.flags.extend(other.flags.into_iter().map(|f| Flag {
            hoist: place(f.hoist),
            way: f.way.map(|w| Vec2::from_angle(yaw).rotate(w)),
            ..f
        }));
        self.swings
            .extend(other.swings.into_iter().map(|one| Swing {
                pivot: place(one.pivot),
                yaw: one.yaw - yaw,
                ..one
            }));
        self.crew.extend(other.crew.into_iter().map(|one| Caulker {
            feet: place(one.feet),
            yaw: one.yaw - yaw,
            ..one
        }));
        self.bathers
            .extend(other.bathers.into_iter().map(|one| Bather {
                at: place(one.at),
                yaw: one.yaw - yaw,
                ..one
            }));
        self.infields
            .extend(other.infields.into_iter().map(|one| Infield {
                field: BallField {
                    plate: flat(one.field.plate),
                    out: Vec2::from_angle(yaw).rotate(one.field.out),
                    ..one.field
                },
                ..one
            }));
        self.engines
            .extend(other.engines.into_iter().map(|e| e.placed(place, yaw)));
        self.whirls
            .extend(other.whirls.into_iter().map(|w| w.placed(place, yaw)));
        self.rooms.extend(other.rooms.into_iter().map(|r| Room {
            ends: r.ends.map(|e| place(e.as_vec3()).as_dvec3()),
            ..r
        }));
        self.dusk = self.dusk.or(other.dusk.map(|d| Dusk {
            mouth: place(d.mouth),
            inward: place(d.inward) - place(Vec3::ZERO),
            ..d
        }));
        self.tomb |= other.tomb;
        self.lamps.extend(other.lamps.into_iter().map(|l| Lamp {
            at: place(l.at),
            room: place_box(l.room),
            ..l
        }));
    }

    /// Take in `other`'s parts through `place`, which may tip or stretch them. Its colliders stay
    /// behind: a tipped shaft's boxes are the caller's to step along its lean.
    pub fn extend_tipped(&mut self, other: Model, place: impl Fn(Vec3) -> Vec3) {
        for (b, look, smooth) in other.parts {
            let mut t = Builder::default();
            t.append_with(&b, &place);
            self.parts.push((t, look, smooth));
        }
    }

    /// Lift every part, collider, and spatial attachment by `y`.
    pub fn raise(&mut self, y: f32) {
        let Model {
            parts,
            colliders,
            doors,
            lamps,
            ways_in,
            paintings,
            logos,
            plumes,
            jets,
            flags,
            swings,
            crew,
            bathers,
            infields,
            engines,
            whirls,
            rooms,
            dusk,
            tomb: _,
            finish: _,
        } = self;
        for (b, ..) in parts {
            let mut t = Builder::default();
            t.append_shifted(b, Vec3::Y * y);
            *b = t;
        }
        for c in colliders {
            c.centre.y += y;
        }
        for d in doors {
            d.y = d.y.map(|at| at + y);
        }
        for l in lamps {
            l.at.y += y;
            l.room.centre.y += y;
        }
        for w in ways_in {
            w.y = w.y.map(|at| at + y);
        }
        for p in paintings.iter_mut().chain(logos.iter_mut()) {
            for c in &mut p.corners {
                c.at.y += y;
            }
        }
        for p in plumes {
            p.foot.y += y;
        }
        for j in jets {
            j.foot.y += y;
        }
        for f in flags {
            f.hoist.y += y;
        }
        for one in swings {
            one.pivot.y += y;
        }
        for one in crew {
            one.feet.y += y;
        }
        for one in bathers {
            one.at.y += y;
        }
        for one in infields {
            one.y += y;
        }
        for e in engines {
            e.at.y += y;
        }
        for one in whirls {
            one.at.y += y;
        }
        for r in rooms {
            for e in &mut r.ends {
                e.y += f64::from(y);
            }
        }
        if let Some(d) = dusk {
            d.mouth.y += y;
        }
    }

    /// Batch flat, matching materials before converting a compound's parts into GPU meshes.
    pub fn batch_flat_parts(&mut self) {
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

    /// Shifts each colour that is drawn in a second finish by a shade nobody sees, since the passes
    /// that go by colour ([`Model::meshes`]) need one for each look.
    pub fn tell_colours_apart(&mut self) {
        let mut seen = Vec::<(Look, Look)>::new();
        for (_, look, _) in &mut self.parts {
            let was = *look;
            if let Some((_, now)) = seen.iter().find(|(l, _)| *l == was) {
                *look = *now;
                continue;
            }
            while seen.iter().any(|(_, l)| l.colour == look.colour) {
                look.colour[2] = look.colour[2].wrapping_add(1).max(1);
            }
            seen.push((was, *look));
        }
    }

    pub fn collide(&mut self, centre: Vec3, size: Vec3) {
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
            let is_surface = !matches!(
                look.finish,
                Finish::Matte | Finish::Glass | Finish::Stained(_) | Finish::Flare | Finish::Screen
            );
            let m = if *smooth {
                let mut m = b.smooth_mesh();
                if !is_surface {
                    // The flat matte/glass meshes carry no second UV set: drop it so the two merge.
                    m.remove_attribute(Mesh::ATTRIBUTE_UV_1);
                }
                m
            } else {
                let mut m = b.mesh();
                if is_surface {
                    carry_positions(&mut m);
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

/// Give a flat shaded mesh its model-space positions as texture coordinates, `(x, y)` and `z`:
/// where the textured finishes' shader looks for them.
pub fn carry_positions(m: &mut Mesh) {
    let Some(bevy_mesh::VertexAttributeValues::Float32x3(pos)) =
        m.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return;
    };
    let uv0: Vec<[f32; 2]> = pos.iter().map(|q| [q[0], q[1]]).collect();
    let uv1: Vec<[f32; 2]> = pos.iter().map(|q| [q[2], 0.0]).collect();
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv0);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_1, uv1);
}

/// A frustum of a square pyramid's ring between half-sizes `s0` at `y0` and `s1` at `y1`,
/// centred on the axis: four quads facing out.
pub fn ring(b: &mut Builder, y0: f32, y1: f32, s0: Vec2, s1: Vec2) {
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
pub fn cap(b: &mut Builder, y: f32, s: Vec2, up: bool) {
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
pub fn jitter([r, g, b]: [u8; 3], seed: u32, amount: i32) -> [u8; 3] {
    let h = seed.wrapping_mul(0x9E37_79B9).rotate_left(13) ^ 0x85EB_CA6B;
    let d = (h % (2 * amount as u32 + 1)) as i32 - amount;
    [r, g, b].map(|c| (i32::from(c) + d).clamp(0, 255) as u8)
}

/// Combine the repeated material colours of a compound into a single mesh per colour.
pub fn compact(mut model: Model) -> Option<Model> {
    model.batch_flat_parts();
    model.has_parts().then_some(model)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fountains::Nozzle;
    use crate::whirls::Make;
    use bevy_math::DVec3;

    #[test]
    fn raise_shifts_every_spatial_field() {
        let mut m = Model::default();
        cap(m.part([200, 180, 160]), 0.5, Vec2::ONE, true);
        m.colliders.push(Collider {
            centre: Vec3::new(0.0, 1.0, 0.0),
            half: Vec3::ONE,
            yaw: 0.0,
            shell: None,
        });
        m.doors.push(Door {
            at: Vec2::ZERO,
            inward: Vec2::X,
            half_m: 1.0,
            y: [0.0, 2.0],
            colour: [1, 2, 3],
        });
        m.lamps.push(Lamp {
            at: Vec3::new(0.0, 3.0, 0.0),
            reach_m: 5.0,
            room: Collider {
                centre: Vec3::new(0.0, 2.0, 0.0),
                half: Vec3::ONE,
                yaw: 0.0,
                shell: None,
            },
            colour: Vec3::ONE,
        });
        m.ways_in.push(WayIn {
            at: Vec2::ZERO,
            inward: Vec2::X,
            y: [0.0, 2.5],
        });
        let painting = || Painting {
            picture: "p",
            corners: vec![Corner {
                at: Vec3::new(0.0, 4.0, 0.0),
                out: Vec3::Z,
                uv: Vec2::ZERO,
            }],
            triangles: vec![],
        };
        m.paintings.push(painting());
        m.logos.push(painting());
        m.plumes.push(Plume {
            foot: Vec3::new(0.0, 5.0, 0.0),
            width_m: 1.0,
            height_m: 2.0,
            thick: 0.5,
        });
        m.jets.push(Jet {
            foot: Vec3::new(0.0, 6.0, 0.0),
            nozzle: Nozzle::Fan,
            order: 0.0,
            sways: Vec2::X,
        });
        m.flags.push(Flag::new(
            Vec3::new(0.0, 6.5, 0.0),
            2.0,
            1.0,
            0.1,
            crate::flags::Pattern::Solid([200, 40, 40]),
        ));
        m.swings.push(Swing {
            pivot: Vec3::new(0.0, 7.0, 0.0),
            yaw: 0.0,
            drop_m: 1.0,
            seat: timefly_people::swings::Seat::Plank,
            wardrobe: timefly_people::swings::Wardrobe::New,
            skins: timefly_people::Skins::EVERYONE,
            seed: 1,
        });
        m.crew.push(Caulker {
            feet: Vec3::new(0.0, 8.0, 0.0),
            yaw: 0.0,
            task: timefly_people::caulkers::Task::Caulk,
            era: timefly_people::caulkers::Era::Today,
            seed: 1,
        });
        m.bathers.push(Bather {
            at: Vec3::new(0.0, 9.0, 0.0),
            yaw: 0.0,
            act: timefly_people::bathers::Act::Tread,
            kind: timefly_people::bathers::Kind::Adult,
            seed: 1,
            since: timefly_people::bathers::Fashion::Now,
        });
        m.infields.push(Infield {
            field: BallField {
                plate: Vec2::ZERO,
                out: Vec2::X,
                scale: 1.0,
                foul_m: 100.0,
            },
            y: 10.0,
            drop_m: 0.0,
        });
        m.engines.push(Engine {
            at: Vec3::new(0.0, 11.0, 0.0),
            yaw: 0.0,
        });
        m.whirls.push(Whirl {
            make: Make::Wheel { radius: 1.0 },
            at: Vec3::new(0.0, 12.0, 0.0),
            held: bevy_math::Quat::IDENTITY,
            turn_s: 1.0,
            starts: 0.0,
        });
        m.rooms.push(Room {
            ends: [DVec3::new(0.0, 13.0, 0.0), DVec3::new(1.0, 14.0, 0.0)],
            half_width_m: 2.0,
            height_m: 3.0,
        });
        m.dusk = Some(Dusk {
            mouth: Vec3::new(0.0, 15.0, 0.0),
            inward: Vec3::Z,
            fade_m: 5.0,
        });

        let dy = 3.5;
        m.raise(dy);

        let meshes = m.meshes();
        let Some(bevy_mesh::VertexAttributeValues::Float32x3(positions)) =
            meshes[0].1.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("expected Float32x3 positions");
        };
        assert!(!positions.is_empty());
        assert!(positions.iter().all(|pos| pos[1] == 0.5 + dy));
        assert_eq!(m.colliders[0].centre.y, 1.0 + dy);
        assert_eq!(m.doors[0].y, [dy, 2.0 + dy]);
        assert_eq!(m.lamps[0].at.y, 3.0 + dy);
        assert_eq!(m.lamps[0].room.centre.y, 2.0 + dy);
        assert_eq!(m.ways_in[0].y, [dy, 2.5 + dy]);
        assert_eq!(m.paintings[0].corners[0].at.y, 4.0 + dy);
        assert_eq!(m.logos[0].corners[0].at.y, 4.0 + dy);
        assert_eq!(m.plumes[0].foot.y, 5.0 + dy);
        assert_eq!(m.jets[0].foot.y, 6.0 + dy);
        assert_eq!(m.flags[0].hoist.y, 6.5 + dy);
        assert_eq!(m.swings[0].pivot.y, 7.0 + dy);
        assert_eq!(m.crew[0].feet.y, 8.0 + dy);
        assert_eq!(m.bathers[0].at.y, 9.0 + dy);
        assert_eq!(m.infields[0].y, 10.0 + dy);
        assert_eq!(m.engines[0].at.y, 11.0 + dy);
        assert_eq!(m.whirls[0].at.y, 12.0 + dy);
        assert_eq!(m.rooms[0].ends[0].y, 13.0 + f64::from(dy));
        assert_eq!(m.rooms[0].ends[1].y, 14.0 + f64::from(dy));
        assert_eq!(m.dusk.unwrap().mouth.y, 15.0 + dy);
    }
}

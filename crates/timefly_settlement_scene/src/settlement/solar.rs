//! The panels, mirrors and towers of the solar farms about the fly ([`timefly_settlement::solar`]).
//!
//! Beyond [`FACES_M`] the terrain's paint shows the rows. Nearer, their faces are drawn by squares
//! of [`FACES_SIDE_M`], and close by also what they stand on, by squares of [`FRAMES_SIDE_M`],
//! a few squares a frame. The towers are drawn for kilometres, and the sheep that graze between
//! the panels ([`timefly_settlement::solar_flock`]) as far as a farm's.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, Weak};

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly_core::discoveries::Find;
use timefly_core::geo::{geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo};
use timefly_core::region::grid::RegionGrid;
use timefly_core::settlement::farms::{Livestock, keeps_livestock};
use timefly_core::settlement::sites::biome_at;
use timefly_core::settlement::solar::{Kind, towers_near};
use timefly_core::terrain::{blended_water, drawn_ground_m};
use timefly_settlement::solar::{self as models, Fields, Mirror, Posed, Square, Stand, Tower};
use timefly_settlement::solar_flock::{self, Doing};

use super::livestock::{ANIMAL_RANGE_M, LivestockAssets, graze};
use crate::scatter::ScatterAnchor;
use crate::scene::obstacles::mobile::{Body, Bounds};
use crate::scene::{PlantView, REGION_SUN_DIRECTION, TERRAIN_LAYER};
use crate::spotting::Spottable;

/// How far (m) the faces are drawn, by squares of this side (m). `terrain.wesl` paints the rows
/// themselves from SOLAR_STAND_M on, before the faces fade.
const FACES_M: f64 = 1_600.0;
const FACES_SIDE_M: f64 = 256.0;
/// The same for what they stand on.
const FRAMES_M: f64 = 330.0;
const FRAMES_SIDE_M: f64 = 128.0;
/// How far (m) a flock's square may be from the fly for its sheep to be in sight.
const FLOCK_M: f64 = ANIMAL_RANGE_M.end as f64 + solar_flock::SIDE_M;
/// They fade over this last share of the way, and are kept a little past it.
const FADE: f32 = 0.12;
const KEPT: f64 = 1.08;
/// The squares are looked through again once the fly has gone this far (m).
const LOOK_AGAIN_M: f64 = 40.0;
/// Squares built in a frame.
const BUILT: usize = 2;
/// How far (m) the towers are drawn.
const TOWER_M: f32 = 16_000.0;
/// What is solid is grouped by squares of this side (m): a body counts only near the fly.
const SOLID_M: f32 = 40.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Tier {
    Faces,
    Frames,
    Flock,
}

impl Tier {
    const ALL: [Tier; 3] = [Tier::Faces, Tier::Frames, Tier::Flock];

    /// Its squares' side, and how far it is drawn (m).
    fn sizes(self) -> (f64, f64) {
        match self {
            Tier::Faces => (FACES_SIDE_M, FACES_M),
            Tier::Frames => (FRAMES_SIDE_M, FRAMES_M),
            Tier::Flock => (solar_flock::SIDE_M, FLOCK_M),
        }
    }

    fn square(self, [i, j]: [i64; 2]) -> Square {
        let (side, _) = self.sizes();
        Square {
            middle: (DVec2::new(i as f64, j as f64) + 0.5) * side,
            side,
        }
    }
}

type Id = (Tier, [i64; 2]);

/// Some of a solar farm, for finding one to look at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sight {
    /// None for a tower.
    pub kind: Option<Kind>,
    /// What it does, if it is a sheep there.
    pub sheep: Option<Doing>,
    pub at: DVec3,
    /// The way that it faces, along the ground.
    pub facing: Vec2,
}

/// The solar farms about the fly.
#[derive(Resource, Default)]
pub struct SolarDrawn {
    land: Option<Land>,
    look: Option<Look>,
}

impl SolarDrawn {
    /// Everything that is drawn.
    pub fn sights(&self) -> impl Iterator<Item = Sight> + '_ {
        let land = self.land.iter();
        land.flat_map(|l| {
            let squares = l.squares.values().flat_map(|s| s.iter().map(|(_, s)| *s));
            squares.chain(l.towers.iter().map(|(_, s)| *s))
        })
    }

    /// Whether some are still to be built.
    pub fn building(&self) -> bool {
        self.land.as_ref().is_none_or(|l| !l.waiting.is_empty())
    }

    fn clear(&mut self, commands: &mut Commands) {
        if let Some(land) = self.land.take() {
            let squares = land.squares.into_values().flatten();
            for (entity, _) in squares.chain(land.towers) {
                commands.entity(entity).try_despawn();
            }
        }
    }
}

/// One region's.
struct Land {
    grid: Weak<RegionGrid>,
    /// Its middle's latitude and longitude.
    place: (f64, f64),
    /// Whether sheep are kept there.
    sheep: bool,
    /// The towers, with their feet's heights (m).
    spots: Vec<(Tower, f32)>,
    towers: Vec<(Entity, Sight)>,
    looked: Option<DVec3>,
    waiting: VecDeque<Id>,
    /// What stands on each square: nothing on most.
    squares: HashMap<Id, Vec<(Entity, Sight)>>,
}

/// What everything is drawn with.
struct Look {
    panels: Handle<StandardMaterial>,
    glass: Handle<StandardMaterial>,
    steel: Handle<StandardMaterial>,
    lit: Handle<StandardMaterial>,
}

impl Look {
    fn new(materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>) -> Look {
        let glow =
            |c: [f32; 3]| crate::scene::shade_floor_emissive(Color::linear_rgb(c[0], c[1], c[2]));
        // Its picture shows in the shade too.
        let mut faced = |picture, roughness| {
            let picture = images.add(face_image(picture));
            materials.add(StandardMaterial {
                base_color_texture: Some(picture.clone()),
                perceptual_roughness: roughness,
                emissive: glow([1.0; 3]),
                emissive_texture: Some(picture),
                alpha_mode: crate::scene::FADES,
                ..default()
            })
        };
        Look {
            panels: faced(models::panel_texel, 0.3),
            glass: faced(models::mirror_texel, 0.2),
            steel: materials.add(StandardMaterial {
                perceptual_roughness: 0.6,
                emissive: glow([0.32, 0.33, 0.34]),
                alpha_mode: crate::scene::FADES,
                ..default()
            }),
            // Too bright to look at.
            lit: materials.add(StandardMaterial {
                base_color: Color::WHITE,
                emissive: LinearRgba::new(16.0, 14.5, 11.5, 1.0),
                unlit: true,
                alpha_mode: crate::scene::FADES,
                ..default()
            }),
        }
    }
}

fn face_image(texel: fn(f32, f32) -> [f32; 3]) -> Image {
    use crate::textures::{colour_mip, linear_to_srgb, mip_chain, rgba_layer, texture_array};
    let side = crate::textures::TEXTURE_PX as f32;
    let layer = rgba_layer(|x, y| {
        let texel = texel((x as f32 + 0.5) / side, (y as f32 + 0.5) / side);
        let [r, g, b] = texel.map(linear_to_srgb);
        [r, g, b, 255]
    });
    let format = bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb;
    texture_array(&[mip_chain(&layer, colour_mip)], format)
}

fn drawn_to(metres: f64) -> VisibilityRange {
    let range = metres as f32;
    VisibilityRange {
        start_margin: 0.0..0.0,
        end_margin: range * (1. - FADE)..range,
        use_aabb: false,
    }
}

type Stores<'w> = (
    ResMut<'w, Assets<Mesh>>,
    ResMut<'w, Assets<StandardMaterial>>,
    ResMut<'w, Assets<Image>>,
);

/// Builds the squares near enough to be seen, nearest first, and takes away the rest.
pub(super) fn draw(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    (mut meshes, mut materials, mut images): Stores,
    livestock: Option<Res<LivestockAssets>>,
    mut solar: ResMut<SolarDrawn>,
) {
    let Some(view) = view else {
        solar.clear(&mut commands);
        return;
    };
    let grid = Arc::downgrade(&view.grid);
    if solar.land.as_ref().is_some_and(|l| !l.grid.ptr_eq(&grid)) {
        solar.clear(&mut commands);
    }
    let SolarDrawn { land, look } = &mut *solar;
    if land.is_none() {
        let mut new = Land::new(&view);
        if !new.spots.is_empty() {
            let look = look.get_or_insert_with(|| Look::new(&mut materials, &mut images));
            new.raise_towers(&mut commands, &mut meshes, look);
        }
        *land = Some(new);
    }
    let Some(land) = land else { return };
    if land
        .looked
        .is_none_or(|at| at.distance(view.camera_local_m) > LOOK_AGAIN_M)
    {
        land.look_through(&mut commands, &view);
    }
    if livestock.is_none() {
        // The sheep wait for what they are drawn with, and the rows do not wait for them.
        let rows = |(tier, _): &Id| *tier != Tier::Flock;
        land.waiting.make_contiguous().sort_by_key(|id| !rows(id));
        if !land.waiting.front().is_some_and(rows) {
            return;
        }
    }
    for _ in 0..BUILT {
        let Some(id) = land.waiting.pop_front() else {
            break;
        };
        let look = look.get_or_insert_with(|| Look::new(&mut materials, &mut images));
        let built = match (id.0, &livestock) {
            (Tier::Flock, Some(animals)) => land.stock(&mut commands, animals, &view, id),
            _ => land.build(&mut commands, &mut meshes, look, &view, id),
        };
        land.squares.insert(id, built);
    }
}

/// The drawn ground's height (m) at `p`, or its water's, and whether that is over it.
fn ground_m(view: &PlantView, p: DVec2) -> (f32, bool) {
    let ground = drawn_ground_m(&view.grid, &view.settings, p.x, p.y, 0);
    let water = blended_water(&view.grid, p.x, p.y);
    if water.ribbon_m >= 0. && water.level_m > ground {
        (water.level_m, true)
    } else {
        (ground, false)
    }
}

impl Land {
    fn new(view: &PlantView) -> Land {
        let spec = &view.grid.spec;
        let frame = spec.frame();
        let (lat, lon) = geo_to_latlon(render_to_geo(frame.center));
        let basis = frame.basis();
        let reach = view.settings.extent_m() / 2.;
        let near = towers_near((lat, lon), reach / 100_000., spec.snapshot.year());
        let spots = near.filter_map(|t| {
            let dir = geo_to_render(latlon_to_geo(t.at[0], t.at[1]));
            let (x, z) = basis.dir_to_local(dir)?;
            let at = DVec2::new(x, z);
            let tower = Tower {
                at,
                height: t.height,
            };
            (at.abs().max_element() < reach).then(|| (tower, ground_m(view, at).0))
        });
        Land {
            grid: Arc::downgrade(&view.grid),
            place: (lat, lon),
            sheep: keeps_livestock(lat, lon, spec.snapshot, Livestock::Sheep),
            spots: spots.collect(),
            towers: Vec::new(),
            looked: None,
            waiting: VecDeque::new(),
            squares: HashMap::new(),
        }
    }

    fn raise_towers(&mut self, commands: &mut Commands, meshes: &mut Assets<Mesh>, look: &Look) {
        for (tower, foot) in &self.spots {
            let model = models::tower_model(tower.height);
            let at = DVec3::new(tower.at.x, f64::from(*foot), tower.at.y);
            let find = Find::solar(None);
            let root = commands
                .spawn((
                    ScatterAnchor { local_m: at },
                    Transform::default(),
                    Visibility::Inherited,
                    Spottable::new(find, tower.height),
                ))
                .id();
            for (mesh, paint) in [(model.shaft, &look.steel), (model.lit, &look.lit)] {
                commands.spawn((
                    ChildOf(root),
                    drawn(meshes.add(mesh), paint.clone(), TOWER_M.into()),
                    Transform::default(),
                ));
            }
            stand_solid(commands, root, model.solid);
            let sight = Sight {
                kind: None,
                sheep: None,
                at,
                facing: Vec2::Y,
            };
            self.towers.push((root, sight));
        }
    }

    fn look_through(&mut self, commands: &mut Commands, view: &PlantView) {
        let eye = view.camera_local_m;
        self.looked = Some(eye);
        let up = eye.y - f64::from(ground_m(view, eye.xz()).0);
        let away = |(tier, at): &Id| tier.square(*at).middle.distance(eye.xz()).hypot(up);
        let mut wanted: Vec<Id> = Vec::new();
        for tier in Tier::ALL {
            let (side, reach) = tier.sizes();
            let [lo, hi] = [-reach, reach].map(|r| ((eye.xz() + r) / side).floor().as_i64vec2());
            let all = (lo.x..=hi.x).flat_map(|i| (lo.y..=hi.y).map(move |j| (tier, [i, j])));
            wanted.extend(all.filter(|id| away(id) < reach));
        }
        self.squares.retain(|id, built| {
            let keep = away(id) < id.0.sizes().1 * KEPT;
            if !keep {
                for (entity, _) in built {
                    commands.entity(*entity).try_despawn();
                }
            }
            keep
        });
        wanted.retain(|id| !self.squares.contains_key(id));
        // Most have no solar farm.
        let survey = view.grid.surveyed_land();
        let bare: HashSet<Id> = wanted
            .iter()
            .filter(|id| Fields::new(survey, id.0.square(id.1)).is_empty())
            .copied()
            .collect();
        self.squares.extend(bare.iter().map(|id| (*id, Vec::new())));
        wanted.retain(|id| !bare.contains(id));
        wanted.sort_by(|a, b| away(a).total_cmp(&away(b)));
        self.waiting = wanted.into();
    }

    /// The flock on a square, if there is one.
    fn stock(
        &self,
        commands: &mut Commands,
        animals: &LivestockAssets,
        view: &PlantView,
        (tier, at): Id,
    ) -> Vec<(Entity, Sight)> {
        let square = tier.square(at);
        let m = square.middle;
        let grassy = biome_at(&view.grid, view.grid.spec.snapshot, m.x, m.y, 0);
        if !self.sheep || !grassy.is_some_and(solar_flock::grassy) {
            return Vec::new();
        }
        let fields = Fields::new(view.grid.surveyed_land(), square);
        let sheep = solar_flock::flock(&fields, at, self.place, REGION_SUN_DIRECTION);
        let sheep = sheep.iter().filter_map(|s| {
            let (ground, afloat) = ground_m(view, s.at);
            (!afloat).then(|| {
                let local_m = DVec3::new(s.at.x, ground.into(), s.at.y);
                let anchor = ScatterAnchor { local_m };
                let root = commands
                    .spawn((anchor, Transform::default(), Visibility::Inherited))
                    .id();
                graze(commands, animals, root, s);
                let sight = Sight {
                    kind: Some(s.rows.kind),
                    sheep: Some(s.doing),
                    at: local_m,
                    // Along the rows, whichever way it is turned.
                    facing: Vec2::from_angle(f32::from(s.rows.axis_deg).to_radians()),
                };
                (root, sight)
            })
        });
        sheep.collect()
    }

    fn build(
        &self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        look: &Look,
        view: &PlantView,
        (tier, at): Id,
    ) -> Vec<(Entity, Sight)> {
        let square = tier.square(at);
        let (_, reach) = tier.sizes();
        let fields = Fields::new(view.grid.surveyed_land(), square);
        let base = ground_m(view, square.middle).0;
        let origin = DVec3::new(square.middle.x, base.into(), square.middle.y);
        let mut site = Site {
            commands,
            origin,
            built: Vec::new(),
        };
        for (rows, runs) in models::runs(&fields, square) {
            let stand = Stand::new(rows, square.middle, self.place.0, REGION_SUN_DIRECTION);
            let pieces = models::pieces(&stand, &runs, base, |p| ground_m(view, p));
            let turn = Quat::from_rotation_y(stand.yaw());
            // The sunward side of the longest row's middle.
            let long = |p: &&models::Piece| p.ends[0].distance(p.ends[1]);
            let Some(piece) = pieces.iter().max_by(|a, b| long(a).total_cmp(&long(b))) else {
                continue;
            };
            let middle = turn * ((piece.ends[0] + piece.ends[1]) / 2.);
            let faces = turn * Vec3::Z * stand.lean.signum();
            let sight = (rows.kind, middle, faces);
            match tier {
                Tier::Faces => {
                    let paint = match rows.kind {
                        Kind::Troughs => &look.glass,
                        _ => &look.panels,
                    };
                    let mesh = meshes.add(models::faces_mesh(&stand, &pieces));
                    site.stand(drawn(mesh, paint.clone(), reach), turn, sight, None);
                }
                Tier::Flock => {}
                Tier::Frames => {
                    let solid = models::solid(&stand, &runs, &pieces);
                    // Rows afloat are solid too, though they stand on nothing that shows.
                    let mesh = models::frames_mesh(&stand, &runs, &pieces);
                    let mesh = mesh.unwrap_or_else(|| models::faces_mesh(&stand, &pieces[..1]));
                    let steel = drawn(meshes.add(mesh), look.steel.clone(), reach);
                    site.stand(steel, turn, sight, Some(solid));
                }
            }
        }
        let towers: Vec<Tower> = self.spots.iter().map(|(t, _)| *t).collect();
        let foot = |m: &Mirror| {
            let own = self.spots.iter().find(|(t, _)| Some(*t) == m.tower);
            own.map_or(0., |(_, foot)| *foot)
        };
        let posed: Vec<Posed> = models::mirrors(&fields, square, &towers)
            .iter()
            .map(|m| {
                m.posed(
                    origin,
                    ground_m(view, m.at).0,
                    foot(m),
                    REGION_SUN_DIRECTION,
                )
            })
            .collect();
        if let Some(first) = posed.get(posed.len() / 2) {
            let sight = (Kind::Mirrors, first.at.with_y(0.), first.facing);
            let (mesh, paint, solid) = match tier {
                Tier::Faces => (models::mirrors_mesh(&posed), &look.glass, None),
                _ => {
                    let solid = models::mirrors_solid(&posed).collect();
                    (models::posts_mesh(&posed), &look.steel, Some(solid))
                }
            };
            let mesh = drawn(meshes.add(mesh), paint.clone(), reach);
            site.stand(mesh, Quat::IDENTITY, sight, solid);
        }
        site.built
    }
}

fn drawn(mesh: Handle<Mesh>, paint: Handle<StandardMaterial>, reach: f64) -> impl Bundle {
    (
        Mesh3d(mesh),
        MeshMaterial3d(paint),
        Visibility::Inherited,
        RenderLayers::layer(TERRAIN_LAYER),
        drawn_to(reach),
    )
}

/// A square being built.
struct Site<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    origin: DVec3,
    built: Vec<(Entity, Sight)>,
}

impl Site<'_, '_, '_> {
    /// Stands `mesh`, turned so, with what is `solid` of it, in the mesh's own frame.
    fn stand(
        &mut self,
        mesh: impl Bundle,
        turn: Quat,
        (kind, at, faces): (Kind, Vec3, Vec3),
        solid: Option<Vec<(Vec3, Vec3)>>,
    ) {
        // Recognised by about as many rows as make a farm, wherever on the square they are.
        const SEEN_M: f32 = 60.0;
        let anchor = ScatterAnchor {
            local_m: self.origin,
        };
        let root = self
            .commands
            .spawn((anchor, Transform::default(), Visibility::Inherited))
            .id();
        let mesh = self
            .commands
            .spawn((ChildOf(root), mesh, Transform::from_rotation(turn)))
            .id();
        match solid {
            Some(solid) => stand_solid(self.commands, mesh, solid),
            None => {
                self.commands.spawn((
                    ChildOf(root),
                    Transform::from_translation(at),
                    Visibility::Inherited,
                    Spottable::flat(Find::solar(Some(kind)), SEEN_M),
                ));
            }
        }
        let sight = Sight {
            kind: Some(kind),
            sheep: None,
            at: self.origin + at.as_dvec3(),
            facing: Vec2::new(faces.x, faces.z).normalize_or(Vec2::Y),
        };
        self.built.push((root, sight));
    }
}

/// Bodies for boxes in `root`'s frame, by squares of [`SOLID_M`] and as many high.
fn stand_solid(commands: &mut Commands, root: Entity, solid: Vec<(Vec3, Vec3)>) {
    let mut groups = HashMap::<IVec3, Vec<(Vec3, Vec3)>>::new();
    for (at, half) in solid {
        let cell = (at / SOLID_M).floor().as_ivec3();
        groups.entry(cell).or_default().push((at, half));
    }
    for (cell, boxes) in groups {
        let middle = (cell.as_vec3() + 0.5) * SOLID_M;
        let parts = boxes.into_iter().map(|(at, half)| Bounds {
            centre: at - middle,
            half,
        });
        commands.spawn((
            ChildOf(root),
            Transform::from_translation(middle),
            Visibility::Inherited,
            Body {
                parts: parts.collect(),
                occupant: None,
                previous: None,
            },
        ));
    }
}

#[cfg(test)]
#[path = "tests/solar.rs"]
mod tests;

//! The great waterfalls ([`timefly_core::falls`]) as drawn and heard: the sheets of water over
//! their cliffs, the mist that rises from their feet with a rainbow in it, and their roar. The
//! ground and the rivers above and below belong to the region ([`timefly_core::region::falls_ground`]).

use std::sync::{Arc, Weak};

use bevy::{
    asset::RenderAssetUsages, camera::visibility::RenderLayers, light::NotShadowCaster,
    math::DVec3, mesh::PrimitiveTopology, prelude::*,
};
use timefly_core::{
    falls::{self, Column, Curtain, MistSource, PROFILE_POINTS, Standing},
    region::{falls_ground::FallsPatch, grid::RegionGrid, wind::wind_axis},
    terrain::curvature_drop_m,
};
use timefly_materials::landmarks::{FallsExtension, FallsLook, FallsMaterial};
use timefly_materials::waterfalls::{MIST_SHADER, MistLook, MistMaterial, SHEET_FORWARD};

use crate::application::flight::FlyEye;
use crate::audio::{Cue, SoundLoop, Voice};
use crate::fly_camera::FlySystems;
use crate::scatter::ScatterAnchor;
use crate::scene::{BOULDER_SHADE_FLOOR, TERRAIN_LAYER, full_sun_illumination};
use crate::terrain::{TerrainScene, TerrainSceneSystems};

pub struct WaterfallsPlugin;

impl Plugin for WaterfallsPlugin {
    #[tracing::instrument(name = "WaterfallsPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        register(app);
        app.init_resource::<Drawn>().add_systems(
            Update,
            (raise, settle)
                .chain()
                .after(TerrainSceneSystems)
                .after(FlySystems::Apply),
        );
    }
}

/// White water (sRGB), as the landmarks' falls and fountains have it.
const WHITE_WATER: [u8; 3] = [236, 242, 244];
/// The strands of a great sheet: how fast (m/s) the broad and the fine ones start down it, a fine
/// one's width (m), and how many times longer it is.
const STRANDS: Vec4 = Vec4::new(9.0, 13.0, 1.5, 11.0);
/// What of the water's colour (linear) is left between the strands: green at the brink of a deep
/// river.
const GAPS: Vec3 = Vec3::new(0.42, 0.60, 0.62);
/// The fastest (m/s) falling water goes: beyond it the air holds it.
const FASTEST_MPS: f32 = 38.0;

/// How far (m) the strands stand out of a sheet, the size (m) of the froth that breaks them up, and
/// how far in (m) a sheet's sides fray.
const RELIEF_M: f32 = 0.35;
const FROTH_M: f32 = 0.7;
const FRAYS_M: f32 = 6.0;
/// How much brighter than rock falling water is in the shade: light comes through it.
const SHADE_GLOW: f32 = 1.6;

/// About how far apart (m) the splashes along a sheet's foot start, how many there are at each
/// place, and at most how many places: a long foot's are further apart.
const SPLASH_EVERY_M: f32 = 1.7;
const SPLASHES: usize = 5;
const MOST_SPLASHED: usize = 420;
/// A splash's life (s): 2,000 of them fill the shader clock's hour.
const SPLASH_S: f32 = 1.8;
/// How near the eye (m) a splash has thinned to half.
const SPLASH_NEAR_M: f32 = 1.5;

/// About how long a stretch of foot (m) shares its puffs, and how many each has at a time.
const MIST_EVERY_M: f32 = 45.0;
const PUFFS: usize = 13;
/// At most this many stretches: a long brink's are longer.
const MOST_STRETCHES: usize = 64;
/// A puff's life (s): 144 of them fill the shader clock's hour.
const PUFF_S: f32 = 25.0;
/// The light wind over the falls (m/s).
const BREEZE_MPS: f32 = 2.2;
/// Beyond this (m) nothing of a falls is drawn.
const SEEN_M: f64 = 60_000.0;

/// What is drawn of the region's falls.
#[derive(Resource, Default)]
struct Drawn {
    grid: Weak<RegionGrid>,
}

/// A part of a falls: its place, before the drop of the horizon.
#[derive(Component)]
struct Part {
    at_m: DVec3,
}

/// A falls' roar, heard from the nearest point of its feet.
#[derive(Component)]
struct Roar {
    feet: Vec<DVec3>,
}

fn register(app: &mut App) {
    crate::landmarks::falls::register(app);
    if !timefly_materials::waterfalls::register_mist_material(app) {
        return;
    }
    let shader = Shader::from_wesl(
        include_str!("../../timefly/assets/shaders/mist.wesl"),
        "embedded://timefly/mist.wesl",
    );
    let _ = app
        .world_mut()
        .resource_mut::<Assets<Shader>>()
        .insert(MIST_SHADER.id(), shader);
}

/// Puts up the falls of the region drawn, when it changes.
fn raise(
    mut commands: Commands,
    mut drawn: ResMut<Drawn>,
    scene: Option<Res<TerrainScene>>,
    parts: Query<Entity, With<Part>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut sheets: ResMut<Assets<FallsMaterial>>,
    mut mists: ResMut<Assets<MistMaterial>>,
) {
    let grid = scene.map(|s| s.grid.clone());
    if grid.as_ref().map(Arc::as_ptr) == drawn.grid.upgrade().as_ref().map(Arc::as_ptr) {
        return;
    }
    for part in &parts {
        commands.entity(part).despawn();
    }
    drawn.grid = grid.as_ref().map_or_else(Weak::new, Arc::downgrade);
    let Some(grid) = grid else {
        return;
    };
    let standing = falls::standing(&grid);
    if standing.is_empty() {
        return;
    }
    let wind = wind_axis(&grid.spec.frame()).0.as_vec2() * BREEZE_MPS;
    let mist = mists.add(mist_material(wind));
    let splash = mists.add(splash_material(wind));
    for falls in &standing {
        let view = Placed::of(&grid, falls);
        let part = |at_m: DVec3| {
            (
                Part { at_m },
                ScatterAnchor { local_m: at_m },
                NotShadowCaster,
                RenderLayers::layer(TERRAIN_LAYER),
            )
        };
        commands.spawn((
            Mesh3d(meshes.add(view.sheets())),
            MeshMaterial3d(sheets.add(sheet_material(view.tears()))),
            part(view.at_m),
        ));
        commands.spawn((
            Mesh3d(meshes.add(view.splashes())),
            MeshMaterial3d(splash.clone()),
            part(view.at_m),
        ));
        commands.spawn((
            Mesh3d(meshes.add(view.mist())),
            MeshMaterial3d(mist.clone()),
            part(view.at_m),
        ));
        commands.spawn((
            Roar { feet: view.feet() },
            Part { at_m: view.at_m },
            SoundLoop {
                voice: view.voice(),
                at_m: view.at_m,
            },
        ));
    }
}

/// Lowers the falls below the horizon with the ground, and moves each roar to where it is nearest.
fn settle(
    fly: FlyEye,
    mut parts: Query<(&Part, &mut ScatterAnchor, &mut Visibility)>,
    mut roars: Query<(&Roar, &mut SoundLoop)>,
) {
    let Some(eye) = fly.spot().map(|f| f.pos_m) else {
        return;
    };
    for (part, mut anchor, mut visibility) in &mut parts {
        let away = (eye - part.at_m).xz().length();
        let local_m = part.at_m - DVec3::Y * curvature_drop_m(away);
        if anchor.local_m != local_m {
            anchor.local_m = local_m;
        }
        visibility.set_if_neq(if away < SEEN_M {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    for (roar, mut sound) in &mut roars {
        let nearest = roar
            .feet
            .iter()
            .copied()
            .min_by(|a, b| a.distance_squared(eye).total_cmp(&b.distance_squared(eye)));
        if let Some(at_m) = nearest
            && sound.at_m != at_m
        {
            sound.at_m = at_m;
        }
    }
}

/// The water of a sheet that tears as readily as `tears` (0 to 1).
fn sheet_material(tears: f32) -> FallsMaterial {
    FallsMaterial {
        base: StandardMaterial {
            cull_mode: None,
            double_sided: true,
            depth_bias: SHEET_FORWARD as f32,
            ..crate::landmarks::material(WHITE_WATER)
        },
        extension: FallsExtension {
            look: FallsLook {
                strands: STRANDS,
                gaps: GAPS.extend(SHADE_GLOW * BOULDER_SHADE_FLOOR * full_sun_illumination()),
                splash: Vec4::new(tears, RELIEF_M, FROTH_M, FRAYS_M),
            },
        },
    }
}

fn mist_material(wind: Vec2) -> MistMaterial {
    MistMaterial {
        look: MistLook {
            drift: Vec4::new(wind.x, wind.y, PUFF_S, 0.62),
            bow: Vec4::new(0.55, 0.14, 1.0, 14.0),
            splash: Vec4::ZERO,
        },
    }
}

/// The mist's material for the splashes: thick white water, with no rainbow in it.
fn splash_material(wind: Vec2) -> MistMaterial {
    MistMaterial {
        look: MistLook {
            drift: Vec4::new(wind.x, wind.y, SPLASH_S, 0.5),
            bow: Vec4::new(0.0, 0.0, 1.2, SPLASH_NEAR_M),
            splash: Vec4::X,
        },
    }
}

/// A falls in the region's own metres, about a point in the middle of its brink.
struct Placed<'a> {
    at_m: DVec3,
    patches: &'a [FallsPatch],
    curtains: &'a [Curtain],
    flow_m3s: f32,
}

impl<'a> Placed<'a> {
    fn of(grid: &'a RegionGrid, standing: &'a Standing) -> Self {
        let patches = grid.inner.falls().patches();
        let mut sum = DVec3::ZERO;
        let mut n = 0.0;
        for c in &standing.curtains {
            for column in &c.columns {
                sum += Vec3::from(patches[c.patch].local(column.point(1))).as_dvec3();
                n += 1.0;
            }
        }
        Self {
            at_m: (sum / f64::max(n, 1.0)).round(),
            patches,
            curtains: &standing.curtains,
            flow_m3s: standing.flow_m3s,
        }
    }

    /// A point of a patch, about the falls' own.
    fn point(&self, patch: usize, own: [f32; 3]) -> Vec3 {
        (Vec3::from(self.patches[patch].local(own)).as_dvec3() - self.at_m).as_vec3()
    }

    fn feet(&self) -> Vec<DVec3> {
        let mut feet = Vec::new();
        for c in self.curtains {
            for column in c.columns.iter().step_by(4) {
                feet.push(
                    self.at_m
                        + self
                            .point(c.patch, column.point(PROFILE_POINTS - 1))
                            .as_dvec3(),
                );
            }
        }
        feet
    }

    /// Every sheet, as one mesh.
    fn sheets(&self) -> Mesh {
        let mut sheet = SheetMesh::default();
        for c in self.curtains {
            sheet.hang(c, |own| self.point(c.patch, own));
        }
        sheet.build()
    }

    /// The puffs over every sheet's foot, as one mesh of squares.
    fn mist(&self) -> Mesh {
        let sources = self.mist_sources();
        let flow_m2s = self.flow_m2s();
        let mut puffs = PuffMesh::default();
        for (k, source) in sources.iter().enumerate() {
            let spray = Spray::of(source, flow_m2s);
            let foot = self.point(source.patch, source.foot);
            let [x, z] = self.patches[source.patch].turned(source.out);
            for n in 0..PUFFS {
                puffs.puff(&spray, foot, Vec2::new(x, z), k * PUFFS + n, PUFFS);
            }
        }
        puffs.build()
    }

    /// The splashes along every sheet's foot, as one mesh of squares.
    fn splashes(&self) -> Mesh {
        let flow_m2s = self.flow_m2s();
        let mut puffs = PuffMesh::default();
        for (k, at) in self.struck().into_iter().enumerate() {
            let spray = Spray::splash(at.drop_m, flow_m2s);
            let [x, z] = self.patches[at.patch].turned(at.out);
            for n in 0..SPLASHES {
                let k = k * SPLASHES + n;
                puffs.puff(
                    &spray,
                    self.point(at.patch, at.foot),
                    Vec2::new(x, z),
                    k,
                    SPLASHES,
                );
            }
        }
        puffs.build()
    }

    /// Where the splashes start.
    fn struck(&self) -> Vec<MistSource> {
        let feet = |c: &Curtain| -> Vec<[f32; 3]> {
            let last = PROFILE_POINTS - 1;
            c.columns.iter().map(|c| c.point(last)).collect()
        };
        let long = |w: &[[f32; 3]]| (w[1][0] - w[0][0]).hypot(w[1][2] - w[0][2]);
        let width: f32 = (self.curtains.iter())
            .map(|c| feet(c).windows(2).map(long).sum::<f32>())
            .sum();
        let every = SPLASH_EVERY_M.max(width / MOST_SPLASHED as f32);
        let mut out = Vec::new();
        for c in self.curtains {
            let feet = feet(c);
            let mut next = 0.5 * every;
            for (k, pair) in feet.windows(2).enumerate() {
                let long = long(pair);
                while next < long {
                    let t = next / long;
                    out.push(MistSource {
                        patch: c.patch,
                        foot: std::array::from_fn(|a| pair[0][a] + t * (pair[1][a] - pair[0][a])),
                        out: c.columns[k].out,
                        width_m: every,
                        drop_m: c.columns[k].drop_m(),
                    });
                    next += every;
                }
                next -= long;
            }
        }
        out
    }

    /// How much water falls over each metre of its brink (m²/s).
    fn flow_m2s(&self) -> f32 {
        let width: f32 = self.mist_sources().iter().map(|s| s.width_m).sum();
        self.flow_m3s / width.max(1.0)
    }

    /// How readily its sheets tear (0 to 1): a brook's are lace, and Niagara's hold together.
    fn tears(&self) -> f32 {
        (0.55 - 0.3 * self.flow_m2s().max(1e-3).log10()).clamp(0.25, 0.95)
    }

    fn mist_sources(&self) -> Vec<MistSource> {
        let sources = falls::mist_sources(self.curtains, MIST_EVERY_M);
        if sources.len() <= MOST_STRETCHES {
            return sources;
        }
        let longer = sources.len() as f32 / MOST_STRETCHES as f32;
        falls::mist_sources(self.curtains, MIST_EVERY_M * longer)
    }

    /// How loud it is: by the power of its falling water, against Niagara's.
    fn voice(&self) -> Voice {
        let columns = || self.curtains.iter().flat_map(|c| &c.columns);
        let drop = columns().map(Column::drop_m).sum::<f32>() / columns().count().max(1) as f32;
        let power = (self.flow_m3s * drop / (2400.0 * 50.0)).max(1e-3);
        Voice::of(Cue::Waterfall).at((10.0 * power.log10()).clamp(-14.0, 3.0))
    }
}

/// How a stretch of foot throws up its spray.
struct Spray {
    /// How high (m) its puffs rise, and how far (m) the falling water pushes them out.
    rise_m: f32,
    out_m: f32,
    radii_m: [f32; 2],
    opacity: f32,
    width_m: f32,
}

impl Spray {
    /// By how far the water fell and how much of it there is to a metre of brink (m²/s). The spray
    /// of a great river over a high cliff stands over it; a brook's stays about its foot.
    fn of(source: &MistSource, flow_m2s: f32) -> Self {
        let vigour = (source.drop_m * flow_m2s).sqrt();
        let rise_m = (13.0 * vigour).clamp(6.0, 0.35 * source.drop_m + 130.0);
        let start = (0.10 * rise_m + 0.10 * source.width_m).clamp(3.0, 26.0);
        Self {
            rise_m,
            out_m: (0.35 * rise_m).min(60.0),
            radii_m: [start, start + 0.42 * rise_m],
            opacity: (0.035 + 0.0065 * vigour).min(0.11),
            width_m: source.width_m,
        }
    }

    /// The splash of water that fell `drop_m`, `flow_m2s` of it to a metre of brink.
    fn splash(drop_m: f32, flow_m2s: f32) -> Self {
        let vigour = (drop_m * flow_m2s).sqrt();
        let rise_m = (1.8 + 0.5 * vigour).min(8.0);
        Self {
            rise_m,
            out_m: 1.2 + 0.6 * rise_m,
            radii_m: [0.35 + 0.12 * rise_m, 0.9 + 0.42 * rise_m],
            opacity: 0.8,
            width_m: SPLASH_EVERY_M,
        }
    }
}

/// A number from 0 to 1 that depends on `k` alone, and not evenly.
fn chance(k: usize, salt: u32) -> f32 {
    let mut h = (k as u32).wrapping_mul(0x9E37_79B9) ^ salt.wrapping_mul(0x85EB_CA6B);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    (h ^ (h >> 15)) as f32 / u32::MAX as f32
}

/// Where in its life the `k`th puff is at time 0: those that share a place take turns.
fn begun(k: usize, sharing: usize, own: f32) -> f32 {
    let turn = (k % sharing) as f32 / sharing as f32;
    // Else splashes side by side would leap together.
    let place = chance(k / sharing, 5);
    (turn + place + 0.05 * own).fract()
}

#[derive(Default)]
struct PuffMesh {
    feet: Vec<[f32; 3]>,
    thrown: Vec<[f32; 3]>,
    corners: Vec<[f32; 2]>,
    own: Vec<[f32; 2]>,
    shapes: Vec<[f32; 4]>,
}

impl PuffMesh {
    /// The `k`th puff, one of `sharing` from the same place.
    fn puff(&mut self, spray: &Spray, foot: Vec3, out: Vec2, k: usize, sharing: usize) {
        let [side, tall, wide, number] = [1, 2, 3, 4].map(|salt| chance(k, salt));
        let along = out.perp() * ((side - 0.5) * spray.width_m);
        let foot = foot + Vec3::new(along.x, 0.3 * spray.radii_m[0], along.y);
        let rise = spray.rise_m * (0.35 + 0.65 * tall);
        let size = 0.75 + 0.5 * wide;
        for corner in [
            [-1.0, -1.0],
            [1.0, -1.0],
            [1.0, 1.0],
            [-1.0, -1.0],
            [1.0, 1.0],
            [-1.0, 1.0],
        ] {
            self.feet.push(foot.to_array());
            self.thrown.push([out.x, rise, out.y]);
            self.corners.push(corner);
            self.own.push([number, begun(k, sharing, side)]);
            self.shapes.push([
                spray.radii_m[0] * size,
                spray.radii_m[1] * size,
                spray.opacity,
                spray.out_m,
            ]);
        }
    }

    fn build(self) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.feet);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.thrown);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.corners);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, self.own);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.shapes);
        mesh
    }
}

#[derive(Default)]
struct SheetMesh {
    points: Vec<Vec3>,
    normals: Vec<Vec3>,
    /// Along the brink and down the fall (m, stretched as the water speeds up), for the strands.
    uv: Vec<[f32; 2]>,
    /// How high over its foot a point is and how far along the brink from its sheet's side (m).
    edges: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

impl SheetMesh {
    fn hang(&mut self, curtain: &Curtain, place: impl Fn([f32; 3]) -> Vec3) {
        let first = self.points.len() as u32;
        let columns = curtain.columns.len();
        let rows = PROFILE_POINTS;
        let mut along = first as f32 * 0.37;
        let mut last: Option<Vec3> = None;
        for column in &curtain.columns {
            let brink = place(column.point(1));
            along += last.map_or(0.0, |l| l.distance(brink));
            last = Some(brink);
            for k in 0..rows {
                self.points.push(place(column.point(k)));
                self.uv.push([along, -strand_m(column, k)]);
            }
        }
        let sides = [self.uv[first as usize][0], along];
        for (c, column) in curtain.columns.iter().enumerate() {
            let at = self.uv[first as usize + c * rows][0];
            let side = (at - sides[0]).min(sides[1] - at);
            let foot = column.profile[rows - 1][1];
            self.edges
                .extend((column.profile.iter()).map(|[_, y]| [y - foot, side]));
        }
        for c in 0..columns {
            for k in 0..rows {
                let at = |c: usize, k: usize| self.points[first as usize + c * rows + k];
                let across = at((c + 1).min(columns - 1), k) - at(c.saturating_sub(1), k);
                let down = at(c, (k + 1).min(rows - 1)) - at(c, k.saturating_sub(1));
                self.normals.push(across.cross(down).normalize_or(Vec3::Y));
            }
        }
        for c in 0..columns as u32 - 1 {
            for k in 0..rows as u32 - 1 {
                let a = first + c * rows as u32 + k;
                let b = a + rows as u32;
                self.indices.extend([a, a + 1, b, b, a + 1, b + 1]);
            }
        }
    }

    fn build(self) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.points);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.uv);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, self.edges);
        mesh.insert_indices(bevy::mesh::Indices::U32(self.indices));
        mesh
    }
}

/// How far down the strands' own scale a point of a column lies: as far as water at the brink's
/// speed would go while the falling water gets there, so a strand grows longer as it falls.
fn strand_m(column: &Column, k: usize) -> f32 {
    let [_, top] = column.profile[1];
    let fallen = (top - column.profile[k][1]).max(0.0);
    let g = 9.81;
    let free = FASTEST_MPS * FASTEST_MPS / (2.0 * g);
    let seconds = (2.0 * fallen.min(free) / g).sqrt() + (fallen - free).max(0.0) / FASTEST_MPS;
    let upstream = if k == 0 {
        column.profile[0][0].abs()
    } else {
        0.0
    };
    STRANDS.x * seconds + 0.4 * column.profile[k][0].max(0.0) - upstream
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shader_reads_the_look_it_is_given() {
        let wesl = include_str!("../../timefly/assets/shaders/mist.wesl");
        for field in ["drift", "bow", "splash"] {
            assert!(
                wesl.contains(&format!("{field}: vec4<f32>,")),
                "mist.wesl lacks `{field}`"
            );
        }
        assert!(wesl.contains("@binding(0) var<uniform> look: MistLook;"));
        // Bevy's clock starts over every hour.
        assert_eq!(3600.0 % PUFF_S, 0.0);
        assert!((3600.0 / SPLASH_S).fract() < 1e-3);
    }

    /// The ground's quads are up to 3% of their distance wide, and a depth bias moves a triangle by
    /// half of its whole share at least.
    #[test]
    fn a_sheet_is_drawn_before_the_ground_that_spans_its_cliffs_foot() {
        let share = sheet_material(1.0).base.depth_bias / 2f32.powi(23);
        assert!((0.03..=0.05).contains(&share), "{share}");
    }

    #[test]
    fn a_great_river_throws_its_spray_higher_than_a_brook() {
        let source = MistSource {
            patch: 0,
            foot: [0.0; 3],
            out: [1.0, 0.0],
            width_m: 45.0,
            drop_m: 50.0,
        };
        let (river, brook) = (Spray::of(&source, 2.5), Spray::of(&source, 0.05));
        assert!(river.rise_m > 100.0 && brook.rise_m < 30.0);
        assert!(river.opacity > brook.opacity);
    }

    #[test]
    fn every_sheet_faces_out_and_runs_down() {
        let column = |x: f32| Column {
            brink: [x, 0.0],
            out: [0.0, 1.0],
            profile: std::array::from_fn(|k| [k as f32, 100.0 - 5.0 * (k as f32) * (k as f32)]),
        };
        let curtain = Curtain {
            patch: 0,
            columns: vec![column(0.0), column(8.0), column(16.0)],
        };
        let mut sheet = SheetMesh::default();
        sheet.hang(&curtain, Vec3::from);
        assert_eq!(sheet.indices.len(), 2 * 11 * 6);
        assert!(
            sheet
                .normals
                .iter()
                .skip(4)
                .step_by(PROFILE_POINTS)
                .all(|n| n.z.abs() > 0.5)
        );
        assert!(sheet.uv[1][1] > sheet.uv[5][1] && sheet.uv[5][1] > sheet.uv[11][1]);
        // Its sides fray, and its foot is all spray.
        assert_eq!(sheet.edges.len(), sheet.points.len());
        assert_eq!((sheet.edges[0][1], sheet.edges[35][1]), (0.0, 0.0));
        assert!(sheet.edges[12][1] > 7.0 && sheet.edges[11][0] == 0.0);
    }

    #[test]
    fn settle_updates_anchor_visibility_and_nearest_roar() {
        use bevy::prelude::*;
        use timefly_shell::application::flight::FlyState;
        let mut app = App::new();
        app.add_systems(Update, settle);
        let near_at = DVec3::new(100.0, 50.0, 0.0);
        let far_at = DVec3::new(SEEN_M + 5_000.0, 50.0, 0.0);
        let near = app
            .world_mut()
            .spawn((
                Part { at_m: near_at },
                ScatterAnchor {
                    local_m: DVec3::ZERO,
                },
                Visibility::Hidden,
            ))
            .id();
        let far = app
            .world_mut()
            .spawn((
                Part { at_m: far_at },
                ScatterAnchor {
                    local_m: DVec3::ZERO,
                },
                Visibility::Inherited,
            ))
            .id();
        let sound = || SoundLoop {
            voice: Voice::of(Cue::Waterfall),
            at_m: DVec3::ZERO,
        };
        let roar = app
            .world_mut()
            .spawn((
                Roar {
                    feet: vec![far_at, near_at],
                },
                sound(),
            ))
            .id();
        let empty_roar = app
            .world_mut()
            .spawn((Roar { feet: Vec::new() }, sound()))
            .id();
        // Without FlyState, settle returns early.
        app.update();
        assert_eq!(
            app.world().get::<ScatterAnchor>(near).unwrap().local_m,
            DVec3::ZERO
        );
        // With FlyState, anchors drop for curvature, visibility updates, and roars track nearest foot.
        let fly = FlyState {
            pos_m: DVec3::new(0.0, 50.0, 0.0),
            ..Default::default()
        };
        app.insert_resource(fly);
        app.update();
        let want_near_y = near_at.y - curvature_drop_m(100.0);
        assert!(
            (app.world().get::<ScatterAnchor>(near).unwrap().local_m.y - want_near_y).abs() < 1e-6
        );
        assert_eq!(
            *app.world().get::<Visibility>(near).unwrap(),
            Visibility::Inherited
        );
        assert_eq!(
            *app.world().get::<Visibility>(far).unwrap(),
            Visibility::Hidden
        );
        assert_eq!(app.world().get::<SoundLoop>(roar).unwrap().at_m, near_at);
        assert_eq!(
            app.world().get::<SoundLoop>(empty_roar).unwrap().at_m,
            DVec3::ZERO
        );
        // Second tick skips writes when nothing changed.
        app.update();
        assert_eq!(app.world().get::<SoundLoop>(roar).unwrap().at_m, near_at);
    }
}

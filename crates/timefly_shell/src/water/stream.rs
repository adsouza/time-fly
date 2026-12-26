//! Running water up close: the moving surface and the drops of a lively stream.
//!
//! Until 2026-12-22 a stream was a flat sheet with a scrolling texture: its finest ripple was
//! 6 m across, wider than many streams, and only rapids (3 m/s and over) had any white water.
//! Tony: "do a better job of representing flowing water (e.g. in streams) at close range so it
//! actually feels 'splashy'". Near the camera a river that runs briskly now has:
//!
//! - **A surface that moves.** A fine grid ([`SHEET_QUAD_M`]) around the camera draws the river
//!   in place of the terrain's patches, whose 4.6 m quads can't carry a wave this small. Its
//!   vertices sit on whole steps of the region's own grid, so they never slide with the camera.
//!   The chop ([`stream_chop`]) is carried downstream, and low standing waves hold still under
//!   it. The same chop tilts the normal of all river water, so the look carries on past the
//!   grid's edge, where the grid flattens out before it stops.
//! - **Foam and drops.** White on the chop's crests and in patches along the banks, broken into
//!   lace up close ([`stream_froth`]), and splashes: each cell of a lattice around the camera
//!   ([`SPLASH_CELL_M`]) throws drops, and clouds of them ([`splash_spatter`]), now and then
//!   where a crest breaks. The vertex stage works out each drop's flight from the clock, so
//!   nothing is simulated or uploaded.
//!
//! How much of this a river gets is [`stream_life`]: none on a slow lowland reach, all of it on
//! a brisk brook, less on a broad river. [`riffle_at`] gathers it into riffles.
//!
//! Both meshes draw with the water's own material and pipeline: the mesh tag tells the shader
//! what it draws ([`SHEET_TAG`], [`SPLASH_TAG`]). They exist only while a lively river is near
//! the camera ([`sync_stream`]). The patches leave the river to the grid only while
//! `WaterLook::wind.z` holds the grid's size, and that is cleared before the grid is hidden, so
//! there is never a hole.
//!
//! Where the game can't keep up, all of it goes ([`StreamGuard`]): under [`GUARD_CUT_FPS`] a
//! river is the flat sheet it was, until there is room again.

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::light::NotShadowCaster;
use bevy::math::DVec3;
use bevy::mesh::{Indices, MeshTag, PrimitiveTopology};
use bevy::prelude::*;
use timefly_core::region::grid::{RIBBON_NONE_M, RegionGrid};
use timefly_core::region::noise::{gradient_noise2, hash2};
use timefly_core::render_scale::{FrameLoad, LoadWindow};
use timefly_core::terrain::blended_water;

use super::{RegionWater, WaterMaterial};
use crate::diagnostics::gpu_time::GpuFrameTime;
use crate::render_origin::RenderOrigin;
use crate::scene::{RegionCamera, TERRAIN_LAYER};
use crate::terrain::brisk::{BRISK_FLOW_MPS, BriskRivers};
use crate::terrain::render_scale::RenderScale;
use crate::terrain::{TerrainScene, TerrainSettings, grid_mesh};

/// Flow speeds (m/s) over which a stream goes from glassy to lively. A `stream.wesl` constant,
/// as every constant down to [`HALF_GRAVITY_MPS2`] is.
pub const STREAM_BRISK_MPS: [f32; 2] = [BRISK_FLOW_MPS, 1.6];
/// Half-widths (m) over which a river outgrows its liveliness...
pub const STREAM_WIDE_M: [f32; 2] = [15.0, 90.0];
/// ...by up to this share.
pub const STREAM_WIDE_CALM: f32 = 0.7;
/// Riffles are still patches about this far (m) across...
pub const RIFFLE_M: f32 = 16.0;
/// ...and the runs between them keep this share of the stream's liveliness.
pub const RIFFLE_FLOOR: f32 = 0.3;
/// The chop's octaves: their cells (m), powers of two so that [`stream_chop`]'s split of the
/// position is exact...
pub const CHOP_SCALE_M: [f32; 3] = [2.0, 1.0, 0.5];
/// ...and their heights (m) in the liveliest water.
pub const CHOP_HEIGHT_M: [f32; 3] = [0.22, 0.11, 0.045];
/// The chop's flow map restarts every this many seconds. Divides [`crate::art::TIME_WRAP_S`].
pub const CHOP_PERIOD_S: f32 = 2.0;
/// The froth's octaves, finer than the grid can carry: their cells (m)...
pub const FROTH_SCALE_M: [f32; 2] = [0.5, 0.125];
/// ...and how they share its lace.
pub const FROTH_SHARE: [f32; 2] = [0.6, 0.4];
/// A web of froth is this many times narrower than its cell.
pub const FROTH_WEB: f32 = 3.0;
/// The webs' mean, which [`stream_froth`] takes off.
pub const FROTH_MEAN: f32 = 0.44;
/// How deep the lace bites into white water...
pub const FROTH_BITE: f32 = 2.2;
/// ...and its cover's soft edge.
pub const FROTH_EDGE: [f32; 2] = [0.4, 0.62];
/// Half of gravity (m/s²).
pub const HALF_GRAVITY_MPS2: f32 = 4.905;
/// A spatter's cells a side, a droplet each, if any...
pub const SPATTER_CELLS: f32 = 8.0;
/// ...a droplet's radius (in cells), at its smallest and what its hash adds...
pub const SPATTER_DROP: [f32; 2] = [0.12, 0.2];
/// ...and how many of the cells hold one in the thick of it.
pub const SPATTER_FULL: f32 = 0.75;
/// A droplet is no wider than this many pixels to its rim, so one by the eye is no white ball.
pub const SPATTER_PIXELS: f32 = 3.0;

/// The moving grid's quad (m). A `water.wesl` constant.
pub const SHEET_QUAD_M: f32 = 0.5;
/// The splashes' lattice (m): one splash at a time in each cell. A `water.wesl` constant.
pub const SPLASH_CELL_M: f32 = 1.5;
/// The mesh tag of the moving grid. The patches' tags are their pool slots, far below. A
/// `water.wesl` constant.
pub const SHEET_TAG: u32 = 1 << 31;
/// The mesh tag of the splashes. A `water.wesl` constant.
pub const SPLASH_TAG: u32 = 1 << 30;
/// Heights of the camera over the water (m) across which the moving grid flattens out. A
/// `water.wesl` constant.
pub const SHEET_FADE_AGL_M: [f32; 2] = [30.0, 55.0];

/// The moving grid's quads a side, the splashes' cells a side and the drops in each splash.
/// The web draws a smaller stage.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct StreamStage {
    pub quads: u32,
    pub cells: u32,
    pub drops: u32,
}

/// This build's stage: 80 m of moving water and 54 m of splashes, or 56 m and 36 m on the web.
pub const STAGE: StreamStage = if cfg!(target_arch = "wasm32") {
    StreamStage {
        quads: 112,
        cells: 24,
        drops: 6,
    }
} else {
    StreamStage {
        quads: 160,
        cells: 36,
        drops: 12,
    }
};

impl StreamStage {
    /// Half the moving grid's side and half the splashes' (m): `WaterLook::wind`'s `zw`.
    pub fn half_m(self) -> Vec2 {
        Vec2::new(
            0.5 * self.quads as f32 * SHEET_QUAD_M,
            0.5 * self.cells as f32 * SPLASH_CELL_M,
        )
    }
}

fn smooth([e0, e1]: [f32; 2], x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How lively a river flowing at `speed_mps`, `half_width_m` wide to its middle, is: 0 to 1.
pub fn stream_life(speed_mps: f32, half_width_m: f32) -> f32 {
    smooth(STREAM_BRISK_MPS, speed_mps)
        * (1.0 - STREAM_WIDE_CALM * smooth(STREAM_WIDE_M, half_width_m))
}

fn noise2(q: Vec2, seed: u32) -> f32 {
    let c = q.floor();
    gradient_noise2(c.as_ivec2().to_array(), (q - c).to_array(), seed)
}

/// How much of its liveliness a stream shows at region-local `xz`: 1 in a riffle,
/// [`RIFFLE_FLOOR`] in the runs between.
pub fn riffle_at(xz: Vec2) -> f32 {
    RIFFLE_FLOOR + (1.0 - RIFFLE_FLOOR) * smooth([-0.15, 0.3], noise2(xz / RIFFLE_M, 401))
}

/// The flow map's two phases and their weights, which sum to 1.
fn chop_phases(t: f32, jitter: f32) -> (f32, f32, Vec2) {
    let a = (t / CHOP_PERIOD_S + jitter).rem_euclid(1.0);
    let b = (a + 0.5).rem_euclid(1.0);
    let w = Vec2::new(1.0 - (2.0 * a - 1.0).abs(), 1.0 - (2.0 * b - 1.0).abs());
    (a, b, w)
}

/// The noise at `p` from the render origin `o`, in cells of `s` m.
fn stream_cell(p: Vec2, o: Vec2, s: f32, seed: u32) -> f32 {
    let whole = (o / s).floor();
    let q = p / s + (o / s - whole);
    let c = q.floor();
    let at = c.as_ivec2() + whole.as_ivec2();
    gradient_noise2(at.to_array(), (q - c).to_array(), seed)
}

/// The chop's height (m) at `p` (render space) from the render origin `o` (region-local),
/// carried downstream by `flow` (m/s) at time `t` (s), each octave by its weight. The shader's
/// `stream_chop` returns the slope as well.
pub fn stream_chop(p: Vec2, o: Vec2, flow: Vec2, t: f32, jitter: f32, octaves: [f32; 3]) -> f32 {
    let (a, b, w) = chop_phases(t, jitter);
    let w = w.normalize();
    let cell = |p: Vec2, s: f32, seed: u32| stream_cell(p, o, s, seed);
    (0..3)
        .filter(|&i| octaves[i] > 0.0)
        .map(|i| {
            let (s, seed) = (CHOP_SCALE_M[i], 409 + 2 * i as u32);
            let n = w.x * cell(p - flow * (CHOP_PERIOD_S * a), s, seed)
                + w.y * cell(p - flow * (CHOP_PERIOD_S * b), s, seed + 1);
            octaves[i] * CHOP_HEIGHT_M[i] * n
        })
        .sum()
}

/// The froth's lace at `p`, placed and carried as [`stream_chop`]'s water is: webs of bubbles
/// along the noise's zero lines, 0 on average, each octave by its weight. The shader's
/// `stream_froth` returns the slope of the ripples under it as well.
pub fn stream_froth(p: Vec2, o: Vec2, flow: Vec2, t: f32, jitter: f32, weights: [f32; 2]) -> f32 {
    let (a, b, w) = chop_phases(t, jitter);
    (0..2)
        .filter(|&i| weights[i] > 0.0)
        .map(|i| {
            let (s, seed) = (FROTH_SCALE_M[i], 415 + 2 * i as u32);
            let web = |phase: f32, seed: u32| {
                let n = stream_cell(p - flow * (CHOP_PERIOD_S * phase), o, s, seed);
                1.0 - (FROTH_WEB * n.abs()).min(1.0)
            };
            let webs = w.x * web(a, seed) + w.y * web(b, seed + 1);
            weights[i] * FROTH_SHARE[i] * (webs - FROTH_MEAN)
        })
        .sum()
}

/// How white water is that has `amount` (0 to 1) of foam, broken up by the froth's `lace`: a
/// little foam is a few webs, and a lot is white with holes in it.
pub fn froth_cover(amount: f32, lace: f32) -> f32 {
    smooth(FROTH_EDGE, amount * (1.0 + FROTH_BITE * lace))
}

/// A hashed value in [0, 1) for a splash's lattice cell and a seed.
pub fn splash_unit(cell: IVec2, seed: u32) -> f32 {
    (hash2(cell.to_array(), seed) >> 8) as f32 / 16_777_216.0
}

/// The upward speed (m/s) of a drop thrown by water flowing at `speed_mps`, `h` its hash.
pub fn splash_rise(speed_mps: f32, h: f32) -> f32 {
    (0.7 + 1.9 * h * h) * (0.55 + 0.25 * speed_mps.min(6.0))
}

/// Where a drop thrown at `v` (m/s) is after `age` seconds, from where it left the water.
pub fn splash_path(v: Vec3, age: f32) -> Vec3 {
    v * age - Vec3::Y * (HALF_GRAVITY_MPS2 * age * age)
}

/// How much of a pixel a spatter covers at `p` (-1 to 1 across its quad), `pixel` of those units
/// to a pixel: a cloud of droplets, thick in the middle and none at its edge, each spatter its
/// own by `seed`. Droplets finer than a pixel are drawn a pixel wide, and fewer.
pub fn splash_spatter(p: Vec2, seed: u32, pixel: f32) -> f32 {
    let q = (0.5 * p + 0.5) * SPATTER_CELLS;
    let c = q.floor();
    let cell = c.as_ivec2() + IVec2::new(16 * seed as i32, 0);
    let middle = c + 0.35 + 0.3 * Vec2::new(splash_unit(cell, 471), splash_unit(cell, 473));
    let cells = 0.5 * SPATTER_CELLS * pixel;
    let own = (SPATTER_DROP[0] + SPATTER_DROP[1] * splash_unit(cell, 477).powi(3))
        .min(SPATTER_PIXELS * cells);
    let radius = own.max((0.7 * cells).min(0.65));
    let out = 2.0 * middle / SPATTER_CELLS - 1.0;
    let share = SPATTER_FULL * (1.0 - out.length_squared()) * own / radius;
    if splash_unit(cell, 479) >= share {
        return 0.0;
    }
    1.0 - smooth([0.5 * radius, radius], q.distance(middle))
}

/// The splashes' mesh: a quad a drop, each vertex `(cell x, drop × 4 + corner, cell z)`, which
/// the vertex stage places. Positions only and indexed, as the terrain's grid, so both draw with
/// the water's one pipeline.
pub fn splash_mesh(stage: StreamStage) -> Mesh {
    let mut positions = Vec::with_capacity((stage.cells * stage.cells * stage.drops * 4) as usize);
    let mut indices = Vec::with_capacity(positions.capacity() / 4 * 6);
    for z in 0..stage.cells {
        for x in 0..stage.cells {
            for drop in 0..stage.drops {
                let base = positions.len() as u32;
                positions.extend((0..4).map(|k| [x as f32, (drop * 4 + k) as f32, z as f32]));
                indices.extend([0, 1, 2, 2, 1, 3].map(|k| base + k));
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_indices(Indices::U32(indices))
}

/// How far (m) from the camera a lively river counts as near, and the samples' spacing.
const NEAR_M: f64 = 48.0;
const NEAR_STEP_M: f64 = 12.0;
/// The camera moves this far (m) before the river is looked for again.
const RECHECK_M: f64 = 4.0;
/// Frames the meshes stay after the patches take the river back, so the material that says so
/// is bound before they go.
const LINGER_FRAMES: u32 = 4;

/// Whether a river lively enough to show it runs near the camera at region-local `eye`, no
/// more than the grid's fade height below. `brisk` holds the inner field's: `grid` has freed
/// its rivers' flow, all but the gorges'.
pub fn lively_river_near(grid: &RegionGrid, brisk: &BriskRivers, eye: DVec3) -> bool {
    let steps = (NEAR_M / NEAR_STEP_M) as i32;
    (-steps..=steps).any(|i| {
        (-steps..=steps).any(|j| {
            let (x, z) = (
                eye.x + f64::from(i) * NEAR_STEP_M,
                eye.z + f64::from(j) * NEAR_STEP_M,
            );
            let w = blended_water(grid, x, z);
            w.ribbon_m > -(NEAR_STEP_M as f32)
                && w.ribbon_m < RIBBON_NONE_M as f32
                && (brisk.at(&grid.inner, x, z) || w.flow[0].hypot(w.flow[1]) > BRISK_FLOW_MPS)
                && eye.y - f64::from(w.level_m) < f64::from(SHEET_FADE_AGL_M[1])
        })
    })
}

/// The moving grid or the splashes, under the drawn water's entity.
#[derive(Component, Copy, Clone, Debug, PartialEq, Eq)]
pub struct StreamPart;

/// Below this frame rate the running water gives up its close-up detail (Tony, 2026-12-22:
/// "dynamically disable it if FPS are too low (e.g. below 24)")...
pub const GUARD_CUT_FPS: f32 = 24.0;
/// ...once it has held for this long (s)...
pub const GUARD_CUT_SECS: f32 = 1.5;
/// ...and takes it back from this rate, a hair under 30 so that a game held to 30 counts...
pub const GUARD_RESTORE_FPS: f32 = 29.0;
/// ...after so long (s) there: the first wait, which doubles up to the last each time the
/// detail has to go again within [`GUARD_SETTLED_SECS`] of its return, so it can't blink.
pub const GUARD_WAIT_SECS: [f32; 2] = [5.0, 80.0];
/// Detail that has stayed this long (s) since its return is there to stay.
pub const GUARD_SETTLED_SECS: f32 = 30.0;
/// `WaterLook::wind`'s `zw` while the detail is cut: under 0, so `water.wesl` leaves the chop and
/// the froth out of the river as well.
const CUT_HALF_M: Vec2 = Vec2::NEG_ONE;

/// Domain event: the frame rate cut the running water's close-up detail, or let it back.
#[derive(Message, Copy, Clone, Debug, PartialEq)]
pub struct StreamDetailChanged {
    pub cut: bool,
    /// The mean frame rate over the window that decided it.
    pub fps: f32,
}

impl StreamDetailChanged {
    pub(crate) fn log(&self) {
        info!(
            event = std::any::type_name::<Self>(),
            cut = self.cut,
            fps = self.fps,
            "running water's close-up detail {} at {:.0} fps",
            if self.cut { "off" } else { "on" },
            self.fps,
        );
    }
}

/// Whether the frame rate leaves room for the running water's close-up detail.
#[derive(Resource, Clone, Debug, PartialEq)]
pub struct StreamGuard {
    cut: bool,
    window: LoadWindow,
    /// How long (s) the rate has asked for the other state.
    sustained_s: f32,
    /// The wait before the detail returns.
    wait_s: f32,
    /// Since the detail's last return.
    since_return_s: f32,
}

impl Default for StreamGuard {
    fn default() -> StreamGuard {
        StreamGuard {
            cut: false,
            window: LoadWindow::default(),
            sustained_s: 0.0,
            wait_s: GUARD_WAIT_SECS[0],
            since_return_s: f32::INFINITY,
        }
    }
}

impl StreamGuard {
    /// Whether the detail is cut.
    pub fn is_cut(&self) -> bool {
        self.cut
    }

    /// One frame of `dt_s` seconds. `shown`: the detail is on the screen, so a slow frame may be
    /// its doing. A hitch moves one window, never the decision.
    pub(crate) fn advance(&mut self, dt_s: f32, shown: bool) -> Option<StreamDetailChanged> {
        self.since_return_s += dt_s;
        let load = FrameLoad::frame(dt_s * 1000.0);
        let window = self.window.push(dt_s, Some(load), 1000.0 / GUARD_CUT_FPS)?;
        let fps = 1000.0 / window.mean_ms.max(1e-3);
        let (asked, needed_s) = if self.cut {
            (fps >= GUARD_RESTORE_FPS, self.wait_s)
        } else {
            (shown && fps < GUARD_CUT_FPS, GUARD_CUT_SECS)
        };
        self.sustained_s = if asked {
            self.sustained_s + window.secs
        } else {
            0.0
        };
        if self.sustained_s < needed_s {
            return None;
        }
        self.cut = !self.cut;
        self.sustained_s = 0.0;
        if !self.cut {
            self.since_return_s = 0.0;
        } else if self.since_return_s < GUARD_SETTLED_SECS {
            self.wait_s = (2.0 * self.wait_s).min(GUARD_WAIT_SECS[1]);
        } else {
            self.wait_s = GUARD_WAIT_SECS[0];
        }
        Some(StreamDetailChanged { cut: self.cut, fps })
    }
}

/// Runs the [`StreamGuard`] on the frame rate, and starts it over once the region is left. A pinned render
/// scale (the benches, a bug shot's repro) holds the detail on, so runs compare; so does an app
/// without the game's frame timer, which steps its clock by hand.
pub(super) fn guard_stream(
    real: Option<Res<Time<Real>>>,
    timer: Option<Res<GpuFrameTime>>,
    scale: Option<Res<RenderScale>>,
    scene: Option<Res<TerrainScene>>,
    parts: Query<(), With<StreamPart>>,
    mut guard: ResMut<StreamGuard>,
    mut changes: MessageWriter<StreamDetailChanged>,
) {
    let pinned = scale.is_some_and(|s| s.is_pinned());
    let (Some(real), Some(_), Some(_), false) = (real, timer, scene, pinned) else {
        guard.set_if_neq(StreamGuard::default());
        return;
    };
    if let Some(change) = guard.advance(real.delta_secs(), !parts.is_empty()) {
        changes.write(change);
    }
}

/// What [`sync_stream`] keeps between frames.
#[derive(Default)]
pub(crate) struct StreamState {
    /// The water the parts hang under and the eye the river was last looked for from.
    checked: Option<(Entity, DVec3)>,
    near: bool,
    /// Frames since the patches took the river back.
    idle: u32,
    meshes: Option<[Handle<Mesh>; 2]>,
}

/// Shows the moving grid and the splashes while a lively river is near the camera, and tells the
/// water's look so (`WaterLook::wind`'s `zw`, their half sizes; 0 when off, under 0 while the
/// [`StreamGuard`] cuts them): on in the frame the parts appear, off [`LINGER_FRAMES`] before
/// they go.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn sync_stream(
    mut commands: Commands,
    scene: Option<Res<TerrainScene>>,
    water: Option<Res<RegionWater>>,
    settings: Res<TerrainSettings>,
    guard: Res<StreamGuard>,
    origin: Res<RenderOrigin>,
    cameras: Query<&Transform, With<RegionCamera>>,
    parts: Query<(Entity, &ChildOf), With<StreamPart>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<WaterMaterial>>,
    mut state: Local<StreamState>,
) {
    let (Some(scene), Some(drawn)) = (scene, water.as_ref().and_then(|w| w.drawn.as_ref())) else {
        // Despawned with the water's entity.
        *state = StreamState::default();
        return;
    };
    let Ok(camera) = cameras.get(scene.camera) else {
        return;
    };
    let eye = origin.to_local(camera.translation);
    let stale = state
        .checked
        .is_none_or(|(entity, at)| entity != drawn.entity || at.distance(eye) > RECHECK_M);
    if stale {
        state.checked = Some((drawn.entity, eye));
        state.near = lively_river_near(&scene.grid, &scene.brisk, eye);
    }
    let on = state.near && settings.visible && !guard.cut;
    let half = if guard.cut {
        CUT_HALF_M
    } else if on {
        STAGE.half_m()
    } else {
        Vec2::ZERO
    };
    for material in drawn.materials() {
        let told = materials
            .get(material)
            .is_some_and(|m| m.extension.look.wind.zw() == half);
        if !told && let Some(mut m) = materials.get_mut(material) {
            let wind = &mut m.extension.look.wind;
            *wind = wind.xy().extend(half.x).extend(half.y);
        }
    }
    let shown = parts.iter().any(|(_, p)| p.parent() == drawn.entity);
    if on {
        state.idle = 0;
        if !shown {
            let [sheet, splash] = state
                .meshes
                .get_or_insert_with(|| {
                    [
                        meshes.add(grid_mesh(STAGE.quads)),
                        meshes.add(splash_mesh(STAGE)),
                    ]
                })
                .clone();
            let [solid, shoals] = drawn.materials();
            for (name, mesh, tag, material) in [
                ("Region stream surface", sheet.clone(), SHEET_TAG, solid),
                ("Region stream shallows", sheet, SHEET_TAG, shoals),
                ("Region stream splashes", splash, SPLASH_TAG, solid),
            ] {
                commands.spawn((
                    Name::new(name),
                    StreamPart,
                    Mesh3d(mesh),
                    MeshMaterial3d(material.clone()),
                    MeshTag::new(tag),
                    Transform::IDENTITY,
                    // The vertex stage places every vertex.
                    NoFrustumCulling,
                    NotShadowCaster,
                    RenderLayers::layer(TERRAIN_LAYER),
                    ChildOf(drawn.entity),
                ));
            }
        }
    } else if shown {
        state.idle += 1;
        if state.idle > LINGER_FRAMES {
            for (part, parent) in &parts {
                if parent.parent() == drawn.entity {
                    commands.entity(part).despawn();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art::{assert_divides_wrap, wesl_const_f32};
    use bevy::mesh::VertexAttributeValues;

    const WATER_WESL: &str = include_str!("../../../timefly/assets/shaders/water.wesl");
    const STREAM_WESL: &str = include_str!("../../../timefly/assets/shaders/stream.wesl");

    #[test]
    fn a_brisk_brook_is_livelier_than_a_slow_or_a_broad_river() {
        // Lowland water runs at 0.3 m/s or more: that keeps its glassy look at any width.
        assert_eq!(stream_life(0.3, 4.0), 0.0);
        assert_eq!(stream_life(0.3, 400.0), 0.0);
        // A brook at a walking pace is all chop; one half as fast has some.
        assert_eq!(stream_life(1.6, 4.0), 1.0);
        assert!((0.1..0.7).contains(&stream_life(0.8, 4.0)));
        // A broad river as fast keeps the least of it.
        assert!((stream_life(1.6, 400.0) - (1.0 - STREAM_WIDE_CALM)).abs() < 1e-6);
        // Riffles stand out from the runs between, and both are common.
        let at = |i: i32| riffle_at(Vec2::new(37.3 * i as f32, -21.7 * i as f32));
        let n = 2_000;
        let riffles = (0..n).filter(|&i| at(i) > 0.9).count();
        let runs = (0..n).filter(|&i| at(i) < 0.4).count();
        assert!(
            riffles > n as usize / 10 && runs > n as usize / 10,
            "{riffles} {runs}"
        );
        assert!((0..n).all(|i| (RIFFLE_FLOOR..=1.0).contains(&at(i))));
    }

    #[test]
    fn the_chop_is_carried_downstream_and_never_jumps() {
        assert_divides_wrap(CHOP_PERIOD_S);
        let (o, flow, all) = (
            Vec2::new(-81_234.5, 40_321.25),
            Vec2::new(1.2, -0.7),
            [1.0; 3],
        );
        let at = |p: Vec2, t: f32| stream_chop(p, o, flow, t, 0.3, all);
        // Mostly the same water a moment later, a step downstream, not where it was.
        let (mut carried, mut still) = (0.0, 0.0);
        let dt = 0.2;
        for i in 0..4_000 {
            let p = Vec2::new(0.37 * i as f32 % 61.0, 0.53 * i as f32 % 47.0);
            let t = 10.0 + 0.013 * i as f32;
            let h = at(p, t);
            carried += (at(p + flow * dt, t + dt) - h).powi(2);
            still += (at(p, t + dt) - h).powi(2);
            // Nothing jumps where a phase restarts.
            assert!((at(p, t + 1e-3) - h).abs() < 5e-3);
        }
        assert!(carried < 0.5 * still, "{carried} {still}");
        // A few hand's breadths at most: the fly skims a metre over the water.
        let highest = (0..20_000)
            .map(|i| at(Vec2::new(0.37 * i as f32, 0.11 * i as f32), 3.0).abs())
            .fold(0.0, f32::max);
        assert!((0.12..0.4).contains(&highest), "{highest}");
        // Moving the render origin moves nothing.
        let shift = Vec2::new(1_171.875, -585.9375);
        for i in 0..200 {
            let p = Vec2::new(0.7 * i as f32, -0.3 * i as f32);
            let moved = stream_chop(p - shift, o + shift, flow, 5.0, 0.3, all);
            assert!((moved - at(p, 5.0)).abs() < 2e-3, "{moved}");
        }
    }

    #[test]
    fn froth_is_lace_and_never_sheets() {
        let (o, flow) = (Vec2::new(-81_234.5, 40_321.25), Vec2::new(1.2, -0.7));
        let n = 20_000;
        let lace: Vec<f32> = (0..n)
            .map(|i| {
                let p = Vec2::new(0.37 * i as f32 % 61.0, 0.053 * i as f32 % 47.0);
                stream_froth(p, o, flow, 0.013 * i as f32, 0.3, [1.0; 2])
            })
            .collect();
        let mean = lace.iter().sum::<f32>() / n as f32;
        assert!(mean.abs() < 0.03, "FROTH_MEAN is off by {mean}");
        // The share of the water left white by an amount of foam.
        let cover = |amount: f32| {
            let white: f32 = lace.iter().map(|&l| froth_cover(amount, l)).sum();
            white / n as f32
        };
        assert_eq!(cover(0.0), 0.0);
        assert!((0.02..0.3).contains(&cover(0.35)), "{}", cover(0.35));
        assert!((0.3..0.8).contains(&cover(0.55)), "{}", cover(0.55));
        // Even the whitest water shows some dark through its holes.
        assert!((0.75..0.95).contains(&cover(0.95)), "{}", cover(0.95));
    }

    #[test]
    fn a_spatter_is_a_thinning_cloud_of_droplets() {
        let n = 128;
        // The share of a ring of the quad (radii `from` to `to`) that spatters cover.
        let cover = |from: f32, to: f32, pixel: f32| {
            let (mut white, mut all) = (0.0, 0);
            for seed in 0..40 {
                for i in 0..n * n {
                    let p = Vec2::new((i % n) as f32, (i / n) as f32) * 2.0 / n as f32 - 1.0;
                    if (from..to).contains(&p.length()) {
                        white += splash_spatter(p, seed, pixel);
                        all += 1;
                    }
                }
            }
            white / all as f32
        };
        // Up close, droplets with plenty of air between, thickest in the middle.
        let (middle, rim) = (cover(0.0, 0.4, 0.03), cover(0.7, 1.0, 0.03));
        assert!((0.02..0.2).contains(&middle), "{middle}");
        assert!(rim < 0.6 * middle, "{rim} {middle}");
        assert_eq!(cover(1.2, 1.5, 0.03), 0.0);
        // By the eye its droplets stay small in the picture.
        assert!(cover(0.0, 0.4, 0.002) < 0.1 * middle);
        // Far off it neither goes out nor turns solid.
        let far = cover(0.0, 0.4, 0.5);
        assert!((middle..0.4).contains(&far), "{far}");
    }

    #[test]
    fn drops_rise_and_fall_back() {
        // A splash is over before its cell's next: the longest flight within the least period.
        for (speed, highest) in [(0.8, 0.25), (1.6, 0.4), (6.0, 1.5)] {
            for h in [0.0, 0.5, 1.0] {
                let rise = splash_rise(speed, h);
                let apex = splash_path(
                    Vec3::new(speed, rise, 0.0),
                    rise / (2.0 * HALF_GRAVITY_MPS2),
                );
                assert!(
                    apex.y > 0.0 && apex.y < highest,
                    "{speed} m/s: {} m",
                    apex.y
                );
                let landed = splash_path(Vec3::Y * rise, rise / HALF_GRAVITY_MPS2);
                assert!(landed.y.abs() < 1e-4);
                assert!(rise / HALF_GRAVITY_MPS2 < 1.2);
            }
        }
        assert!(splash_rise(6.0, 0.5) > splash_rise(1.0, 0.5));
    }

    /// Plays `secs` of frames at `fps`, the detail on the screen, and returns what changed.
    fn play(guard: &mut StreamGuard, fps: f32, secs: f32) -> Vec<StreamDetailChanged> {
        (0..(fps * secs) as usize)
            .filter_map(|_| guard.advance(1.0 / fps, true))
            .collect()
    }

    #[test]
    fn a_low_frame_rate_cuts_the_detail_until_there_is_room() {
        let mut guard = StreamGuard::default();
        // At or over 24 fps it stays, however long.
        assert!(play(&mut guard, 24.5, 60.0).is_empty());
        // A hitch, or a second of slow frames, is no low frame rate.
        assert_eq!(guard.advance(3.0, true), None);
        assert!(play(&mut guard, 60.0, 1.0).is_empty());
        assert!(play(&mut guard, 15.0, 1.0).is_empty());
        assert!(play(&mut guard, 60.0, 1.0).is_empty());
        let cut = play(&mut guard, 20.0, 3.0);
        assert_eq!(cut.len(), 1, "{cut:?}");
        assert!(cut[0].cut && guard.is_cut());
        assert!((cut[0].fps - 20.0).abs() < 0.1, "{cut:?}");
        // A little faster is not room for it, 30 fps is.
        assert!(play(&mut guard, 27.0, 60.0).is_empty());
        assert!(play(&mut guard, 30.0, GUARD_WAIT_SECS[0] - 1.0).is_empty());
        let back = play(&mut guard, 30.0, 2.0);
        assert_eq!(back.len(), 1, "{back:?}");
        assert!(!back[0].cut && !guard.is_cut());
    }

    #[test]
    fn slow_frames_away_from_the_water_cut_nothing() {
        let mut guard = StreamGuard::default();
        for _ in 0..600 {
            assert_eq!(guard.advance(0.1, false), None);
        }
        assert!(!guard.is_cut());
    }

    #[test]
    fn detail_the_game_cannot_carry_does_not_blink() {
        // 33 fps without the detail, 22 with it: each return fails.
        let mut guard = StreamGuard::default();
        let (mut t, mut cuts) = (0.0, Vec::new());
        while t < 600.0 {
            let dt = if guard.is_cut() {
                1.0 / 33.0
            } else {
                1.0 / 22.0
            };
            t += dt;
            if guard.advance(dt, true).is_some_and(|c| c.cut) {
                cuts.push(t);
            }
        }
        assert!((6..=12).contains(&cuts.len()), "{cuts:?}");
        let last = cuts[cuts.len() - 1] - cuts[cuts.len() - 2];
        assert!(last > GUARD_WAIT_SECS[1], "{cuts:?}");
        // Once it has stayed, the next cut waits no longer than the first did.
        while guard.is_cut() {
            guard.advance(1.0 / 60.0, true);
        }
        assert!(play(&mut guard, 60.0, GUARD_SETTLED_SECS + 1.0).is_empty());
        assert_eq!(play(&mut guard, 20.0, 3.0).len(), 1);
        assert_eq!(play(&mut guard, 60.0, GUARD_WAIT_SECS[0] + 1.0).len(), 1);
    }

    #[test]
    fn the_splash_mesh_numbers_its_corners() {
        let stage = StreamStage {
            quads: 4,
            cells: 3,
            drops: 2,
        };
        let mesh = splash_mesh(stage);
        let Some(VertexAttributeValues::Float32x3(p)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("positions");
        };
        assert_eq!(p.len(), 3 * 3 * 2 * 4);
        assert_eq!(mesh.indices().unwrap().len(), 3 * 3 * 2 * 6);
        let distinct: std::collections::BTreeSet<_> =
            p.iter().map(|q| q.map(|v| v as u32)).collect();
        assert_eq!(distinct.len(), p.len());
        assert!(distinct.iter().all(|q| q[0] < 3 && q[1] < 8 && q[2] < 3));
        // The water's one vertex layout: the terrain grid's.
        let layout = |m: &Mesh| {
            let ids: Vec<_> = m.attributes().map(|(a, _)| a.id).collect();
            (ids, m.primitive_topology(), m.indices().is_some())
        };
        assert_eq!(layout(&mesh), layout(&grid_mesh(4)));
        // Both builds' stages: a few tens of thousands of vertices, half the size on the web.
        const { assert!(STAGE.cells * STAGE.cells * STAGE.drops * 4 < 70_000) };
        assert_eq!(STAGE.half_m(), Vec2::new(40.0, 27.0));
    }

    #[test]
    fn the_shaders_mirror_the_constants() {
        let vector = |values: &[f32]| {
            let list: Vec<_> = values.iter().map(|v| format!("{v:?}")).collect();
            format!(
                "vec{0}<f32> = vec{0}<f32>({1});",
                values.len(),
                list.join(", ")
            )
        };
        for (src, name, value) in [
            (STREAM_WESL, "STREAM_WIDE_CALM", STREAM_WIDE_CALM),
            (STREAM_WESL, "RIFFLE_M", RIFFLE_M),
            (STREAM_WESL, "RIFFLE_FLOOR", RIFFLE_FLOOR),
            (STREAM_WESL, "CHOP_PERIOD_S", CHOP_PERIOD_S),
            (STREAM_WESL, "FROTH_WEB", FROTH_WEB),
            (STREAM_WESL, "FROTH_MEAN", FROTH_MEAN),
            (STREAM_WESL, "FROTH_BITE", FROTH_BITE),
            (STREAM_WESL, "HALF_GRAVITY_MPS2", HALF_GRAVITY_MPS2),
            (STREAM_WESL, "SPATTER_CELLS", SPATTER_CELLS),
            (STREAM_WESL, "SPATTER_FULL", SPATTER_FULL),
            (STREAM_WESL, "SPATTER_PIXELS", SPATTER_PIXELS),
            (WATER_WESL, "SHEET_QUAD_M", SHEET_QUAD_M),
            (WATER_WESL, "SPLASH_CELL_M", SPLASH_CELL_M),
        ] {
            assert_eq!(wesl_const_f32(src, name), value, "{name}");
        }
        for (src, name, values) in [
            (STREAM_WESL, "STREAM_BRISK_MPS", &STREAM_BRISK_MPS[..]),
            (STREAM_WESL, "STREAM_WIDE_M", &STREAM_WIDE_M),
            (STREAM_WESL, "CHOP_SCALE_M", &CHOP_SCALE_M),
            (STREAM_WESL, "CHOP_HEIGHT_M", &CHOP_HEIGHT_M),
            (STREAM_WESL, "FROTH_SCALE_M", &FROTH_SCALE_M),
            (STREAM_WESL, "FROTH_SHARE", &FROTH_SHARE),
            (STREAM_WESL, "FROTH_EDGE", &FROTH_EDGE),
            (STREAM_WESL, "SPATTER_DROP", &SPATTER_DROP),
            (WATER_WESL, "SHEET_FADE_AGL_M", &SHEET_FADE_AGL_M),
        ] {
            let line = format!("const {name}: {}", vector(values));
            assert!(src.contains(&line), "{line}");
        }
        for (name, tag) in [("SHEET_TAG", SHEET_TAG), ("SPLASH_TAG", SPLASH_TAG)] {
            assert!(
                WATER_WESL.contains(&format!("const {name}: u32 = {tag:#010x}u;")),
                "{name}"
            );
            // No patch's tag: those are slots.
            assert!(tag as usize > crate::terrain::MAX_TERRAIN_PATCHES);
        }
    }
}

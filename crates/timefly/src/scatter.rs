//! Instanced scatter in region worlds (rivers and lakes design §4.4, "Rocks"): many copies of a
//! few small meshes, drawn as instanced batches. Boulders and their foam collars
//! ([`crate::boulders`]) draw with this module's [`ScatterMaterial`]; plants (M4,
//! [`crate::plants`]) with their own `PlantMaterial`. The pool is generic over the material, so
//! nothing here knows about rocks or plants.
//!
//! - **The set.** An owner (a plugin per kind) spawns one entity with a [`ScatterSet`], the
//!   instances it wants drawn, and a [`ScatterPool`] holding the kind's meshes (one per shape)
//!   and its one material (any [`Material`]: `ScatterPool<M>`, [`ScatterMaterial`] by default).
//!   To change what is drawn the owner inserts a new `ScatterSet`; an empty set draws nothing.
//!   Each material's pools are stepped by its own [`update_scatter_pools`]
//!   ([`add_scatter_pool_systems`]).
//! - **The pool.** Slot `i` draws instance `i`: a child entity of the set's, with the shape's
//!   mesh, the kind's material, the instance's transform and its [`MeshTag`] (the shader's
//!   per-instance data), and the pool's [`VisibilityRange`] ([`ScatterRange`]): abrupt for the
//!   rapids' boulders and collars (no dithered pipeline), dithered in and out over a margin for
//!   the plants' and the field boulders' LODs (Bevy's crossfade, `VISIBILITY_RANGE_DITHER` in
//!   their pipeline, which `plants.wesl` and `scatter.wesl` apply). Every slot
//!   shares one mesh per shape and one material, so Bevy draws each shape as one instanced batch.
//!   The pool grows in chunks of [`SCATTER_POOL_CHUNK`] (or its own, [`ScatterPool::with_chunk`]:
//!   the plants' per-tile pools hold tens) and never shrinks while the set has
//!   instances: spare slots are hidden, and a new set rewrites the same entities, so a region
//!   swap never holds two sets' worth of instance buffers. An empty set (leaving region worlds)
//!   despawns the slots, so their memory goes back to where it was.
//! - **Spread over frames.** A new set rewrites at most [`SCATTER_UPDATE_PER_FRAME`] slots a
//!   frame (16,384 boulders take 8 frames). Until it has settled the set's entity is hidden, so
//!   its children never show a mix of the old and new sets (the old in the new region's frame).
//! - **Anchored in render space** (M4 Task 1). A set's instances stand relative to its
//!   [`ScatterAnchor`], a region-local point; the set entity's own transform is the anchor's
//!   place in render space (`crate::render_origin`), rewritten in
//!   [`RenderOriginSystems`](crate::render_origin::RenderOriginSystems) whenever the origin
//!   moves. A recentre moves that one transform and rewrites no slot.
//!
//! `scatter.wesl` draws a [`ScatterMaterial`]: the kind's colour from the terrain palette
//! ([`ScatterLook::texel`]) with a per-instance hue and value jitter from the tag's seed,
//! darkened where the instance is wet (the tag's top byte: the share of its height under the
//! water, and a band above it), lit through Bevy's PBR path with the shade floored as the
//! terrain floors it ([`ScatterLook::light`]). Its vertex stage drops the
//! instance by the curvature `d² / 2R` as the terrain does, and pulls the part above the water
//! toward the camera by the water's own depth pull (`crate::water::WATER_DEPTH_PULL`), so the
//! water's pull never hides a rock top that stands above it.

use std::sync::Arc;

use bevy::asset::uuid_handle;
use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::light::NotShadowCaster;
use bevy::mesh::MeshTag;
use bevy::pbr::{ExtendedMaterial, MaterialExtension, MaterialPlugin};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::ShaderRef;
use bevy::transform::TransformSystems;

use crate::gpu_table::{Table, table};
use crate::render_origin::{RenderOrigin, RenderOriginSystems, add_render_origin};
use crate::scene::ScatterRange;
use crate::scene::TERRAIN_LAYER;

/// `scatter.wesl`: the scatter's vertex and fragment shaders.
pub const SCATTER_SHADER: Handle<Shader> = uuid_handle!("3c0b5d8e-21f4-4a7e-b0c6-9e5d71a42f18");

/// The pool grows by this many slots at a time.
pub const SCATTER_POOL_CHUNK: usize = 1_024;
/// The most slots a pool rewrites in one frame.
pub const SCATTER_UPDATE_PER_FRAME: usize = 2_048;

/// One drawn copy: where it stands (metres from its set's [`ScatterAnchor`], along the region's
/// axes; the mesh's origin), its uniform scale, its turn about `+y` (radians) and its
/// [`MeshTag`] ([`ScatterInstance::tag_of`]).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ScatterInstance {
    pub translation: Vec3,
    pub scale: f32,
    pub yaw: f32,
    pub tag: u32,
}

impl ScatterInstance {
    /// The tag of an instance whose share of height under the water is `wet` (clamped to
    /// [0, 1]), with seed `seed`: `(wet × 255) << 24 | seed & 0xFF_FFFF`, the wetness rounded
    /// to the nearest 255th.
    pub fn tag_of(wet: f32, seed: u32) -> u32 {
        // `clamp` keeps a NaN, which would cast to 0 anyway; say so.
        let wet = if wet.is_nan() {
            0.0
        } else {
            wet.clamp(0.0, 1.0)
        };
        let byte = (wet * 255.0).round() as u32;
        byte << 24 | seed & 0xFF_FFFF
    }

    /// The tag's wetness (the top byte, over 255).
    pub fn wet(&self) -> f32 {
        (self.tag >> 24) as f32 / 255.0
    }

    /// The tag's seed (its low 24 bits): the shader's jitter, and the shape.
    pub fn seed(&self) -> u32 {
        self.tag & 0xFF_FFFF
    }

    /// Which of `shapes` meshes draws it: from the seed's high bits, so a given instance always
    /// has the same shape, whichever slot draws it.
    pub fn shape(&self, shapes: usize) -> usize {
        (self.seed() as usize >> 12) % shapes.max(1)
    }

    /// Its slot's transform.
    pub fn transform(&self) -> Transform {
        Transform {
            translation: self.translation,
            rotation: Quat::from_rotation_y(self.yaw),
            scale: Vec3::splat(self.scale),
        }
    }
}

/// The kinds of scatter.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Reflect)]
pub enum ScatterKind {
    Ice,
    Boulders,
    /// The white water around rocks at the surface (Task 11c, `crate::boulders`): flat rings at
    /// the water level with a wake downstream, alpha-masked.
    FoamCollar,
    /// Plants (M4, `crate::plants`): drawn with their own material (`plants.wesl`), not
    /// `scatter.wesl`.
    Plants,
}

/// `scatter.wesl`'s mode (`ScatterLook::texel.z`) for solid, palette-coloured instances
/// (boulders).
pub const SCATTER_MODE_SOLID: u32 = 0;
/// `scatter.wesl`'s mode for foam collars.
pub const SCATTER_MODE_FOAM: u32 = 1;
/// `scatter.wesl`'s mode for the field boulders (M4 Task 10): solid, never wet, their colour
/// the palette's rock texel of the biome and era in their tag (`plant_tag`'s layout), faded out
/// where the terrain draws them on a LOD that cannot seat them and beyond the cap
/// ([`ScatterLook::field`]).
pub const SCATTER_MODE_FIELD: u32 = 2;

/// The instances of one kind to draw, on the entity that holds the kind's [`ScatterPool`]. The
/// owner replaces it to change what is drawn.
#[derive(Component, Clone, Debug)]
pub struct ScatterSet {
    pub kind: ScatterKind,
    pub instances: Arc<[ScatterInstance]>,
}

impl ScatterSet {
    /// A set drawing nothing.
    pub fn empty(kind: ScatterKind) -> ScatterSet {
        ScatterSet {
            kind,
            instances: Arc::from([]),
        }
    }
}

/// The region-local point (metres) a set's instances stand relative to. The set entity's
/// `Transform` is its place in render space, `RenderOrigin::to_render(local_m)`, rewritten
/// whenever the origin moves. The region centre (zero) unless the owner says otherwise.
#[derive(Component, Copy, Clone, Debug, Default, PartialEq)]
pub struct ScatterAnchor {
    pub local_m: bevy::math::DVec3,
}

/// A pooled slot entity, drawing instance `slot` of its set.
#[derive(Component, Copy, Clone, Debug, PartialEq, Eq)]
pub struct ScatterSlot {
    pub slot: u32,
}

/// One kind's slot entities, its meshes and material, and how far it has got toward its set.
#[derive(Component, Debug)]
#[require(Transform, Visibility, ScatterAnchor)]
pub struct ScatterPool<M: Material = ScatterMaterial> {
    meshes: Vec<Handle<Mesh>>,
    material: Handle<M>,
    range: ScatterRange,
    /// Slots spawned at a time ([`SCATTER_POOL_CHUNK`] unless [`with_chunk`](Self::with_chunk)).
    chunk: usize,
    /// Slots rewritten at most in a frame ([`SCATTER_UPDATE_PER_FRAME`] unless
    /// [`with_update_limit`](Self::with_update_limit)).
    update_limit: usize,
    /// Slot entities, by slot.
    slots: Vec<Entity>,
    /// The instances the slots are being rewritten to.
    target: Arc<[ScatterInstance]>,
    /// The next slot to rewrite, and the end of the slots that need it.
    cursor: usize,
    end: usize,
    /// Slots `[0, shown)` may be visible.
    shown: usize,
    /// The set keeps drawing while being rewritten: the new target extends or truncates the
    /// one written, so the slots before the cursor already draw it.
    in_place: bool,
    /// Sparse updates ([`with_sparse_updates`](Self::with_sparse_updates)): a new set rewrites
    /// only the slots whose instance changed, all in the frame it arrives.
    sparse: bool,
    /// The slots a sparse retarget left to write.
    dirty: Vec<usize>,
    /// Whether the slots carry the range ([`with_ranges`](Self::with_ranges)).
    ranged: bool,
    /// True after [`set_range`](Self::set_range) changed `range` and existing slots need updating.
    range_dirty: bool,
}

impl<M: Material> ScatterPool<M> {
    /// A pool drawing each instance with `meshes[instance.shape(meshes.len())]` and `material`,
    /// over `range` from the camera.
    pub fn new(meshes: Vec<Handle<Mesh>>, material: Handle<M>, range: ScatterRange) -> Self {
        assert!(!meshes.is_empty(), "a scatter pool needs a mesh");
        // Checked here, not first when a slot spawns.
        let _ = range.visibility_range();
        ScatterPool {
            meshes,
            material,
            range,
            chunk: SCATTER_POOL_CHUNK,
            update_limit: SCATTER_UPDATE_PER_FRAME,
            slots: Vec::new(),
            target: Arc::from([]),
            cursor: 0,
            end: 0,
            shown: 0,
            in_place: false,
            sparse: false,
            dirty: Vec::new(),
            ranged: true,
            range_dirty: false,
        }
    }

    /// The pool growing `chunk` slots at a time (at least 1): smaller pools for small sets.
    pub fn with_chunk(mut self, chunk: usize) -> Self {
        self.chunk = chunk.max(1);
        self
    }

    /// The pool rewriting up to `limit` slots a frame (at least 1). A pool whose every change
    /// fits in a frame keeps its set shown across any change ([`ScatterPool::retarget`]'s rule):
    /// the plants' pools, whose sets change as the camera moves.
    pub fn with_update_limit(mut self, limit: usize) -> Self {
        self.update_limit = limit.max(1);
        self
    }

    /// The pool rewriting, on a new set, only the slots whose instance changed, every one of them
    /// in the frame the set arrives, so the set keeps drawing throughout: for sets whose owner
    /// keeps instances in their slots (the plants', M4 Task 9), a change costs its changed slots,
    /// not every slot after the first change.
    pub fn with_sparse_updates(mut self) -> Self {
        self.sparse = true;
        self
    }

    /// The slots without a [`VisibilityRange`], if not `ranged`: for sets whose owner leaves out
    /// what lies outside the pool's range.
    pub fn with_ranges(mut self, ranged: bool) -> Self {
        self.ranged = ranged;
        self
    }

    /// Slots spawned at a time.
    pub fn chunk(&self) -> usize {
        self.chunk
    }

    /// Its slot entities, by slot.
    pub fn slots(&self) -> &[Entity] {
        &self.slots
    }

    /// Its meshes, by shape.
    pub fn meshes(&self) -> &[Handle<Mesh>] {
        &self.meshes
    }

    pub fn material(&self) -> &Handle<M> {
        &self.material
    }

    /// How far from the camera its slots draw.
    pub fn range(&self) -> ScatterRange {
        self.range
    }

    /// Updates the pool's draw range; existing slot entities are updated on the next pool tick.
    pub fn set_range(&mut self, range: ScatterRange) {
        let _ = range.visibility_range();
        if self.range != range {
            self.range = range;
            self.range_dirty = true;
        }
    }

    /// Whether every slot shows its set's instance (or is hidden past the set's end).
    pub fn settled(&self) -> bool {
        self.cursor >= self.end
    }

    /// Starts rewriting the slots to `target`: every slot that may be showing, or will, from
    /// the first that differs (the slots before it already draw the new set). A set that was
    /// drawing keeps drawing while the rest are written where no frame can show a mix of the
    /// two: one set is a prefix of the other (the slots past the shorter one only appear or
    /// hide), or every slot to rewrite fits in this frame's writes.
    fn retarget(&mut self, target: Arc<[ScatterInstance]>) {
        if self.sparse {
            // Every slot drawing an instance that differs, or that the new set no longer has.
            let n = self.shown.max(target.len());
            let drawn = |i: usize| (i < self.shown).then(|| self.target.get(i)).flatten();
            self.dirty = (0..n).filter(|&i| drawn(i) != target.get(i)).collect();
            self.end = n;
            self.cursor = n;
            self.in_place = true;
            self.target = target;
            return;
        }
        let drawing = self.settled() || self.in_place;
        let common = self
            .target
            .iter()
            .zip(target.iter())
            .take_while(|(a, b)| a == b)
            .count();
        let prefix = common > 0 && common == self.target.len().min(target.len());
        self.cursor = self.cursor.min(common);
        self.end = self.shown.max(target.len());
        let one_frame = self.end - self.cursor <= self.update_limit;
        self.in_place = drawing && (prefix || one_frame);
        self.target = target;
    }

    /// What slot `slot` should draw: its instance, or nothing (hidden).
    fn wanted(&self, slot: usize) -> Option<&ScatterInstance> {
        self.target.get(slot)
    }

    /// A slot entity's drawn parts for `instance` (a hidden placeholder for none).
    fn drawn(
        &self,
        instance: Option<&ScatterInstance>,
    ) -> (Transform, MeshTag, Mesh3d, Visibility) {
        match instance {
            Some(i) => (
                i.transform(),
                MeshTag::new(i.tag),
                Mesh3d(self.meshes[i.shape(self.meshes.len())].clone()),
                Visibility::Inherited,
            ),
            None => (
                Transform::IDENTITY,
                MeshTag::new(0),
                Mesh3d(self.meshes[0].clone()),
                Visibility::Hidden,
            ),
        }
    }

    /// Spawns one chunk of slots under `parent`, each drawing what it should if it lies in
    /// `writing` (this frame's slots), hidden otherwise.
    fn grow(&mut self, commands: &mut Commands, parent: Entity, writing: &std::ops::Range<usize>) {
        let start = self.slots.len();
        let range = self.range.visibility_range();
        for slot in start..start + self.chunk {
            let instance = writing.contains(&slot).then(|| self.wanted(slot)).flatten();
            let mut entity = commands.spawn((
                Name::new("Scatter slot"),
                ScatterSlot { slot: slot as u32 },
                self.drawn(instance),
                MeshMaterial3d(self.material.clone()),
                NotShadowCaster,
                RenderLayers::layer(TERRAIN_LAYER),
                ChildOf(parent),
            ));
            if self.ranged {
                entity.insert(range.clone());
            }
            self.slots.push(entity.id());
        }
    }

    /// Despawns every slot.
    fn release(&mut self, commands: &mut Commands) {
        for e in self.slots.drain(..) {
            commands.entity(e).despawn();
        }
        (self.cursor, self.end, self.shown) = (0, 0, 0);
        self.in_place = false;
    }
}

/// The scatter's material.
pub type ScatterMaterial = ExtendedMaterial<StandardMaterial, ScatterExtension>;

/// The scatter's look uniform (`ScatterLook` in `scatter.wesl`).
#[derive(ShaderType, Copy, Clone, Debug, PartialEq, Reflect)]
pub struct ScatterLook {
    /// `xy`: the palette texel holding the kind's colour; `z`: the shading mode
    /// (`SCATTER_MODE_*`); `w`: 1 for floating ice.
    pub texel: UVec4,
    /// Solid: `x`: the hue jitter (± radians about the grey axis); `y`: the value jitter (±
    /// share); `z`: how much a wet surface darkens (share); `w`: the wet band above the
    /// waterline (share of the instance's height). Foam: `rgb`: the foam's colour (linear);
    /// `w`: the wake's length (radii).
    pub colour: Vec4,
    /// `x`: the water's constant depth pull (m, `WATER_PULL_M`); `y`: its share of the view
    /// distance (`WATER_DEPTH_PULL`); `z`: the Earth's radius (m) for the curvature drop; `w`:
    /// foam only, the extra pull (m) that puts it in front of the water at its level.
    pub pull: Vec4,
    /// `x`: the least light (exposure applied) a surface shows, as the terrain's light ramp
    /// floors its shade, so faces turned from the sun read as soft shade, never black; `yzw`:
    /// unused.
    pub light: Vec4,
    /// Field boulders only ([`SCATTER_MODE_FIELD`], M4 Task 10; zero otherwise), their fade
    /// (`crate::boulders::field_fade`): `x` the share of each boulder's reach it fades out over
    /// (inside it); `y` the cap distance (m, along the ground; `NO_CAP_M` while the cap does not
    /// bind); `z` the cap's band (share of it, inside it); `w` unused.
    pub field: Vec4,
    /// Field boulders: the radii (m) from which a boulder is drawn out to LOD 2, 4 and 6 (`xyz`;
    /// `w` unused; `timefly_core::vegetation::place::boulders::boulder_lod_radius_m`)...
    pub reach_radius: Vec4,
    /// ...and the morph starts (m, the terrain's distance metric) of LODs 0, 2, 4 and 6: a
    /// boulder's reach is its LOD's, less its radius (`boulder_reach_m`).
    pub reach_m: Vec4,
}

impl ScatterLook {
    /// A look of zeros: a stand-in until a region's look is known.
    pub const ZERO: ScatterLook = ScatterLook {
        texel: UVec4::ZERO,
        colour: Vec4::ZERO,
        pull: Vec4::ZERO,
        light: Vec4::ZERO,
        field: Vec4::ZERO,
        reach_radius: Vec4::ZERO,
        reach_m: Vec4::ZERO,
    };
}

/// The scatter's extension of `StandardMaterial`: the terrain palette, the look, and the
/// region's terrain buffer and water textures (Task 11c fix round 5: a foam collar draws only
/// where the water does, read as the water's material reads it).
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct ScatterExtension {
    /// `palette_image()` (`Rgba8UnormSrgb`, read with `textureLoad`).
    #[texture(102, sample_type = "float", filterable = false)]
    pub palette: Handle<Image>,
    #[uniform(101)]
    pub look: ScatterLook,
    /// `TerrainScene::buffer` (its header's field layout).
    #[cfg_attr(not(feature = "webgl"), storage(100, read_only))]
    #[cfg_attr(feature = "webgl", texture(100, sample_type = "u_int"))]
    pub patches: Table,
    /// `TerrainScene::inner_water` (`Rgba32Uint`, read with `textureLoad`).
    #[texture(103, sample_type = "u_int")]
    pub inner_water: Handle<Image>,
    #[texture(104, sample_type = "u_int")]
    pub apron_water: Handle<Image>,
    /// The natural surfaces' generated textures ([`crate::textures::NATURAL_TEXTURES`]): the
    /// boulders' rock detail.
    #[texture(105, dimension = "2d_array")]
    #[sampler(106)]
    pub natural: Handle<Image>,
}

/// The region water a scatter material binds ([`ScatterExtension`]'s last three).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScatterWater {
    pub patches: Table,
    pub inner_water: Handle<Image>,
    pub apron_water: Handle<Image>,
}

impl ScatterWater {
    /// Stand-ins while no region's water is ready: dry 2 × 2 water textures (a `u_int` binding
    /// can't take the default image, which is a float one) and an empty terrain buffer (the
    /// default handle when there are no shader buffers: headless apps).
    pub fn placeholder(
        images: &mut Assets<Image>,
        buffers: Option<&mut Assets<ShaderBuffer>>,
    ) -> Self {
        use crate::terrain::material::{TerrainParams, terrain_buffer_bytes, water_image};
        use bevy::asset::RenderAssetUsages;
        use bevy::render::render_resource::BufferUsages;
        use timefly_core::region::grid::Field;
        let dry = Field::dry(2, 1.0, vec![0.0; 4], vec![[0; 4]; 4]);
        let mut buffer = ShaderBuffer::new(
            terrain_buffer_bytes(&TerrainParams::default(), &[], 1),
            RenderAssetUsages::default(),
        );
        buffer.buffer_usage = BufferUsages::STORAGE | BufferUsages::COPY_DST;
        ScatterWater {
            patches: buffers.map(|b| table(&b.add(buffer))).unwrap_or_default(),
            inner_water: images.add(water_image(&dry)),
            apron_water: images.add(water_image(&dry)),
        }
    }

    /// The region water of the terrain scene's buffer and textures.
    pub fn of(
        patches: &Handle<ShaderBuffer>,
        inner_water: &Handle<Image>,
        apron_water: &Handle<Image>,
    ) -> Self {
        ScatterWater {
            patches: table(patches),
            inner_water: inner_water.clone(),
            apron_water: apron_water.clone(),
        }
    }

    /// Binds this water to `extension`.
    pub fn bind(&self, extension: &mut ScatterExtension) {
        extension.patches = self.patches.clone();
        extension.inner_water = self.inner_water.clone();
        extension.apron_water = self.apron_water.clone();
    }
}

impl MaterialExtension for ScatterExtension {
    fn vertex_shader() -> ShaderRef {
        SCATTER_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        SCATTER_SHADER.into()
    }
    // Small and many: no shadows cast and no prepass (the region camera's prepass is the
    // plants' alone, M4 Task 13c), so the scatter draws in the main opaque pass only, where its
    // vertex stage's camera is the view.
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

/// A scatter material over `palette` with `look`, binding `water` (shared with the pipeline
/// warm-up, `crate::warmup`, so its pipeline keys match).
pub fn scatter_material(
    palette: &Handle<Image>,
    look: ScatterLook,
    water: &ScatterWater,
) -> ScatterMaterial {
    ScatterMaterial {
        base: StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 0.9,
            reflectance: 0.3,
            ..default()
        },
        extension: ScatterExtension {
            palette: palette.clone(),
            look,
            patches: water.patches.clone(),
            inner_water: water.inner_water.clone(),
            apron_water: water.apron_water.clone(),
            natural: crate::textures::NATURAL_TEXTURES,
        },
    }
}

pub struct ScatterPlugin;

impl Plugin for ScatterPlugin {
    #[tracing::instrument(name = "ScatterPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        let shader = Shader::from_wesl(
            include_str!("../assets/shaders/scatter.wesl"),
            "embedded://timefly/scatter.wesl",
        );
        let mut shaders = app.world_mut().resource_mut::<Assets<Shader>>();
        crate::scene::add_daylight_shader(&mut shaders);
        let _ = shaders.insert(SCATTER_SHADER.id(), shader);
        crate::textures::add_natural_textures(app);
        app.add_plugins(MaterialPlugin::<ScatterMaterial>::default());
        add_scatter_systems(app);
    }
}

/// The systems without the render plugin and shader, for headless tests: the anchors' placing
/// (every set's, whatever its material) and the [`ScatterMaterial`] pools' steps.
pub fn add_scatter_systems(app: &mut App) {
    add_render_origin(app);
    app.add_systems(PostUpdate, place_scatter_sets.in_set(RenderOriginSystems));
    add_scatter_pool_systems::<ScatterMaterial>(app);
}

/// Steps the pools of material `M` ([`update_scatter_pools`]): once per material, by the
/// plugin that owns it. The rewrite runs before transform propagation, so a slot written (or
/// spawned: the commands apply at the sync point before it) in the frame its set shows is drawn
/// at its new place, and before visibility propagation, so the set's hidden state applies that
/// frame too.
pub fn add_scatter_pool_systems<M: Material>(app: &mut App) {
    app.init_resource::<ScatterPoolStats<M>>().add_systems(
        PostUpdate,
        update_scatter_pools::<M>
            .before(TransformSystems::Propagate)
            .before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate),
    );
}

/// What the last frame's [`update_scatter_pools`] of material `M` did: the slots it visited to
/// write (spawned or rewritten), the slots whose drawn parts it changed, and how long it took.
#[derive(Resource, Debug)]
pub struct ScatterPoolStats<M: Material> {
    pub slots_visited: usize,
    pub slots_changed: usize,
    pub ms: f64,
    _material: std::marker::PhantomData<fn() -> M>,
}

impl<M: Material> Default for ScatterPoolStats<M> {
    fn default() -> Self {
        ScatterPoolStats {
            slots_visited: 0,
            slots_changed: 0,
            ms: 0.0,
            _material: std::marker::PhantomData,
        }
    }
}

/// Places each set's entity at its anchor in render space (only when that changes): every
/// set's, whatever its pool's material (only set entities carry an anchor).
fn place_scatter_sets(
    origin: Res<RenderOrigin>,
    mut sets: Query<(&ScatterAnchor, &mut Transform)>,
) {
    for (anchor, mut transform) in &mut sets {
        let at = origin.to_render(anchor.local_m);
        if transform.translation != at {
            transform.translation = at;
        }
    }
}

/// Each pool's step toward its set (the pools of material `M`): retargets on a new set,
/// rewrites up to [`SCATTER_UPDATE_PER_FRAME`] slots (spawning chunks as they are reached), and
/// hides the set's entity until it has settled. An empty set despawns the slots at once.
pub fn update_scatter_pools<M: Material>(
    mut commands: Commands,
    mut pools: Query<
        (Entity, &ScatterSet, &mut ScatterPool<M>, &mut Visibility),
        Without<ScatterSlot>,
    >,
    mut slots: Query<
        (&mut Transform, &mut MeshTag, &mut Mesh3d, &mut Visibility),
        With<ScatterSlot>,
    >,
    mut ranges: Query<&mut VisibilityRange, With<ScatterSlot>>,
    mut stats: ResMut<ScatterPoolStats<M>>,
) {
    let start = bevy::platform::time::Instant::now();
    let (mut visited, mut changed) = (0usize, 0usize);
    for (entity, set, mut pool, mut visibility) in &mut pools {
        if !Arc::ptr_eq(&set.instances, &pool.target) {
            pool.retarget(set.instances.clone());
            trace!(kind = ?set.kind, instances = set.instances.len(), "scatter set replaced");
        }
        if pool.target.is_empty() && !pool.slots.is_empty() {
            trace!(kind = ?set.kind, slots = pool.slots.len(), "scatter pool released");
            pool.release(&mut commands);
        }
        if std::mem::take(&mut pool.range_dirty) {
            let bevy_range = pool.range.visibility_range();
            for &slot_entity in &pool.slots {
                if let Ok(mut crange) = ranges.get_mut(slot_entity) {
                    crange.set_if_neq(bevy_range.clone());
                }
            }
        }
        if pool.sparse {
            let dirty = std::mem::take(&mut pool.dirty);
            let existing = pool.slots.len();
            if pool.target.len() > existing {
                let writing = existing..pool.target.len();
                while pool.slots.len() < pool.target.len() {
                    pool.grow(&mut commands, entity, &writing);
                }
                visited += writing.len();
                changed += writing.len();
            }
            for &slot in dirty.iter().filter(|&&i| i < existing) {
                visited += 1;
                let (t, tag, mesh, vis) = pool.drawn(pool.wanted(slot));
                if let Ok((mut ct, mut ctag, mut cmesh, mut cvis)) = slots.get_mut(pool.slots[slot])
                {
                    let a = ct.set_if_neq(t);
                    let b = ctag.set_if_neq(tag);
                    let c = cmesh.set_if_neq(mesh);
                    let d = cvis.set_if_neq(vis);
                    changed += usize::from(a || b || c || d);
                }
            }
            pool.shown = pool.target.len();
            pool.in_place = false;
            visibility.set_if_neq(Visibility::Inherited);
            continue;
        }
        let writing = pool.cursor..(pool.cursor + pool.update_limit).min(pool.end);
        // Slots past the target's end only need hiding, and those were shown, so they exist.
        let needed = writing.end.min(pool.target.len());
        let existing = pool.slots.len();
        while pool.slots.len() < needed {
            pool.grow(&mut commands, entity, &writing);
        }
        if pool.slots.len() > existing {
            trace!(kind = ?set.kind, from = existing, to = pool.slots.len(), "scatter pool grown");
        }
        visited += writing.len();
        changed += pool.slots.len().saturating_sub(existing).min(writing.len());
        for slot in writing.start..writing.end.min(existing) {
            let (t, tag, mesh, vis) = pool.drawn(pool.wanted(slot));
            if let Ok((mut ct, mut ctag, mut cmesh, mut cvis)) = slots.get_mut(pool.slots[slot]) {
                let a = ct.set_if_neq(t);
                let b = ctag.set_if_neq(tag);
                let c = cmesh.set_if_neq(mesh);
                let d = cvis.set_if_neq(vis);
                changed += usize::from(a || b || c || d);
            }
        }
        pool.shown = pool.shown.max(needed);
        pool.cursor = writing.end;
        if pool.settled() {
            pool.shown = pool.target.len();
            pool.in_place = false;
        }
        visibility.set_if_neq(if pool.settled() || pool.in_place {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    stats.slots_visited = visited;
    stats.slots_changed = changed;
    stats.ms = start.elapsed().as_secs_f64() * 1e3;
}

#[cfg(test)]
mod tests {
    use bevy::asset::AssetPlugin;

    use super::*;

    fn instances(n: usize, salt: u32) -> Arc<[ScatterInstance]> {
        (0..n)
            .map(|i| {
                let i = i as u32;
                ScatterInstance {
                    translation: Vec3::new(i as f32, salt as f32, -(i as f32)),
                    scale: 1.0 + (i % 7) as f32 * 0.25,
                    yaw: (i % 13) as f32 * 0.4,
                    tag: ScatterInstance::tag_of(
                        (i % 5) as f32 / 4.0,
                        i.wrapping_mul(2_654_435_761) ^ salt,
                    ),
                }
            })
            .collect()
    }

    fn scatter_app() -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<Image>()
            .init_asset::<ScatterMaterial>();
        add_scatter_systems(&mut app);
        let world = app.world_mut();
        let meshes: Vec<_> = (0..4)
            .map(|_| world.resource_mut::<Assets<Mesh>>().add(Cuboid::default()))
            .collect();
        let material = world
            .resource_mut::<Assets<ScatterMaterial>>()
            .add(scatter_material(
                &Handle::default(),
                test_look(),
                &ScatterWater::default(),
            ));
        let set = world
            .spawn((
                ScatterSet::empty(ScatterKind::Boulders),
                ScatterPool::new(meshes, material, ScatterRange::Abrupt(6_000.0)),
            ))
            .id();
        (app, set)
    }

    fn test_look() -> ScatterLook {
        ScatterLook::ZERO
    }

    fn show(app: &mut App, set: Entity, instances: &Arc<[ScatterInstance]>) {
        app.world_mut().entity_mut(set).insert(ScatterSet {
            kind: ScatterKind::Boulders,
            instances: instances.clone(),
        });
    }

    /// Updates until the pool has settled (at most `frames`), returning the frames it took.
    fn settle(app: &mut App, set: Entity, frames: usize) -> usize {
        for frame in 1..=frames {
            app.update();
            if app.world().get::<ScatterPool>(set).unwrap().settled() {
                return frame;
            }
        }
        panic!("not settled within {frames} frames");
    }

    /// Every slot entity of the pool with its slot, transform, tag, mesh and visibility.
    fn slot_states(app: &mut App) -> Vec<(u32, Transform, u32, Handle<Mesh>, Visibility)> {
        let world = app.world_mut();
        let mut q = world.query::<(&ScatterSlot, &Transform, &MeshTag, &Mesh3d, &Visibility)>();
        let mut v: Vec<_> = q
            .iter(world)
            .map(|(s, t, tag, m, vis)| (s.slot, *t, tag.value, m.0.clone(), *vis))
            .collect();
        v.sort_by_key(|s| s.0);
        v
    }

    /// The slots draw exactly `want`, in order, with the rest hidden.
    fn assert_draws(app: &mut App, set: Entity, want: &Arc<[ScatterInstance]>) {
        let meshes = app
            .world()
            .get::<ScatterPool>(set)
            .unwrap()
            .meshes()
            .to_vec();
        for (slot, transform, tag, mesh, vis) in slot_states(app) {
            match want.get(slot as usize) {
                Some(i) => {
                    assert_eq!(vis, Visibility::Inherited, "slot {slot}");
                    assert_eq!(transform, i.transform(), "slot {slot}");
                    assert_eq!(tag, i.tag, "slot {slot}");
                    assert_eq!(mesh, meshes[i.shape(meshes.len())], "slot {slot}");
                }
                None => assert_eq!(vis, Visibility::Hidden, "slot {slot}"),
            }
        }
        assert_eq!(
            *app.world().get::<Visibility>(set).unwrap(),
            Visibility::Inherited,
            "a settled set shows"
        );
    }

    #[test]
    fn a_scatter_set_reuses_its_pool() {
        let (mut app, set) = scatter_app();
        let (a, b, c) = (
            instances(3_000, 1),
            instances(1_000, 2),
            instances(3_000, 3),
        );
        show(&mut app, set, &a);
        settle(&mut app, set, 8);
        let pool: Vec<Entity> = app
            .world()
            .get::<ScatterPool>(set)
            .unwrap()
            .slots()
            .to_vec();
        assert_eq!(
            pool.len(),
            3_072,
            "3,000 instances in whole chunks of 1,024"
        );
        assert_draws(&mut app, set, &a);
        // Fewer: the same entities, the rest hidden.
        show(&mut app, set, &b);
        settle(&mut app, set, 8);
        assert_eq!(
            app.world().get::<ScatterPool>(set).unwrap().slots(),
            &pool[..]
        );
        assert_draws(&mut app, set, &b);
        let hidden = slot_states(&mut app)
            .iter()
            .filter(|s| s.4 == Visibility::Hidden)
            .count();
        assert_eq!(hidden, 2_072);
        // More again: still the one pool.
        show(&mut app, set, &c);
        settle(&mut app, set, 8);
        assert_eq!(
            app.world().get::<ScatterPool>(set).unwrap().slots(),
            &pool[..]
        );
        assert_draws(&mut app, set, &c);
        let world = app.world_mut();
        assert_eq!(world.query::<&ScatterSlot>().iter(world).count(), 3_072);
        // Every slot is a child of the set's entity, on the region's layer, out to the range.
        for &e in &pool {
            let entity = app.world().entity(e);
            assert_eq!(entity.get::<ChildOf>().unwrap().parent(), set);
            assert_eq!(
                *entity.get::<RenderLayers>().unwrap(),
                RenderLayers::layer(TERRAIN_LAYER)
            );
            let range = entity.get::<VisibilityRange>().unwrap();
            assert!(range.is_abrupt(), "no dithered pipeline");
            assert!(range.is_visible_at_all(5_999.0) && range.is_culled(6_001.0));
            assert!(entity.contains::<NotShadowCaster>());
        }
        // An empty set releases the pool.
        show(&mut app, set, &Arc::from([]));
        app.update();
        app.update();
        assert!(
            app.world()
                .get::<ScatterPool>(set)
                .unwrap()
                .slots()
                .is_empty()
        );
        for e in pool {
            assert!(app.world().get_entity(e).is_err());
        }
    }

    #[test]
    fn scatter_entities_share_one_mesh_and_material_per_shape() {
        let (mut app, set) = scatter_app();
        let a = instances(2_500, 7);
        show(&mut app, set, &a);
        settle(&mut app, set, 8);
        let pool = app.world().get::<ScatterPool>(set).unwrap();
        let (meshes, material) = (pool.meshes().to_vec(), pool.material().clone());
        let world = app.world_mut();
        let mut q = world
            .query_filtered::<(&Mesh3d, &MeshMaterial3d<ScatterMaterial>), With<ScatterSlot>>();
        let mut used = std::collections::HashSet::new();
        for (mesh, mat) in q.iter(world) {
            assert_eq!(mat.0, material, "one material for the kind");
            assert!(meshes.contains(&mesh.0), "one of the kind's meshes");
            used.insert(mesh.0.id());
        }
        // Each shape is drawn, by the same mesh asset everywhere: four batches.
        assert_eq!(used.len(), 4);
        assert_eq!(world.resource::<Assets<Mesh>>().len(), 4);
        assert_eq!(world.resource::<Assets<ScatterMaterial>>().len(), 1);
    }

    /// Slots written each frame: the slot entities whose drawn state changed since the last
    /// frame (spawned ones included).
    #[derive(Resource, Default)]
    struct Writes(Vec<usize>);

    /// A slot whose drawn state changed.
    type Written = (
        With<ScatterSlot>,
        Or<(
            Changed<Transform>,
            Changed<MeshTag>,
            Changed<Mesh3d>,
            Changed<Visibility>,
        )>,
    );

    fn count_writes(mut writes: ResMut<Writes>, q: Query<(), Written>) {
        writes.0.push(q.iter().count());
    }

    #[test]
    fn updates_are_spread_over_frames() {
        let (mut app, set) = scatter_app();
        app.init_resource::<Writes>()
            .add_systems(Last, count_writes);
        let a = instances(16_384, 11);
        show(&mut app, set, &a);
        let frames = settle(&mut app, set, 8);
        assert_eq!(frames, 8);
        assert_draws(&mut app, set, &a);
        let writes = app.world_mut().resource_mut::<Writes>().0.split_off(0);
        assert!(
            writes.iter().all(|&n| n <= SCATTER_UPDATE_PER_FRAME),
            "{writes:?}"
        );
        assert_eq!(writes.iter().sum::<usize>(), 16_384);
        // While it settles, the set is hidden: never a mix of two sets.
        let b = instances(16_384, 12);
        show(&mut app, set, &b);
        for _ in 0..7 {
            app.update();
            assert_eq!(
                *app.world().get::<Visibility>(set).unwrap(),
                Visibility::Hidden
            );
        }
        app.update();
        assert_draws(&mut app, set, &b);
        let writes = app.world_mut().resource_mut::<Writes>().0.split_off(0);
        assert!(
            writes.iter().all(|&n| n <= SCATTER_UPDATE_PER_FRAME),
            "{writes:?}"
        );
    }

    /// Every slot drawn in the frame the set shows has its instance's world transform: the
    /// rewrite runs before transform propagation (and its spawns are applied before it), so no
    /// slot shows a stale `GlobalTransform` (the old set's place, or the origin for a new slot).
    #[test]
    fn a_shown_set_is_propagated_in_the_frame_it_shows() {
        let (mut app, set) = scatter_app();
        app.add_plugins(bevy::transform::TransformPlugin);
        let check = |app: &mut App, want: &Arc<[ScatterInstance]>| {
            let world = app.world_mut();
            let mut q = world.query::<(&ScatterSlot, &GlobalTransform, &Visibility)>();
            let mut shown = 0;
            for (slot, global, vis) in q.iter(world) {
                if *vis == Visibility::Hidden {
                    continue;
                }
                let want = GlobalTransform::from(want[slot.slot as usize].transform());
                assert!(
                    global.affine().abs_diff_eq(want.affine(), 1e-4),
                    "slot {}: {global:?}, want {want:?}",
                    slot.slot
                );
                shown += 1;
            }
            assert_eq!(shown, want.len());
        };
        // Fresh slots (the last chunk spawns in the frame the set shows), then a replace.
        for (n, salt) in [(3_000, 21), (2_500, 22)] {
            let want = instances(n, salt);
            show(&mut app, set, &want);
            settle(&mut app, set, 8);
            assert_eq!(
                *app.world().get::<Visibility>(set).unwrap(),
                Visibility::Inherited
            );
            check(&mut app, &want);
        }
    }

    /// The pool works for any material: a `StandardMaterial` pool, stepped by its own system
    /// beside the scatter material's, reuses its slots across sets and releases them when its
    /// set empties, its slots drawing with its material and its dithered range.
    #[test]
    fn a_generic_pool_reuses_slots_for_any_material() {
        let (mut app, boulders) = scatter_app();
        app.init_asset::<StandardMaterial>();
        add_scatter_pool_systems::<StandardMaterial>(&mut app);
        let range = ScatterRange::Dithered {
            start_m: 0.0,
            end_m: 150.0,
            margin_m: 20.0,
        };
        let world = app.world_mut();
        let meshes: Vec<_> = (0..3)
            .map(|_| world.resource_mut::<Assets<Mesh>>().add(Sphere::default()))
            .collect();
        let material = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        let set = world
            .spawn((
                ScatterSet::empty(ScatterKind::Plants),
                ScatterPool::new(meshes.clone(), material.clone(), range),
            ))
            .id();
        let show_plants = |app: &mut App, instances: &Arc<[ScatterInstance]>| {
            app.world_mut().entity_mut(set).insert(ScatterSet {
                kind: ScatterKind::Plants,
                instances: instances.clone(),
            });
        };
        let settle_plants = |app: &mut App| {
            for _ in 0..8 {
                app.update();
                if app
                    .world()
                    .get::<ScatterPool<StandardMaterial>>(set)
                    .unwrap()
                    .settled()
                {
                    return;
                }
            }
            panic!("not settled");
        };
        let (a, b) = (instances(3_000, 31), instances(1_000, 32));
        show_plants(&mut app, &a);
        // The boulders' pool, stepped by the scatter material's system, draws its own set.
        show(&mut app, boulders, &instances(500, 33));
        settle_plants(&mut app);
        let pool = app
            .world()
            .get::<ScatterPool<StandardMaterial>>(set)
            .unwrap();
        assert_eq!(pool.range(), range);
        let slots = pool.slots().to_vec();
        assert_eq!(slots.len(), 3_072, "whole chunks of 1,024");
        let boulder_slots = app
            .world()
            .get::<ScatterPool>(boulders)
            .unwrap()
            .slots()
            .len();
        assert_eq!(boulder_slots, 1_024);
        let check = |app: &mut App, want: &Arc<[ScatterInstance]>| {
            for (i, &e) in slots.iter().enumerate() {
                let entity = app.world().entity(e);
                assert_eq!(entity.get::<ChildOf>().unwrap().parent(), set);
                assert_eq!(
                    entity.get::<MeshMaterial3d<StandardMaterial>>().unwrap().0,
                    material
                );
                assert!(!entity.contains::<MeshMaterial3d<ScatterMaterial>>());
                assert!(*entity.get::<VisibilityRange>().unwrap() == range.visibility_range());
                let vis = *entity.get::<Visibility>().unwrap();
                match want.get(i) {
                    Some(instance) => {
                        assert_eq!(vis, Visibility::Inherited, "slot {i}");
                        assert_eq!(*entity.get::<Transform>().unwrap(), instance.transform());
                        assert_eq!(entity.get::<MeshTag>().unwrap().value, instance.tag);
                        assert_eq!(
                            entity.get::<Mesh3d>().unwrap().0,
                            meshes[instance.shape(meshes.len())]
                        );
                    }
                    None => assert_eq!(vis, Visibility::Hidden, "slot {i}"),
                }
            }
        };
        check(&mut app, &a);
        // Fewer: the same slot entities, the rest hidden.
        show_plants(&mut app, &b);
        settle_plants(&mut app);
        assert_eq!(
            app.world()
                .get::<ScatterPool<StandardMaterial>>(set)
                .unwrap()
                .slots(),
            &slots[..]
        );
        check(&mut app, &b);
        // An empty set releases them; the boulders' pool is untouched.
        show_plants(&mut app, &Arc::from([]));
        app.update();
        app.update();
        let pool = app
            .world()
            .get::<ScatterPool<StandardMaterial>>(set)
            .unwrap();
        assert!(pool.slots().is_empty());
        for e in slots {
            assert!(app.world().get_entity(e).is_err());
        }
        assert_eq!(
            app.world()
                .get::<ScatterPool>(boulders)
                .unwrap()
                .slots()
                .len(),
            1_024
        );
    }

    /// A dithered range sets Bevy's margins centred on its start and end (no fade in from the
    /// camera), so neighbouring LODs share one crossfade band; an abrupt one is Bevy's abrupt
    /// range, as before.
    #[test]
    fn dithered_ranges_set_bevy_margins() {
        let full = ScatterRange::Dithered {
            start_m: 0.0,
            end_m: 150.0,
            margin_m: 20.0,
        };
        let low = ScatterRange::Dithered {
            start_m: 150.0,
            end_m: 1_200.0,
            margin_m: 20.0,
        };
        let (f, l) = (full.visibility_range(), low.visibility_range());
        assert_eq!(f.start_margin, 0.0..0.0);
        assert_eq!(f.end_margin, 140.0..160.0);
        assert_eq!(l.start_margin, 140.0..160.0);
        assert_eq!(l.end_margin, 1_190.0..1_210.0);
        assert_eq!(f.end_margin, l.start_margin, "one crossfade band");
        assert!(!f.is_abrupt() && !l.is_abrupt(), "the dithered pipeline");
        assert!(!f.use_aabb && !l.use_aabb);
        // Drawn from the camera; gone past the far margin.
        assert!(f.is_visible_at_all(0.0) && f.is_culled(160.0));
        assert!(l.is_culled(139.9) && l.is_visible_at_all(1_209.0));
        // A start band reaching behind the camera would be cut at 0 and no longer the band the
        // nearer LOD's end shares (Task 7 review): refused, as are a start band and an end band
        // that overlap.
        let near = ScatterRange::Dithered {
            start_m: 4.0,
            end_m: 35.0,
            margin_m: 10.0,
        };
        assert!(std::panic::catch_unwind(|| near.visibility_range()).is_err());
        let overlapping = ScatterRange::Dithered {
            start_m: 30.0,
            end_m: 35.0,
            margin_m: 10.0,
        };
        assert!(std::panic::catch_unwind(|| overlapping.visibility_range()).is_err());
        // At the limits they hold: a start band ending where the end band begins, and one
        // starting at the camera.
        let tight = ScatterRange::Dithered {
            start_m: 5.0,
            end_m: 15.0,
            margin_m: 10.0,
        }
        .visibility_range();
        assert_eq!(
            (tight.start_margin, tight.end_margin),
            (0.0..10.0, 10.0..20.0)
        );
        // Abrupt is Bevy's abrupt range from the camera.
        assert!(
            ScatterRange::Abrupt(400.0).visibility_range() == VisibilityRange::abrupt(0.0, 400.0)
        );
        // No margin, or one lost to rounding, would silently drop the dither.
        let no_margin = ScatterRange::Dithered {
            start_m: 0.0,
            end_m: 100.0,
            margin_m: 0.0,
        };
        assert!(std::panic::catch_unwind(|| no_margin.visibility_range()).is_err());
        let rounded = ScatterRange::Dithered {
            start_m: 0.0,
            end_m: 1.0e12,
            margin_m: 1.0,
        };
        assert!(std::panic::catch_unwind(|| rounded.visibility_range()).is_err());
        // A pool's slots carry it.
        let (mut app, _) = scatter_app();
        let world = app.world_mut();
        let mesh = world.resource_mut::<Assets<Mesh>>().add(Cuboid::default());
        let material = world
            .resource_mut::<Assets<ScatterMaterial>>()
            .add(scatter_material(
                &Handle::default(),
                test_look(),
                &ScatterWater::default(),
            ));
        let set = world
            .spawn((
                ScatterSet::empty(ScatterKind::Boulders),
                ScatterPool::new(vec![mesh], material, low),
            ))
            .id();
        show(&mut app, set, &instances(10, 41));
        settle(&mut app, set, 2);
        let pool = app.world().get::<ScatterPool>(set).unwrap();
        for &e in pool.slots() {
            assert!(*app.world().get::<VisibilityRange>(e).unwrap() == l);
        }
    }

    /// A pool may grow in smaller chunks (a plant tile holds tens of plants, not thousands):
    /// 100 instances in chunks of 64 take two, and the default stays 1,024.
    #[test]
    fn a_pool_grows_in_its_own_chunks() {
        let (mut app, _) = scatter_app();
        let world = app.world_mut();
        let mesh = world.resource_mut::<Assets<Mesh>>().add(Cuboid::default());
        let material = world
            .resource_mut::<Assets<ScatterMaterial>>()
            .add(scatter_material(
                &Handle::default(),
                test_look(),
                &ScatterWater::default(),
            ));
        let pool = ScatterPool::new(vec![mesh], material, ScatterRange::Abrupt(100.0));
        assert_eq!(pool.chunk(), SCATTER_POOL_CHUNK);
        let set = world
            .spawn((
                ScatterSet::empty(ScatterKind::Boulders),
                pool.with_chunk(64),
            ))
            .id();
        let want = instances(100, 7);
        show(&mut app, set, &want);
        settle(&mut app, set, 2);
        assert_eq!(
            app.world().get::<ScatterPool>(set).unwrap().slots().len(),
            128
        );
        assert_draws(&mut app, set, &want);
    }

    /// A set that grows or shrinks as a prefix of the one drawn (the plants' distance thinning,
    /// M4 Task 9 fix round 1) keeps drawing while its new slots are written: the instances it
    /// shares with the old set never leave the screen, even when the change takes frames.
    #[test]
    fn a_prefix_change_keeps_the_set_shown() {
        let (mut app, set) = scatter_app();
        let all = instances(6_000, 9);
        let first: Arc<[ScatterInstance]> = all[..3_000].into();
        show(&mut app, set, &first);
        settle(&mut app, set, 4);
        let visible = |app: &App| *app.world().get::<Visibility>(set).unwrap();
        // Grow by 3,000 (two frames of writes): shown every frame.
        show(&mut app, set, &all);
        let mut frames = 0;
        loop {
            app.update();
            frames += 1;
            assert_eq!(visible(&app), Visibility::Inherited, "frame {frames}");
            if app.world().get::<ScatterPool>(set).unwrap().settled() {
                break;
            }
        }
        assert!(frames >= 2, "the growth took {frames} frames");
        assert_draws(&mut app, set, &all);
        // Shrink to a prefix: shown throughout, the rest hidden.
        let few: Arc<[ScatterInstance]> = all[..100].into();
        show(&mut app, set, &few);
        settle(&mut app, set, 4);
        assert_eq!(visible(&app), Visibility::Inherited);
        assert_draws(&mut app, set, &few);
        // A set that is no prefix is still hidden until written.
        show(&mut app, set, &instances(3_000, 10));
        app.update();
        assert_eq!(visible(&app), Visibility::Hidden);
    }

    /// A pool that writes every changed slot in one frame (the plants', `with_update_limit`)
    /// keeps its set shown across any change, not only a prefix one: there is never a frame
    /// with a mix of the old and new sets. Only the slots from the first difference on are
    /// rewritten.
    #[test]
    fn a_change_written_in_one_frame_keeps_the_set_shown() {
        let (mut app, set) = scatter_app();
        let mut pool = app.world_mut().get_mut::<ScatterPool>(set).unwrap();
        *pool = std::mem::replace(
            &mut *pool,
            ScatterPool::new(
                vec![Handle::default()],
                Handle::default(),
                ScatterRange::Abrupt(1.0),
            ),
        )
        .with_update_limit(1 << 20);
        let all = instances(6_000, 11);
        show(&mut app, set, &all);
        settle(&mut app, set, 2);
        // Drop instances in the middle: every later slot shifts.
        let mut fewer: Vec<ScatterInstance> = all[..2_000].to_vec();
        fewer.extend_from_slice(&all[2_500..]);
        let fewer: Arc<[ScatterInstance]> = fewer.into();
        show(&mut app, set, &fewer);
        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(set).unwrap(),
            Visibility::Inherited
        );
        assert!(app.world().get::<ScatterPool>(set).unwrap().settled());
        assert_draws(&mut app, set, &fewer);
    }

    /// A sparse pool rewrites only the slots whose instance changed, in the frame the set
    /// arrives, and keeps drawing: a swap-remove (one instance's slot takes the last one's) and an
    /// append touch three slots of 6,000.
    #[test]
    fn a_sparse_pool_rewrites_only_changed_slots() {
        let (mut app, set) = scatter_app();
        let mut pool = app.world_mut().get_mut::<ScatterPool>(set).unwrap();
        *pool = std::mem::replace(
            &mut *pool,
            ScatterPool::new(
                vec![Handle::default()],
                Handle::default(),
                ScatterRange::Abrupt(1.0),
            ),
        )
        .with_sparse_updates();
        let all = instances(6_001, 12);
        let first: Arc<[ScatterInstance]> = all[..6_000].into();
        show(&mut app, set, &first);
        app.update();
        assert_draws(&mut app, set, &first);
        // Instance 10 leaves (the last takes its slot), and instance 6,000 enters.
        let mut next = first.to_vec();
        next.swap_remove(10);
        next.push(all[6_000]);
        let next: Arc<[ScatterInstance]> = next.into();
        show(&mut app, set, &next);
        app.update();
        let stats = app.world().resource::<ScatterPoolStats<ScatterMaterial>>();
        assert_eq!(stats.slots_visited, 2, "slot 10 and slot 5,999");
        assert_eq!(
            *app.world().get::<Visibility>(set).unwrap(),
            Visibility::Inherited
        );
        assert_draws(&mut app, set, &next);
        // Shrinking hides the slots past the end; growing past the slots spawns.
        let few: Arc<[ScatterInstance]> = next[..100].into();
        show(&mut app, set, &few);
        app.update();
        assert_eq!(
            app.world()
                .resource::<ScatterPoolStats<ScatterMaterial>>()
                .slots_visited,
            5_900
        );
        assert_draws(&mut app, set, &few);
    }

    #[test]
    fn wetness_round_trips_through_the_tag() {
        for k in 0..=1_000 {
            let wet = k as f32 / 1_000.0;
            for seed in [0u32, 1, 0x00AB_CDEF, 0xFFFF_FFFF, 0x1234_5678] {
                let i = ScatterInstance {
                    translation: Vec3::ZERO,
                    scale: 1.0,
                    yaw: 0.0,
                    tag: ScatterInstance::tag_of(wet, seed),
                };
                assert!(
                    (i.wet() - wet).abs() <= 0.5 / 255.0 + 1e-6,
                    "{wet}: {}",
                    i.wet()
                );
                assert_eq!(i.seed(), seed & 0xFF_FFFF);
                assert_eq!(i.tag >> 24, (wet * 255.0).round() as u32);
            }
        }
        // Outside [0, 1] it clamps; the ends are exact.
        let tag = |w: f32| ScatterInstance::tag_of(w, 5);
        assert_eq!(tag(-0.5), tag(0.0));
        assert_eq!(tag(1.5), tag(1.0));
        assert_eq!(tag(f32::NAN), tag(0.0));
        assert_eq!(tag(1.0), 0xFF00_0005);
        assert_eq!(tag(0.0), 5);
        // The shader reads it the same way.
        // (A field boulder's top byte is its biome and era instead: never wet.)
        // Ice uses an exact half-height waterline in both shader stages.
        assert_eq!(
            SCATTER_WESL
                .matches("let wet = select(select(f32(tag >> 24u) / 255.0, 0.0, field), 0.5, look.texel.w == 1u);")
                .count(),
            2
        );
        assert!(SCATTER_WESL.contains("let seed = tag & 0xFFFFFFu;"));
    }

    const SCATTER_WESL: &str = include_str!("../assets/shaders/scatter.wesl");

    #[test]
    fn scatter_look_matches_its_wesl_mirror() {
        use crate::art::wesl_struct_fields;
        let names: Vec<String> = wesl_struct_fields(SCATTER_WESL, "ScatterLook")
            .into_iter()
            .map(|(n, _)| n)
            .collect();
        assert_eq!(
            names,
            [
                "texel",
                "colour",
                "pull",
                "light",
                "field",
                "reach_radius",
                "reach_m"
            ]
        );
        // The shade floor applies after the lighting, to the jittered and wet-darkened colour.
        assert!(SCATTER_WESL.contains(
            "color = vec4<f32>(max(color.rgb, albedo * look.light.x * daylight_share()), color.a);"
        ));
    }

    #[test]
    fn set_range_updates_existing_and_new_slot_visibility_ranges() {
        let (mut app, pool_entity) = scatter_app();
        let initial = ScatterRange::Dithered {
            start_m: 0.0,
            end_m: 150.0,
            margin_m: 30.0,
        };
        app.world_mut()
            .get_mut::<ScatterPool<ScatterMaterial>>(pool_entity)
            .unwrap()
            .set_range(initial);
        show(&mut app, pool_entity, &instances(2, 1));
        app.update();
        let next = ScatterRange::Dithered {
            start_m: 0.0,
            end_m: 75.0,
            margin_m: 15.0,
        };
        app.world_mut()
            .get_mut::<ScatterPool<ScatterMaterial>>(pool_entity)
            .unwrap()
            .set_range(next);
        app.update();
        for &slot in app
            .world()
            .get::<ScatterPool<ScatterMaterial>>(pool_entity)
            .unwrap()
            .slots()
        {
            assert!(*app.world().get::<VisibilityRange>(slot).unwrap() == next.visibility_range());
        }
    }
}

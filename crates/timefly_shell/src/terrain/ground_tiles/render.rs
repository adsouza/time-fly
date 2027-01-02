//! Draws the ground's tiles into their pages, in the render world.

use bevy::ecs::system::{StaticSystemParam, SystemParamItem};
use bevy::prelude::*;
use bevy::render::render_resource::binding_types::{uniform_buffer, uniform_buffer_sized};
use bevy::render::render_resource::*;
use bevy::render::{
    Extract, ExtractSchedule, Render, RenderApp, RenderStartup, RenderSystems,
    diagnostic::RecordDiagnostics,
    globals::{GlobalsBuffer, GlobalsUniform},
    material_bind_groups::FallbackBuffer,
    render_asset::RenderAssets,
    renderer::{RenderContext, RenderDevice, RenderGraph, RenderGraphSystems, RenderQueue},
    storage::GpuShaderBuffer,
    texture::GpuImage,
};

#[cfg(not(feature = "webgl"))]
use super::SAVED_TABLE;
use super::pages::{Job, MOST_JOBS, Pages, tile_pace};
#[cfg(test)]
use super::pages::{MOST_BUDGETS, Pace};
use super::select::{Detail, PAGE, Tile, Wanted};
use super::{GroundTiles, PAGES_A_SIDE, Painted, SAVED_FORMATS, SavedImages};
use crate::terrain::TerrainScene;
use crate::terrain::material::{GroundPaint, TERRAIN_SHADER, TerrainLook};
#[cfg(not(feature = "webgl"))]
use bevy::render::storage::ShaderBuffer;

pub(super) fn add_drawing(app: &mut App, painted: Painted) {
    let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    render_app
        .insert_resource(Drawing::new(painted))
        .add_systems(RenderStartup, init_pipeline)
        .add_systems(ExtractSchedule, extract)
        .add_systems(Render, plan.in_set(RenderSystems::PrepareBindGroups))
        .add_systems(RenderGraph, draw.in_set(RenderGraphSystems::Begin));
}

/// The saved ground of one region.
struct Tiles {
    paint: GroundPaint,
    images: SavedImages,
    wanted: Wanted,
    /// A pixel's side at a metre, and the camera's height above the ground (m).
    lens: [f64; 2],
    creeping: Vec<Tile>,
    flies: bool,
    mobile: bool,
    pages: Pages,
}

#[cfg(not(feature = "webgl"))]
type TableGpuId = BufferId;
#[cfg(feature = "webgl")]
type TableGpuId = TextureViewId;

#[derive(Clone, PartialEq)]
struct PaintCacheKey {
    look: TerrainLook,
    tables: [TableGpuId; 3],
    #[cfg(feature = "webgl")]
    params_buffer: BufferId,
    images: [TextureViewId; 9],
}

#[derive(Resource)]
struct Drawing {
    painted: Painted,
    tiles: Option<Tiles>,
    /// Last uploaded table header `[bias_bits, stretch_bits, frame, 0]`.
    header: Option<[u32; 4]>,
    /// Last uploaded table slots (`SavedTable::slots`).
    slots: Vec<[u32; 2]>,
    jobs: Vec<Job>,
    /// Persistent uniform buffer for `Jobs` (`COPY_DST | UNIFORM`), reused across frames.
    jobs_buffer: Option<Buffer>,
    /// Cached `Jobs` bind group keyed by the `GlobalsBuffer` GPU buffer id.
    jobs_bind_group: Option<(BufferId, BindGroup)>,
    /// Cached `GroundPaint` bind group keyed by underlying GPU resource ids and `TerrainLook`.
    paint_bind_group: Option<(PaintCacheKey, BindGroup)>,
    /// Persistent per-layer 2D views of `[albedo, shape, kinds]` keyed by their GPU texture ids.
    layer_views: Option<([TextureId; 3], Vec<[TextureView; 3]>)>,
    /// Active bind groups for this frame's `draw` (`[jobs, paint]`).
    bind_groups: Option<[BindGroup; 2]>,
}

impl Drawing {
    fn new(painted: Painted) -> Self {
        Self {
            painted,
            tiles: None,
            header: None,
            slots: Vec::new(),
            jobs: Vec::new(),
            jobs_buffer: None,
            jobs_bind_group: None,
            paint_bind_group: None,
            layer_views: None,
            bind_groups: None,
        }
    }

    fn reset_table_cache(&mut self) {
        self.header = None;
        self.slots.clear();
    }
}

/// Takes this frame's scene and tiles. Another region, or more pages, starts from nothing.
fn extract(
    mut drawing: ResMut<Drawing>,
    scene: Extract<Option<Res<TerrainScene>>>,
    ground: Extract<Res<GroundTiles>>,
) {
    let Some(scene) = scene.as_deref().filter(|_| !ground.wanted.tiles.is_empty()) else {
        // Nothing is wanted while the region's fields are swapped, or behind the globe.
        if scene.is_none() {
            drawing.tiles = None;
            drawing.paint_bind_group = None;
            drawing.layer_views = None;
            drawing.reset_table_cache();
        } else if let Some(tiles) = &mut drawing.tiles {
            tiles.wanted = Wanted::default();
            for area in &ground.changed {
                tiles.pages.spoil(*area);
            }
        }
        return;
    };
    let kept = drawing.tiles.take().filter(|tiles| {
        tiles.images == ground.images && tiles.paint.inner_height == scene.paint.inner_height
    });
    if kept.is_none() {
        // New pages have no table in them yet.
        drawing.reset_table_cache();
    }
    let mut pages = kept.map_or_else(|| Pages::new(ground.images.pages), |tiles| tiles.pages);
    for area in &ground.changed {
        pages.spoil(*area);
    }
    drawing.tiles = Some(Tiles {
        paint: scene.paint.clone(),
        images: ground.images.clone(),
        wanted: ground.wanted.clone(),
        lens: ground.lens,
        creeping: ground.creeping.clone(),
        flies: ground.flies,
        mobile: ground.mobile,
        pages,
    });
}

#[derive(Resource)]
pub(super) struct DrawingPipeline {
    jobs: BindGroupLayoutDescriptor,
    pub paint: BindGroupLayoutDescriptor,
    pub id: CachedRenderPipelineId,
}

/// `terrain.wesl`'s bind group for the paint: the drawing pass has no view or mesh of its own.
const PAINT_GROUP: u32 = 1;

fn init_pipeline(mut commands: Commands, cache: Res<PipelineCache>, device: Res<RenderDevice>) {
    let jobs = BindGroupLayoutDescriptor::new(
        "ground tile jobs",
        &BindGroupLayoutEntries::with_indices(
            ShaderStages::FRAGMENT,
            (
                (11, uniform_buffer::<GlobalsUniform>(false)),
                (90, uniform_buffer_sized(false, None)),
            ),
        ),
    );
    let paint = GroundPaint::bind_group_layout_descriptor(&device);
    let defs = vec![bevy::shader::ShaderDefVal::UInt(
        "MATERIAL_BIND_GROUP".into(),
        PAINT_GROUP,
    )];
    let id = cache.queue_render_pipeline(RenderPipelineDescriptor {
        label: Some("ground tiles".into()),
        layout: vec![jobs.clone(), paint.clone()],
        vertex: VertexState {
            shader: TERRAIN_SHADER,
            shader_defs: defs.clone(),
            ..default()
        },
        fragment: Some(FragmentState {
            shader: TERRAIN_SHADER,
            shader_defs: defs,
            targets: SAVED_FORMATS
                .map(|format| {
                    Some(ColorTargetState {
                        format,
                        blend: None,
                        write_mask: ColorWrites::ALL,
                    })
                })
                .to_vec(),
            ..default()
        }),
        ..default()
    });
    commands.insert_resource(DrawingPipeline { jobs, paint, id });
}

/// The GPU's assets the paint's bind group is made from.
pub(super) type PaintParam = <GroundPaint as AsBindGroup>::Param;

#[cfg(not(feature = "webgl"))]
fn table_gpu_id(
    handle: &Handle<ShaderBuffer>,
    buffers: &RenderAssets<GpuShaderBuffer>,
    _images: &RenderAssets<GpuImage>,
) -> Option<TableGpuId> {
    Some(buffers.get(handle)?.buffer.id())
}

#[cfg(feature = "webgl")]
fn table_gpu_id(
    table: &crate::gpu_table::Table,
    _buffers: &RenderAssets<GpuShaderBuffer>,
    images: &RenderAssets<GpuImage>,
) -> Option<TableGpuId> {
    let handle = Option::<&Handle<Image>>::from(table)?;
    Some(images.get(handle)?.texture_view.id())
}

fn collect_ids<T, U, const N: usize>(
    items: [&T; N],
    lookup: impl Fn(&T) -> Option<U>,
) -> Option<[U; N]> {
    let mut out = Vec::with_capacity(N);
    for item in items {
        out.push(lookup(item)?);
    }
    out.try_into().ok()
}

fn paint_cache_key(
    paint: &GroundPaint,
    buffers: &RenderAssets<GpuShaderBuffer>,
    images: &RenderAssets<GpuImage>,
) -> Option<PaintCacheKey> {
    let tables = collect_ids(
        [
            &paint.patches,
            &paint.coarse_paint_noise,
            &paint.volcanic_features,
        ],
        |t| table_gpu_id(t, buffers, images),
    )?;
    let imgs = collect_ids(
        [
            &paint.inner_height,
            &paint.apron_height,
            &paint.inner_surface,
            &paint.apron_surface,
            &paint.palette,
            &paint.inner_ecology,
            &paint.apron_ecology,
            &paint.landuse,
            &paint.inner_water,
        ],
        |h| Some(images.get(h)?.texture_view.id()),
    )?;
    Some(PaintCacheKey {
        look: paint.look,
        tables,
        #[cfg(feature = "webgl")]
        params_buffer: buffers.get(paint.patches.buffer().id())?.buffer.id(),
        images: imgs,
    })
}

struct PaintBuild<'a> {
    pipeline: &'a DrawingPipeline,
    device: &'a RenderDevice,
    cache: &'a PipelineCache,
    fallback: &'a FallbackBuffer,
    buffers: &'a RenderAssets<GpuShaderBuffer>,
    images: &'a RenderAssets<GpuImage>,
}

fn cached_paint_bind_group(
    slot: &mut Option<(PaintCacheKey, BindGroup)>,
    paint: &GroundPaint,
    build: &PaintBuild<'_>,
    param: &mut SystemParamItem<PaintParam>,
) -> Option<BindGroup> {
    let key = paint_cache_key(paint, build.buffers, build.images)?;
    if let Some((cached_key, bg)) = slot.as_ref()
        && *cached_key == key
    {
        return Some(bg.clone());
    }
    let built = paint
        .as_bind_group(
            &build.pipeline.paint,
            build.device,
            build.cache,
            build.fallback,
            build.buffers,
            param,
        )
        .ok()?;
    let bg = built.bind_group;
    *slot = Some((key, bg.clone()));
    Some(bg)
}

fn ensure_layer_views(
    cache: &mut Option<([TextureId; 3], Vec<[TextureView; 3]>)>,
    saved: &SavedImages,
    images: &RenderAssets<GpuImage>,
) -> bool {
    let handles = saved.handles();
    let (Some(a), Some(s), Some(k)) = (
        images.get(handles[0]),
        images.get(handles[1]),
        images.get(handles[2]),
    ) else {
        return false;
    };
    let ids = [a.texture.id(), s.texture.id(), k.texture.id()];
    let layers = (saved.pages / PAGES_A_SIDE.pow(2)) as usize;
    if let Some((cached_ids, views)) = cache.as_ref()
        && *cached_ids == ids
        && views.len() == layers
    {
        return true;
    }
    let textures = [&a.texture, &s.texture, &k.texture];
    let views: Vec<[TextureView; 3]> = (0..layers as u32)
        .map(|layer| {
            textures.map(|tex| {
                tex.create_view(&TextureViewDescriptor {
                    dimension: Some(TextureViewDimension::D2),
                    base_array_layer: layer,
                    array_layer_count: Some(1),
                    ..default()
                })
            })
        })
        .collect();
    *cache = Some((ids, views));
    true
}

impl Drawing {
    fn update_jobs_bind_group(
        &mut self,
        device: &RenderDevice,
        queue: &RenderQueue,
        cache: &PipelineCache,
        pipeline: &DrawingPipeline,
        globals: &GlobalsBuffer,
        lens: [f32; 4],
    ) -> Option<BindGroup> {
        let globals_res = globals.buffer.binding()?;
        let globals_id = globals.buffer.buffer()?.id();
        let total_bytes = size_of_val(&lens) + MOST_JOBS * size_of::<Job>();
        let buffer = self.jobs_buffer.get_or_insert_with(|| {
            device.create_buffer(&BufferDescriptor {
                label: Some("ground tile jobs"),
                size: total_bytes as u64,
                usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        });
        let mut contents = Vec::with_capacity(size_of_val(&lens) + size_of_val(&self.jobs[..]));
        contents.extend_from_slice(bytemuck::bytes_of(&lens));
        contents.extend_from_slice(bytemuck::cast_slice(&self.jobs));
        queue.write_buffer(buffer, 0, &contents);

        if let Some((cached_id, bg)) = self.jobs_bind_group.as_ref()
            && *cached_id == globals_id
        {
            return Some(bg.clone());
        }
        let bg = device.create_bind_group(
            "ground tile jobs",
            &cache.get_bind_group_layout(&pipeline.jobs),
            &BindGroupEntries::with_indices(((11, globals_res), (90, buffer.as_entire_binding()))),
        );
        self.jobs_bind_group = Some((globals_id, bg.clone()));
        Some(bg)
    }
}

#[cfg(not(feature = "webgl"))]
fn upload_saved_table(
    queue: &RenderQueue,
    table: &GpuShaderBuffer,
    cached_header: &mut Option<[u32; 4]>,
    cached_slots: &mut Vec<[u32; 2]>,
    header: [u32; 4],
    slots: Vec<[u32; 2]>,
) {
    if *cached_header != Some(header) {
        queue.write_buffer(&table.buffer, 0, bytemuck::bytes_of(&header));
        *cached_header = Some(header);
    }
    if cached_slots.len() != slots.len() {
        queue.write_buffer(&table.buffer, 16, bytemuck::cast_slice(&slots));
        *cached_slots = slots;
        return;
    }
    if let Some((first, last)) = dirty_slot_range(cached_slots, &slots) {
        let offset = 16 + (first * size_of::<[u32; 2]>()) as u64;
        queue.write_buffer(
            &table.buffer,
            offset,
            bytemuck::cast_slice(&slots[first..=last]),
        );
        cached_slots[first..=last].copy_from_slice(&slots[first..=last]);
    }
}

#[cfg(feature = "webgl")]
fn upload_saved_table(
    queue: &RenderQueue,
    table: &GpuImage,
    cached_header: &mut Option<[u32; 4]>,
    cached_slots: &mut Vec<[u32; 2]>,
    header: [u32; 4],
    slots: Vec<[u32; 2]>,
) {
    let header_dirty = *cached_header != Some(header);
    let full = cached_slots.len() != slots.len();
    let slot_range = if full {
        Some((0, slots.len().saturating_sub(1)))
    } else {
        dirty_slot_range(cached_slots, &slots)
    };
    if !header_dirty && slot_range.is_none() {
        return;
    }
    let side = (PAGES_A_SIDE * PAGE) as usize;
    let first_word = if header_dirty {
        0
    } else {
        4 + 2 * slot_range.unwrap().0
    };
    let last_word = match slot_range {
        Some((_, last)) => 5 + 2 * last,
        None => 3,
    };
    let first_row = first_word / side;
    let last_row = last_word / side;
    let row_count = last_row - first_row + 1;
    let mut row_bytes = vec![0u8; row_count * side * 4];
    for word_idx in (first_row * side)..((last_row + 1) * side) {
        let word = if word_idx < 4 {
            header[word_idx]
        } else {
            let slot_idx = (word_idx - 4) / 2;
            if let Some(slot) = slots.get(slot_idx) {
                slot[(word_idx - 4) & 1]
            } else {
                0
            }
        };
        let dst = (word_idx - first_row * side) * 4;
        row_bytes[dst..dst + 4].copy_from_slice(&word.to_le_bytes());
    }
    write_table_rows(
        queue,
        &table.texture,
        first_row as u32,
        row_count as u32,
        &row_bytes,
    );
    *cached_header = Some(header);
    if full {
        *cached_slots = slots;
    } else if let Some((first, last)) = slot_range {
        cached_slots[first..=last].copy_from_slice(&slots[first..=last]);
    }
}

fn dirty_slot_range(old: &[[u32; 2]], new: &[[u32; 2]]) -> Option<(usize, usize)> {
    let first = old.iter().zip(new).position(|(a, b)| a != b)?;
    let last = old
        .iter()
        .zip(new)
        .rposition(|(a, b)| a != b)
        .unwrap_or(first);
    Some((first, last))
}

fn plan_tile_jobs(
    tiles: &mut Tiles,
    painted: &mut Painted,
    prev_header: Option<[u32; 4]>,
) -> (Vec<Job>, [u32; 4], [f32; 4]) {
    let heights = tiles.paint.inner_height.id();
    let shown = painted.is(heights);
    let [pixel, height] = tiles.lens;
    let webgl = cfg!(all(feature = "webgl", target_arch = "wasm32"));
    let Detail { bias, stretch } = Detail::step_for(tiles.wanted.step, webgl, tiles.mobile);
    let reach = height * stretch;
    let mut jobs = tiles.pages.plan(
        &tiles.wanted,
        &tiles.creeping,
        tile_pace(height, reach, tiles.flies, shown, webgl, tiles.mobile),
    );
    // Group jobs by array layer so `draw` issues one 3-MRT render pass per layer.
    let per_layer = PAGES_A_SIDE.pow(2);
    jobs.sort_unstable_by_key(|job| (u32::from(job.page) / per_layer, job.page));
    if tiles.pages.shows(&tiles.wanted) {
        painted.set(heights);
    }
    trace!(
        wanted = tiles.wanted.tiles.len(),
        seen = tiles.wanted.seen,
        jobs = jobs.len(),
        bias,
        stretch,
        "ground tiles"
    );
    let frame_word = if tiles.pages.any_fading() {
        tiles.pages.frame()
    } else {
        prev_header.map_or(tiles.pages.frame(), |h| h[2])
    };
    let header = [
        (bias as f32).to_bits(),
        (stretch as f32).to_bits(),
        frame_word,
        0,
    ];
    let (base_bias, _) = super::select::base_detail(webgl, tiles.mobile);
    let lens = [base_bias as f32, pixel as f32, height as f32, reach as f32];
    (jobs, header, lens)
}

/// Plans this frame's tiles once they can be drawn: a planned tile counts as saved.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn plan(
    mut drawing: ResMut<Drawing>,
    pipeline: Res<DrawingPipeline>,
    cache: Res<PipelineCache>,
    buffers: Res<RenderAssets<GpuShaderBuffer>>,
    images: Res<RenderAssets<GpuImage>>,
    globals: Res<GlobalsBuffer>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    fallback: Res<FallbackBuffer>,
    param: StaticSystemParam<PaintParam>,
) {
    let drawing = &mut *drawing;
    drawing.jobs.clear();
    drawing.bind_groups = None;
    let Some(tiles) = drawing
        .tiles
        .as_mut()
        .filter(|t| !t.wanted.tiles.is_empty())
    else {
        return;
    };
    #[cfg(not(feature = "webgl"))]
    let table = buffers.get(&SAVED_TABLE);
    #[cfg(feature = "webgl")]
    let table = images.get(&tiles.images.kinds);
    let (Some(_), Some(table)) = (cache.get_render_pipeline(pipeline.id), table) else {
        return;
    };
    let mut param: SystemParamItem<PaintParam> = param.into_inner();
    // Not while one of the paint's textures is still on its way.
    let build = PaintBuild {
        pipeline: &pipeline,
        device: &device,
        cache: &cache,
        fallback: &fallback,
        buffers: &buffers,
        images: &images,
    };
    let Some(paint_bg) = cached_paint_bind_group(
        &mut drawing.paint_bind_group,
        &tiles.paint,
        &build,
        &mut param,
    ) else {
        return;
    };
    if !ensure_layer_views(&mut drawing.layer_views, &tiles.images, &images) {
        return;
    }
    let (jobs, header, lens) = plan_tile_jobs(tiles, &mut drawing.painted, drawing.header);
    drawing.jobs = jobs;
    let slots = tiles.pages.table();
    upload_saved_table(
        &queue,
        table,
        &mut drawing.header,
        &mut drawing.slots,
        header,
        slots,
    );
    if drawing.jobs.is_empty() {
        return;
    }
    let Some(jobs_bg) =
        drawing.update_jobs_bind_group(&device, &queue, &cache, &pipeline, &globals, lens)
    else {
        return;
    };
    drawing.bind_groups = Some([jobs_bg, paint_bg]);
}

/// The bind group of `jobs`, seen through `lens` (`terrain.wesl`'s `Jobs`).
pub(super) fn bind_jobs(
    device: &RenderDevice,
    cache: &PipelineCache,
    pipeline: &DrawingPipeline,
    globals: BindingResource,
    lens: [f32; 4],
    jobs: &[Job],
) -> BindGroup {
    let mut contents: Vec<u8> = bytemuck::cast_slice(&lens).to_vec();
    contents.extend_from_slice(bytemuck::cast_slice(jobs));
    // A uniform is always whole.
    contents.resize(size_of_val(&lens) + MOST_JOBS * size_of::<Job>(), 0);
    let jobs = device.create_buffer_with_data(&BufferInitDescriptor {
        label: Some("ground tile jobs"),
        contents: &contents,
        usage: BufferUsages::UNIFORM,
    });
    device.create_bind_group(
        "ground tile jobs",
        &cache.get_bind_group_layout(&pipeline.jobs),
        &BindGroupEntries::with_indices(((11, globals), (90, jobs.as_entire_binding()))),
    )
}

/// Writes dirty table rows over the pages' last layer, four bytes to a texel (`ground.wesl`'s
/// `saved_word`).
#[cfg(feature = "webgl")]
fn write_table_rows(
    queue: &RenderQueue,
    pages: &Texture,
    first_row: u32,
    rows: u32,
    row_bytes: &[u8],
) {
    let side = PAGES_A_SIDE * PAGE;
    queue.write_texture(
        TexelCopyTextureInfo {
            texture: pages,
            mip_level: 0,
            origin: Origin3d {
                x: 0,
                y: first_row,
                z: pages.depth_or_array_layers() - super::TABLE_LAYERS,
            },
            aspect: TextureAspect::All,
        },
        row_bytes,
        TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(side * 4),
            rows_per_image: None,
        },
        Extent3d {
            width: side,
            height: rows,
            depth_or_array_layers: 1,
        },
    );
}

/// Draws this frame's tiles, batched into one 3-MRT render pass per array layer.
fn draw(
    drawing: Res<Drawing>,
    pipeline: Res<DrawingPipeline>,
    cache: Res<PipelineCache>,
    mut ctx: RenderContext,
) {
    let (Some(render_pipeline), Some([jobs, paint]), Some((_, layer_views))) = (
        cache.get_render_pipeline(pipeline.id),
        &drawing.bind_groups,
        &drawing.layer_views,
    ) else {
        return;
    };
    let diagnostics = ctx.diagnostic_recorder();
    let diagnostics = diagnostics.as_deref();
    let per_layer = PAGES_A_SIDE.pow(2);
    let mut start = 0usize;
    while start < drawing.jobs.len() {
        let layer = u32::from(drawing.jobs[start].page) / per_layer;
        let mut end = start + 1;
        while end < drawing.jobs.len() && u32::from(drawing.jobs[end].page) / per_layer == layer {
            end += 1;
        }
        let Some([albedo, shape, kinds]) = layer_views.get(layer as usize) else {
            return;
        };
        let attachments = [albedo, shape, kinds].map(|view| {
            Some(RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: Operations {
                    load: LoadOp::Load,
                    store: StoreOp::Store,
                },
            })
        });
        let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
            label: Some("ground tile"),
            color_attachments: &attachments,
            ..default()
        });
        let span = diagnostics.pass_span(&mut pass, "ground tiles");
        pass.set_render_pipeline(render_pipeline);
        pass.set_bind_group(0, jobs, &[]);
        pass.set_bind_group(1, paint, &[]);
        for (i, job) in (start as u32..end as u32).zip(&drawing.jobs[start..end]) {
            let corner = UVec2::new(
                u32::from(job.page) % PAGES_A_SIDE,
                u32::from(job.page) / PAGES_A_SIDE % PAGES_A_SIDE,
            );
            let corner = (corner * PAGE).as_vec2();
            pass.set_viewport(corner.x, corner.y, PAGE as f32, PAGE as f32, 0.0, 1.0);
            pass.set_scissor_rect(corner.x as u32, corner.y as u32, PAGE, PAGE);
            pass.draw(0..3, i..i + 1);
        }
        span.end(&mut pass);
        start = end;
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::render::MainWorld;

    use super::super::tests::{app_over_ground, lose_view};
    use super::*;

    /// [`extract`] from `app`'s world, as the render app runs it.
    fn extract_from(app: &mut App, render: &mut World) {
        let mut main = MainWorld::default();
        std::mem::swap(&mut *main, app.world_mut());
        render.insert_resource(main);
        render.run_system_once(extract).unwrap();
        let mut main = render.remove_resource::<MainWorld>().unwrap();
        std::mem::swap(&mut *main, app.world_mut());
    }

    #[test]
    fn dirty_slot_range_finds_exact_changed_span() {
        let a = [[0u32; 2]; 8];
        let mut b = a;
        assert_eq!(dirty_slot_range(&a, &b), None);
        b[3] = [1, 2];
        assert_eq!(dirty_slot_range(&a, &b), Some((3, 3)));
        b[6] = [3, 4];
        assert_eq!(dirty_slot_range(&a, &b), Some((3, 6)));
    }

    #[test]
    fn collect_ids_and_plan_tile_jobs_sort_and_record_painted() {
        assert_eq!(collect_ids([&1, &2, &3], |x| Some(x * 2)), Some([2, 4, 6]));
        assert_eq!(collect_ids([&1, &2, &3], |x| (*x != 2).then_some(*x)), None);

        let mut app = app_over_ground();
        app.update();
        let mut render = World::new();
        let painted = Painted::default();
        render.insert_resource(Drawing::new(painted));
        extract_from(&mut app, &mut render);
        let mut drawing = render.resource_mut::<Drawing>();
        let Drawing { tiles, painted, .. } = &mut *drawing;
        let tiles = tiles.as_mut().expect("the scene's ground");
        let empty_bufs = RenderAssets::<GpuShaderBuffer>::default();
        let empty_imgs = RenderAssets::<GpuImage>::default();
        assert!(paint_cache_key(&tiles.paint, &empty_bufs, &empty_imgs).is_none());
        let (jobs, header, lens) = plan_tile_jobs(tiles, painted, None);
        assert!(!jobs.is_empty());
        let per_layer = PAGES_A_SIDE.pow(2);
        assert!(
            jobs.windows(2)
                .all(|w| (u32::from(w[0].page) / per_layer, w[0].page)
                    <= (u32::from(w[1].page) / per_layer, w[1].page))
        );
        assert_eq!(lens[0], super::super::select::BIAS as f32);
        assert_eq!(header[3], 0);
    }

    #[test]
    fn the_pages_outlast_a_frame_that_wants_nothing_but_not_their_region() {
        let mut app = app_over_ground();
        app.update();
        let mut render = World::new();
        render.insert_resource(Drawing::new(Painted::default()));
        extract_from(&mut app, &mut render);
        let ground = app.world().resource::<GroundTiles>().wanted.clone();
        let mut drawing = render.resource_mut::<Drawing>();
        let tiles = drawing.tiles.as_mut().expect("the scene's ground");
        assert!(tiles.wanted == ground && ground.seen > 0);
        // Every tile in view is drawn.
        let pace = || Pace {
            height: 200.0,
            reach: 200.0,
            flies: false,
            budget: 64,
            max_budgets: MOST_BUDGETS,
            allow_fine: true,
        };
        while !tiles.pages.shows(&ground) {
            tiles.pages.plan(&ground, &[], pace());
        }

        // The next frame keeps the pages.
        app.update();
        extract_from(&mut app, &mut render);
        let shows = |render: &World| {
            let tiles = render.resource::<Drawing>().tiles.as_ref();
            tiles.map(|tiles| tiles.pages.shows(&ground))
        };
        assert_eq!(shows(&render), Some(true));

        // Without a view nothing is wanted, and what changes meanwhile is noted.
        lose_view(&mut app);
        app.update();
        extract_from(&mut app, &mut render);
        assert_eq!(shows(&render), Some(true));
        let tiles = render.resource::<Drawing>().tiles.as_ref().unwrap();
        assert!(tiles.wanted.tiles.is_empty());
        let everywhere = Rect::from_center_half_size(Vec2::ZERO, Vec2::splat(1e7));
        let mut wanted = app.world_mut().resource_mut::<GroundTiles>();
        wanted.changed.push(everywhere);
        extract_from(&mut app, &mut render);
        assert_eq!(shows(&render), Some(false));

        // The region left, they go.
        app.world_mut().remove_resource::<TerrainScene>();
        extract_from(&mut app, &mut render);
        assert_eq!(shows(&render), None);
    }
}

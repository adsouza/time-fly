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
use super::pages::{BARE_BUDGET, BUDGET, Job, MOST_JOBS, Pace, Pages};
use super::select::{Detail, PAGE, Tile, Wanted};
use super::{GroundTiles, PAGES_A_SIDE, Painted, SAVED_FORMATS, SavedImages};
use crate::terrain::TerrainScene;
use crate::terrain::material::{GroundPaint, TERRAIN_SHADER};

pub(super) fn add_drawing(app: &mut App, painted: Painted) {
    let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    render_app
        .insert_resource(Drawing {
            painted,
            tiles: None,
            table: Vec::new(),
            jobs: Vec::new(),
            bind_groups: None,
        })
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
    pages: Pages,
}

#[derive(Resource)]
struct Drawing {
    painted: Painted,
    tiles: Option<Tiles>,
    /// What the GPU's table holds.
    table: Vec<u8>,
    jobs: Vec<Job>,
    /// The jobs' and the paint's.
    bind_groups: Option<[BindGroup; 2]>,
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
        drawing.table.clear();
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

/// Plans this frame's tiles once they can be drawn: a planned tile counts as saved.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn plan(
    mut drawing: ResMut<Drawing>,
    pipeline: Res<DrawingPipeline>,
    cache: Res<PipelineCache>,
    buffers: Res<RenderAssets<GpuShaderBuffer>>,
    globals: Res<GlobalsBuffer>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    fallback: Res<FallbackBuffer>,
    param: StaticSystemParam<PaintParam>,
    #[cfg(feature = "webgl")] images: Res<RenderAssets<GpuImage>>,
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
    let (Some(_), Some(table), Some(globals)) = (
        cache.get_render_pipeline(pipeline.id),
        table,
        globals.buffer.binding(),
    ) else {
        return;
    };
    let mut param: SystemParamItem<PaintParam> = param.into_inner();
    // Not while one of the paint's textures is still on its way.
    let Ok(paint) = tiles.paint.as_bind_group(
        &pipeline.paint,
        &device,
        &cache,
        &fallback,
        &buffers,
        &mut param,
    ) else {
        return;
    };
    let heights = tiles.paint.inner_height.id();
    let shown = drawing.painted.is(heights);
    let [pixel, height] = tiles.lens;
    let Detail { bias, stretch } = tiles.wanted.detail();
    let reach = height * stretch;
    drawing.jobs = tiles.pages.plan(
        &tiles.wanted,
        &tiles.creeping,
        Pace {
            height,
            reach,
            flies: tiles.flies,
            budget: if shown { BUDGET } else { BARE_BUDGET },
        },
    );
    if tiles.pages.shows(&tiles.wanted) {
        drawing.painted.set(heights);
    }
    trace!(
        wanted = tiles.wanted.tiles.len(),
        seen = tiles.wanted.seen,
        jobs = drawing.jobs.len(),
        bias,
        stretch,
        "ground tiles"
    );
    let mut bytes = bytemuck::cast_slice(&[bias as f32, stretch as f32, 0.0, 0.0]).to_vec();
    bytes.extend_from_slice(bytemuck::cast_slice(&tiles.pages.table()));
    if bytes != drawing.table {
        #[cfg(not(feature = "webgl"))]
        queue.write_buffer(&table.buffer, 0, &bytes);
        #[cfg(feature = "webgl")]
        write_table_layer(&queue, &table.texture, &bytes);
        drawing.table = bytes;
    }
    if drawing.jobs.is_empty() {
        return;
    }
    let lens = [
        super::select::BIAS as f32,
        pixel as f32,
        height as f32,
        reach as f32,
    ];
    let jobs = bind_jobs(&device, &cache, &pipeline, globals, lens, &drawing.jobs);
    drawing.bind_groups = Some([jobs, paint.bind_group]);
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

/// Writes the table's `bytes` over the pages' last layer, four to a texel (`ground.wesl`'s
/// `saved_word`).
#[cfg(feature = "webgl")]
fn write_table_layer(queue: &RenderQueue, pages: &Texture, bytes: &[u8]) {
    let side = PAGES_A_SIDE * PAGE;
    let rows = (bytes.len() as u32).div_ceil(side * 4);
    let mut texels = bytes.to_vec();
    texels.resize((rows * side * 4) as usize, 0);
    queue.write_texture(
        TexelCopyTextureInfo {
            texture: pages,
            mip_level: 0,
            origin: Origin3d {
                x: 0,
                y: 0,
                z: pages.depth_or_array_layers() - super::TABLE_LAYERS,
            },
            aspect: TextureAspect::All,
        },
        &texels,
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

/// Draws this frame's tiles, a pass to each: the layer's other pages are kept.
fn draw(
    drawing: Res<Drawing>,
    pipeline: Res<DrawingPipeline>,
    cache: Res<PipelineCache>,
    images: Res<RenderAssets<GpuImage>>,
    mut ctx: RenderContext,
) {
    let (Some(render_pipeline), Some([jobs, paint]), Some(tiles)) = (
        cache.get_render_pipeline(pipeline.id),
        &drawing.bind_groups,
        &drawing.tiles,
    ) else {
        return;
    };
    let diagnostics = ctx.diagnostic_recorder();
    let diagnostics = diagnostics.as_deref();
    for (i, job) in (0u32..).zip(&drawing.jobs) {
        let layer = u32::from(job.page) / PAGES_A_SIDE.pow(2);
        let views = tiles.images.handles().map(|image| {
            Some(
                images
                    .get(image)?
                    .texture
                    .create_view(&TextureViewDescriptor {
                        dimension: Some(TextureViewDimension::D2),
                        base_array_layer: layer,
                        array_layer_count: Some(1),
                        ..default()
                    }),
            )
        });
        let [Some(albedo), Some(shape), Some(kinds)] = &views else {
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
        let corner = UVec2::new(
            u32::from(job.page) % PAGES_A_SIDE,
            u32::from(job.page) / PAGES_A_SIDE % PAGES_A_SIDE,
        );
        let corner = (corner * PAGE).as_vec2();
        pass.set_viewport(corner.x, corner.y, PAGE as f32, PAGE as f32, 0.0, 1.0);
        pass.set_scissor_rect(corner.x as u32, corner.y as u32, PAGE, PAGE);
        pass.set_render_pipeline(render_pipeline);
        pass.set_bind_group(0, jobs, &[]);
        pass.set_bind_group(1, paint, &[]);
        pass.draw(0..3, i..i + 1);
        span.end(&mut pass);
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
    fn the_pages_outlast_a_frame_that_wants_nothing_but_not_their_region() {
        let mut app = app_over_ground();
        app.update();
        let mut render = World::new();
        render.insert_resource(Drawing {
            painted: Painted::default(),
            tiles: None,
            table: Vec::new(),
            jobs: Vec::new(),
            bind_groups: None,
        });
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

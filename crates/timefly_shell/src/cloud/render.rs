//! Shade the cloud at half resolution, then composite it at its usual transparent sort position.

use bevy::camera::MainPassResolutionOverride;
use bevy::core_pipeline::{
    Core3dSystems,
    core_3d::{CORE_3D_DEPTH_FORMAT, Transparent3d, main_transparent_pass_3d},
    schedule::Core3d,
};
use bevy::ecs::{
    query::ROQueryItem,
    schedule::common_conditions::resource_exists,
    system::{SystemParamItem, lifetimeless::SRes},
};
use bevy::prelude::*;
use bevy::render::{
    Extract, ExtractSchedule, RenderApp, RenderStartup,
    diagnostic::RecordDiagnostics,
    render_phase::{
        AddRenderCommand, DrawFunctionId, DrawFunctions, RenderCommand, RenderCommandResult,
        SetItemPipeline, TrackedRenderPass, ViewSortedRenderPhases,
    },
    render_resource::{
        binding_types::{sampler, texture_2d, uniform_buffer},
        *,
    },
    renderer::{RenderContext, RenderDevice, RenderQueue, ViewQuery},
    sync_world::MainEntity,
    texture::TextureCache,
    view::{
        ExtractedView, RetainedViewEntity, ViewTarget, ViewUniform, ViewUniformOffset, ViewUniforms,
    },
};

use super::{CLEAR_BELOW, CLOUD_SHADER, CloudDensity, CloudMaterial, CloudParams, CloudScene};

const CLOUD_COLOR_FORMAT: TextureFormat = TextureFormat::Rgba8Unorm;

pub(super) fn add_render_systems(app: &mut App) {
    app.sub_app_mut(RenderApp)
        .init_resource::<CloudDraw>()
        .add_render_command::<Transparent3d, DrawComposite>()
        .add_systems(ExtractSchedule, extract_cloud)
        .add_systems(RenderStartup, init_pipelines)
        .add_systems(
            Core3d,
            (
                shade_cloud.before(main_transparent_pass_3d),
                restore_cloud_item.after(main_transparent_pass_3d),
            )
                .in_set(Core3dSystems::MainPass)
                .run_if(resource_exists::<CloudInput>),
        );
}

#[derive(Resource)]
struct CloudInput {
    entity: MainEntity,
    params: CloudParams,
}

fn extract_cloud(
    mut commands: Commands,
    scene: Extract<Option<Res<CloudScene>>>,
    density: Extract<Res<CloudDensity>>,
    materials: Extract<Res<Assets<CloudMaterial>>>,
    mut was_visible: Local<bool>,
) {
    if density.0 >= CLEAR_BELOW
        && let Some(scene) = scene.as_ref()
        && let Some(material) = materials.get(&scene.material)
    {
        commands.insert_resource(CloudInput {
            entity: scene.entity.into(),
            params: material.params,
        });
        *was_visible = true;
    } else if *was_visible {
        commands.remove_resource::<CloudInput>();
        *was_visible = false;
    }
}

#[derive(Resource)]
struct CloudPipelines {
    color: CachedRenderPipelineId,
    color_layout: BindGroupLayoutDescriptor,
    composite_layout: BindGroupLayoutDescriptor,
    sampler: Sampler,
    composite: Vec<((TextureFormat, u32), CachedRenderPipelineId)>,
}

fn init_pipelines(mut commands: Commands, cache: Res<PipelineCache>, device: Res<RenderDevice>) {
    let color_layout = BindGroupLayoutDescriptor::new(
        "cloud color",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                uniform_buffer::<ViewUniform>(true),
                uniform_buffer::<CloudParams>(false),
            ),
        ),
    );
    let composite_layout = BindGroupLayoutDescriptor::new(
        "cloud composite",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                uniform_buffer::<ViewUniform>(true),
                uniform_buffer::<CloudParams>(false),
                texture_2d(TextureSampleType::Float { filterable: true }),
                sampler(SamplerBindingType::Filtering),
            ),
        ),
    );
    let color =
        cache.queue_render_pipeline(pipeline(color_layout.clone(), CLOUD_COLOR_FORMAT, 1, false));
    commands.insert_resource(CloudPipelines {
        color,
        color_layout,
        composite_layout,
        sampler: device.create_sampler(&SamplerDescriptor {
            label: Some("cloud bilinear sampler"),
            min_filter: FilterMode::Linear,
            mag_filter: FilterMode::Linear,
            ..default()
        }),
        composite: Vec::new(),
    });
}

fn pipeline(
    layout: BindGroupLayoutDescriptor,
    format: TextureFormat,
    samples: u32,
    composite: bool,
) -> RenderPipelineDescriptor {
    let mut shader_defs = vec!["CLOUD_SCREEN_PIPELINE".into()];
    if composite {
        shader_defs.push("CLOUD_COMPOSITE".into());
    }
    RenderPipelineDescriptor {
        label: Some(
            if composite {
                "cloud composite"
            } else {
                "isolated cloud color"
            }
            .into(),
        ),
        layout: vec![layout],
        vertex: VertexState {
            shader: CLOUD_SHADER,
            shader_defs: shader_defs.clone(),
            ..default()
        },
        fragment: Some(FragmentState {
            shader: CLOUD_SHADER,
            shader_defs,
            targets: vec![Some(ColorTargetState {
                format,
                blend: composite.then_some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                write_mask: ColorWrites::ALL,
            })],
            ..default()
        }),
        depth_stencil: composite.then(|| DepthStencilState {
            format: CORE_3D_DEPTH_FORMAT,
            depth_write_enabled: Some(false),
            depth_compare: Some(CompareFunction::GreaterEqual),
            stencil: StencilState::default(),
            bias: DepthBiasState::default(),
        }),
        multisample: MultisampleState {
            count: samples,
            ..default()
        },
        ..default()
    }
}

#[derive(Resource, Default)]
struct CloudDraw {
    active: Option<Composite>,
    uniform: UniformBuffer<CloudParams>,
    color_bind: Option<((BufferId, BufferId), BindGroup)>,
    composite_bind: Option<((BufferId, BufferId, TextureViewId), BindGroup)>,
}

struct Composite {
    view: RetainedViewEntity,
    mesh: (Entity, MainEntity),
    original_draw: DrawFunctionId,
    original_pipeline: CachedRenderPipelineId,
    bind_group: BindGroup,
}

fn cached_entry<K: Eq, V: Clone>(
    slot: &mut Option<(K, V)>,
    key: K,
    create: impl FnOnce() -> V,
) -> V {
    if let Some((cached, value)) = slot.as_ref()
        && *cached == key
    {
        return value.clone();
    }
    let value = create();
    *slot = Some((key, value.clone()));
    value
}

impl CloudPipelines {
    fn composite_id(
        &mut self,
        cache: &PipelineCache,
        key: (TextureFormat, u32),
    ) -> CachedRenderPipelineId {
        self.composite
            .iter()
            .find_map(|&(k, id)| (k == key).then_some(id))
            .unwrap_or_else(|| {
                let id = cache.queue_render_pipeline(pipeline(
                    self.composite_layout.clone(),
                    key.0,
                    key.1,
                    true,
                ));
                self.composite.push((key, id));
                id
            })
    }
}

#[expect(clippy::too_many_arguments, reason = "a render system's parameters")]
fn shade_cloud(
    view: ViewQuery<(
        &ExtractedView,
        &ViewUniformOffset,
        &ViewTarget,
        &Msaa,
        Option<&MainPassResolutionOverride>,
    )>,
    input: Res<CloudInput>,
    view_uniforms: Res<ViewUniforms>,
    mut cloud: ResMut<CloudDraw>,
    mut pipelines: ResMut<CloudPipelines>,
    mut phases: ResMut<ViewSortedRenderPhases<Transparent3d>>,
    functions: Res<DrawFunctions<Transparent3d>>,
    cache: Res<PipelineCache>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    mut textures: ResMut<TextureCache>,
    mut ctx: RenderContext,
) {
    let (view, offset, target, msaa, resolution_override) = view.into_inner();
    let Some((mesh, item)) = phases
        .get_mut(&view.retained_view_entity)
        .and_then(|phase| {
            phase
                .items
                .iter_mut()
                .find(|((_, entity), _)| *entity == input.entity)
        })
    else {
        return;
    };
    let composite_id =
        pipelines.composite_id(&cache, (target.main_texture_format(), msaa.samples()));
    let (Some(color), Some(_), Some(view_binding)) = (
        cache.get_render_pipeline(pipelines.color),
        cache.get_render_pipeline(composite_id),
        view_uniforms.uniforms.binding(),
    ) else {
        // The original cloud draw also covers the first frames while the pipelines compile.
        return;
    };
    let size = resolution_override.map_or(view.viewport.zw(), |resolution| **resolution);
    let texture = textures.get(
        &device,
        TextureDescriptor {
            label: Some("isolated cloud color"),
            size: Extent3d {
                width: size.x.div_ceil(2),
                height: size.y.div_ceil(2),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: CLOUD_COLOR_FORMAT,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        },
    );
    let cloud = &mut *cloud;
    cloud.uniform.set(input.params);
    cloud.uniform.write_buffer(&device, &queue);
    let uniform_binding = cloud.uniform.binding().expect("cloud uniform was written");
    let (Some(view_id), Some(uniform_id)) = (
        view_uniforms.uniforms.buffer().map(Buffer::id),
        cloud.uniform.buffer().map(Buffer::id),
    ) else {
        return;
    };
    let color_bind = cached_entry(&mut cloud.color_bind, (view_id, uniform_id), || {
        device.create_bind_group(
            "cloud color",
            &cache.get_bind_group_layout(&pipelines.color_layout),
            &BindGroupEntries::sequential((view_binding.clone(), uniform_binding.clone())),
        )
    });
    let composite_bind = cached_entry(
        &mut cloud.composite_bind,
        (view_id, uniform_id, texture.default_view.id()),
        || {
            device.create_bind_group(
                "cloud composite",
                &cache.get_bind_group_layout(&pipelines.composite_layout),
                &BindGroupEntries::sequential((
                    view_binding,
                    uniform_binding,
                    &texture.default_view,
                    &pipelines.sampler,
                )),
            )
        },
    );
    let diagnostics = ctx.diagnostic_recorder();
    let diagnostics = diagnostics.as_deref();
    let attachments = [Some(RenderPassColorAttachment {
        view: &texture.default_view,
        depth_slice: None,
        resolve_target: None,
        ops: Operations {
            load: LoadOp::Clear(wgpu::Color::TRANSPARENT),
            store: StoreOp::Store,
        },
    })];
    let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("isolated cloud color"),
        color_attachments: &attachments,
        ..default()
    });
    let span = diagnostics.pass_span(&mut pass, "isolated cloud color");
    pass.set_render_pipeline(color);
    pass.set_bind_group(0, &color_bind, &[offset.offset]);
    pass.draw(0..3, 0..1);
    span.end(&mut pass);
    drop(pass);

    cloud.active = Some(Composite {
        view: view.retained_view_entity,
        mesh: *mesh,
        original_draw: item.draw_function,
        original_pipeline: item.pipeline,
        bind_group: composite_bind,
    });
    item.draw_function = functions.read().id::<DrawComposite>();
    item.pipeline = composite_id;
}

fn restore_cloud_item(
    mut cloud: ResMut<CloudDraw>,
    mut phases: ResMut<ViewSortedRenderPhases<Transparent3d>>,
) {
    // Bevy retains this phase item across frames. Restore the material's original draw so each
    // view and frame can fall back to it independently.
    if let Some(active) = cloud.active.take()
        && let Some(item) = phases
            .get_mut(&active.view)
            .and_then(|phase| phase.items.get_mut(&active.mesh))
    {
        item.draw_function = active.original_draw;
        item.pipeline = active.original_pipeline;
    }
}

type DrawComposite = (SetItemPipeline, CompositeCloud);

struct CompositeCloud;

impl RenderCommand<Transparent3d> for CompositeCloud {
    type Param = SRes<CloudDraw>;
    type ViewQuery = &'static ViewUniformOffset;
    type ItemQuery = ();

    fn render<'w>(
        _: &Transparent3d,
        offset: ROQueryItem<'w, '_, Self::ViewQuery>,
        _: Option<ROQueryItem<'w, '_, Self::ItemQuery>>,
        cloud: SystemParamItem<'w, '_, Self::Param>,
        pass: &mut TrackedRenderPass<'w>,
    ) -> RenderCommandResult {
        let Some(active) = &cloud.into_inner().active else {
            return RenderCommandResult::Skip;
        };
        pass.set_bind_group(0, &active.bind_group, &[offset.offset]);
        pass.draw(0..3, 0..1);
        RenderCommandResult::Success
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cached_entry_reuses_matching_key_and_replaces_on_change() {
        let mut slot = None;
        let mut calls = 0;
        let a = cached_entry(&mut slot, 1, || {
            calls += 1;
            "one"
        });
        let b = cached_entry(&mut slot, 1, || {
            calls += 1;
            "again"
        });
        let c = cached_entry(&mut slot, 2, || {
            calls += 1;
            "two"
        });
        assert_eq!((a, b, c, calls), ("one", "one", "two", 2));
    }
}

//! Draws one texel of ground just after the globe appears ([`GroundWarmUp`]). Browsers' WebGL makes a
//! shader's machine code at its first draw, whenever it was linked, and this shader is the game's
//! longest: on a phone the first region's first frame waited for it so long that the browser took
//! the page's graphics away.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use bevy::ecs::system::StaticSystemParam;
use bevy::prelude::*;
use bevy::render::render_resource::*;
use bevy::render::{
    Extract, ExtractSchedule, RenderApp,
    globals::GlobalsBuffer,
    material_bind_groups::FallbackBuffer,
    render_asset::RenderAssets,
    renderer::{RenderContext, RenderDevice, RenderGraph, RenderGraphSystems},
    storage::GpuShaderBuffer,
};

use super::pages::Job;
use super::render::{DrawingPipeline, PaintParam, bind_jobs};
use super::select::{Tile, base_detail};
use super::{GroundWarmUp, GroundWarmUpStage, SAVED_FORMATS};
use crate::terrain::material::GroundPaint;

/// Render frames spent advertising [`GroundWarmUpStage::CompilingShader`] before issuing the
/// blocking first draw, so the main world can update the text and present a frame first.
const COMPILE_ANNOUNCE_FRAMES: u8 = 2;

/// Marker resource inserted in the main world when the render app's `first_draw` system is active.
#[derive(Resource, Default, Debug)]
pub struct GroundFirstDrawInstalled;

/// The paint to draw with, until it has been.
#[derive(Resource, Default)]
struct FirstDraw {
    paint: Option<GroundPaint>,
    done: Option<Arc<AtomicBool>>,
    stage: Option<Arc<AtomicU8>>,
    announce_frames: u8,
    drawn: bool,
}

impl FirstDraw {
    fn set_stage(&self, stage: GroundWarmUpStage) {
        if let Some(slot) = &self.stage {
            slot.store(stage as u8, Ordering::Release);
        }
    }
}

pub(super) fn add_first_draw(app: &mut App) {
    let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    render_app
        .init_resource::<FirstDraw>()
        .add_systems(ExtractSchedule, extract)
        .add_systems(
            RenderGraph,
            draw.in_set(RenderGraphSystems::Begin)
                .run_if(|first: Res<FirstDraw>| first.paint.is_some()),
        );
    app.init_resource::<GroundFirstDrawInstalled>();
}

fn extract(mut first: ResMut<FirstDraw>, warm_up: Extract<Option<Res<GroundWarmUp>>>) {
    let due = warm_up
        .as_deref()
        .filter(|warm_up| warm_up.due && !first.drawn);
    if first.paint.is_some() || due.is_some() {
        first.paint = due.map(|warm_up| warm_up.paint.clone());
        first.done = due.map(|warm_up| warm_up.drawn.clone());
        first.stage = due.map(|warm_up| warm_up.stage.clone());
        if due.is_none() {
            first.announce_frames = 0;
        }
    }
}

/// Draws the texel as soon as the pipeline and the paint's textures are there.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn draw(
    mut first: ResMut<FirstDraw>,
    pipeline: Res<DrawingPipeline>,
    cache: Res<PipelineCache>,
    buffers: Res<RenderAssets<GpuShaderBuffer>>,
    globals: Res<GlobalsBuffer>,
    device: Res<RenderDevice>,
    fallback: Res<FallbackBuffer>,
    param: StaticSystemParam<PaintParam>,
    mut ctx: RenderContext,
) {
    let (Some(paint), Some(render_pipeline), Some(globals)) = (
        &first.paint,
        cache.get_render_pipeline(pipeline.id),
        globals.buffer.binding(),
    ) else {
        first.set_stage(GroundWarmUpStage::BuildingPipeline);
        first.announce_frames = 0;
        return;
    };
    let Ok(paint) = paint.as_bind_group(
        &pipeline.paint,
        &device,
        &cache,
        &fallback,
        &buffers,
        &mut param.into_inner(),
    ) else {
        first.set_stage(GroundWarmUpStage::UploadingTextures);
        first.announce_frames = 0;
        return;
    };
    // Let the browser present the "Compiling..." line before the draw stalls the main thread.
    first.set_stage(GroundWarmUpStage::CompilingShader);
    if first.announce_frames < COMPILE_ANNOUNCE_FRAMES {
        first.announce_frames += 1;
        return;
    }
    // From a kilometre up, with pixels a milliradian wide.
    let (base_bias, _) = base_detail(
        cfg!(all(feature = "webgl", target_arch = "wasm32")),
        crate::region::worker::on_mobile(),
    );
    let lens = [base_bias as f32, 1e-3, 1e3, 1e3];
    let tile = Tile {
        level: 0,
        at: IVec2::ZERO,
    };
    let jobs = bind_jobs(
        &device,
        &cache,
        &pipeline,
        globals,
        lens,
        &[Job::new(tile, 0, 1)],
    );
    let targets = SAVED_FORMATS.map(|format| {
        device
            .create_texture(&TextureDescriptor {
                label: Some("ground warm-up"),
                size: Extent3d::default(),
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format,
                usage: TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            })
            .create_view(&TextureViewDescriptor::default())
    });
    let attachments = targets.each_ref().map(|view| {
        Some(RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: Operations::default(),
        })
    });
    let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("ground warm-up"),
        color_attachments: &attachments,
        ..default()
    });
    pass.set_render_pipeline(render_pipeline);
    pass.set_bind_group(0, &jobs, &[]);
    pass.set_bind_group(1, &paint.bind_group, &[]);
    pass.draw(0..3, 0..1);
    drop(pass);
    debug!("the ground's shader drawn once");
    if let Some(done) = first.done.take() {
        done.store(true, Ordering::Release);
    }
    *first = FirstDraw {
        paint: None,
        done: None,
        stage: None,
        announce_frames: 0,
        drawn: true,
    };
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::render::MainWorld;

    use super::*;

    #[test]
    fn the_paint_is_taken_once_due_until_drawn_or_the_warm_up_ends() {
        let mut render = World::new();
        render.init_resource::<FirstDraw>();
        let mut taken = |due: Option<bool>, drawn: bool| {
            let mut main = MainWorld::default();
            if let Some(due) = due {
                let paint = crate::terrain::material::default_ground_paint();
                main.insert_resource(GroundWarmUp {
                    paint,
                    due,
                    drawn: Arc::new(AtomicBool::new(false)),
                    stage: Arc::new(AtomicU8::new(GroundWarmUpStage::Starting as u8)),
                });
            }
            render.insert_resource(main);
            render.resource_mut::<FirstDraw>().drawn = drawn;
            render.run_system_once(extract).unwrap();
            let first = render.resource::<FirstDraw>();
            assert_eq!(first.paint.is_some(), first.done.is_some());
            assert_eq!(first.paint.is_some(), first.stage.is_some());
            first.paint.is_some()
        };
        assert!(!taken(None, false));
        assert!(!taken(Some(false), false), "the line isn't up yet");
        assert!(taken(Some(true), false));
        assert!(taken(Some(true), false), "still not drawn");
        assert!(!taken(None, false), "the warm-up has ended");
        assert!(!taken(Some(true), true), "once is enough");
    }
}

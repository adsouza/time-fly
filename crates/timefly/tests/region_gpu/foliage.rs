use super::plants::{PLANTS, plant_samples_wgsl};
use super::white_water::{wesl_const, wesl_fn};
use super::*;

/// The leaf-card scene [`foliage_prepass_draws_what_the_single_pass_drew`] renders: cards swayed,
/// turned, scaled and dropped by the curvature in the vertex stage, as `plants.wesl` does, with
/// an `@invariant` position.
const CARD_SCENE: &str = r#"
struct Scene {
    clip_from_world: mat4x4<f32>,
    eye: vec4<f32>,
    fade: vec4<f32>,
    capsule: vec4<f32>,
    time: vec4<f32>,
}
// origin.xyz, scale; yaw, tilt, seed, part; card, thin fade, -, -
struct Card {
    origin: vec4<f32>,
    turn: vec4<f32>,
    misc: vec4<f32>,
}
@group(0) @binding(0) var<uniform> scene: Scene;
@group(0) @binding(1) var<storage, read> cards: array<Card>;

struct CardVertex {
    @builtin(position) @invariant position: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) @interpolate(flat) id: u32,
}

@vertex
fn vertex(@builtin(vertex_index) v: u32, @builtin(instance_index) i: u32) -> CardVertex {
    let corner = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 1.0), vec2<f32>(0.0, 1.0),
    )[v];
    let c = cards[i];
    let sway = 0.03 * corner.y * corner.y * sin(TAU * fract(scene.time.x / 2.4 + c.turn.z / 16777216.0));
    let local = vec3<f32>(corner.x - 0.5 + sway, corner.y, 0.0);
    let cy = cos(c.turn.x);
    let sy = sin(c.turn.x);
    let ct = cos(c.turn.y);
    let st = sin(c.turn.y);
    let tilted = vec3<f32>(local.x, local.y * ct, local.y * st);
    let turned = vec3<f32>(tilted.x * cy + tilted.z * sy, tilted.y, -tilted.x * sy + tilted.z * cy);
    var world = c.origin.xyz + turned * c.origin.w;
    let d = world.xz - scene.eye.xz;
    world.y -= dot(d, d) / (2.0 * 6371000.0);
    var out: CardVertex;
    out.position = scene.clip_from_world * vec4<f32>(world, 1.0);
    out.world = world;
    out.uv = vec2<f32>(corner.x, 1.0 - corner.y);
    out.id = i + 1u;
    return out;
}

fn card_mask(in: CardVertex) -> u32 {
    let c = cards[in.id - 1u];
    return plant_samples(
        u32(c.turn.w), c.misc.x, in.uv, u32(c.turn.z), c.misc.y,
        in.world, scene.eye.xyz, in.position.xy, scene.fade, scene.capsule,
    );
}

fn id_colour(id: u32) -> vec4<f32> {
    return vec4<f32>(f32(id & 255u), f32((id >> 8u) & 255u), 0.0, 255.0) / 255.0;
}

struct Masked {
    @location(0) color: vec4<f32>,
    @builtin(sample_mask) mask: u32,
}
"#;

/// The old foliage pipeline's fragment: one pass, masked, depth written.
const CARD_MASKED: &str = r#"
@fragment
fn fragment(in: CardVertex) -> Masked {
    let mask = card_mask(in);
    if mask == 0u {
        discard;
    }
    var out: Masked;
    out.color = id_colour(in.id);
    out.mask = mask;
    return out;
}
"#;

/// The depth prepass's fragment: the same samples, depth only (no colour attachment).
const CARD_PREPASS: &str = r#"
struct PrepassOut {
    @builtin(sample_mask) mask: u32,
}

@fragment
fn fragment(in: CardVertex) -> PrepassOut {
    let mask = card_mask(in);
    if mask == 0u {
        discard;
    }
    var out: PrepassOut;
    out.mask = mask;
    return out;
}
"#;

/// Foliage's main pass after the prepass: no discard, no sample mask.
const CARD_SHADED: &str = r#"
@fragment
fn fragment(in: CardVertex) -> @location(0) vec4<f32> {
    return id_colour(in.id);
}
"#;

/// A far wall behind the cards, its colour 0xFFFF in the id channels.
const CARD_WALL: &str = r#"
@vertex
fn vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let xy = array<vec2<f32>, 3>(vec2<f32>(-1.0, -1.0), vec2<f32>(3.0, -1.0), vec2<f32>(-1.0, 3.0))[i];
    return vec4<f32>(xy, 1e-4, 1.0);
}

@fragment
fn fragment() -> @location(0) vec4<f32> {
    return vec4<f32>(1.0, 1.0, 0.0, 1.0);
}
"#;

/// Reads every sample of a 4× MSAA colour and depth target: per pixel the four colours' id
/// channels, then the four depths' bits.
const CARD_READBACK: &str = r#"
@group(0) @binding(0) var color_ms: texture_multisampled_2d<f32>;
@group(0) @binding(1) var depth_ms: texture_depth_multisampled_2d;
@group(0) @binding(2) var<storage, read_write> out: array<u32>;

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let size = textureDimensions(color_ms);
    if (id.x >= size.x || id.y >= size.y) {
        return;
    }
    let base = (id.y * size.x + id.x) * 8u;
    for (var s = 0u; s < 4u; s++) {
        let c = textureLoad(color_ms, vec2<i32>(id.xy), i32(s));
        out[base + s] = u32(round(c.r * 255.0)) | (u32(round(c.g * 255.0)) << 8u);
        out[base + 4u + s] = bitcast<u32>(textureLoad(depth_ms, vec2<i32>(id.xy), i32(s)));
    }
}
"#;

/// How a card scene is drawn: the old single masked pass after the wall (the terrain), or as the
/// region camera draws it now, a depth prepass of the cards in its own render pass, then the
/// main pass (loading that depth): the wall, then the shaded cards at `shaded_compare`.
#[derive(Copy, Clone, Debug)]
enum CardPasses {
    Single,
    Prepass {
        shaded_compare: wgpu::CompareFunction,
    },
}

/// Renders the card scene at 4× MSAA and returns every sample: per pixel 4 ids, then 4 depths.
fn render_cards(passes: CardPasses, scene: &[f32], cards: &[[f32; 4]], size: u32) -> Vec<u32> {
    let (device, queue) = gpu();
    let module = |label, fragment: &str| {
        device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(label),
            source: wgpu::ShaderSource::Wgsl(
                format!("{}\n{CARD_SCENE}\n{fragment}", plant_samples_wgsl()).into(),
            ),
        })
    };
    // Separate modules, as the game's passes are separately compiled shader-def variants.
    let masked_module = module("cards masked", CARD_MASKED);
    let prepass_module = module("cards prepass", CARD_PREPASS);
    let shaded_module = module("cards shaded", CARD_SHADED);
    let wall_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("wall"),
        source: wgpu::ShaderSource::Wgsl(CARD_WALL.into()),
    });
    let color_format = wgpu::TextureFormat::Rgba8Unorm;
    let depth_format = wgpu::TextureFormat::Depth32Float;
    let target = |format| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: size,
                height: size,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 4,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
    };
    let (color, depth) = (target(color_format), target(depth_format));
    let (color_view, depth_view) = (
        color.create_view(&Default::default()),
        depth.create_view(&Default::default()),
    );
    let colour_target = [Some(wgpu::ColorTargetState {
        format: color_format,
        blend: None,
        write_mask: wgpu::ColorWrites::ALL,
    })];
    let pipeline = |module: &wgpu::ShaderModule,
                    write_colour: bool,
                    write_depth: bool,
                    compare: wgpu::CompareFunction,
                    double_sided: bool| {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: wgpu::VertexState {
                module,
                entry_point: Some("vertex"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState {
                cull_mode: if double_sided {
                    None
                } else {
                    Some(wgpu::Face::Back)
                },
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: depth_format,
                depth_write_enabled: Some(write_depth),
                depth_compare: Some(compare),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: 4,
                ..Default::default()
            },
            fragment: Some(wgpu::FragmentState {
                module,
                entry_point: Some("fragment"),
                compilation_options: Default::default(),
                targets: if write_colour { &colour_target } else { &[] },
            }),
            multiview_mask: None,
            cache: None,
        })
    };
    use wgpu::CompareFunction::GreaterEqual;
    let wall = pipeline(&wall_module, true, true, GreaterEqual, true);
    let single = pipeline(&masked_module, true, true, GreaterEqual, true);
    let prepass = pipeline(&prepass_module, false, true, GreaterEqual, true);
    let shaded_compare = match passes {
        CardPasses::Prepass { shaded_compare } => shaded_compare,
        CardPasses::Single => GreaterEqual,
    };
    let shaded = pipeline(&shaded_module, true, false, shaded_compare, true);
    let scene_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("scene"),
        contents: bytemuck::cast_slice(scene),
        usage: wgpu::BufferUsages::UNIFORM,
    });
    let card_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("cards"),
        contents: bytemuck::cast_slice(cards),
        usage: wgpu::BufferUsages::STORAGE,
    });
    let group = |p: &wgpu::RenderPipeline| {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &p.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: scene_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: card_buf.as_entire_binding(),
                },
            ],
        })
    };
    let n_cards = (cards.len() / 3) as u32;
    let mut encoder = device.create_command_encoder(&Default::default());
    let depth_attachment = |load| {
        Some(wgpu::RenderPassDepthStencilAttachment {
            view: &depth_view,
            depth_ops: Some(wgpu::Operations {
                load,
                store: wgpu::StoreOp::Store,
            }),
            stencil_ops: None,
        })
    };
    let colour_attachment = [Some(wgpu::RenderPassColorAttachment {
        view: &color_view,
        depth_slice: None,
        resolve_target: None,
        ops: wgpu::Operations {
            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
            store: wgpu::StoreOp::Store,
        },
    })];
    let draw_cards = |p: &wgpu::RenderPipeline, pass: &mut wgpu::RenderPass| {
        pass.set_pipeline(p);
        pass.set_bind_group(0, &group(p), &[]);
        pass.draw(0..6, 0..n_cards);
    };
    // Reverse-Z: the depth clears to 0, infinitely far.
    let main_load = match passes {
        CardPasses::Single => wgpu::LoadOp::Clear(0.0),
        CardPasses::Prepass { .. } => {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("cards prepass"),
                color_attachments: &[],
                depth_stencil_attachment: depth_attachment(wgpu::LoadOp::Clear(0.0)),
                ..Default::default()
            });
            draw_cards(&prepass, &mut pass);
            wgpu::LoadOp::Load
        }
    };
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("cards main pass"),
            color_attachments: &colour_attachment,
            depth_stencil_attachment: depth_attachment(main_load),
            ..Default::default()
        });
        pass.set_pipeline(&wall);
        pass.draw(0..3, 0..1);
        match passes {
            CardPasses::Single => draw_cards(&single, &mut pass),
            CardPasses::Prepass { .. } => draw_cards(&shaded, &mut pass),
        }
    }
    // Drawn to the end before the compute pass reads it: the software Vulkan of Ubuntu 22.04
    // (Mesa 23.2's llvmpipe), which CI runs on, starts a compute pass on a target its threads are
    // still drawing, and the test then found 64-pixel tiles without some of their cards.
    queue.submit([encoder.finish()]);
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll");
    let mut encoder = device.create_command_encoder(&Default::default());
    // Every sample, by a compute pass.
    let read_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("card readback"),
        source: wgpu::ShaderSource::Wgsl(CARD_READBACK.into()),
    });
    let read_pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("card readback"),
        layout: None,
        module: &read_module,
        entry_point: Some("main"),
        compilation_options: Default::default(),
        cache: None,
    });
    let bytes = u64::from(size * size * 8 * 4);
    let out_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("samples"),
        size: bytes,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let map_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("samples readback"),
        size: bytes,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let read_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &read_pipeline.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&color_view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&depth_view),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: out_buf.as_entire_binding(),
            },
        ],
    });
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&read_pipeline);
        pass.set_bind_group(0, &read_group, &[]);
        pass.dispatch_workgroups(size.div_ceil(8), size.div_ceil(8), 1);
    }
    encoder.copy_buffer_to_buffer(&out_buf, 0, &map_buf, 0, bytes);
    queue.submit([encoder.finish()]);
    map_buf
        .slice(..)
        .map_async(wgpu::MapMode::Read, |r| r.expect("map"));
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll");
    bytemuck::cast_slice(&map_buf.slice(..).get_mapped_range().expect("mapped range")).to_vec()
}

/// M4 Task 13c: foliage's depth prepass (its own render pass, as Bevy's camera prepass) then the
/// main pass, the wall (the terrain) and the cards' shaded pass (depth test `Equal`, no depth
/// write, no discard, no sample mask; separately compiled shaders sharing an `@invariant`
/// position), leave every sample of a 4× MSAA target exactly as the old single masked pass did:
/// the same card (or the wall behind) and the same depth, in 250 overlapping, swaying leaf cards
/// round an eye whose near band and view capsule cut through them, using `plants.wesl`'s own
/// `plant_samples`. No holes (depth with the wall's colour), no halos (a card drawn over samples
/// it left). The test sees the hazard: the shaded pass at Bevy's `GreaterEqual` instead does draw
/// over samples it left.
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn foliage_prepass_draws_what_the_single_pass_drew() {
    use bevy::camera::{CameraProjection, PerspectiveProjection};
    use bevy::math::Vec4;
    use timefly::plants::PlantPart;
    use timefly::plants::material::{VIEW_CAPSULE_SHORT_M, plant_look};
    const SIZE: u32 = 256;
    let eye = Vec3::new(1_234.5, 310.25, -2_345.75);
    let clip_from_view = PerspectiveProjection {
        fov: 60f32.to_radians(),
        aspect_ratio: 1.0,
        near: 0.1,
        ..Default::default()
    }
    .get_clip_from_view();
    let view_from_world = bevy::prelude::Transform::from_translation(eye)
        .looking_to(Vec3::new(0.2, -0.3, -1.0), Vec3::Y)
        .to_matrix()
        .inverse();
    let fly = eye + Vec3::new(0.5, -1.0, -6.0);
    let look = plant_look();
    let mut scene: Vec<f32> = (clip_from_view * view_from_world).to_cols_array().to_vec();
    for v in [
        eye.extend(0.0),
        look.fade,
        fly.extend(VIEW_CAPSULE_SHORT_M),
        Vec4::new(1_234.567, 0.0, 0.0, 0.0),
    ] {
        scene.extend(v.to_array());
    }
    let mut rng = SplitMix(0x13C_CA4D);
    let mut cards: Vec<[f32; 4]> = Vec::new();
    for k in 0..250 {
        // Out to 25 m ahead, one in twenty within the near band's reach.
        let reach = if k % 20 == 0 { 1.6 } else { 25.0 };
        let ahead = Vec3::new(
            (rng.unit() - 0.5) * 1.2,
            (rng.unit() - 0.6) * 1.0,
            -rng.unit(),
        );
        let origin = eye + ahead.normalize() * (0.2 + reach * rng.unit()) - Vec3::Y * 0.2;
        let part = [
            PlantPart::Leaf,
            PlantPart::Frond,
            PlantPart::Grass,
            PlantPart::Bark,
        ][rng.below(4) as usize];
        let card = part == PlantPart::Leaf && rng.below(3) != 0;
        let thin = if rng.below(4) == 0 { rng.unit() } else { 1.0 };
        // Near the eye, small, so no one card fills the view.
        let scale = if reach < 2.0 {
            0.05 + 0.25 * rng.unit()
        } else {
            0.2 + 0.7 * rng.unit()
        };
        cards.push([origin.x, origin.y, origin.z, scale]);
        cards.push([
            std::f32::consts::TAU * rng.unit(),
            rng.unit() - 0.5,
            (rng.next() as u32 & 0xFF_FFFF) as f32,
            part as u8 as f32,
        ]);
        cards.push([f32::from(u8::from(card)), thin, 0.0, 0.0]);
    }
    let want = render_cards(CardPasses::Single, &scene, &cards, SIZE);
    let pixels = (SIZE * SIZE) as usize;
    // Not vacuous: cards cover much of the view, in many layers, with partly covered pixels.
    let ids = |s: &[u32], p: usize| s[8 * p..8 * p + 4].to_vec();
    let (mut card_samples, mut mixed) = (0, 0);
    for p in 0..pixels {
        let i = ids(&want, p);
        card_samples += i.iter().filter(|&&id| id != 0xFFFF && id != 0).count();
        let distinct: std::collections::HashSet<u32> = i.into_iter().collect();
        mixed += usize::from(distinct.len() > 1);
    }
    println!(
        "{card_samples} card samples of {}; {mixed} mixed pixels",
        4 * pixels
    );
    assert!(
        card_samples > pixels && card_samples < 4 * pixels * 9 / 10 && mixed > pixels / 50,
        "{card_samples} {mixed}"
    );
    let got = render_cards(
        CardPasses::Prepass {
            shaded_compare: wgpu::CompareFunction::Equal,
        },
        &scene,
        &cards,
        SIZE,
    );
    let differ = (0..pixels).filter(|&p| got[8 * p..8 * p + 8] != want[8 * p..8 * p + 8]);
    let first: Vec<usize> = differ.take(5).collect();
    assert!(
        first.is_empty(),
        "pixels {first:?} differ, e.g. prepass {:?} vs single {:?}",
        &got[8 * first[0]..8 * first[0] + 8],
        &want[8 * first[0]..8 * first[0] + 8]
    );
    // The hazard is real: at `GreaterEqual`, the shaded pass draws over samples it left.
    let halo = render_cards(
        CardPasses::Prepass {
            shaded_compare: wgpu::CompareFunction::GreaterEqual,
        },
        &scene,
        &cards,
        SIZE,
    );
    let halos = (0..4 * pixels)
        .filter(|&k| halo[8 * (k / 4) + k % 4] != want[8 * (k / 4) + k % 4])
        .count();
    println!("{halos} samples differ with the shaded pass at GreaterEqual");
    assert!(halos > pixels / 50, "{halos}");
}

/// The tuft scene [`a_blade_shows_the_side_that_faces_the_eye`] draws: a grass tuft's own mesh,
/// swayed and placed by `plants.wesl`, red where a sheet's front shows and green where its back
/// does. `CLIP` is the clip position of `local`.
const TUFT_SCENE: &str = r#"
struct Scene {
    view_from_world: mat4x4<f32>,
    clip_from_view: mat4x4<f32>,
    clip_from_world: mat4x4<f32>,
    world_from_local: mat4x4<f32>,
    eye: vec4<f32>,
    // The time (s), the sway's amplitude, the Earth's radius (m).
    look: vec4<f32>,
}
@group(0) @binding(0) var<uniform> scene: Scene;

@vertex
fn vertex(@location(0) position: vec3<f32>, @location(1) sway: f32) -> @builtin(position) vec4<f32> {
    let bend = sway_offset(scene.look.x, 7u, sway, scene.look.y);
    let local = position + vec3<f32>(bend.x, 0.0, bend.y);
    return CLIP;
}

@fragment
fn fragment(@builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    return select(vec4<f32>(0.0, 1.0, 0.0, 1.0), vec4<f32>(1.0, 0.0, 0.0, 1.0), front);
}
"#;

/// Draws a tuft (`vertices`: position and sway weight) in each of `scenes` with the clip position
/// `clip`, and returns how many pixels show a sheet's front and its back.
fn draw_tuft(clip: &str, vertices: &[[f32; 4]], scenes: &[Vec<f32>]) -> [usize; 2] {
    const SIZE: u32 = 512;
    let (device, queue) = gpu();
    let mut source = format!(
        "{}\n{}\n",
        wesl_const(PLANTS, "TAU"),
        wesl_const(PLANTS, "SWAY_SALT")
    );
    for f in ["pcg", "sway_offset", "plant_from_eye", "clip_from_eye"] {
        source += &format!("{}\n", wesl_fn(PLANTS, f));
    }
    source += &TUFT_SCENE.replace("CLIP", clip);
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("tuft"),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    });
    let target = |format, usage| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: SIZE,
                height: SIZE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | usage,
            view_formats: &[],
        })
    };
    let colour_format = wgpu::TextureFormat::Rgba8Unorm;
    let depth_format = wgpu::TextureFormat::Depth32Float;
    let colour = target(colour_format, wgpu::TextureUsages::COPY_SRC);
    let depth = target(depth_format, wgpu::TextureUsages::empty());
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("tuft"),
        layout: None,
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vertex"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: 16,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32],
            })],
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: depth_format,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::GreaterEqual),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fragment"),
            compilation_options: Default::default(),
            targets: &[Some(colour_format.into())],
        }),
        multiview_mask: None,
        cache: None,
    });
    let vertex_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("tuft"),
        contents: bytemuck::cast_slice(vertices),
        usage: wgpu::BufferUsages::VERTEX,
    });
    let bytes = u64::from(SIZE * SIZE * 4);
    let pixels = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("tuft pixels"),
        size: bytes,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let [colour_view, depth_view] = [&colour, &depth].map(|t| t.create_view(&Default::default()));
    let mut shown = [0; 2];
    for scene in scenes {
        let scene_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("scene"),
            contents: bytemuck::cast_slice(scene),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: scene_buf.as_entire_binding(),
            }],
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("tuft"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &colour_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(0.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.set_vertex_buffer(0, vertex_buf.slice(..));
            pass.draw(0..vertices.len() as u32, 0..1);
        }
        encoder.copy_texture_to_buffer(
            colour.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &pixels,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(SIZE * 4),
                    rows_per_image: None,
                },
            },
            colour.size(),
        );
        queue.submit([encoder.finish()]);
        pixels
            .slice(..)
            .map_async(wgpu::MapMode::Read, |r| r.expect("map"));
        device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("poll");
        let mapped = pixels.slice(..).get_mapped_range().expect("mapped range");
        for pixel in mapped.as_chunks::<4>().0 {
            shown[0] += usize::from(pixel[0] > 0);
            shown[1] += usize::from(pixel[1] > 0);
        }
        drop(mapped);
        pixels.unmap();
    }
    shown
}

/// A grass blade is two sheets a hair apart, each facing out, and the far one shows its unlit
/// back: whichever way a blade sways, the eye must see the near one. Checked on every grass tuft,
/// 3,525 m up and 9 km from the render origin, where heights move in steps of a quarter of a
/// millimetre: `plants.wesl`'s positions from the eye show no more of the far sheets than the
/// slivers past a blade's edge that show beside the render origin, where every position is fine;
/// the render-space positions they replaced let far sheets through.
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn a_blade_shows_the_side_that_faces_the_eye() {
    use bevy::camera::{CameraProjection, PerspectiveProjection};
    use bevy::math::Mat4;
    use bevy::mesh::{Mesh, VertexAttributeValues};
    use timefly::plants::material::plant_look;
    use timefly::plants::meshes::plant_meshes;
    use timefly::scene::PlantLod;
    use timefly_core::vegetation::kinds::PlantKind;
    let look = plant_look();
    let clip_from_view = PerspectiveProjection {
        fov: 30f32.to_radians(),
        aspect_ratio: 1.0,
        near: 0.1,
        ..Default::default()
    }
    .get_clip_from_view();
    let mut shares = Vec::new();
    for tuft in plant_meshes(PlantKind::GrassTuft, PlantLod::Full) {
        let mesh = tuft.foliage.expect("blades");
        let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("positions");
        };
        let Some(VertexAttributeValues::Float32x4(colours)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("colours");
        };
        let vertices: Vec<[f32; 4]> = mesh
            .indices()
            .expect("indices")
            .iter()
            .map(|i| {
                let [x, y, z] = positions[i];
                [x, y, z, colours[i][1]]
            })
            .collect();
        let scenes = |place: Vec3| -> Vec<Vec<f32>> {
            let mut rng = SplitMix(0x001E_AF5E);
            let mut scene = |k: u8| -> Vec<f32> {
                let height = 0.3 + 0.5 * rng.unit();
                let base = place + Vec3::new(rng.unit(), rng.unit(), rng.unit());
                let turn = std::f32::consts::TAU * rng.unit();
                let aside = Vec3::new(turn.cos(), 0.3 + 0.7 * rng.unit(), turn.sin()).normalize();
                let eye = base + aside * (2.0 + 2.0 * rng.unit());
                let world_from_local = Mat4::from_translation(base)
                    * Mat4::from_rotation_y(std::f32::consts::TAU * rng.unit())
                    * Mat4::from_scale(Vec3::splat(height));
                let view_from_world = bevy::prelude::Transform::from_translation(eye)
                    .looking_at(base + Vec3::Y * (0.5 * height), Vec3::Y)
                    .to_matrix()
                    .inverse();
                let time = 100.0 + f32::from(k) * 0.37;
                [
                    view_from_world,
                    clip_from_view,
                    clip_from_view * view_from_world,
                    world_from_local,
                ]
                .iter()
                .flat_map(|m| m.to_cols_array())
                .chain(eye.extend(0.0).to_array())
                .chain([time, look.sway.x, look.sway.y, 0.0])
                .collect()
            };
            (0..24).map(&mut scene).collect()
        };
        let share = |clip: &str, place: Vec3| {
            let [front, back] = draw_tuft(clip, &vertices, &scenes(place));
            assert!(front > 20_000, "{front} pixels of grass");
            back as f32 / (front + back) as f32
        };
        let from_eye = "clip_from_eye(plant_from_eye(scene.world_from_local, local, \
                        scene.eye.xyz, scene.look.z), scene.view_from_world, scene.clip_from_view)";
        let render_space =
            "scene.clip_from_world * (scene.world_from_local * vec4<f32>(local, 1.0))";
        let mountain = Vec3::new(8_900.0, 3_525.0, -8_700.0);
        shares.push([
            share(from_eye, mountain),
            share(render_space, Vec3::ZERO),
            share(render_space, mountain),
        ]);
    }
    println!("the grass's backs: {shares:?}");
    for [from_eye, exact, _] in &shares {
        assert!(*exact < 0.03, "{exact} of the grass is slivers of its back");
        assert!(
            (from_eye - exact).abs() < 0.003,
            "{from_eye} of the grass shows its back, not {exact}"
        );
    }
    let hazard = shares.iter().map(|s| s[2] - s[1]).fold(0.0, f32::max);
    assert!(hazard > 0.03, "no hazard to see: {hazard}");
}

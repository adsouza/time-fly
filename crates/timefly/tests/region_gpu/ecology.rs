use super::morph::rough_field;
use super::white_water::wesl_fn;
use super::*;
use timefly_core::region::grid::ecology_shore;
use timefly_core::region::shore::{SHORE_STEPS, ShoreLevels};

// ---------------------------------------------------------------------------------------------
// The ecology texture (M4 Task 3), as the terrain's fragment reads its tints and the shore's ground

const TERRAIN: &str = include_str!("../../assets/shaders/terrain.wesl");

const ECOLOGY_ENTRY: &str = r#"
@group(0) @binding(0) var ecology: texture_2d<f32>;
@group(0) @binding(1) var<storage, read> field: vec4<f32>;          // (size, spacing, res, 0)
@group(0) @binding(2) var<storage, read> queries: array<vec4<f32>>;  // (local x, z, 0, 0)
@group(0) @binding(3) var<storage, read_write> out: array<array<f32, 5>>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let n = id.x;
    if (n >= arrayLength(&queries)) {
        return;
    }
    let tints = field_tints(ecology, field, queries[n].xy);
    let shore = field_shore_shares(ecology, field, queries[n].xy);
    out[n] = array<f32, 5>(tints.x, tints.y, shore.x, shore.y, shore.z);
}
"#;

/// `terrain.wesl`'s `field_tints` and `field_shore_shares`, cut from the shipped shader, read the
/// shell's `ecology_image` (`Rgba8Unorm`, `textureLoad`) as the Rust bilinear of the riparian
/// weight (byte 0 / 255), the mangrove share (`ecology_mangrove`), and the shore's rock, shingle
/// and presence (`ecology_shore`), at random points over the field and past its edges (clamped
/// like the surface codes).
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_ecology_tints_match_rust() {
    use timefly::terrain::material::ecology_image;
    use timefly_core::region::grid::ecology_mangrove;
    let res = 41u32;
    let size_m = REGION_SIZE_M;
    let mut field = rough_field(res, size_m, 3);
    let mut rng = SplitMix(17);
    for e in field.ecology_mut().iter_mut() {
        *e = [0; 4].map(|_| (rng.unit() * 255.0) as u8);
    }
    let spacing = size_m / f64::from(res - 1);
    let rust = |x: f32, z: f32, tint: fn([u8; 4]) -> f32| -> f32 {
        let last = (res - 1) as f32;
        let u = ((x + size_m as f32 * 0.5) / spacing as f32).clamp(0.0, last);
        let v = ((z + size_m as f32 * 0.5) / spacing as f32).clamp(0.0, last);
        let (c0, r0) = (u.floor().min(last - 1.0), v.floor().min(last - 1.0));
        let (fu, fv) = (u - c0, v - r0);
        let at = |r: f32, c: f32| tint(field.ecology()[(r as u32 * res + c as u32) as usize]);
        let top = at(r0, c0) + (at(r0, c0 + 1.0) - at(r0, c0)) * fu;
        let bottom = at(r0 + 1.0, c0) + (at(r0 + 1.0, c0 + 1.0) - at(r0 + 1.0, c0)) * fu;
        top + (bottom - top) * fv
    };
    let queries: Vec<[f32; 4]> = (0..4096)
        .map(|_| {
            let span = size_m as f32 * 1.1;
            [
                (rng.unit() - 0.5) * span,
                (rng.unit() - 0.5) * span,
                0.0,
                0.0,
            ]
        })
        .collect();

    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface: None,
        force_fallback_adapter: false,
        apply_limit_buckets: false,
    }))
    .expect("a GPU adapter");
    let (device, queue) =
        block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).expect("device");
    let image = ecology_image(&field);
    let texture = device.create_texture_with_data(
        &queue,
        &wgpu::TextureDescriptor {
            label: Some("ecology"),
            size: wgpu::Extent3d {
                width: res,
                height: res,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        },
        wgpu::util::TextureDataOrder::LayerMajor,
        image.data.as_ref().expect("image data"),
    );
    let view = texture.create_view(&Default::default());
    let src = format!(
        "{}\n{}\n{}\n{}\n{ECOLOGY_ENTRY}",
        wesl_fn(TERRAIN, "ecology_tints"),
        wesl_fn(TERRAIN, "field_tints"),
        wesl_fn(TERRAIN, "shore_shares"),
        wesl_fn(TERRAIN, "field_shore_shares")
    );
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("ecology tints"),
        source: wgpu::ShaderSource::Wgsl(src.into()),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("ecology tints"),
        layout: None,
        module: &module,
        entry_point: Some("main"),
        compilation_options: Default::default(),
        cache: None,
    });
    let field_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("field"),
        contents: bytemuck::cast_slice(&[size_m as f32, spacing as f32, res as f32, 0.0]),
        usage: wgpu::BufferUsages::STORAGE,
    });
    let query_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("queries"),
        contents: bytemuck::cast_slice(&queries),
        usage: wgpu::BufferUsages::STORAGE,
    });
    let bytes = (queries.len() * size_of::<[f32; 5]>()) as u64;
    let out_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("out"),
        size: bytes,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let read_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("readback"),
        size: bytes,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: field_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: query_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: out_buf.as_entire_binding(),
            },
        ],
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups((queries.len() as u32).div_ceil(64), 1, 1);
    }
    encoder.copy_buffer_to_buffer(&out_buf, 0, &read_buf, 0, bytes);
    queue.submit([encoder.finish()]);
    read_buf
        .slice(..)
        .map_async(wgpu::MapMode::Read, |r| r.expect("map"));
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll");
    let got: Vec<[f32; 5]> =
        bytemuck::cast_slice(&read_buf.slice(..).get_mapped_range().expect("mapped range"))
            .to_vec();
    let mut worst = 0.0f32;
    for (q, g) in queries.iter().zip(&got) {
        let want = [
            rust(q[0], q[1], |e| f32::from(e[0]) / 255.0),
            rust(q[0], q[1], |e| ecology_mangrove(e[1])),
            rust(q[0], q[1], |e| share(e, |s| s.rock)),
            rust(q[0], q[1], |e| share(e, |s| s.shingle)),
            rust(q[0], q[1], |e| share(e, |_| SHORE_STEPS)),
        ];
        for (g, want) in g.iter().zip(want) {
            worst = worst.max((g - want).abs());
            assert!(
                (g - want).abs() <= 1e-5,
                "({}, {}): gpu {g}, rust {want}",
                q[0],
                q[1]
            );
        }
    }
    println!("{} ecology reads match, worst {worst:e}", queries.len());
}

/// The share of a shore's texel that `of` reads from its ecology bytes.
fn share(e: [u8; 4], of: fn(ShoreLevels) -> u8) -> f32 {
    ecology_shore(e[1]).map_or(0.0, |s| f32::from(of(s)) / f32::from(SHORE_STEPS))
}

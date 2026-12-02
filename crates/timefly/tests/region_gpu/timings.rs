use super::*;

/// A full-screen triangle whose fragments each run a long dependent loop: a pass with a known,
/// sizeable GPU cost.
const BUSY_PASS: &str = r#"
@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let x = f32((i << 1u) & 2u);
    let y = f32(i & 2u);
    return vec4<f32>(x * 2.0 - 1.0, y * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    var v = p.x * 0.001 + p.y * 0.002;
    for (var k = 0; k < 128; k++) {
        v = fract(sin(v * 12.9898 + f32(k)) * 43758.5453);
    }
    return vec4<f32>(v, v, v, 1.0);
}
"#;

/// Submit a frame without harvesting it. Each element describes one busy pass and optionally
/// records its end independently of the timer's marker passes.
fn submit_frame(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    timer: &mut timefly::diagnostics::gpu_time::GpuTimer,
    pipeline: &wgpu::RenderPipeline,
    view: &wgpu::TextureView,
    queries: &wgpu::QuerySet,
    pass_end_queries: &[Option<u32>],
) -> bool {
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    timer.begin(&mut encoder);
    for &stamp in pass_end_queries {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("busy"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: stamp.map(|index| wgpu::RenderPassTimestampWrites {
                query_set: queries,
                beginning_of_pass_write_index: None,
                end_of_pass_write_index: Some(index),
            }),
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(pipeline);
        pass.draw(0..3, 0..1);
    }
    let timed = timer.end(
        &mut encoder,
        device,
        &[(view, wgpu::TextureFormat::Rgba8Unorm)],
    );
    queue.submit([encoder.finish()]);
    timer.submitted(queue);
    timed
}

/// Read the reference timestamps after the workload has completed.
fn reference_timestamps(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    queries: &wgpu::QuerySet,
) -> [u64; 4] {
    let resolve = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("busy pass timestamps"),
        size: 32,
        usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let read = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("busy pass readback"),
        size: 32,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    encoder.resolve_query_set(queries, 0..4, &resolve, 0);
    encoder.copy_buffer_to_buffer(&resolve, 0, &read, 0, 32);
    queue.submit([encoder.finish()]);
    read.slice(..).map_async(wgpu::MapMode::Read, |r| {
        r.expect("reference timestamps map")
    });
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll");
    bytemuck::pod_read_unaligned(
        &read
            .slice(..)
            .get_mapped_range()
            .expect("mapped timestamps"),
    )
}

/// Check marker coverage, non-overlapping spans and recovery after an untimed frame using
/// timestamp queries on the very same submissions as the timer.
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn the_gpu_frame_time_is_measured_on_this_gpu() {
    use timefly::diagnostics::gpu_time::GpuTimer;
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface: None,
        force_fallback_adapter: false,
        apply_limit_buckets: false,
    }))
    .expect("a GPU adapter");
    println!("adapter: {:?}", adapter.get_info());
    assert!(
        adapter.features().contains(wgpu::Features::TIMESTAMP_QUERY),
        "this adapter offers no TIMESTAMP_QUERY: the game reports `gpu time: unavailable` here"
    );
    let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        required_features: wgpu::Features::TIMESTAMP_QUERY,
        ..Default::default()
    }))
    .expect("device");
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("busy pass"),
        source: wgpu::ShaderSource::Wgsl(BUSY_PASS.into()),
    });
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("busy pass"),
        layout: None,
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs"),
            compilation_options: Default::default(),
            targets: &[Some(format.into())],
        }),
        multiview_mask: None,
        cache: None,
    });
    let view = device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("busy target"),
            size: wgpu::Extent3d {
                width: 1024,
                height: 1024,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        })
        .create_view(&wgpu::TextureViewDescriptor::default());
    use timefly::diagnostics::gpu_time::RING;
    let queries = device.create_query_set(&wgpu::QuerySetDescriptor {
        label: Some("independent busy pass ends"),
        ty: wgpu::QueryType::Timestamp,
        count: 4,
    });
    let mut timer = GpuTimer::new(&device, queue.get_timestamp_period());
    let submit = |t: &mut GpuTimer, stamps: &[Option<u32>]| {
        submit_frame(&device, &queue, t, &pipeline, &view, &queries, stamps)
    };
    let wait = || {
        device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("poll");
    };

    // Query 0 precedes the primer's end. Wait so the next frame's work starts from idle.
    assert!(submit(&mut timer, &[Some(0)]));
    wait();
    assert!(submit(
        &mut timer,
        &[Some(1), None, None, None, None, None, None, Some(2)]
    ));
    for _ in 2..RING {
        assert!(submit(&mut timer, &[None; 4]));
    }
    // Withhold harvest even if every callback has finished. The ring is now full on any GPU.
    assert!(!submit(&mut timer, &[Some(3)]));
    wait();
    // Resolve any slots that finished during the burst. This frame also has no free slot.
    assert!(!submit(&mut timer, &[]));
    wait();
    let readings = timer.harvest();
    assert_eq!(readings.len(), RING);
    assert_eq!(readings[0], None);
    let measured: Vec<f32> = readings[1..]
        .iter()
        .map(|r| r.expect("consecutive frames"))
        .collect();
    assert!(measured.iter().all(|ms| ms.is_finite() && *ms > 0.0));

    let [primer, first, last, after] = reference_timestamps(&device, &queue, &queries);
    assert!(0 < primer && primer <= first && first < last && last <= after);
    let ms = |ticks: u64| ticks as f64 * f64::from(queue.get_timestamp_period()) / 1e6;
    // The frame must cover the work between its own first and last busy pass ends.
    assert!(
        measured[0] >= ms(last - first) as f32,
        "{measured:?}, busy span {} ms",
        ms(last - first)
    );
    // Consecutive spans cannot double-count time. The first valid frame starts after
    // the primer, and every valid frame ends before the untimed frame finishes.
    let total: f64 = measured.iter().copied().map(f64::from).sum();
    assert!(
        total <= ms(after - primer) * (1.0 + f64::from(f32::EPSILON)),
        "reported {total} ms in {} ms",
        ms(after - primer)
    );

    // The first timed frame after the gap has no predecessor. Its end links the next one.
    for _ in 0..3 {
        assert!(submit(&mut timer, &[None]));
        wait();
    }
    let resumed = timer.harvest();
    assert_eq!(resumed.len(), 2);
    assert_eq!(resumed[0], None);
    assert!(resumed[1].is_some_and(|ms| ms.is_finite() && ms > 0.0));
}

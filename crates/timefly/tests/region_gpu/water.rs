use super::ground::gorge_grid;
use super::morph::{MORPH_ORIGINS, cdlod_wgsl, render_origin, rough_field, ulp};
use super::*;

// ---------------------------------------------------------------------------------------------
// The water texture (Task 7), as the water shader (Task 8) reads it

const WATER_ENTRY: &str = r#"
@group(0) @binding(0) var water: texture_2d<u32>;
@group(0) @binding(1) var<storage, read_write> out: array<vec4<f32>>; // two per texel

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let size = textureDimensions(water);
    if (id.x >= size.x || id.y >= size.y) {
        return;
    }
    let w = textureLoad(water, vec2<i32>(id.xy), 0);
    let river = unpack2x16float(w.z); // (ribbon, offset)
    let flow = unpack2x16float(w.w);  // (+x, +z)
    let n = (id.y * size.x + id.x) * 2u;
    out[n] = vec4<f32>(bitcast<f32>(w.x), bitcast<f32>(w.y), river.x, river.y);
    out[n + 1u] = vec4<f32>(flow.x, flow.y, 0.0, 0.0);
}
"#;

/// `water_image`'s `Rgba32Uint` texels decode on the GPU, with `bitcast` and
/// `unpack2x16float`, to the grid's level, `level − height`, ribbon, offset and flow `(east,
/// −north)` in each texel's own frame: the layout the water shader reads.
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn the_water_texture_decodes_on_the_gpu() {
    use timefly::terrain::material::water_image;
    use timefly_core::region::grid::RIVER_NONE;
    use timefly_worldgen::generate::water::{decode_river, encode_river};
    let res = 37;
    let mut field = rough_field(res, REGION_SIZE_M, 11);
    let mut rng = SplitMix(5);
    for i in 0..(res * res) as usize {
        let h = field.elevation_m()[i];
        // A third dry, a third standing water, a third rivers.
        match i % 3 {
            0 => field.water_level_m_mut()[i] = h - 64.0,
            1 => field.water_level_m_mut()[i] = h + 300.0 * rng.unit(),
            _ => {
                field.water_level_m_mut()[i] = h + 4.0 * rng.unit();
                field.river_mut()[i] = encode_river(
                    200.0 * (rng.unit() - 0.5),
                    6.0 * (rng.unit() - 0.5),
                    6.0 * (rng.unit() - 0.5),
                    300.0 * (rng.unit() - 0.5),
                );
            }
        }
    }
    assert!(field.river().contains(&RIVER_NONE));
    let image = water_image(&field);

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
    let texture = device.create_texture_with_data(
        &queue,
        &wgpu::TextureDescriptor {
            label: Some("water"),
            size: wgpu::Extent3d {
                width: res,
                height: res,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba32Uint,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        },
        wgpu::util::TextureDataOrder::LayerMajor,
        image.data.as_ref().expect("image data"),
    );
    let view = texture.create_view(&Default::default());
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("water decode"),
        source: wgpu::ShaderSource::Wgsl(WATER_ENTRY.into()),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("water decode"),
        layout: None,
        module: &module,
        entry_point: Some("main"),
        compilation_options: Default::default(),
        cache: None,
    });
    let bytes = u64::from(res * res) * 32;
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
                resource: out_buf.as_entire_binding(),
            },
        ],
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups(res.div_ceil(8), res.div_ceil(8), 1);
    }
    encoder.copy_buffer_to_buffer(&out_buf, 0, &read_buf, 0, bytes);
    queue.submit([encoder.finish()]);
    read_buf
        .slice(..)
        .map_async(wgpu::MapMode::Read, |r| r.expect("map"));
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll");
    let got: Vec<f32> =
        bytemuck::cast_slice(&read_buf.slice(..).get_mapped_range().expect("mapped range"))
            .to_vec();

    for i in 0..(res * res) as usize {
        let g = &got[i * 8..i * 8 + 8];
        let level = field.water_level_m()[i];
        let [ribbon, east, north, offset] = decode_river(field.river()[i]);
        assert_eq!(g[0].to_bits(), level.to_bits(), "texel {i} level");
        assert_eq!(g[1], level - field.elevation_m()[i], "texel {i} thickness");
        assert_eq!(
            [g[2], g[3]],
            [ribbon, offset],
            "texel {i} ribbon and offset"
        );
        assert_eq!([g[4], g[5]], [east, -north], "texel {i} flow");
    }
    println!("{} water texels decode on the GPU", res * res);
}

// ---------------------------------------------------------------------------------------------
// The water shader's sampler (Task 8)

const WATER_PARITY_ENTRY: &str = r#"
@group(0) @binding(0) var<storage, read> terrain: TerrainBuffer;
@group(0) @binding(1) var inner_water: texture_2d<u32>;
@group(0) @binding(2) var apron_water: texture_2d<u32>;
// (render x, z, LOD, DRAWN or SURVEYED, height)
@group(0) @binding(3) var<storage, read> queries: array<vec4<f32>>;
// Two per query: (level, thickness, ribbon, 0), then (flow, the local xz looked up). SURVEYED:
// (whether a waterfall's survey lies there, thickness, nearest water, relief share), then the same.
@group(0) @binding(4) var<storage, read_write> out: array<vec4<f32>>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let n = id.x;
    if (n >= arrayLength(&queries)) {
        return;
    }
    // As water.wesl does: a render-space position, looked up at its region-local xz, or from the
    // render origin as its fragments are (`DRAWN`).
    let local = to_local(terrain.params, queries[n].xy);
    var w = blended_water(inner_water, apron_water, terrain.params, local);
    if queries[n].z < -1.5 {
        let falls = falls_water(local);
        out[2u * n] = vec4<f32>(f32(falls.found), falls.thickness, falls.nearest, falls.relief);
        out[2u * n + 1u] = vec4<f32>(falls.flow, local);
        return;
    }
    if queries[n].z < 0.0 {
        w = blended_water_from(
            inner_water, apron_water, terrain.params, origin_local(terrain.params), queries[n].xy,
        );
    }
    let cell = vec2<u32>(round((local - vec2<f32>(terrain.params.lattice.y)) / terrain.params.lattice.x));
    let height = river_surface(inner_water, terrain.params, cell, u32(queries[n].z), queries[n].w, queries[n].w + 4.0);
    out[2u * n] = vec4<f32>(w.level, w.thickness, w.ribbon, height);
    out[2u * n + 1u] = vec4<f32>(w.flow, local);
}
"#;

/// In a query's LOD: read the water as a fragment does.
const DRAWN: f32 = -1.0;

/// In a query's LOD: read a great waterfall's survey (`falls_water`).
const SURVEYED: f32 = -2.0;

/// Points checked per case.
const WATER_POINTS: usize = 4_096;

/// A field's water texture on the GPU, as the shell uploads it.
fn water_texture(device: &wgpu::Device, queue: &wgpu::Queue, field: &Field) -> wgpu::TextureView {
    let image = timefly::terrain::material::inner_water_image(field);
    let texture = device.create_texture_with_data(
        queue,
        &wgpu::TextureDescriptor {
            label: Some("water"),
            size: wgpu::Extent3d {
                width: field.res(),
                height: field.res(),
                depth_or_array_layers: 1,
            },
            mip_level_count: image.texture_descriptor.mip_level_count,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba32Uint,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        },
        wgpu::util::TextureDataOrder::LayerMajor,
        image.data.as_ref().expect("image data"),
    );
    texture.create_view(&Default::default())
}

/// Random water over `rough_field` terrain: inside `calm_m` (max(|x|, |z|)) a mix of dry
/// texels, standing water and two rivers 1.5 km apart converging side by side (opposite offset
/// signs across the divide, the crossing guard's case), plus scattered river texels with random
/// offsets; from `calm_m` to `still_m` one uniform lake, so the blend between the fields mixes
/// equal values and only the blend's arithmetic is compared there; beyond `still_m` random
/// again. (A field's rivers meander nowhere: only the sampler is under test.)
fn wet_rough_field(res: u32, size_m: f64, seed: u64, calm_m: f64, still_m: f64) -> Field {
    use timefly_core::region::grid::encode_river;
    let mut field = rough_field(res, size_m, seed);
    let mut rng = SplitMix(seed ^ 0xAB);
    let (west, east) = (1_234.5, 2_734.5);
    for row in 0..res {
        for col in 0..res {
            let i = (row * res + col) as usize;
            let (x, z) = field.local_of(row, col);
            let a = x.abs().max(z.abs());
            let h = field.elevation_m()[i];
            if (calm_m..still_m).contains(&a) {
                field.elevation_m_mut()[i] = 30.0;
                field.water_level_m_mut()[i] = 40.0;
                continue;
            }
            let near = (x - west).abs().min((x - east).abs());
            if near < 1_500.0 {
                let o = if x < (west + east) / 2.0 {
                    x - west
                } else {
                    x - east
                } as f32;
                let half = 4.0 + 30.0 * rng.unit();
                field.water_level_m_mut()[i] = h + 4.0 * rng.unit() - 1.0;
                let speed = 6.0 * rng.unit();
                field.river_mut()[i] = encode_river(half - o.abs(), speed, -0.5 * speed, o);
                continue;
            }
            match rng.below(4) {
                0 => field.water_level_m_mut()[i] = h - 64.0,
                1 => field.water_level_m_mut()[i] = h + 30.0 * rng.unit(),
                2 => {
                    field.water_level_m_mut()[i] = h + 4.0 * rng.unit() - 1.0;
                    let o = 4.0 * size_m as f32 / res as f32 * (rng.unit() - 0.5);
                    field.river_mut()[i] = encode_river(
                        40.0 * rng.unit() - o.abs(),
                        6.0 * (rng.unit() - 0.5),
                        6.0 * (rng.unit() - 0.5),
                        o,
                    );
                }
                _ => field.water_level_m_mut()[i] = h - 64.0 + 70.0 * rng.unit(),
            }
        }
    }
    field
}

/// `sample_clamped`'s four texel indices at `(x, z)` (the test's own copy).
fn tap_indices(field: &Field, x: f64, z: f64) -> [usize; 4] {
    let last = f64::from(field.res() - 1);
    let spacing = field.spacing_m();
    let u = ((x + field.size_m / 2.0) / spacing).clamp(0.0, last);
    let v = ((z + field.size_m / 2.0) / spacing).clamp(0.0, last);
    let (c0, r0) = (u.floor().min(last - 1.0), v.floor().min(last - 1.0));
    let n = field.res() as usize;
    let i = r0 as usize * n + c0 as usize;
    [i, i + 1, i + n, i + n + 1]
}

/// Whether a field's level at `(x, z)` comes from its standing water alone
/// (`timefly_core::terrain::blended_water`'s rule: no tap is a river texel, some tap is wet),
/// and if so the wet taps' share `d` of the bilinear weight (0 when none has weight), and
/// whether some tap is dry (a shore cell).
fn standing_share(field: &Field, x: f64, z: f64) -> Option<(f32, bool)> {
    use timefly_core::region::grid::RIVER_NONE;
    use timefly_core::terrain::DRY_BELOW_M;
    let taps = tap_indices(field, x, z);
    let river = |i: usize| field.river()[i][0] != RIVER_NONE[0] || field.river()[i][3] != 0;
    let wet = |i: usize| field.water_level_m()[i] - field.elevation_m()[i] > DRY_BELOW_M;
    if taps.iter().any(|&i| river(i)) || !taps.iter().any(|&i| wet(i)) {
        return None;
    }
    let last = f64::from(field.res() - 1);
    let spacing = field.spacing_m();
    let u = ((x + field.size_m / 2.0) / spacing).clamp(0.0, last);
    let v = ((z + field.size_m / 2.0) / spacing).clamp(0.0, last);
    let (fu, fv) = (u - u.floor().min(last - 1.0), v - v.floor().min(last - 1.0));
    let w = [
        (1.0 - fu) * (1.0 - fv),
        fu * (1.0 - fv),
        (1.0 - fu) * fv,
        fu * fv,
    ];
    let d: f64 = (0..4).filter(|&k| wet(taps[k])).map(|k| w[k]).sum();
    Some((d as f32, taps.iter().any(|&i| !wet(i))))
}

/// The largest magnitude and the spread (max − min) of `value` over both fields' taps at
/// `(x, z)`.
fn tap_range(
    grid: &RegionGrid,
    x: f64,
    z: f64,
    value: impl Fn(&Field, usize) -> f32,
) -> (f32, f32) {
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for f in [&grid.inner, &grid.apron] {
        for i in tap_indices(f, x, z) {
            let v = value(f, i);
            lo = lo.min(v);
            hi = hi.max(v);
        }
    }
    (lo.abs().max(hi.abs()), hi - lo)
}

/// Runs `blended_water` on the GPU at render-space `points` over `grid`'s water textures, with
/// the render origin at `origin`: per point `[level, thickness, ribbon, flow.x, flow.y]` and
/// the region-local xz the shader looked up (`to_local`).
fn gpu_blended_water(
    grid: &RegionGrid,
    points: &[[f32; 4]],
    origin: &RenderOrigin,
) -> Vec<([f32; 6], [f32; 2])> {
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
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("water parity"),
        source: wgpu::ShaderSource::Wgsl(format!("{}\n{WATER_PARITY_ENTRY}", cdlod_wgsl()).into()),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("water parity"),
        layout: None,
        module: &module,
        entry_point: Some("main"),
        compilation_options: Default::default(),
        cache: None,
    });
    let inner = water_texture(&device, &queue, &grid.inner);
    let apron = water_texture(&device, &queue, &grid.apron);
    let settings = LodSettings::region();
    let params = TerrainParams::new(grid, &settings).with_origin(origin.cells(&settings));
    let buffer_bytes = terrain_buffer_bytes(&params, &[], 1);
    let storage = |label, data: &[u8]| {
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(label),
            contents: data,
            usage: wgpu::BufferUsages::STORAGE,
        })
    };
    let terrain_buf = storage("terrain", &buffer_bytes);
    let feature_buf = storage(
        "features",
        bytemuck::cast_slice(&timefly::terrain::material::feature_rows(grid)),
    );
    let query_buf = storage("queries", bytemuck::cast_slice(points));
    let bytes = (points.len() * 32) as u64;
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
                resource: terrain_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&inner),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::TextureView(&apron),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: query_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: out_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 7,
                resource: feature_buf.as_entire_binding(),
            },
        ],
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups(points.len().div_ceil(64) as u32, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&out_buf, 0, &read_buf, 0, bytes);
    queue.submit([encoder.finish()]);
    read_buf
        .slice(..)
        .map_async(wgpu::MapMode::Read, |r| r.expect("map"));
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll");
    let got: Vec<[f32; 8]> =
        bytemuck::cast_slice(&read_buf.slice(..).get_mapped_range().expect("mapped range"))
            .to_vec();
    got.iter()
        .map(|g| ([g[0], g[1], g[2], g[4], g[5], g[3]], [g[6], g[7]]))
        .collect()
}

#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn coarse_water_corners_draw_at_the_channel_level() {
    let (mut grid, _) = gorge_grid();
    let f = &mut grid.inner;
    f.set_shore(Default::default());
    let n = f.res() as usize;
    f.elevation_m_mut().fill(1000.0);
    f.water_level_m_mut().fill(936.0);
    f.river_mut().fill(timefly_core::region::grid::RIVER_NONE);
    let i = 513 * n + 513;
    f.elevation_m_mut()[i] = 90.0;
    f.water_level_m_mut()[i] = 100.0;
    f.river_mut()[i] = timefly_core::region::grid::encode_river(8.0, 1.0, 0.0, 0.0);
    let spacing = f.spacing_m() as f32;
    // LOD 12 spans four texels. All four corners are dry rim at 1000 m.
    let points = [(0, 0), (0, 4), (4, 0), (4, 4), (12, 12)]
        .map(|(x, z)| [x as f32 * spacing, z as f32 * spacing, 12.0, 996.0]);
    let got = gpu_blended_water(&grid, &points, &render_origin([0.0, 0.0]));
    assert_eq!(
        got.iter().map(|(g, _)| g[5]).collect::<Vec<_>>(),
        [100.0, 100.0, 100.0, 100.0, 996.0]
    );

    // The CPU twin (`river_surface_m`) agrees at every corner of LODs 11 to 15 round the
    // channel, at the cell the shader rounded its looked-up position to.
    use timefly_core::terrain::river_floor::{river_surface_levels, river_surface_m, shore_levels};
    let settings = LodSettings::region();
    let levels = river_surface_levels(&grid.inner);
    let shores = shore_levels(&grid.inner);
    let lattice = TerrainParams::new(&grid, &settings).lattice;
    let mut sweep = Vec::new();
    for lod in 11u32..=15 {
        let quad = (1u32 << (lod - 10)) as f32;
        for k in -6i32..=6 {
            for l in -6i32..=6 {
                let at = |d: i32| d as f32 * quad * spacing;
                sweep.push([at(k), at(l), lod as f32, 996.0]);
            }
        }
    }
    let got = gpu_blended_water(&grid, &sweep, &render_origin([0.0, 0.0]));
    let mut bounded = 0;
    for (q, (g, local)) in sweep.iter().zip(&got) {
        let cell = local.map(|l| ((l - lattice[1]) / lattice[0]).round() as u32);
        let twin = river_surface_m(
            &grid.inner,
            [&levels, &shores],
            &settings,
            cell,
            q[2] as u32,
            q[3],
            q[3] + 4.0,
        );
        assert_eq!(g[5], twin, "LOD {} at {local:?} (cell {cell:?})", q[2]);
        bounded += usize::from(twin < q[3]);
    }
    // The one-texel channel bounds the four corners of its quad at each of the five LODs.
    assert_eq!(bounded, 20, "corners on the channel");

    // A fine shore's water bounds the corners of its cells, of quads as wide as a texel and half
    // as wide.
    let (col, row) = (520, 516);
    grid.inner
        .set_shore(timefly_core::region::fine_shore::test_shore(col, row));
    let sweep: Vec<[f32; 4]> = (0..17 * 17)
        .flat_map(|k| [9.0, 10.0].map(|lod| (k % 17, k / 17, lod)))
        .filter(|&(i, j, lod)| lod == 9.0 || (i % 2 == 0 && j % 2 == 0))
        .map(|(i, j, lod)| {
            let at = |texel: u32, d: u32| (texel as f32 - 516.0 + d as f32 / 2.0) * spacing;
            [at(col, i), at(row, j), lod, 1.0]
        })
        .collect();
    let shores = shore_levels(&grid.inner);
    let got = gpu_blended_water(&grid, &sweep, &render_origin([0.0, 0.0]));
    let mut bounded = [0; 2];
    for (q, (g, local)) in sweep.iter().zip(&got) {
        let cell = local.map(|l| ((l - lattice[1]) / lattice[0]).round() as u32);
        let lod = q[2] as u32;
        let levels = [&levels[..], &shores[..]];
        let twin = river_surface_m(&grid.inner, levels, &settings, cell, lod, q[3], q[3] + 4.0);
        assert_eq!(g[5], twin, "LOD {lod} at {local:?} (cell {cell:?})");
        bounded[lod as usize - 9] += usize::from(twin < q[3]);
    }
    assert!(bounded[0] > bounded[1] && bounded[1] >= 4, "{bounded:?}");
}

/// Worst differences of one case: (level in ulps of its taps, thickness, ribbon, flow in m or
/// m/s), and how many points went through the crossing guard, the blend, rivers.
#[derive(Debug, Default)]
struct WaterParity {
    level_ulps: f32,
    thickness: f32,
    ribbon: f32,
    flow: f32,
    guarded: usize,
    blended: usize,
    in_river: usize,
    /// Points whose level came from a shore cell's wet taps alone (some taps dry).
    shore: usize,
}

/// Compares the GPU's `blended_water` with the Rust reference at region-local `points`, drawn
/// from the render origin `origin` (the shader takes render-space xz and looks the water up at
/// `to_local` of it, as water.wesl does; the reference runs at the local xz the shader used).
/// `weight_error` bounds how far the GPU's f32 bilinear weights may sit from the reference's (0
/// where the field sizes make them exact); each quantity's tolerance is `ulps` ulps of its
/// taps' largest magnitude, plus the weight error and the blend weight's f32 rounding (1e-6)
/// times its taps' spread.
fn check_water_parity(
    grid: &RegionGrid,
    points: &[[f32; 4]],
    weight_error: f32,
    origin: &RenderOrigin,
) -> WaterParity {
    use timefly_core::region::grid::decode_river;
    use timefly_core::terrain::{CROSSING_REACH_TEXELS, blended_water};
    let render: Vec<[f32; 4]> = points
        .iter()
        .map(|q| {
            let r = origin.to_render(DVec3::new(q[0].into(), 0.0, q[1].into()));
            [r.x, r.z, 0.0, 0.0]
        })
        .collect();
    let got = gpu_blended_water(grid, &render, origin);
    let mut parity = WaterParity::default();
    let river = |f: &Field, i: usize| decode_river(f.river()[i]);
    let e1 = grid.inner.size_m / 2.0;
    let e0 = e1 - 4.0 * grid.apron.spacing_m();
    for (q, (g, local)) in points.iter().zip(&got) {
        // From the centre, render space is local space and the shader looks up `q` itself;
        // from elsewhere `to_local` gives it back to an ulp of the larger of the render and
        // local coordinates (each rounds once), so the reference is not simply run wherever the
        // shader looked.
        if origin.origin_m == DVec2::ZERO {
            assert_eq!(*local, [q[0], q[1]]);
        }
        for c in 0..2 {
            let scale = q[c].abs().max((q[c] - origin.origin_m[c] as f32).abs());
            assert!(
                (local[c] - q[c]).abs() <= ulp(scale.max(1.0)),
                "to_local gave {local:?} for {q:?} from {origin:?}"
            );
        }
        let (x, z) = (f64::from(local[0]), f64::from(local[1]));
        let r = blended_water(grid, x, z);
        let slack = weight_error + 1e-6;
        let tol = |ulps: f32, (scale, spread): (f32, f32)| ulps * ulp(scale) + slack * spread;
        let level = tap_range(grid, x, z, |f, i| f.water_level_m()[i]);
        let heights = tap_range(grid, x, z, |f, i| f.elevation_m()[i]);
        let half = tap_range(grid, x, z, |f, i| river(f, i)[0] + river(f, i)[3].abs());
        let offset = tap_range(grid, x, z, |f, i| river(f, i)[3]);
        let ribbon = tap_range(grid, x, z, |f, i| river(f, i)[0]);
        let east = tap_range(grid, x, z, |f, i| river(f, i)[1]);
        let north = tap_range(grid, x, z, |f, i| river(f, i)[2]);

        // Standing water's level is `n / d` over the wet taps: two more ulps for the division,
        // and the weight error divided by the wet taps' share `d`.
        let shares: Vec<(f32, bool)> = [&grid.inner, &grid.apron]
            .iter()
            .filter_map(|f| standing_share(f, x, z))
            .collect();
        let standing = shares
            .iter()
            .map(|&(d, _)| 2.0 * ulp(level.0) + slack * level.1 / d.max(1e-6))
            .fold(0.0f32, f32::max);
        let d = (g[0] - r.level_m).abs();
        assert!(
            d <= tol(2.0, level) + standing,
            "level at ({x}, {z}): gpu {} vs rust {} ({} ulps)",
            g[0],
            r.level_m,
            d / ulp(level.0)
        );
        parity.level_ulps = parity.level_ulps.max(d / ulp(level.0));
        // The GPU interpolates each texel's `level − h`; the reference subtracts the blended
        // height from the blended level: a few ulps of either apart.
        let both = (level.0.max(heights.0), level.1 + heights.1);
        let d = (g[1] - r.thickness_m).abs();
        assert!(
            d <= tol(4.0, both) + 2.0 * standing,
            "thickness at ({x}, {z}): gpu {} vs rust {}",
            g[1],
            r.thickness_m
        );
        parity.thickness = parity.thickness.max(d);
        let parts = (
            half.0.max(offset.0).max(ribbon.0),
            half.1 + offset.1 + ribbon.1,
        );
        let d = (g[2] - r.ribbon_m).abs();
        assert!(
            d <= tol(4.0, parts),
            "ribbon at ({x}, {z}): gpu {} vs rust {}",
            g[2],
            r.ribbon_m
        );
        parity.ribbon = parity.ribbon.max(d);
        // The GPU's flow is (east, −north).
        for (gpu, rust, range) in [(g[3], r.flow[0], east), (g[4], -r.flow[1], north)] {
            let d = (gpu - rust).abs();
            assert!(
                d <= tol(2.0, range),
                "flow at ({x}, {z}): gpu {gpu} vs rust {rust}"
            );
            parity.flow = parity.flow.max(d);
        }
        // Coverage.
        let guarded = [&grid.inner, &grid.apron].iter().any(|f| {
            let o = tap_indices(f, x, z).map(|i| river(f, i)[3]);
            let (lo, hi) = o
                .iter()
                .fold((f32::MAX, f32::MIN), |(a, b), &v| (a.min(v), b.max(v)));
            lo < 0.0 && hi > 0.0 && hi - lo > CROSSING_REACH_TEXELS * f.spacing_m() as f32
        });
        parity.guarded += usize::from(guarded);
        let a = x.abs().max(z.abs());
        parity.blended += usize::from(a > e0 && a < e1);
        parity.in_river += usize::from(r.ribbon_m > 0.0 && r.ribbon_m < 100.0);
        parity.shore += usize::from(shares.iter().any(|&(d, dry)| dry && d > 0.0));
    }
    parity
}

/// Query points: a third in the inner field (half of them within 60 m of a river or the divide
/// between them), a sixth in
/// the blend, the rest over the apron and beyond its edge; each coordinate a multiple of
/// `step_m`.
fn water_points(grid: &RegionGrid, seed: u64, step_m: f64) -> Vec<[f32; 4]> {
    let mut rng = SplitMix(seed);
    let e1 = grid.inner.size_m / 2.0;
    let e0 = e1 - 4.0 * grid.apron.spacing_m();
    let snap = |v: f64| ((v / step_m).round() * step_m) as f32;
    let mut span = |lo: f64, hi: f64| lo + (hi - lo) * f64::from(rng.unit());
    (0..WATER_POINTS)
        .map(|k| {
            let (x, z) = match k % 6 {
                // Across the two rivers (wet_rough_field's), and the divide between them.
                0 => {
                    let centre = [1_234.5, 2_734.5, 1_984.5][k / 6 % 3];
                    (centre + span(-60.0, 60.0), span(-e0, e0))
                }
                1 => (span(-e0, e0), span(-e0, e0)),
                2 => {
                    let a = span(e0, e1);
                    let b = span(-e1, e1);
                    if k % 12 == 2 { (a, b) } else { (b, -a) }
                }
                _ => {
                    let edge = grid.apron.size_m / 2.0 + 20_000.0;
                    (span(-edge, edge), span(-edge, edge))
                }
            };
            [snap(x), snap(z), 0.0, 0.0]
        })
        .collect()
}

/// The water shader's sampler mirrors `blended_water`, crossing guard included. First over
/// fields whose sizes make the bilinear weights exact in f32 (spacings of 256 m and 2,048 m,
/// points on a 1/8 m grid): the level within 2 ulps of its taps, the rest within a few. Then
/// over the region's own sizes, whose f32 weights sit a few ulps of the texel coordinate from
/// the reference's (WGSL's division may be 2.5 ulps off): within that times each quantity's
/// local spread.
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_water_matches_rust() {
    let center = geo_to_render(latlon_to_geo(34.2, 74.3));
    let dyadic = RegionGrid {
        spec: RegionSpec::new(center, YearsBp(0.0), 1),
        inner: wet_rough_field(1025, 262_144.0, 3, 118_000.0, 1.0e9),
        apron: wet_rough_field(1025, 2_097_152.0, 4, 0.0, 137_000.0),
        boulders: Vec::new(),
    };
    let points = water_points(&dyadic, 0xD1AD, 0.125);
    let exact = check_water_parity(&dyadic, &points, 0.0, &RenderOrigin::default());
    println!("dyadic fields: {exact:?}");

    let standard = RegionGrid {
        spec: RegionSpec::new(center, YearsBp(0.0), 1),
        inner: wet_rough_field(REGION_RES, REGION_SIZE_M, 5, 128_000.0, 1.0e9),
        apron: wet_rough_field(APRON_RES, APRON_SIZE_M, 6, 0.0, 155_000.0),
        boulders: Vec::new(),
    };
    let points = water_points(&standard, 0x57A2, 1.0 / 64.0);
    // Three ulps of a texel coordinate below 1,025 for each weight.
    let weight_error = 2.0 * 3.0 * ulp(1024.0);
    let mut cases = vec![("dyadic".to_string(), exact)];
    // The region's fields from the centre and from two recentred origins (M4 Task 1's
    // `to_local`, carried into Task 2): the same tolerances hold at the local xz the shader
    // reconstructs.
    for at in MORPH_ORIGINS {
        let origin = render_origin(at);
        let region = check_water_parity(&standard, &points, weight_error, &origin);
        println!("region fields from origin {at:?}: {region:?}");
        cases.push((format!("region from {at:?}"), region));
    }

    for (name, p) in &cases {
        assert!(
            p.guarded >= 50,
            "{name}: only {} points through the guard",
            p.guarded
        );
        assert!(
            p.blended >= 300,
            "{name}: only {} points in the blend",
            p.blended
        );
        assert!(
            p.in_river >= 100,
            "{name}: only {} points in a river",
            p.in_river
        );
        assert!(
            p.shore >= 100,
            "{name}: only {} points on standing water's shore",
            p.shore
        );
    }
}

/// Where rivers meet, the water drawn from their own courses (`joined_river`) is the reference's
/// ([`blended_water`]): over the cells of [`test_joins`], and the cells round them that list none.
///
/// [`blended_water`]: timefly_core::terrain::blended_water
/// [`test_joins`]: timefly_core::region::river_joins::test_joins
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_water_where_rivers_meet_matches_rust() {
    use timefly_core::region::grid::encode_river;
    use timefly_core::terrain::blended_water;
    let (col, row) = (517u32, 509u32);
    let mut inner = rough_field(REGION_RES, REGION_SIZE_M, 5);
    let spacing = inner.spacing_m();
    for (r, c) in (0..14u32).flat_map(|r| (0..22u32).map(move |c| (r, c))) {
        let i = ((row + r - 2) * REGION_RES + col + c - 2) as usize;
        let offset = (r as f32 - 2.4) * spacing as f32;
        inner.elevation_m_mut()[i] = 20.0;
        inner.water_level_m_mut()[i] = 23.0 + 0.01 * c as f32;
        inner.river_mut()[i] = encode_river(75.0 - offset.abs(), 1.0, 0.5, offset);
    }
    // One listed cell where another pass has taken the river off a texel.
    let dried = ((row + 10) * REGION_RES + col + 18) as usize;
    inner.river_mut()[dried] = timefly_core::region::grid::RIVER_NONE;
    inner.set_river_joins(timefly_core::region::river_joins::test_joins(col, row));
    let mut grid = RegionGrid {
        spec: RegionSpec::new(geo_to_render(latlon_to_geo(34.2, 74.3)), YearsBp(0.0), 1),
        inner,
        apron: rough_field(APRON_RES, APRON_SIZE_M, 6),
        boulders: Vec::new(),
    };
    // Clear of the cells' edges: the fixture's lone cell ends at its own.
    let at = |t: u32, k: u32| {
        (f64::from(t) - 1.0 + (f64::from(k) + 0.5) / 16.0) * spacing - REGION_SIZE_M / 2.0
    };
    let points: Vec<[f32; 4]> = (0..310)
        .flat_map(|i| (0..190).map(move |j| (i, j)))
        .map(|(i, j)| [at(col, i) as f32, at(row, j) as f32, 0.0, 0.0])
        .collect();
    let got = gpu_blended_water(&grid, &points, &RenderOrigin::default());
    let joined: Vec<_> = points
        .iter()
        .map(|q| {
            let at =
                |dx: f64, dz: f64| blended_water(&grid, f64::from(q[0]) + dx, f64::from(q[1]) + dz);
            let want = at(0.0, 0.0);
            // An f32's place in the field is good to about 2 cm. Beside a texel without a river
            // the ribbon falls by metres to the metre, so that much shows.
            let slack = [(0.02, 0.0), (-0.02, 0.0), (0.0, 0.02), (0.0, -0.02)]
                .map(|(dx, dz)| (at(dx, dz).ribbon_m - want.ribbon_m).abs());
            (want, 0.02 + 2.0 * slack.into_iter().fold(0.0, f32::max))
        })
        .collect();
    grid.inner.set_river_joins(Default::default());
    let (mut moved, mut kept) = (0, 0);
    for ((q, (g, _)), (want, ribbon_close)) in points.iter().zip(&got).zip(&joined) {
        for (gpu, rust, what) in [
            (g[0], want.level_m, "level"),
            (g[1], want.thickness_m, "thickness"),
            (g[2], want.ribbon_m, "ribbon"),
            (g[3], want.flow[0], "flow"),
        ] {
            let close = if what == "ribbon" {
                *ribbon_close
            } else {
                0.01
            };
            assert!(
                (gpu - rust).abs() < close,
                "{what} at {q:?}: gpu {gpu} vs {rust}"
            );
        }
        let texels = blended_water(&grid, q[0].into(), q[1].into()).ribbon_m;
        if (texels - want.ribbon_m).abs() > 1.0 {
            moved += 1;
        } else {
            kept += 1;
        }
    }
    assert!(moved > 300 && kept > 10_000, "{moved} moved, {kept} kept");
}

/// A river's edge runs smoothly at every place in the region, seen from half a metre up (Tony's
/// shot of 2026-12-27, 86 km east of a region's centre in Nigeria: teeth 2 cm deep all along the
/// bank). The river runs a little off the grid's north, so an f32 that steps 18 mm in region-local
/// metres draws its edge as stairs. Read as the water's fragments read it, the edge lies within
/// a few millimetres of the reference's.
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn a_rivers_edge_has_no_steps_far_from_the_centre() {
    use timefly_core::region::grid::encode_river;
    use timefly_core::terrain::blended_water;
    const HALF_WIDTH_M: f64 = 20.0;
    const LEAN: f64 = 0.17;
    let center = geo_to_render(latlon_to_geo(8.48, 7.47));
    for at in [DVec2::new(85_864.9, 22.2), DVec2::new(-120_310.4, 97_655.3)] {
        let mut inner = rough_field(REGION_RES, REGION_SIZE_M, 7);
        inner.elevation_m_mut().fill(78.0);
        inner.water_level_m_mut().fill(80.0);
        for row in 0..REGION_RES {
            for col in 0..REGION_RES {
                let (x, z) = inner.local_of(row, col);
                let offset = x - at.x - LEAN * (z - at.y);
                if offset.abs() < 900.0 {
                    let i = (row * REGION_RES + col) as usize;
                    let ribbon = (HALF_WIDTH_M - offset.abs()) as f32;
                    inner.river_mut()[i] = encode_river(ribbon, 0.1, 0.6, offset as f32);
                }
            }
        }
        let grid = RegionGrid {
            spec: RegionSpec::new(center, YearsBp(0.0), 1),
            inner,
            apron: rough_field(APRON_RES, APRON_SIZE_M, 8),
            boulders: Vec::new(),
        };
        let origin = render_origin([at.x, at.y]);
        // Two metres along the bank, a millimetre at a time.
        let points: Vec<[f32; 4]> = (0..2_000)
            .map(|k| {
                let along = 0.001 * f64::from(k) - 1.0;
                let x = at.x + HALF_WIDTH_M + LEAN * along;
                let r = origin.to_render(DVec3::new(x, 0.0, at.y + along));
                [r.x, r.z, DRAWN, 0.0]
            })
            .collect();
        let got = gpu_blended_water(&grid, &points, &origin);
        let worst = points.iter().zip(&got).fold(0.0f64, |worst, (q, (g, _))| {
            let x = origin.origin_m.x + f64::from(q[0]);
            let z = origin.origin_m.y + f64::from(q[1]);
            let want = blended_water(&grid, x, z).ribbon_m;
            assert!(want.abs() < 0.2, "({x}, {z}) is not at the edge: {want}");
            worst.max(f64::from(g[2] - want).abs())
        });
        println!("the edge at {at} is off by {:.2} mm at most", 1e3 * worst);
        assert!(worst < 0.003, "the edge at {at} is off by {worst} m");
    }
}

/// A great waterfall's two rivers, its dry banks and the country round its survey read the same in
/// the shader (`falls_water`) as in the reference, near the region's centre and far from it. A
/// cliff turns a place's rounding into a height: 60 m over a 10 m step, 8 mm at 86 km out.
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn a_waterfalls_rivers_match_rust() {
    use timefly_core::region::falls_ground::test_falls;
    let center = geo_to_render(latlon_to_geo(-17.92, 25.86));
    for (at, close_m) in [([120.0f32, -80.0f32], 2e-3), ([-85_900.0, 71_600.0], 0.12)] {
        let mut inner = wet_rough_field(REGION_RES, REGION_SIZE_M, 5, 128_000.0, 1.0e9);
        inner.set_falls(test_falls(at[0], at[1]));
        let grid = RegionGrid {
            spec: RegionSpec::new(center, YearsBp(0.0), 1),
            inner,
            apron: wet_rough_field(APRON_RES, APRON_SIZE_M, 6, 0.0, 155_000.0),
            boulders: Vec::new(),
        };
        let points: Vec<[f32; 4]> = (-60i16..=60)
            .flat_map(|i| (-45i16..=45).map(move |j| (f32::from(i), f32::from(j))))
            .map(|(i, j)| [at[0] + 6.5 * i, at[1] + 6.5 * j, SURVEYED, 0.0])
            .collect();
        let got = gpu_blended_water(&grid, &points, &RenderOrigin::default());
        let (mut wet, mut dry, mut off) = (0, 0, 0);
        for (q, (g, local)) in points.iter().zip(&got) {
            let falls = grid.inner.falls();
            let Some(want) = falls.water(local[0], local[1]) else {
                assert_eq!(g[0], 0.0, "a survey at {q:?}");
                off += 1;
                continue;
            };
            assert_eq!(g[0], 1.0, "no survey at {q:?}");
            for (gpu, rust, what) in [
                (g[1], want.thickness_m, "thickness"),
                (g[5], falls.relief_share(local[0], local[1]), "relief"),
                (g[3], want.flow[0], "flow east"),
                (g[4], want.flow[1], "flow south"),
            ] {
                assert!(
                    (gpu - rust).abs() <= close_m,
                    "{what} at {q:?}: gpu {gpu} vs rust {rust}"
                );
            }
            if want.thickness_m > 0.0 {
                wet += 1;
            } else {
                dry += 1;
            }
        }
        println!("falls at {at:?}: {wet} wet points, {dry} dry, {off} outside");
        assert!(
            wet > 500 && dry > 500 && off > 500,
            "{wet} wet, {dry} dry, {off} outside"
        );
    }
}

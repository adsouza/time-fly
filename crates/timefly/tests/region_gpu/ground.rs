use super::morph::{
    MORPH_ORIGINS, MorphRig, cdlod_wgsl, height_textures, morph_grid, render_origin, rough_field,
    ulp,
};
use super::noise::NOISE;
use super::*;

// ---------------------------------------------------------------------------------------------
// Detail relief and the drawn ground (M4 Task 5)

const NOISE2_GRAD_ENTRY: &str = r#"
@group(0) @binding(0) var<storage, read> cells: array<vec4<i32>>;   // (cell.xy, 0, seed as bits)
@group(0) @binding(1) var<storage, read> fracs: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read_write> out: array<vec4<f32>>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.x;
    if (i >= arrayLength(&out)) {
        return;
    }
    let c = cells[i];
    out[i] = vec4<f32>(gradient_noise2_grad(c.xy, fracs[i].xy, bitcast<u32>(c.w)), 0.0);
}
"#;

/// `noise.wesl`'s `gradient_noise2_grad` (the relief's shading gradient, fix round 1): its value
/// is `gradient_noise2`'s and its gradient matches central differences of the Rust
/// `gradient_noise2` (step 1e-3 of a cell, in f64 from f32 values) over 2,048 random points.
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_noise2_gradient_matches_differences() {
    use timefly_core::region::noise::gradient_noise2;
    let mut rng = SplitMix(0x7F1E_0D07);
    let n = 2_048usize;
    let cells: Vec<[i32; 4]> = (0..n)
        .map(|_| {
            [
                rng.below(1 << 23) as i32,
                rng.below(1 << 23) as i32,
                0,
                rng.next() as u32 as i32,
            ]
        })
        .collect();
    let fracs: Vec<[f32; 4]> = (0..n)
        .map(|_| [0.01 + 0.98 * rng.unit(), 0.01 + 0.98 * rng.unit(), 0.0, 0.0])
        .collect();
    let (device, queue) = gpu();
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("noise2 gradient"),
        source: wgpu::ShaderSource::Wgsl(format!("{NOISE}\n{NOISE2_GRAD_ENTRY}").into()),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("noise2 gradient"),
        layout: None,
        module: &module,
        entry_point: Some("main"),
        compilation_options: Default::default(),
        cache: None,
    });
    let storage = |label, data: &[u8]| {
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(label),
            contents: data,
            usage: wgpu::BufferUsages::STORAGE,
        })
    };
    let cell_buf = storage("cells", bytemuck::cast_slice(&cells));
    let frac_buf = storage("fracs", bytemuck::cast_slice(&fracs));
    let bytes = (n * 16) as u64;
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
    let buffers = [&cell_buf, &frac_buf, &out_buf];
    let entries: Vec<wgpu::BindGroupEntry> = buffers
        .iter()
        .enumerate()
        .map(|(binding, buffer)| wgpu::BindGroupEntry {
            binding: binding as u32,
            resource: buffer.as_entire_binding(),
        })
        .collect();
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &entries,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups((n as u32).div_ceil(64), 1, 1);
    }
    encoder.copy_buffer_to_buffer(&out_buf, 0, &read_buf, 0, bytes);
    queue.submit([encoder.finish()]);
    read_buf
        .slice(..)
        .map_async(wgpu::MapMode::Read, |r| r.expect("map"));
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll");
    let got: Vec<[f32; 4]> =
        bytemuck::cast_slice(&read_buf.slice(..).get_mapped_range().expect("mapped range"))
            .to_vec();
    let (mut worst_v, mut worst_g, mut steep) = (0.0f32, 0.0f64, 0);
    for k in 0..n {
        let (c, f, seed) = (
            [cells[k][0], cells[k][1]],
            [fracs[k][0], fracs[k][1]],
            cells[k][3] as u32,
        );
        let v = gradient_noise2(c, f, seed);
        worst_v = worst_v.max((got[k][0] - v).abs());
        let h = 1e-3f32;
        for axis in 0..2 {
            let (mut a, mut b) = (f, f);
            a[axis] += h;
            b[axis] -= h;
            let diff = (f64::from(gradient_noise2(c, a, seed))
                - f64::from(gradient_noise2(c, b, seed)))
                / (f64::from(a[axis]) - f64::from(b[axis]));
            let d = (f64::from(got[k][1 + axis]) - diff).abs();
            worst_g = worst_g.max(d);
            steep += usize::from(diff.abs() > 1.0);
            assert!(
                d <= 5e-3,
                "{c:?} {f:?} axis {axis}: gpu {} vs differences {diff}",
                got[k][1 + axis]
            );
        }
    }
    println!(
        "{n} gradients: value within {worst_v:e}, gradient within {worst_g:e}; {steep} slopes over 1"
    );
    assert!(worst_v <= 1e-5, "value off by {worst_v}");
    assert!(steep > 100, "only {steep} steep slopes checked");
}

const DETAIL_ENTRY: &str = r#"
@group(0) @binding(0) var<storage, read> cells: array<vec4<u32>>;     // (cell x, z, 0, 0)
@group(0) @binding(1) var<storage, read> inputs: array<vec4<f32>>;    // (offset x, z, roughness, fade)
@group(0) @binding(2) var<storage, read> quads: array<vec4<f32>>;     // (lod quad, finest quad, 0, 0)
@group(0) @binding(3) var<storage, read_write> out: array<vec4<f32>>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let n = id.x;
    if (n >= arrayLength(&out)) {
        return;
    }
    let c = cells[n];
    let q = inputs[n];
    let lod = quads[n].x;
    let quad = quads[n].y;
    let value = detail_relief(c.xy, q.xy, q.z, q.w, lod, quad);
    // Stay inside the cell for all four probes, including inputs at a vertex.
    let p = 0.1 + 0.8 * fract(abs(q.xy));
    let dx = vec2<f32>(0.005, 0.0);
    let dz = dx.yx;
    let slope = detail_relief_gradient(c.xy, p, q.z, q.w, lod, quad, 0.0);
    let central = vec2<f32>(
        detail_relief(c.xy, p + dx, q.z, q.w, lod, quad) - detail_relief(c.xy, p - dx, q.z, q.w, lod, quad),
        detail_relief(c.xy, p + dz, q.z, q.w, lod, quad) - detail_relief(c.xy, p - dz, q.z, q.w, lod, quad)
    ) / (2.0 * dx.x);
    out[n] = vec4<f32>(value, slope - central, length(central));
}
"#;

/// How far the shader's relief may sit from `detail_relief_m` (m). The brief asked 1e-6 with the op
/// orders matched; they are, but Metal fuses each `a × b + c` it can into one rounding, and the
/// relief has about a dozen such sites per octave: four corner dot products, three lerps, the
/// amplitude's mix and the running sum. Each moves its result by up to half an ulp of a value
/// under 1.1 (the scaled noise) or of the sum (under 2.2 m), times the octave's amplitude, so
/// the four octaves stay within about 16 ulps of a metre (1.9e-6 m). With 3D noise the worst of
/// 4,096 was 8.8e-7 m; with fix round 1's 2D noise it is 1.24e-6 m (10.4 ulps of a metre).
const DETAIL_TOLERANCE_M: f32 = 16.0 * 1.192_092_9e-7;

/// `terrain_cdlod.wesl`'s `detail_relief` (with `cell_octave_noise` and the shared noise) agrees
/// with `detail_relief_m` over 4,096 random points anywhere in the root square, as the shader
/// meets them: half are vertices of LOD 0 to 8 with morph factor `k` (a whole multiple of
/// `2^lod` cells, an odd index sliding back by `k × 2^lod` cells, quads `quad × 2^lod × (1 + k)`),
/// half are fragments (any cell, a fraction under 1, a LOD's quad grown by a random morph), with
/// random roughness and water fade.
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_detail_matches_rust() {
    use timefly_core::terrain::detail::{FINEST_QUAD_M, detail_relief_m};
    let mut rng = SplitMix(0x7F1E_0D05);
    let n = 4_096usize;
    let mut cells = Vec::with_capacity(n);
    let mut inputs = Vec::with_capacity(n);
    let mut quads = Vec::with_capacity(n);
    for k in 0..n {
        let lod = rng.below(9);
        let step = 1u32 << lod;
        let morph = if k % 4 < 2 { 0.0 } else { rng.unit() };
        let (cell, offset) = if k % 2 == 0 {
            // A vertex: its index on each axis, odd ones sliding back by k × 2^lod cells.
            let index = [rng.below((1 << 23) / step), rng.below((1 << 23) / step)];
            let slide = index.map(|i| (i & 1) as f32 * morph * step as f32);
            (index.map(|i| i * step), [-slide[0], -slide[1]])
        } else {
            (
                [rng.below(1 << 23), rng.below(1 << 23)],
                [rng.unit(), rng.unit()],
            )
        };
        cells.push([cell[0], cell[1], 0, 0]);
        inputs.push([offset[0], offset[1], rng.unit(), rng.unit()]);
        let lod_quad = FINEST_QUAD_M * step as f32 * (1.0 + morph);
        quads.push([lod_quad, FINEST_QUAD_M, 0.0, 0.0]);
    }

    let (device, queue) = gpu();
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("detail parity"),
        source: wgpu::ShaderSource::Wgsl(format!("{}\n{DETAIL_ENTRY}", cdlod_wgsl()).into()),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("detail parity"),
        layout: None,
        module: &module,
        entry_point: Some("main"),
        compilation_options: Default::default(),
        cache: None,
    });
    let storage = |label, data: &[u8]| {
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(label),
            contents: data,
            usage: wgpu::BufferUsages::STORAGE,
        })
    };
    let cell_buf = storage("cells", bytemuck::cast_slice(&cells));
    let input_buf = storage("inputs", bytemuck::cast_slice(&inputs));
    let quad_buf = storage("quads", bytemuck::cast_slice(&quads));
    let bytes = (n * 16) as u64;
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
    let buffers = [&cell_buf, &input_buf, &quad_buf, &out_buf];
    let entries: Vec<wgpu::BindGroupEntry> = buffers
        .iter()
        .enumerate()
        .map(|(binding, buffer)| wgpu::BindGroupEntry {
            binding: binding as u32,
            resource: buffer.as_entire_binding(),
        })
        .collect();
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &entries,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups((n as u32).div_ceil(64), 1, 1);
    }
    encoder.copy_buffer_to_buffer(&out_buf, 0, &read_buf, 0, bytes);
    queue.submit([encoder.finish()]);
    read_buf
        .slice(..)
        .map_async(wgpu::MapMode::Read, |r| r.expect("map"));
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll");
    let results: Vec<[f32; 4]> =
        bytemuck::cast_slice(&read_buf.slice(..).get_mapped_range().expect("mapped range"))
            .to_vec();

    let mut steep = 0;
    let mut got = Vec::with_capacity(n);
    for [height, dx, dz, slope] in results {
        assert!(
            dx.abs().max(dz.abs()) < 0.0002,
            "gradient error ({dx}, {dz}) at slope {slope}"
        );
        steep += usize::from(slope > 0.001);
        got.push(height);
    }
    assert!(steep > 50, "only {steep} sloping samples");
    let (mut worst, mut worst_ulps, mut exact, mut nonzero) = (0.0f32, 0.0f32, 0, 0);
    let mut failures = Vec::new();
    for k in 0..n {
        let c = [cells[k][0], cells[k][1]];
        let i = inputs[k];
        let want = detail_relief_m(c, [i[0], i[1]], i[2], i[3], quads[k][0]);
        let d = (got[k] - want).abs();
        worst = worst.max(d);
        // In ulps of a metre (the relief's scale; its values reach about 2 m).
        worst_ulps = worst_ulps.max(d / ulp(want.abs().max(1.0)));
        exact += usize::from(got[k].to_bits() == want.to_bits());
        nonzero += usize::from(want.abs() > 0.01);
        if d > DETAIL_TOLERANCE_M {
            failures.push(format!(
                "cell {c:?} offset ({}, {}) roughness {} fade {} quad {}: gpu {} rust {want} ({d:e})",
                i[0], i[1], i[2], i[3], quads[k][0], got[k]
            ));
        }
    }
    println!(
        "{n} reliefs: {exact} bit-exact, worst {worst:e} m ({worst_ulps} ulp), {nonzero} over 1 cm"
    );
    // Fades at or below one half draw none (ruling R5-2): about half the random ones.
    assert!(nonzero > n / 4, "only {nonzero} reliefs over a centimetre");
    assert!(
        failures.is_empty(),
        "{} of {n} beyond {DETAIL_TOLERANCE_M} m: {:#?}",
        failures.len(),
        &failures[..failures.len().min(8)]
    );
}

/// Rough fields with random ecology bytes: every texel's roughness random and its water fade
/// random, a fifth of them zero (as in water) and the rest from 0.4 to 1 (both sides of the
/// remap's 0.5 edge, mostly where the relief is drawn).
pub(super) fn ecology_grid() -> RegionGrid {
    let mut grid = morph_grid();
    let mut rng = SplitMix(0x7F1E_0D06);
    for f in [&mut grid.inner, &mut grid.apron] {
        for e in f.ecology_mut().iter_mut() {
            let fade = if rng.below(5) == 0 {
                0
            } else {
                (102 + rng.below(154)) as u8
            };
            *e = [0, 0, rng.below(256) as u8, fade];
        }
    }
    grid
}

/// [`ecology_grid`] with a rock-layer zone over the middle of the inner field: thin repeated
/// units from a datum above every height, so its rough slopes terrace wherever they are steep.
fn strata_grid() -> RegionGrid {
    use timefly_core::region::strata::{StrataUnit, StrataZone};
    let mut grid = ecology_grid();
    let units = vec![
        StrataUnit::new(40.0, 0.55, 0.15, [0.5, 0.4, 0.3], [0.3, 0.2, 0.1]),
        StrataUnit::new(25.0, 0.7, 0.2, [0.6, 0.5, 0.4], [0.2, 0.2, 0.1]),
    ];
    let (cols, rows) = (9u32, 7u32);
    let datum = (0..cols * rows)
        .map(|i| 6_000.0 + 37.0 * (i % 5) as f32)
        .collect();
    grid.inner.strata_mut().push(StrataZone {
        id: "test".into(),
        rect_m: [-110_000.0, -100_000.0, 115_000.0, 120_000.0],
        feather_m: 5_000.0,
        warp_m: 50.0,
        depth_m: 65.0 * 120.0,
        period_m: 65.0,
        basement_rgb: [0.1, 0.1, 0.1],
        units,
        datum_origin_m: [-110_000.0, -100_000.0],
        datum_cell_m: 28_000.0,
        datum_cols: cols,
        datum_rows: rows,
        datum_m: datum,
    });
    grid
}

/// The rock layers (`strata_offset` in `cdlod_vertex`) against `drawn_ground_m` at every vertex
/// of unmorphed LOD 0, 3 and 6 patches in a zone. The terrace multiplies the height's rounding
/// by the cliff's steepness (up to 4 here) and the shader's gradient reads its taps at f32
/// positions where the CPU's are f64, so the bound is 5e-3 m (a few ulps of the height times
/// that steepness), where the offsets reach tens of metres.
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_rock_layers_match_rust() {
    use timefly_core::terrain::drawn_ground_m;
    let grid = strata_grid();
    let settings = LodSettings::region();
    let rig = MorphRig::new(&grid);
    let centre = settings.centre_cells();
    let mut patches = Vec::new();
    for lod in [0u32, 3, 6] {
        let size_cells = settings.patch_quads << lod;
        for (dx, dz) in [
            (0i64, 0i64),
            (12_345, -6_789),
            (-200_001, 150_003),
            (250_000, 280_000),
        ] {
            let cell = |c: i64| (i64::from(centre) + c) as u32 / size_cells * size_cells;
            let root = -settings.extent_m() / 2.0;
            let quad = settings.finest_quad_m();
            patches.push(Patch {
                origin_m: [cell(dx), cell(dz)].map(|c| root + f64::from(c) * quad),
                size_m: settings.patch_size_m(lod),
                lod,
                morph_range_m: [1.0e9, 2.0e9],
            });
        }
    }
    let n = settings.patch_quads + 1;
    let queries: Vec<[u32; 4]> = (0..patches.len() as u32)
        .flat_map(|slot| (0..n * n).map(move |v| [v % n, v / n, slot, 0]))
        .collect();
    let bare = ecology_grid();
    let origin = render_origin([0.0, 0.0]);
    let camera = origin.to_render(DVec3::new(0.0, 3_000.0, 0.0));
    let instances = patch_instances(&patches, &settings);
    let params = TerrainParams::new(&grid, &settings)
        .with_origin(origin.cells(&settings))
        .with_camera(camera)
        .with_ground(0.0);
    let bytes = terrain_buffer_bytes(&params, &instances, instances.len());
    let got = rig.run(&bytes, &queries);
    let (mut worst, mut moved, mut terraced) = (0.0f32, 0.0f32, 0);
    for (q, (g, _)) in queries.iter().zip(&got) {
        let patch = &patches[q[2] as usize];
        let first = patch.origin_cells(&settings);
        let step = 1u32 << patch.lod;
        let cell = [first[0] + q[0] * step, first[1] + q[1] * step];
        let root = -settings.extent_m() / 2.0;
        let quad = settings.finest_quad_m();
        let (x, z) = (
            root + f64::from(cell[0]) * quad,
            root + f64::from(cell[1]) * quad,
        );
        let want = drawn_ground_m(&grid, &settings, x, z, patch.lod);
        let offset = want - drawn_ground_m(&bare, &settings, x, z, patch.lod);
        let d = (g[2] - want).abs();
        assert!(
            d <= 5e-3,
            "LOD {} cell {cell:?}: gpu {} vs drawn {want} (offset {offset}, {d:e} m)",
            patch.lod,
            g[2]
        );
        worst = worst.max(d);
        moved = moved.max(offset.abs());
        terraced += usize::from(offset.abs() > 1.0);
    }
    println!(
        "{} vertices: worst {worst:e} m; {terraced} moved over 1 m, up to {moved} m",
        queries.len()
    );
    assert!(
        moved > 10.0 && terraced > queries.len() / 20,
        "{terraced} terraced, up to {moved} m"
    );
}

/// Morphed vertices of coarse patches in a zone (`cdlod_vertex` with the morph factor between 0
/// and 1): the rock layers move each by no more than the zone's bound
/// ([`StrataZone::max_offset_m`]), against the same vertices drawn without the zone. A morphed
/// vertex slides up to 2^lod cells, and the cliff lines' wander once read its noise at that
/// slide as an offset, far outside the noise cell: spikes kilometres high at range.
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_rock_layers_stay_bounded_on_morphed_vertices() {
    let grid = strata_grid();
    let bare = ecology_grid();
    let bound = grid.inner.strata()[0].max_offset_m();
    let settings = LodSettings::region();
    let centre = settings.centre_cells();
    let root = -settings.extent_m() / 2.0;
    let quad = settings.finest_quad_m();
    let mut patches = Vec::new();
    for lod in [4u32, 7, 9, 11] {
        let size_cells = settings.patch_quads << lod;
        for (k, (dx, dz)) in [(0i64, 0i64), (40_000, -30_000), (-90_000, 60_000)]
            .into_iter()
            .enumerate()
        {
            let cell = |c: i64| (i64::from(centre) + c) as u32 / size_cells * size_cells;
            // Fully morphed, then part way: the camera sits 3 km up over the centre.
            let morph_range_m = if k == 1 { [0.0, 1.0] } else { [0.0, 400_000.0] };
            patches.push(Patch {
                origin_m: [cell(dx), cell(dz)].map(|c| root + f64::from(c) * quad),
                size_m: settings.patch_size_m(lod),
                lod,
                morph_range_m,
            });
        }
    }
    let n = settings.patch_quads + 1;
    let queries: Vec<[u32; 4]> = (0..patches.len() as u32)
        .flat_map(|slot| (0..n * n).map(move |v| [v % n, v / n, slot, 0]))
        .collect();
    let origin = render_origin([0.0, 0.0]);
    let camera = origin.to_render(DVec3::new(0.0, 3_000.0, 0.0));
    let instances = patch_instances(&patches, &settings);
    let heights = |g: &timefly_core::region::grid::RegionGrid| {
        let params = TerrainParams::new(g, &settings)
            .with_origin(origin.cells(&settings))
            .with_camera(camera)
            .with_ground(0.0);
        let bytes = terrain_buffer_bytes(&params, &instances, instances.len());
        MorphRig::new(g).run(&bytes, &queries)
    };
    let (with, without) = (heights(&grid), heights(&bare));
    let (mut worst, mut morphed) = (0.0f32, 0);
    for (q, ((g, k), (b, _))) in queries.iter().zip(with.iter().zip(&without)) {
        let offset = g[2] - b[2];
        assert!(
            offset.is_finite() && offset.abs() <= bound + 1e-2,
            "LOD {} vertex {:?} (morph {k}): offset {offset} m past the bound {bound} m",
            patches[q[2] as usize].lod,
            [q[0], q[1]]
        );
        worst = worst.max(offset.abs());
        morphed += usize::from(*k > 0.0 && (q[0] % 2 == 1 || q[1] % 2 == 1));
    }
    println!(
        "{} vertices ({morphed} morphed odd ones): worst offset {worst} m",
        queries.len()
    );
    assert!(morphed > queries.len() / 4, "{morphed} morphed");
}

/// The vertex stage's height (`cdlod_vertex`, before the curvature drop) at every vertex of
/// unmorphed LOD 0 and LOD 3 patches equals `drawn_ground_m` at that vertex, over rough fields
/// with random ecology read through the shell's `ecology_image`, from two render origins.
/// The brief's bound is 1e-4 m; the heights here reach 4 km, where an f32 ulp is 4.9e-4 m, so
/// the bound is 1e-4 m or two ulps of the height, whichever is larger (the bilinear reads may
/// fuse a multiply into their additions on the GPU, half an ulp each).
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_drawn_ground_matches_rust() {
    use timefly_core::terrain::drawn_ground::vertex_ground_m;
    use timefly_core::terrain::drawn_ground_m;
    let mut grid = ecology_grid();
    // Level grounds (`GroundShape::Level`) at two of the places below: the relief goes with the
    // slope on them, and comes back over their banks.
    use timefly_core::region::{ground_feature::GroundFeature, level_ground::LevelGround};
    let level = [[10.0, 6.0], [3_535.0, -1_938.0]].map(|at: [f32; 2]| {
        let height = blended_height_m(&grid, at[0].into(), at[1].into());
        GroundFeature::level(at, [6.0, 4.0], 0.4, height, 5.0)
    });
    grid.inner
        .set_level_ground(LevelGround::new(level.to_vec()));
    // And a waterfall's survey over the third, with a city's hills over the last.
    use timefly_core::region::falls_ground::test_falls;
    grid.inner.set_falls(test_falls(-85_900.0, 71_600.0));
    let settings = LodSettings::region();
    let rig = MorphRig::new(&grid);
    let centre = settings.centre_cells();
    // Patches of LOD 0 and LOD 3 around five places in the inner field (outside the blend
    // band), unmorphed: their morph starts far beyond any camera.
    let mut patches = Vec::new();
    for lod in [0u32, 3] {
        let size_cells = settings.patch_quads << lod;
        for (dx, dz) in [
            (0i64, 0i64),
            (12_345, -6_789),
            (-300_001, 250_003),
            (350_000, 380_000),
            (-300_500, 247_500),
        ] {
            for (px, pz) in [(0, 0), (1, 0), (0, 1)] {
                let at = |c: i64, p: i64| {
                    let cell = (i64::from(centre) + c) as u32 / size_cells * size_cells;
                    cell + p as u32 * size_cells
                };
                let cells = [at(dx, px), at(dz, pz)];
                let root = -settings.extent_m() / 2.0;
                let quad = settings.finest_quad_m();
                patches.push(Patch {
                    origin_m: cells.map(|c| root + f64::from(c) * quad),
                    size_m: settings.patch_size_m(lod),
                    lod,
                    morph_range_m: [1.0e9, 2.0e9],
                });
            }
        }
    }
    let n = settings.patch_quads + 1;
    let queries: Vec<[u32; 4]> = (0..patches.len() as u32)
        .flat_map(|slot| (0..n * n).map(move |v| [v % n, v / n, slot, 0]))
        .collect();
    let (mut worst, mut worst_ulps, mut checked, mut relief) = (0.0f32, 0.0f32, 0, 0.0f32);
    let (mut levelled, mut surveyed, mut hills) = (0, 0, 0);
    let city = grid.inner.falls().patches().iter().find(|p| p.land);
    let city = city.expect("the test's survey has a city's hills");
    for at in [[0.0, 0.0], [-60_937.5, 4_687.5]] {
        let origin = render_origin(at);
        let camera = origin.to_render(DVec3::new(at[0], 3_000.0, at[1]));
        let instances = patch_instances(&patches, &settings);
        let params = TerrainParams::new(&grid, &settings)
            .with_origin(origin.cells(&settings))
            .with_camera(camera)
            .with_ground(0.0);
        let bytes = terrain_buffer_bytes(&params, &instances, instances.len());
        let got = rig.run(&bytes, &queries);
        for (q, (g, k)) in queries.iter().zip(&got) {
            let patch = &patches[q[2] as usize];
            assert_eq!(*k, 0.0, "unmorphed");
            let first = patch.origin_cells(&settings);
            let step = 1u32 << patch.lod;
            let cell = [first[0] + q[0] * step, first[1] + q[1] * step];
            let root = -settings.extent_m() / 2.0;
            let quad = settings.finest_quad_m();
            let (x, z) = (
                root + f64::from(cell[0]) * quad,
                root + f64::from(cell[1]) * quad,
            );
            let want = drawn_ground_m(&grid, &settings, x, z, patch.lod);
            assert_eq!(want, vertex_ground_m(&grid, &settings, cell, patch.lod));
            let d = (g[2] - want).abs();
            let tolerance = 1e-4f32.max(2.0 * ulp(want));
            assert!(
                d <= tolerance,
                "LOD {} cell {cell:?}: gpu {} vs drawn {want} ({d:e} > {tolerance:e})",
                patch.lod,
                g[2]
            );
            worst = worst.max(d);
            worst_ulps = worst_ulps.max(d / ulp(want));
            relief = relief.max((want - blended_height_m(&grid, x, z)).abs());
            checked += 1;
            levelled += usize::from(level.iter().any(|pad| pad.elevation_m == want));
            surveyed += usize::from(grid.inner.falls().near(x, z, 0.0));
            hills += usize::from(city.weight(x as f32, z as f32) > 0.0);
        }
    }
    assert!(levelled > 100, "{levelled} vertices on a level ground");
    assert!(
        surveyed > 1_000,
        "{surveyed} vertices on a waterfall's survey"
    );
    assert!(hills > 1_000, "{hills} vertices on a city's survey");
    println!(
        "{checked} vertices: worst {worst:e} m ({worst_ulps} ulp of the height), relief up to {relief} m"
    );
    // Fix round 1's 2D noise vanishes on its own lattice, so at LOD 3's vertices only the two
    // coarse octaves move the ground.
    assert!(relief > 0.2, "the relief barely shows ({relief} m)");

    // Partly morphed (fix round 1, ruling R5-3): the same patches with their morph band laid
    // across them, so most vertices slide part of the way. The CPU twin of such a vertex is
    // `detail_relief_m` at its whole cells and offset −slide (from the GPU's own morph factor),
    // on the ecology at its morphed position, with quads `quad × 2^lod × (1 + k)`.
    use timefly_core::terrain::detail::{FINEST_QUAD_M, detail_relief_m};
    use timefly_core::terrain::drawn_ground::detail_ecology;
    let at = [0.0, 0.0];
    let origin = render_origin(at);
    let camera_local = DVec3::new(at[0], 3_000.0, at[1]);
    let morphing: Vec<Patch> = patches
        .iter()
        .map(|p| {
            let c = DVec3::new(
                p.origin_m[0] + p.size_m / 2.0,
                0.0,
                p.origin_m[1] + p.size_m / 2.0,
            );
            let d = (c - camera_local).length() as f32;
            let half = p.size_m as f32;
            Patch {
                morph_range_m: [d - half, d + half],
                ..*p
            }
        })
        .collect();
    let instances = patch_instances(&morphing, &settings);
    let params = TerrainParams::new(&grid, &settings)
        .with_origin(origin.cells(&settings))
        .with_camera(origin.to_render(camera_local))
        .with_ground(0.0);
    let bytes = terrain_buffer_bytes(&params, &instances, instances.len());
    let got = rig.run_with_relief(&bytes, &queries);
    let (mut worst_relief, mut partial, mut engaged) = (0.0f32, 0, 0);
    for (q, (_, k, gpu_relief)) in queries.iter().zip(&got) {
        let patch = &morphing[q[2] as usize];
        let first = patch.origin_cells(&settings);
        let step = 1u32 << patch.lod;
        let cell = [first[0] + q[0] * step, first[1] + q[1] * step];
        let slide = [q[0], q[1]].map(|i| (i & 1) as f32 * *k * step as f32);
        let root = -settings.extent_m() / 2.0;
        let quad = settings.finest_quad_m();
        let (x, z) = (
            root + (f64::from(cell[0]) - f64::from(slide[0])) * quad,
            root + (f64::from(cell[1]) - f64::from(slide[1])) * quad,
        );
        let [roughness, fade] = detail_ecology(&grid, x, z);
        let lod_quad = FINEST_QUAD_M * step as f32 * (1.0 + *k);
        let want = detail_relief_m(cell, [-slide[0], -slide[1]], roughness, fade, lod_quad)
            * grid.inner.level_ground().relief_share(x, z)
            * grid.inner.falls().relief_share(x as f32, z as f32)
            * (1.0 - grid.inner.falls().surveyed_share(x as f32, z as f32));
        let d = (gpu_relief - want).abs();
        assert!(
            d <= MORPHED_RELIEF_TOLERANCE_M,
            "LOD {} cell {cell:?} k {k}: gpu relief {gpu_relief} vs {want} ({d:e})",
            patch.lod
        );
        worst_relief = worst_relief.max(d);
        partial += usize::from(*k > 0.0 && *k < 1.0);
        engaged += usize::from(*k > 0.0 && *k < 1.0 && want.abs() > 0.05);
    }
    println!(
        "{} partly morphable vertices: {partial} partly morphed, {engaged} of them with relief over \
         5 cm; worst relief {worst_relief:e} m",
        queries.len()
    );
    assert!(partial > queries.len() / 2, "only {partial} partly morphed");
    assert!(
        engaged > 1_000,
        "only {engaged} partly morphed vertices carry relief"
    );
}

/// [`morph_grid`] with a meandering gorge one or two texels wide cut 900 m into the inner field
/// between rows 300 and 700, its wet river texels' water 10 m over their ground. Returns the
/// grid and the river texels `(col, row)`.
pub(super) fn gorge_grid() -> (RegionGrid, Vec<(usize, usize)>) {
    let mut grid = morph_grid();
    let n = grid.inner.res() as usize;
    let mut river = Vec::new();
    let mut last: Option<usize> = None;
    for row in 300..700usize {
        let col = (512.0 + 60.0 * (row as f64 * 0.03).sin()).round() as usize;
        let from = last.unwrap_or(col);
        for c in from.min(col)..=from.max(col) {
            river.push((c, row));
        }
        last = Some(col);
    }
    for &(c, r) in &river {
        let i = r * n + c;
        grid.inner.elevation_m_mut()[i] -= 900.0;
        grid.inner.water_level_m_mut()[i] = grid.inner.elevation_m()[i] + 10.0;
        grid.inner.river_mut()[i] = timefly_core::region::grid::encode_river(5.0, 1.0, 0.0, 0.0);
    }
    (grid, river)
}

/// The Grand Canyon fix (2026-11-29): coarse vertices near a river sit on its floor on the GPU
/// as `vertex_ground_m` puts them, read from the height texture's river-floor mips; partly
/// morphed ones blend their own LOD's floor at their cell into the next LOD's at the cell they
/// slide to, `own (1 − k) + next k` over the blended height at the morphed position. LODs 9 and 10
/// (quads no wider than a texel, which only a fine shore lowers), 11,
/// 13 and 16 (quads of 2, 8 and 64 texels) over a 900 m gorge; both the lowering and the blend
/// between two different floors are engaged.
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_river_floors_match_rust() {
    let (grid, river) = gorge_grid();
    check_lowered_vertices(&grid, &river);
}

/// New York's tidal rivers (2026-12-27): the same for standing water about 50 m under its banks,
/// whose shores sink under it by [`shore_share`]: in full at LODs 13 and 16, in part at LOD 11.
///
/// [`shore_share`]: timefly_core::terrain::river_floor::shore_share
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_shores_sink_as_in_rust() {
    let (mut grid, channel) = gorge_grid();
    let field = &mut grid.inner;
    let n = field.res() as usize;
    for i in 0..n * n {
        let land = 45.0 + (i / n % 7 + i % n % 5) as f32;
        field.elevation_m_mut()[i] = land;
        field.water_level_m_mut()[i] = land - 64.0;
    }
    for &(c, r) in &channel {
        let i = r * n + c;
        field.river_mut()[i] = timefly_core::region::grid::RIVER_NONE;
        field.elevation_m_mut()[i] = -10.0;
        field.water_level_m_mut()[i] = 0.0;
    }
    let (col, row) = channel[200];
    let shore = timefly_core::region::fine_shore::test_shore(col as u32 + 3, row as u32 + 3);
    field.set_shore(shore);
    check_lowered_vertices(&grid, &channel);
}

/// Where rivers meet, the ground beside their own courses (`joined_river`) is the CPU's: the cells
/// of [`test_joins`] under fine quads, over texels that are all one river's.
///
/// [`test_joins`]: timefly_core::region::river_joins::test_joins
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_banks_where_rivers_meet_match_rust() {
    use timefly_core::region::grid::encode_river;
    use timefly_core::region::river_joins::test_joins;
    use timefly_core::terrain::drawn_ground::vertex_ground_m;
    let (mut grid, _) = gorge_grid();
    let field = &mut grid.inner;
    let (col, row, n) = (520u32, 516u32, field.res());
    let spacing = field.spacing_m() as f32;
    for (r, c) in (0..14u32).flat_map(|r| (0..22u32).map(move |c| (r, c))) {
        let i = ((row + r - 2) * n + col + c - 2) as usize;
        let offset = (r as f32 - 2.4) * spacing;
        field.elevation_m_mut()[i] = 20.0 + 1.5 * offset.abs() / spacing;
        field.water_level_m_mut()[i] = 23.0 + 0.01 * c as f32;
        field.river_mut()[i] = encode_river(75.0 - offset.abs(), 1.0, 0.0, offset);
    }
    let texels = grid.clone();
    grid.inner.set_river_joins(test_joins(col, row));
    let settings = LodSettings::region();
    let rig = MorphRig::new(&grid);
    let (size, quad) = (grid.inner.size_m, settings.finest_quad_m());
    let cells = settings.field_cells(size, grid.inner.spacing_m()).unwrap();
    let root = -settings.extent_m() / 2.0;
    let lod = 5u32;
    let step = settings.patch_quads << lod;
    let [x0, z0] = [col, row].map(|t| (cells.start + t * cells.per_texel) / step);
    let patches: Vec<Patch> = (0..5)
        .flat_map(|x| (0..3).map(move |z| [x0 + x, z0 + z]))
        .map(|p| Patch {
            origin_m: p.map(|p| root + f64::from(p * step) * quad),
            size_m: settings.patch_size_m(lod),
            lod,
            morph_range_m: [1.0e9, 2.0e9],
        })
        .collect();
    let n = settings.patch_quads + 1;
    let queries: Vec<[u32; 4]> = (0..patches.len() as u32)
        .flat_map(|slot| (0..n * n).map(move |v| [v % n, v / n, slot, 0]))
        .collect();
    let origin = render_origin([0.0, 0.0]);
    let instances = patch_instances(&patches, &settings);
    let params = TerrainParams::new(&grid, &settings)
        .with_origin(origin.cells(&settings))
        .with_camera(origin.to_render(DVec3::new(0.0, 3_000.0, 0.0)))
        .with_ground(0.0);
    let got = rig.run_full(
        &terrain_buffer_bytes(&params, &instances, instances.len()),
        &queries,
    );
    let mut moved = 0;
    for (q, (g, _)) in queries.iter().zip(&got) {
        let first = patches[q[2] as usize].origin_cells(&settings);
        let cell = [first[0] + (q[0] << lod), first[1] + (q[1] << lod)];
        let want = vertex_ground_m(&grid, &settings, cell, lod);
        // The distance to a course rounds a few times more than a height does.
        assert!(
            (g[2] - want).abs() < 2e-3,
            "{cell:?}: gpu {} vs {want}",
            g[2]
        );
        moved += usize::from((vertex_ground_m(&texels, &settings, cell, lod) - want).abs() > 0.1);
    }
    assert!(moved > 300, "the courses move {moved} vertices");
}

/// Compares the GPU's vertices round the wet texels `river` with their CPU twins, unmorphed and
/// partly morphed, where their height is the ground lowered to the water beside it.
fn check_lowered_vertices(grid: &RegionGrid, river: &[(usize, usize)]) {
    use timefly_core::terrain::detail::FINEST_QUAD_M;
    use timefly_core::terrain::drawn_ground::vertex_ground_m;
    use timefly_core::terrain::quad_height_m;
    use timefly_core::terrain::river_floor::lowered_m;
    let settings = LodSettings::region();
    let rig = MorphRig::new(grid);
    let cells = settings
        .field_cells(grid.inner.size_m, grid.inner.spacing_m())
        .expect("the inner field sits on whole cells");
    let root = -settings.extent_m() / 2.0;
    let quad = settings.finest_quad_m();
    let mut patches = Vec::new();
    for lod in [9u32, 10, 11, 13, 16] {
        let size = settings.patch_quads << lod;
        for &(c, r) in [river[40], river[200], river[333]].iter() {
            let at = |t: usize| (cells.start + t as u32 * cells.per_texel) / size * size;
            for (px, pz) in [(0u32, 0u32), (1, 0), (0, 1), (1, 1)] {
                let origin = [at(c) - px * size, at(r) - pz * size];
                patches.push(Patch {
                    origin_m: origin.map(|o| root + f64::from(o) * quad),
                    size_m: settings.patch_size_m(lod),
                    lod,
                    morph_range_m: [1.0e9, 2.0e9],
                });
            }
        }
    }
    patches.dedup_by(|a, b| a.origin_m == b.origin_m && a.lod == b.lod);
    let n = settings.patch_quads + 1;
    let queries: Vec<[u32; 4]> = (0..patches.len() as u32)
        .flat_map(|slot| (0..n * n).map(move |v| [v % n, v / n, slot, 0]))
        .collect();
    let camera_local = DVec3::new(0.0, 3_000.0, 0.0);
    let origin = render_origin([0.0, 0.0]);
    let run = |patches: &[Patch]| {
        let instances = patch_instances(patches, &settings);
        let params = TerrainParams::new(grid, &settings)
            .with_origin(origin.cells(&settings))
            .with_camera(origin.to_render(camera_local))
            .with_ground(0.0);
        rig.run_full(
            &terrain_buffer_bytes(&params, &instances, instances.len()),
            &queries,
        )
    };
    let vertex = |patch: &Patch, q: &[u32; 4]| {
        let first = patch.origin_cells(&settings);
        let step = 1u32 << patch.lod;
        ([first[0] + q[0] * step, first[1] + q[1] * step], step)
    };
    // The blend band's weight rounds differently in f32 on the GPU (`drawn_ground`'s docs):
    // compare only the unblended inner field, as `wesl_drawn_ground_matches_rust` does.
    let e0 = grid.inner.size_m / 2.0
        - timefly_core::terrain::BLEND_APRON_TEXELS * grid.apron.spacing_m();
    let unblended = |x: f64, z: f64| x.abs().max(z.abs()) < e0;

    // Unmorphed: the GPU's height is the CPU twin's.
    let (mut lowered, mut worst) = (0, 0.0f32);
    for (q, (g, e)) in queries.iter().zip(&run(&patches)) {
        let (k, drop) = (&e[0], e[2]);
        let patch = &patches[q[2] as usize];
        assert_eq!(*k, 0.0, "unmorphed");
        let (cell, _) = vertex(patch, q);
        let (x, z) = (
            root + f64::from(cell[0]) * quad,
            root + f64::from(cell[1]) * quad,
        );
        if !unblended(x, z) {
            continue;
        }
        let want = vertex_ground_m(grid, &settings, cell, patch.lod);
        let d = (g[2] - want).abs();
        let tolerance = 1e-4f32.max(2.0 * ulp(want));
        assert!(
            d <= tolerance,
            "LOD {} cell {cell:?}: gpu {} vs {want} ({d:e})",
            patch.lod,
            g[2]
        );
        worst = worst.max(d);
        // The fragment paints by the height before the lowering: the drop is exactly it.
        let lod_quad = FINEST_QUAD_M * (1u32 << patch.lod) as f32;
        let h = quad_height_m(grid, x, z, lod_quad);
        let want_drop = h - lowered_m(&grid.inner, &settings, cell, patch.lod, h);
        assert!(
            (drop - want_drop).abs() <= 1e-4f32.max(2.0 * ulp(h)),
            "LOD {} cell {cell:?}: river drop {drop} vs {want_drop}",
            patch.lod
        );
        lowered += usize::from(want < h - 1.0);
    }
    println!(
        "{} vertices, {lowered} lowered onto a river floor; worst {worst:e} m",
        queries.len()
    );
    assert!(lowered > 100, "only {lowered} vertices lowered");

    // Partly morphed: the morph band laid across each patch.
    let morphing: Vec<Patch> = patches
        .iter()
        .map(|p| {
            let c = DVec3::new(
                p.origin_m[0] + p.size_m / 2.0,
                0.0,
                p.origin_m[1] + p.size_m / 2.0,
            );
            let d = (c - camera_local).length() as f32;
            let half = p.size_m as f32;
            Patch {
                morph_range_m: [d - half, d + half],
                ..*p
            }
        })
        .collect();
    let (mut blended, mut worst) = (0, 0.0f32);
    for (q, (g, e)) in queries.iter().zip(&run(&morphing)) {
        let (k, drop) = (&e[0], e[2]);
        let patch = &morphing[q[2] as usize];
        let (cell, step) = vertex(patch, q);
        let odd = [q[0] & 1, q[1] & 1];
        let slide = odd.map(|o| o as f32 * *k * step as f32);
        let (x, z) = (
            root + (f64::from(cell[0]) - f64::from(slide[0])) * quad,
            root + (f64::from(cell[1]) - f64::from(slide[1])) * quad,
        );
        if !unblended(x, z) {
            continue;
        }
        let h = quad_height_m(grid, x, z, FINEST_QUAD_M * step as f32 * (1.0 + *k));
        let own = lowered_m(&grid.inner, &settings, cell, patch.lod, h);
        let slid = [cell[0] - odd[0] * step, cell[1] - odd[1] * step];
        let next = lowered_m(&grid.inner, &settings, slid, patch.lod + 1, h);
        let want = own * (1.0 - *k) + next * *k;
        let d = (g[2] - want).abs();
        assert!(
            d <= MORPHED_FLOOR_TOLERANCE_M,
            "LOD {} cell {cell:?} k {k}: gpu {} vs {want} (own {own}, next {next}; {d:e})",
            patch.lod,
            g[2]
        );
        worst = worst.max(d);
        assert!(
            (drop - (h - want)).abs() <= MORPHED_FLOOR_TOLERANCE_M,
            "LOD {} cell {cell:?} k {k}: river drop {drop} vs {}",
            patch.lod,
            h - want
        );
        blended += usize::from(*k > 0.0 && *k < 1.0 && (own - next).abs() > 1.0);
    }
    println!("{blended} partly morphed vertices between two different floors; worst {worst:e} m");
    assert!(blended > 50, "only {blended} vertices blend two floors");
}

/// How far a partly morphed vertex's height may sit from its CPU twin over the gorge (m): the
/// bilinear height at the morphed position, whose texel coordinate the GPU rounds in f32 (1/8
/// cell, under 4 cm on these slopes), times the morph factor's few ulps, plus the blend's.
const MORPHED_FLOOR_TOLERANCE_M: f32 = 0.05;

/// How far a partly morphed vertex's relief may sit from its CPU twin (m): the detail's own 1e-6
/// plus the ecology read at the morphed position, whose texel coordinate the GPU rounds in f32
/// (`f32(cell − start) − slide`, an ulp of up to 2^20 cells, 1/8 cell) where the CPU is exact.
const MORPHED_RELIEF_TOLERANCE_M: f32 = 1e-4;

const NORMAL_ENTRY: &str = r#"
@group(0) @binding(0) var<storage, read> terrain: TerrainBuffer;
@group(0) @binding(1) var inner_height: texture_2d<f32>;
@group(0) @binding(2) var apron_height: texture_2d<f32>;
@group(0) @binding(3) var<storage, read> queries: array<vec4<f32>>;   // (render x, z, 0, 0)
// Two per query: (normal, 0), then (the local xz looked up, 0, 0).
@group(0) @binding(4) var<storage, read_write> out: array<vec4<f32>>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let n = id.x;
    if (2u * n + 1u >= arrayLength(&out)) {
        return;
    }
    // As terrain.wesl's fragment does: a render-space position, lit at its region-local xz.
    let local = to_local(terrain.params, queries[n].xy);
    out[2u * n] = vec4<f32>(terrain_normal(inner_height, apron_height, terrain.params, local), 0.0);
    out[2u * n + 1u] = vec4<f32>(local, 0.0, 0.0);
}
"#;

/// Per-component agreement of the GPU and Rust normals. The GPU finds the texel in f32, so far from
/// the field's corner each height is read up to about 0.012 m off its place. On ground as steep as
/// this rough field's that is some 0.07 m of height, and over a 2-texel baseline of 586 m two such
/// reads tilt the normal by up to about 2.7e-4 (the worst of 60,000 points; 18 passed 2e-4).
const NORMAL_TOLERANCE: f32 = 4.0e-4;

/// The same by a canal's narrow bed, which the light reads 2 m to each side. The GPU finds the
/// texel in f32, some 150 km from the field's corner, so a height is read up to 0.012 m off its
/// place: on ground as steep as this rough field's, two such reads 4 m apart tilt the normal by
/// up to about 5e-3 (0.0041 is the worst of 2,048 points).
const BED_NORMAL_TOLERANCE: f32 = 5.0e-3;

#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_normal_matches_rust() {
    use timefly_core::region::ground_feature::{GroundFeature, GroundShape};
    use timefly_core::terrain::lit_height_m;
    // Giza, with its landmark pads laid as the region build lays them, and the banks of the docks
    // on Egypt's coast. The normal lights a pad as the land it was cut from and a pad alone never
    // shortens its step to 8 m, where a bank does; a grid with neither reaches no such rule, on
    // either side.
    let center = geo_to_render(latlon_to_geo(29.9792, 31.1342));
    let mut grid = RegionGrid {
        spec: RegionSpec::new(center, YearsBp(0.0), 1),
        inner: rough_field(REGION_RES, REGION_SIZE_M, 3),
        apron: rough_field(APRON_RES, APRON_SIZE_M, 4),
        boulders: Vec::new(),
    };
    timefly_core::works::grade(&mut grid, &timefly_core::terrain::drawn::field_wet);
    let features = grid.ground_features().to_vec();
    let pads: Vec<_> = features.iter().filter(|c| c.is_pad()).collect();
    let banks = features.len() - pads.len();
    assert!(
        pads.len() >= 5 && banks >= 5,
        "{} pads and {banks} banks round Giza",
        pads.len()
    );
    // A canal's narrow bed by them, which the light reads at 2 m, not a texel: held to
    // `BED_NORMAL_TOLERANCE`, still far finer than a step of 8 m would miss by.
    let canal = GroundFeature {
        centre: [-300.0, 200.0],
        half_span_m: 60.0,
        elevation_m: lit_height_m(&grid, -300.0, 200.0) - 4.0,
        shape: GroundShape::Bed {
            yaw_rad: 0.4,
            half_width_m: 8.0,
            shoulder_m: 5.0,
        },
    };
    grid.inner.ground_features_mut().insert(0, canal);
    let settings = LodSettings::region();
    let camera = Vec3::new(-20_000.0, 3_000.0, 35_000.0);

    // Points near the camera, across the blend, and far out in the apron (up to 1,600 km).
    let mut rng = SplitMix(0x7F1E_0008);
    let mut queries: Vec<[f32; 4]> = Vec::new();
    for k in 0..512 {
        let reach = [20_000.0, 160_000.0, 600_000.0, 1_600_000.0][k % 4];
        let x = (rng.unit() * 2.0 - 1.0) * reach;
        let z = (rng.unit() * 2.0 - 1.0) * reach;
        queries.push([x.clamp(-1.19e6, 1.19e6), z.clamp(-1.19e6, 1.19e6), 0.0, 0.0]);
    }
    // Round every pad and bank: half inside its reach, on it and across its bank; half out to where a
    // tap one texel away reaches back onto it.
    let texel = grid.inner.spacing_m();
    // Each draws from a seed of its own place, so a new landmark never moves another's points.
    for feature in features.iter().chain([&canal]) {
        let [cx, cz] = feature.centre;
        let place = (u64::from(cx.to_bits()) << 32) | u64::from(cz.to_bits());
        let mut rng = SplitMix(0x7F1E_0008 ^ place);
        for k in 0..64 {
            let span = feature.reach() + [0.0, 1.5 * texel as f32][k % 2];
            let x = cx + (rng.unit() * 2.0 - 1.0) * span;
            let z = cz + (rng.unit() * 2.0 - 1.0) * span;
            queries.push([x, z, 0.0, 0.0]);
        }
    }
    // A point on steep ground far east of Giza, where the rounding tilts the normal by 0.00023.
    queries.push([117_976.93, 39_542.523, 0.0, 0.0]);
    // A point on steep ground by the canal, where the rounding tilts the normal by 0.0023.
    queries.push([-299.053_38, 197.902_5, 0.0, 0.0]);

    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface: None,
        force_fallback_adapter: false,
        apply_limit_buckets: false,
    }))
    .expect("a GPU adapter");
    println!("adapter: {:?}", adapter.get_info());
    let (device, queue) =
        block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).expect("device");
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("normal parity"),
        source: wgpu::ShaderSource::Wgsl(format!("{}\n{NORMAL_ENTRY}", cdlod_wgsl()).into()),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("normal parity"),
        layout: None,
        module: &module,
        entry_point: Some("main"),
        compilation_options: Default::default(),
        cache: None,
    });
    let [inner, apron] = height_textures(&device, &queue, &grid);
    let storage = |label, data: &[u8]| {
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(label),
            contents: data,
            usage: wgpu::BufferUsages::STORAGE,
        })
    };
    // `terrain_normal` from the render origin `origin`, at the render-space image of each
    // query: per query the normal and the local xz the shader looked up.
    let run = |origin: &RenderOrigin| -> Vec<([f32; 3], [f32; 2])> {
        let params = TerrainParams::new(&grid, &settings)
            .with_origin(origin.cells(&settings))
            .with_camera(origin.to_render(camera.as_dvec3()));
        let buffer_bytes = terrain_buffer_bytes(&params, &[], 1);
        let render: Vec<[f32; 4]> = queries
            .iter()
            .map(|q| {
                let r = origin.to_render(DVec3::new(q[0].into(), 0.0, q[1].into()));
                [r.x, r.z, 0.0, 0.0]
            })
            .collect();
        let volcanic = storage(
            "volcanic",
            bytemuck::cast_slice(&timefly::terrain::material::feature_rows(&grid)),
        );
        let terrain_buf = storage("terrain", &buffer_bytes);
        let query_buf = storage("queries", bytemuck::cast_slice(&render));
        let bytes = (queries.len() * 32) as u64;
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
                    binding: 7,
                    resource: volcanic.as_entire_binding(),
                },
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
            ],
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.dispatch_workgroups(queries.len().div_ceil(64) as u32, 1, 1);
        }
        encoder.copy_buffer_to_buffer(&out_buf, 0, &read_buf, 0, bytes);
        queue.submit([encoder.finish()]);
        read_buf
            .slice(..)
            .map_async(wgpu::MapMode::Read, |r| r.expect("map"));
        device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("poll");
        let got: Vec<[f32; 4]> =
            bytemuck::cast_slice(&read_buf.slice(..).get_mapped_range().expect("mapped range"))
                .to_vec();
        got.chunks(2)
            .map(|g| ([g[0][0], g[0][1], g[0][2]], [g[1][0], g[1][1]]))
            .collect()
    };

    // From the centre and from two recentred origins (M4 Task 1's `to_local`, carried into Task
    // 2): the reference runs at the local xz the shader reconstructed.
    for at in MORPH_ORIGINS {
        let origin = render_origin(at);
        let got = run(&origin);
        let (mut worst, mut worst_tilt_deg, mut moved) = (0.0f32, 0.0f64, 0);
        // Queries inside a pad's reach, where a pad must not shorten the step, and queries one
        // of whose taps reads ground a pad has moved, which the normal must not see.
        let (mut in_reach, mut tapped) = (0, 0);
        for (q, (g, local)) in queries.iter().zip(&got) {
            if at == [0.0, 0.0] {
                assert_eq!(*local, [q[0], q[1]]);
            }
            moved += usize::from(*local != [q[0], q[1]]);
            for c in 0..2 {
                // An ulp of the larger of the render and local coordinates: each rounds once.
                let scale = q[c].abs().max((q[c] - at[c] as f32).abs());
                assert!(
                    (local[c] - q[c]).abs() <= ulp(scale.max(1.0)),
                    "to_local gave {local:?} for {q:?} from {at:?}"
                );
            }
            let (x, z) = (f64::from(local[0]), f64::from(local[1]));
            in_reach += usize::from(pads.iter().any(|pad| {
                let [cx, cz] = pad.centre;
                (local[0] - cx).abs().max((local[1] - cz).abs()) <= pad.reach()
            }));
            tapped += usize::from(
                [(-texel, 0.0), (texel, 0.0), (0.0, -texel), (0.0, texel)]
                    .iter()
                    .any(|(dx, dz)| {
                        blended_height_m(&grid, x + dx, z + dz)
                            != lit_height_m(&grid, x + dx, z + dz)
                    }),
            );
            let want = surface_normal(&grid, [f64::from(camera.x), f64::from(camera.z)], x, z);
            let [cx, cz] = canal.centre;
            let by_canal = (local[0] - cx).abs().max((local[1] - cz).abs()) <= canal.reach();
            let tolerance = if by_canal {
                BED_NORMAL_TOLERANCE
            } else {
                NORMAL_TOLERANCE
            };
            for c in 0..3 {
                let diff = (g[c] - want[c]).abs();
                worst = worst.max(diff);
                assert!(
                    diff <= tolerance,
                    "({}, {}) from origin {at:?}, component {c}: gpu {g:?} vs rust {want:?} \
                     (diff {diff})",
                    local[0],
                    local[1],
                );
            }
            // The far points carry the curvature tilt: a flat-terrain normal would be off by
            // d/R.
            let d = f64::from((local[0] - camera.x).hypot(local[1] - camera.z));
            worst_tilt_deg = worst_tilt_deg.max((d / 6_371_000.0).atan().to_degrees());
        }
        println!(
            "{} normals from origin {at:?}: worst component diff {worst:.2e}; largest curvature \
             tilt checked {worst_tilt_deg:.1} deg; {moved} looked up an ulp off the query; \
             {in_reach} inside a pad's reach, {tapped} with a tap on a pad's ground",
            queries.len()
        );
        assert!(worst_tilt_deg > 10.0);
        assert!(
            in_reach >= 100 && tapped >= 100,
            "{in_reach} in reach, {tapped} tapped"
        );
    }
}

const SNOWLINE: &str = include_str!("../../assets/shaders/snowline.wesl");

const SNOWLINE_ENTRY: &str = r#"
@group(0) @binding(0) var<storage, read> queries: array<vec4<f32>>;   // (lat, anomaly, byte, -)
@group(0) @binding(1) var<storage, read_write> out: array<f32>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let n = id.x;
    if (n >= arrayLength(&out)) {
        return;
    }
    let q = queries[n];
    out[n] = snowline_m(q.x, q.y, snowline_raise_from_byte(u32(q.z)));
}
"#;

#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_snowline_matches_rust() {
    use timefly_core::region::biome::snowline_with_raise_m;
    use timefly_core::region::grid::{SURFACE_SHORE, decode_snowline_raise};
    let lats = [
        -90.0f32, -63.0, -46.5, -20.0, 0.0, 10.0, 20.0, 20.5, 30.0, 46.5, 60.0, 63.0, 80.0, 85.0,
        90.0,
    ];
    let anomalies = [
        50.0f32, 8.96, 0.0, -10.0, -60.0, -120.0, -125.0, -144.0, -150.0, -400.0,
    ];
    // Surface byte 3 values: no raise, steps through the range, the shore bit set (ruling R27).
    let bytes = [0u8, 1, 37, 64, 126, 127, SURFACE_SHORE | 90, 255];
    let queries: Vec<[f32; 4]> = lats
        .iter()
        .flat_map(|&lat| anomalies.iter().map(move |&a| (lat, a)))
        .flat_map(|(lat, a)| bytes.iter().map(move |&b| [lat, a, f32::from(b), 0.0]))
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
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("snowline parity"),
        source: wgpu::ShaderSource::Wgsl(format!("{SNOWLINE}\n{SNOWLINE_ENTRY}").into()),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("snowline parity"),
        layout: None,
        module: &module,
        entry_point: Some("main"),
        compilation_options: Default::default(),
        cache: None,
    });
    let query_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("queries"),
        contents: bytemuck::cast_slice(&queries),
        usage: wgpu::BufferUsages::STORAGE,
    });
    let bytes = (queries.len() * 4) as u64;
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
                resource: query_buf.as_entire_binding(),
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
        pass.dispatch_workgroups(queries.len().div_ceil(64) as u32, 1, 1);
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

    // f32 against f64 on values up to 6,500 m: a few thousandths of a metre.
    let mut worst = 0.0f64;
    for (q, g) in queries.iter().zip(&got) {
        let want = snowline_with_raise_m(
            f64::from(q[0]),
            f64::from(q[1]),
            decode_snowline_raise(q[2] as u8),
        );
        let diff = (f64::from(*g) - want).abs();
        worst = worst.max(diff);
        assert!(
            diff < 0.01,
            "lat {} anomaly {} byte {}: gpu {g} vs rust {want}",
            q[0],
            q[1],
            q[2]
        );
    }
    println!("{} snowlines: worst diff {worst:.2e} m", queries.len());
}

const PLANET: &str = include_str!("../../assets/shaders/planet.wesl");

const PLANET_ENTRY: &str = r#"
struct Query {
    xz: vec2<f32>,
    pad: vec2<f32>,
    center: vec4<f32>,
    north: vec4<f32>,
    east: vec4<f32>,
}
@group(0) @binding(0) var<storage, read> queries: array<Query>;
@group(0) @binding(1) var<storage, read_write> out: array<vec4<f32>>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let n = id.x;
    if (n >= arrayLength(&out)) {
        return;
    }
    let q = queries[n];
    out[n] = vec4<f32>(
        planet_position_m(q.xz, q.center.xyz, q.north.xyz, q.east.xyz, q.center.w),
        0.0,
    );
}
"#;

/// `planet_position_m` (`planet.wesl`) against `EARTH_RADIUS_M * FrameBasis::local_to_dir`, for
/// frames at (0, 0), (45, 10), (89, 0) and (36.1, -179.9) with x and z over +-1.7e6 m. The bound
/// is 2 m, which covers f32 rounding at Earth's radius (one ulp there is 0.5 m).
/// Measured maximum error: 0.906 m (324 positions, Apple GPU/Metal).
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_planet_position_matches_rust() {
    use timefly_core::region::frame::{EARTH_RADIUS_M, RegionFrame};
    let frames: Vec<RegionFrame> = [(0.0, 0.0), (45.0, 10.0), (89.0, 0.0), (36.1, -179.9)]
        .iter()
        .map(|&(lat, lon)| RegionFrame::at(lat, lon))
        .collect();
    let steps = [
        -1.7e6f64, -1.2e6, -5.0e5, -1.0e4, 0.0, 3.3e3, 4.0e5, 9.0e5, 1.7e6,
    ];
    // (xz, pad, center.xyzw, north.xyz0, east.xyz0) as f32s.
    let mut queries: Vec<[f32; 16]> = Vec::new();
    let mut truth: Vec<DVec3> = Vec::new();
    for f in &frames {
        let basis = f.basis();
        for &x in &steps {
            for &z in &steps {
                let c = basis.center;
                let (n, e) = (basis.north, basis.east);
                queries.push([
                    x as f32,
                    z as f32,
                    0.0,
                    0.0,
                    c.x as f32,
                    c.y as f32,
                    c.z as f32,
                    EARTH_RADIUS_M as f32,
                    n.x as f32,
                    n.y as f32,
                    n.z as f32,
                    0.0,
                    e.x as f32,
                    e.y as f32,
                    e.z as f32,
                    0.0,
                ]);
                // Truth from the same f32-rounded x and z. The GPU also gets the f32 centre,
                // north and east, whose rounding (about 0.4 m at Earth's radius) is part of the
                // error measured against the 0.906 m bound.
                let xf = f64::from(x as f32);
                let zf = f64::from(z as f32);
                truth.push(basis.local_to_dir(xf, zf).0 * EARTH_RADIUS_M);
            }
        }
    }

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
        label: Some("planet parity"),
        source: wgpu::ShaderSource::Wgsl(format!("{PLANET}\n{PLANET_ENTRY}").into()),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("planet parity"),
        layout: None,
        module: &module,
        entry_point: Some("main"),
        compilation_options: Default::default(),
        cache: None,
    });
    let query_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("queries"),
        contents: bytemuck::cast_slice(&queries),
        usage: wgpu::BufferUsages::STORAGE,
    });
    let bytes = (queries.len() * 16) as u64;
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
                resource: query_buf.as_entire_binding(),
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
        pass.dispatch_workgroups(queries.len().div_ceil(64) as u32, 1, 1);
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

    let mut worst = 0.0f64;
    for (i, want) in truth.iter().enumerate() {
        let g = DVec3::new(
            f64::from(got[i * 4]),
            f64::from(got[i * 4 + 1]),
            f64::from(got[i * 4 + 2]),
        );
        let diff = (g - *want).length();
        worst = worst.max(diff);
        assert!(
            diff < 2.0,
            "query {i} ({}, {}): gpu {g} vs rust {want}: {diff} m",
            queries[i][0],
            queries[i][1]
        );
    }
    println!("{} positions: worst diff {worst:.3} m", queries.len());
}

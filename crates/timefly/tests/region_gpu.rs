//! GPU golden tests for the region shaders. Need a GPU adapter:
//! `cargo test -p timefly --test region_gpu -- --ignored`.
//!
//! - `wesl_noise_matches_golden` compiles `assets/shaders/noise.wesl` (plain WGSL, no imports)
//!   with a small compute entry point on a headless wgpu device, runs it over the golden inputs
//!   that the Rust implementation also checks (`timefly_core/tests/fixtures/noise_golden.json`)
//!   and compares the values.
//! - `wesl_noise2_matches_golden` does the same for the 2D noise (`noise2_golden.json`), the
//!   detail relief's (M4 Task 5).
//! - `wesl_morph_matches_rust` does the same with `assets/shaders/terrain_cdlod.wesl`, the vertex
//!   math every terrain pass runs, against `timefly_core::terrain`'s `morph_vertex`,
//!   `blended_height_m` and `curvature_drop_m`, fed through the shell's own buffer packing, from
//!   three render origins (M4 Task 1), for cameras high up and just above the ground (Task 2's
//!   fine levels): bit for bit near the camera, but for partly morphed odd coordinates, which
//!   must equal a fused model of the morph (Metal fuses the slide into one rounding).
//! - `wesl_detail_matches_rust` runs `terrain_cdlod.wesl`'s `detail_relief` (M4 Task 5's
//!   sub-texel relief, in exact integer-cell arithmetic) against
//!   `timefly_core::terrain::detail::detail_relief_m` over random cells, morph offsets, ecology
//!   and LOD quads; `wesl_drawn_ground_matches_rust` runs `cdlod_vertex` at every vertex of
//!   unmorphed LOD 0 and LOD 3 patches over rough fields with random ecology bytes, read
//!   through the shell's own `ecology_image`, against `timefly_core::terrain::drawn_ground_m`
//!   (the ground collision and seating use).
//! - `wesl_shared_edges_agree_on_the_gpu`: every vertex two selected patches share comes out of
//!   the shader bit-identical in both (the crack-free condition, whatever the GPU fuses).
//! - `heights_do_not_depend_on_the_origin`: the same vertices from the three origins have
//!   bit-identical heights wherever their morph factor is the same.
//! - `wesl_normal_matches_rust` runs `terrain_normal` (the per-pixel lighting normal, with the
//!   curvature tilt) against `timefly_core::terrain::surface_normal`, from three render
//!   origins through `to_local`.
//! - `wesl_snowline_matches_rust` runs `snowline.wesl` (with ruling R18's glacial lowering and
//!   ruling R27's dryness raise decoded from the surface byte) against
//!   `timefly_core::worldgen::biome::snowline_with_raise_m`.
//! - `wesl_planet_position_matches_rust` runs `planet.wesl`'s `planet_position_m` against
//!   `EARTH_RADIUS_M * FrameBasis::local_to_dir`.
//! - `wesl_water_matches_rust` runs `terrain_cdlod.wesl`'s `blended_water` (the water shader's
//!   sampler, with its crossing guard) against `timefly_core::terrain::blended_water`, over
//!   random water fields with rivers read through the shell's own `water_image` textures, the
//!   region's from three render origins through `to_local`.
//! - `wesl_riparian_matches_rust` runs `terrain.wesl`'s `field_riparian` (the riparian byte
//!   of the ecology texture, bilinear and clamped) against a Rust bilinear of the field's
//!   `ecology` bytes, read through the shell's own `ecology_image` (M4 Task 3).
//! - `the_cloud_veils_geometry_nearer_than_its_plane` draws `cloud.wesl` (its Bevy and package
//!   imports stood in for) over an opaque quad nearer than 1.2 × the eye-to-fly distance, with
//!   the game's blend and reverse-Z depth test, and checks the quad comes out veiled exactly as
//!   far ground does (M3 Task 7's near-plane depth rule).
//! - `wesl_view_capsule_matches_rust` runs `view_capsule.wesl`'s `view_capsule_fade` (the
//!   plants' foliage fade along the line from the camera toward the fly, M4 Task 11 ruling R7-1)
//!   against `plants::material::view_capsule_fade` over points round chase lines of every length.
//! - `wesl_plant_samples_matches_rust` runs `plants.wesl`'s `plant_samples` (the samples a
//!   foliage fragment covers, which the depth prepass writes) against
//!   `plants::material::plant_samples`, and `foliage_prepass_draws_what_the_single_pass_drew`
//!   renders overlapping leaf cards at 4× MSAA with the old single masked pass and with the
//!   prepass then the `Equal`-depth shaded pass, and checks every sample matches (M4 Task 13c).
//! - `the_gpu_frame_time_is_measured_on_this_gpu` times frames of 0, 1, 4 and 16 busy full-screen
//!   passes with the game's `GpuTimer` (pass timestamps): positive, close to linear in the
//!   passes, and not inflated when frames run back to back (rivers and lakes Task 10).

use bevy::math::{DVec2, DVec3, Vec3};
use bevy::tasks::block_on;
use timefly::render_origin::RenderOrigin;
use timefly::terrain::material::{TerrainParams, patch_instances, terrain_buffer_bytes};
use timefly_core::deep_time::YearsBp;
use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::terrain::{
    LodSettings, Patch, blended_height_m, curvature_drop_m, morph_factor, morph_vertex,
    select_patches, surface_normal,
};
use timefly_core::worldgen::generate::{Field, RegionGrid, RegionSpec};
use timefly_core::worldgen::{APRON_RES, APRON_SIZE_M, REGION_RES, REGION_SIZE_M};
use wgpu::util::DeviceExt;

const NOISE: &str = include_str!("../assets/shaders/noise.wesl");
const GOLDEN: &str = include_str!("../../timefly_core/tests/fixtures/noise_golden.json");
const TOLERANCE: f32 = 1e-5;

const ENTRY: &str = r#"
@group(0) @binding(0) var<storage, read> cells: array<vec4<i32>>;   // (cell.xyz, seed as bits)
@group(0) @binding(1) var<storage, read> fracs: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read_write> out: array<f32>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.x;
    if (i >= arrayLength(&out)) {
        return;
    }
    let c = cells[i];
    out[i] = gradient_noise3(c.xyz, fracs[i].xyz, bitcast<u32>(c.w));
}
"#;

#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_noise_matches_golden() {
    let golden: serde_json::Value = serde_json::from_str(GOLDEN).expect("golden json");
    let rows = golden["rows"].as_array().expect("rows");
    assert_eq!(rows.len(), 256);
    let mut cells: Vec<[i32; 4]> = Vec::new();
    let mut fracs: Vec<[f32; 4]> = Vec::new();
    let mut want: Vec<f32> = Vec::new();
    for r in rows {
        let c: Vec<i64> = r["cell"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_i64().unwrap())
            .collect();
        let f: Vec<f32> = r["frac"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_f64().unwrap() as f32)
            .collect();
        let seed = r["seed"].as_u64().unwrap() as u32;
        cells.push([c[0] as i32, c[1] as i32, c[2] as i32, seed as i32]);
        fracs.push([f[0], f[1], f[2], 0.0]);
        want.push(r["value"].as_f64().unwrap() as f32);
    }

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
        label: Some("noise golden"),
        source: wgpu::ShaderSource::Wgsl(format!("{NOISE}\n{ENTRY}").into()),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("noise golden"),
        layout: None,
        module: &module,
        entry_point: Some("main"),
        compilation_options: Default::default(),
        cache: None,
    });

    let input = |label, data: &[u8]| {
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(label),
            contents: data,
            usage: wgpu::BufferUsages::STORAGE,
        })
    };
    let cells_buf = input("cells", bytemuck::cast_slice(&cells));
    let fracs_buf = input("fracs", bytemuck::cast_slice(&fracs));
    let bytes = (want.len() * 4) as u64;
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
                resource: cells_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: fracs_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: out_buf.as_entire_binding(),
            },
        ],
    });

    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups(want.len().div_ceil(64) as u32, 1, 1);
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

    let mut worst = 0.0f32;
    for (i, (g, w)) in got.iter().zip(&want).enumerate() {
        let d = (g - w).abs();
        worst = worst.max(d);
        assert!(d <= TOLERANCE, "row {i}: gpu {g} vs rust {w} (diff {d})");
    }
    println!(
        "largest Rust/WESL difference over {} rows: {worst:e}",
        want.len()
    );
}

const GOLDEN2: &str = include_str!("../../timefly_core/tests/fixtures/noise2_golden.json");

const ENTRY2: &str = r#"
@group(0) @binding(0) var<storage, read> cells: array<vec4<i32>>;   // (cell.xyz, seed as bits)
@group(0) @binding(1) var<storage, read> fracs: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read_write> out: array<f32>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.x;
    if (i >= arrayLength(&out)) {
        return;
    }
    let c = cells[i];
    out[i] = gradient_noise2(c.xy, fracs[i].xy, bitcast<u32>(c.w));
}
"#;

/// `noise.wesl`'s `gradient_noise2` (the detail relief's noise, M4 Task 5 fix round 1) against
/// the golden rows the Rust copy also checks (`noise2_golden.json`; it reads two of each row's
/// three cell and fraction values).
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_noise2_matches_golden() {
    let golden: serde_json::Value = serde_json::from_str(GOLDEN2).expect("golden json");
    let rows = golden["rows"].as_array().expect("rows");
    assert_eq!(rows.len(), 256);
    let mut cells: Vec<[i32; 4]> = Vec::new();
    let mut fracs: Vec<[f32; 4]> = Vec::new();
    let mut want: Vec<f32> = Vec::new();
    for r in rows {
        let c: Vec<i64> = r["cell"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_i64().unwrap())
            .collect();
        let f: Vec<f32> = r["frac"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_f64().unwrap() as f32)
            .collect();
        let seed = r["seed"].as_u64().unwrap() as u32;
        cells.push([c[0] as i32, c[1] as i32, c[2] as i32, seed as i32]);
        fracs.push([f[0], f[1], f[2], 0.0]);
        want.push(r["value"].as_f64().unwrap() as f32);
    }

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
        label: Some("noise2 golden"),
        source: wgpu::ShaderSource::Wgsl(format!("{NOISE}\n{ENTRY2}").into()),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("noise2 golden"),
        layout: None,
        module: &module,
        entry_point: Some("main"),
        compilation_options: Default::default(),
        cache: None,
    });

    let input = |label, data: &[u8]| {
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(label),
            contents: data,
            usage: wgpu::BufferUsages::STORAGE,
        })
    };
    let cells_buf = input("cells", bytemuck::cast_slice(&cells));
    let fracs_buf = input("fracs", bytemuck::cast_slice(&fracs));
    let bytes = (want.len() * 4) as u64;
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
                resource: cells_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: fracs_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: out_buf.as_entire_binding(),
            },
        ],
    });

    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups(want.len().div_ceil(64) as u32, 1, 1);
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

    let mut worst = 0.0f32;
    for (i, (g, w)) in got.iter().zip(&want).enumerate() {
        let d = (g - w).abs();
        worst = worst.max(d);
        assert!(d <= TOLERANCE, "row {i}: gpu {g} vs rust {w} (diff {d})");
    }
    println!(
        "largest Rust/WESL difference over {} rows: {worst:e}",
        want.len()
    );
}

// ---------------------------------------------------------------------------------------------
// CDLOD morph and heights

const CDLOD: &str = include_str!("../assets/shaders/terrain_cdlod.wesl");

/// `terrain_cdlod.wesl` as plain WGSL: its one import (the shared noise, for the detail relief)
/// replaced by `noise.wesl` itself.
fn cdlod_wgsl() -> String {
    let import = "import package::noise::{gradient_noise2, gradient_noise2_grad};\n";
    assert_eq!(
        CDLOD.matches(import).count(),
        1,
        "terrain_cdlod.wesl's noise import"
    );
    format!("{NOISE}\n{}", CDLOD.replace(import, ""))
}
/// The floor of the xz tolerance (ruling R13). Positions are in render space (M4 Task 1), so
/// near the camera they are small and round to a fraction of a millimetre.
const XZ_TOLERANCE_M: f32 = 1e-4;
/// Vertices of patches whose footprint comes this close to the camera (horizontally) match
/// `morph_vertex` bit for bit, except partly morphed odd coordinates: Metal fuses
/// `rel − odd·k·2^lod` into one rounding, so those must equal that fused model with the GPU's
/// own morph factor, itself within its error bound of Rust's (M4 Task 2: at twenty levels
/// vertices near a low camera morph, so this case is covered).
const EXACT_WITHIN_M: f64 = 2_000.0;
/// The height: the Rust reference takes a few f64 steps that f32 can only follow to rounding.
const HEIGHT_TOLERANCE_M: f32 = 0.5;
/// Vertices checked per origin, over [`MORPH_CAMERAS`] and [`LOW_CAMERAS`] (a multiple of
/// their count).
const MORPH_VERTICES: usize = 832;

/// Cameras: low over the centre, over the blend edge, high and far out, at M2's 60 km ceiling,
/// and the chase camera over a fly at the cloud base (M3: about 350 km up). Heights above sea
/// level; the terrain measures them from the ground under them (M4 Task 2).
const MORPH_CAMERAS: [[f32; 3]; 5] = [
    [1_234.5, 150.0, -2_345.25],
    [-131_000.0, 2_000.0, 140_500.0],
    [149_000.0, 8_000.0, -98_765.0],
    [-60_000.0, 60_000.0, 20_000.0],
    [90_000.0, 351_300.0, 140_900.0],
];

/// Cameras just above the ground (`y` is the height above it), where the fine levels are
/// selected and vertices within a few hundred metres morph (M4 Task 2): near the centre, near
/// the field's corner (the render origin far from the centre) and west of the centre.
const LOW_CAMERAS: [[f32; 3]; 3] = [
    [1_234.5, 2.0, -2_345.25],
    [148_700.0, 20.0, -148_900.0],
    [-60_123.0, 0.5, 4_321.0],
];

/// Every camera, at its height above sea level over `grid`, and the ground under it (what
/// `crate::terrain::ground_under_m` gives the terrain).
fn morph_cameras(grid: &RegionGrid) -> Vec<([f32; 3], f32)> {
    let ground = |c: [f32; 3]| blended_height_m(grid, f64::from(c[0]), f64::from(c[2]));
    MORPH_CAMERAS
        .iter()
        .map(|&c| (c, ground(c)))
        .chain(LOW_CAMERAS.iter().map(|&c| {
            let g = ground(c);
            ([c[0], g + c[1], c[2]], g)
        }))
        .collect()
}

/// Render origins, as a camera at each point recentres one: the region centre, the whole step
/// nearest (149 km, −149 km) and a whole step west and south of the centre.
const MORPH_ORIGINS: [[f64; 2]; 3] = [[0.0, 0.0], [149_000.0, -149_000.0], [-60_937.5, 4_687.5]];

/// The origin a camera at `at` recentres the region's to.
fn render_origin(at: [f64; 2]) -> RenderOrigin {
    let mut origin = RenderOrigin::default();
    origin.recentre(DVec2::from(at));
    origin
}

const MORPH_ENTRY: &str = r#"
@group(0) @binding(0) var<storage, read> terrain: TerrainBuffer;
@group(0) @binding(1) var inner_height: texture_2d<f32>;
@group(0) @binding(2) var apron_height: texture_2d<f32>;
@group(0) @binding(3) var<storage, read> queries: array<vec4<u32>>;   // (i, j, slot, 0)
// Two per query: (x, z, height, y), then (k, relief, 0, 0).
@group(0) @binding(4) var<storage, read_write> out: array<vec4<f32>>;
@group(0) @binding(5) var inner_ecology: texture_2d<f32>;
@group(0) @binding(6) var apron_ecology: texture_2d<f32>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let n = id.x;
    if (2u * n + 1u >= arrayLength(&out)) {
        return;
    }
    let q = queries[n];
    let params = terrain.params;
    // The grid mesh's own vertex position, through the vertex shader's snap.
    let position = vec3<f32>(f32(q.x), 0.0, f32(q.y)) / params.lattice.w;
    let v = cdlod_vertex(
        grid_index_of(position, params), terrain.patches[q.z], params,
        inner_height, apron_height, inner_ecology, apron_ecology, true,
    );
    out[2u * n] = vec4<f32>(v.world.x, v.world.z, v.height, v.world.y);
    out[2u * n + 1u] = vec4<f32>(v.k, v.relief, v.river_drop, 0.0);
}
"#;

/// SplitMix64: a small deterministic generator, so the test needs no extra crate.
struct SplitMix(u64);

impl SplitMix {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u32) -> u32 {
        (self.next() % u64::from(n)) as u32
    }

    fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// Rough terrain at full resolution: kilometre-scale ripples plus texel-scale noise, so the
/// bilinear weights and both fields are exercised (about −3 to +4 km).
fn rough_field(res: u32, size_m: f64, seed: u64) -> Field {
    let mut rng = SplitMix(seed);
    let mut elevation_m = Vec::with_capacity((res * res) as usize);
    for row in 0..res {
        for col in 0..res {
            let (x, z) = (col as f32, row as f32);
            let h = 500.0
                + 2_500.0 * (x / 7.3).sin() * (z / 5.1).cos()
                + 600.0 * (x * 1.7 + z * 2.3).sin()
                + 200.0 * (rng.unit() - 0.5);
            elevation_m.push(h);
        }
    }
    Field::dry(res, size_m, elevation_m, vec![[0; 4]; (res * res) as usize])
}

/// A field's ecology bytes as the shell uploads them (`ecology_image`, `Rgba8Unorm`).
fn ecology_texture(device: &wgpu::Device, queue: &wgpu::Queue, field: &Field) -> wgpu::TextureView {
    let image = timefly::terrain::material::ecology_image(field);
    let texture = device.create_texture_with_data(
        queue,
        &wgpu::TextureDescriptor {
            label: Some("ecology"),
            size: wgpu::Extent3d {
                width: field.res(),
                height: field.res(),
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
    texture.create_view(&Default::default())
}

/// A field's heights as the shell uploads them (`height_image`, `R32Float`), its river-floor
/// mips included.
fn r32_texture(device: &wgpu::Device, queue: &wgpu::Queue, field: &Field) -> wgpu::TextureView {
    let image = timefly::terrain::material::height_image(field);
    let texture = device.create_texture_with_data(
        queue,
        &wgpu::TextureDescriptor {
            label: Some("heights"),
            size: wgpu::Extent3d {
                width: field.res(),
                height: field.res(),
                depth_or_array_layers: 1,
            },
            mip_level_count: image.texture_descriptor.mip_level_count,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R32Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        },
        wgpu::util::TextureDataOrder::LayerMajor,
        image.data.as_ref().expect("image data"),
    );
    texture.create_view(&Default::default())
}

/// How far the shader's morphed coordinate may sit from `morph_vertex`'s.
///
/// Since Task 1 the coordinate is `(rel − odd·k·2^lod) × quad`, `rel` the vertex's whole cells
/// from the render origin. Ruling R13 allows rounding at the coordinate because the GPU may fuse
/// a multiply and a subtraction into one rounding (Metal does): two ulps of the larger of the
/// unmorphed position `rel × quad` and the result, at least [`XZ_TOLERANCE_M`]. A partly morphed
/// odd vertex also carries the morph factor's error: the GPU may fuse `rel × quad − camera`
/// (half an ulp of the product) and WGSL allows `sqrt` and division a few ulps, so `k` may be
/// off by about `(ulp(rel × quad) + 4 ulp(d)) / (end − start)`, which the slide
/// `k × 2^lod × quad` magnifies. Unmorphed (`k` 0 or 1) none of that applies, and near the
/// camera the sequence is exact or the fused model (`EXACT_WITHIN_M`).
fn xz_tolerance_m(unmorphed: f32, coordinate: f32, slide_per_k_m: f32, k_error: f32) -> f32 {
    XZ_TOLERANCE_M.max(2.0 * ulp(unmorphed.abs().max(coordinate.abs()))) + slide_per_k_m * k_error
}

/// One f32 ulp at `v`.
fn ulp(v: f32) -> f32 {
    let v = v.abs();
    f32::from_bits(v.to_bits() + 1) - v
}

/// A headless device with `terrain_cdlod.wesl`'s morph entry point and a grid's height textures.
struct MorphRig {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::ComputePipeline,
    inner: wgpu::TextureView,
    apron: wgpu::TextureView,
    inner_ecology: wgpu::TextureView,
    apron_ecology: wgpu::TextureView,
}

impl MorphRig {
    fn new(grid: &RegionGrid) -> MorphRig {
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
            label: Some("cdlod parity"),
            source: wgpu::ShaderSource::Wgsl(format!("{}\n{MORPH_ENTRY}", cdlod_wgsl()).into()),
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("cdlod parity"),
            layout: None,
            module: &module,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            cache: None,
        });
        let inner = r32_texture(&device, &queue, &grid.inner);
        let apron = r32_texture(&device, &queue, &grid.apron);
        let inner_ecology = ecology_texture(&device, &queue, &grid.inner);
        let apron_ecology = ecology_texture(&device, &queue, &grid.apron);
        MorphRig {
            device,
            queue,
            pipeline,
            inner,
            apron,
            inner_ecology,
            apron_ecology,
        }
    }

    /// `cdlod_vertex` for each query over the terrain buffer `buffer_bytes`: `(x, z, height,
    /// y)` and the morph factor.
    fn run(&self, buffer_bytes: &[u8], queries: &[[u32; 4]]) -> Vec<([f32; 4], f32)> {
        self.run_with_relief(buffer_bytes, queries)
            .into_iter()
            .map(|(g, k, _)| (g, k))
            .collect()
    }

    /// [`run`](Self::run) with each vertex's detail relief (`CdlodVertex.relief`).
    fn run_with_relief(
        &self,
        buffer_bytes: &[u8],
        queries: &[[u32; 4]],
    ) -> Vec<([f32; 4], f32, f32)> {
        self.run_full(buffer_bytes, queries)
            .into_iter()
            .map(|(g, e)| (g, e[0], e[1]))
            .collect()
    }

    /// Both output vectors per query: `(world x, world z, height, world y)` and `(k, relief,
    /// river_drop, 0)`.
    fn run_full(&self, buffer_bytes: &[u8], queries: &[[u32; 4]]) -> Vec<([f32; 4], [f32; 4])> {
        let device = &self.device;
        let storage = |label, data: &[u8]| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents: data,
                usage: wgpu::BufferUsages::STORAGE,
            })
        };
        let terrain_buf = storage("terrain", buffer_bytes);
        let query_buf = storage("queries", bytemuck::cast_slice(queries));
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
            layout: &self.pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: terrain_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&self.inner),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&self.apron),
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
                    binding: 5,
                    resource: wgpu::BindingResource::TextureView(&self.inner_ecology),
                },
                wgpu::BindGroupEntry {
                    binding: 6,
                    resource: wgpu::BindingResource::TextureView(&self.apron_ecology),
                },
            ],
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.dispatch_workgroups(queries.len().div_ceil(64) as u32, 1, 1);
        }
        encoder.copy_buffer_to_buffer(&out_buf, 0, &read_buf, 0, bytes);
        self.queue.submit([encoder.finish()]);
        read_buf
            .slice(..)
            .map_async(wgpu::MapMode::Read, |r| r.expect("map"));
        device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("poll");
        let got: Vec<[f32; 4]> =
            bytemuck::cast_slice(&read_buf.slice(..).get_mapped_range().expect("mapped range"))
                .to_vec();
        got.chunks(2).map(|c| (c[0], c[1])).collect()
    }
}

/// The rough test grid both morph tests draw.
fn morph_grid() -> RegionGrid {
    let center = geo_to_render(latlon_to_geo(46.5, 10.0));
    RegionGrid {
        spec: RegionSpec::new(center, YearsBp(0.0), 1),
        inner: rough_field(REGION_RES, REGION_SIZE_M, 1),
        apron: rough_field(APRON_RES, APRON_SIZE_M, 2),
        boulders: Vec::new(),
    }
}

/// One camera seen from one render origin: its patches, the queries and the GPU's answers.
struct MorphCase {
    camera: [f32; 3],
    /// The ground under the camera (`TerrainParams.origin.z`).
    ground: f32,
    origin: RenderOrigin,
    patches: Vec<Patch>,
    queries: Vec<[u32; 4]>,
    got: Vec<([f32; 4], f32)>,
}

impl MorphCase {
    /// The camera in render space, as the terrain's buffer holds it.
    fn camera_render(&self) -> Vec3 {
        self.origin.to_render(Vec3::from(self.camera).as_dvec3())
    }
}

/// Every camera from every origin, with the same random vertices for a camera whatever the
/// origin (half of them on a patch edge, where neighbours must agree, and a quarter on patches
/// within [`EXACT_WITHIN_M`] of the camera).
fn morph_cases(grid: &RegionGrid, settings: &LodSettings, rig: &MorphRig) -> Vec<MorphCase> {
    let mut rng = SplitMix(0x7F1E_0007);
    let cameras = morph_cameras(grid);
    let per_camera = MORPH_VERTICES / cameras.len();
    assert_eq!(per_camera * cameras.len(), MORPH_VERTICES);
    let mut cases = Vec::new();
    for (camera, ground) in cameras {
        // Selection is region-local (ruling R-P1): the same patches from every origin.
        let patches = select_patches(Vec3::from(camera).as_dvec3(), ground.into(), settings);
        let near: Vec<u32> = (0..patches.len() as u32)
            .filter(|&i| footprint_distance_m(camera, &patches[i as usize]) <= EXACT_WITHIN_M)
            .collect();
        assert!(!near.is_empty(), "no patch under the camera {camera:?}");
        let queries: Vec<[u32; 4]> = (0..per_camera)
            .map(|k| {
                let slot = if k % 4 == 3 {
                    near[rng.below(near.len() as u32) as usize]
                } else {
                    rng.below(patches.len() as u32)
                };
                let n = settings.patch_quads;
                let (mut i, mut j) = (rng.below(n + 1), rng.below(n + 1));
                if k % 2 == 0 {
                    if rng.below(2) == 0 {
                        i = [0, n][rng.below(2) as usize];
                    } else {
                        j = [0, n][rng.below(2) as usize];
                    }
                }
                [i, j, slot, 0]
            })
            .collect();
        for at in MORPH_ORIGINS {
            let origin = render_origin(at);
            let mut case = MorphCase {
                camera,
                ground,
                origin,
                patches: patches.clone(),
                queries: queries.clone(),
                got: Vec::new(),
            };
            let instances = patch_instances(&patches, settings);
            let params = TerrainParams::new(grid, settings)
                .with_origin(origin.cells(settings))
                .with_camera(case.camera_render())
                .with_ground(ground);
            let buffer_bytes = terrain_buffer_bytes(&params, &instances, instances.len());
            case.got = rig.run(&buffer_bytes, &case.queries);
            cases.push(case);
        }
    }
    cases
}

/// The horizontal distance from the camera (local metres) to a patch's footprint.
fn footprint_distance_m(camera: [f32; 3], patch: &Patch) -> f64 {
    let gap = |c: f32, lo: f64| {
        let c = f64::from(c);
        (lo - c).max(c - (lo + patch.size_m)).max(0.0)
    };
    gap(camera[0], patch.origin_m[0]).hypot(gap(camera[2], patch.origin_m[1]))
}

#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_morph_matches_rust() {
    let grid = morph_grid();
    let settings = LodSettings::region();
    let rig = MorphRig::new(&grid);
    let cases = morph_cases(&grid, &settings, &rig);

    let (mut worst_xz, mut worst_xz_ulps, mut worst_h, mut worst_y) =
        (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    let (mut partial, mut odd, mut apron_far, mut checked) = (0, 0, 0, 0);
    let (mut exact, mut differing, mut near_partial) = (0, 0, 0);
    let (mut near_modelled, mut near_fused) = (0, 0);
    let mut near_mismatches: Vec<String> = Vec::new();
    let quad = settings.finest_quad_m() as f32;
    for case in &cases {
        let camera = case.camera_render();
        let origin_cells = case.origin.cells(&settings);
        for (q, (g, k)) in case.queries.iter().zip(&case.got) {
            let patch = &case.patches[q[2] as usize];
            let [x, z] = morph_vertex(
                [q[0], q[1]],
                patch,
                camera.to_array(),
                case.ground,
                origin_cells,
                &settings,
            );
            let near = footprint_distance_m(case.camera, patch) <= EXACT_WITHIN_M;
            near_partial += usize::from(near && *k > 0.0 && *k < 1.0);
            // The unmorphed position, the distance and the morph factor's error bound, as
            // `morph_vertex` computes them.
            let first = patch.origin_cells(&settings);
            let step = 1u32 << patch.lod;
            let rel = |axis: usize| {
                let cell = first[axis] + q[axis] * step;
                (cell as i32 - origin_cells[axis] as i32) as f32
            };
            let unmorphed = |axis: usize| rel(axis) * quad;
            let (px, pz) = (unmorphed(0) - camera.x, unmorphed(1) - camera.z);
            let cy = (camera.y - case.ground).max(0.0);
            let distance = (px * px + cy * cy + pz * pz).sqrt();
            let [start, end] = patch.morph_range_m;
            let partly = *k > 0.0 && *k < 1.0;
            // The GPU may fuse `rel × quad − camera` (half an ulp of the product off) and the
            // squares' sum, and its sqrt and division are a few ulps: the distance is within an
            // ulp of the product plus four of itself.
            let product = unmorphed(0).abs().max(unmorphed(1).abs());
            let k_error = if partly {
                (ulp(product) + 4.0 * ulp(distance)) / (end - start)
            } else {
                0.0
            };
            for (axis, (gpu, rust)) in [(g[0], x), (g[1], z)].into_iter().enumerate() {
                let slide_per_k_m = (q[axis] & 1) as f32 * step as f32 * quad;
                let d = (gpu - rust).abs();
                if near {
                    // The fused model: `(rel − odd·k·2^lod) × quad` with the GPU's own k, the
                    // subtraction rounded on its own or fused with the slide's product.
                    let odd_k = (q[axis] & 1) as f32 * *k;
                    let w = step as f32;
                    let unfused = (rel(axis) - odd_k * w) * quad;
                    let fused = (-odd_k).mul_add(w, rel(axis)) * quad;
                    let rust_k = morph_factor(distance, patch.morph_range_m);
                    if gpu.to_bits() == rust.to_bits() {
                        exact += 1;
                    } else if partly
                        && slide_per_k_m > 0.0
                        && (*k - rust_k).abs() <= k_error
                        && (gpu.to_bits() == unfused.to_bits() || gpu.to_bits() == fused.to_bits())
                    {
                        near_modelled += 1;
                        near_fused += usize::from(gpu.to_bits() == fused.to_bits());
                    } else {
                        near_mismatches.push(format!(
                            "gpu {gpu} vs rust {rust} ({} ulp, k {k} vs {rust_k}, model {unfused} \
                             / fused {fused}) at {q:?} of {patch:?}, camera {:?} from origin {:?}",
                            d / ulp(rust),
                            case.camera,
                            case.origin
                        ));
                    }
                }
                let tolerance = xz_tolerance_m(unmorphed(axis), rust, slide_per_k_m, k_error);
                assert!(
                    d <= tolerance,
                    "xz: gpu {gpu} vs rust {rust} (diff {d} > {tolerance}) at {q:?} of {patch:?}, \
                     camera {:?} from origin {:?}",
                    case.camera,
                    case.origin
                );
                worst_xz = worst_xz.max(d);
                worst_xz_ulps = worst_xz_ulps.max(d / ulp(rust));
                differing += usize::from(d > 0.0);
            }
            // Heights at the GPU's own xz (in region-local metres), so an ulp of xz on a steep
            // slope is not counted against the height function.
            let local = case.origin.to_local(Vec3::new(g[0], 0.0, g[1]));
            let h = blended_height_m(&grid, local.x, local.z);
            let dh = (g[2] - h).abs();
            assert!(
                dh <= HEIGHT_TOLERANCE_M,
                "height: gpu {} vs rust {h} at ({}, {})",
                g[2],
                local.x,
                local.z
            );
            worst_h = worst_h.max(dh);
            let horizontal = (f64::from(g[0]) - f64::from(camera.x))
                .hypot(f64::from(g[1]) - f64::from(camera.z));
            let y = h - curvature_drop_m(horizontal) as f32;
            let dy = (g[3] - y).abs();
            assert!(
                dy <= HEIGHT_TOLERANCE_M,
                "y: gpu {} vs rust {y} at ({}, {})",
                g[3],
                local.x,
                local.z
            );
            worst_y = worst_y.max(dy);

            // Coverage of the cases that matter.
            partial += usize::from(*k > 0.0 && *k < 1.0);
            odd += usize::from(q[0] % 2 == 1 || q[1] % 2 == 1);
            apron_far += usize::from(local.x.abs().max(local.z.abs()) > 524_288.0);
            checked += 1;
        }
    }
    println!(
        "{checked} vertices over {} origins ({partial} partly morphed, {odd} with an odd index, \
         {apron_far} beyond 524 km; {exact} coordinates near the camera exact, \
         {near_partial} near vertices partly morphed): worst xz \
         {worst_xz:e} m ({worst_xz_ulps} ulp of the render position), height {worst_h:e} m, \
         displaced y {worst_y:e} m; {differing} coordinates differ",
        MORPH_ORIGINS.len()
    );
    let origins = MORPH_ORIGINS.len();
    assert_eq!(checked, MORPH_VERTICES * origins);
    assert!(
        partial >= 10 * origins,
        "only {partial} partly morphed vertices"
    );
    assert!(
        odd >= MORPH_VERTICES * origins / 2,
        "only {odd} odd vertices"
    );
    assert!(
        apron_far >= 10 * origins,
        "only {apron_far} far apron vertices"
    );
    assert!(exact >= 100, "only {exact} coordinates near the camera");
    println!(
        "near the camera: {near_modelled} partly morphed odd coordinates off Rust's, every one \
         the GPU's own morph factor through the morph ({near_fused} with the slide fused)"
    );
    assert!(
        near_mismatches.is_empty(),
        "{} coordinates near the camera differ beyond the fused model: {:#?}",
        near_mismatches.len(),
        &near_mismatches[..near_mismatches.len().min(8)]
    );
    // M4 Task 2: at twenty levels vertices within 2 km of a low camera morph, so the
    // bit-exact check covers partly morphed vertices too.
    assert!(
        near_partial >= 30,
        "only {near_partial} partly morphed vertices near the camera"
    );
}

/// The vertex heights come from whole cells (M4 Task 1), never from render positions plus the
/// origin: wherever a vertex's morph factor is the same from every origin, its height is
/// bit-identical.
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn heights_do_not_depend_on_the_origin() {
    // With the detail relief engaged (fix round 1, ruling R5-3): random roughness and water fade.
    let grid = ecology_grid();
    let settings = LodSettings::region();
    let rig = MorphRig::new(&grid);
    let cases = morph_cases(&grid, &settings, &rig);
    let (mut compared, mut partial, mut total, mut relief) = (0, 0, 0, 0);
    for camera in cases.chunks(MORPH_ORIGINS.len()) {
        let first = &camera[0];
        for n in 0..first.queries.len() {
            total += 1;
            let (g, k) = first.got[n];
            if camera.iter().any(|c| c.got[n].1.to_bits() != k.to_bits()) {
                continue;
            }
            for other in &camera[1..] {
                assert_eq!(
                    other.got[n].0[2].to_bits(),
                    g[2].to_bits(),
                    "the height at {:?} of {:?}, camera {:?}: {} from origin {:?}, {} from {:?}",
                    first.queries[n],
                    first.patches[first.queries[n][2] as usize],
                    first.camera,
                    g[2],
                    first.origin,
                    other.got[n].0[2],
                    other.origin
                );
            }
            compared += 1;
            partial += usize::from(k > 0.0 && k < 1.0);
            // The relief is the height less the bilinear heights there (the GPU's own xz).
            let local = first.origin.to_local(Vec3::new(g[0], 0.0, g[1]));
            relief += usize::from((g[2] - blended_height_m(&grid, local.x, local.z)).abs() > 0.05);
        }
    }
    println!(
        "{compared} of {total} vertices compared across the origins, {partial} partly morphed, \
         {relief} with relief over 5 cm"
    );
    // Only the low cameras' nearest patches draw relief; their vertices still count.
    assert!(relief >= 20, "only {relief} vertices carry relief");
    assert!(
        compared * 10 >= total * 9,
        "only {compared} of {total} compared"
    );
    assert!(
        partial >= 10,
        "only {partial} partly morphed vertices compared"
    );
}

/// Every pair of patches sharing an edge of positive length: `(a, b, vertical, lo, hi)` with
/// `a` west of (or north of) `b`, the shared part `[lo, hi]` along the edge.
fn shared_edges(patches: &[Patch]) -> Vec<(usize, usize, bool, f64, f64)> {
    let mut out = Vec::new();
    for (i, a) in patches.iter().enumerate() {
        let (ax1, az1) = (a.origin_m[0] + a.size_m, a.origin_m[1] + a.size_m);
        for (j, b) in patches.iter().enumerate() {
            let (bx1, bz1) = (b.origin_m[0] + b.size_m, b.origin_m[1] + b.size_m);
            if ax1 == b.origin_m[0] {
                let (lo, hi) = (a.origin_m[1].max(b.origin_m[1]), az1.min(bz1));
                if hi > lo {
                    out.push((i, j, true, lo, hi));
                }
            }
            if az1 == b.origin_m[1] {
                let (lo, hi) = (a.origin_m[0].max(b.origin_m[0]), ax1.min(bx1));
                if hi > lo {
                    out.push((i, j, false, lo, hi));
                }
            }
        }
    }
    out
}

/// The crack-free condition on the GPU itself (M4 Task 2): for the low cameras, where the fine
/// levels are selected and vertices near the camera morph, every vertex two selected patches
/// share comes out of `cdlod_vertex` at the same displaced position, bit for bit, in both, from
/// every render origin. Along each shared edge, both patches' vertices (consecutive duplicates
/// removed: a fine patch's fully morphed odd vertex lands on its even neighbour) must match.
/// This holds whatever the GPU fuses, because both patches run one operation sequence on the
/// same numbers.
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_shared_edges_agree_on_the_gpu() {
    // With the detail relief engaged (fix round 1, ruling R5-3).
    let grid = ecology_grid();
    let settings = LodSettings::region();
    let rig = MorphRig::new(&grid);
    let n = settings.patch_quads;
    let (mut compared, mut vertices, mut partial, mut finest) = (0, 0, 0, 0);
    let (mut relief, mut partial_relief) = (0, 0);
    for (camera, ground) in morph_cameras(&grid).into_iter().skip(MORPH_CAMERAS.len()) {
        let patches = select_patches(Vec3::from(camera).as_dvec3(), ground.into(), &settings);
        finest += patches.iter().filter(|p| p.lod == 0).count();
        let instances = patch_instances(&patches, &settings);
        // Per shared edge, the queries of each side's vertices along the shared part.
        let mut queries: Vec<[u32; 4]> = Vec::new();
        let mut spans = Vec::new();
        for (i, j, vertical, lo, hi) in shared_edges(&patches) {
            let mut along = |slot: usize, fixed: u32| {
                let p = &patches[slot];
                let q = p.size_m / f64::from(n);
                let start = if vertical {
                    p.origin_m[1]
                } else {
                    p.origin_m[0]
                };
                let (first, last) = (((lo - start) / q).round(), ((hi - start) / q).round());
                let from = queries.len();
                for k in first as u32..=last as u32 {
                    let (gi, gj) = if vertical { (fixed, k) } else { (k, fixed) };
                    queries.push([gi, gj, slot as u32, 0]);
                }
                from..queries.len()
            };
            let a = along(i, n);
            let b = along(j, 0);
            spans.push((i, j, a, b));
        }
        for at in MORPH_ORIGINS {
            let origin = render_origin(at);
            let params = TerrainParams::new(&grid, &settings)
                .with_origin(origin.cells(&settings))
                .with_camera(origin.to_render(Vec3::from(camera).as_dvec3()))
                .with_ground(ground);
            let bytes = terrain_buffer_bytes(&params, &instances, instances.len());
            let got = rig.run_with_relief(&bytes, &queries);
            let along = |r: &std::ops::Range<usize>| {
                let mut out: Vec<[u32; 3]> = Vec::new();
                for (g, _, _) in &got[r.clone()] {
                    let key = [g[0].to_bits(), g[1].to_bits(), g[3].to_bits()];
                    if out.last() != Some(&key) {
                        out.push(key);
                    }
                }
                out
            };
            for (i, j, a, b) in &spans {
                assert_eq!(
                    along(a),
                    along(b),
                    "a crack on the GPU between {:?} and {:?}, camera {camera:?} over {ground} \
                     m, origin {at:?}",
                    patches[*i],
                    patches[*j]
                );
                compared += 1;
            }
            vertices += queries.len();
            partial += got.iter().filter(|(_, k, _)| *k > 0.0 && *k < 1.0).count();
            relief += got.iter().filter(|(_, _, r)| r.abs() > 0.05).count();
            partial_relief += got
                .iter()
                .filter(|(_, k, r)| *k > 0.0 && *k < 1.0 && r.abs() > 0.05)
                .count();
        }
    }
    println!(
        "{compared} shared edges compared ({vertices} vertices, {partial} partly morphed, \
         {finest} LOD 0 patches selected; {relief} with relief over 5 cm, {partial_relief} of \
         them partly morphed)"
    );
    assert!(relief > 1_000, "only {relief} edge vertices carry relief");
    assert!(
        partial_relief > 300,
        "only {partial_relief} partly morphed edge vertices carry relief"
    );
    assert!(compared > 3_000, "only {compared} shared edges");
    assert!(
        partial > 1_000,
        "only {partial} partly morphed edge vertices"
    );
    assert!(finest > 0, "no LOD 0 patch selected");
}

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
    use timefly_core::worldgen::noise::gradient_noise2;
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
                d <= 2e-3,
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
@group(0) @binding(3) var<storage, read_write> out: array<f32>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let n = id.x;
    if (n >= arrayLength(&out)) {
        return;
    }
    let c = cells[n];
    let q = inputs[n];
    out[n] = detail_relief(c.xy, q.xy, q.z, q.w, quads[n].x, quads[n].y);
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

/// A headless device and queue.
fn gpu() -> (wgpu::Device, wgpu::Queue) {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface: None,
        force_fallback_adapter: false,
        apply_limit_buckets: false,
    }))
    .expect("a GPU adapter");
    println!("adapter: {:?}", adapter.get_info());
    block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).expect("device")
}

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
    let bytes = (n * 4) as u64;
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
    let got: Vec<f32> =
        bytemuck::cast_slice(&read_buf.slice(..).get_mapped_range().expect("mapped range"))
            .to_vec();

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
fn ecology_grid() -> RegionGrid {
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
    let grid = ecology_grid();
    let settings = LodSettings::region();
    let rig = MorphRig::new(&grid);
    let centre = settings.centre_cells();
    // Patches of LOD 0 and LOD 3 around four places in the inner field (outside the blend
    // band), unmorphed: their morph starts far beyond any camera.
    let mut patches = Vec::new();
    for lod in [0u32, 3] {
        let size_cells = settings.patch_quads << lod;
        for (dx, dz) in [
            (0i64, 0i64),
            (12_345, -6_789),
            (-300_001, 250_003),
            (350_000, 380_000),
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
        }
    }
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
        let want = detail_relief_m(cell, [-slide[0], -slide[1]], roughness, fade, lod_quad);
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
fn gorge_grid() -> (RegionGrid, Vec<(usize, usize)>) {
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
        grid.inner.river_mut()[i] =
            timefly_core::worldgen::generate::water::encode_river(5.0, 1.0, 0.0, 0.0);
    }
    (grid, river)
}

/// The Grand Canyon fix (2026-11-29): coarse vertices near a river sit on its floor on the GPU
/// as `vertex_ground_m` puts them, read from the height texture's river-floor mips; partly
/// morphed ones blend their own LOD's floor at their cell into the next LOD's at the cell they
/// slide to, `own (1 − k) + next k` over the blended height at the morphed position. LODs 11,
/// 13 and 16 (quads of 2, 8 and 64 texels) over a 900 m gorge; both the lowering and the blend
/// between two different floors are engaged.
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_river_floors_match_rust() {
    use timefly_core::terrain::drawn_ground::vertex_ground_m;
    use timefly_core::terrain::river_floor::river_floor_m;
    let (grid, river) = gorge_grid();
    let settings = LodSettings::region();
    let rig = MorphRig::new(&grid);
    let cells = settings
        .field_cells(grid.inner.size_m, grid.inner.spacing_m())
        .expect("the inner field sits on whole cells");
    let root = -settings.extent_m() / 2.0;
    let quad = settings.finest_quad_m();
    let mut patches = Vec::new();
    for lod in [11u32, 13, 16] {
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
        let params = TerrainParams::new(&grid, &settings)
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
        let want = vertex_ground_m(&grid, &settings, cell, patch.lod);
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
        let h = blended_height_m(&grid, x, z);
        let want_drop = h - h.min(river_floor_m(&grid.inner, &settings, cell, patch.lod));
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
        let h = blended_height_m(&grid, x, z);
        let own = h.min(river_floor_m(&grid.inner, &settings, cell, patch.lod));
        let slid = [cell[0] - odd[0] * step, cell[1] - odd[1] * step];
        let next = h.min(river_floor_m(&grid.inner, &settings, slid, patch.lod + 1));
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

/// Per-component agreement of the GPU and Rust normals. Each height is within about 0.05 m
/// (the morph test's bound); over a 2-texel baseline of at least 586 m that tilts the normal by
/// under 2e-4.
const NORMAL_TOLERANCE: f32 = 2.0e-4;

#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_normal_matches_rust() {
    let center = geo_to_render(latlon_to_geo(46.5, 10.0));
    let grid = RegionGrid {
        spec: RegionSpec::new(center, YearsBp(0.0), 1),
        inner: rough_field(REGION_RES, REGION_SIZE_M, 3),
        apron: rough_field(APRON_RES, APRON_SIZE_M, 4),
        boulders: Vec::new(),
    };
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
    let inner = r32_texture(&device, &queue, &grid.inner);
    let apron = r32_texture(&device, &queue, &grid.apron);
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
            let want = surface_normal(
                &grid,
                [f64::from(camera.x), f64::from(camera.z)],
                f64::from(local[0]),
                f64::from(local[1]),
            );
            for c in 0..3 {
                let diff = (g[c] - want[c]).abs();
                worst = worst.max(diff);
                assert!(
                    diff <= NORMAL_TOLERANCE,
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
             tilt checked {worst_tilt_deg:.1} deg; {moved} looked up an ulp off the query",
            queries.len()
        );
        assert!(worst_tilt_deg > 10.0);
    }
}

const SNOWLINE: &str = include_str!("../assets/shaders/snowline.wesl");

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
    use timefly_core::worldgen::biome::snowline_with_raise_m;
    use timefly_core::worldgen::generate::{SURFACE_SHORE, decode_snowline_raise};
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

const PLANET: &str = include_str!("../assets/shaders/planet.wesl");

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
    use timefly_core::worldgen::frame::{EARTH_RADIUS_M, RegionFrame};
    let frames: Vec<RegionFrame> = [(0.0, 0.0), (45.0, 10.0), (89.0, 0.0), (36.1, -179.9)]
        .iter()
        .map(|&(lat, lon)| RegionFrame {
            center: geo_to_render(latlon_to_geo(lat, lon)),
        })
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

// ---------------------------------------------------------------------------------------------
// The cloud over near geometry (M3 Task 7's frag_depth rule, observed on the GPU)

const CLOUD: &str = include_str!("../assets/shaders/cloud.wesl");
/// The cloud's imports, stood in for: Bevy's view uniform (only the matrices the cloud reads)
/// at group 0, and the material at group 1.
const CLOUD_VIEW: &str = r#"
struct View {
    clip_from_view: mat4x4<f32>,
    view_from_clip: mat4x4<f32>,
    world_from_view: mat4x4<f32>,
}
@group(0) @binding(0) var<uniform> view: View;
"#;
/// Near geometry: a full-screen opaque red triangle at a fixed clip depth, writing depth.
const NEAR_QUAD: &str = r#"
@group(0) @binding(0) var<uniform> quad: vec4<f32>; // x: clip depth

@vertex
fn vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let p = array<vec2<f32>, 3>(vec2<f32>(-1.0, -1.0), vec2<f32>(3.0, -1.0), vec2<f32>(-1.0, 3.0));
    return vec4<f32>(p[i], quad.x, 1.0);
}

@fragment
fn fragment() -> @location(0) vec4<f32> {
    return vec4<f32>(1.0, 0.0, 0.0, 1.0);
}
"#;
const VEIL_SIZE: u32 = 256;
/// The eye-to-fly distance (world units) and the cloud's density for the check.
const VEIL_FLY_DISTANCE: f32 = 10.0;
const VEIL_DENSITY: f32 = 0.5;

/// WESL conditional compilation for this test: `src` with each `@if(EXPR)` resolved against
/// `features` (every flag the source names must be listed). Handles the two forms `cloud.wesl`
/// uses: `@if(EXPR)` on its own line before one declaration (through its `;` or its balanced
/// braces), and `@if(EXPR) {` ... `}` around several. EXPR is flags joined by `&&` or `||`
/// (not mixed), each optionally negated with `!`. Panics on anything else, so a new form fails
/// here rather than compiling the wrong variant.
fn resolve_wesl_ifs(src: &str, features: &[(&str, bool)]) -> String {
    assert!(!src.contains("@else"), "an @else this test can't resolve");
    let flag = |name: &str| -> bool {
        let (neg, name) = match name.trim().strip_prefix('!') {
            Some(rest) => (true, rest.trim()),
            None => (false, name.trim()),
        };
        let value = features
            .iter()
            .find(|(f, _)| *f == name)
            .unwrap_or_else(|| panic!("feature {name} not given"))
            .1;
        value != neg
    };
    let eval = |expr: &str| -> bool {
        assert!(
            !(expr.contains("&&") && expr.contains("||")),
            "mixed && and || in @if({expr})"
        );
        if expr.contains("||") {
            expr.split("||").any(flag)
        } else {
            expr.split("&&").all(flag)
        }
    };
    let depth_change = |l: &str| l.matches('{').count() as i32 - l.matches('}').count() as i32;
    let lines: Vec<&str> = src.lines().collect();
    let (mut out, mut resolved, mut i) = (Vec::new(), 0, 0);
    while i < lines.len() {
        let line = lines[i];
        let Some(rest) = line.trim_start().strip_prefix("@if(") else {
            out.push(line);
            i += 1;
            continue;
        };
        resolved += 1;
        let close = rest.find(')').expect("@if(...)");
        let keep = eval(&rest[..close]);
        let tail = rest[close + 1..].trim();
        i += 1;
        if tail == "{" {
            // A block: its lines up to the matching `}`, which goes too.
            let mut depth = 1;
            while depth > 0 {
                let l = lines[i];
                depth += depth_change(l);
                if depth > 0 && keep {
                    out.push(l);
                }
                i += 1;
            }
        } else {
            assert!(tail.is_empty(), "@if with trailing {tail:?}");
            // One declaration: through its `;` at depth 0 or its braces closing.
            let (mut depth, mut opened) = (0, false);
            loop {
                let l = lines[i];
                depth += depth_change(l);
                opened |= l.contains('{');
                if keep {
                    out.push(l);
                }
                i += 1;
                if depth == 0 && (opened || l.trim_end().ends_with(';')) {
                    break;
                }
            }
        }
    }
    assert_eq!(resolved, src.matches("@if(").count(), "every @if resolved");
    out.join("\n")
}

/// Each of `cloud.wesl`'s three variants resolves to its own entry points and bindings and
/// nothing of the others' (no GPU: this runs in the default `cargo test`).
#[test]
fn cloud_wesl_ifs_resolve_each_variant() {
    let variant = |screen, composite| {
        resolve_wesl_ifs(
            CLOUD,
            &[
                ("CLOUD_SCREEN_PIPELINE", screen),
                ("CLOUD_COMPOSITE", composite),
            ],
        )
    };
    let entries = |s: &str, entry: &str| s.matches(&format!("fn {entry}(")).count();
    let material = variant(false, false);
    assert!(material.contains("fn vertex(v: CloudVertex)"));
    assert!(material.contains("import bevy_pbr::render::mesh_view_bindings::view;"));
    assert!(material.contains("@binding(0) var<uniform> cloud: CloudParams;"));
    assert!(!material.contains("bevy_render::view::View") && !material.contains("cloud_image"));
    let color = variant(true, false);
    assert!(color.contains("fn vertex(@builtin(vertex_index) i: u32)"));
    assert!(color.contains("return vec4<f32>(color.rgb * color.a, color.a);"));
    assert!(color.contains("@group(0) @binding(1) var<uniform> cloud: CloudParams;"));
    assert!(!color.contains("cloud_image") && !color.contains("mesh_view_bindings"));
    let composite = variant(true, true);
    assert!(composite.contains("textureSample(cloud_image, cloud_sampler, uv)"));
    assert!(!composite.contains("color.rgb * color.a"));
    for (name, s) in [
        ("material", &material),
        ("color", &color),
        ("composite", &composite),
    ] {
        assert_eq!(
            (entries(s, "vertex"), entries(s, "fragment")),
            (1, 1),
            "{name}"
        );
        assert!(!s.contains("@if"), "{name}");
        // The shared code survives in every variant.
        assert!(
            s.contains("fn cloud_depth(") && s.contains("fn cloud_color("),
            "{name}"
        );
    }
}

/// `cloud.wesl` as plain WGSL: the material pipeline's variant (neither `CLOUD_SCREEN_PIPELINE`
/// nor `CLOUD_COMPOSITE`; since 448800b the screen and composite passes share the file), with
/// the imports replaced by `noise.wesl` and [`CLOUD_VIEW`]. The composite pass that draws the
/// visible cloud writes the same `cloud_depth` under the same depth state.
fn cloud_wgsl() -> String {
    let cloud = resolve_wesl_ifs(
        CLOUD,
        &[("CLOUD_SCREEN_PIPELINE", false), ("CLOUD_COMPOSITE", false)],
    );
    let imports = [
        "import bevy_pbr::render::mesh_view_bindings::view;",
        "import package::noise::gradient_noise3;",
    ];
    for import in imports {
        assert_eq!(
            cloud.matches(import).count(),
            1,
            "cloud.wesl imports {import}"
        );
    }
    let body: Vec<&str> = cloud
        .lines()
        .filter(|l| !l.trim_start().starts_with("import "))
        .collect();
    let body = body.join("\n");
    assert_eq!(body.matches("constants::MATERIAL_BIND_GROUP").count(), 1);
    let body = body.replace("constants::MATERIAL_BIND_GROUP", "1");
    assert!(
        !body
            .lines()
            .any(|l| !l.trim_start().starts_with("//") && l.contains("::")),
        "cloud.wesl has an import this test doesn't stand in for"
    );
    format!("{NOISE}\n{CLOUD_VIEW}\n{body}")
}

/// Renders the red quad at `quad_view_depth`, then the cloud at [`VEIL_DENSITY`] for a fly
/// [`VEIL_FLY_DISTANCE`] ahead, as the game's pipeline draws it (blended, depth-tested with
/// reverse-Z `GreaterEqual`, never writing depth), and reads the colour back (RGBA8).
fn render_cloud_over_quad(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    quad_view_depth: f32,
) -> Vec<[u8; 4]> {
    use bevy::camera::{CameraProjection, PerspectiveProjection};
    use bevy::math::{Mat4, Vec4};
    use timefly::cloud::{CloudParams, DEPTH_PAST_FLY, tilt_shift};

    let (w, h) = (VEIL_SIZE, VEIL_SIZE);
    // Bevy's own projection (infinite reverse-Z), as the game's cameras use it.
    let clip_from_view = PerspectiveProjection {
        fov: 45f32.to_radians(),
        aspect_ratio: w as f32 / h as f32,
        near: 0.1,
        ..Default::default()
    }
    .get_clip_from_view();
    let clip_depth = |view_depth: f32| {
        let c = clip_from_view * Vec4::new(0.0, 0.0, -view_depth, 1.0);
        c.z / c.w
    };
    let mats: Vec<f32> = [clip_from_view, clip_from_view.inverse(), Mat4::IDENTITY]
        .iter()
        .flat_map(|m| m.to_cols_array())
        .collect();
    let params = CloudParams {
        state: Vec4::new(
            VEIL_DENSITY,
            VEIL_FLY_DISTANCE * DEPTH_PAST_FLY,
            tilt_shift(VEIL_DENSITY),
            w as f32 / h as f32,
        ),
        // No hole: the fly isn't drawn here.
        fly: Vec4::ZERO,
        motion: Vec4::ZERO,
        sun: Vec4::new(0.3, 0.6, -0.74, 0.0).normalize(),
        sun_color: Vec4::new(1.0, 0.95, 0.9, 1.0),
        zenith: Vec4::new(0.2, 0.35, 0.7, 1.0),
        horizon: Vec4::new(0.6, 0.7, 0.85, 1.0),
    };
    let packed: Vec<f32> = [
        params.state,
        params.fly,
        params.motion,
        params.sun,
        params.sun_color,
        params.zenith,
        params.horizon,
    ]
    .iter()
    .flat_map(|v| v.to_array())
    .collect();

    let uniform = |label, data: &[u8]| {
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(label),
            contents: data,
            usage: wgpu::BufferUsages::UNIFORM,
        })
    };
    let view_buf = uniform("view", bytemuck::cast_slice(&mats));
    let cloud_buf = uniform("cloud", bytemuck::cast_slice(&packed));
    let quad_buf = uniform(
        "quad",
        bytemuck::cast_slice(&[clip_depth(quad_view_depth), 0.0, 0.0, 0.0]),
    );
    let triangle: [[f32; 3]; 3] = [[-1.0, -1.0, 0.0], [3.0, -1.0, 0.0], [-1.0, 3.0, 0.0]];
    let vertices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("cloud triangle"),
        contents: bytemuck::cast_slice(&triangle),
        usage: wgpu::BufferUsages::VERTEX,
    });

    let color_format = wgpu::TextureFormat::Rgba8Unorm;
    let depth_format = wgpu::TextureFormat::Depth32Float;
    let target = |format, usage| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
        })
    };
    let color = target(
        color_format,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
    );
    let depth = target(depth_format, wgpu::TextureUsages::RENDER_ATTACHMENT);
    let color_view = color.create_view(&Default::default());
    let depth_view = depth.create_view(&Default::default());

    let quad_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("near quad"),
        source: wgpu::ShaderSource::Wgsl(NEAR_QUAD.into()),
    });
    let cloud_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("cloud"),
        source: wgpu::ShaderSource::Wgsl(cloud_wgsl().into()),
    });
    let depth_state = |write: bool, compare| wgpu::DepthStencilState {
        format: depth_format,
        depth_write_enabled: Some(write),
        depth_compare: Some(compare),
        stencil: Default::default(),
        bias: Default::default(),
    };
    let quad_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("near quad"),
        layout: None,
        vertex: wgpu::VertexState {
            module: &quad_module,
            entry_point: Some("vertex"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: Default::default(),
        depth_stencil: Some(depth_state(true, wgpu::CompareFunction::GreaterEqual)),
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: &quad_module,
            entry_point: Some("fragment"),
            compilation_options: Default::default(),
            targets: &[Some(color_format.into())],
        }),
        multiview_mask: None,
        cache: None,
    });
    // As `CloudMaterial` specializes Bevy's blended mesh pipeline: no culling, depth-tested,
    // never writing depth. Copied by hand from `CloudMaterial::specialize` and `alpha_mode`
    // (`src/cloud.rs`): keep the two in step.
    let cloud_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("cloud"),
        layout: None,
        vertex: wgpu::VertexState {
            module: &cloud_module,
            entry_point: Some("vertex"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: 12,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &wgpu::vertex_attr_array![0 => Float32x3],
            })],
        },
        primitive: wgpu::PrimitiveState {
            cull_mode: None,
            ..Default::default()
        },
        depth_stencil: Some(depth_state(false, wgpu::CompareFunction::GreaterEqual)),
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: &cloud_module,
            entry_point: Some("fragment"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: color_format,
                blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    });
    let group = |pipeline: &wgpu::RenderPipeline, index: u32, buffer: &wgpu::Buffer| {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(index),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            }],
        })
    };
    let quad_group = group(&quad_pipeline, 0, &quad_buf);
    let view_group = group(&cloud_pipeline, 0, &view_buf);
    let cloud_group = group(&cloud_pipeline, 1, &cloud_buf);

    let row_bytes = w * 4;
    let read_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("readback"),
        size: u64::from(row_bytes * h),
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("cloud over near geometry"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &color_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &depth_view,
                // Reverse-Z: 0 is infinitely far.
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(0.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        pass.set_pipeline(&quad_pipeline);
        pass.set_bind_group(0, &quad_group, &[]);
        pass.draw(0..3, 0..1);
        pass.set_pipeline(&cloud_pipeline);
        pass.set_bind_group(0, &view_group, &[]);
        pass.set_bind_group(1, &cloud_group, &[]);
        pass.set_vertex_buffer(0, vertices.slice(..));
        pass.draw(0..3, 0..1);
    }
    encoder.copy_texture_to_buffer(
        color.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &read_buf,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row_bytes),
                rows_per_image: Some(h),
            },
        },
        wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
    );
    queue.submit([encoder.finish()]);
    read_buf
        .slice(..)
        .map_async(wgpu::MapMode::Read, |r| r.expect("map"));
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll");
    let pixels: Vec<[u8; 4]> =
        bytemuck::cast_slice(&read_buf.slice(..).get_mapped_range().expect("mapped range"))
            .to_vec();
    pixels
}

/// Ground nearer than [`DEPTH_PAST_FLY`] × the eye-to-fly distance, under a half-dense cloud, is
/// veiled exactly as far ground is, never drawn sharp in front of the cloud (M3 Task 7: the
/// cloud writes the near plane's depth at every density above clear).
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn the_cloud_veils_geometry_nearer_than_its_plane() {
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

    // Far ground (well past the cloud's plane) is the reference: the cloud always covered it.
    let far = render_cloud_over_quad(&device, &queue, VEIL_FLY_DISTANCE * 10.0);
    let veiled = |p: &[u8; 4]| p[1] >= 4 && p[2] >= 4;
    let far_veiled = far.iter().filter(|p| veiled(p)).count();
    assert_eq!(
        far_veiled,
        far.len(),
        "the half-dense cloud leaves far ground bare in {} of {} pixels",
        far.len() - far_veiled,
        far.len()
    );
    let min_green = far.iter().map(|p| p[1]).min().unwrap_or(0);
    println!("far ground under the cloud: least green {min_green} (bare ground is 0)");

    // Nearer than the fly, and between the fly and the cloud's old plane at 1.2 x.
    let plane = VEIL_FLY_DISTANCE * timefly::cloud::DEPTH_PAST_FLY;
    for factor in [0.5, 1.1] {
        let depth = VEIL_FLY_DISTANCE * factor;
        assert!(depth < plane);
        let near = render_cloud_over_quad(&device, &queue, depth);
        let sharp = near.iter().filter(|p| **p == [255, 0, 0, 255]).count();
        let differing = near
            .iter()
            .zip(&far)
            .filter(|(n, f)| n.iter().zip(f.iter()).any(|(a, b)| a.abs_diff(*b) > 1))
            .count();
        println!(
            "ground at {factor} x the fly distance ({depth} of plane {plane}): {sharp} sharp, {differing} differing from far ground, of {} pixels",
            near.len()
        );
        assert_eq!(
            sharp,
            0,
            "ground at {factor} x the fly distance is drawn sharp in front of the cloud in {sharp} of {} pixels",
            near.len()
        );
        assert_eq!(
            differing,
            0,
            "ground at {factor} x the fly distance is veiled differently from far ground in {differing} of {} pixels",
            near.len()
        );
    }
}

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
    use timefly_core::worldgen::generate::RIVER_NONE;
    use timefly_core::worldgen::generate::water::{decode_river, encode_river};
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
@group(0) @binding(3) var<storage, read> queries: array<vec4<f32>>;   // (render x, z, 0, 0)
// Two per query: (level, thickness, ribbon, 0), then (flow, the local xz looked up).
@group(0) @binding(4) var<storage, read_write> out: array<vec4<f32>>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let n = id.x;
    if (n >= arrayLength(&queries)) {
        return;
    }
    // As water.wesl does: a render-space position, looked up at its region-local xz.
    let local = to_local(terrain.params, queries[n].xy);
    let w = blended_water(inner_water, apron_water, terrain.params, local);
    let cell = vec2<u32>(round((local - vec2<f32>(terrain.params.lattice.y)) / terrain.params.lattice.x));
    let height = river_surface(inner_water, terrain.params, cell, u32(queries[n].z), queries[n].w);
    out[2u * n] = vec4<f32>(w.level, w.thickness, w.ribbon, height);
    out[2u * n + 1u] = vec4<f32>(w.flow, local);
}
"#;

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
    use timefly_core::worldgen::generate::water::encode_river;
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
    use timefly_core::terrain::DRY_BELOW_M;
    use timefly_core::worldgen::generate::water::RIVER_NONE;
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
    let n = f.res() as usize;
    f.elevation_m_mut().fill(1000.0);
    f.water_level_m_mut().fill(936.0);
    f.river_mut()
        .fill(timefly_core::worldgen::generate::water::RIVER_NONE);
    let i = 513 * n + 513;
    f.elevation_m_mut()[i] = 90.0;
    f.water_level_m_mut()[i] = 100.0;
    f.river_mut()[i] = timefly_core::worldgen::generate::water::encode_river(8.0, 1.0, 0.0, 0.0);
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
    use timefly_core::terrain::river_floor::{river_surface_levels, river_surface_m};
    let settings = LodSettings::region();
    let levels = river_surface_levels(&grid.inner);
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
        let twin = river_surface_m(&grid.inner, &levels, &settings, cell, q[2] as u32, q[3]);
        assert_eq!(g[5], twin, "LOD {} at {local:?} (cell {cell:?})", q[2]);
        bounded += usize::from(twin < q[3]);
    }
    // The one-texel channel bounds the four corners of its quad at each of the five LODs.
    assert_eq!(bounded, 20, "corners on the channel");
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
    use timefly_core::terrain::{CROSSING_REACH_TEXELS, blended_water};
    use timefly_core::worldgen::generate::water::decode_river;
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

const WATER: &str = include_str!("../assets/shaders/water.wesl");
const SCATTER: &str = include_str!("../assets/shaders/scatter.wesl");

/// The text of `fn name(...) { ... }` in `src`, up to its closing brace at the line start.
fn wesl_fn(src: &str, name: &str) -> String {
    let start = src
        .find(&format!("\nfn {name}("))
        .unwrap_or_else(|| panic!("fn {name}"))
        + 1;
    let end = start + src[start..].find("\n}\n").expect("the fn's end") + 3;
    src[start..end].to_string()
}

/// The line `const NAME ...;` in `src`.
fn wesl_const(src: &str, name: &str) -> String {
    let start = src
        .find(&format!("\nconst {name}:"))
        .unwrap_or_else(|| panic!("const {name}"))
        + 1;
    let end = start + src[start..].find('\n').expect("the line's end");
    src[start..end].to_string()
}

const WHITE_WATER_ENTRY: &str = r#"
const TAU: f32 = 6.2831855;
@group(0) @binding(0) var<storage, read> queries: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read_write> out: array<vec4<f32>>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let n = id.x;
    if (n >= arrayLength(&out)) {
        return;
    }
    // (x, z) region metres, made on the CPU (a fused multiply-add here would move them by an
    // ulp of 151 km, 1.6 cm), then two unit values; the time and the seed come from them.
    let q = queries[n];
    let xz = q.xy;
    let p = vec2<f32>(8.0 * q.z - 4.0, 10.0 * q.w - 2.0);
    let t = 3.0 + 7.0 * q.w;
    let seed = u32(q.w * 255.0);
    let dir = normalize(vec2<f32>(cos(q.z * 6.0), sin(q.z * 6.0)));
    let lambda = 6.0 + 17.0 * q.w;
    let crests = crest_patch(xz);
    let crest = standing_waves(xz, dir, lambda, crest_warp(xz)).x;
    let flicker = crest_flicker(xz, t);
    let pulses = collar_pulses(t, seed);
    out[n] = vec4<f32>(
        collar_shape(p, q.z, 16.0 * q.w, pulses.x, pulses.y, pulses.z),
        white_water_foam(1.0, crest, crests, q.z - 0.5, flicker, q.w),
        collar_foam(p * 3.0, 6.0 * q.z, t, seed),
        flicker,
    );
}
"#;

/// Fix rounds 4 and 5: the white water's functions as the shipped shaders write them (cut from
/// `scatter.wesl` and `water.wesl`, with `noise.wesl`) agree with their Rust mirrors on the GPU,
/// at times from 3 to 10 s: the collars' pulsed shape and their flowing foam, the crests' warped
/// standing waves, patches and flicker, and the foam weight.
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_white_water_matches_rust() {
    use bevy::math::Vec2;
    use timefly::boulders::{collar_foam, collar_pulses, collar_shape};
    use timefly::water::{
        crest_flicker, crest_patch, crest_warp, standing_waves, white_water_foam,
    };
    let mut src = String::from(NOISE);
    for c in [
        "STANDING_WAVE_CELL_M",
        "FOAM_CREST_BAND",
        "FOAM_MEAN",
        "CREST_WARP",
        "CREST_NOISE_M",
        "CREST_PATCH_BAND",
        "CREST_FLICKER_M",
        "CREST_FLICKER_RATE",
        "CREST_FLICKER_PERIOD_S",
    ] {
        src += &format!("{}\n", wesl_const(WATER, c));
    }
    for f in [
        "brush",
        "standing_waves",
        "crest_warp",
        "crest_patch",
        "crest_flicker",
        "white_water_foam",
    ] {
        src += &format!("{}\n", wesl_fn(WATER, f));
    }
    for f in [
        "foam_noise",
        "collar_shape",
        "collar_pulses",
        "foam_layer",
        "collar_foam",
    ] {
        src += &format!("{}\n", wesl_fn(SCATTER, f));
    }
    src += WHITE_WATER_ENTRY;
    let mut rng = SplitMix(0xC011A5);
    let queries: Vec<[f32; 4]> = (0..16_384)
        .map(|_| {
            [
                151_234.0 + 60.0 * rng.unit(),
                -87_321.0 + 60.0 * rng.unit(),
                rng.unit(),
                rng.unit(),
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
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("white water parity"),
        source: wgpu::ShaderSource::Wgsl(src.into()),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("white water parity"),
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
    let got: Vec<[f32; 4]> =
        bytemuck::cast_slice(&read_buf.slice(..).get_mapped_range().expect("mapped range"))
            .to_vec();

    let (mut diffs, mut shaped, mut foamed) = ([(); 4].map(|_| Vec::new()), 0, 0);
    for (q, g) in queries.iter().zip(&got) {
        let xz = Vec2::new(q[0], q[1]);
        let p = Vec2::new(8.0 * q[2] - 4.0, 10.0 * q[3] - 2.0);
        let t = 3.0 + 7.0 * q[3];
        let seed = (q[3] * 255.0) as u32;
        let a = q[2] * 6.0;
        let dir = Vec2::new(a.cos(), a.sin()).normalize();
        let lambda = 6.0 + 17.0 * q[3];
        let crests = crest_patch(xz);
        let crest = standing_waves(xz, dir, lambda, crest_warp(xz)).x;
        let flicker = crest_flicker(xz, t);
        let want = [
            collar_shape(p, q[2], 16.0 * q[3], collar_pulses(t, seed)),
            white_water_foam(1.0, crest, crests, q[2] - 0.5, flicker, q[3]),
            collar_foam(p * 3.0, 6.0 * q[2], t, seed),
            flicker,
        ];
        shaped += usize::from(want[0] > 0.5);
        foamed += usize::from(want[1] > 0.5);
        for (d, (got, want)) in diffs.iter_mut().zip(g.iter().zip(&want)) {
            d.push((got - want).abs());
        }
    }
    // The shape (its pulses run through sin) and the collar foam (small coordinates): a few
    // ulps. The noise itself agrees to 1e-6 (`wesl_noise_matches_golden`), but `brush` divides
    // region metres by its cell (thousands of cells out here), and WGSL's division may be 2.5
    // ulps off; the waves' phase runs through sin on hashed offsets; the foam's smoothsteps
    // steepen both. So the worst and the 99th percentile are bounded separately.
    let mut worst = [0.0f32; 4];
    for (k, (max, p99)) in [(2e-3f32, 2e-4f32), (0.1, 1e-2), (2e-3, 2e-4), (3e-2, 5e-3)]
        .into_iter()
        .enumerate()
    {
        let d = &mut diffs[k];
        d.sort_by(f32::total_cmp);
        worst[k] = d[d.len() - 1];
        let q99 = d[d.len() * 99 / 100];
        assert!(
            worst[k] <= max && q99 <= p99,
            "output {k}: worst {}, p99 {q99}",
            worst[k]
        );
    }
    println!("worst differences {worst:?}; {shaped} in a collar, {foamed} foamed");
    assert!(
        shaped > 600 && foamed > 15,
        "{shaped} shaped, {foamed} foamed"
    );
}

// ---------------------------------------------------------------------------------------------
// The ecology texture (M4 Task 3), as the terrain's fragment reads its riparian byte

const TERRAIN: &str = include_str!("../assets/shaders/terrain.wesl");

const ECOLOGY_ENTRY: &str = r#"
@group(0) @binding(0) var ecology: texture_2d<f32>;
@group(0) @binding(1) var<storage, read> field: vec4<f32>;          // (size, spacing, res, 0)
@group(0) @binding(2) var<storage, read> queries: array<vec4<f32>>;  // (local x, z, 0, 0)
@group(0) @binding(3) var<storage, read_write> out: array<f32>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let n = id.x;
    if (n >= arrayLength(&queries)) {
        return;
    }
    out[n] = field_riparian(ecology, field, queries[n].xy);
}
"#;

/// `terrain.wesl`'s `field_riparian`, cut from the shipped shader, reads the shell's
/// `ecology_image` (`Rgba8Unorm`, `textureLoad`) as the Rust bilinear of byte 0 / 255 at random
/// points over the field and past its edges (clamped like the surface codes).
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_riparian_matches_rust() {
    use timefly::terrain::material::ecology_image;
    let res = 41u32;
    let size_m = REGION_SIZE_M;
    let mut field = rough_field(res, size_m, 3);
    let mut rng = SplitMix(17);
    for e in field.ecology_mut().iter_mut() {
        *e = [(rng.unit() * 255.0) as u8, 2, (rng.unit() * 255.0) as u8, 9];
    }
    let spacing = size_m / f64::from(res - 1);
    let rust = |x: f32, z: f32| -> f32 {
        let last = (res - 1) as f32;
        let u = ((x + size_m as f32 * 0.5) / spacing as f32).clamp(0.0, last);
        let v = ((z + size_m as f32 * 0.5) / spacing as f32).clamp(0.0, last);
        let (c0, r0) = (u.floor().min(last - 1.0), v.floor().min(last - 1.0));
        let (fu, fv) = (u - c0, v - r0);
        let at = |r: f32, c: f32| {
            f32::from(field.ecology()[(r as u32 * res + c as u32) as usize][0]) / 255.0
        };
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
    let src = format!("{}\n{ECOLOGY_ENTRY}", wesl_fn(TERRAIN, "field_riparian"));
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("riparian"),
        source: wgpu::ShaderSource::Wgsl(src.into()),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("riparian"),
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
    let got: Vec<f32> =
        bytemuck::cast_slice(&read_buf.slice(..).get_mapped_range().expect("mapped range"))
            .to_vec();
    let mut worst = 0.0f32;
    for (q, g) in queries.iter().zip(&got) {
        let want = rust(q[0], q[1]);
        worst = worst.max((g - want).abs());
        assert!(
            (g - want).abs() <= 1e-5,
            "({}, {}): gpu {g}, rust {want}",
            q[0],
            q[1]
        );
    }
    println!("{} riparian reads match, worst {worst:e}", queries.len());
}

const PLANTS: &str = include_str!("../assets/shaders/plants.wesl");

const SWAY_ENTRY: &str = r#"
const TAU: f32 = 6.2831855;
@group(0) @binding(0) var<storage, read> queries: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read_write> out: array<vec4<f32>>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let n = id.x;
    if (n >= arrayLength(&out)) {
        return;
    }
    // (time s, seed (24 bits, exact in an f32), sway weight, amplitude)
    let q = queries[n];
    let o = sway_offset(q.x, u32(q.y), q.z, q.w);
    out[n] = vec4<f32>(o, 0.0, 0.0);
}
"#;

/// `plants.wesl`'s `sway_offset` (with its hash) agrees with `plants::material::sway_offset`
/// over 16,384 random (time, seed, weight, amplitude), times across the whole 3,600 s wrap.
///
/// The tolerance: the phase is `fract(t / period + phase)`, and a GPU's division may be off by
/// 2.5 ulps of `t / period` (up to 1,500: 2.5 × 1.2e-4 turns), so the sine's angle by up to
/// 1.9e-3 rad, the offset by that times `weight² × amplitude`; sin, cos and the rest add a few
/// 1e-6 of it. Measured on an M4 (Metal): 1.53e-3 of `weight² × amplitude`.
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_sway_matches_rust() {
    use timefly::plants::material::{SWAY_PERIODS_S, sway_offset};
    let mut src = String::new();
    src += &format!("{}\n", wesl_const(PLANTS, "SWAY_SALT"));
    for f in ["pcg", "sway_offset"] {
        src += &format!("{}\n", wesl_fn(PLANTS, f));
    }
    src += SWAY_ENTRY;
    let mut rng = SplitMix(0x5A7_0FF5);
    let queries: Vec<[f32; 4]> = (0..16_384)
        .map(|k| {
            // A quarter near the wrap's ends and the periods' multiples, the rest anywhere.
            let t = match k % 4 {
                0 => 3_600.0 * rng.unit(),
                1 => (3_600.0 - 1e-2 * rng.unit()).max(0.0),
                2 => SWAY_PERIODS_S[rng.below(3) as usize] * rng.below(1_500) as f32,
                _ => 60.0 * rng.unit(),
            };
            // An instance seed: the tag's low 24 bits.
            let seed = rng.next() as u32 & 0xFF_FFFF;
            [t, seed as f32, rng.unit(), 0.01 + 2.0 * rng.unit()]
        })
        .collect();

    let (device, queue) = gpu();
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("sway parity"),
        source: wgpu::ShaderSource::Wgsl(src.into()),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("sway parity"),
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
    let got: Vec<[f32; 4]> =
        bytemuck::cast_slice(&read_buf.slice(..).get_mapped_range().expect("mapped range"))
            .to_vec();

    let (mut worst, mut swaying) = (0.0f32, 0);
    for (q, g) in queries.iter().zip(&got) {
        let (t, seed, weight, amplitude) = (q[0], q[1] as u32, q[2], q[3]);
        let want = sway_offset(t, seed, weight, amplitude);
        let scale = weight * weight * amplitude;
        let error = (bevy::math::Vec2::new(g[0], g[1]) - want).length();
        let tolerance = 2.5e-3 * scale + 1e-6;
        assert!(
            error <= tolerance,
            "t {t} seed {seed:#x} weight {weight} amplitude {amplitude}: gpu {:?}, cpu {want}",
            [g[0], g[1]]
        );
        worst = worst.max(error / scale.max(1e-6));
        swaying += usize::from(want.length() > 0.5 * scale);
    }
    println!("sway: worst error {worst:.2e} of weight² × amplitude");
    // Not vacuous: most samples sway well away from rest.
    assert!(swaying > queries.len() / 3, "{swaying}");
}

/// Runs a compute shader `src` (its entry `main` reading `queries` at binding 0 and writing one
/// `vec4<f32>` per output to `out` at binding 1) over `queries`, `outputs` results.
fn run_compute(src: String, queries: &[[f32; 4]], outputs: usize) -> Vec<[f32; 4]> {
    let (device, queue) = gpu();
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("parity"),
        source: wgpu::ShaderSource::Wgsl(src.into()),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("parity"),
        layout: None,
        module: &module,
        entry_point: Some("main"),
        compilation_options: Default::default(),
        cache: None,
    });
    let query_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("queries"),
        contents: bytemuck::cast_slice(queries),
        usage: wgpu::BufferUsages::STORAGE,
    });
    let bytes = (outputs * 16) as u64;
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
        pass.dispatch_workgroups(outputs.div_ceil(64) as u32, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&out_buf, 0, &read_buf, 0, bytes);
    queue.submit([encoder.finish()]);
    read_buf
        .slice(..)
        .map_async(wgpu::MapMode::Read, |r| r.expect("map"));
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll");
    bytemuck::cast_slice(&read_buf.slice(..).get_mapped_range().expect("mapped range")).to_vec()
}

/// M4 Task 10: `scatter.wesl`'s `field_fade` agrees with `boulders::field_fade` on the GPU over
/// 16,384 random boulders and cameras (2 m to 500 m up, out past every reach), under the look
/// the field boulders draw with, with and without a binding cap: within 2e-4 (a sqrt's ulps
/// through the smoothstep's slope, at most 6 per 100 m of band), and exactly 0 past each
/// boulder's reach and the cap, where the CPU's sets may drop it.
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_field_fade_matches_rust() {
    use bevy::math::Vec4;
    use timefly::boulders::{field_boulder_look, field_fade};
    use timefly::plants::thinning::NO_CAP_M;
    for cap in [NO_CAP_M, 180.0] {
        let look = field_boulder_look(cap);
        let v = |a: Vec4| format!("vec4<f32>({:?}, {:?}, {:?}, {:?})", a.x, a.y, a.z, a.w);
        let mut src = wesl_fn(SCATTER, "field_fade");
        src += &format!(
            r#"
@group(0) @binding(0) var<storage, read> queries: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read_write> out: array<vec4<f32>>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {{
    let n = id.x;
    if (n >= arrayLength(&out)) {{
        return;
    }}
    // (origin xyz, radius), (camera xyz, ground)
    let a = queries[2u * n];
    let b = queries[2u * n + 1u];
    let f = field_fade({}, {}, {}, a.xyz, b.xyz, b.w, a.w);
    out[n] = vec4<f32>(f, 0.0, 0.0, 0.0);
}}
"#,
            v(look.field),
            v(look.reach_radius),
            v(look.reach_m)
        );
        let mut rng = SplitMix(0xB0_1D3A + cap as u64);
        let mut queries: Vec<[f32; 4]> = Vec::new();
        for _ in 0..16_384 {
            let radius = 0.3 + 2.2 * rng.unit();
            let ground = 300.0 + 2_000.0 * rng.unit();
            let camera = [
                4_000.0 * rng.unit() - 2_000.0,
                ground + 2.0 + 500.0 * rng.unit() * rng.unit(),
                4_000.0 * rng.unit() - 2_000.0,
            ];
            let d = 1_200.0 * rng.unit() * rng.unit();
            let a = std::f32::consts::TAU * rng.unit();
            let origin = [
                camera[0] + d * a.cos(),
                ground + 80.0 * rng.unit() - 40.0,
                camera[2] + d * a.sin(),
            ];
            queries.push([origin[0], origin[1], origin[2], radius]);
            queries.push([camera[0], camera[1], camera[2], ground]);
        }
        let got = run_compute(src, &queries, queries.len() / 2);
        let (mut worst, mut fading, mut gone) = (0.0f32, 0, 0);
        for (k, g) in got.iter().enumerate() {
            let (a, b) = (queries[2 * k], queries[2 * k + 1]);
            let want = field_fade(
                &look,
                Vec3::new(a[0], a[1], a[2]),
                Vec3::new(b[0], b[1], b[2]),
                b[3],
                a[3],
            );
            worst = worst.max((g[0] - want).abs());
            assert!(
                (g[0] - want).abs() <= 2e-4,
                "{a:?} {b:?}: gpu {}, rust {want}",
                g[0]
            );
            if want == 0.0 {
                gone += 1;
                assert_eq!(
                    g[0], 0.0,
                    "{a:?} {b:?}: past the reach, the gpu shows {}",
                    g[0]
                );
            } else if want < 1.0 {
                fading += 1;
            }
        }
        println!("cap {cap}: worst {worst:e}, {fading} fading, {gone} gone");
        assert!(fading > 300 && gone > 3_000, "{fading} {gone}");
    }
}

const VIEW_CAPSULE: &str = include_str!("../assets/shaders/view_capsule.wesl");

const VIEW_CAPSULE_ENTRY: &str = r#"
struct Query {
    p: vec4<f32>,
    eye: vec4<f32>,
    fly: vec4<f32>,      // w: short of the fly (m)
    radius: vec4<f32>,   // xy: the radii
}
@group(0) @binding(0) var<storage, read> queries: array<Query>;
@group(0) @binding(1) var<storage, read_write> out: array<f32>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let n = id.x;
    if (n >= arrayLength(&out)) {
        return;
    }
    let q = queries[n];
    out[n] = view_capsule_fade(q.p.xyz, q.eye.xyz, q.fly.xyz, q.radius.xy, q.fly.w);
}
"#;

/// `view_capsule.wesl` agrees with `view_capsule_fade` over 8,192 points round chase lines from
/// 0.2 to 60 m long (render-space positions up to the recentre distance), with and without the
/// capsule, a share of them in the fade band between its radii.
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_view_capsule_matches_rust() {
    use timefly::plants::material::{VIEW_CAPSULE_M, VIEW_CAPSULE_SHORT_M, view_capsule_fade};
    // A small LCG: the points need only be spread, and the same each run.
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    let mut unit = move || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (state >> 40) as f32 / (1u64 << 24) as f32
    };
    let mut queries: Vec<[f32; 16]> = Vec::new();
    for k in 0..8_192 {
        let at = Vec3::new(unit() - 0.5, unit() * 0.1, unit() - 0.5) * 18_000.0;
        let length = 0.2 + 60.0 * unit() * unit();
        let dir = Vec3::new(unit() - 0.5, unit() - 0.7, unit() - 0.5).normalize();
        let eye = at;
        let fly = at + dir * length;
        // Along the line, before and past its ends, and up to 1.5 m off it.
        let t = unit() * 1.4 - 0.2;
        let off = Vec3::new(unit() - 0.5, unit() - 0.5, unit() - 0.5).normalize() * 1.5 * unit();
        let p = eye + (fly - eye) * t + off;
        let short = if k % 16 == 0 {
            -1.0
        } else {
            VIEW_CAPSULE_SHORT_M
        };
        queries.push([
            p.x,
            p.y,
            p.z,
            0.0,
            eye.x,
            eye.y,
            eye.z,
            0.0,
            fly.x,
            fly.y,
            fly.z,
            short,
            VIEW_CAPSULE_M[0],
            VIEW_CAPSULE_M[1],
            0.0,
            0.0,
        ]);
    }
    let (device, queue) = gpu();
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("view capsule parity"),
        source: wgpu::ShaderSource::Wgsl(format!("{VIEW_CAPSULE}\n{VIEW_CAPSULE_ENTRY}").into()),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("view capsule parity"),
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
    let v = |q: &[f32; 16], i: usize| Vec3::new(q[i], q[i + 1], q[i + 2]);
    let (mut worst, mut gone, mut whole, mut band) = (0.0f32, 0, 0, 0);
    for (q, g) in queries.iter().zip(&got) {
        let want = view_capsule_fade(
            v(q, 0),
            v(q, 4),
            v(q, 8),
            bevy::math::Vec2::new(q[12], q[13]),
            q[11],
        );
        // Positions up to 9 km out: an f32 ulp there is 1 mm, so the distance to the line
        // (and the smoothstep over the 0.3 m band) may differ by a few of them.
        let diff = (g - want).abs();
        worst = worst.max(diff);
        assert!(diff < 0.05, "{q:?}: gpu {g} vs rust {want}");
        match want {
            0.0 => gone += 1,
            1.0 => whole += 1,
            _ => band += 1,
        }
    }
    println!(
        "{} capsule fades: worst diff {worst:.2e}; {gone} gone, {whole} whole, {band} in the band",
        queries.len()
    );
    assert!(
        gone > 500 && whole > 500 && band > 100,
        "{gone} {whole} {band}"
    );
}

/// The WGSL of `plants.wesl`'s `plant_samples` with everything it calls: the part codes,
/// `is_foliage`, `card_coverage`, `pixel_dither` and the view capsule.
fn plant_samples_wgsl() -> String {
    let mut src = format!("{VIEW_CAPSULE}\n");
    for c in [
        "TAU",
        "PART_LEAF",
        "PART_GRASS",
        "PART_FROND",
        "PLANT_SAMPLES",
    ] {
        src += &format!("{}\n", wesl_const(PLANTS, c));
    }
    for f in [
        "is_foliage",
        "card_coverage",
        "pixel_dither",
        "plant_samples",
    ] {
        src += &format!("{}\n", wesl_fn(PLANTS, f));
    }
    src
}

/// M4 Task 13c: `plants.wesl`'s `plant_samples`, the samples the depth prepass writes
/// and so the only ones its main pass shades, agrees with `plants::material::plant_samples` on
/// the GPU over 32,768 random fragments: every part, on and off leaf cards, thinned and whole,
/// in and out of the near band and the view capsule, across a 2560 × 1440 screen and up to 9 km
/// from the render origin.
///
/// The tolerance: a fragment covers `floor(4 × coverage + dither)` samples, and a GPU's fused
/// multiply-adds, `atan2` and `sin` move that value by up to about 1e-3 (the dither's `fract`
/// of a 180-wide dot product magnifies its last bits 53 times), so the count may differ by one
/// where the value lies within 4e-3 of an integer, and nowhere else.
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_plant_samples_matches_rust() {
    use bevy::math::{Vec2, Vec4};
    use timefly::plants::PlantPart;
    use timefly::plants::material::{
        VIEW_CAPSULE_SHORT_M, foliage_coverage, pixel_dither, plant_look, plant_samples,
    };
    let src = plant_samples_wgsl()
        + r#"
@group(0) @binding(0) var<storage, read> queries: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read_write> out: array<vec4<f32>>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let n = id.x;
    if (n >= arrayLength(&out)) {
        return;
    }
    // (part, card, uv), (seed, thin fade, frag), p, eye, fade, capsule
    let a = queries[6u * n];
    let b = queries[6u * n + 1u];
    let m = plant_samples(
        u32(a.x), a.y, a.zw, u32(b.x), b.y,
        queries[6u * n + 2u].xyz, queries[6u * n + 3u].xyz, b.zw,
        queries[6u * n + 4u], queries[6u * n + 5u],
    );
    // The mask's halves, each exact in an f32.
    out[n] = vec4<f32>(f32(m >> 16u), f32(m & 0xFFFFu), f32(countOneBits(m)), 0.0);
}
"#;
    let look = plant_look();
    let mut rng = SplitMix(0x13C_5A3E);
    let mut queries: Vec<[f32; 4]> = Vec::new();
    for k in 0..32_768 {
        let part = PlantPart::ALL[rng.below(6) as usize];
        let card = part == PlantPart::Leaf && rng.below(2) == 0;
        let uv = [rng.unit(), rng.unit()];
        let seed = rng.next() as u32 & 0xFF_FFFF;
        let thin = if rng.below(3) == 0 { 1.0 } else { rng.unit() };
        let frag = [rng.below(2_560) as f32 + 0.5, rng.below(1_440) as f32 + 0.5];
        let eye = Vec3::new(rng.unit() - 0.5, rng.unit() * 0.1, rng.unit() - 0.5) * 18_000.0;
        let dir = |rng: &mut SplitMix| {
            Vec3::new(rng.unit() - 0.5, rng.unit() - 0.6, rng.unit() - 0.5).normalize()
        };
        // A quarter within the near band's reach, the rest out to 60 m.
        let reach = if k % 4 == 0 { 2.0 } else { 60.0 };
        let fly = eye + dir(&mut rng) * (0.5 + 30.0 * rng.unit());
        let capsule = if k % 16 == 0 {
            Vec4::new(0.0, 0.0, 0.0, -1.0)
        } else {
            fly.extend(VIEW_CAPSULE_SHORT_M)
        };
        // A third near the line toward the fly, the rest anywhere round the eye.
        let p = if k % 3 == 0 {
            eye + (fly - eye) * (1.2 * rng.unit()) + dir(&mut rng) * (1.2 * rng.unit())
        } else {
            eye + dir(&mut rng) * (reach * rng.unit())
        };
        queries.push([part as u8 as f32, f32::from(u8::from(card)), uv[0], uv[1]]);
        queries.push([seed as f32, thin, frag[0], frag[1]]);
        queries.push([p.x, p.y, p.z, 0.0]);
        queries.push([eye.x, eye.y, eye.z, 0.0]);
        queries.push(look.fade.to_array());
        queries.push(capsule.to_array());
    }
    let n = queries.len() / 6;
    let got = run_compute(src, &queries, n);
    let (mut band, mut counts) = (0, [0usize; 6]);
    for (k, g) in got.iter().enumerate() {
        let q = &queries[6 * k..6 * k + 6];
        let part = PlantPart::ALL[q[0][0] as usize];
        let (card, uv) = (q[0][1] > 0.5, Vec2::new(q[0][2], q[0][3]));
        let (seed, thin, frag) = (q[1][0] as u32, q[1][1], Vec2::new(q[1][2], q[1][3]));
        let v3 = |a: [f32; 4]| Vec3::new(a[0], a[1], a[2]);
        let (p, eye) = (v3(q[2]), v3(q[3]));
        let (fade, capsule) = (Vec4::from_array(q[4]), Vec4::from_array(q[5]));
        let want = plant_samples(part, card, uv, seed, thin, p, eye, frag, fade, capsule);
        let gpu = ((g[0] as u32) << 16) | g[1] as u32;
        assert_eq!(gpu.count_ones(), g[2] as u32);
        let n_want = want.count_ones() as usize;
        counts[n_want.min(5)] += 1;
        if gpu == want {
            continue;
        }
        // Only on a boundary of the floor (or of the dither against the thinning).
        let d = pixel_dither(frag);
        let margin = if part.is_foliage() {
            let x = foliage_coverage(card, uv, seed, thin, p, eye, fade, capsule) * 4.0 + d;
            (x - x.round()).abs()
        } else {
            (d - thin).abs()
        };
        assert!(
            margin < 4e-3 && (gpu.count_ones() as i32 - n_want as i32).abs() <= 1,
            "{part:?} card {card} uv {uv} seed {seed:#x} thin {thin} p {p} eye {eye} frag {frag} \
             capsule {capsule}: gpu {gpu:#x}, rust {want:#x} (margin {margin:e})"
        );
        band += 1;
    }
    println!("{n} plant sample masks: {band} differ on a floor boundary; by count {counts:?}");
    // Rare, and not vacuous: none, all and partial coverage all occur, and the bark's all-or-none.
    assert!(band * 200 < n, "{band}");
    assert!(
        counts[0] > 2_000 && counts[4] > 2_000 && counts[1] + counts[2] + counts[3] > 2_000,
        "{counts:?}"
    );
    assert!(counts[5] > 1_000, "{counts:?}");
}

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

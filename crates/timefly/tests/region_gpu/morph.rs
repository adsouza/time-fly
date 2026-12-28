use super::clouds::resolve_wesl_ifs;
use super::ground::ecology_grid;
use super::noise::NOISE;
use super::*;

// ---------------------------------------------------------------------------------------------
// CDLOD morph and heights

const CDLOD: &str = include_str!("../../assets/shaders/terrain_cdlod.wesl");

/// `terrain_cdlod.wesl` as plain WGSL: its one import (the shared noise, for the detail relief)
/// replaced by `noise.wesl` itself, and without the variants for WebGL2.
pub(super) fn cdlod_wgsl() -> String {
    let import = "import package::noise::{gradient_noise2, gradient_noise2_grad};\n";
    assert_eq!(
        CDLOD.matches(import).count(),
        1,
        "terrain_cdlod.wesl's noise import"
    );
    let cdlod = resolve_wesl_ifs(CDLOD, &[("TABLE_TEXTURES", false)]);
    format!(
        "{NOISE}\n{}",
        cdlod.replace(import, "").replace(
            "@group(constants::MATERIAL_BIND_GROUP) @binding(115)",
            "@group(0) @binding(7)"
        )
    )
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
pub(super) const MORPH_ORIGINS: [[f64; 2]; 3] =
    [[0.0, 0.0], [149_000.0, -149_000.0], [-60_937.5, 4_687.5]];

/// The origin a camera at `at` recentres the region's to.
pub(super) fn render_origin(at: [f64; 2]) -> RenderOrigin {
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

/// Rough terrain at full resolution: kilometre-scale ripples plus texel-scale noise, so the
/// bilinear weights and both fields are exercised (about −3 to +4 km).
pub(super) fn rough_field(res: u32, size_m: f64, seed: u64) -> Field {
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

/// A grid's inner and apron heights as the shell uploads them (`banked_height_image`,
/// `Rgba32Float`, and `height_image`, `R32Float`), their river-floor mips included.
pub(super) fn height_textures(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    grid: &RegionGrid,
) -> [wgpu::TextureView; 2] {
    use timefly::terrain::material::{banked_height_image, height_image};
    [
        height_texture(device, queue, &grid.inner, banked_height_image(&grid.inner)),
        height_texture(device, queue, &grid.apron, height_image(&grid.apron)),
    ]
}

fn height_texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    field: &Field,
    image: bevy::image::Image,
) -> wgpu::TextureView {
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
            format: image.texture_descriptor.format,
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
pub(super) fn ulp(v: f32) -> f32 {
    let v = v.abs();
    f32::from_bits(v.to_bits() + 1) - v
}

/// A headless device with `terrain_cdlod.wesl`'s morph entry point and a grid's height textures.
pub(super) struct MorphRig {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::ComputePipeline,
    volcanic: Vec<[f32; 4]>,
    inner: wgpu::TextureView,
    apron: wgpu::TextureView,
    inner_ecology: wgpu::TextureView,
    apron_ecology: wgpu::TextureView,
}

impl MorphRig {
    pub(super) fn new(grid: &RegionGrid) -> MorphRig {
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
        let [inner, apron] = height_textures(&device, &queue, grid);
        let inner_ecology = ecology_texture(&device, &queue, &grid.inner);
        let apron_ecology = ecology_texture(&device, &queue, &grid.apron);
        MorphRig {
            volcanic: timefly::terrain::material::feature_rows(grid),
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
    pub(super) fn run(&self, buffer_bytes: &[u8], queries: &[[u32; 4]]) -> Vec<([f32; 4], f32)> {
        self.run_with_relief(buffer_bytes, queries)
            .into_iter()
            .map(|(g, k, _)| (g, k))
            .collect()
    }

    /// [`run`](Self::run) with each vertex's detail relief (`CdlodVertex.relief`).
    pub(super) fn run_with_relief(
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
    pub(super) fn run_full(
        &self,
        buffer_bytes: &[u8],
        queries: &[[u32; 4]],
    ) -> Vec<([f32; 4], [f32; 4])> {
        let device = &self.device;
        let storage = |label, data: &[u8]| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents: data,
                usage: wgpu::BufferUsages::STORAGE,
            })
        };
        let volcanic = storage("volcanic", bytemuck::cast_slice(&self.volcanic));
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
                    binding: 7,
                    resource: volcanic.as_entire_binding(),
                },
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

/// The rough test grid both morph tests draw, with a harbour's fine shore under the first of
/// [`LOW_CAMERAS`].
pub(super) fn morph_grid() -> RegionGrid {
    let center = geo_to_render(latlon_to_geo(46.5, 10.0));
    let mut inner = rough_field(REGION_RES, REGION_SIZE_M, 1);
    let [x, _, z] = LOW_CAMERAS[0].map(f64::from);
    let texel = |m: f64| ((m + REGION_SIZE_M / 2.0) / inner.spacing_m()) as u32;
    let shore = timefly_core::region::fine_shore::test_shore(texel(x), texel(z));
    inner.set_shore(shore);
    RegionGrid {
        spec: RegionSpec::new(center, YearsBp(0.0), 1),
        inner,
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
    let mut ashore = 0;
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
            // A fine shore's ground, a few metres high, follows Rust far closer.
            if timefly_core::terrain::shore_height_m(&grid, local.x, local.z).is_some() {
                assert!(dh <= 0.01, "shore: gpu {} vs rust {h}", g[2]);
                ashore += 1;
            }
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
    assert!(ashore >= 10 * origins, "only {ashore} on a fine shore");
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

#[test]
#[ignore = "needs a GPU adapter"]
fn volcanic_feature_height_matches_collision() {
    use timefly_core::region::ground_feature::{GroundFeature, GroundShape};
    let mut rng = SplitMix(20261207);
    for count in [200, 300] {
        let mut vents = Vec::new();
        let mut probes = Vec::new();
        for i in 0..count {
            let x = (i as f32 - count as f32 / 2.) * 980.;
            let z = 17. * 8192.;
            let radius = 35. + rng.unit() * 120.;
            vents.push(GroundFeature {
                centre: [x, z],
                half_span_m: radius,
                elevation_m: 1400.,
                shape: match i % 4 {
                    0 => GroundShape::Cone {
                        depth_m: 80.,
                        slope: 0.15,
                        extent_m: radius + 58.,
                    },
                    1 => GroundShape::Cone {
                        depth_m: 80.,
                        slope: 0.15,
                        extent_m: 0.,
                    },
                    2 => GroundShape::Plug {
                        base_m: 1200.,
                        extent_m: radius + 65.,
                    },
                    _ => GroundShape::Dike {
                        axis: [0., 1.],
                        half_width_m: 45.,
                    },
                },
            });
            for offset in [0., 19., radius, radius + 28., 490., rng.unit() * 500.] {
                for dz in [-0.03125, 0., 0.03125] {
                    probes.push([x + offset, z + dz, 1200., 0.]);
                }
            }
        }
        let out = crater_heights_on_gpu(&vents, &probes);
        let mut worst = (0., 0);
        for (i, [x, z, h, _]) in probes.iter().copied().enumerate() {
            let collision = vents.iter().fold(h, |bed, vent| vent.height(x, z, bed));
            let error = (collision - out[i]).abs();
            assert!(error.is_finite());
            if error > worst.0 {
                worst = (error, i);
            }
        }
        assert!(worst.0 <= 0.001, "{} m at {:?}", worst.0, probes[worst.1]);
    }
}

/// `crater_height` on the GPU at each probe `[x, z, ground, _]`, with `vents` packed and binned
/// as the shell uploads them.
fn crater_heights_on_gpu(
    vents: &[timefly_core::region::ground_feature::GroundFeature],
    probes: &[[f32; 4]],
) -> Vec<f32> {
    let mut rows = timefly::terrain::material::volcanic_rows(vents);
    rows.extend_from_slice(probes);
    let entry = r#"
@group(0) @binding(1) var<storage, read_write> result: array<vec4<f32>>;
@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= arrayLength(&result) { return; }
    let q = volcanic_features[arrayLength(&volcanic_features) - arrayLength(&result) + id.x];
    result[id.x] = vec4<f32>(crater_height(TerrainParams(), q.xy, q.z, true), 0., 0., 0.);
}
"#;
    let shader = cdlod_wgsl().replace("@binding(7)", "@binding(0)");
    let out = super::plants::run_compute(format!("{shader}\n{entry}"), &rows, probes.len());
    out.iter().map(|texel| texel[0]).collect()
}

/// A landmark's relief knobs (`GroundFeature::knob`, kind -4) on the GPU against the collision
/// surface: overlapping knobs of many sizes, some inside a cone's reach and some with tops under
/// the ground, probed at their centres, across their flanks and past their radius.
#[test]
#[ignore = "needs a GPU adapter"]
fn relief_knob_height_matches_collision() {
    use timefly_core::region::ground_feature::{GroundFeature, GroundShape};
    let mut rng = SplitMix(20261209);
    let mut vents = Vec::new();
    let mut probes = Vec::new();
    for i in 0..200 {
        let x = (i as f32 - 100.) * 980.;
        let z = 11. * 8192. + rng.unit() * 4000.;
        let ground = 1500. + rng.unit() * 40.;
        if i % 4 == 0 {
            vents.push(GroundFeature {
                centre: [x - 300., z],
                half_span_m: 90.,
                elevation_m: ground + 150.,
                shape: GroundShape::Cone {
                    depth_m: 80.,
                    slope: 0.15,
                    extent_m: 148.,
                },
            });
        }
        // Two or three overlapping knobs, one now and then with its top under the ground.
        for k in 0..(2 + i % 2) {
            let radius = 40. + rng.unit() * 700.;
            let top = ground + (rng.unit() - 0.1) * 200.;
            let at = [x + k as f32 * radius * 0.6, z + (rng.unit() - 0.5) * 200.];
            vents.push(GroundFeature::knob(at, radius, top));
            for share in [0., 0.3, 0.71, 0.999, 1.0, 1.4, rng.unit() * 1.5] {
                let angle = rng.unit() * std::f32::consts::TAU;
                probes.push([
                    at[0] + share * radius * angle.cos(),
                    at[1] + share * radius * angle.sin(),
                    ground,
                    0.,
                ]);
            }
        }
    }
    let out = crater_heights_on_gpu(&vents, &probes);
    let (mut raised, mut worst) = (0, (0., 0));
    for (i, [x, z, h, _]) in probes.iter().copied().enumerate() {
        let collision = vents.iter().fold(h, |bed, vent| vent.height(x, z, bed));
        let error = (collision - out[i]).abs();
        assert!(error.is_finite());
        if error > worst.0 {
            worst = (error, i);
        }
        raised += usize::from(collision > h + 1.);
    }
    assert!(raised > probes.len() / 3, "{raised} of {}", probes.len());
    assert!(worst.0 <= 0.002, "{} m at {:?}", worst.0, probes[worst.1]);
}

/// A landmark's pad (`GroundFeature::pad`, kind -3) on the GPU against the collision surface: turned
/// rectangles of many sizes, alone and inside a cone's reach, probed on the flat, across the
/// shoulder along both axes and off a corner, and past the shoulder.
#[test]
#[ignore = "needs a GPU adapter"]
fn landmark_pad_height_matches_collision() {
    use timefly_core::region::ground_feature::{GroundFeature, GroundShape};
    let mut rng = SplitMix(20261208);
    let mut vents = Vec::new();
    let mut probes = Vec::new();
    // Per probe: the pad it was laid round, and how far outside that pad's rectangle it lies
    // as a share of the shoulder (0 on the flat, 1 at the shoulder's end).
    let mut laid = Vec::new();
    for i in 0..240 {
        let x = (i as f32 - 120.) * 980.;
        let z = 9. * 8192. + rng.unit() * 4000.;
        let half = [8. + rng.unit() * 140., 6. + rng.unit() * 90.];
        let yaw = (rng.unit() - 0.5) * std::f32::consts::TAU;
        let shoulder = 4. + rng.unit() * 60.;
        let ground = 1200. + rng.unit() * 30.;
        let height = ground + (rng.unit() - 0.5) * 80.;
        // A third of the pads lie inside a cone's reach: the two features must compose in the
        // records' order on both sides.
        if i % 3 == 0 {
            vents.push(GroundFeature {
                centre: [x + 260., z],
                half_span_m: 90.,
                elevation_m: ground + 150.,
                shape: GroundShape::Cone {
                    depth_m: 80.,
                    slope: 0.15,
                    extent_m: 148.,
                },
            });
        }
        let pad = vents.len();
        vents.push(GroundFeature::pad([x, z], half, yaw, height, shoulder));
        let (sin, cos) = yaw.sin_cos();
        let s = shoulder;
        for (along, across) in [
            (0., 0.),
            (half[0] - 0.5, 0.),
            (-half[0] * 0.95 * rng.unit(), half[1] * 0.95 * rng.unit()),
            (half[0] + s * 0.5, 0.),
            (0., -(half[1] + s * 0.5)),
            (
                -(half[0] + s * (0.1 + 0.8 * rng.unit())),
                half[1] * rng.unit(),
            ),
            (half[0] + s * 0.4, half[1] + s * 0.4),
            (half[0] + s + 1., 0.),
            (half[0] + s * 0.8, -(half[1] + s * 0.8)),
            (0., half[1] + s + 40. * rng.unit() + 1.),
        ] {
            let out = (along.abs() - half[0])
                .max(0.)
                .hypot((across.abs() - half[1]).max(0.));
            probes.push([
                x + along * cos - across * sin,
                z + along * sin + across * cos,
                ground,
                0.,
            ]);
            laid.push((pad, out / s));
        }
    }
    let out = crater_heights_on_gpu(&vents, &probes);
    let (mut flat, mut blended, mut untouched) = (0, 0, 0);
    let mut worst = (0., 0);
    for (i, [x, z, h, _]) in probes.iter().copied().enumerate() {
        let collision = vents.iter().fold(h, |bed, vent| vent.height(x, z, bed));
        let error = (collision - out[i]).abs();
        assert!(error.is_finite());
        if error > worst.0 {
            worst = (error, i);
        }
        // What the pad alone does to this ground, to count the cases the probes reach.
        let (pad, share) = laid[i];
        let alone = vents[pad].height(x, z, h);
        let height = vents[pad].elevation_m;
        if (height - h).abs() < 5. {
            continue;
        }
        if share == 0. {
            assert!((alone - height).abs() < 1e-3, "not flat at {:?}", probes[i]);
            flat += 1;
        } else if share < 0.95 {
            assert!(
                (alone - h).abs() > 1e-3 && (alone - height).abs() > 1e-3,
                "no blend at {:?}, {share} of the shoulder out",
                probes[i]
            );
            blended += 1;
        } else if share > 1. {
            assert_eq!(
                alone, h,
                "the pad reaches past its shoulder at {:?}",
                probes[i]
            );
            untouched += 1;
        }
    }
    assert!(
        flat > 400 && blended > 500 && untouched > 250,
        "{flat} flat, {blended} blended, {untouched} untouched probes"
    );
    assert!(worst.0 <= 0.001, "{} m at {:?}", worst.0, probes[worst.1]);
}

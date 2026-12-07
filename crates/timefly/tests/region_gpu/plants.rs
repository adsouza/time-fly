use super::white_water::{SCATTER, wesl_const, wesl_fn};
use super::*;

const PLANTS: &str = include_str!("../../assets/shaders/plants.wesl");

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
pub(super) fn run_compute(src: String, queries: &[[f32; 4]], outputs: usize) -> Vec<[f32; 4]> {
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

const VIEW_CAPSULE: &str = include_str!("../../assets/shaders/view_capsule.wesl");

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
pub(super) fn plant_samples_wgsl() -> String {
    let mut src = format!("{VIEW_CAPSULE}\n");
    for c in [
        "TAU",
        "PART_LEAF",
        "PART_GRASS",
        "PART_FROND",
        "PART_CROP",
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
        let part = PlantPart::ALL[rng.below(PlantPart::ALL.len() as u32) as usize];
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

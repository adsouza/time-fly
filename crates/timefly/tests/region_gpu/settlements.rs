//! GPU parity tests for M6 settlement shaders:
//! - `surveyed_roof_cell` (`terrain_cdlod.wesl`) against `timefly_settlement::mapped_roofs::append_atlas`.
//! - `window_light` (`settlement.wesl`): dark by day, and the same light from afar as from near.
//! - `city_roofs` (`settlement.wesl`) against a Rust mirror using `timefly_settlement::tiles::city_block_seed`.
use super::white_water::{wesl_const, wesl_fn};
use super::*;
use bevy::math::{DVec2, Vec2};
use timefly_settlement::mapped_roofs::{RoofPages, append_atlas};
use timefly_settlement::tiles::city_block_seed;

const CDLOD: &str = include_str!("../../assets/shaders/terrain_cdlod.wesl");
const SETTLEMENT: &str = include_str!("../../assets/shaders/settlement.wesl");

const ROOF_ENTRY: &str = r#"
@group(0) @binding(0) var<storage, read> queries: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read_write> out: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read> volcanic_features: array<vec4<f32>>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let n = id.x;
    if (n >= arrayLength(&out)) {
        return;
    }
    let cell = surveyed_roof_cell(queries[n].xy);
    out[n] = vec4<f32>(bitcast<f32>(cell), surveyed_streets(queries[n].xy), 0.0, 0.0);
}
"#;

fn evaluate_with_buffer(src: String, queries: &[[f32; 4]], extra: &[[f32; 4]]) -> Vec<[f32; 4]> {
    let (device, queue) = gpu();
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("settlement parity"),
        source: wgpu::ShaderSource::Wgsl(src.into()),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("settlement parity"),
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
    let extra_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("volcanic_features"),
        contents: bytemuck::cast_slice(extra),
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
            wgpu::BindGroupEntry {
                binding: 2,
                resource: extra_buf.as_entire_binding(),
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
    let slice = read_buf.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |r| tx.send(r).unwrap());
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    rx.recv().unwrap().unwrap();
    let view = slice.get_mapped_range().unwrap();
    let result = bytemuck::cast_slice(&view).to_vec();
    drop(view);
    read_buf.unmap();
    result
}

#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_mapped_roofs_match_rust() {
    let mut tile = RoofPages::default();
    let mut paint = |x0: f64, z0: f64, w: f64, h: f64, rgb: [u8; 3], pooled: bool| {
        let a = DVec2::new(x0, z0);
        let b = DVec2::new(x0 + w, z0);
        let c = DVec2::new(x0 + w, z0 + h);
        let d = DVec2::new(x0, z0 + h);
        tile.triangle([a, b, c], rgb, pooled);
        tile.triangle([a, c, d], rgb, pooled);
    };
    // Four quadrants, including ±192 m page seams, POOLED, and dense cluster for MAPPED_PAVED.
    paint(2.0, 2.0, 24.0, 24.0, [0x90, 0x30, 0x20], false);
    paint(-194.0, 190.0, 10.0, 10.0, [0x40, 0x80, 0xc0], true);
    paint(190.0, -194.0, 12.0, 12.0, [0xf0, 0xa0, 0x50], true);
    paint(-80.0, -80.0, 48.0, 48.0, [0x70, 0x60, 0x50], false);
    tile.mark_paved();
    let mut streets = timefly_settlement::frontages::StreetFrontages::default();
    streets.insert(1, DVec2::new(10., 48.), DVec2::new(210., 48.), 4.);
    tile.mark_streets(&streets);

    let mut rows = vec![[0.0f32; 4]; 2];
    append_atlas(&mut rows, &[&tile]);
    let header = rows.last().unwrap()[0] as usize;
    let bounds = rows[header].map(|v| v as i32);

    let cpu_cell = |xz: [f32; 2]| -> u32 {
        let cx = (xz[0] / 12.0).floor() as i32;
        let cz = (xz[1] / 12.0).floor() as i32;
        let px = (xz[0] / 192.0).floor() as i32;
        let pz = (xz[1] / 192.0).floor() as i32;
        let ax = px - bounds[0];
        let az = pz - bounds[1];
        if ax < 0 || az < 0 || ax >= bounds[2] || az >= bounds[3] {
            return 0;
        }
        let i = (az * bounds[2] + ax) as usize;
        let entry = rows[header + 1 + i / 4][i % 4];
        let start = if entry < 0. { -1. - entry } else { entry } as usize;
        if start == 0 {
            return 0;
        }
        let j = ((cz - 16 * pz) * 16 + (cx - 16 * px)) as usize;
        rows[start + j / 4][j % 4].to_bits()
    };

    let queries: Vec<[f32; 4]> = [
        [6.0, 6.0],      // +x,+z interior
        [18.0, 18.0],    // +x,+z second cell
        [-193.0, 191.0], // -x,+z seam, pooled
        [-191.0, 193.0], // -x,+z across seam
        [191.0, -193.0], // +x,-z seam, pooled
        [193.0, -191.0], // +x,-z across seam
        [-56.0, -56.0],  // -x,-z paved cluster
        [300.0, 300.0],  // no streets
        [100.0, 100.0],  // street and roof page
        [288.0, 96.0],   // street-only page
        [456.0, 96.0],   // fading into the unmeasured area
        [520.0, 96.0],   // no survey
    ]
    .into_iter()
    .map(|[x, z]| [x, z, 0.0, 0.0])
    .collect();

    let src = format!(
        "{}\n{}\n{}\n{}\n{}\n{ROOF_ENTRY}",
        wesl_fn(CDLOD, "ground_feature"),
        wesl_fn(CDLOD, "last_feature"),
        wesl_fn(CDLOD, "survey_page"),
        wesl_fn(CDLOD, "surveyed_roof_cell"),
        wesl_fn(CDLOD, "surveyed_streets")
    );
    let got = evaluate_with_buffer(src, &queries, &rows);
    assert_eq!(got[0][1], 1., "keep streets at the corner of a roof page");
    assert_eq!(got[9][1], 1.);
    assert_eq!(got[9][0].to_bits(), 0, "streets alone claim no roof");
    assert!((got[10][1] - 0.5).abs() < 1e-5);
    assert_eq!(got[11][1], 0.);
    let mut pooled_seen = 0;
    let mut paved_seen = 0;
    for (q, g) in queries.iter().zip(&got) {
        let gpu_bits = g[0].to_bits();
        let cpu_bits = cpu_cell([q[0], q[1]]);
        assert_eq!(
            gpu_bits, cpu_bits,
            "at {q:?}: gpu={gpu_bits:#x} cpu={cpu_bits:#x}"
        );
        if cpu_bits & (1 << 29) != 0 {
            pooled_seen += 1;
        }
        if cpu_bits & (1 << 30) != 0 {
            paved_seen += 1;
        }
    }
    assert!(
        pooled_seen >= 2 && paved_seen >= 1,
        "pooled={pooled_seen} paved={paved_seen}"
    );
}

const CITY_ROOF_LOOK: f32 = 0.14;
const CITY_ROOF_ENTRY: &str = r#"
struct Look { params: vec4<f32> }
const look = Look(vec4<f32>(0.0, 0.0, 0.0, 0.14));

@group(0) @binding(0) var<storage, read> queries: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read_write> out: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read> seeds: array<u32>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let n = id.x;
    if (n >= arrayLength(&out)) {
        return;
    }
    // (px, pz, pixel, 0)
    let q = queries[n];
    let c = city_roofs(q.xy, vec2<f32>(40.0, 30.0), seeds[n], vec3<f32>(0.35, 0.16, 0.12), q.z, 0.0);
    out[n] = vec4<f32>(c, 1.0);
}
"#;

fn pcg_cpu(mut v: u32) -> u32 {
    v = v.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let w = ((v >> ((v >> 28).wrapping_add(4))) ^ v).wrapping_mul(277_803_737);
    (w >> 22) ^ w
}

fn finish_tint_cpu(seed: u32, roof: bool) -> Vec3 {
    let bits = pcg_cpu(seed ^ if roof { 0x94d0_49bb } else { 0x27d4_eb2f });
    let tone = (bits >> 16) as f32 / 32_767.5 - 1.0;
    let warmth = (bits & 65_535) as f32 / 32_767.5 - 1.0;
    let light = 1.0 + tone * CITY_ROOF_LOOK * if roof { 1.0 } else { 0.65 };
    light * (Vec3::ONE + warmth * Vec3::new(0.13, 0.0, -0.17))
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn city_roofs_cpu(p: Vec2, half: Vec2, seed: u32, roof: Vec3, pixel: f32) -> Vec3 {
    let city_yard = Vec3::new(0.05, 0.06, 0.03);
    let city_court = 0.2_f32;
    let depth = ((seed & 0xff) as f32 * 0.25).max(4.0);
    let front = (((seed >> 8) & 0xff) as f32 * 0.25).max(4.0);
    let packed = ((seed >> 16) & 1) == 1;
    let (tint, yard, yard_share) = if packed {
        let cell = Vec2::new(front, depth);
        let q = (p + half) / cell;
        let id = q.floor().as_ivec2();
        let f = q - q.floor() - 0.5;
        let yard = if f.x.abs() <= city_court && f.y.abs() <= city_court {
            1.0
        } else {
            0.0
        };
        let house = pcg_cpu(
            seed ^ (id.x as u32).wrapping_mul(73_856_093) ^ (id.y as u32).wrapping_mul(19_349_663),
        );
        let slope = if f.x.abs() > f.y.abs() { 1.06 } else { 0.92 };
        (
            finish_tint_cpu(house, true) * slope,
            yard,
            4.0 * city_court * city_court,
        )
    } else {
        let inner = half - p.abs();
        let across_x = inner.x < inner.y;
        let e = inner.x.min(inner.y);
        let along = if across_x { p.y } else { p.x };
        let side = if across_x {
            if p.x > 0.0 { 1u32 } else { 0u32 }
        } else if p.y > 0.0 {
            3u32
        } else {
            2u32
        };
        let edge = (0.5 * pixel).max(0.01);
        let yard = smoothstep(depth - edge, depth + edge, e);
        let open = (2.0 * half - 2.0 * depth).max(Vec2::ZERO);
        let yard_share = open.x * open.y / (4.0 * half.x * half.y).max(1.0);
        let id = (along / front).floor() as i32;
        let house =
            pcg_cpu(seed ^ side.wrapping_mul(2_654_435_761) ^ (id as u32).wrapping_mul(73_856_093));
        let slope = if e < 0.5 * depth { 1.08 } else { 0.9 };
        (finish_tint_cpu(house, true) * slope, yard, yard_share)
    };
    let small = front.min(depth);
    let seen = 1.0 - smoothstep(0.15 * small, 0.6 * small, pixel);
    let garden_seen = if packed {
        seen
    } else {
        1.0 - smoothstep(0.5 * depth, 1.5 * depth, pixel)
    };
    let courtyard = yard_share + garden_seen * (yard - yard_share);
    roof.lerp(roof * tint, seen).lerp(city_yard, courtyard)
}

#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_city_roofs_match_rust() {
    let mut src = String::new();
    for c in ["CITY_YARD", "CITY_COURT", "FLAT_ROOFS"] {
        src += &format!("{}\n", wesl_const(SETTLEMENT, c));
    }
    for f in ["pcg", "finish_tint", "flat_roof", "city_roofs"] {
        src += &format!("{}\n", wesl_fn(SETTLEMENT, f));
    }
    src += CITY_ROOF_ENTRY;

    let half = Vec2::new(40.0, 30.0);
    let roof = Vec3::new(0.35, 0.16, 0.12);
    let seeds = [
        city_block_seed(7, [8.0, 12.0], true, false),
        city_block_seed(19, [10.0, 14.0], false, false),
        city_block_seed(42, [6.5, 9.5], true, false),
        city_block_seed(99, [7.25, 11.75], false, false),
    ];
    let mut queries = Vec::new();
    let mut seed_buf = Vec::new();
    for &seed in &seeds {
        for pixel in [0.25_f32, 3.0, 12.0] {
            for &px in &[-33.3, -12.1, 3.7, 21.4, 34.2] {
                for &pz in &[-24.2, -7.3, 4.1, 17.6, 25.3] {
                    queries.push([px, pz, pixel, 0.0]);
                    seed_buf.push(seed);
                }
            }
        }
    }
    let extra: Vec<[f32; 4]> = seed_buf
        .chunks(4)
        .map(|c| {
            let mut row = [0.0f32; 4];
            for (dst, &s) in row.iter_mut().zip(c) {
                *dst = f32::from_bits(s);
            }
            row
        })
        .collect();
    let got = evaluate_with_buffer(src, &queries, &extra);
    let mut worst = 0.0_f32;
    for ((q, &seed), g) in queries.iter().zip(&seed_buf).zip(&got) {
        let want = city_roofs_cpu(Vec2::new(q[0], q[1]), half, seed, roof, q[2]);
        for k in 0..3 {
            let err = (g[k] - want[k]).abs();
            worst = worst.max(err);
            assert!(
                err < 1e-4,
                "at {q:?} seed={seed:#x} channel {k}: gpu={} cpu={}",
                g[k],
                want[k]
            );
        }
    }
    println!(
        "city_roofs parity: {} samples, worst error {worst:.2e}",
        queries.len()
    );
}

const WINDOW_ENTRY: &str = r#"
@group(0) @binding(0) var<storage, read> queries: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read_write> out: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read> seeds: array<u32>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let n = id.x;
    if (n >= arrayLength(&out)) {
        return;
    }
    // (seen singly, seen in groups, night, 0): 128 walls of 16 bays and 12 storeys and their seeds.
    let q = queries[n];
    let at = vec2<u32>(n % 16u, n / 16u % 12u);
    out[n] = vec4<f32>(window_light(at, seeds[n / 192u], q.x, q.y, q.z), 1.0);
}
"#;

#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_windows_light_up_only_at_night() {
    let mut src = String::new();
    for c in [
        "NIGHT_STOPS",
        "WINDOWS_LIT",
        "WINDOW_GROUP",
        "LAMP_WARM",
        "LAMP_WHITE",
    ] {
        src += &format!("{}\n", wesl_const(SETTLEMENT, c));
    }
    for f in ["pcg", "unit", "window_light"] {
        src += &format!("{}\n", wesl_fn(SETTLEMENT, f));
    }
    src += WINDOW_ENTRY;
    let windows = 128 * 192;
    let seeds: Vec<[f32; 4]> = (0..32u32)
        .map(|k| [0, 1, 2, 3].map(|i| f32::from_bits(4 * k + i + 1)))
        .collect();
    let light = |seen: f32, grouped: f32, night: f32| -> Vec<Vec3> {
        let queries = vec![[seen, grouped, night, 0.0]; windows];
        let got = evaluate_with_buffer(src.clone(), &queries, &seeds);
        got.iter().map(|g| Vec3::new(g[0], g[1], g[2])).collect()
    };
    let looks = [(1.0, 1.0), (0.0, 1.0), (0.0, 0.0)];
    for (seen, grouped) in looks {
        let dark = light(seen, grouped, 0.0);
        assert!(dark.iter().all(|l| *l == Vec3::ZERO), "lit by day");
    }
    let lit = |lights: &[Vec3]| lights.iter().filter(|l| l.x > 0.0).count() as f32;
    let near = light(1.0, 1.0, 1.0);
    let share = lit(&near) / windows as f32;
    assert!(
        (0.35..0.41).contains(&share),
        "{share} of the windows are lit"
    );
    // A wall is as bright on the whole from near, from afar and between.
    let far = light(0.0, 0.0, 1.0)[0];
    for (seen, grouped) in looks {
        let lights = light(seen, grouped, 1.0);
        let mean = lights.iter().sum::<Vec3>() / windows as f32;
        let off = (mean - far).abs() / far;
        assert!(
            off.max_element() < 0.05,
            "{mean} from near, {far} from afar"
        );
    }
    assert!(far.x > far.y && far.y > far.z, "lamplight is warm: {far}");
}

const CHURCH_ENTRY: &str = r#"
@group(0) @binding(0) var<storage, read> queries: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read_write> out: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read> seeds: array<vec4<u32>>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let n = id.x;
    if (n >= arrayLength(&out)) {
        return;
    }
    // (metres across a window, metres up it, a pixel's width, night).
    let q = queries[n];
    out[n] = vec4<f32>(church_light(stained_panes(q.xy, q.z, seeds[0].x), q.w), 1.0);
}
"#;

#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_church_windows_glow_in_colour_only_at_night() {
    let mut src = String::new();
    for c in [
        "NIGHT_STOPS",
        "STAINED_BLUE",
        "STAINED_RUBY",
        "STAINED_GOLD",
        "STAINED_GREEN",
        "STAINED_MEAN",
    ] {
        src += &format!("{}\n", wesl_const(SETTLEMENT, c));
    }
    for f in ["pcg", "stained_panes", "church_light"] {
        src += &format!("{}\n", wesl_fn(SETTLEMENT, f));
    }
    src += CHURCH_ENTRY;
    const SIDE: usize = 256;
    let glass = |pixel: f32, night: f32| -> Vec<Vec3> {
        let queries: Vec<[f32; 4]> = (0..SIDE * SIDE)
            .map(|n| {
                let at = |k: usize| 0.043 * k as f32;
                [at(n % SIDE), at(n / SIDE), pixel, night]
            })
            .collect();
        let got = evaluate_with_buffer(src.clone(), &queries, &[[f32::from_bits(7); 4]]);
        got.iter().map(|g| Vec3::new(g[0], g[1], g[2])).collect()
    };
    assert!(glass(0.01, 0.0).iter().all(|l| *l == Vec3::ZERO), "by day");
    let near = glass(0.01, 1.0);
    let bright = |f: &dyn Fn(Vec3) -> bool| near.iter().filter(|l| f(**l)).count();
    let blue = bright(&|l| l.z > 4.0 * l.x);
    let red = bright(&|l| l.x > 4.0 * l.y.max(l.z));
    assert!(blue.min(red) > SIDE * SIDE / 6, "{blue} blue, {red} red");
    // From afar the window is what its panes come to.
    let far = glass(2.0, 1.0)[0];
    let mean = near.iter().sum::<Vec3>() / near.len() as f32;
    let off = (mean - far).abs() / far;
    assert!(off.max_element() < 0.08, "{mean} near, {far} far");
}

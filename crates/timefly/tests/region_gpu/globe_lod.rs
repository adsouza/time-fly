use std::collections::HashMap;

use bevy::math::{DVec3, Vec3};
use timefly::globe::patches::{GlobePatchInstance, patch_instance};
use timefly_core::globe::EARTH_RADIUS_KM;
use timefly_core::globe::lod::{
    GlobeLod, GlobePatch, LodVertex, lod_position, lod_vertex, select_into,
};

use super::*;

// ---------------------------------------------------------------------------------------------
// The recent globe's patch placement (Plan B step 2)

const GLOBE_LOD: &str = include_str!("../../assets/shaders/globe_lod.wesl");

/// The test's entry point: every query's vertex, lifted by a stand-in height (the same in
/// Rust) through one call site, as `globe.wesl`'s vertex stage.
const ENTRY: &str = r#"
@group(0) @binding(0) var<storage, read> patches_in: array<GlobePatch>;
@group(0) @binding(1) var<storage, read> queries: array<vec4<u32>>;
@group(0) @binding(2) var<storage, read> camera: vec4<f32>;
@group(0) @binding(3) var<storage, read_write> out: array<vec4<f32>>;

fn stub_radius(d: vec3<f32>, footprint_m: f32) -> f32 {
    return 6374.0 + 2.0 * d.x * d.y - footprint_m * 1e-4;
}

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.x;
    if (i >= arrayLength(&out)) {
        return;
    }
    let q = queries[i];
    let lod = lod_vertex(patches_in[q.x], q.yz, camera.xyz, camera.w);
    var radii = array<f32, 2>(camera.w, camera.w);
    for (var n = 0u; n < 2u; n++) {
        let d = select(lod.own, lod.collapse, n == 1u);
        let footprint = select(lod.own_footprint_m, lod.collapse_footprint_m, n == 1u);
        radii[n] = stub_radius(d, footprint);
        if lod.k <= 0.0 {
            radii[1] = radii[0];
            break;
        }
    }
    out[i] = vec4<f32>(lod_position(lod, radii[0], radii[1]), lod.k);
}
"#;

fn stub_radius(d: Vec3, footprint_m: f32) -> f32 {
    6374.0 + 2.0 * d.x * d.y - footprint_m * 1e-4
}

fn rust_position(v: &LodVertex) -> Vec3 {
    let own = stub_radius(v.own, v.own_footprint_m);
    let target = if v.k <= 0.0 {
        own
    } else {
        stub_radius(v.target, v.target_footprint_m)
    };
    lod_position(v, own, target)
}

/// Runs the entry over `queries` (patch index, mesh i, mesh j) for one camera.
fn run_globe_lod(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    instances: &[GlobePatchInstance],
    queries: &[[u32; 4]],
    camera: [f32; 4],
) -> Vec<[f32; 4]> {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("globe lod"),
        source: wgpu::ShaderSource::Wgsl(format!("{GLOBE_LOD}\n{ENTRY}").into()),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("globe lod"),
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
    let patches_buf = input("patches", bytemuck::cast_slice(instances));
    let queries_buf = input("queries", bytemuck::cast_slice(queries));
    let camera_buf = input("camera", bytemuck::cast_slice(&camera));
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
    let entries: Vec<wgpu::BindGroupEntry> = [&patches_buf, &queries_buf, &camera_buf, &out_buf]
        .iter()
        .enumerate()
        .map(|(i, b)| wgpu::BindGroupEntry {
            binding: i as u32,
            resource: b.as_entire_binding(),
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
    bytemuck::cast_slice(&read_buf.slice(..).get_mapped_range().expect("mapped range")).to_vec()
}

/// Cameras at the 400 km and 600 km dives, the cloud top and far out, over a face's centre, a
/// cube edge and a cube corner.
fn lod_cameras() -> Vec<DVec3> {
    let dirs = [
        DVec3::new(0.0, 0.0, 1.0),
        DVec3::new(1.0, 0.13, 1.0).normalize(),
        DVec3::new(1.0, 1.0, 1.0).normalize(),
    ];
    dirs.iter()
        .flat_map(|d| [400.0, 600.0, 750.0, 6_000.0].map(|a| *d * (EARTH_RADIUS_KM + a)))
        .collect()
}

/// `globe_lod.wesl` places every patch boundary vertex (and a sample of the inside) where
/// `timefly_core::globe::lod` does, and on the GPU the crack-free condition holds bit for bit:
/// walked around each patch at the drawn positions (degenerate steps dropped), every boundary
/// segment is drawn by the patches on both sides alike, across LODs, cube faces and the morph.
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
pub(super) fn wesl_globe_patches_match_rust_and_close() {
    let (device, queue) = gpu();
    let lod = GlobeLod::standard();
    let q = lod.patch_quads;
    let radius = EARTH_RADIUS_KM as f32;
    let (mut worst, mut partial, mut checked) = (0.0f32, 0, 0);
    for camera in lod_cameras() {
        let mut patches: Vec<GlobePatch> = Vec::new();
        select_into(camera, &lod, false, &mut patches);
        let instances: Vec<GlobePatchInstance> =
            patches.iter().map(|p| patch_instance(p, &lod)).collect();
        let walk: Vec<[u32; 2]> = (0..q)
            .map(|e| [e, 0])
            .chain((0..q).map(|e| [q, e]))
            .chain((0..q).map(|e| [q - e, q]))
            .chain((0..q).map(|e| [0, q - e]))
            .collect();
        let inside = [[1, 1], [q / 2 + 1, 3], [5, q / 2], [q - 1, q - 1]];
        let queries: Vec<[u32; 4]> = (0..patches.len() as u32)
            .flat_map(|p| {
                walk.iter()
                    .chain(&inside)
                    .map(move |l| [p, l[0], l[1], 0])
                    .collect::<Vec<_>>()
            })
            .collect();
        let cam = camera.as_vec3();
        let got = run_globe_lod(
            &device,
            &queue,
            &instances,
            &queries,
            [cam.x, cam.y, cam.z, radius],
        );
        for (query, g) in queries.iter().zip(&got) {
            let patch = &patches[query[0] as usize];
            let v = lod_vertex(patch, [query[1], query[2]], cam, radius, &lod);
            let want = rust_position(&v);
            let d = (Vec3::new(g[0], g[1], g[2]) - want).length();
            worst = worst.max(d);
            assert!(
                d < 5e-3 && (g[3] - v.k).abs() < 1e-4,
                "{patch:?} {query:?}: gpu {g:?} vs rust {want} k {}",
                v.k
            );
            partial += usize::from(g[3] > 0.0 && g[3] < 1.0);
            checked += 1;
        }
        let per = walk.len() + inside.len();
        let mut count: HashMap<[[u32; 3]; 2], usize> = HashMap::new();
        for p in 0..patches.len() {
            let pts = &got[p * per..p * per + walk.len()];
            for i in 0..pts.len() {
                let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
                let bits = |v: [f32; 4]| [v[0], v[1], v[2]].map(f32::to_bits);
                let (a, b) = (bits(a), bits(b));
                if a == b {
                    continue;
                }
                let mut seg = [a, b];
                seg.sort();
                *count.entry(seg).or_default() += 1;
            }
        }
        let lonely = count.values().filter(|c| **c % 2 != 0).count();
        assert_eq!(lonely, 0, "unshared boundary segments from {camera:?}");
    }
    println!("{checked} vertices, {partial} partly morphed, worst {worst} km");
    assert!(
        partial > 1_000,
        "too few partly morphed vertices: {partial}"
    );
}

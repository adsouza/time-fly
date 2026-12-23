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
//!   `timefly_core::region::biome::snowline_with_raise_m`.
//! - `wesl_planet_position_matches_rust` runs `planet.wesl`'s `planet_position_m` against
//!   `EARTH_RADIUS_M * FrameBasis::local_to_dir`.
//! - `wesl_water_matches_rust` runs `terrain_cdlod.wesl`'s `blended_water` (the water shader's
//!   sampler, with its crossing guard) against `timefly_core::terrain::blended_water`, over
//!   random water fields with rivers read through the shell's own `water_image` textures, the
//!   region's from three render origins through `to_local`.
//! - `wesl_ecology_tints_match_rust` runs `terrain.wesl`'s `field_tints` (the riparian weight and
//!   the mangrove share of the ecology texture, bilinear and clamped) against a Rust bilinear of
//!   the field's `ecology` bytes, read through the shell's own `ecology_image`.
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
//! - `a_blade_shows_the_side_that_faces_the_eye` draws every grass tuft high in the mountains with
//!   `plants.wesl`'s own positions and checks no blade's far sheet comes through its near one.
//! - `wesl_globe_patches_match_rust_and_close` runs `globe_lod.wesl`'s `lod_vertex` and
//!   `lod_position` (the recent globe's level-of-detail patches, Plan B step 2) over every
//!   boundary vertex of the patches selected for cameras at the dive and above, against
//!   `timefly_core::globe::lod`, with a stand-in height through one call site as `globe.wesl`
//!   has, and checks every boundary segment is drawn bit for bit alike by the patches on both
//!   sides.
//! - `the_gpu_frame_time_is_measured_on_this_gpu` times frames of 0, 1, 4 and 16 busy full-screen
//!   passes with the game's `GpuTimer` (pass timestamps): positive, close to linear in the
//!   passes, and not inflated when frames run back to back (rivers and lakes Task 10).

use bevy::math::{DVec2, DVec3, Vec3};
use bevy::tasks::block_on;
use timefly::render_origin::RenderOrigin;
use timefly::terrain::material::{TerrainParams, patch_instances, terrain_buffer_bytes};
use timefly_core::deep_time::YearsBp;
use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::region::grid::{Field, RegionGrid, RegionSpec};
use timefly_core::region::{APRON_RES, APRON_SIZE_M, REGION_RES, REGION_SIZE_M};
use timefly_core::terrain::{
    LodSettings, Patch, blended_height_m, curvature_drop_m, morph_factor, morph_vertex,
    select_patches, surface_normal,
};
use wgpu::util::DeviceExt;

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

#[path = "region_gpu/clouds.rs"]
mod clouds;
#[path = "region_gpu/ecology.rs"]
mod ecology;
#[path = "region_gpu/foliage.rs"]
mod foliage;
#[path = "region_gpu/globe_lod.rs"]
mod globe_lod;
#[path = "region_gpu/ground.rs"]
mod ground;
#[path = "region_gpu/marks.rs"]
mod marks;
#[path = "region_gpu/morph.rs"]
mod morph;
#[path = "region_gpu/noise.rs"]
mod noise;
#[path = "region_gpu/parcels.rs"]
mod parcels;
#[path = "region_gpu/plants.rs"]
mod plants;
#[path = "region_gpu/settlements.rs"]
mod settlements;
#[path = "region_gpu/timings.rs"]
mod timings;
#[path = "region_gpu/water.rs"]
mod water;
#[path = "region_gpu/white_water.rs"]
mod white_water;

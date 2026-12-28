//! Functional core for Time Fly: pure Rust, no Bevy App/ECS, no runtime I/O or clocks. Immutable shipped tables may be cached.

pub mod aviation;
pub mod cell_map;
pub mod cube;
pub mod culture;
pub mod deep_time;
pub mod discoveries;
pub mod fauna;
pub mod flight;
pub mod formats;
pub mod geo;
pub mod geodynamics;
pub mod globe;
pub mod heavens;
pub mod hydrology;
pub mod landmarks;
pub mod landuse;
pub mod lookup;
pub mod maritime;
pub mod packed;
pub mod ranges;
pub mod region;
pub mod render_scale;
pub mod settlement;
pub mod sha256;
pub mod shore_walk;
pub mod spatial;
pub mod surface;
pub mod table_read;
pub mod terrain;
#[cfg(any(test, feature = "test-tables"))]
pub mod testkit;
pub mod transport;
pub mod vegetation;
pub mod voxel;
pub mod work;
pub mod works;

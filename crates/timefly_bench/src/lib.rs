//! Scrub, region, journey, and globe benchmarks plus offscreen capture.

pub(crate) use timefly_plants::plants;
pub(crate) use timefly_shell::{
    application, args, data, diagnostics, flight_input, fly_camera, globe, globe_flight, hydro,
    navigation, region, scatter, scene, terrain, time, voxel_bridge as voxel,
};

pub mod bench;

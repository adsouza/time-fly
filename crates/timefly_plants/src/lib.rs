//! Region vegetation plugin: procedural plant meshes, thinning, crowds, tiles, and obstacles.

pub(crate) use timefly_settlement_scene::settlement;
#[cfg(test)]
pub(crate) use timefly_shell::art;
pub(crate) use timefly_shell::{
    airports, application, boulders, creature, diagnostics, fly_camera, globe, gpu_table,
    landmarks, navigation, railways, region, render_origin, scatter, scene, spotting, terrain,
    textures, voxel_bridge as voxel, work,
};

pub mod plants;

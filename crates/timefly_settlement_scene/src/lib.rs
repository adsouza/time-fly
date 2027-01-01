//! Settlement streaming, pools, crowds, markers, and livestock scene plugin.

#[cfg(test)]
pub(crate) use timefly_shell::water;
pub(crate) use timefly_shell::{
    application, asset_retry, audio, clock, cloud, diagnostics, fly_camera, landmarks, landuse,
    people, railways, region, render_origin, scatter, scene, signs, spotting, swings, terrain,
    textures, work,
};

pub mod settlement;

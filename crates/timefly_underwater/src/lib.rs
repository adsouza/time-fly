//! Underwater (nymph mode) plugin: bed, growth, shipwrecks, canals, submerged animals, and fog.

pub(crate) use timefly_plants::plants;
#[cfg(test)]
pub(crate) use timefly_shell::region;
pub(crate) use timefly_shell::{
    application, landmarks, night, render_origin, scatter, scene, sky, spotting, terrain, water,
    wildlife_bridge,
};

pub mod underwater;

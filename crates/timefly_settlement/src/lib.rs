//! The settlements' building kits, apart from the ECS: the form meshes ([`meshes`]), the kit
//! families and their materials ([`kits`]), the finishes a building's walls and roof take
//! ([`finishes`]) and the kit textures' texels ([`textures`]).
//!
//! Pure builders over the core's settlement layouts: no systems, resources or entities. The
//! shell's `settlement` module places, streams and draws what these build, and packs the
//! textures into GPU arrays.

pub mod finishes;
pub mod kits;
pub mod meshes;
pub mod textures;

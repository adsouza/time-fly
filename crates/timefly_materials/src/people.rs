//! People's material: their colours are the vertices', their skin, hair and cloth a texture's.

use bevy_app::App;
use bevy_asset::{Asset, Handle, uuid_handle};
use bevy_image::Image;
use bevy_math::Vec4;
use bevy_mesh::MeshVertexBufferLayoutRef;
use bevy_pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
    MaterialPlugin, StandardMaterial,
};
use bevy_reflect::Reflect;
use bevy_render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy_shader::{Shader, ShaderRef};

/// `people.wesl`.
pub const PEOPLE_SHADER: Handle<Shader> = uuid_handle!("5d1f3b8a-90c7-4e62-b4a1-7c2e6f0d9b31");

pub type PersonMaterial = ExtendedMaterial<StandardMaterial, PersonExtension>;

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
#[bind_group_data(PersonKey)]
pub struct PersonExtension {
    /// x: the shade floor; the rest: the colour of the light where lamps light them and no sun
    /// does, else 0.
    #[uniform(100)]
    pub light: Vec4,
    /// A layer for each surface, as `timefly_texgen::people` packs them.
    #[texture(101, dimension = "2d_array")]
    #[sampler(102)]
    pub surfaces: Handle<Image>,
    /// The shop window they are seen through, for those behind one.
    #[uniform(103)]
    pub glass: Glass,
}

/// `people.wesl`'s `Glass`: nobody's, unless it has a width.
#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType, Reflect)]
pub struct Glass {
    /// Where the axes of the shop's room meet, and the middle of its window along the front.
    pub foot: Vec4,
    /// x, y: the x and z of the room's x axis, z: half the window's width.
    pub front: Vec4,
    /// As [`crate::settlement::ShopWindowLook::rect`].
    pub rect: Vec4,
}

/// Which pipeline draws someone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PersonKey {
    behind_glass: bool,
}

impl From<&PersonExtension> for PersonKey {
    fn from(person: &PersonExtension) -> Self {
        Self {
            behind_glass: person.glass.front.z > 0.0,
        }
    }
}

impl MaterialExtension for PersonExtension {
    fn fragment_shader() -> ShaderRef {
        PEOPLE_SHADER.into()
    }

    // As the animals' coats: a prepass would write the depth of what a fade leaves out.
    fn enable_prepass() -> bool {
        false
    }

    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if let Some(fragment) = &mut descriptor.fragment
            && key.bind_group_data.behind_glass
        {
            fragment.shader_defs.push("BEHIND_GLASS".into());
        }
        Ok(())
    }
}

/// Registers the people's material if not already added. Returns `true` if newly added.
pub fn register_person_material(app: &mut App) -> bool {
    if app.is_plugin_added::<MaterialPlugin<PersonMaterial>>() {
        return false;
    }
    app.add_plugins(MaterialPlugin::<PersonMaterial>::default());
    true
}

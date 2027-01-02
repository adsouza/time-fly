//! Waving flags on landmarks ([`timefly_landmarks::flags`]): groups each landmark's flags by
//! pattern, paints each unique pattern into a mipmapped procedural texture once, and animates the
//! cloth in the wind with `flag.wesl`.

use std::collections::HashMap;

use bevy::camera::visibility::RenderLayers;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use timefly_landmarks::flags::{self, Flag, Pattern};
use timefly_landmarks::models::Lod;
pub use timefly_materials::landmarks::{FLAG_SHADER, FlagExtension, FlagLook, FlagMaterial};

use crate::scene::{BOULDER_SHADE_FLOOR, TERRAIN_LAYER, full_sun_illumination};

/// Side length (px) of each procedural flag texture.
const TEXTURE_PX: u32 = 256;

/// A landmark's flag meshes, one per distinct pattern.
pub(super) type Drawn = Vec<(Pattern, Handle<Mesh>)>;

/// Cached flag materials, shared across every landmark with the same pattern.
#[derive(Default)]
pub(super) struct Looks(HashMap<Pattern, Handle<FlagMaterial>>);

/// Builds the flag material with an optional procedural pattern `texture`.
pub fn material(texture: Option<Handle<Image>>) -> FlagMaterial {
    FlagMaterial {
        base: StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: texture,
            perceptual_roughness: 0.90,
            reflectance: 0.16,
            double_sided: true,
            cull_mode: None,
            ..default()
        },
        extension: FlagExtension {
            look: FlagLook {
                cloth: Vec4::new(
                    BOULDER_SHADE_FLOOR * full_sun_illumination(),
                    0.075,
                    4.2,
                    0.085,
                ),
                wind: Vec4::new(0.28, 0.28, 0.06, 0.045),
            },
        },
    }
}

/// Groups `flags` by pattern (preserving first-seen order) and uploads one mesh per group.
pub(super) fn upload(flags: &[Flag], lod: Lod, wind: Vec2, meshes: &mut Assets<Mesh>) -> Drawn {
    let mut groups: Vec<(Pattern, Vec<&Flag>)> = Vec::new();
    for flag in flags {
        if let Some((_, list)) = groups.iter_mut().find(|(p, _)| *p == flag.pattern) {
            list.push(flag);
        } else {
            groups.push((flag.pattern.clone(), vec![flag]));
        }
    }
    groups
        .into_iter()
        .map(|(pattern, list)| (pattern, meshes.add(flags::mesh(&list, lod, wind))))
        .collect()
}

/// Spawns waving flag children on `parent`, lazily caching each pattern's material and texture.
pub(super) fn spawn(
    commands: &mut Commands,
    parent: Entity,
    drawn: Option<&Drawn>,
    looks: &mut Looks,
    materials: &mut Assets<FlagMaterial>,
    images: Option<&mut Assets<Image>>,
) {
    let Some(drawn) = drawn else { return };
    let mut images = images;
    for (pattern, mesh) in drawn {
        let handle = looks
            .0
            .entry(pattern.clone())
            .or_insert_with(|| {
                let texture = images.as_deref_mut().map(|imgs| {
                    let texels = flags::rasterize(pattern, TEXTURE_PX, TEXTURE_PX);
                    imgs.add(crate::signs::with_smaller_copies(texels, [TEXTURE_PX; 2]))
                });
                materials.add(material(texture))
            })
            .clone();
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(handle),
            NotShadowCaster,
            RenderLayers::layer(TERRAIN_LAYER),
            ChildOf(parent),
        ));
    }
}

/// Registers the flag shader and material plugin.
pub fn register(app: &mut App) {
    if !timefly_materials::landmarks::register_flag_material(app) {
        return;
    }
    let shader = Shader::from_wesl(
        include_str!("../../../timefly/assets/shaders/flag.wesl"),
        "embedded://timefly/flag.wesl",
    );
    let _ = app
        .world_mut()
        .resource_mut::<Assets<Shader>>()
        .insert(FLAG_SHADER.id(), shader);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shader_reads_the_look_it_is_given() {
        let wesl = include_str!("../../../timefly/assets/shaders/flag.wesl");
        for field in ["cloth", "wind"] {
            let field = format!("{field}: vec4<f32>,");
            assert!(wesl.contains(&field), "flag.wesl lacks `{field}`");
        }
        assert!(wesl.contains("@binding(100) var<uniform> look: FlagLook;"));
        assert!(wesl.contains("globals.time"), "the flag stands still");
    }
}

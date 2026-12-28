//! Fountains ([`timefly_landmarks::fountains`]): the jets' ribbons, thrown and lit by
//! `fountain.wesl`, whose show runs over and over while anyone is near enough to see it.

use bevy::camera::visibility::RenderLayers;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use timefly_landmarks::fountains::{self, Jet, Nozzle};
pub use timefly_materials::landmarks::{FOUNTAIN_SHADER, FountainLook, FountainMaterial};

use crate::scene::{TERRAIN_LAYER, full_sun_illumination};

/// A show and its rest (s): the shader's clock starts over each hour, a whole number of them.
const SHOW_S: f32 = 120.0;
/// White water in the sun (linear), against a white wall.
const WHITE: Vec3 = Vec3::new(0.93, 0.97, 1.0);

/// A jet's half width at the foot (m), how fast it widens (m/s), and how long its water is seen,
/// in times of its climb: an oarsman's falls all the way back, a tall jet's is mist before then.
fn shape(nozzle: Nozzle) -> [f32; 3] {
    match nozzle {
        Nozzle::Oarsman => [0.12, 0.12, 2.0],
        Nozzle::MiniShooter => [0.13, 0.17, 1.7],
        Nozzle::SuperShooter => [0.24, 0.26, 1.6],
        Nozzle::ExtremeShooter => [0.50, 0.42, 1.5],
        Nozzle::Fan => [0.012, 0.035, 2.05],
    }
}

/// The material every jet draws with.
pub fn material() -> FountainMaterial {
    let of = |nozzle: Nozzle| {
        let [wide, widens, seen] = shape(nozzle);
        Vec4::new(nozzle.reach_m(), wide, widens, seen)
    };
    FountainMaterial {
        look: FountainLook {
            oarsman: of(Nozzle::Oarsman),
            mini: of(Nozzle::MiniShooter),
            super_: of(Nozzle::SuperShooter),
            extreme: of(Nozzle::ExtremeShooter),
            fan: of(Nozzle::Fan),
            water: (WHITE * full_sun_illumination()).extend(SHOW_S),
        },
    }
}

/// A landmark's jets as drawn, if it has any.
pub(super) type Drawn = Option<(Handle<Mesh>, Handle<FountainMaterial>)>;

/// Uploads `jets`.
pub(super) fn upload(
    jets: &[Jet],
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<FountainMaterial>,
) -> Drawn {
    (!jets.is_empty()).then(|| (meshes.add(fountains::mesh(jets)), materials.add(material())))
}

/// Puts the jets on the landmark `parent`.
pub(super) fn spawn(commands: &mut Commands, parent: Entity, drawn: Option<&Drawn>) {
    if let Some(Some((mesh, material))) = drawn {
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            NotShadowCaster,
            RenderLayers::layer(TERRAIN_LAYER),
            ChildOf(parent),
        ));
    }
}

/// The shader and the material's render plugin.
pub fn register(app: &mut App) {
    if !timefly_materials::landmarks::register_fountain_material(app) {
        return;
    }
    let shader = Shader::from_wesl(
        include_str!("../../../timefly/assets/shaders/fountain.wesl"),
        "embedded://timefly/fountain.wesl",
    );
    let _ = app
        .world_mut()
        .resource_mut::<Assets<Shader>>()
        .insert(FOUNTAIN_SHADER.id(), shader);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shader_reads_the_look_it_is_given() {
        let wesl = include_str!("../../../timefly/assets/shaders/fountain.wesl");
        for field in ["oarsman", "mini", "super_", "extreme", "fan", "water"] {
            let field = format!("{field}: vec4<f32>,");
            assert!(wesl.contains(&field), "fountain.wesl lacks `{field}`");
        }
        assert!(wesl.contains("@binding(0) var<uniform> look: FountainLook;"));
        assert!(wesl.contains("globals.time"), "the water stands still");
    }

    #[test]
    fn a_whole_number_of_shows_fits_the_shaders_hour() {
        assert_eq!(3600.0 % SHOW_S, 0.0);
    }
}

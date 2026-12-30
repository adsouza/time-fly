//! The fires in the open homes: their flames, which flicker, their light on the room, which
//! flickers with them, and which homes have a chimney over
//! them.

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use timefly_core::geo::render_to_geo;
use timefly_core::region::grid::RegionGrid;
use timefly_core::settlement::chimneys::Winters;
use timefly_homes::build::Inside;
use timefly_homes::flames::{Flame, glow, tongues};
use timefly_homes::style::Flue;
use timefly_materials::firelight::{
    FirelightExtension, FirelightLook, FirelightMaterial, register_firelight_material,
};

/// How far (m) from the eye flames are drawn.
const DRAWN_M: f32 = 45.0;

/// How bright flames are against a camp's fire, which is seen in the open: any brighter and they
/// would be white in a dim room.
const GLOW: f32 = 0.6;

/// A flame of a fire indoors.
#[derive(Component)]
pub(in crate::settlement) struct Burning(Flame);

/// What a house there burns under its chimney, if it has one.
pub(super) fn flue(grid: &RegionGrid, chimney: bool) -> Option<Flue> {
    let winters = Winters::at(render_to_geo(grid.spec.center), grid.spec.snapshot.date());
    chimney.then(|| {
        if winters.nordic() {
            Flue::Stove
        } else {
            Flue::Hearth
        }
    })
}

/// The paint of what a fire lights, which does without its shader in a world without any.
pub(super) fn register(app: &mut App) {
    if app.world().contains_resource::<Assets<Shader>>() {
        register_firelight_material(
            app,
            include_str!("../../../../timefly/assets/shaders/firelight.wesl"),
        );
    }
    app.init_resource::<Assets<FirelightMaterial>>();
}

/// Which way the light in a home flickers: as its first fire's tallest flame does.
pub(super) fn way(inside: &Inside) -> Option<usize> {
    inside.flames.first().map(|f| f.kind)
}

/// `base` in a room that the fire with the flame `tallest` lights.
pub(super) fn firelit(base: StandardMaterial, tallest: &Flame) -> FirelightMaterial {
    let glow = glow(tallest);
    let [r, g, b] = glow.colour;
    FirelightMaterial {
        base,
        extension: FirelightExtension {
            look: FirelightLook {
                waves: glow
                    .waves
                    .map(|[turns, first, far]| Vec4::new(turns, first, far, 0.0)),
                colour: Vec4::new(r, g, b, 0.0),
            },
        },
    }
}

/// The tongues all flames are drawn as.
pub(super) struct Tongues(Vec<Handle<Mesh>>);

impl Tongues {
    pub fn new(meshes: &mut Assets<Mesh>) -> Self {
        Self(tongues().map(|m| meshes.add(m)).into())
    }

    /// Lights `flames` in the home `root`, made `gain` times as bright.
    pub fn light(
        &self,
        commands: &mut Commands,
        materials: &mut Assets<StandardMaterial>,
        (root, layers): (Entity, &RenderLayers),
        (flames, gain): (&[Flame], f32),
    ) {
        if flames.is_empty() {
            return;
        }
        let gain = GLOW * gain;
        let glow = materials.add(StandardMaterial {
            base_color: Color::linear_rgb(gain, gain, gain),
            unlit: true,
            ..default()
        });
        for flame in flames {
            commands.spawn((
                Mesh3d(self.0[flame.tongue()].clone()),
                MeshMaterial3d(glow.clone()),
                Transform::from_translation(flame.foot).with_scale(flame.scale(0.0)),
                Burning(*flame),
                VisibilityRange::abrupt(0.0, DRAWN_M),
                layers.clone(),
                NotShadowCaster,
                ChildOf(root),
            ));
        }
    }
}

/// Lets the flames flicker.
pub(super) fn burn(time: Res<Time<Virtual>>, mut flames: Query<(&Burning, &mut Transform)>) {
    let t = time.elapsed_secs();
    for (burning, mut at) in &mut flames {
        at.scale = burning.0.scale(t);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use timefly_settlement::test_support::flat_source_at;

    #[test]
    fn a_chimney_is_over_a_stove_in_the_north() {
        let of = |lat, lon, chimney| flue(&flat_source_at(lat, lon, 10.0).grid, chimney);
        assert_eq!(of(69.65, 18.96, true), Some(Flue::Stove), "Tromsø");
        assert_eq!(of(68.97, 33.09, true), Some(Flue::Stove), "Murmansk");
        assert_eq!(of(53.5, -2.2, true), Some(Flue::Hearth), "Manchester");
        assert_eq!(of(69.65, 18.96, false), None);
    }

    #[test]
    fn flames_flicker_as_time_goes_by() {
        let mut app = App::new();
        app.init_resource::<Time<Virtual>>()
            .add_systems(Update, burn);
        let flame = Flame {
            foot: Vec3::Y,
            size: Vec2::new(0.05, 0.3),
            kind: 2,
        };
        let one = app
            .world_mut()
            .spawn((Burning(flame), Transform::default()));
        let one = one.id();
        let mut high = || {
            let mut time = app.world_mut().resource_mut::<Time<Virtual>>();
            time.advance_by(Duration::from_millis(170));
            app.update();
            app.world().get::<Transform>(one).unwrap().scale.y
        };
        let (first, next) = (high(), high());
        assert!((first - next).abs() > 1e-3, "{first} {next}");
        assert!((0.15..0.45).contains(&first) && (0.15..0.45).contains(&next));
    }
}

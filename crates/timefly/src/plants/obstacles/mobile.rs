//! Solid parts of animated meshes. Bake bounds once, then use the last propagated
//! pose (the one on screen) before the next flight step. Camera culling must not
//! make things behind the fly disappear from physics.
use super::{OBSTACLE_REACH_M, Obstacle};
use crate::{fly_camera::FlyState, render_origin::RenderOrigin};
use bevy::{
    math::{DVec3, Mat3A},
    prelude::*,
};
use std::sync::Arc;

#[derive(Clone, Copy)]
struct Bounds {
    centre: Vec3,
    half: Vec3,
}

#[derive(Component, Clone)]
pub(crate) struct Body {
    parts: Arc<[Bounds]>,
    occupant: Option<DVec3>,
    previous: Option<(RenderOrigin, GlobalTransform)>,
}

impl Body {
    /// The procedural models use non-indexed triangle lists. Keep whole triangles
    /// together so a long face can't leave a hole between adjacent groups.
    pub(crate) fn grouped<const N: usize>(mesh: &Mesh, group: impl Fn(Vec3) -> usize) -> Self {
        Self::from_triangles::<N>(mesh, |[a, b, c]| group((a + b + c) / 3.))
    }

    pub(crate) fn from_triangles<const N: usize>(
        mesh: &Mesh,
        group: impl Fn([Vec3; 3]) -> usize,
    ) -> Self {
        let vertices = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        debug_assert!(mesh.indices().is_none());
        let mut limits = [(Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)); N];
        for tri in vertices.as_chunks::<3>().0 {
            let [a, b, c] = tri.map(Vec3::from);
            let (min, max) = &mut limits[group([a, b, c])];
            *min = min.min(a).min(b).min(c);
            *max = max.max(a).max(b).max(c);
        }
        let parts = limits
            .into_iter()
            .filter(|(min, _)| min.is_finite())
            .map(|(min, max)| Bounds {
                centre: (min + max) * 0.5,
                half: (max - min) * 0.5,
            })
            .collect();
        Self {
            parts,
            occupant: None,
            previous: None,
        }
    }

    /// Pooled parts may be reassigned without ever going through a hidden frame.
    /// Use the encounter's fixed site, independent of the animated pose.
    pub(crate) fn assign(&mut self, site: DVec3) {
        if self.occupant != Some(site) {
            self.occupant = Some(site);
            self.previous = None;
        }
    }

    pub(crate) fn publish(
        &mut self,
        origin: RenderOrigin,
        pose: GlobalTransform,
        out: &mut Vec<Obstacle>,
    ) {
        let previous = self.previous.replace((origin, pose));
        let axes = pose.affine().matrix3;
        let yaw = (-axes.x_axis.z).atan2(axes.x_axis.x);
        // Keep the horizontal heading exact. Project pitch, roll, parent scale
        // and shear into the upright box's axes, including on graded track.
        let local = Mat3A::from_rotation_y(-yaw) * axes;
        let projected =
            Mat3A::from_cols(local.x_axis.abs(), local.y_axis.abs(), local.z_axis.abs());
        for part in self.parts.iter() {
            let centre_m = origin.to_local(pose.transform_point(part.centre));
            let half_m = projected * part.half;
            let travel_m = previous.map_or(Vec3::ZERO, |(old_origin, old)| {
                (centre_m - old_origin.to_local(old.transform_point(part.centre))).as_vec3()
            });
            out.push(Obstacle::MovingBox {
                centre_m,
                half_m,
                yaw,
                travel_m,
            });
        }
    }
}

#[derive(Default, Resource)]
pub(super) struct Mobile(pub Vec<Obstacle>);

pub(super) fn collect(
    fly: Option<Res<FlyState>>,
    origin: Option<Res<RenderOrigin>>,
    mut bodies: Query<(&mut Body, &GlobalTransform, &InheritedVisibility)>,
    mut out: ResMut<Mobile>,
) {
    out.0.clear();
    let origin = origin.as_deref().copied().unwrap_or_default();
    // Allow for the length of a car and one hitch frame's travel before
    // filtering the individual boxes by footprint in with_moving.
    for (mut body, pose, visible) in &mut bodies {
        if visible.get()
            && fly.as_ref().is_some_and(|f| {
                origin
                    .to_local(pose.translation())
                    .distance_squared(f.pos_m)
                    < (OBSTACLE_REACH_M + 50.).powi(2)
            })
        {
            body.publish(origin, *pose, &mut out.0);
        } else {
            body.previous = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plants::obstacles::add_obstacle_systems;
    use bevy::math::DVec2;

    #[test]
    fn moving_boxes_follow_scale_rotation_rebasing_visibility_and_unload() {
        let mut app = App::new();
        add_obstacle_systems(&mut app);
        app.insert_resource(FlyState {
            pos_m: DVec3::new(502., 0., 0.),
            ..default()
        });
        let body = Body {
            parts: Arc::from([Bounds {
                centre: Vec3::X,
                half: Vec3::new(3., 1., 1.),
            }]),
            occupant: None,
            previous: None,
        };
        let pose = |x| {
            GlobalTransform::from(
                Transform::from_xyz(x, 0., 0.)
                    .with_scale(Vec3::splat(2.))
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
            )
        };
        let id = app
            .world_mut()
            .spawn((body, pose(500.), InheritedVisibility::VISIBLE))
            .id();
        app.update();
        let boxes = |a: &App| a.world().resource::<Mobile>().0.clone();
        assert!(boxes(&app)[0].holds(DVec3::new(500., 0., -7.), 0.1));
        assert!(!boxes(&app)[0].holds(DVec3::new(504., 0., -2.), 0.1));
        app.insert_resource(RenderOrigin {
            origin_m: DVec2::new(500., 0.),
        });
        app.world_mut().entity_mut(id).insert(pose(2.));
        app.update();
        assert!((boxes(&app)[0].travel_m() - DVec3::X * 2.).length() < 0.001);
        app.world_mut()
            .entity_mut(id)
            .insert(InheritedVisibility::HIDDEN);
        app.update();
        assert!(boxes(&app).is_empty());
        app.world_mut()
            .entity_mut(id)
            .insert((pose(10.), InheritedVisibility::VISIBLE));
        app.update();
        assert_eq!(boxes(&app)[0].travel_m(), DVec3::ZERO);
        app.world_mut()
            .entity_mut(id)
            .get_mut::<Body>()
            .unwrap()
            .assign(DVec3::X);
        app.world_mut().entity_mut(id).insert(pose(-10.));
        app.update();
        assert_eq!(boxes(&app)[0].travel_m(), DVec3::ZERO);
        app.world_mut().despawn(id);
        app.update();
        assert!(boxes(&app).is_empty());
    }
}

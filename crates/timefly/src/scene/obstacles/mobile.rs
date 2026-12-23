//! Solid parts of animated meshes. Rail uses the current car transform. Wildlife
//! uses the last animated pose from PostUpdate. Camera culling must not
//! make things behind the fly disappear from physics.
use super::{OBSTACLE_REACH_M, Obstacle};
use crate::application::flight::FlyEye;
use crate::render_origin::RenderOrigin;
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

    /// Boxes of these half sizes, one inside another about the entity's origin.
    pub(crate) fn boxes(halves: impl IntoIterator<Item = Vec3>) -> Self {
        Self {
            parts: halves
                .into_iter()
                .map(|half| Bounds {
                    centre: Vec3::ZERO,
                    half,
                })
                .collect(),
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
        sample_s: f32,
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
                sample_s,
            });
        }
    }
}

#[derive(Default, Resource)]
pub(crate) struct Mobile(pub Vec<Obstacle>);

/// A car transform is relative to the track anchor with an identity parent.
/// It is ready in Update, before global transform propagation.
#[derive(Component)]
pub(crate) struct TrackOrigin(pub bevy::math::DVec2);

type PosedBody<'a> = (
    &'a mut Body,
    &'a GlobalTransform,
    &'a InheritedVisibility,
    Option<(&'a TrackOrigin, &'a Transform, &'a Visibility)>,
);

pub(crate) fn collect(
    time: Option<Res<Time<Virtual>>>,
    mut last_delta: Local<f32>,
    fly: FlyEye,
    origin: Option<Res<RenderOrigin>>,
    mut bodies: Query<PosedBody>,
    mut out: ResMut<Mobile>,
) {
    let fly = fly.spot();
    out.0.clear();
    let render = origin.as_deref().copied().unwrap_or_default();
    let current_s = time.as_ref().map_or(0., |t| t.delta_secs());
    let previous_s = std::mem::replace(&mut *last_delta, current_s);
    // Allow for the length of a car and one hitch frame's travel before
    // filtering the individual boxes by footprint in with_moving.
    for (mut body, global, visible, rail) in &mut bodies {
        // Cable cars can enter a tunnel this step, before propagation.
        let (origin, pose, sample_s, shown) = match rail {
            Some((track, t, visibility)) => (
                RenderOrigin { origin_m: track.0 },
                GlobalTransform::from(*t),
                current_s,
                *visibility != Visibility::Hidden,
            ),
            None => (render, *global, previous_s, visible.get()),
        };
        if shown
            && fly.as_ref().is_some_and(|f| {
                origin
                    .to_local(pose.translation())
                    .distance_squared(f.pos_m)
                    < (OBSTACLE_REACH_M + 50.).powi(2)
            })
        {
            body.publish(origin, pose, sample_s, &mut out.0);
        } else {
            body.previous = None;
        }
    }
}

/// Keep the lower left and right limbs separate, and split the rest along
/// the animal's long axis. In particular a stretched neck or a trailing tail
/// should not block the whole space underneath it. Tiny details use one box.
pub(crate) fn animal_body(mesh: &Mesh) -> Body {
    let (lo, hi) = mesh
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .unwrap()
        .as_float3()
        .unwrap()
        .iter()
        .fold((Vec3::MAX, Vec3::MIN), |(a, b), &p| {
            (a.min(p.into()), b.max(p.into()))
        });
    let span = hi - lo;
    if span.max_element() < 0.4 {
        return Body::grouped::<1>(mesh, |_| 0);
    }
    Body::from_triangles::<14>(mesh, |[a, b, c]| {
        let p = (a + b + c) / 3.;
        let x = ((p.x - lo.x) / span.x.max(0.001)).clamp(0., 0.999);
        // A hip-to-knee triangle can have its centre above the belly.
        // Classify by the lowest vertex so the knee never expands a torso box.
        if a.y.min(b.y).min(c.y) < lo.y + span.y * 0.38 {
            (x * 4.) as usize * 2 + usize::from(p.z > (lo.z + hi.z) * 0.5)
        } else {
            8 + (x * 6.) as usize
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fly_camera::FlyState;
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
        let mut time = Time::<Virtual>::default();
        time.advance_by(std::time::Duration::from_millis(200));
        app.insert_resource(time);
        app.update();
        let boxes = |a: &App| a.world().resource::<Mobile>().0.clone();
        assert!(boxes(&app)[0].holds(DVec3::new(500., 0., -7.), 0.1));
        assert!(!boxes(&app)[0].holds(DVec3::new(504., 0., -2.), 0.1));
        app.insert_resource(RenderOrigin {
            origin_m: DVec2::new(500., 0.),
        });
        app.world_mut()
            .resource_mut::<Time<Virtual>>()
            .advance_by(std::time::Duration::from_millis(10));
        app.world_mut().entity_mut(id).insert(pose(2.));
        app.update();
        assert!((boxes(&app)[0].travel_m() - DVec3::X * 2.).length() < 0.001);
        assert!((boxes(&app)[0].velocity_mps().x - 10.).abs() < 0.001);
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
        // The car's fresh local transform wins over a stale global one.
        app.world_mut().entity_mut(id).insert((
            TrackOrigin(DVec2::new(490., 0.)),
            Visibility::Inherited,
            Transform::from_xyz(4., 0., 0.),
        ));
        app.update();
        assert_eq!(boxes(&app)[0].anchor().x, 495.);
        app.world_mut()
            .entity_mut(id)
            .insert(Transform::from_xyz(4.5, 0., 0.));
        app.update();
        assert!((boxes(&app)[0].velocity_mps().x - 50.).abs() < 0.001);
        app.world_mut().entity_mut(id).insert(Visibility::Hidden);
        app.update();
        assert!(boxes(&app).is_empty());
        app.world_mut().despawn(id);
        app.update();
        assert!(boxes(&app).is_empty());
    }
}

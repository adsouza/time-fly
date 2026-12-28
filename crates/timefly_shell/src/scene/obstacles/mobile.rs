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
pub struct Bounds {
    pub centre: Vec3,
    pub half: Vec3,
}

#[derive(Component, Clone)]
pub struct Body {
    pub parts: Arc<[Bounds]>,
    pub occupant: Option<DVec3>,
    pub previous: Option<(RenderOrigin, GlobalTransform)>,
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
    pub fn boxes(halves: impl IntoIterator<Item = Vec3>) -> Self {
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
    pub fn assign(&mut self, site: DVec3) {
        if self.occupant != Some(site) {
            self.occupant = Some(site);
            self.previous = None;
        }
    }

    pub fn publish(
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
pub struct Mobile(pub Vec<Obstacle>);

/// A car transform is relative to the track anchor with an identity parent. The anchor is at sea
/// level, so the transform holds the car's height.
/// It is ready in Update, before global transform propagation.
#[derive(Component)]
pub struct TrackOrigin(pub bevy::math::DVec2);

type PosedBody<'a> = (
    &'a mut Body,
    &'a GlobalTransform,
    &'a InheritedVisibility,
    Option<(&'a TrackOrigin, &'a Transform, &'a Visibility)>,
);

pub fn collect(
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
pub fn animal_body(mesh: &Mesh) -> Body {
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

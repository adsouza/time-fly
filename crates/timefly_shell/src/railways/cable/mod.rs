//! ECS component wrapper and motion system around [`timefly_railways::cable`].
use bevy::prelude::*;
#[cfg(test)]
use timefly_railways::cable::Kind;
pub(super) use timefly_railways::cable::{Car as Inner, body_group, collect};

#[derive(Component, Deref, DerefMut)]
pub(super) struct Car(pub(super) Inner);

/// Short sections follow the grade of the funicular without filling the
/// space under its uphill end with a single upright box.
pub(super) fn body(mesh: &Mesh) -> crate::scene::obstacles::mobile::Body {
    crate::scene::obstacles::mobile::Body::grouped::<9>(mesh, body_group)
}

pub(super) fn move_cars(
    time: Res<Time<Virtual>>,
    mut cars: Query<(&Car, &mut Transform, &mut Visibility)>,
) {
    for (car, mut transform, mut visibility) in &mut cars {
        let (pose, hidden) = car.pose(time.elapsed_secs_f64());
        *transform = pose;
        *visibility = if hidden {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::DVec3;

    #[test]
    fn cable_car_collision_covers_the_cabin_and_stops_at_the_ends() {
        for kind in [Kind::Funicular, Kind::California, Kind::Hyde, Kind::Mason] {
            let car = Inner::new(
                kind,
                1,
                timefly_railways::cable::Path {
                    knots: vec![(0., Vec3::ZERO, false), (10., Vec3::X * 10., false)],
                },
                None,
            );
            let mut boxes = vec![];
            body(&car.mesh()).publish(default(), GlobalTransform::IDENTITY, 0., &mut boxes);
            let solid = |x| boxes.iter().any(|o| o.holds(DVec3::new(x, 1.5, 0.), 0.1));
            assert!(solid(0.) && !solid(5.), "{kind:?}");
        }
    }
}

//! Long steps can travel beyond the cache before its next rebuild. Query
//! loaded structures along the intended path and include them in trace replay.
use super::{FLY_RADIUS_M, FlyInput, FlyState, MAX_STEP_S, bounce_share, fly_wish};
use crate::scene::obstacles::{
    BoxObstacles, LandmarkObstacles, MAX_OBSTACLES, OBSTACLE_REACH_M, OBSTACLE_REBUILD_M,
    SubwayObstacles, SurveyObstacles, Underground,
};
use bevy::ecs::system::SystemParam;
use bevy::math::DVec3;
use bevy::prelude::*;
use std::borrow::Cow;
use timefly_core::flight::obstacles::Obstacle;

#[derive(SystemParam)]
pub(crate) struct FlightPath<'w, 's> {
    chunks: Query<'w, 's, &'static SurveyObstacles>,
    buildings: Option<Res<'w, BoxObstacles>>,
    landmarks: Option<Res<'w, LandmarkObstacles>>,
    subway: Option<Res<'w, SubwayObstacles>>,
    pub(crate) underground: Option<Res<'w, Underground>>,
}

impl FlightPath<'_, '_> {
    /// The wall of a subway car, `half_m` wide, that is at `there` now.
    pub(super) fn car_wall(&self, there: DVec3, half_m: Vec3) -> Option<Obstacle> {
        let same = |o: &&Obstacle| {
            matches!(o, Obstacle::OrientedBox { centre_m, half_m: half, .. }
                if *half == half_m && centre_m.distance(there) < 0.2)
        };
        let walls = SubwayObstacles::cars(self.subway.as_deref(), true);
        walls.iter().find(same).copied()
    }

    pub(crate) fn obstacles<'a>(
        &self,
        near: &'a [Obstacle],
        fly: &FlyState,
        input: &FlyInput,
        ground: &impl Fn(f64, f64) -> f64,
    ) -> Cow<'a, [Obstacle]> {
        if SubwayObstacles::is_shut_in(self.subway.as_deref()) {
            // What is by it is the car it is in.
            return Cow::Borrowed(near);
        }
        let from = fly.pos_m;
        let dt = input.dt_s.clamp(0., MAX_STEP_S);
        let bounce = fly.bounce.as_dvec3()
            * f64::from(bounce_share(fly.since_bounce_s, fly.since_bounce_s + dt));
        let velocity = fly_wish(fly, input, ground).velocity;
        let to = from + (velocity + bounce) * f64::from(dt);
        let radius = f64::from(FLY_RADIUS_M);
        let reach = from.xz().distance(to.xz()) + radius;
        if reach < OBSTACLE_REACH_M - OBSTACLE_REBUILD_M && near.len() < MAX_OBSTACLES {
            return Cow::Borrowed(near);
        }

        let low = from.y.min(to.y) - radius;
        // Under the ground, nothing that stands on it is on the way.
        let below = Underground::holds(self.underground.as_deref(), from);
        let chunks = self.chunks.iter().filter(|c| {
            !below
                && c.top_m >= low
                && from.xz().min(to.xz()).cmple(c.hi).all()
                && from.xz().max(to.xz()).cmpge(c.lo).all()
        });
        let extra = chunks
            .flat_map(|c| &c.obstacles)
            .chain(
                self.buildings
                    .iter()
                    .filter(|_| !below)
                    .flat_map(|b| b.iter()),
            )
            .chain(self.landmarks.iter().flat_map(|l| &l.0))
            .chain(SubwayObstacles::of(self.subway.as_deref(), below))
            .chain(SubwayObstacles::cars(self.subway.as_deref(), below));
        let mut list = Cow::Borrowed(near);
        for o in extra {
            if o.top_m() >= low
                && o.ground_distance_within(from.xz(), reach).is_some()
                && o.sweep(from, to, radius).is_some()
                && !list.contains(o)
            {
                list.to_mut().push(*o);
            }
        }
        if let Cow::Owned(ref mut all) = list
            && all.len() > MAX_OBSTACLES
        {
            // Contacts on the path win over scenery beside the start of the step.
            all.sort_by_cached_key(|o| {
                o.sweep(from + o.travel_m(), to, radius)
                    .unwrap_or(2.)
                    .to_bits()
            });
            all.truncate(MAX_OBSTACLES);
        }
        list
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fly_camera::fly_step_reporting;
    use crate::scene::obstacles::with_moving;
    use bevy::ecs::system::SystemState;
    use bevy::math::DVec3;

    #[test]
    fn a_long_step_stops_at_a_surveyed_tower_beyond_the_cache() {
        let mut world = World::new();
        let tower = Obstacle::Slab {
            top: [
                Vec3::new(52., 350., -5.),
                Vec3::new(52., 350., 5.),
                Vec3::new(58., 350., 0.),
            ],
            bottom: timefly_core::flight::obstacles::SlabBottom::Foundation(0.),
        };
        world.spawn(SurveyObstacles::new(vec![tower]));
        let mut state = SystemState::<FlightPath>::new(&mut world);
        let path = state.get(&world).unwrap();
        let fly = FlyState {
            pos_m: DVec3::Y * 300.,
            ..default()
        };
        let input = FlyInput {
            move_local: Vec3::X,
            dt_s: 0.25,
            look_delta: Vec2::ZERO,
            turn: 0.,
            min_descent_mps: 0.,
            scroll_climb: 0.,
            scroll_forward: 0.,
            confined: false,
            indoors: false,
            keep_tilt: false,
        };
        let ground = |_, _| 0.;
        let obstacles = path.obstacles(&[], &fly, &input, &ground);
        let (end, hit) = fly_step_reporting(fly, input, ground, &obstacles);
        assert!(hit.is_some() && end.pos_m.x < 52.);
    }

    #[test]
    fn a_passing_car_survives_the_cap_even_when_its_final_pose_is_farther_away() {
        let car = Obstacle::MovingBox {
            centre_m: DVec3::new(9., 2., 0.),
            half_m: Vec3::ONE,
            yaw: 0.,
            travel_m: Vec3::X * 16.,
            sample_s: 0.25,
        };
        let scenery = Obstacle::Sphere {
            centre_m: DVec3::new(4., 0., 0.),
            radius_m: 1.,
        };
        let found = with_moving(&vec![scenery; MAX_OBSTACLES], &[car], DVec3::Y * 2.);
        assert_eq!(found.len(), MAX_OBSTACLES);
        assert_eq!(found[0], car);
    }
}

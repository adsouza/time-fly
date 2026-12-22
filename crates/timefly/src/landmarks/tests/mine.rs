//! The fly in a mine: the salt cathedral under the hill it lies in, flown with the steps and the
//! chase camera of the game.
use super::*;
use crate::application::position::FlyAltitude;
use crate::creature::FlyPose;
use crate::fly_camera::{FlyChase, FlyInput, apply_fly, fly_step};
use crate::fly_camera::{FlyState, flight_surface_m};
use crate::render_origin::RenderOrigin;
use crate::scene::obstacles::NearObstacles;
use crate::terrain::tests::scene::region;
use std::sync::Arc;
use timefly_core::terrain::LodSettings;

const ID: &str = "zipaquira-salt-cathedral";
const DT: std::time::Duration = std::time::Duration::from_millis(100);

/// The hill as the game's own bake has it: it climbs a tenth of the way west.
fn hill() -> Arc<RegionGrid> {
    region(5.0188, -74.0098, 2026, |x, _| (2_694.0 - 0.1 * x) as f32)
}

struct Visit {
    app: App,
    grid: Arc<RegionGrid>,
    mine: Placed,
    base_m: f64,
}

impl Visit {
    /// The region with the fly at the model's point `at`.
    fn new(at: Vec3) -> Self {
        let grid = hill();
        let (mut app, mine) = app_in(&grid, ID);
        let base_m = seat(&grid, &LodSettings::region(), &mine).0;
        app.init_resource::<NearObstacles>()
            .init_resource::<RenderOrigin>()
            .init_resource::<FlyChase>()
            .init_resource::<FlyPose>()
            .init_resource::<FlyAltitude>()
            .init_resource::<FlyState>()
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(DT))
            .add_systems(Update, (publish, apply_fly).chain().after(sync));
        let mut visit = Self {
            app,
            grid,
            mine,
            base_m,
        };
        let at = visit.world(at);
        fly_to(&mut visit.app, at.x, at.y, at.z);
        visit.app.update();
        visit
    }

    fn world(&self, p: Vec3) -> DVec3 {
        let g = self.mine.point(f64::from(p.x), f64::from(p.z));
        DVec3::new(g.x, self.base_m + f64::from(p.y), g.y)
    }

    fn at(&self) -> DVec3 {
        self.app.world().resource::<FlyState>().pos_m
    }

    fn underground(&self) -> bool {
        Underground::holds(Some(self.app.world().resource::<Underground>()), self.at())
    }

    /// One frame with the fly turned to `to` and flying at it.
    fn step(&mut self, to: DVec3) {
        let mut fly = *self.app.world().resource::<FlyState>();
        let d = to - fly.pos_m;
        fly.yaw = (-d.x).atan2(-d.z) as f32;
        let steep = (d.y / d.xz().length().max(0.5)).clamp(-1.0, 1.0) as f32;
        let world = self.app.world();
        let settings = LodSettings::region();
        let next = fly_step(
            fly,
            FlyInput {
                move_local: Vec3::new(0.0, steep, -1.0),
                scroll_climb: 0.0,
                look_delta: Vec2::ZERO,
                turn: 0.0,
                min_descent_mps: 0.0,
                dt_s: DT.as_secs_f32(),
                confined: true,
            },
            Underground::floor_from(world.get_resource(), fly.pos_m, |x, z| {
                flight_surface_m(&self.grid, &settings, x, z)
            }),
            &world.resource::<NearObstacles>().0,
        );
        *self.app.world_mut().resource_mut::<FlyState>() = next;
        self.app.update();
    }

    /// Flies to the model's point `to`, checking the camera on the way.
    fn fly(&mut self, to: Vec3) {
        let goal = self.world(to);
        for _ in 0..6_000 {
            if self.at().distance(goal) < 1.0 {
                return;
            }
            self.step(goal);
            if self.underground() {
                self.check_eye(to);
            }
        }
        panic!("stuck at {} on the way to {goal} ({to})", self.at());
    }

    /// The camera stays in the mine, or in the open before its mouth, and near the fly.
    fn check_eye(&mut self, to: Vec3) {
        let camera = self
            .app
            .world()
            .resource::<crate::application::view::DrawnRegion>()
            .camera;
        let drawn = self
            .app
            .world()
            .get::<Transform>(camera)
            .unwrap()
            .translation;
        let eye = self.app.world().resource::<RenderOrigin>().to_local(drawn);
        let rooms = &self.app.world().resource::<Underground>().0;
        let mouth = self.world(Vec3::new(18.0, 0.0, 0.0));
        let outside = (eye - mouth).dot((self.world(Vec3::ZERO) - mouth).normalize()) > 0.0;
        assert!(
            outside || rooms.contains(eye),
            "the eye at {eye}, the fly at {}, to {to}",
            self.at()
        );
        assert!(eye.distance(self.at()) < 12.0, "{eye} {}", self.at());
    }
}

/// What the plants' system hands the fly in a mine: the landmarks' boxes alone.
fn publish(boxes: Res<LandmarkObstacles>, mut near: ResMut<NearObstacles>) {
    near.0.clone_from(&boxes.0);
}

#[test]
fn the_fly_goes_in_by_the_mouth_to_the_great_cross_and_comes_out_again() {
    let mut visit = Visit::new(Vec3::new(-20.0, 4.0, 0.0));
    assert!(!visit.underground());
    let way = [
        Vec3::new(10.0, 3.0, 0.0),
        Vec3::new(200.0, -4.0, 0.0),
        Vec3::new(400.0, -12.0, 0.0),
        Vec3::new(438.0, -11.5, 0.0),
        Vec3::new(500.0, -20.0, 0.0),
    ];
    for to in way {
        visit.fly(to);
    }
    let hill = flight_surface_m(
        &visit.grid,
        &LodSettings::region(),
        visit.at().x,
        visit.at().z,
    );
    assert!(visit.at().y < hill - 50.0, "{} under {hill}", visit.at());
    for to in way.into_iter().rev() {
        visit.fly(to);
    }
    visit.fly(Vec3::new(-20.0, 6.0, 0.0));
    assert!(!visit.underground());
}

#[test]
fn a_dive_onto_the_hill_never_ends_in_the_mine() {
    let over = Vec3::new(470.0, 120.0, 0.0);
    let mut visit = Visit::new(over);
    let below = visit.world(over.with_y(-20.0));
    for _ in 0..600 {
        visit.step(below);
        assert!(!visit.underground(), "{}", visit.at());
    }
    let p = visit.at();
    let hill = flight_surface_m(&visit.grid, &LodSettings::region(), p.x, p.z);
    assert!(p.y >= hill, "{p} on {hill}");
}

/// The terrain leaves the tunnel's mouth open just where the rooms begin, and the hill covers the
/// rest of the mine.
#[test]
fn the_hill_opens_at_the_mouth_and_covers_the_halls() {
    let visit = Visit::new(Vec3::new(0.0, 4.0, 0.0));
    let settings = LodSettings::region();
    let mouth = timefly_landmarks::mouth(&visit.grid, &settings, &visit.mine).expect("a mouth");
    let rooms = &visit.app.world().resource::<Underground>().0;
    for e in mouth.ends {
        println!("mouth end {e}");
    }
    assert!(rooms.contains(mouth.ends[0].lerp(mouth.ends[1], 0.9) + DVec3::Y * 2.0));
    let mut thinnest = f64::INFINITY;
    for room in &rooms.0 {
        for i in 0..=20 {
            let p = room.ends[0].lerp(room.ends[1], f64::from(i) / 20.0);
            let hill = flight_surface_m(&visit.grid, &settings, p.x, p.z);
            let cover = hill - p.y - room.height_m;
            if p.distance(visit.world(Vec3::new(20.0, 0.0, 0.0))) > 60.0 {
                thinnest = thinnest.min(cover);
            }
        }
    }
    println!("the thinnest rock past the first 60 m: {thinnest:.1} m");
    assert!(thinnest > 1.5, "{thinnest}");
}

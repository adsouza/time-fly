//! The fly inside the Great Pyramid of Khufu across all three historical eras, flown with the
//! game's real steps, collision resolution, and chase camera.
use super::*;
use crate::application::position::FlyAltitude;
use crate::creature::FlyPose;
use crate::fly_camera::{FlyChase, FlyInput, FlyState, apply_fly, flight_surface_m, fly_step};
use crate::render_origin::RenderOrigin;
use crate::scene::obstacles::NearObstacles;
use crate::terrain::testkit::region;
use std::sync::Arc;
use timefly_core::terrain::LodSettings;

const DT: std::time::Duration = std::time::Duration::from_millis(100);
const LAT: f64 = 29.9791714;
const LON: f64 = 31.1342156;
const Z_MAIN: f32 = 7.3;

fn plateau(year: i32) -> Arc<RegionGrid> {
    region(LAT, LON, year, |_, _| 60.0)
}

struct Visit {
    app: App,
    grid: Arc<RegionGrid>,
    khufu: Placed,
    base_m: f64,
    mouth_x: f32,
}

impl Visit {
    fn new(year: i32, at: Vec3) -> Self {
        let grid = plateau(year);
        let (mut app, khufu) = app_in(&grid, "giza-khufu");
        let base_m = seat(&grid, &LodSettings::region(), &khufu).0;
        app.init_resource::<NearObstacles>()
            .init_resource::<RenderOrigin>()
            .init_resource::<FlyChase>()
            .init_resource::<FlyPose>()
            .init_resource::<FlyAltitude>()
            .init_resource::<FlyState>()
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(DT))
            .add_systems(Update, (publish, apply_fly).chain().after(sync));
        let mouth_x = if year >= 1356 { 98.0 } else { 99.6 };
        let mut visit = Self {
            app,
            grid,
            khufu,
            base_m,
            mouth_x,
        };
        let pos = visit.world(at);
        fly_to(&mut visit.app, pos.x, pos.y, pos.z);
        visit.app.update();
        visit
    }

    fn world(&self, p: Vec3) -> DVec3 {
        let g = self.khufu.point(f64::from(p.x), f64::from(p.z));
        DVec3::new(g.x, self.base_m + f64::from(p.y), g.y)
    }

    fn at(&self) -> DVec3 {
        self.app.world().resource::<FlyState>().pos_m
    }

    fn underground(&self) -> bool {
        Underground::holds(Some(self.app.world().resource::<Underground>()), self.at())
    }

    fn step(&mut self, to: DVec3) {
        let mut fly = *self.app.world().resource::<FlyState>();
        let d = to - fly.pos_m;
        if d.xz().length_squared() > 1e-4 {
            fly.yaw = (-d.x).atan2(-d.z) as f32;
        }
        let world = self.app.world();
        let settings = LodSettings::region();
        let floor = Underground::floor_from(world.get_resource(), fly.pos_m, |x, z| {
            flight_surface_m(&self.grid, &settings, x, z)
        });
        let agl = (fly.pos_m.y - floor(fly.pos_m.x, fly.pos_m.z)) as f32;
        let step_m = f64::from(crate::fly_camera::fly_speed(agl) * DT.as_secs_f32()).max(0.01);
        let climb_cap = timefly_core::flight::speed::vertical_speed_multiple(f64::from(agl));
        let ahead = (d.xz().length() / step_m).min(1.0) as f32;
        let steep = (d.y / step_m).clamp(-climb_cap, climb_cap) as f32;
        let next = fly_step(
            fly,
            FlyInput {
                move_local: Vec3::new(0.0, steep, -ahead),
                scroll_climb: 0.0,
                scroll_forward: 0.0,
                look_delta: Vec2::ZERO,
                turn: 0.0,
                min_descent_mps: 0.0,
                dt_s: DT.as_secs_f32(),
                confined: true,
                indoors: self.underground(),
                keep_tilt: false,
            },
            floor,
            &world.resource::<NearObstacles>().0,
        );
        *self.app.world_mut().resource_mut::<FlyState>() = next;
        self.app.update();
    }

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
        let rooms = &self.app.world().resource::<Underground>().mines;
        let outside = (eye - self.world(Vec3::new(self.mouth_x, 18.2, Z_MAIN)))
            .dot(self.world(Vec3::X) - self.world(Vec3::ZERO))
            > 0.0;
        assert!(
            outside || rooms.contains(eye),
            "eye escaped at {eye}, fly at {}, heading to {to}",
            self.at()
        );
        assert!(eye.distance(self.at()) < 45.0, "{eye} {}", self.at());
    }
}

fn publish(boxes: Res<LandmarkObstacles>, mut near: ResMut<NearObstacles>) {
    near.0.clone_from(&boxes.0);
}

#[test]
fn fly_explores_khufu_via_original_entrance_in_all_three_eras() {
    for (year, x_out) in [(26, 118.0), (1026, 118.0), (2026, 116.0)] {
        let mut visit = Visit::new(year, Vec3::new(x_out, 18.2, Z_MAIN));
        assert!(!visit.underground(), "{year}");
        let way = [
            Vec3::new(92.0, 18.2, Z_MAIN),
            Vec3::new(72.5, 8.45, Z_MAIN),
            Vec3::new(68.0, 8.45, Z_MAIN),
            Vec3::new(40.0, 22.45, Z_MAIN),
            Vec3::new(38.0, 22.45, Z_MAIN),
            Vec3::new(5.5, 22.45, Z_MAIN),
            Vec3::new(3.5, 22.2, Z_MAIN),
            Vec3::new(0.0, 22.5, 5.4),
            Vec3::new(3.5, 22.2, Z_MAIN),
            Vec3::new(5.5, 22.45, Z_MAIN),
            Vec3::new(38.0, 22.45, Z_MAIN),
            Vec3::new(38.0, 25.4, Z_MAIN),
            Vec3::new(36.0, 25.4, Z_MAIN),
            Vec3::new(-2.0, 44.4, Z_MAIN),
            Vec3::new(-3.2, 44.4, Z_MAIN),
            Vec3::new(-8.2, 44.4, Z_MAIN),
            Vec3::new(-15.1, 44.6, Z_MAIN),
            Vec3::new(-15.1, 44.6, 3.0),
        ];
        for &to in &way {
            visit.fly(to);
        }
        assert!(visit.underground(), "{year} inside King's Chamber");
        for &to in way.iter().rev() {
            visit.fly(to);
        }
        visit.fly(Vec3::new(x_out, 18.2, Z_MAIN));
        assert!(!visit.underground(), "{year} exited");
    }
}

#[test]
fn fly_enters_via_mamun_tunnel_in_forced_and_modern_eras() {
    for (year, x_out) in [(1026, 120.0), (2026, 118.0)] {
        let mut visit = Visit::new(year, Vec3::new(x_out, 8.45, 0.0));
        visit.mouth_x = if year >= 1356 { 105.5 } else { 107.0 };
        let way = [
            Vec3::new(70.2, 8.45, 0.0),
            Vec3::new(70.2, 8.45, Z_MAIN),
            Vec3::new(68.0, 8.45, Z_MAIN),
            Vec3::new(40.0, 22.45, Z_MAIN),
        ];
        for &to in &way {
            visit.fly(to);
        }
        assert!(visit.underground(), "{year}");
        for &to in way.iter().rev() {
            visit.fly(to);
        }
        visit.fly(Vec3::new(x_out, 8.45, 0.0));
        assert!(!visit.underground(), "{year}");
    }
}

#[test]
fn dive_onto_khufu_exterior_never_enters_the_interior() {
    for (x, z) in [(0.0, 0.0), (40.0, 30.0), (-40.0, -30.0)] {
        let mut visit = Visit::new(2026, Vec3::new(x, 200.0, z));
        let below = visit.world(Vec3::new(x, 10.0, z));
        for _ in 0..600 {
            visit.step(below);
            assert!(!visit.underground(), "{x},{z}: {}", visit.at());
        }
    }
}

#[test]
fn fly_loops_subterranean_chamber_and_well_shaft() {
    for (year, x_out) in [(26, 118.0), (2026, 116.0)] {
        let mut visit = Visit::new(year, Vec3::new(x_out, 18.2, Z_MAIN));
        let way = [
            Vec3::new(92.0, 18.2, Z_MAIN),
            Vec3::new(72.5, 8.45, Z_MAIN),
            Vec3::new(70.2, 8.45, Z_MAIN),
            Vec3::new(70.2, 4.8, Z_MAIN),
            Vec3::new(68.0, 4.8, Z_MAIN),
            Vec3::new(39.5, -9.45, Z_MAIN),
            Vec3::new(38.0, -9.45, Z_MAIN),
            Vec3::new(36.5, -9.45, Z_MAIN),
            Vec3::new(7.0, -24.2, Z_MAIN),
            Vec3::new(4.2, -24.2, Z_MAIN),
            Vec3::new(0.0, -23.6, 5.0),
            Vec3::new(-4.0, -24.2, 4.0),
            Vec3::new(-16.5, -24.2, 4.0),
        ];
        for &to in &way {
            visit.fly(to);
        }
        assert!(visit.underground(), "{year} subterranean");
        assert!(
            visit.at().y < visit.base_m - 20.0,
            "{year}: y={} base={}",
            visit.at().y,
            visit.base_m
        );
        // Return via Well Shaft -> Grotto -> Grand Gallery landing -> King's Chamber -> exit.
        let up_well = [
            Vec3::new(-4.0, -24.2, 4.0),
            Vec3::new(0.0, -23.6, 5.0),
            Vec3::new(4.2, -24.2, Z_MAIN),
            Vec3::new(7.0, -24.2, Z_MAIN),
            Vec3::new(36.5, -9.45, Z_MAIN),
            Vec3::new(38.0, -9.45, Z_MAIN),
            Vec3::new(38.0, -9.45, 2.0),
            Vec3::new(38.0, 4.0, 2.0),
            Vec3::new(38.0, 4.0, 0.0),
            Vec3::new(38.0, 4.0, 2.0),
            Vec3::new(38.0, 22.45, 2.0),
            Vec3::new(38.0, 22.45, Z_MAIN),
            Vec3::new(38.0, 25.4, Z_MAIN),
            Vec3::new(36.0, 25.4, Z_MAIN),
            Vec3::new(-2.0, 44.4, Z_MAIN),
            Vec3::new(-3.2, 44.4, Z_MAIN),
            Vec3::new(-8.2, 44.4, Z_MAIN),
            Vec3::new(-15.1, 44.6, Z_MAIN),
            Vec3::new(-15.1, 44.6, 3.0),
        ];
        for &to in &up_well {
            visit.fly(to);
        }
        assert!(visit.underground(), "{year} King's Chamber");
        let exit = [
            Vec3::new(-15.1, 44.6, Z_MAIN),
            Vec3::new(-8.2, 44.4, Z_MAIN),
            Vec3::new(-3.2, 44.4, Z_MAIN),
            Vec3::new(-2.0, 44.4, Z_MAIN),
            Vec3::new(36.0, 25.4, Z_MAIN),
            Vec3::new(38.0, 25.4, Z_MAIN),
            Vec3::new(38.0, 22.45, Z_MAIN),
            Vec3::new(40.0, 22.45, Z_MAIN),
            Vec3::new(68.0, 8.45, Z_MAIN),
            Vec3::new(72.5, 8.45, Z_MAIN),
            Vec3::new(92.0, 18.2, Z_MAIN),
            Vec3::new(x_out, 18.2, Z_MAIN),
        ];
        for &to in &exit {
            visit.fly(to);
        }
        assert!(!visit.underground(), "{year} exited");
    }
}

#[test]
fn giza_terrain_look_cuts_both_subterranean_mouths() {
    for year in [26, 1026, 2026] {
        let grid = plateau(year);
        let look = crate::terrain::look_for(&grid, Default::default());
        assert!(look.mouths[0].w > 0.0, "{year}: desc_mid mouth inactive");
        assert!(look.mouths[2].w > 0.0, "{year}: well_shaft mouth inactive");
        let khufu = timefly_core::landmarks::for_region(&grid.spec)
            .into_iter()
            .find(|p| p.entry.id == "giza-khufu")
            .unwrap();
        for pair in [
            look.mouths[0],
            look.mouths[1],
            look.mouths[2],
            look.mouths[3],
        ] {
            let d = DVec2::new(f64::from(pair.x), f64::from(pair.z)) - khufu.centre;
            assert!(
                d.x.abs() < khufu.half.x && d.y.abs() < khufu.half.y,
                "{year}: mouth point {pair:?} outside Khufu footprint"
            );
        }
    }
}

#[test]
fn fly_explores_modern_bonus_chambers_and_queen_breach() {
    let mut visit = Visit::new(2026, Vec3::new(116.0, 18.2, Z_MAIN));
    let nfc = [
        Vec3::new(93.0, 18.2, Z_MAIN),
        Vec3::new(93.0, 21.5, Z_MAIN),
        Vec3::new(87.0, 21.5, Z_MAIN),
        Vec3::new(93.0, 21.5, Z_MAIN),
        Vec3::new(93.0, 18.2, Z_MAIN),
    ];
    for &to in &nfc {
        visit.fly(to);
    }
    assert!(visit.underground(), "North Face Corridor");
    let to_queen = [
        Vec3::new(92.0, 18.2, Z_MAIN),
        Vec3::new(72.5, 8.45, Z_MAIN),
        Vec3::new(68.0, 8.45, Z_MAIN),
        Vec3::new(40.0, 22.45, Z_MAIN),
        Vec3::new(38.0, 22.45, Z_MAIN),
        Vec3::new(5.5, 22.45, Z_MAIN),
        Vec3::new(3.5, 22.2, Z_MAIN),
        Vec3::new(0.0, 22.0, 6.0),
        Vec3::new(0.0, 21.8, 13.5),
        Vec3::new(0.0, 22.0, 6.0),
        Vec3::new(3.5, 22.2, Z_MAIN),
        Vec3::new(5.5, 22.45, Z_MAIN),
        Vec3::new(38.0, 22.45, Z_MAIN),
    ];
    for &to in &to_queen {
        visit.fly(to);
    }
    assert!(visit.underground(), "Queen's breach");
    let to_campbell = [
        Vec3::new(38.0, 25.4, Z_MAIN),
        Vec3::new(36.0, 25.4, Z_MAIN),
        Vec3::new(-2.0, 44.4, Z_MAIN),
        Vec3::new(-3.2, 44.4, Z_MAIN),
        Vec3::new(-3.2, 50.8, Z_MAIN),
        Vec3::new(-13.4, 50.8, Z_MAIN),
        Vec3::new(-15.1, 50.8, 3.0),
        Vec3::new(-13.4, 50.8, Z_MAIN),
        Vec3::new(-13.4, 64.5, Z_MAIN),
        Vec3::new(-15.1, 64.5, 3.0),
    ];
    for &to in &to_campbell {
        visit.fly(to);
    }
    assert!(visit.underground(), "Campbell's Chamber");
    assert!(
        visit.at().y > visit.base_m + 64.0,
        "y={} base={}",
        visit.at().y,
        visit.base_m
    );
}

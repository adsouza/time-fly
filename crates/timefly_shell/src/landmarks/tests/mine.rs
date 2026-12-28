//! The fly in a mine: the salt cathedral under the hill it lies in, and Wieliczka down its shaft,
//! flown with the steps and the chase camera of the game.
use super::*;
use crate::application::position::FlyAltitude;
use crate::creature::FlyPose;
use crate::fly_camera::{FlyChase, FlyInput, INDOOR_MAX_PITCH_DEG, apply_fly, fly_step};
use crate::fly_camera::{FlyState, flight_surface_m};
use crate::render_origin::RenderOrigin;
use crate::scene::obstacles::NearObstacles;
use crate::terrain::tests::scene::region;
use std::sync::Arc;
use timefly_core::terrain::LodSettings;

const DT: std::time::Duration = std::time::Duration::from_millis(100);

/// The hill as the game's own bake has it: it climbs a tenth of the way west.
fn hill() -> Arc<RegionGrid> {
    region(5.0188, -74.0098, 2026, |x, _| (2_694.0 - 0.1 * x) as f32)
}

/// A mine under its own ground.
#[derive(Clone, Copy)]
struct Site {
    id: &'static str,
    grid: fn() -> Arc<RegionGrid>,
    /// A point in its mouth and the way out, in model space.
    mouth: [Vec3; 2],
}

const ZIPAQUIRA: Site = Site {
    id: "zipaquira-salt-cathedral",
    grid: hill,
    mouth: [Vec3::new(18.0, 0.0, 0.0), Vec3::NEG_X],
};

const WIELICZKA: Site = Site {
    id: "wieliczka-salt-mine",
    grid: || region(49.98305, 20.0557, 2026, |_, _| 250.0),
    mouth: [Vec3::ZERO, Vec3::Y],
};

/// The foot of the Salt Range: it climbs about 6.5 m in every 100 toward bearing 340.
const KHEWRA: Site = Site {
    id: "khewra-salt-mine",
    grid: || {
        region(32.64708, 73.00599, 2026, |x, z| {
            (287.0 - 0.065 * (0.342 * x + 0.94 * z)) as f32
        })
    },
    mouth: [Vec3::new(18.0, 0.0, 0.0), Vec3::NEG_X],
};

/// Turda's ground is all but level from the old entrance on.
const TURDA: Site = Site {
    id: "turda-salt-mine",
    grid: || region(46.584101, 23.777219, 2026, |_, _| 360.0),
    mouth: [Vec3::new(18.0, 0.0, 0.0), Vec3::NEG_X],
};

/// The high valley over Hallstatt climbs nearly a fifth of the way toward bearing 290, with the yard cut
/// level into it, as wide as these cells need.
const HALLSTATT: Site = Site {
    id: "hallstatt-salt-mine",
    grid: || {
        region(47.56364, 13.63564, 2026, |x, z| {
            let up = -(0.94 * x + 0.342 * z);
            let yard = x.hypot(z) < 60.0;
            (if yard { 925.0 } else { 928.0 + 0.19 * up }) as f32
        })
    },
    mouth: [Vec3::new(18.0, 0.0, 0.0), Vec3::NEG_X],
};

/// Coober Pedy's ground, level in the game.
const fn coober(id: &'static str) -> Site {
    Site {
        id,
        grid: || region(-29.0108, 134.7662, 2026, |_, _| 215.0),
        mouth: [Vec3::new(18.0, 0.0, 0.0), Vec3::NEG_X],
    }
}

/// A mine whose hillside climbs `rise` metres in each toward `bearing` past the level yard.
fn slope(at: [f64; 2], level: f64, rise: f64, bearing: f64) -> Arc<RegionGrid> {
    let (east, south) = (bearing.to_radians().sin(), -bearing.to_radians().cos());
    region(at[0], at[1], 2026, move |x, z| {
        let up = east * x + south * z;
        (level + rise * (up - 12.0).max(0.0)) as f32
    })
}

/// The foot of the ridge at Naica.
const NAICA: Site = Site {
    id: "naica-mine",
    grid: || slope([27.849031, -105.496085], 1_428.0, 0.35, 225.0),
    mouth: [Vec3::new(18.0, 0.0, 0.0), Vec3::NEG_X],
};

/// High on the north side of the Cerro Rico.
const POTOSI: Site = Site {
    id: "cerro-rico-mine",
    grid: || slope([-19.610761, -65.747507], 4_312.0, 0.5, 194.0),
    mouth: [Vec3::new(18.0, 0.0, 0.0), Vec3::NEG_X],
};

/// The hill over Llechwedd is all but level by the yard.
const LLECHWEDD: Site = Site {
    id: "llechwedd-slate-mine",
    grid: || slope([53.00488, -3.93622], 340.0, 0.06, 75.0),
    mouth: [Vec3::new(18.0, 0.0, 0.0), Vec3::NEG_X],
};

const OLD_TIMERS: Site = coober("old-timers-mine");
const ST_ELIJAH: Site = coober("st-elijah-coober-pedy");

struct Visit {
    site: Site,
    app: App,
    grid: Arc<RegionGrid>,
    mine: Placed,
    base_m: f64,
}

impl Visit {
    /// The region with the fly at the model's point `at`.
    fn new(site: Site, at: Vec3) -> Self {
        let grid = (site.grid)();
        let (mut app, mine) = app_in(&grid, site.id);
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
            site,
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
        self.step_with_look(to, Vec2::ZERO);
    }

    /// One frame with the fly turned to `to`, flying at it while applying `look_delta`.
    fn step_with_look(&mut self, to: DVec3, look_delta: Vec2) {
        let mut fly = *self.app.world().resource::<FlyState>();
        let d = to - fly.pos_m;
        fly.yaw = (-d.x).atan2(-d.z) as f32;
        let world = self.app.world();
        let settings = LodSettings::region();
        let floor = Underground::floor_from(world.get_resource(), fly.pos_m, |x, z| {
            flight_surface_m(&self.grid, &settings, x, z)
        });
        let agl = (fly.pos_m.y - floor(fly.pos_m.x, fly.pos_m.z)) as f32;
        let step_m = f64::from(crate::fly_camera::fly_speed(agl) * DT.as_secs_f32()).max(0.01);
        let climb_cap = timefly_core::flight::speed::vertical_speed_multiple(f64::from(agl));
        // A shaft is flown straight down; never overshoot the waypoint in one 100 ms step.
        let ahead = (d.xz().length() / step_m).min(1.0) as f32;
        let steep = (d.y / step_m).clamp(-climb_cap, climb_cap) as f32;
        let next = fly_step(
            fly,
            FlyInput {
                move_local: Vec3::new(0.0, steep, -ahead),
                scroll_climb: 0.0,
                scroll_forward: 0.0,
                look_delta,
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

    /// Flies to the model's point `to`, checking the camera on the way.
    fn fly(&mut self, to: Vec3) {
        self.fly_with_look(to, Vec2::ZERO);
    }

    /// Flies to the model's point `to` while applying `look_delta`, checking the camera on the way.
    fn fly_with_look(&mut self, to: Vec3, look_delta: Vec2) {
        let goal = self.world(to);
        for _ in 0..6_000 {
            if self.at().distance(goal) < 1.0 {
                return;
            }
            self.step_with_look(goal, look_delta);
            if self.underground() {
                self.check_eye(to);
            }
        }
        panic!("stuck at {} on the way to {goal} ({to})", self.at());
    }

    /// The camera stays in the mine, or in the open before its mouth, and near the fly: it follows
    /// farther behind high over a hall's floor.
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
        let [mouth, out] = self.site.mouth;
        let away = self.world(mouth + out) - self.world(mouth);
        let outside = (eye - self.world(mouth)).dot(away) > 0.0;
        assert!(
            outside || rooms.contains(eye),
            "the eye at {eye}, the fly at {}, to {to}",
            self.at()
        );
        assert!(eye.distance(self.at()) < 45.0, "{eye} {}", self.at());
    }
}

/// What the plants' system hands the fly in a mine: the landmarks' boxes alone.
fn publish(boxes: Res<LandmarkObstacles>, mut near: ResMut<NearObstacles>) {
    near.0.clone_from(&boxes.0);
}

#[test]
fn the_fly_goes_in_by_the_mouth_to_the_great_cross_and_comes_out_again() {
    let mut visit = Visit::new(ZIPAQUIRA, Vec3::new(-20.0, 4.0, 0.0));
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

/// Looking up as far as it goes, in the high halls and the low tunnels alike, the camera stays in
/// the mine.
#[test]
fn looking_up_in_a_mine_the_eye_stays_in_it() {
    let highest = INDOOR_MAX_PITCH_DEG.to_radians();
    let ways: [(Site, &[Vec3]); 2] = [
        (
            ZIPAQUIRA,
            &[
                Vec3::new(200.0, -4.0, 0.0),
                Vec3::new(400.0, -12.0, 0.0),
                Vec3::new(438.0, -11.5, 0.0),
                Vec3::new(500.0, -20.0, 0.0),
            ],
        ),
        (
            WIELICZKA,
            &[
                Vec3::new(160.0, -97.5, 0.0),
                Vec3::new(174.0, -98.5, 5.6),
                Vec3::new(196.0, -106.0, 5.6),
                Vec3::new(209.0, -95.0, 4.5),
                Vec3::new(221.0, -106.5, 4.5),
                Vec3::new(276.0, -106.0, 3.0),
            ],
        ),
    ];
    for (site, way) in ways {
        let mut visit = Visit::new(site, way[0]);
        assert!(visit.underground());
        visit.app.world_mut().resource_mut::<FlyState>().pitch = highest;
        for &to in way {
            visit.fly_with_look(to, Vec2::new(0.0, -10.0));
        }
        assert_eq!(visit.app.world().resource::<FlyState>().pitch, highest);
    }
}

#[test]
fn a_dive_onto_the_hill_never_ends_in_the_mine() {
    let over = Vec3::new(470.0, 120.0, 0.0);
    let mut visit = Visit::new(ZIPAQUIRA, over);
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
    for site in [
        ZIPAQUIRA, KHEWRA, TURDA, HALLSTATT, OLD_TIMERS, ST_ELIJAH, NAICA, POTOSI, LLECHWEDD,
    ] {
        let visit = Visit::new(site, Vec3::new(0.0, 4.0, 0.0));
        let settings = LodSettings::region();
        let mouth = timefly_landmarks::mouth(&visit.grid, &settings, &visit.mine).expect("a mouth");
        let rooms = &visit.app.world().resource::<Underground>().mines;
        assert!(rooms.contains(mouth.ends[0].lerp(mouth.ends[1], 0.9) + DVec3::Y * 2.0));
        let mut thinnest = f64::INFINITY;
        for room in &rooms.0 {
            for i in 0..=20 {
                let p = room.ends[0].lerp(room.ends[1], f64::from(i) / 20.0);
                let hill = flight_surface_m(&visit.grid, &settings, p.x, p.z);
                let cover = hill - p.y - room.height_m;
                // Coober Pedy's other site lies over a kilometre off.
                let from_mouth = p.distance(visit.world(Vec3::new(20.0, 0.0, 0.0)));
                if (60.0..800.0).contains(&from_mouth) {
                    thinnest = thinnest.min(cover);
                }
            }
        }
        println!(
            "{}: the thinnest rock past the first 60 m: {thinnest:.1} m",
            site.id
        );
        assert!(thinnest > 1.5, "{}: {thinnest}", site.id);
    }
}

#[test]
fn the_fly_goes_in_past_the_mosque_and_over_the_bridge_of_salt() {
    let mut visit = Visit::new(KHEWRA, Vec3::new(-20.0, 4.0, 0.0));
    assert!(!visit.underground());
    let way = [
        Vec3::new(10.0, 3.0, 0.0),
        Vec3::new(168.0, -9.5, 0.0),
        Vec3::new(181.0, -9.5, 0.0),
        Vec3::new(181.0, -10.0, -36.0),
        Vec3::new(181.0, -9.5, 22.0),
        Vec3::new(181.0, -11.0, 38.0),
        Vec3::new(181.0, -9.5, 0.0),
        Vec3::new(262.0, -9.5, 0.0),
        Vec3::new(303.0, -9.5, 0.0),
        Vec3::new(311.0, -9.0, 0.0),
        Vec3::new(326.0, -34.0, 0.0),
        Vec3::new(318.0, -58.0, 2.0),
    ];
    for to in way {
        visit.fly(to);
    }
    for to in way.into_iter().rev() {
        visit.fly(to);
    }
    visit.fly(Vec3::new(-20.0, 6.0, 0.0));
    assert!(!visit.underground());
}

#[test]
fn the_fly_goes_in_past_the_big_wheel_to_the_island_in_the_lake() {
    let mut visit = Visit::new(TURDA, Vec3::new(-20.0, 4.0, 0.0));
    assert!(!visit.underground());
    let way = [
        Vec3::new(10.0, 3.0, 0.0),
        Vec3::new(162.0, -17.5, 0.0),
        Vec3::new(224.0, -17.5, 0.0),
        Vec3::new(224.0, -17.5, 48.0),
        Vec3::new(224.0, -100.0, 50.0),
        Vec3::new(224.0, -17.5, 48.0),
        Vec3::new(224.0, -17.5, 0.0),
        Vec3::new(260.0, -17.5, 0.0),
        Vec3::new(269.0, -17.5, 6.0),
        Vec3::new(279.0, -17.5, 0.0),
        Vec3::new(300.0, -17.5, 0.0),
        Vec3::new(336.0, -50.0, 0.0),
        Vec3::new(372.0, -53.5, 0.0),
        Vec3::new(400.0, -52.0, 0.0),
        Vec3::new(434.0, -106.0, 3.0),
    ];
    for to in way {
        visit.fly(to);
    }
    for to in way.into_iter().rev() {
        visit.fly(to);
    }
    visit.fly(Vec3::new(-20.0, 6.0, 0.0));
    assert!(!visit.underground());
}

#[test]
fn the_fly_goes_in_beside_the_slides_to_the_oldest_staircase() {
    let mut visit = Visit::new(HALLSTATT, Vec3::new(-20.0, 4.0, 0.0));
    assert!(!visit.underground());
    let way = [
        Vec3::new(10.0, 3.0, 0.0),
        Vec3::new(167.0, 2.6, 0.0),
        Vec3::new(200.0, -19.6, 0.0),
        Vec3::new(216.0, -19.6, 0.0),
        Vec3::new(270.0, -57.6, 0.0),
        Vec3::new(300.0, -57.0, 0.0),
        Vec3::new(327.0, -57.6, 0.0),
        Vec3::new(342.0, -57.6, 0.0),
        Vec3::new(362.0, -56.0, 2.0),
    ];
    for to in way {
        visit.fly(to);
    }
    for to in way.into_iter().rev() {
        visit.fly(to);
    }
    visit.fly(Vec3::new(-20.0, 6.0, 0.0));
    assert!(!visit.underground());
}

/// In along `way` and out again.
fn there_and_back(site: Site, way: &[Vec3]) {
    let mut visit = Visit::new(site, Vec3::new(-20.0, 4.0, 0.0));
    assert!(!visit.underground());
    for &to in way {
        visit.fly(to);
    }
    for &to in way.iter().rev() {
        visit.fly(to);
    }
    visit.fly(Vec3::new(-20.0, 6.0, 0.0));
    assert!(!visit.underground());
}

#[test]
fn the_fly_goes_in_past_the_swords_to_the_great_crystals() {
    there_and_back(
        NAICA,
        &[
            Vec3::new(10.0, 3.0, 0.0),
            Vec3::new(92.0, -14.4, 0.0),
            Vec3::new(104.5, -14.4, 0.0),
            Vec3::new(104.5, -14.4, -26.0),
            Vec3::new(120.0, -14.4, -26.5),
            Vec3::new(104.5, -14.4, -26.0),
            Vec3::new(104.5, -14.4, 0.0),
            Vec3::new(118.0, -14.4, 0.0),
            Vec3::new(231.0, -65.5, 0.0),
            Vec3::new(254.0, -65.5, 0.0),
            Vec3::new(276.0, -64.8, 0.0),
            Vec3::new(311.0, -64.8, -1.0),
            Vec3::new(311.0, -64.8, -30.0),
            Vec3::new(272.0, -64.8, -30.0),
        ],
    );
}

#[test]
fn the_fly_goes_through_a_slot_of_ore_and_down_to_the_next() {
    there_and_back(
        POTOSI,
        &[
            Vec3::new(10.0, 3.0, 0.0),
            Vec3::new(80.0, 1.0, -0.7),
            Vec3::new(97.0, 1.0, -0.7),
            Vec3::new(97.0, 1.0, -16.0),
            Vec3::new(113.5, 3.1, -16.0),
            Vec3::new(130.0, 1.0, -16.0),
            Vec3::new(130.0, 1.0, -0.7),
            Vec3::new(166.0, 1.0, -0.7),
            Vec3::new(207.0, -19.6, -0.7),
            Vec3::new(216.0, -19.6, -0.7),
            Vec3::new(216.0, -19.6, 16.5),
        ],
    );
}

#[test]
fn the_fly_goes_down_the_slate_to_the_lake_and_up_through_the_nets() {
    there_and_back(
        LLECHWEDD,
        &[
            Vec3::new(10.0, 3.0, -0.6),
            Vec3::new(46.0, -1.1, -1.2),
            Vec3::new(151.0, -61.0, -1.2),
            Vec3::new(168.5, -61.0, -1.2),
            Vec3::new(168.5, -61.0, 14.5),
            Vec3::new(178.0, -58.0, 28.0),
            Vec3::new(168.5, -61.0, 14.5),
            Vec3::new(168.5, -61.0, -1.2),
            Vec3::new(188.0, -61.0, -1.2),
            Vec3::new(188.0, -61.0, -14.0),
            Vec3::new(188.0, -61.0, -31.0),
            Vec3::new(188.0, -34.0, -31.0),
        ],
    );
}

#[test]
fn the_fly_goes_through_the_opal_mine_and_into_the_home() {
    let mut visit = Visit::new(OLD_TIMERS, Vec3::new(-20.0, 4.0, 0.0));
    let way = [
        Vec3::new(10.0, 3.0, 0.0),
        Vec3::new(72.0, -7.8, 0.0),
        Vec3::new(108.0, -7.8, 0.0),
        Vec3::new(108.0, -7.8, -28.8),
        Vec3::new(130.0, -16.6, -28.8),
        Vec3::new(152.0, -16.0, -31.0),
        Vec3::new(130.0, -16.6, -28.8),
        Vec3::new(110.0, -7.8, -28.8),
        Vec3::new(108.0, -7.8, 0.0),
        Vec3::new(84.0, -7.8, 0.0),
        Vec3::new(84.0, -7.8, 15.0),
        Vec3::new(95.0, -7.8, 14.8),
    ];
    for to in way {
        visit.fly(to);
    }
    for to in way.into_iter().rev() {
        visit.fly(to);
    }
    visit.fly(Vec3::new(-20.0, 6.0, 0.0));
    assert!(!visit.underground());
}

#[test]
fn the_fly_goes_in_over_the_gallery_to_the_altar() {
    let mut visit = Visit::new(ST_ELIJAH, Vec3::new(-20.0, 4.0, 0.0));
    let way = [
        Vec3::new(10.0, 3.0, 0.0),
        Vec3::new(90.0, -10.8, 0.0),
        Vec3::new(100.0, -13.6, 0.0),
        Vec3::new(112.0, -13.8, 0.0),
        Vec3::new(100.0, -13.6, 0.0),
        Vec3::new(100.0, -13.8, 9.0),
        Vec3::new(100.0, -13.4, 14.0),
    ];
    for to in way {
        visit.fly(to);
    }
    for to in way.into_iter().rev() {
        visit.fly(to);
    }
    visit.fly(Vec3::new(-20.0, 6.0, 0.0));
    assert!(!visit.underground());
}

/// Coober Pedy's two ways in lie in one region, and the ground is left out of both.
#[test]
fn the_ground_opens_at_both_mouths_of_one_region() {
    let look = crate::terrain::look_for(&(OLD_TIMERS.grid)(), Default::default());
    assert!(look.mouths.iter().all(|m| m.w > 0.0));
    let apart = look.mouths[0].distance(look.mouths[2]);
    assert!((1_300.0..1_600.0).contains(&apart), "{apart}");
}

#[test]
fn the_fly_goes_down_the_shaft_to_the_lake_and_comes_up_again() {
    let mut visit = Visit::new(WIELICZKA, Vec3::new(-24.0, 4.0, 0.0));
    assert!(!visit.underground());
    let way = [
        Vec3::new(-6.0, 3.2, 0.0),
        Vec3::new(0.0, 3.2, 0.0),
        Vec3::new(0.0, -60.0, 0.0),
        Vec3::new(0.0, -61.5, 9.0),
        Vec3::new(0.0, -61.5, 20.0),
        Vec3::new(0.0, -61.5, 2.0),
        Vec3::new(14.0, -61.5, 0.0),
        Vec3::new(60.0, -61.5, 0.0),
        Vec3::new(120.0, -92.0, 0.0),
        Vec3::new(160.0, -97.5, 0.0),
        Vec3::new(174.0, -98.5, 5.6),
        Vec3::new(196.0, -106.0, 5.6),
        Vec3::new(209.0, -95.0, 4.5),
        Vec3::new(221.0, -106.5, 4.5),
        Vec3::new(276.0, -106.0, 3.0),
    ];
    for to in way {
        visit.fly(to);
    }
    for to in way.into_iter().rev() {
        visit.fly(to);
    }
    visit.fly(Vec3::new(-24.0, 6.0, 0.0));
    assert!(!visit.underground());
}

#[test]
fn a_dive_onto_the_shafts_house_ends_on_its_roof_or_beside_it() {
    for (x, z) in [(0.0, 0.0), (150.0, 0.0), (14.0, 3.0)] {
        let mut visit = Visit::new(WIELICZKA, Vec3::new(x, 150.0, z));
        let below = visit.world(Vec3::new(x, -60.0, z));
        for _ in 0..600 {
            visit.step(below);
            assert!(!visit.underground(), "{}", visit.at());
        }
        assert!(visit.at().y >= visit.base_m, "{}", visit.at());
    }
}

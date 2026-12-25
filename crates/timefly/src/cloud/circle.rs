//! The fly's circles round the dive's hourglass (owner's asks, 2026-12-24). A first descent can
//! hold in the cloud for half a minute, so while the glass shows the fly comes up close in front
//! of it, flies a slow circle round behind it and back, turns in place facing the viewer, and
//! goes round the other way.
//!
//! The world on screen still flies the fly as ever: this takes the [`FlyPose`] it wrote and
//! moves it, in shares of the camera's own distance to the fly, so the way back out of the
//! circle reads the same when the hold ends and the region's camera takes over from the globe's.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use timefly_core::flight::chase::fly_scale;

use super::picture::CloudPicture;
use super::{DEPTH_PAST_FLY, WorldCamera, WorldCameraFilter};
use crate::creature::{FlyPose, bank_step};

/// The circle's nearest and farthest depths, over the fly's usual one. The nearest draws the fly
/// about as large as the glass; the farthest stays near its usual place, clear of the ground.
const NEAR: f32 = 0.24;
const FAR: f32 = 1.05;
/// The glass's own depth, in the middle.
const GLASS: f32 = 0.5 * (NEAR + FAR);
/// How far over and under the glass's middle the circle passes behind and in front (NDC).
const TILT: f32 = 0.05;
/// The room the fly takes beside the glass, and beside the view's edge (NDC heights).
const CLEAR_OF_GLASS: f32 = 0.16;
const CLEAR_OF_EDGE: f32 = 0.12;
/// One circle, and one turn in place before the next (s).
const ROUND_S: f32 = 10.0;
const TURN_S: f32 = 2.8;
/// How long the fly takes to its place before the glass, and back once the glass is gone (s).
const ENTER_S: f32 = 1.6;
const LEAVE_S: f32 = 0.9;
/// The idle bob while it circles, up and down (NDC) and how often (Hz).
const BOB: f32 = 0.012;
const BOB_HZ: f32 = 0.4;

/// Where the fly is on its circles.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct FlyCircle {
    /// How far it has come from its usual place, 0 to 1.
    share: f32,
    /// Seconds since it arrived before the glass.
    clock_s: f32,
    bank_rad: f32,
    /// The usual depth of the fly along the view (world units).
    depth: f32,
}

impl FlyCircle {
    /// The view depth of the picture the fly circles: just past the fly as it comes forward,
    /// then in the middle of its circle.
    pub(super) fn glass_depth(&self) -> Option<f32> {
        let share = ease(self.share);
        (share > 0.0).then(|| self.depth * DEPTH_PAST_FLY.lerp(GLASS, share))
    }

    /// The cloud's view depth meanwhile, past the whole circle.
    pub(super) fn cloud_depth(&self) -> Option<f32> {
        (self.share > 0.0).then_some(self.depth * DEPTH_PAST_FLY)
    }
}

/// From 0 to 1, at rest at both ends.
fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// The view the circle is laid out in: the glass's middle and half width (NDC), the tangent of
/// half the vertical field of view, and the aspect.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stage {
    middle: Vec2,
    half_width: f32,
    tan: f32,
    aspect: f32,
}

impl Stage {
    /// Where the circle is `round` radians on from the front, in view space, over the fly's
    /// usual depth.
    fn at(&self, round: f32) -> Vec3 {
        let (sin, cos) = round.sin_cos();
        let beside = self.half_width + CLEAR_OF_GLASS / self.aspect;
        let reach = beside.min(1.0 - self.middle.x.abs() - CLEAR_OF_EDGE / self.aspect);
        let ndc = self.middle + Vec2::new(reach * sin, -TILT * cos);
        let depth = GLASS - 0.5 * (FAR - NEAR) * cos;
        Vec3::new(
            ndc.x * self.aspect * self.tan * depth,
            ndc.y * self.tan * depth,
            -depth,
        )
    }

    /// The fly `clock_s` after it arrived before the glass: its place, and the way it faces,
    /// both in view space.
    fn fly(&self, clock_s: f32) -> (Vec3, Vec3) {
        let leg = (clock_s / (ROUND_S + TURN_S)).floor();
        let into_s = clock_s - leg * (ROUND_S + TURN_S);
        let out = if leg % 2.0 == 0.0 { 1.0 } else { -1.0 };
        // Slowest in front, where it is best seen and must stop to turn.
        let along = (into_s / ROUND_S).min(1.0);
        let round = out * (TAU * along - (TAU * along).sin());
        const STEP: f32 = 0.01;
        let ahead = (self.at(round + STEP) - self.at(round - STEP)) * out;
        let turned = PI * ease((into_s - ROUND_S) / TURN_S);
        // Round through facing the viewer (+z in view space).
        let ahead = Vec3::new(ahead.x, 0.0, ahead.z).normalize_or(Vec3::X * out);
        let facing = Quat::from_rotation_y(-out * turned) * ahead;
        let bob = BOB * self.tan * (TAU * BOB_HZ * clock_s).sin();
        (self.at(round) + Vec3::Y * bob * GLASS, facing)
    }
}

/// The heading rotation of a fly facing `facing` (view space), the view's up its own.
fn heading(facing: Vec3) -> Quat {
    Transform::IDENTITY.looking_to(facing, Vec3::Y).rotation
}

/// Moves the pose the world on screen wrote onto the circle while a circled picture shows, and
/// lets it go back once it is gone.
pub(super) fn circle_glass(
    picture: Res<CloudPicture>,
    time: Res<Time<Real>>,
    cameras: Query<WorldCamera, WorldCameraFilter>,
    mut circle: ResMut<FlyCircle>,
    mut stage: Local<Option<Stage>>,
    mut pose: ResMut<FlyPose>,
) {
    let circled = picture.image.is_some() && picture.circled;
    if !circled && circle.share == 0.0 {
        return;
    }
    let camera = cameras.iter().filter(|c| c.1.is_active).max_by_key(|c| c.4);
    let Some((_, _, eye, Projection::Perspective(lens), _)) = camera else {
        *circle = FlyCircle::default();
        return;
    };
    // A stalled frame moves the fly on by no more than a step it could be seen to take.
    let dt_s = time.delta_secs().min(0.1);
    let tan = (0.5 * lens.fov).tan();
    if circled {
        *stage = Some(Stage {
            middle: Vec2::new(
                2.0 * picture.area.center().x - 1.0,
                1.0 - 2.0 * picture.area.center().y,
            ),
            half_width: picture.area.width(),
            tan,
            aspect: lens.aspect_ratio,
        });
    }
    let Some(stage) = &*stage else { return };
    let from_view = eye.rotation;
    let usual = from_view.inverse() * (pose.translation - eye.translation);
    let depth = -usual.z;
    if !(depth.is_finite() && depth > lens.near) {
        *circle = FlyCircle::default();
        return;
    }
    let mut next = FlyCircle { depth, ..*circle };
    if circled {
        next.share = (next.share + dt_s / ENTER_S).min(1.0);
    } else {
        next.share = (next.share - dt_s / LEAVE_S).max(0.0);
    }
    if next.share == 0.0 {
        *circle = FlyCircle::default();
        return;
    }
    if next.share == 1.0 {
        next.clock_s += dt_s;
    }
    let (at, facing) = stage.fly(next.clock_s);
    let (_, facing_soon) = stage.fly(next.clock_s + 0.05);
    let turning = if next.share == 1.0 {
        facing.cross(facing_soon).y.asin() / 0.05
    } else {
        0.0
    };
    next.bank_rad = bank_step(next.bank_rad, turning, dt_s);
    let share = ease(next.share);
    // Sized for this camera's own distance, as the cloud's hole for it expects: a camera held
    // where a saved flight left it isn't at the chase's.
    pose.scale = pose.scale.lerp(
        fly_scale(f64::from(depth), f64::from(lens.fov)) as f32,
        share,
    );
    pose.translation = eye.translation + from_view * usual.lerp(at * depth, share);
    pose.rotation = pose
        .rotation
        .slerp(from_view * heading(facing), share)
        .normalize();
    pose.bank_rad = pose.bank_rad.lerp(next.bank_rad, share);
    pose.pitch_rad = pose.pitch_rad.lerp(0.0, share);
    *circle = next;
}

#[cfg(test)]
mod tests {
    use super::*;

    const DESK: Stage = Stage {
        middle: Vec2::new(0.0, 0.05),
        half_width: 0.15,
        tan: 0.414,
        aspect: 1.78,
    };
    const PHONE: Stage = Stage {
        middle: Vec2::new(0.0, 0.05),
        half_width: 0.48,
        tan: 0.9,
        aspect: 0.46,
    };

    fn ndc(stage: Stage, at: Vec3) -> Vec2 {
        Vec2::new(at.x / stage.aspect, at.y) / (stage.tan * -at.z)
    }

    #[test]
    fn it_starts_in_front_goes_right_round_and_comes_back_the_other_way() {
        for stage in [DESK, PHONE] {
            let at = |s| stage.fly(s).0;
            assert!((-at(0.0).z - NEAR).abs() < 1e-3);
            assert!((-at(0.5 * ROUND_S).z - FAR).abs() < 1e-3);
            assert!((-at(ROUND_S).z - NEAR).abs() < 1e-3);
            // Out to the right first, then to the left on the way back.
            let side = |s| ndc(stage, at(s)).x;
            assert!(side(0.3 * ROUND_S) > 0.0 && side(0.7 * ROUND_S) < 0.0);
            let second = ROUND_S + TURN_S;
            assert!(side(second + 0.3 * ROUND_S) < 0.0 && side(second + 0.7 * ROUND_S) > 0.0);
            // It clears the glass where it passes from before it to behind it.
            let passing = (0..1_000)
                .map(|i| at(i as f32 * ROUND_S / 1_000.0))
                .min_by(|a, b| (a.z + GLASS).abs().total_cmp(&(b.z + GLASS).abs()))
                .unwrap();
            assert!(ndc(stage, passing).x.abs() > stage.half_width + 0.05);
        }
    }

    #[test]
    fn it_turns_in_place_facing_the_viewer_and_never_jumps() {
        for stage in [DESK, PHONE] {
            let (at, facing) = stage.fly(ROUND_S + 0.5 * TURN_S);
            assert!(facing.z > 0.99, "{facing}");
            assert!(ndc(stage, at).x.abs() < 0.01);
            let mut before = stage.fly(0.0);
            const DT: f32 = 0.02;
            for i in 1..2_000 {
                let now = stage.fly(i as f32 * DT);
                assert!(now.0.distance(before.0) < 0.03, "at {}", i as f32 * DT);
                assert!(
                    now.1.angle_between(before.1) < 0.12,
                    "at {}: {} {}",
                    i as f32 * DT,
                    now.1,
                    before.1
                );
                assert!(ndc(stage, now.0).abs().max_element() < 1.0);
                before = now;
            }
        }
    }

    #[test]
    fn the_fly_comes_round_from_its_usual_pose_and_goes_back_to_it() {
        use bevy::time::TimeUpdateStrategy;
        use std::time::Duration;

        let usual = FlyPose {
            translation: Vec3::new(0.0, 0.0, -10.0),
            scale: 0.4,
            ..default()
        };
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                50,
            )))
            .init_resource::<FlyCircle>()
            .insert_resource(CloudPicture::default())
            .insert_resource(usual)
            .add_systems(
                Update,
                (move |mut pose: ResMut<FlyPose>| *pose = usual, circle_glass).chain(),
            );
        app.world_mut().spawn((
            Camera::default(),
            crate::scene::GlobeCamera,
            Transform::IDENTITY,
            Projection::Perspective(PerspectiveProjection {
                aspect_ratio: 1.78,
                ..default()
            }),
        ));
        let mut step = |shown: bool, updates: u32| {
            app.insert_resource(CloudPicture {
                image: shown.then(Handle::default),
                area: Rect::from_center_size(Vec2::splat(0.5), Vec2::new(0.15, 0.27)),
                circled: true,
            });
            let mut far = Vec::new();
            for _ in 0..updates {
                app.update();
                far.push(-app.world().resource::<FlyPose>().translation.z);
            }
            let circle = *app.world().resource::<FlyCircle>();
            (*app.world().resource::<FlyPose>(), circle, far)
        };
        assert_eq!(step(false, 3).0, usual);
        // It comes forward without a jump, always before the glass.
        let (front, circle, far) = step(true, 34);
        assert!(far.windows(2).all(|w| w[1] <= w[0] + 1e-3), "{far:?}");
        assert!((front.translation.z + 10.0 * NEAR).abs() < 0.05);
        assert!((circle.glass_depth().unwrap() - 10.0 * GLASS).abs() < 1e-3);
        assert_eq!(circle.cloud_depth(), Some(10.0 * DEPTH_PAST_FLY));
        // Its size is this camera's, whatever the chase it came from made it.
        assert!((front.scale - fly_scale(10.0, std::f64::consts::FRAC_PI_4) as f32).abs() < 1e-3);
        // Half a round on it is behind.
        let (_, _, far) = step(true, 100);
        assert!(far.iter().copied().fold(0.0, f32::max) > 10.0 * GLASS);
        // The glass goes, and it is back in under a second.
        let (back, circle, _) = step(false, 20);
        assert_eq!((back, circle), (usual, FlyCircle::default()));
    }
}

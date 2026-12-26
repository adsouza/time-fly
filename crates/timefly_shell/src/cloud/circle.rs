//! The fly's circles round the dive's hourglass (owner's asks, 2026-12-24). A first descent can
//! hold in the cloud for half a minute, so while the glass shows the fly comes up close in front
//! of it, flies a slow circle round behind it and back, turns in place facing the viewer, and
//! goes round the other way. While the late water's faucet shows, it is gone until it comes up
//! out of the lake there as a nymph ([`waterworks`]).
//!
//! The world on screen still flies the fly as ever: this takes the [`FlyPose`] it wrote and
//! moves it, in shares of the camera's own distance to the fly, so the way back out of the
//! circle reads the same when the hold ends and the region's camera takes over from the globe's.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use timefly_core::flight::chase::fly_scale;

use super::picture::{CloudPicture, Tour};
use super::waterworks::{self, InFront};
use super::{DEPTH_PAST_FLY, WorldCamera, WorldCameraFilter};
use crate::creature::{FlyGuise, FlyPose, Shape, bank_step};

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
/// The share of its way out by which a fly with no part in the picture yet has shrunk away.
const GONE: f32 = 0.3;
/// The idle bob while it circles, up and down (NDC) and how often (Hz).
const BOB: f32 = 0.012;
const BOB_HZ: f32 = 0.4;
/// The depths the fly keeps between over the faucet, over its usual one: nearer the longer it is
/// drawn ([`FAUCET_NEAR`] over its length in picture sides). The picture lies past them all, and
/// what of it is in front of the fly this much nearer than the fly.
const FAUCET_DEPTHS: [f32; 2] = [0.3, 1.0];
const FAUCET_NEAR: f32 = 0.25;
const FAUCET: f32 = 1.1;
const BEFORE_FLY: f32 = 0.85;
/// Up for the fly over the faucet (view space): it leans towards the viewer, who sees the block
/// a little from above and so the fly's back too.
const FAUCET_UP: Vec3 = Vec3::new(0.0, 0.87, 0.5);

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
    tour: Tour,
    /// What of the picture is in front of the fly, and at which depth over the fly's usual one.
    in_front: InFront,
    front: f32,
}

impl FlyCircle {
    /// The view depth of the picture the fly circles: just past the fly as it comes forward,
    /// then in the middle of its circle.
    pub(super) fn glass_depth(&self) -> Option<f32> {
        let share = ease(self.share);
        let picture = if self.on_water() { FAUCET } else { GLASS };
        (share > 0.0).then(|| self.depth * DEPTH_PAST_FLY.lerp(picture, share))
    }

    /// The parts of the picture in front of the fly, in shares of its width across and down, and
    /// their view depth.
    pub(super) fn in_front(&self) -> Option<([Rect; 2], f32)> {
        let shown = self.on_water() && self.in_front != InFront::Nothing;
        shown.then(|| (self.in_front.areas(), self.depth * self.front))
    }

    /// The circle `dt_s` on: further out on `tour`, or on the way back once it is over.
    fn moved_on(self, tour: Tour, depth: f32, dt_s: f32) -> Self {
        let mut next = FlyCircle { depth, ..self };
        if tour == Tour::None {
            next.share = (next.share - dt_s / LEAVE_S).max(0.0);
        } else {
            next.tour = tour;
            next.share = (next.share + dt_s / ENTER_S).min(1.0);
        }
        if next.share == 1.0 {
            next.clock_s += dt_s;
        }
        next
    }

    fn on_water(&self) -> bool {
        matches!(self.tour, Tour::Water { .. })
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

/// The view the circle is laid out in: the picture's top left corner, the glass's middle and
/// half width (NDC), the tangent of half the vertical field of view, and the aspect.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stage {
    corner: Vec2,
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

    /// The view the glass or faucet of `picture` is laid out in, through `lens`.
    fn of(picture: &CloudPicture, lens: &PerspectiveProjection) -> Self {
        let ndc = |at: Vec2| Vec2::new(2.0 * at.x - 1.0, 1.0 - 2.0 * at.y);
        Stage {
            corner: ndc(picture.area.min),
            middle: ndc(picture.area.center()),
            half_width: picture.area.width(),
            tan: (0.5 * lens.fov).tan(),
            aspect: lens.aspect_ratio,
        }
    }

    /// Where a flight over the faucet is, in view space over the fly's usual depth.
    fn over_faucet(&self, flight: &waterworks::Flight) -> Vec3 {
        let [near, far] = FAUCET_DEPTHS;
        let depth = (FAUCET_NEAR / flight.length).clamp(near, far);
        let side = 2.0 * self.half_width * Vec2::new(1.0, -self.aspect);
        let ndc = self.corner + flight.at * side;
        Vec3::new(ndc.x * self.aspect * self.tan, ndc.y * self.tan, -1.0) * depth
    }

    /// The fly `elapsed_s` after the faucet's tap opened; none before it comes up out of the
    /// lake.
    fn on_water(&self, elapsed_s: f32) -> Option<Placed> {
        const STEP: f32 = 0.02;
        let flight = waterworks::flight(elapsed_s)?;
        let at = self.over_faucet(&flight);
        let path = self.over_faucet(&waterworks::flight(elapsed_s + STEP)?) - at;
        // It keeps fairly level as it climbs and drops, and turns as if the picture were less
        // deep than the fly's sizes make it.
        let ahead = Vec3::new(path.x, 0.6 * path.y, 0.35 * path.z).normalize_or(Vec3::Z);
        let look = flight.look.normalize_or(Vec3::Z);
        let turned = Quat::IDENTITY.slerp(Quat::from_rotation_arc(ahead, look), flight.look_share);
        Some(Placed {
            at,
            facing: turned * ahead,
            up: FAUCET_UP,
            // Its length on screen, at its depth.
            scale: Some(flight.length * 2.0 * self.half_width * self.aspect * self.tan * -at.z),
            guise: Some(FlyGuise {
                shape: if flight.nymph {
                    Shape::Nymph
                } else {
                    Shape::Dragonfly
                },
                folded: flight.folded,
                away: false,
            }),
            in_front: flight.in_front,
        })
    }

    /// The fly on `tour`, `clock_s` after it arrived before the glass; none while it has no part
    /// in the picture.
    fn placed(&self, tour: Tour, clock_s: f32) -> Option<Placed> {
        if let Tour::Water { elapsed_s } = tour {
            return self.on_water(elapsed_s);
        }
        let (at, facing) = self.fly(clock_s);
        Some(Placed {
            at,
            facing,
            up: Vec3::Y,
            scale: None,
            guise: None,
            in_front: InFront::Nothing,
        })
    }
}

/// The fly on its tour: in view space over its usual depth.
struct Placed {
    at: Vec3,
    facing: Vec3,
    up: Vec3,
    /// Its size over its usual depth; as large as ever at its distance if `None`.
    scale: Option<f32>,
    guise: Option<FlyGuise>,
    in_front: InFront,
}

/// What the fly looks like `share` of the way out on its tour: on the way back to its usual
/// place a nymph is a dragonfly again, its wings unfolding.
fn guise(placed: &Placed, share: f32, leaving: bool) -> Option<FlyGuise> {
    let guise = placed.guise?;
    Some(if leaving {
        FlyGuise {
            shape: Shape::Dragonfly,
            folded: guise.folded * share,
            away: false,
        }
    } else {
        guise
    })
}

/// Takes the fly out of the picture where it is, `share` of the way out on a tour it has no
/// part in yet: it shrinks away, and grows again on the way back.
fn take_away(pose: &mut FlyPose, share: f32) -> FlyGuise {
    let gone = (share / GONE).min(1.0);
    // Never to nothing: a transform of no size has no inverse.
    pose.scale *= 1.0 - 0.95 * gone;
    FlyGuise {
        away: gone == 1.0,
        ..default()
    }
}

/// The heading rotation of a fly facing `facing` with `up` over its back (view space).
fn heading(facing: Vec3, up: Vec3) -> Quat {
    Transform::IDENTITY.looking_to(facing, up).rotation
}

/// Moves the pose the world on screen wrote onto its tour while a toured picture shows, and lets
/// it go back once it is gone.
pub(super) fn circle_glass(
    picture: Res<CloudPicture>,
    time: Res<Time<Real>>,
    cameras: Query<WorldCamera, WorldCameraFilter>,
    mut circle: ResMut<FlyCircle>,
    mut stage: Local<Option<Stage>>,
    mut pose: ResMut<FlyPose>,
    mut worn: ResMut<FlyGuise>,
) {
    let tour = picture.image.as_ref().map_or(Tour::None, |_| picture.tour);
    let touring = tour != Tour::None;
    if !touring && circle.share == 0.0 {
        return;
    }
    let camera = cameras.iter().filter(|c| c.1.is_active).max_by_key(|c| c.4);
    let lens = match camera {
        Some((_, _, eye, Projection::Perspective(lens), _)) => Some((eye, lens)),
        _ => None,
    };
    let usual = lens.map_or(Vec3::ZERO, |(eye, _)| {
        eye.rotation.inverse() * (pose.translation - eye.translation)
    });
    let depth = -usual.z;
    let (Some((eye, lens)), true) = (lens, depth.is_finite()) else {
        *circle = FlyCircle::default();
        worn.set_if_neq(FlyGuise::default());
        return;
    };
    // A stalled frame moves the fly on by no more than a step it could be seen to take.
    let dt_s = time.delta_secs().min(0.1);
    if touring {
        *stage = Some(Stage::of(&picture, lens));
    }
    let next = circle.moved_on(tour, depth, dt_s);
    let Some(stage) = stage
        .as_ref()
        .filter(|_| depth > lens.near && next.share > 0.0)
    else {
        *circle = FlyCircle::default();
        worn.set_if_neq(FlyGuise::default());
        return;
    };
    let share = ease(next.share);
    let Some(placed) = stage.placed(next.tour, next.clock_s) else {
        worn.set_if_neq(take_away(&mut pose, share));
        *circle = FlyCircle {
            bank_rad: 0.0,
            in_front: InFront::Nothing,
            ..next
        };
        return;
    };
    let soon = stage.placed(next.tour.later(0.05), next.clock_s + 0.05);
    let turning = if let (Some(soon), 1.0) = (soon, next.share) {
        let level = |v: Vec3| Vec3::new(v.x, 0.0, v.z).normalize_or_zero();
        let turned = level(placed.facing).cross(level(soon.facing)).y;
        turned.clamp(-1.0, 1.0).asin() / 0.05
    } else {
        0.0
    };
    let bank_rad = bank_step(next.bank_rad, turning, dt_s);
    // Sized for this camera's own distance, as the cloud's hole for it expects: a camera held
    // where a saved flight left it isn't at the chase's.
    let size = placed.scale.map_or_else(
        || fly_scale(f64::from(depth), f64::from(lens.fov)) as f32,
        |scale| scale * depth,
    );
    let from_view = eye.rotation;
    pose.scale = pose.scale.lerp(size, share);
    pose.translation = eye.translation + from_view * usual.lerp(placed.at * depth, share);
    pose.rotation = pose
        .rotation
        .slerp(from_view * heading(placed.facing, placed.up), share)
        .normalize();
    pose.bank_rad = pose.bank_rad.lerp(bank_rad, share);
    pose.pitch_rad = pose.pitch_rad.lerp(0.0, share);
    worn.set_if_neq(guise(&placed, share, !touring).unwrap_or_default());
    *circle = FlyCircle {
        bank_rad,
        in_front: placed.in_front,
        front: -placed.at.z * BEFORE_FLY,
        ..next
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    const DESK: Stage = Stage {
        corner: Vec2::new(-0.15, 0.32),
        middle: Vec2::new(0.0, 0.05),
        half_width: 0.15,
        tan: 0.414,
        aspect: 1.78,
    };
    const PHONE: Stage = Stage {
        corner: Vec2::new(-0.48, 0.27),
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
    fn it_stays_in_view_over_the_faucet_and_never_jumps() {
        // The faucet's picture as it lies on each view, down to its foot.
        for (stage, foot) in [(DESK, 0.9), (PHONE, 0.9)] {
            const DT: f32 = 0.02;
            let mut flying = (0..2_000)
                .map(|i| i as f32 * DT)
                .filter_map(|s| stage.on_water(s).map(|placed| (s, placed)));
            let mut before = flying.next().unwrap().1;
            for (s, now) in flying {
                assert!(now.at.distance(before.at) < 0.05, "at {s}");
                let turned = now.facing.angle_between(before.facing);
                assert!(turned < 0.2, "{turned} at {s}");
                // The water hides it as it starts to rise.
                if s > 8.5 {
                    let at = ndc(stage, now.at);
                    assert!(at.x.abs() < 0.95 && at.y > -foot, "{at} at {s}");
                }
                assert!((now.facing.length() - 1.0).abs() < 1e-3, "at {s}");
                before = now;
            }
        }
    }

    #[test]
    fn a_nymph_is_a_dragonfly_again_on_its_way_back() {
        let nymph = DESK.on_water(10.0).unwrap();
        let worn = guise(&nymph, 1.0, false).unwrap();
        assert_eq!((worn.shape, worn.folded), (Shape::Nymph, 1.0));
        let worn = guise(&nymph, 0.5, true).unwrap();
        assert_eq!((worn.shape, worn.folded), (Shape::Dragonfly, 0.5));
        // Round the hourglass it is what it is.
        assert_eq!(
            guise(&DESK.placed(Tour::Glass, 3.0).unwrap(), 1.0, false),
            None
        );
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
            .init_resource::<FlyGuise>()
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
        let mut step = |tour: Tour, updates: u32| {
            app.insert_resource(CloudPicture {
                image: (tour != Tour::None).then(Handle::default),
                area: Rect::from_center_size(Vec2::splat(0.5), Vec2::new(0.15, 0.27)),
                tour,
            });
            let mut far = Vec::new();
            for _ in 0..updates {
                app.update();
                far.push(-app.world().resource::<FlyPose>().translation.z);
            }
            let circle = *app.world().resource::<FlyCircle>();
            let worn = *app.world().resource::<FlyGuise>();
            (*app.world().resource::<FlyPose>(), circle, far, worn)
        };
        assert_eq!(step(Tour::None, 3).0, usual);
        // It comes forward without a jump, always before the glass.
        let (front, circle, far, _) = step(Tour::Glass, 34);
        assert!(far.windows(2).all(|w| w[1] <= w[0] + 1e-3), "{far:?}");
        assert!((front.translation.z + 10.0 * NEAR).abs() < 0.05);
        assert!((circle.glass_depth().unwrap() - 10.0 * GLASS).abs() < 1e-3);
        assert_eq!(circle.cloud_depth(), Some(10.0 * DEPTH_PAST_FLY));
        // Its size is this camera's, whatever the chase it came from made it.
        assert!((front.scale - fly_scale(10.0, std::f64::consts::FRAC_PI_4) as f32).abs() < 1e-3);
        // Half a round on it is behind.
        let (_, _, far, _) = step(Tour::Glass, 100);
        assert!(far.iter().copied().fold(0.0, f32::max) > 10.0 * GLASS);
        // The glass goes, and it is back in under a second.
        let (back, circle, _, _) = step(Tour::None, 20);
        assert_eq!((back, circle), (usual, FlyCircle::default()));
        // Over the faucet it is soon gone from where it is, and stays gone while the lake fills.
        let filling = Tour::Water { elapsed_s: 2.0 };
        for updates in [15, 60] {
            let (gone, circle, _, worn) = step(filling, updates);
            assert!(worn.away);
            assert_eq!(gone.translation, usual.translation);
            assert!(circle.glass_depth().is_some() && circle.in_front().is_none());
        }
        // The nymph comes up in the picture.
        let (nymph, _, _, worn) = step(Tour::Water { elapsed_s: 10.0 }, 1);
        assert_eq!((worn.shape, worn.away), (Shape::Nymph, false));
        assert_ne!(nymph.translation, usual.translation);
        // Water that comes while the lake still fills gives the fly back where it was.
        step(filling, 1);
        let (back, _, _, worn) = step(Tour::None, 20);
        assert_eq!((back, worn), (usual, FlyGuise::default()));
    }
}

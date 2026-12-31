//! Camera pose, spring arm, smoothing and presentation of the flying creature.

use super::swim::{SWIM_CHASE_M, keep_eye_in_water, water_chase_pose};
use super::*;
use crate::application::dive::Waters;
use crate::application::view::{Canals, IceFloes, REGION_NEAR_M};
use timefly_core::flight::chase::{CHASE_SINK_OVER_DEG, region_chase_elevation_deg};
use timefly_core::flight::dive::SWIM_MPS;
use timefly_core::flight::landing::{LandingRig, LandingView, landing_rig};
use timefly_core::flight::obstacles::sweep_share;

/// The chase camera's smoothing time constant (s).
pub const CHASE_SMOOTHING_S: f64 = 0.2;

/// Looking up under a roof, the eye comes in to this far (m) from the fly over the first
/// [`CHASE_SINK_OVER_DEG`] past the outdoor limit: swinging down from its usual distance, over
/// 10 m high in a hall, it would go through a side aisle's columns.
pub const INDOOR_FAR_M: f64 = 2.5;
/// Looking up indoors, the eye comes no nearer the fly than this (m) to stay off the floor; with
/// less room than that beneath it, the eye rises instead and the fly leaves the view.
pub const INDOOR_NEAREST_M: f64 = 0.5;
/// The camera moves to make room for the landing ring, and back, with this time constant (s)
/// *(call)*.
pub const LANDING_ROOM_EASE_S: f64 = 0.4;
/// How far to the side of the view's middle the ring may sit, as a share of the way to the edge.
const RING_SIDE_SHARE: f64 = 0.85;

/// Halvings of the search for the lowest eye that clears the ground behind the fly.
const CLEAR_HALVINGS: usize = 12;

/// The chase camera's spring arm (ruling R11-1): the line from the fly out to the camera is
/// swept with a sphere this big (m) against the trunks and boulders...
pub const CHASE_ARM_RADIUS_M: f64 = 0.05;
/// ...pulled in to the first hit at once, and eased back out with this time constant (s), so
/// strafing past a row of trunks does not pump the camera in and out.
pub const CHASE_ARM_EASE_S: f64 = 0.5;

/// The region camera's near plane (m) for an eye `eye_to_fly_m` from the fly and `eye_agl_m` over
/// the ground: 5% of the first, from 2 cm up to [`REGION_NEAR_M`], or up to [`NEAR_PER_AGL`] of the
/// second where that is more.
///
/// High up it has to be that far. OpenGL's clip space runs from -1 to 1, so there (WebGL 2) the
/// far end of a reversed depth is rounded in steps of about 3e-8: from 14 km up, a near plane of
/// 1 m told depths there apart by no less than 6 m, and by tens of metres farther off. The
/// ground's triangles showed through the rivers in patches that came and went as the camera
/// turned (Tony's Amazon shot, 2026-12-25).
pub fn region_near_m(eye_to_fly_m: f64, eye_agl_m: f64) -> f32 {
    let most = REGION_NEAR_M.max((NEAR_PER_AGL * eye_agl_m) as f32);
    (0.05 * eye_to_fly_m as f32).clamp(NEAR_LEAST_M, most)
}

/// How much of the eye's height over the ground the near plane may be: so little that it cuts
/// into no cliff or tower beside the eye.
const NEAR_PER_AGL: f64 = 0.01;
/// The least the near plane is (m): its corners then lie nearer the eye than the arm's
/// [`CHASE_ARM_RADIUS_M`], so an eye against a wall sees the wall whole.
const NEAR_LEAST_M: f32 = 0.02;
/// The near plane's corners are at most this many times as far from the eye as its middle: a
/// screen 21:9 at the region's field of view.
const NEAR_CORNER: f32 = 1.8;

/// [`region_near_m`] for an eye at `eye`, or less where that would cut into one of `obstacles`:
/// at most [`REGION_NEAR_M`], or [`NEAR_LEAST_M`] if that still would. From metres behind the fly,
/// an eye beside a wall looked through it.
pub(super) fn clear_near_m(
    eye: DVec3,
    eye_to_fly_m: f64,
    eye_agl_m: f64,
    obstacles: &[Obstacle],
) -> f32 {
    let near_m = region_near_m(eye_to_fly_m, eye_agl_m);
    [near_m, near_m.min(REGION_NEAR_M)]
        .into_iter()
        .find(|near_m| {
            let reach = f64::from(near_m * NEAR_CORNER);
            !obstacles.iter().any(|o| o.holds(eye, reach))
        })
        .unwrap_or(NEAR_LEAST_M)
}

/// The chase camera's spring arm (ruling R11-1): how much of the fly→eye line the camera may
/// take, as a share of it. Each frame the line from the fly out to the glided eye is swept
/// with a [`CHASE_ARM_RADIUS_M`] sphere against the trunks and boulders; a hit pulls the arm
/// in to it at once (the fly is never hidden behind bark or rock), and with the line clear it
/// eases back out ([`CHASE_ARM_EASE_S`]). A trunk beside the camera but off the line changes
/// nothing. The eye and the target scale toward the fly together, so the view keeps its
/// direction and the fly its place on screen. Foliage never shortens it (the plants' shader
/// fades leaves along the line instead).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ChaseArm {
    share: f64,
}

impl Default for ChaseArm {
    fn default() -> Self {
        ChaseArm { share: 1.0 }
    }
}

impl ChaseArm {
    /// The eye and target for a camera wanting `eye` and `target` behind the fly at `fly`,
    /// `dt_s` after the last frame.
    pub(crate) fn follow(
        &mut self,
        fly: DVec3,
        eye: DVec3,
        target: DVec3,
        obstacles: &[Obstacle],
        dt_s: f64,
    ) -> (DVec3, DVec3) {
        let hit = sweep_share(fly, eye, CHASE_ARM_RADIUS_M, obstacles);
        if hit <= self.share {
            self.share = hit;
        } else if dt_s > 0.0 {
            self.share += (hit - self.share) * (1.0 - (-dt_s / CHASE_ARM_EASE_S).exp());
        }
        Self::scaled(fly, eye, target, self.share)
    }

    /// `eye` and `target` cut in to the first hit of the fly→eye line, if any (after the
    /// clearance lift has moved the eye), the arm's share shortened to match.
    pub(crate) fn cut(
        &mut self,
        fly: DVec3,
        eye: DVec3,
        target: DVec3,
        obstacles: &[Obstacle],
    ) -> (DVec3, DVec3) {
        let hit = sweep_share(fly, eye, CHASE_ARM_RADIUS_M, obstacles);
        if hit < 1.0 {
            self.share *= hit;
            return Self::scaled(fly, eye, target, hit);
        }
        (eye, target)
    }

    fn scaled(fly: DVec3, eye: DVec3, target: DVec3, share: f64) -> (DVec3, DVec3) {
        (fly + (eye - fly) * share, fly + (target - fly) * share)
    }
}

/// When the wanted eye offset from the fly jumps by more than this many chase distances (a
/// region entered, a scripted height), the camera takes it at once instead of gliding.
pub const CHASE_SNAP_DISTANCES: f64 = 4.0;

/// One critically damped step of `dt_s` toward a fixed `target`, with time constant `tau_s`
/// (`x'' = −2x'/τ − (x − target)/τ²`, integrated exactly): from rest it never overshoots, and
/// after one time constant `2/e` of the gap remains. Returns the new position and velocity.
pub fn critically_damped(
    x: DVec3,
    v: DVec3,
    target: DVec3,
    dt_s: f64,
    tau_s: f64,
) -> (DVec3, DVec3) {
    let stepping = dt_s > 0.0 && tau_s > 0.0;
    if !stepping {
        return (x, v);
    }
    let omega = 1.0 / tau_s;
    let gap = x - target;
    let decay = (-omega * dt_s).exp();
    let temp = (v + gap * omega) * dt_s;
    (target + (gap + temp) * decay, (v - temp * omega) * decay)
}

/// The chase pose the camera wants for `fly`: [`chase_pose_at`] behind and above it at
/// [`chase_distance_m`] (close behind low down, M3's distance from 118 m up), looking
/// [`chase_look_pitch_deg`] down from [`region_chase_elevation_deg`] above it, so a tilt of the
/// view swings the eye round the fly (from straight ahead at 0° to directly overhead at 90°),
/// then lifted to [`CHASE_CLEARANCE_M`] over `ground_m(x, z)` (the drawn surface,
/// [`flight_surface_m`]: the higher of the drawn ground and the water).
pub fn region_chase_pose(fly: &FlyState, ground_m: impl Fn(f64, f64) -> f64) -> ChasePose {
    region_chase_pose_among(fly, ground_m, &[])
}

/// [`region_chase_pose`] keeping the eye clear of `obstacles` when tilted up indoors. Where the
/// ground behind the fly rises into an eye lower than [`CHASE_ELEVATION_DEG`], the eye goes up
/// round the fly as far as that first ([`clear_elevation_deg`]), which leaves the view's
/// direction alone.
pub fn region_chase_pose_among(
    fly: &FlyState,
    ground_m: impl Fn(f64, f64) -> f64,
    obstacles: &[Obstacle],
) -> ChasePose {
    region_chase_pose_rigged(fly, ground_m, obstacles, own_rig(fly))
}

/// The chase's own rig for `fly`, with no landing ring to make room for.
fn own_rig(fly: &FlyState) -> LandingRig {
    let look_deg = chase_look_pitch_deg(fly.pitch);
    LandingRig {
        elevation_deg: region_chase_elevation_deg(look_deg),
        look_deg,
        pull: 1.0,
    }
}

/// [`region_chase_pose_among`] with the eye where `rig` wants it.
fn region_chase_pose_rigged(
    fly: &FlyState,
    ground_m: impl Fn(f64, f64) -> f64,
    obstacles: &[Obstacle],
    rig: LandingRig,
) -> ChasePose {
    let p = fly.pos_m;
    let forward = heading(fly);
    let agl = p.y - ground_m(p.x, p.z);
    let look = rig.look_deg;
    let far = chase_distance_m(agl) * rig.pull;
    let room = |reach: f64| {
        let down = p - DVec3::Y * reach;
        let share = sweep_share(p, down, CHASE_ARM_RADIUS_M, obstacles);
        (reach * share - CHASE_ARM_RADIUS_M).min(agl - CHASE_CLEARANCE_M)
    };
    let (distance, elevation) = look_up_rig(look, far, rig.elevation_deg, room);
    let elevation = clear_elevation_deg(elevation, |e| {
        let eye = chase_pose_at(p, forward, DVec3::Y, distance, e, look).eye;
        eye.y >= ground_m(eye.x, eye.z) + CHASE_CLEARANCE_M
    });
    let pose = chase_pose_at(p, forward, DVec3::Y, distance, elevation, look);
    lift_above_ground(pose, |e| ground_m(e.x, e.z), CHASE_CLEARANCE_M)
}

/// The way the fly faces, level.
fn heading(fly: &FlyState) -> DVec3 {
    (Quat::from_rotation_y(fly.yaw) * Vec3::NEG_Z).as_dvec3()
}

/// The room made for the landing ring: what it takes off the chase's own rig. Eased by itself, so
/// the eye still follows a tilt of the view at once.
#[derive(Clone, Copy, Debug)]
struct LandingRoom {
    /// How much higher round the fly the eye sits (degrees).
    raised_deg: f64,
    /// How much further forward the view looks (degrees).
    tilted_deg: f64,
    /// How much further back the eye is (chase distances).
    pulled: f64,
}

impl LandingRoom {
    const NONE: LandingRoom = LandingRoom {
        raised_deg: 0.0,
        tilted_deg: 0.0,
        pulled: 0.0,
    };

    /// The room `landing`'s ring wants for `fly`, `chase_m` from the eye, in a view `aspect` times
    /// as wide as it is high.
    fn wanted(fly: &FlyState, landing: &LandingSpot, chase_m: f64, aspect: f64) -> Self {
        let Some(spot) = landing.spot else {
            return Self::NONE;
        };
        let half_height = f64::from(REGION_FOV_DEG / 2.0).to_radians().tan();
        let view = LandingView {
            fly: fly.pos_m,
            spot,
            forward: heading(fly),
            chase_m,
            side_tan: RING_SIDE_SHARE * aspect * half_height,
            may_tilt: !landing.own_tilt,
        };
        let own = own_rig(fly);
        let rig = landing_rig(&view, own);
        let room = LandingRoom {
            raised_deg: rig.elevation_deg - own.elevation_deg,
            tilted_deg: own.look_deg - rig.look_deg,
            pulled: rig.pull - own.pull,
        };
        Self::NONE.toward(room, landing.room())
    }

    /// `share` of the way from here to `to`.
    fn toward(self, to: LandingRoom, share: f64) -> Self {
        let mix = |a: f64, b: f64| a + (b - a) * share;
        LandingRoom {
            raised_deg: mix(self.raised_deg, to.raised_deg),
            tilted_deg: mix(self.tilted_deg, to.tilted_deg),
            pulled: mix(self.pulled, to.pulled),
        }
    }

    /// The chase's own rig for `fly` with this room made.
    fn rig(self, fly: &FlyState) -> LandingRig {
        let own = own_rig(fly);
        LandingRig {
            elevation_deg: own.elevation_deg + self.raised_deg,
            look_deg: own.look_deg - self.tilted_deg,
            pull: own.pull + self.pulled,
        }
    }
}

/// The least elevation (degrees) from `wanted` up at which the eye `clears` the ground, or
/// [`CHASE_ELEVATION_DEG`] if none below that does ([`lift_above_ground`] then lifts it on).
fn clear_elevation_deg(wanted: f64, clears: impl Fn(f64) -> bool) -> f64 {
    if wanted >= CHASE_ELEVATION_DEG || clears(wanted) {
        return wanted;
    }
    let (mut low, mut high) = (wanted, CHASE_ELEVATION_DEG);
    for _ in 0..CLEAR_HALVINGS {
        let mid = 0.5 * (low + high);
        if clears(mid) {
            high = mid;
        } else {
            low = mid;
        }
    }
    high
}

/// The eye's distance from the fly (m) and elevation above its horizon (degrees) for a chase
/// look of `look_deg`, from the `far` and `elevation_deg` wanted for it. Looking higher than
/// [`CHASE_LOOK_MIN_DEG`], as only a roof or the water allows, the eye comes in to
/// [`INDOOR_FAR_M`]. `room(reach)` is how far (m) the eye may sink below the fly, looked for as
/// far as `reach`: an eye wanted below the fly first comes nearer to keep to it (to
/// [`INDOOR_NEAREST_M`]), then stays higher.
pub(super) fn look_up_rig(
    look_deg: f64,
    far: f64,
    elevation_deg: f64,
    room: impl Fn(f64) -> f64,
) -> (f64, f64) {
    let past = ((CHASE_LOOK_MIN_DEG - look_deg) / CHASE_SINK_OVER_DEG).clamp(0.0, 1.0);
    let far = far + (far.min(INDOOR_FAR_M) - far) * past;
    if elevation_deg >= 0.0 {
        return (far, elevation_deg);
    }
    let drop = -elevation_deg.to_radians().sin();
    let room = room(far).max(0.0);
    let distance = far.min((room / drop).max(INDOOR_NEAREST_M));
    let elevation = -drop.min(room / distance).asin().to_degrees();
    (distance, elevation)
}

/// Returns a safe normalized camera up vector orthogonal enough to `view` to avoid
/// `Transform::looking_at` singularities.
fn safe_camera_up(view: DVec3, up: DVec3, fallback: DVec3) -> DVec3 {
    let view_dir = view.try_normalize().unwrap_or(DVec3::NEG_Z);
    for candidate in [up, fallback, DVec3::Y, DVec3::NEG_Z] {
        if let Some(u) = candidate.try_normalize()
            && u.cross(view_dir).length_squared() > 1e-6
        {
            return u;
        }
    }
    DVec3::X
}

/// The chase camera's glide, shared by the region and the globe: the eye's and the target's
/// **offsets from the fly** and the camera's **up** vector glide with [`critically_damped`]
/// smoothing ([`CHASE_SMOOTHING_S`]) and are added to where the fly is now. Translation is
/// followed rigidly; only turns, view changes and height changes glide.
#[derive(Clone, Debug, Default)]
pub struct ChaseGlide {
    /// The smoothed eye offset, target offset and camera up vector, each with its velocity;
    /// `None` until a world shows (and after it goes), so the next one starts in place.
    smooth: Option<[DVec3; 6]>,
}

impl ChaseGlide {
    pub(crate) fn reset(&mut self) {
        self.smooth = None;
    }

    /// The pose this frame for the fly at `fly` wanting `want`. `carry` turns the held offsets
    /// and up vector first: the rotation of the fly's frame since last frame that is travel, not
    /// a turn (the globe's up turning beneath a fly crossing it; identity in a flat region). A
    /// wanted eye more than [`CHASE_SNAP_DISTANCES`] × `chase_distance` from the held one is
    /// taken at once.
    pub(crate) fn follow(
        &mut self,
        fly: DVec3,
        want: &ChasePose,
        chase_distance: f64,
        carry: DQuat,
        dt_s: f64,
    ) -> ChasePose {
        let (want_eye, want_target) = (want.eye - fly, want.target - fly);
        let want_up = want.up.try_normalize().unwrap_or(DVec3::Y);
        let [eye_off, eye_v, target_off, target_v, up, up_v] = match self.smooth {
            Some(held) => {
                let [eye, eye_v, target, target_v, held_up, held_up_v] = held.map(|v| carry * v);
                if (eye - want_eye).length() <= CHASE_SNAP_DISTANCES * chase_distance {
                    let (eye, eye_v) =
                        critically_damped(eye, eye_v, want_eye, dt_s, CHASE_SMOOTHING_S);
                    let (target, target_v) =
                        critically_damped(target, target_v, want_target, dt_s, CHASE_SMOOTHING_S);
                    let (up, up_v) = if held_up.dot(want_up) < -0.99 {
                        (want_up, DVec3::ZERO)
                    } else {
                        critically_damped(held_up, held_up_v, want_up, dt_s, CHASE_SMOOTHING_S)
                    };
                    [eye, eye_v, target, target_v, up, up_v]
                } else {
                    [
                        want_eye,
                        DVec3::ZERO,
                        want_target,
                        DVec3::ZERO,
                        want_up,
                        DVec3::ZERO,
                    ]
                }
            }
            None => [
                want_eye,
                DVec3::ZERO,
                want_target,
                DVec3::ZERO,
                want_up,
                DVec3::ZERO,
            ],
        };
        self.smooth = Some([eye_off, eye_v, target_off, target_v, up, up_v]);
        let eye = fly + eye_off;
        let target = fly + target_off;
        ChasePose {
            eye,
            target,
            up: safe_camera_up(target - eye, up, want_up),
        }
    }
}

/// The fly's drawn-only motion, shared by the region and the globe: the bank into turns
/// ([`bank_step`]), the pitch with climbs ([`pitch_step`]) and the idle bob ([`hover_offset`]),
/// which fades in while the fly is left alone. None of them moves the flight state.
#[derive(Clone, Debug, Default)]
pub struct FlyFlourish {
    bank_rad: f32,
    pitch_rad: f32,
    /// How much of the idle bob shows, 0 to 1.
    hover: f32,
}

impl FlyFlourish {
    /// Steps the bank toward `yaw_rate` (rad/s, positive to the left), the pitch toward
    /// `climb` (the vertical speed over the climb keys' speed, [`pitch_step`]) and the bob toward
    /// `idle`; returns the bank, the pitch and the bob's height (along up) for a fly drawn at
    /// `scale`.
    pub(crate) fn step(
        &mut self,
        turn: FlyTurn,
        dt_s: f32,
        t_s: f32,
        scale: f32,
    ) -> (f32, f32, f32) {
        self.bank_rad = bank_step(self.bank_rad, turn.yaw_rate, dt_s);
        self.pitch_rad = pitch_step(self.pitch_rad, turn.climb, dt_s);
        let ease = 1.0 - (-dt_s / HOVER_EASE_S).exp();
        self.hover += (f32::from(u8::from(turn.idle)) - self.hover) * ease;
        (
            self.bank_rad,
            self.pitch_rad,
            self.hover * hover_offset(t_s, scale),
        )
    }
}

/// How the fly moved over the last frame, for [`FlyFlourish::step`].
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct FlyTurn {
    /// The heading's turn rate (rad/s, positive to the left).
    pub(crate) yaw_rate: f32,
    /// The vertical speed over the speed the climb keys fly at (1 climbing at full speed).
    pub(crate) climb: f32,
    /// Whether the fly did not move at all.
    pub(crate) idle: bool,
}

/// The chase camera's smoothed pose and the fly's visual state between frames.
#[derive(Resource, Clone, Debug, Default)]
pub struct FlyChase {
    glide: ChaseGlide,
    arm: ChaseArm,
    /// The fly's state last frame, for the yaw rate and whether it is idle.
    last: Option<FlyState>,
    flourish: FlyFlourish,
    /// The room made for the landing ring (`None` until the fly is first followed).
    room: Option<LandingRoom>,
    /// Whether it follows the nymph under the water.
    under: bool,
}

impl FlyChase {
    /// Forgets the glide, the last state and the flourish: the next frame starts at the wanted
    /// pose (a placement into the region: the dive's swap, the launch region).
    pub(crate) fn reset(&mut self) {
        *self = FlyChase::default();
    }

    /// The fly was moved from `from` to where it is, and turned by `yaw`, by what it is in: the
    /// camera comes along, and it is no motion of the fly's own.
    pub(super) fn carry(&mut self, from: DVec3, fly: &FlyState, yaw: f32) {
        let turn = DQuat::from_rotation_y(f64::from(yaw));
        if let Some(held) = &mut self.glide.smooth {
            *held = held.map(|v| turn * v);
        }
        if let Some(last) = &mut self.last {
            last.pos_m += fly.pos_m - from;
            last.yaw += yaw;
            last.bounce = fly.bounce;
            last.pushing = fly.pushing;
        }
    }
}

/// The camera's pose this frame and what the fly's drawn motion is measured against.
struct Followed {
    shown: ChasePose,
    /// The eye's height over the ground (m), 0 under water.
    eye_agl_m: f64,
    /// The fly's height over what is under it (m), for its drawn size.
    agl: f64,
    /// The speed (m/s) the climb controls moved it at last frame.
    climb_mps: f32,
}

impl FlyChase {
    /// Follows the fly over `ground`: with room for the ring at `landing` in a view `aspect` times
    /// as wide as it is high, smoothed, cut in where a trunk or a boulder stands between, and clear
    /// of the ground.
    fn follow_fly(
        &mut self,
        fly: &FlyState,
        ground: impl Fn(f64, f64) -> f64,
        obstacles: &[Obstacle],
        (landing, aspect): (&LandingSpot, f64),
        dt: f64,
    ) -> Followed {
        let chase_m = chase_distance_m(fly.pos_m.y - ground(fly.pos_m.x, fly.pos_m.z));
        let wanted = LandingRoom::wanted(fly, landing, chase_m, aspect);
        let ease = 1.0 - (-dt / LANDING_ROOM_EASE_S).exp();
        let room = self.room.map_or(wanted, |held| held.toward(wanted, ease));
        self.room = Some(room);
        let rig = room.rig(fly);
        let want = region_chase_pose_rigged(fly, &ground, obstacles, rig);

        // Smooth in the fly's frame (`ChaseGlide`); then the spring arm keeps trunks and boulders
        // from between the camera and the fly (ruling R11-1), and the result is lifted again, so
        // the glide never dips into the ground (cut again if the lift put a trunk in the way).
        let fly_m = fly.pos_m;
        let agl = fly_m.y - ground(fly_m.x, fly_m.z);
        let glided = self
            .glide
            .follow(fly_m, &want, chase_m * rig.pull, DQuat::IDENTITY, dt);
        let (eye, target) = self
            .arm
            .follow(fly_m, glided.eye, glided.target, obstacles, dt);
        let lifted = lift_above_ground(
            ChasePose {
                eye,
                target,
                up: glided.up,
            },
            |e| ground(e.x, e.z),
            CHASE_CLEARANCE_M,
        );
        let (eye, target) = self.arm.cut(fly_m, lifted.eye, lifted.target, obstacles);
        let up = safe_camera_up(target - eye, lifted.up, want.up);
        Followed {
            shown: ChasePose { eye, target, up },
            eye_agl_m: eye.y - ground(eye.x, eye.z),
            agl,
            // Against the speed the climb keys flew at from last frame's height.
            climb_mps: fly_speed(self.last.map_or(agl, |last| {
                last.pos_m.y - ground(last.pos_m.x, last.pos_m.z)
            }) as f32),
        }
    }

    /// Follows the nymph through `waters`, the same way, between the bed and the surface.
    fn follow_nymph(
        &mut self,
        fly: &FlyState,
        waters: &Waters,
        obstacles: &[Obstacle],
        dt: f64,
    ) -> Followed {
        let fly_m = fly.pos_m;
        let want = water_chase_pose(fly, waters);
        let glided = self
            .glide
            .follow(fly_m, &want, SWIM_CHASE_M, DQuat::IDENTITY, dt);
        let (eye, target) = self
            .arm
            .follow(fly_m, glided.eye, glided.target, obstacles, dt);
        let pose = ChasePose {
            eye,
            target,
            up: glided.up,
        };
        Followed {
            shown: keep_eye_in_water(fly_m, pose, waters),
            eye_agl_m: 0.0,
            agl: 0.0,
            climb_mps: SWIM_MPS as f32,
        }
    }
}

/// Whether a region's fly writes this altitude.
fn regions(altitude: Altitude) -> bool {
    matches!(altitude, Altitude::Metres { .. } | Altitude::Depth(_))
}

/// What the camera makes room for (the landing ring), and what it keeps clear of: what is near, a
/// mine's roof, the water and its ice.
type Surroundings<'w> = (
    Option<Res<'w, LandingSpot>>,
    Option<Res<'w, NearObstacles>>,
    Option<Res<'w, Underground>>,
    Option<Res<'w, DiveState>>,
    Option<Res<'w, IceFloes>>,
    Option<Res<'w, Canals>>,
);

/// Places the region camera behind and above [`FlyState`] (smoothed, and always clear of the
/// ground) and writes the dragonfly's [`FlyPose`] and the overlay's [`FlyAltitude`]. The pose is
/// worked out in region-local f64; the [`RenderOrigin`] recentres on the eye, and the camera's
/// and the fly's transforms are written in render space against it.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub fn apply_fly(
    fly: Res<FlyState>,
    scene: Option<Res<DrawnRegion>>,
    time: Res<Time>,
    mut origin: ResMut<RenderOrigin>,
    mut chase: ResMut<FlyChase>,
    mut pose: ResMut<FlyPose>,
    mut altitude: ResMut<FlyAltitude>,
    (landing, near, underground, dive, floes, canals): Surroundings,
    mut cameras: Query<(&mut Transform, &Camera, Option<&mut Projection>)>,
) {
    let region = scene
        .as_ref()
        .and_then(|s| cameras.get_mut(s.camera).ok().map(|c| (s, c)));
    let Some((scene, (mut camera, camera_settings, projection))) = region else {
        chase.glide.reset();
        chase.arm = ChaseArm::default();
        chase.room = None;
        chase.last = None;
        if altitude.0.is_some_and(regions) {
            altitude.0 = None;
        }
        return;
    };
    let grid = &scene.grid;
    let dt = time.delta_secs_f64();
    let fly_m = fly.pos_m;
    let obstacles = near.as_deref().map_or(&[][..], |n| &n.0);
    let under = dive.as_deref().and_then(DiveState::view);
    if chase.under != under.is_some() {
        // Through the surface, under the froth: the camera starts afresh on the other side.
        *chase = FlyChase {
            under: under.is_some(),
            ..default()
        };
    }
    let Followed {
        shown,
        eye_agl_m,
        agl,
        climb_mps,
    } = if under.is_some() {
        let waters = Waters::new(grid, floes.as_deref(), fly_m.xz()).with_canals(canals.as_deref());
        chase.follow_nymph(&fly, &waters, obstacles, dt)
    } else {
        let ground = Underground::floor_from(underground.as_deref(), fly_m, |x, z| {
            flight_surface_m(grid, &scene.settings, x, z)
        });
        let aspect = match projection.as_deref() {
            Some(Projection::Perspective(p)) => f64::from(p.aspect_ratio),
            _ => 1.0,
        };
        let landing = landing.as_deref().copied().unwrap_or_default();
        chase.follow_fly(&fly, &ground, obstacles, (&landing, aspect), dt)
    };
    // The near plane follows the eye's distance to the fly and its height, and keeps out of what is
    // beside the eye.
    let eye_to_fly_m = (shown.eye - fly_m).length();
    let near_m = clear_near_m(shown.eye, eye_to_fly_m, eye_agl_m, obstacles);
    if let Some(mut projection) = projection
        && let Projection::Perspective(p) = projection.as_ref()
        && (p.near != near_m || p.near_clip_plane.w != -near_m)
        && let Projection::Perspective(p) = projection.as_mut()
    {
        p.near = near_m;
        p.near_clip_plane.w = -near_m;
    }
    // Render space, recentred on the eye first, so everything drawn this frame shares one
    // origin (on screen or held off it, the region is drawn around its own camera). Changed
    // only when it moves.
    let mut recentred = *origin;
    if recentred.recentre(shown.eye.xz()) {
        *origin = recentred;
        debug!(origin_m = ?origin.origin_m, "render origin recentred");
    }
    let want_camera = Transform::from_translation(origin.to_render(shown.eye))
        .looking_at(origin.to_render(shown.target), shown.up.as_vec3());
    if *camera != want_camera {
        *camera = want_camera;
    }

    // The fly: its size on screen held by the camera's distance; banked by its turn rate,
    // pitched by its climb and bobbing while left alone (all drawn only, never moving
    // `FlyState`).
    let dt_s = time.delta_secs();
    let turn = match chase.last {
        Some(last) if dt_s > 0.0 => FlyTurn {
            yaw_rate: (fly.yaw - last.yaw) / dt_s,
            climb: (fly.pos_m.y - last.pos_m.y) as f32 / dt_s / climb_mps,
            idle: last == *fly,
        },
        Some(last) => FlyTurn {
            idle: last == *fly,
            ..default()
        },
        None => FlyTurn {
            idle: true,
            ..default()
        },
    };
    chase.last = Some(*fly);
    // True size low down, the screen share high up.
    let scale = region_fly_scale(
        (shown.eye - fly_m).length(),
        f64::from(REGION_FOV_DEG.to_radians()),
        agl,
    ) as f32;
    let (bank_rad, pitch_rad, bob) = chase.flourish.step(turn, dt_s, time.elapsed_secs(), scale);
    let next = FlyPose {
        translation: origin.to_render(fly_m + DVec3::Y * f64::from(bob)),
        rotation: Quat::from_rotation_y(fly.yaw),
        scale,
        bank_rad,
        pitch_rad,
    };
    // Only the world on screen writes the pose: a region held while the globe draws (a
    // preload, a swap) leaves it to the globe.
    if camera_settings.is_active && *pose != next {
        *pose = next;
    }

    // The overlay shows the fly's altitude (ASL and AGL) while the region is on screen.
    let reading = if camera_settings.is_active {
        Some(under.map_or(
            Altitude::Metres {
                asl_m: fly.pos_m.y as f32,
                agl_m: agl.max(0.0) as f32,
            },
            |w| Altitude::Depth(w.depth_m as f32),
        ))
    } else if altitude.0.is_some_and(regions) {
        None
    } else {
        altitude.0
    };
    if altitude.0 != reading {
        altitude.0 = reading;
    }
}

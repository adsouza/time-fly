//! Flight input integration, collision response and motion within the region.
//!
//! The step is a pure function ([`fly_step`]), like M1's orbit camera. Its rules:
//!
//! - **Speed scales with height above the surface** ([`fly_speed`]): one [`SPEED_PER_M_AGL`] of
//!   the height per second, so every height feels as quick to cross, never under
//!   [`MIN_SPEED_MPS`] (2 m/s since M4: grass height is slow enough to look at).
//! - **Clearance.** The fly never ends a step below `surface + FLY_CLEARANCE_M` (0.5 m since M4
//!   Task 11; M3's 150 m is navigation's `NAV_FLOOR_M`), the surface being the drawn one
//!   ([`flight_surface_m`]): the higher of LOD 0's drawn ground (with its detail relief) and the
//!   water (the sea at `y = 0`, a lake, a river). A dry basin below sea level is ground like any
//!   other. A step is split into substeps of at most [`MAX_SUBSTEP_M`], or [`LOW_SUBSTEP_M`]
//!   below [`LOW_SUBSTEP_AGL_M`] or among obstacles reaching the fly's height, and the floor is
//!   applied after each, so a long boosted step follows the terrain instead of tunnelling
//!   through a ridge, and a low one never steps over a thin trunk.
//! - **Obstacles: bounce, or slide** (M4 design §5.5, §8 A6). After each substep the fly (a
//!   [`FLY_RADIUS_M`] sphere) is pushed out of every trunk ([`Obstacle::Capsule`], horizontally),
//!   boulder ([`Obstacle::Sphere`]), building and hull ([`Obstacle::OrientedBox`], M5 Task 11)
//!   it is in, along the contact normal, and its motion into
//!   the obstacle is removed for the rest of the step: it slides. Faster than [`BOUNCE_MIN_MPS`]
//!   into it, and with no bounce in the last [`BOUNCE_COOLDOWN_S`], it also bounces: a velocity
//!   of [`BOUNCE_RESTITUTION`] times the speed in, along the normal, held in
//!   [`FlyState::bounce`] and fading to nothing over [`BOUNCE_DECAY_S`] ([`bounce_share`]),
//!   added to the player's motion, once per push (ruling R11-2: a further bounce off the same
//!   obstacle waits until the keys stop pushing into it or the fly slides clear of it,
//!   [`FlyState::pushing`]); each bounce is
//!   reported ([`fly_step_reporting`]) and the shell
//!   sends it as [`FlyBumped`]. A substep the push-outs cannot resolve (wedged between two
//!   obstacles) is undone, so the fly never ends inside one. Contacts never turn the fly. The
//!   obstacles are the drawn trunks, boulders, buildings and hulls near it, `application::view::NearObstacles`.
//! - **A soft ceiling** at [`CAMERA_CEILING_M`], the region's cloud base: climbing slows over
//!   the last [`CEILING_EASE_M`] (to no less than [`CEILING_MIN_EASE`] of its speed) and stops
//!   at the ceiling.
//! - **No edge here:** the inner field's edge ([`EDGE_M`]) is crossed by a hop to the
//!   neighbouring region (M3 Task 9, `crate::navigation`), which replaced M2's soft edge.
//!   Navigation also decides when the keys fly at all (`NavPhase::fly_controls`): during a
//!   hop's lift the height is the lift's, and while it holds in the cloud the fly drifts. A
//!   confined step stops on the edge exactly (in f64, `confine_m`).

use super::*;
use timefly_core::flight::altitudes::CHASE_OVERHEAD_MIN_AGL_M;
use timefly_core::flight::obstacles::CONTACT_SLOP_M;
use timefly_core::flight::speed::cap_vertical_speed_while_cruising;

/// The next camera state. `surface_m(x, z)` is the drawn surface's height at local metres, the
/// floor: the region's [`flight_surface_m`] (the drawn ground with its relief, or the water
/// standing over it; sea level is `y = 0`). See the module docs for the rules. The position moves in f64; the
/// direction and speed are worked out in f32.
pub fn fly_step(
    state: FlyState,
    input: FlyInput,
    surface_m: impl Fn(f64, f64) -> f64,
    obstacles: &[Obstacle],
) -> FlyState {
    fly_step_reporting(state, input, surface_m, obstacles).0
}

/// Maximum vertical elevation angle (degrees) when orbiting around a pivot, keeping the fly off
/// the zenith/nadir singularity.
const MAX_ORBIT_ELEV_DEG: f64 = 80.0;

/// One frame of true orbit in a region: swings `state` around `pivot` horizontally by `delta.x`
/// and vertically by `delta.y` (logical pixels, y down), turning `yaw` and tilting `pitch` to
/// keep facing `pivot`, and sweeping through [`sweep_fly`] so ground clearance, obstacles,
/// ceiling and inner-field confinement still apply.
#[expect(
    clippy::too_many_arguments,
    reason = "pure orbit step matching fly_step"
)]
pub fn orbit_fly_step(
    state: FlyState,
    pivot: DVec3,
    delta: Vec2,
    dt_s: f32,
    confined: bool,
    indoors: bool,
    surface_m: impl Fn(f64, f64) -> f64,
    obstacles: &[Obstacle],
) -> (FlyState, Option<FlyBumped>) {
    let dt = if dt_s.is_finite() {
        dt_s.clamp(0.0, MAX_STEP_S)
    } else {
        0.0
    };
    let d_yaw = -delta.x * LOOK_RADIANS_PER_PX;
    let new_yaw = state.yaw + d_yaw;
    let overhead =
        state.pos_m.y - surface_m(state.pos_m.x, state.pos_m.z) >= CHASE_OVERHEAD_MIN_AGL_M;
    let look_input = FlyInput {
        look_delta: if overhead {
            Vec2::new(delta.x, 0.0)
        } else {
            delta
        },
        dt_s: dt,
        indoors,
        ..default()
    };
    let new_pitch = view_pitch(&state, &look_input, true, None);
    let d_pitch = new_pitch - state.pitch;
    let off = state.pos_m - pivot;
    let off_h = bevy::math::DQuat::from_rotation_y(f64::from(d_yaw)) * off;
    let r = off_h.length();
    if r <= 1e-6 || dt <= 0.0 {
        return (
            FlyState {
                yaw: new_yaw,
                pitch: new_pitch,
                ..state
            },
            None,
        );
    }
    let horiz = off_h.xz();
    let r_h = horiz.length();
    let elev = off_h.y.atan2(r_h);
    let max_elev = MAX_ORBIT_ELEV_DEG.to_radians();
    let new_elev = (elev - f64::from(d_pitch)).clamp(-max_elev, max_elev);
    let u_xz = if r_h > 1e-6 {
        horiz / r_h
    } else {
        let fwd = Quat::from_rotation_y(new_yaw) * Vec3::NEG_Z;
        bevy::math::DVec2::new(f64::from(-fwd.x), f64::from(-fwd.z)).normalize_or_zero()
    };
    let new_off = DVec3::new(
        u_xz.x * r * new_elev.cos(),
        r * new_elev.sin(),
        u_xz.y * r * new_elev.cos(),
    );
    let velocity = (pivot + new_off - state.pos_m) / f64::from(dt);
    let (moved, bumped) = sweep_fly(state, velocity, dt, confined, surface_m, obstacles);
    (
        FlyState {
            yaw: new_yaw,
            pitch: new_pitch,
            ..moved
        },
        bumped,
    )
}

/// [`fly_step`], and the bounce it started, if any (the shell sends it as [`FlyBumped`]).
pub fn fly_step_reporting(
    state: FlyState,
    input: FlyInput,
    surface_m: impl Fn(f64, f64) -> f64,
    obstacles: &[Obstacle],
) -> (FlyState, Option<FlyBumped>) {
    let dt = step_dt(&input);
    let FlyWish { yaw, velocity, agl } = fly_wish(&state, &input, &surface_m);
    let agl_m = f64::from(agl);
    let overhead = agl_m >= CHASE_OVERHEAD_MIN_AGL_M;
    let auto_look = if overhead || input.look_delta.y == 0.0 {
        let fwd = (Quat::from_rotation_y(yaw) * Vec3::NEG_Z).as_dvec3();
        timefly_core::flight::chase::motion_look_pitch_deg(agl_m, velocity.dot(fwd), velocity.y)
    } else {
        None
    };
    let pitch_input = if overhead {
        FlyInput {
            look_delta: Vec2::new(input.look_delta.x, 0.0),
            ..input
        }
    } else {
        input
    };
    let pitch = view_pitch(&state, &pitch_input, velocity != DVec3::ZERO, auto_look);
    let (moved, bumped) = sweep_fly(state, velocity, dt, input.confined, surface_m, obstacles);
    (
        FlyState {
            yaw,
            pitch,
            ..moved
        },
        bumped,
    )
}

/// The moving half of [`fly_step`] (its sweep): the fly moved at `velocity` (region-local m/s,
/// plus any bounce it carries) for `dt_s` seconds over `surface_m`, in substeps floored at
/// [`FLY_CLEARANCE_M`] and pushed out of `obstacles` (the module docs' rules), and the bounce it
/// started, if any. The heading and pitch are left as they are. A scripted driver (the
/// low-flight bench, M4 Task 13) moves the fly with it too, so its path never passes through a
/// trunk or a boulder.
///
/// **Descent-aware substeps** (M4 Task 13, F1 review): a step that descends into the low band
/// (or among obstacles) from above it takes long substeps down to the top of that band (the
/// higher of [`LOW_SUBSTEP_AGL_M`] over the surface under its start and its end and the
/// highest obstacle's top) and the short ones only below, so the 1,024-substep cap applies to
/// the part near the ground: a 0.5 s hitch frame's fast descent from 1 km no longer steps over
/// a boulder's flank.
pub fn sweep_fly(
    state: FlyState,
    velocity: DVec3,
    dt_s: f32,
    confined: bool,
    surface_m: impl Fn(f64, f64) -> f64,
    obstacles: &[Obstacle],
) -> (FlyState, Option<FlyBumped>) {
    let dt = if dt_s.is_finite() { dt_s.max(0.0) } else { 0.0 };
    let mut velocity = velocity;
    let p = state.pos_m;
    let agl = (p.y - surface_m(p.x, p.z)) as f32;

    // One bounce per push (ruling R11-2): re-armed once the keys stop pushing into the last
    // bounce's normal, or once the fly has slid clear of that obstacle (a throttle held into
    // it pushes forever).
    let mut pushing = state.pushing.filter(|(o, n)| {
        -velocity.dot(n.as_dvec3()) >= f64::from(BOUNCE_MIN_MPS) && heads_into(o, p, velocity)
    });

    // Substeps: short low down or among obstacles that reach the fly's height, so a thin trunk
    // is never stepped over; else long, each still floored.
    let mut bounce = state.bounce.as_dvec3();
    let mut since = state.since_bounce_s;
    let sink = velocity.y.min(0.0) + bounce.y.min(0.0);
    let descent = sink * f64::from(dt);
    let obstacle_top = obstacles
        .iter()
        .map(|o| o.top_m() - o.travel_m().y.min(0.) + f64::from(FLY_RADIUS_M))
        .fold(f64::NEG_INFINITY, f64::max);
    let among = obstacle_top >= p.y + descent;
    let low = f64::from(agl) + descent < f64::from(LOW_SUBSTEP_AGL_M) || among;
    // The substeps' phases, each `(seconds, longest substep)`: long above the low band, short in
    // it. A descent from above the band (and every obstacle) reaches it after `band_s` and the
    // floor after `floor_s`; each phase's substeps follow the distance moved in it (after the
    // floor, only the horizontal motion), so a fast drop's few metres near the ground get the
    // short substeps whatever it covered above.
    let horizontal = velocity.xz().length() + bounce.length();
    let long = f64::from(MAX_SUBSTEP_M);
    let short = f64::from(LOW_SUBSTEP_M);
    let phases: [(f32, f64, f64); 3] = if !low {
        [
            (dt, horizontal * f64::from(dt), long),
            (0.0, 0.0, short),
            (0.0, 0.0, short),
        ]
    } else if sink < 0.0 {
        let end = p + (velocity + bounce) * f64::from(dt);
        let (under, under_end) = (surface_m(p.x, p.z), surface_m(end.x, end.z));
        let band_top = (under.max(under_end) + f64::from(LOW_SUBSTEP_AGL_M)).max(obstacle_top);
        let floor = under.min(under_end) + f64::from(FLY_CLEARANCE_M);
        let whole = f64::from(dt);
        let band_s = ((p.y - band_top) / -sink).clamp(0.0, whole);
        let floor_s = ((p.y - floor) / -sink).clamp(band_s, whole);
        let speed = horizontal - sink;
        let (band, floor) = (band_s as f32, floor_s as f32);
        [
            (band, speed * band_s, long),
            (floor - band, speed * (floor_s - band_s), short),
            (dt - floor, horizontal * (whole - floor_s), short),
        ]
    } else {
        let reach = (velocity.length() + bounce.length()) * f64::from(dt);
        [(dt, reach, short), (0.0, 0.0, short), (0.0, 0.0, short)]
    };
    // Bound relative motion, including a train passing a hovering fly.
    let inv_dt = if dt > 0. { 1. / f64::from(dt) } else { 0. };
    let fastest = obstacles
        .iter()
        .map(|o| o.travel_m().length_squared())
        .fold(0., f64::max)
        .sqrt()
        * inv_dt;
    let steps = phases
        .into_iter()
        .filter(|&(secs, _, _)| secs > 0.0)
        .flat_map(|(secs, reach, longest)| {
            let n = ((reach + fastest * f64::from(secs)) / longest)
                .ceil()
                .clamp(1.0, 1_024.0) as u32;
            (0..n).map(move |_| secs / n as f32)
        })
        // Even with no elapsed time the floor and obstacle checks still apply.
        .chain((dt == 0.0).then_some(0.0));
    let radius = f64::from(FLY_RADIUS_M);
    let floor_at = |q: DVec3| surface_m(q.x, q.z) + f64::from(FLY_CLEARANCE_M);
    let confine = |next: &mut DVec3, from: DVec3| {
        if confined {
            let to = timefly_core::flight::hop::confine_m(from.xz(), next.xz());
            next.x = to.x;
            next.z = to.y;
        }
    };
    let mut pos = p;
    let mut bumped = None;
    let mut elapsed = 0.;
    for h in steps {
        elapsed += f64::from(h);
        // Express the fly in each moving box's final frame of reference.
        let remaining = if dt > 0. {
            (1. - elapsed * inv_dt).max(0.)
        } else {
            0.
        };
        let relative = |o: &Obstacle, q| q + o.travel_m() * remaining;
        let from = pos;
        let fade = bounce_share(since, since + h);
        let mut next = pos + (velocity + bounce * f64::from(fade)) * f64::from(h);
        confine(&mut next, from);
        since += h;
        next.y = next.y.min(f64::from(CAMERA_CEILING_M)).max(floor_at(next));
        // Out of every obstacle the fly is in: pushed out along the contact normal, its motion
        // into it removed for the rest of the step, and a bounce if it came in fast enough.
        let mut clear = obstacles.is_empty();
        for _ in 0..4 {
            let mut touched = false;
            for o in obstacles {
                let Some(c) = o.contact(relative(o, next), radius) else {
                    continue;
                };
                touched = true;
                next += c.normal * (c.depth_m + CONTACT_SLOP_M);
                confine(&mut next, from);
                next.y = next.y.max(floor_at(next));
                let now = bounce * f64::from(bounce_share(since, since));
                let into = -(velocity + now - o.velocity_mps()).dot(c.normal);
                if into <= 0.0 {
                    continue;
                }
                velocity -= c.normal * velocity.dot(c.normal).min(0.0);
                bounce -= c.normal * bounce.dot(c.normal).min(0.0);
                let fast = into as f32 > BOUNCE_MIN_MPS;
                let pushed = pushing.is_some_and(|(held, _)| held == *o);
                if fast && since >= BOUNCE_COOLDOWN_S && bumped.is_none() && !pushed {
                    bounce = c.normal * into * f64::from(BOUNCE_RESTITUTION);
                    since = 0.0;
                    pushing = Some((*o, c.normal.as_vec3()));
                    bumped = Some(FlyBumped {
                        surface: match o {
                            Obstacle::Capsule { .. } => BumpSurface::Wood,
                            Obstacle::Sphere { .. } | Obstacle::Rock(_) => BumpSurface::Rock,
                            Obstacle::MovingBox { .. }
                            | Obstacle::OrientedBox { .. }
                            | Obstacle::Shell { .. }
                            | Obstacle::Slab { .. }
                            | Obstacle::Plate { .. } => BumpSurface::Wall,
                        },
                        normal: c.normal.as_vec3(),
                        speed_mps: into as f32,
                    });
                }
            }
            if !touched {
                clear = true;
                break;
            }
        }
        // Wedged where the push-outs disagree (between two obstacles, or a boulder over the
        // floor): the substep is undone, so the fly never ends inside anything.
        let wedged = !clear && obstacles.iter().any(|o| o.holds(relative(o, next), radius));
        pos = if wedged { from } else { next };
    }
    // The bounce is over once it has faded; the cooldown's clock stops at its end, so a fly
    // left alone settles.
    if since >= BOUNCE_DECAY_S {
        bounce = DVec3::ZERO;
    }
    (
        FlyState {
            pos_m: pos,
            bounce: bounce.as_vec3(),
            since_bounce_s: since.min(BOUNCE_COOLDOWN_S),
            pushing,
            ..state
        },
        bumped,
    )
}

/// Whether the fly at `p`, moving at `velocity`, is against `obstacle` or would meet it going
/// straight on: a [`FLY_RADIUS_M`] sphere swept along the velocity's direction, far enough to
/// pass it, touches it. Once it no longer does the fly has slid clear (or stopped, or turned
/// away), and the obstacle may bounce it again ([`FlyState::pushing`]).
pub fn heads_into(obstacle: &Obstacle, p: DVec3, velocity: DVec3) -> bool {
    let radius = f64::from(FLY_RADIUS_M);
    if obstacle.holds(p, radius) {
        return true;
    }
    let Some(dir) = velocity.try_normalize() else {
        return false;
    };
    let (anchor, extent) = (obstacle.anchor(), obstacle.extent_m());
    let reach = p.distance(anchor) + extent + radius;
    obstacle.sweep(p, p + dir * reach, radius).is_some()
}

/// A step's frame time: `input.dt_s` within `0..=MAX_STEP_S` (0 when not finite).
fn step_dt(input: &FlyInput) -> f32 {
    if input.dt_s.is_finite() {
        input.dt_s.clamp(0.0, MAX_STEP_S)
    } else {
        0.0
    }
}

/// The view pitch (radians) after a step's drag (and optional motion-driven target
/// `auto_look_deg`): up to [`MAX_PITCH_DEG`], or to [`INDOOR_MAX_PITCH_DEG`] indoors
/// ([`FlyInput::indoors`]). A view tilted higher than that as the fly comes out comes down at
/// [`OUTDOOR_PITCH_DEG_PER_S`], but only while the fly is `moving`: a view restored indoors keeps
/// its tilt until the building has loaded round it.
fn view_pitch(state: &FlyState, input: &FlyInput, moving: bool, auto_look_deg: Option<f64>) -> f32 {
    let highest = MAX_PITCH_DEG.to_radians();
    let wanted = (state.pitch - input.look_delta.y * LOOK_RADIANS_PER_PX).clamp(
        MIN_PITCH_DEG.to_radians(),
        INDOOR_MAX_PITCH_DEG.to_radians(),
    );
    let dt = step_dt(input);
    if let Some(look_deg) = auto_look_deg {
        let target = pitch_for_look_deg(look_deg).to_radians();
        let ease = if dt > 0.0 {
            1.0 - (-dt / AUTO_PITCH_EASE_S).exp()
        } else {
            0.0
        };
        let mut next = wanted + (target - wanted) * ease;
        if (next - target).abs() < 1e-5 {
            next = target;
        }
        if !input.indoors && wanted > highest {
            next = next.min((wanted - OUTDOOR_PITCH_DEG_PER_S.to_radians() * dt).max(highest));
        }
        return next.clamp(
            MIN_PITCH_DEG.to_radians(),
            INDOOR_MAX_PITCH_DEG.to_radians(),
        );
    }
    if wanted <= highest || input.indoors {
        return wanted;
    }
    let back = if moving {
        OUTDOOR_PITCH_DEG_PER_S.to_radians() * dt
    } else {
        0.0
    };
    (wanted.min(state.pitch) - back).max(highest)
}

/// The heading and view pitch (radians) after `input`'s turn and drag, for a fly that something
/// other than [`fly_step`] moves (the nymph under the water); `moving` as [`view_pitch`] takes it.
pub fn look_step(state: &FlyState, input: &FlyInput, moving: bool) -> (f32, f32) {
    (
        turned_yaw(state, input),
        view_pitch(state, input, moving, None),
    )
}

/// The heading (radians) after a step's turn and drag.
fn turned_yaw(state: &FlyState, input: &FlyInput) -> f32 {
    let turn = input.turn.clamp(-1.0, 1.0) * TURN_DEG_PER_S.to_radians() * step_dt(input);
    state.yaw - input.look_delta.x * LOOK_RADIANS_PER_PX - turn
}

/// What a step's keys and drag ask for, before any contact: the new heading, the velocity
/// (region-local m/s) and the height above the surface it was reckoned at.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct FlyWish {
    pub yaw: f32,
    pub velocity: DVec3,
    pub agl: f32,
}

/// [`FlyWish`] for `state` under `input` over `surface_m` (the start of [`fly_step`]).
pub fn fly_wish(
    state: &FlyState,
    input: &FlyInput,
    surface_m: &impl Fn(f64, f64) -> f64,
) -> FlyWish {
    let yaw = turned_yaw(state, input);
    let p = state.pos_m;
    // The direction asked for, in world axes: forward along the heading and strafing, both
    // level (the pitch tilts only the chase view, M3 design §5.2); climbing straight up or down.
    // The horizontal speed is the larger of the two horizontal multiples, so a diagonal is no
    // faster than its larger part; the vertical speed is its own multiple (a fast descent is
    // never slowed by forward input, ruling F1-R1).
    let m = clamp_axes(input.move_local);
    let heading = Quat::from_rotation_y(yaw);
    let forward = heading * Vec3::NEG_Z;
    let level = heading * Vec3::X * m.x + forward * -m.z;
    let level = level.normalize_or_zero() * m.x.abs().max(m.z.abs());
    let agl = (p.y - surface_m(p.x, p.z)) as f32;
    let speed = f64::from(fly_speed(agl));
    let scroll = if input.scroll_climb.is_finite() {
        input.scroll_climb
    } else {
        0.0
    };
    let scroll_forward = if input.scroll_forward.is_finite() {
        input.scroll_forward
    } else {
        0.0
    };
    let cruise_horiz = level.as_dvec3() * speed;
    let horiz = (level + forward * scroll_forward).as_dvec3() * speed;
    let continuous_y = cap_vertical_speed_while_cruising(
        f64::from(m.y) * speed,
        cruise_horiz.length(),
        f64::from(m.z.abs()),
    );
    let mut velocity = horiz + DVec3::Y * (continuous_y + f64::from(scroll) * speed);
    if velocity.y < 0.0 {
        // A hop's return the player descends through keeps its pace (review fix round 1).
        velocity.y = velocity.y.min(-f64::from(input.min_descent_mps));
    }
    if velocity.y > 0.0 {
        let ease = ((f64::from(CAMERA_CEILING_M) - p.y) / f64::from(CEILING_EASE_M))
            .clamp(f64::from(CEILING_MIN_EASE), 1.0);
        velocity.y *= ease;
    }
    FlyWish { yaw, velocity, agl }
}

/// The share of a bounce's starting velocity it still adds, on average, from `t0` to `t1`
/// seconds after it began: `1 − t / BOUNCE_DECAY_S`, down to nothing at
/// [`BOUNCE_DECAY_S`] (its value at `t0` when `t1 == t0`).
pub fn bounce_share(t0: f32, t1: f32) -> f32 {
    let d = BOUNCE_DECAY_S;
    // The integral of the share from 0 to t.
    let area = |t: f32| {
        let t = t.clamp(0.0, d);
        t - t * t / (2.0 * d)
    };
    if t1 > t0 {
        (area(t1) - area(t0)) / (t1 - t0)
    } else {
        (1.0 - t0 / d).max(0.0)
    }
}

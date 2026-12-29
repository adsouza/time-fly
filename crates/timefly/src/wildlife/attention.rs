//! One encounter clock per animal. All angles are local to its +X facing.
use super::*;
use crate::audio::{SoundAt, Voice};
pub(crate) use timefly_wildlife::Style;
use timefly_wildlife::roam::Figure;

#[derive(Default, Clone, Copy)]
pub(crate) struct Response {
    pub weight: f32,
    yaw: f32,
    pitch: f32,
    near: bool,
    elapsed: f32,
    cooldown: f32,
    display: bool,
}
impl Response {
    /// Advance by `dt` with the fly at `to` (local to the head); true when the animal has just
    /// noticed the fly and starts its display (its call plays then).
    pub(crate) fn step(&mut self, style: Style, to: Vec3, dt: f32) -> bool {
        let [range, speed, side, down, up] = style.limits();
        let dt = dt.min(0.12);
        self.cooldown = (self.cooldown - dt).max(0.);
        let inside = to.length_squared() < (range + if self.near { 1.5 } else { 0. }).powi(2);
        // A quick return across the notice radius must not snap an open wing shut.
        let mid_spread = style == Style::Raptor && self.wing_spread() > 0.;
        let mut started = false;
        if inside && !self.near && !mid_spread {
            self.elapsed = 0.;
            self.display = self.cooldown == 0.;
            if self.display {
                self.cooldown = 9.;
                started = true;
            }
        }
        self.near = inside;
        self.elapsed += dt;
        let target = if inside { 1. } else { 0. };
        let blend = 1. - (-dt * if inside { speed } else { 2.5 }).exp();
        self.weight += (target - self.weight) * blend;
        if !inside {
            if self.weight < 0.001 {
                *self = Self {
                    cooldown: self.cooldown,
                    ..default()
                };
            }
            return started;
        }
        // Stay on the same shoulder when the fly crosses directly behind.
        let mut yaw = (-to.z).atan2(to.x);
        if to.x < 0. && to.z.abs() < -0.18 * to.x && self.yaw.abs() > f32::EPSILON {
            yaw = yaw.abs().copysign(self.yaw);
        }
        let pitch = to.y.atan2(to.xz().length());
        self.yaw += (yaw.clamp(-side, side) - self.yaw) * blend;
        self.pitch += (pitch.clamp(-down, up) - self.pitch) * blend;
        started
    }
    pub(crate) fn turn(self, style: Style) -> Quat {
        let pitch = match style {
            Style::Sleeper => 0.49 + 0.28 * self.pitch,
            Style::Drinking => 0.88 + 0.68 * self.pitch,
            Style::Elephant => self.pitch.max(0.085),
            Style::Grazer => self.pitch + 0.09,
            _ => self.pitch,
        };
        Quat::from_rotation_y(self.yaw * self.weight) * Quat::from_rotation_z(pitch * self.weight)
    }
    fn blink(self, style: Style, phase: f32) -> f32 {
        if !self.display || self.elapsed > 1. {
            return 0.;
        }
        // Time the blink to the turn, staggering herd mates by their idle phase.
        let start = 1.1 / style.limits()[1] + 0.08 * (1. + phase.sin());
        let t = (self.elapsed - start) / 0.24;
        if !(0. ..1.).contains(&t) {
            return 0.;
        }
        (std::f32::consts::PI * t).sin().powi(2)
    }
    fn tongue(self) -> f32 {
        if !self.display || !(0.36..1.02).contains(&self.elapsed) {
            return 0.;
        }
        let phase = (self.elapsed - 0.36) / 0.33;
        (std::f32::consts::PI * phase).sin().powi(2) * self.weight
    }
    /// The eagle first fixes its gaze, opens once, holds, then folds more slowly.
    pub(super) fn wing_spread(self) -> f32 {
        if !self.display {
            return 0.;
        }
        let ease = |start: f32, duration: f32| {
            let t = ((self.elapsed - start) / duration).clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        ease(0.55, 0.52) * (1. - ease(1.52, 0.84))
    }

    fn gape(self) -> f32 {
        if !self.display || self.elapsed >= 1.94 {
            return 0.;
        }
        let t = ((self.elapsed - 0.62) / 1.32).clamp(0., 1.);
        (std::f32::consts::PI * t).sin().powi(2) * self.weight
    }
}

#[derive(Component)]
pub(super) struct Attention {
    centre: DVec3,
    inverse: Quat,
    pivot: Vec3,
    style: Style,
    state: Response,
    /// What the animal calls when it notices the fly ([`voices::of_kind`]).
    voice: Option<Voice>,
    /// Where it looks (radians about +y, and down) and how wide its jaw gapes, or how far its
    /// tongue is out, 0 to 1, when the fly doesn't draw its eye ([`roaming`]).
    gaze: f32,
    dip: f32,
    gape: f32,
}
impl Attention {
    pub(super) fn new(
        parts: &[Part],
        at: DVec3,
        yaw: f32,
        scale: f32,
        voice: Option<Voice>,
    ) -> Option<Self> {
        let (pivot, style) = parts
            .iter()
            .find_map(|p| match p.motion {
                Motion::Head(p, s) => Some((p, s)),
                _ => None,
            })
            .or_else(|| {
                parts.iter().find_map(|p| match p.motion {
                    Motion::Nod(p, _) => Some((p, Style::Grazer)),
                    Motion::Drink(p, _) => Some((p, Style::Drinking)),
                    _ => None,
                })
            })?;
        let facing = Quat::from_rotation_y(yaw);
        Some(Self {
            centre: at + (facing * pivot * scale).as_dvec3(),
            inverse: facing.inverse(),
            pivot,
            style,
            state: default(),
            voice,
            gaze: 0.,
            dip: 0.,
            gape: 0.,
        })
    }
    /// The animal, `scale` times its model's size, now stands, looks and gapes as `figure` does.
    pub(super) fn follow(&mut self, figure: &Figure, scale: f32) {
        self.centre = figure.at + (figure.turn * self.pivot * scale).as_dvec3();
        self.inverse = figure.turn.inverse();
        (self.gaze, self.dip, self.gape) = (figure.gaze, figure.dip, figure.gape);
    }
    /// Its call and where from, if it has one.
    pub(super) fn call(&self) -> Option<SoundAt> {
        self.voice.map(|voice| SoundAt {
            voice,
            at_m: self.centre,
        })
    }
    pub(super) fn spit_launch(&self, scale: f32) -> Option<(DVec3, Vec3)> {
        let r = self.state;
        if !r.near || !r.display || !(1.14..1.27).contains(&r.elapsed) {
            return None;
        }
        let head = self.inverse.inverse() * r.turn(self.style);
        let mouth = self.centre + (head * (llama::MOUTH - self.pivot) * scale).as_dvec3();
        Some((mouth, head * Vec3::X))
    }
    pub(super) fn weight(&self) -> f32 {
        self.state.weight
    }
    pub(super) fn apply(&self, pose: &Pose, t: &mut Transform, base: Vec3) {
        let state = self.state;
        if state.weight == 0. && self.gaze == 0. && self.dip == 0. && self.gape == 0. {
            return;
        }
        let own = 1. - state.weight;
        let gaze = Quat::from_rotation_y(self.gaze * own) * Quat::from_rotation_z(-self.dip * own);
        let facing = self.inverse.inverse();
        let hinge = base + facing * self.pivot * pose.scale;
        let turn = facing * gaze * state.turn(self.style) * self.inverse;
        t.translation = hinge + turn * (t.translation - hinge);
        t.rotation = turn * t.rotation;
        let (pivot, angle) = match pose.motion {
            Motion::Tongue => {
                t.translation +=
                    t.rotation * Vec3::X * (0.104 * pose.scale * state.tongue().max(self.gape));
                return;
            }
            Motion::Blink(height) => {
                // Flatten both eyes into slits about their shared local centreline.
                let shrink = 0.92 * state.blink(self.style, pose.phase) * pose.scale;
                t.scale.y -= shrink;
                t.translation += t.rotation * Vec3::Y * (height * shrink);
                return;
            }
            Motion::Jaw(p, angle) | Motion::Munch(p, angle) => {
                (p, -angle * state.gape().max(self.gape))
            }
            Motion::Ear(p) => (p, -0.43 * state.weight),
            Motion::Swing(p) if self.style == Style::Elephant => (p, 0.38 * state.weight),
            Motion::Drink(p, _) if self.style == Style::Elephant => (p, 0.48 * state.weight),
            _ => return,
        };
        let local = Quat::from_rotation_z(angle);
        t.translation += t.rotation * (pivot - local * pivot) * pose.scale;
        t.rotation *= local;
    }
}
pub(super) fn update(
    time: Res<Time>,
    view: Option<Res<PlantView>>,
    mut animals: Query<&mut Attention>,
    mut calls: MessageWriter<SoundAt>,
) {
    let Some(view) = view else { return };
    for mut animal in &mut animals {
        let delta = view.camera_local_m - animal.centre;
        if delta.length_squared() > 144. && animal.state.weight == 0. && animal.state.cooldown == 0.
        {
            continue;
        }
        let to = animal.inverse * delta.as_vec3();
        let style = animal.style;
        if animal.state.step(style, to, time.delta_secs())
            && let Some(call) = animal.call()
        {
            calls.write(call);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn display_once_then_relax_and_rearm() {
        let mut r = Response::default();
        let mut pulse = 0;
        let mut calls = 0;
        let mut open = false;
        for _ in 0..900 {
            calls += usize::from(r.step(Style::Hunter, Vec3::Z * 2., 1. / 60.));
            let now = r.gape() > 0.5;
            if now && !open {
                pulse += 1;
            }
            open = now;
        }
        assert_eq!(pulse, 1);
        assert_eq!(calls, 1, "one call per display");
        assert!(r.gape() < 0.001 && r.weight > 0.99);
        let forward = r.turn(Style::Hunter) * Vec3::X;
        assert!(forward.z > 0.8 && forward.x > 0.);
        for _ in 0..240 {
            r.step(Style::Hunter, Vec3::X * 18., 1. / 60.);
        }
        assert_eq!(r.weight, 0.);
        assert!(
            r.step(Style::Hunter, Vec3::X, 1. / 60.),
            "calls again once rearmed"
        );
        for _ in 0..74 {
            r.step(Style::Hunter, Vec3::X, 1. / 60.);
        }
        assert!(r.gape() > 0.9);
    }
    #[test]
    fn no_repeat_when_fly_darts_out_and_back() {
        let mut r = Response::default();
        for _ in 0..150 {
            r.step(Style::Bear, Vec3::X, 1. / 60.);
        }
        r.step(Style::Bear, Vec3::X * 20., 0.1);
        for _ in 0..130 {
            r.step(Style::Bear, Vec3::X, 1. / 60.);
            assert!(r.gape() < 0.001);
        }
    }
    #[test]
    fn snake_samples_the_air_twice_then_retracts() {
        let mut r = Response::default();
        let mut peaks = 0;
        let mut out = false;
        for _ in 0..180 {
            r.step(Style::Snake, Vec3::Z, 1. / 60.);
            let now = r.tongue() > 0.8;
            if now && !out {
                peaks += 1;
            }
            out = now;
        }
        assert_eq!(peaks, 2);
        assert_eq!(r.tongue(), 0.);
        assert!((r.turn(Style::Snake) * Vec3::X).z > 0.7);
    }
    #[test]
    fn herbivores_blink_once_during_the_turn() {
        use modern::Animal::*;
        for s in [Elephant, Rhino, Zebra, Giraffe, Moose, Tapir, Llama] {
            let model = modern::model(s);
            assert_eq!(
                model
                    .iter()
                    .filter(|(_, m)| matches!(m, Motion::Blink(_)))
                    .count(),
                1
            );
            let style = model
                .iter()
                .find_map(|(_, m)| match m {
                    Motion::Head(_, style) => Some(*style),
                    _ => None,
                })
                .unwrap();
            let mut r = Response::default();
            let mut closed = false;
            let mut count = 0;
            for _ in 0..660 {
                r.step(style, Vec3::Z, 1. / 60.);
                let now = r.blink(style, 1.) > 0.95;
                if now && !closed {
                    assert!(r.weight > 0.5 && r.weight < 0.99);
                    count += 1;
                }
                closed = now;
            }
            assert_eq!(count, 1, "{s:?}");
            assert!(!closed);
        }
    }
    #[test]
    fn all_modern_animals_have_a_moving_head() {
        for &s in modern::ALL {
            assert!(
                modern::model(s)
                    .iter()
                    .any(|(_, m)| matches!(m, Motion::Head(..) | Motion::Nod(..))),
                "{s:?}"
            );
        }
    }
    #[test]
    fn jaw_follows_a_rotated_scaled_head_and_keeps_its_hinge() {
        let mut state = Response::default();
        for _ in 0..76 {
            state.step(Style::Hunter, Vec3::new(0., 0., 3.), 1. / 60.);
        }
        let yaw = 1.8;
        let facing = Quat::from_rotation_y(yaw);
        let neck = Vec3::new(1., 0.91, 0.);
        let jaw = Vec3::new(1.23, 0.72, 0.);
        let base = Vec3::new(-18., 6., 31.);
        let scale = 0.58;
        let a = Attention {
            centre: DVec3::ZERO,
            inverse: facing.inverse(),
            pivot: neck,
            style: Style::Hunter,
            state,
            voice: None,
            gaze: 0.,
            dip: 0.,
            gape: 0.,
        };
        let pose = |motion| Pose {
            at: base.as_dvec3(),
            yaw,
            lean: 0.,
            scale,
            phase: 0.,
            attention: None,
            roams: None,
            motion,
        };
        let mut head = Transform::from_translation(base)
            .with_rotation(facing)
            .with_scale(Vec3::splat(scale));
        let mut chin = head;
        a.apply(&pose(Motion::Head(neck, Style::Hunter)), &mut head, base);
        a.apply(&pose(Motion::Jaw(jaw, 0.89)), &mut chin, base);
        assert!(
            head.transform_point(neck)
                .distance(base + facing * neck * scale)
                < 0.0001
        );
        assert!(
            head.transform_point(jaw)
                .distance(chin.transform_point(jaw))
                < 0.0001
        );
        assert!(chin.rotation.angle_between(head.rotation) > 0.8);
        assert!((head.rotation * Vec3::X).dot(facing * Vec3::Z) > 0.8);
    }
    #[test]
    fn downward_gaze_and_rear_limit() {
        let mut r = Response::default();
        for _ in 0..120 {
            r.step(Style::Giraffe, Vec3::new(1., -4., 0.), 1. / 60.);
        }
        assert!((r.turn(Style::Giraffe) * Vec3::X).y < -0.7);
        for i in 0..120 {
            r.step(
                Style::Giraffe,
                Vec3::new(-2., 0., if i % 2 == 0 { 0.01 } else { -0.01 }),
                1. / 60.,
            );
        }
        assert!(r.yaw.abs() > 1. && r.yaw.abs() <= 1.12);
    }
}

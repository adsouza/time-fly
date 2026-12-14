//! Andean herds and their occasional short-range spit display.
use super::*;
use Vec3 as V;
pub(super) const MOUTH: V = V::new(0.945, 1.458, 0.);
const NECK: V = V::new(0.583, 1.53, 0.);
pub(super) fn model() -> Model {
    let (mut fleece, mut socks, mut feet) =
        (Builder::default(), Builder::default(), Builder::default());
    let (mut face, mut muzzle, mut eyes, mut jaw) = (
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
    );
    oval(
        &mut fleece,
        V::new(0., 0.835, 0.),
        V::new(0.625, 0.328, 0.267),
    );
    for x in [-0.402, 0.386] {
        oval(&mut fleece, V::new(x, 0.84, 0.), V::new(0.24, 0.335, 0.262));
        for d in [-1., 1.] {
            let z = d * 0.148;
            let knee = V::new(x + if x < 0. { -0.077 } else { 0.024 }, 0.328, z);
            let ankle = V::new(x, 0.077, z);
            taper(&mut fleece, V::new(x, 0.81, z), knee, 0.147, 0.061);
            taper(&mut socks, knee, ankle, 0.066, 0.039);
            oval(
                &mut feet,
                ankle + V::new(0.024, -0.036, 0.),
                V::new(0.083, 0.042, 0.052),
            );
        }
    }
    taper(
        &mut fleece,
        V::new(-0.51, 1.03, 0.),
        V::new(-0.724, 0.803, 0.),
        0.1,
        0.038,
    );
    taper(&mut fleece, V::new(0.362, 0.867, 0.), NECK, 0.229, 0.113);
    oval(&mut fleece, NECK, V::splat(0.12));
    oval(
        &mut face,
        V::new(0.662, 1.553, 0.),
        V::new(0.166, 0.138, 0.126),
    );
    oval(
        &mut muzzle,
        V::new(0.824, 1.508, 0.),
        V::new(0.134, 0.063, 0.084),
    );
    oval(
        &mut jaw,
        V::new(0.816, 1.443, 0.),
        V::new(0.122, 0.037, 0.072),
    );
    for d in [-1., 1.] {
        // Curved, inward-pointing ears with dark inner fur.
        let root = V::new(0.596, 1.63, d * 0.073);
        let bend = V::new(0.55, 1.756, d * 0.128);
        let tip = V::new(0.595, 1.865, d * 0.096);
        taper(&mut face, root, bend, 0.034, 0.045);
        taper(&mut face, bend, tip, 0.045, 0.009);
        taper(
            &mut muzzle,
            root + V::X * 0.03,
            bend + V::X * 0.039,
            0.013,
            0.02,
        );
        taper(
            &mut muzzle,
            bend + V::X * 0.039,
            tip + V::X * 0.009,
            0.02,
            0.003,
        );
        oval(&mut eyes, V::new(0.738, 1.578, d * 0.107), V::splat(0.024));
        oval(&mut muzzle, V::new(0.94, 1.52, d * 0.036), V::splat(0.015));
    }
    let mut spray = Builder::default();
    oval(&mut spray, V::ZERO, V::new(0.057, 0.031, 0.032));
    for (x, y, z, r) in [
        (-0.085, 0.012, 0.026, 0.019),
        (-0.122, -0.024, -0.023, 0.013),
        (-0.17, 0.008, 0.004, 0.009),
    ] {
        oval(&mut spray, V::new(x, y, z), V::splat(r));
    }
    let cream = [237, 218, 181];
    let brown = [139, 84, 52];
    let dark = [43, 32, 27];
    let head = Motion::Head(NECK, Style::Grazer);
    vec![
        (painted(fleece, cream), Motion::Still),
        (painted(socks, brown), Motion::Still),
        (painted(feet, dark), Motion::Still),
        (painted(face, brown), head),
        (painted(muzzle, [203, 158, 113]), head),
        (painted(eyes, dark), Motion::Blink(1.578)),
        (
            painted(jaw, cream),
            Motion::Jaw(V::new(0.73, 1.466, 0.), 0.32),
        ),
        (painted(spray, [213, 225, 173]), Motion::Spit),
    ]
}

pub(super) fn spits(seed: u32) -> bool {
    herds::mix(seed ^ 0x1af57e02).is_multiple_of(3)
}

#[derive(Component)]
pub(super) struct Spit {
    watcher: Entity,
    scale: f32,
    flight: Option<(DVec3, V, f32)>,
}
impl Spit {
    pub(super) fn new(watcher: Entity, scale: f32) -> Self {
        Self {
            watcher,
            scale,
            flight: None,
        }
    }
    fn step(&mut self, launch: Option<(DVec3, V)>, dt: f32) -> Option<(DVec3, V)> {
        if self.flight.is_none() {
            let (start, dir) = launch?;
            self.flight = Some((start, dir * 6.4 + V::Y * 1.15, 0.));
        }
        let (start, velocity, t) = self.flight?;
        if t >= 0.56 {
            self.flight = None;
            return None;
        }
        self.flight = Some((start, velocity, t + dt.min(0.12)));
        let offset = velocity * t - V::Y * (4.905 * t * t);
        if offset.y < -1.36 * self.scale {
            self.flight = None;
            return None;
        }
        Some((start + offset.as_dvec3(), velocity - V::Y * (9.81 * t)))
    }
}
pub(super) fn animate_spit(
    time: Res<Time>,
    origin: Option<Res<RenderOrigin>>,
    animals: Query<&Attention>,
    mut drops: Query<(&mut Spit, &mut Transform, &mut Visibility)>,
    mut sounds: MessageWriter<crate::audio::SoundAt>,
) {
    let origin = origin.as_deref().copied().unwrap_or_default();
    for (mut spit, mut transform, mut visibility) in &mut drops {
        let launch = animals
            .get(spit.watcher)
            .ok()
            .and_then(|a| a.spit_launch(spit.scale));
        if spit.flight.is_none() {
            let Some((mouth, _)) = launch else { continue };
            sounds.write(crate::audio::SoundAt {
                voice: crate::audio::Voice::of(crate::audio::Cue::Spit),
                at_m: mouth,
            });
        }
        if let Some((p, v)) = spit.step(launch, time.delta_secs()) {
            *transform = Transform::from_translation(origin.to_render(p))
                .with_rotation(Quat::from_rotation_arc(V::X, v.normalize()))
                .with_scale(V::splat(spit.scale));
            visibility.set_if_neq(Visibility::Inherited);
        } else {
            visibility.set_if_neq(Visibility::Hidden);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::{region::biome::BiomeClass::*, vegetation::continent::Continent::Americas};
    #[test]
    fn llama_range() {
        let llama = Some(modern::Animal::Llama);
        let pick = |age, lon, b, h| modern::years::choose(age, Americas, -15., lon, b, h, 0);
        assert_eq!(pick(6000., -70., Steppe, 3800.), llama);
        assert_ne!(pick(7000., -70., Steppe, 3800.), llama);
        assert_ne!(pick(0., -70., Steppe, 350.), llama);
        assert_ne!(pick(0., -70., IceCap, 3800.), llama);
        assert_ne!(pick(0., -53., Alpine, 3800.), llama);
    }
    #[test]
    fn spit_detaches_and_falls() {
        let mut s = Spit::new(Entity::PLACEHOLDER, 1.);
        let start = DVec3::new(12000., 3600., -19000.);
        assert_eq!(s.step(Some((start, V::X)), 0.1).unwrap().0, start);
        let (p, _) = s.step(Some((start, V::Z)), 0.1).unwrap();
        assert!(p.x > start.x && p.y > start.y && p.z == start.z);
        s.step(None, 0.1);
        let (p, v) = s.step(None, 0.1).unwrap();
        assert!(p.y < start.y && v.y < 0.);
        for _ in 0..5 {
            s.step(None, 0.1);
        }
        assert!(s.flight.is_none());
    }
}

//! A llama's spit, flying at whoever comes too close; the model is [`timefly_wildlife::llama`].
use super::*;
pub(crate) use timefly_wildlife::llama::*;

use Vec3 as V;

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

//! The pigeons and crows on the telephone wires. The street pieces of the settlement tiles say
//! where they sit ([`timefly_settlement::street_detail::wire_birds`]) and the country and year
//! which they are ([`timefly_core::settlement::city::wire_birds`]); this spawns the ones near the camera,
//! turns their heads to the fly as it passes, and has a flock's first bird call.
use super::attention::{Response, Style};
use super::street_animals::{Crowd, Drawn, Look, Reach, fur_or_feathers, head_on, put};
use super::*;
use crate::audio::SoundAt;
use crate::settlement::SettlementTiles;
use std::collections::HashMap;
use timefly_core::geo::render_to_geo;
use timefly_core::settlement::city::wire_birds::{WireBird, wire_birds};
use timefly_settlement::street_detail::wire_birds::{Perched, perch};
use timefly_wildlife::wire_birds::{Plumage, model};

const REACH: Reach = Reach {
    spawn_m: 170.0,
    keep_m: 185.0,
};
/// They fade out over this distance (m): a pigeon is a pixel or two by then.
const FADE_M: std::ops::Range<f32> = 135.0..165.0;

pub(super) fn install(app: &mut App) {
    app.add_message::<SoundAt>()
        .add_systems(Startup, setup)
        .add_systems(
            PostUpdate,
            draw.after(PlantTileSystems)
                .after(RenderOriginSystems)
                .before(TransformSystems::Propagate),
        );
}

/// One plumage's meshes and what is needed beside them.
struct Bird {
    look: Look,
    neck: Vec3,
    length_m: f32,
}

#[derive(Resource)]
pub(super) struct Looks {
    of: HashMap<Plumage, Bird>,
    paint: Handle<StandardMaterial>,
}

impl Looks {
    /// Where `bird`'s head turns on its neck.
    pub(super) fn neck(&self, bird: &Perched) -> Vec3 {
        self.of[&Plumage::of(bird.bird, bird.own)].neck
    }
}

fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let of = Plumage::ALL.map(|plumage| {
        let bird = model(plumage);
        let look = Bird {
            look: Look::new([bird.body, bird.head], &mut meshes),
            neck: bird.neck,
            length_m: bird.length_m,
        };
        (plumage, look)
    });
    commands.insert_resource(Looks {
        of: of.into(),
        paint: materials.add(fur_or_feathers(&mut images)),
    });
}

/// A bird's body or its head.
#[derive(Component, Clone, Copy)]
pub(super) struct WireBirdPart;

/// The birds near the camera.
struct Flocks(Crowd<Perched>);

impl Default for Flocks {
    fn default() -> Self {
        Self(Crowd::new(REACH, |bird| bird.at))
    }
}

pub(super) fn spawn(commands: &mut Commands, looks: &Looks, bird: &Perched) -> Drawn {
    let kind = &looks.of[&Plumage::of(bird.bird, bird.own)];
    let sight = Spottable::new(Find::wire_bird(bird.bird), kind.length_m);
    let (paint, at) = (&looks.paint, bird.at.as_dvec3());
    let look = &kind.look;
    look.spawn(commands, WireBirdPart, paint, at, FADE_M, sight)
}

/// How a bird looks about, and how fast its idle glances go.
fn manner(bird: WireBird) -> (Style, f32) {
    match bird {
        WireBird::Pigeon => (Style::Pigeon, 1.3),
        _ => (Style::Crow, 0.95),
    }
}

/// Where a bird's body and head are at `clock` (s), and whether it has just noticed the fly.
pub(super) fn pose(
    bird: &Perched,
    neck: Vec3,
    (root, fly): (Vec3, Vec3),
    (clock, dt): (f32, f32),
    response: &mut Response,
) -> ([Transform; 2], bool) {
    let (style, rate) = manner(bird.bird);
    // No two are quite the same size.
    let scale = 0.94 + 0.12 * (bird.own * 7.0).fract();
    let body = Transform::from_translation(root)
        .with_rotation(Quat::from_rotation_y(bird.yaw))
        .with_scale(Vec3::splat(scale));
    let pivot = neck * scale;
    let to_fly = body.rotation.inverse() * (fly - root) - pivot;
    let noticed = response.step(style, to_fly, dt);
    let phase = clock * rate + bird.own * std::f32::consts::TAU * 9.0;
    // Cubed: mostly ahead, with a quick look to either side.
    let idle = Quat::from_rotation_y(0.9 * phase.sin().powi(3))
        * Quat::from_rotation_z(0.12 * (phase * 1.7).sin());
    let turn = response.turn(style) * idle.slerp(Quat::IDENTITY, response.weight);
    ([body, head_on(body, pivot, turn)], noticed)
}

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn draw(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    tiles: Option<Res<SettlementTiles>>,
    looks: Option<Res<Looks>>,
    origin: Res<RenderOrigin>,
    time: Res<Time>,
    mut flocks: Local<Flocks>,
    mut calls: MessageWriter<SoundAt>,
    mut parts: Query<&mut Transform, With<WireBirdPart>>,
) {
    let (Some(view), Some(tiles), Some(looks)) = (view, tiles, looks) else {
        flocks.0.chunks.clear();
        flocks.0.drop_far(&mut commands, DVec3::ZERO);
        return;
    };
    let eye = view.camera_local_m;
    let flocks = &mut flocks.0;
    let spec = &view.grid.spec;
    flocks.follow(&tiles, eye.xz(), |chunk, at| {
        let geo = render_to_geo(spec.frame().local_to_dir(at.x, at.y));
        perch(&chunk.street, wire_birds(geo, spec.snapshot.date()))
    });
    flocks.drop_far(&mut commands, eye);
    for (id, bird) in flocks.arriving(eye) {
        let drawn = spawn(&mut commands, &looks, &bird);
        flocks.drawn.insert(id, drawn);
    }
    let fly = origin.to_render(eye);
    let now = (time.elapsed_secs_wrapped(), time.delta_secs());
    let Crowd { chunks, drawn, .. } = flocks;
    for ((chunk, i), bird) in drawn {
        let perched = &chunks[chunk][*i];
        let kind = &looks.of[&Plumage::of(perched.bird, perched.own)];
        let root = origin.to_render(perched.at.as_dvec3());
        let (poses, noticed) = pose(perched, kind.neck, (root, fly), now, &mut bird.response);
        for (part, to) in bird.parts.into_iter().zip(poses) {
            put(&mut commands, &mut parts, part, to);
        }
        if noticed && perched.leads {
            calls.write(SoundAt {
                voice: voices::of_wire_bird(perched.bird),
                at_m: perched.at.as_dvec3(),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn perched(bird: WireBird) -> Perched {
        Perched {
            bird,
            at: Vec3::new(10.0, 8.4, -4.0),
            yaw: 0.0,
            own: 0.4,
            leads: true,
        }
    }

    #[test]
    fn a_bird_keeps_its_feet_on_the_wire_and_turns_its_head_to_the_fly() {
        let root = Vec3::new(1.0, 2.0, 3.0);
        for bird in WireBird::ALL {
            let neck = Vec3::new(0.07, 0.19, 0.0);
            let mut response = Response::default();
            // The fly comes up on its left side, over its head.
            let fly = root + Vec3::new(1.0, 1.0, -2.0);
            let mut noticed = 0;
            let mut last = [Transform::IDENTITY; 2];
            for i in 0..60 {
                let now = (i as f32 * 0.05, 0.05);
                let at = (root, fly);
                let (poses, called) = pose(&perched(bird), neck, at, now, &mut response);
                noticed += u32::from(called);
                last = poses;
            }
            let [body, head] = last;
            assert_eq!(body.translation, root);
            assert_eq!(noticed, 1, "{bird:?} calls once");
            let looks = head.rotation * Vec3::X;
            assert!(looks.z < -0.5 && looks.y > 0.1, "{bird:?} looks {looks}");
            // The neck stays put as the head turns.
            let pivot = neck * body.scale.x;
            assert!((head.translation + head.rotation * pivot - root - pivot).length() < 1e-4);
        }
    }

    #[test]
    fn every_plumage_has_its_meshes() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<Image>>()
            .add_systems(Startup, setup);
        app.update();
        let looks = app.world().resource::<Looks>();
        assert_eq!(looks.of.len(), Plumage::ALL.len());
        for bird in WireBird::ALL {
            assert!(looks.of.contains_key(&Plumage::of(bird, 0.5)));
        }
    }
}

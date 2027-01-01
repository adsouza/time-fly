//! Those who are at home ([`timefly_homes::people`]): their legs keep still, and their trunk, their
//! head, their arms and what they hold move on them.

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use timefly_homes::people::{CUTS, Noise, Person, Shape};
use timefly_people::figure::{BONES, Bone};
use timefly_shell::audio::{Cue, SoundAt, Voice, play_at};
use timefly_shell::people::{PersonMaterial, head_on, lit};
use timefly_shell::render_origin::RenderOrigin;
use timefly_shell::scene::PrintedPage;

/// How far off (m) they are drawn: nobody sees farther into a room.
const DRAWN_M: f32 = 45.0;

/// What draws those in a home, `lit` by its lamps and windows.
pub(super) fn at_home(
    paints: &mut Assets<PersonMaterial>,
    person: &Person,
    layers: RenderLayers,
) -> Looks {
    Looks {
        paint: paints.add(lit(person.light)),
        words: paints.add(lit(person.light)),
        layers,
        range: VisibilityRange::abrupt(0.0, DRAWN_M),
        hushed_db: 0.0,
        shaded: false,
    }
}

/// What someone is drawn with, and where.
#[derive(Clone)]
pub(in crate::settlement) struct Looks {
    pub paint: Handle<PersonMaterial>,
    /// The same, for the words of what they read: they go on it once they are printed.
    pub words: Handle<PersonMaterial>,
    pub layers: RenderLayers,
    pub range: VisibilityRange,
    /// How much (dB, at most 0) of the noise of their work the glass before them keeps in.
    pub hushed_db: f32,
    /// Whether the sun reaches them, so that they throw a shadow.
    pub shaded: bool,
}

/// Someone at home, on the entity of what keeps still of them.
#[derive(Component)]
pub(super) struct AtHome {
    person: Person,
    parts: Vec<(Entity, Part)>,
    hushed_db: f32,
}

/// What moves of them.
#[derive(Clone, Copy, Debug)]
enum Part {
    Trunk,
    /// Half an arm on a side.
    Arm(usize, Bone),
    Held,
    /// What a butcher slices, and a cut in it.
    Joint,
    Cut(usize),
}

fn sized((at, size): (Isometry3d, f32)) -> Transform {
    Transform::from_isometry(at).with_scale(Vec3::splat(size))
}

impl Part {
    /// Where it is on `one`, `t` seconds in.
    fn place(self, one: &Person, t: f32) -> Transform {
        match self {
            Part::Trunk => Transform::from_isometry(one.trunk_at(t)),
            Part::Held => Transform::from_isometry(one.held_at(t)),
            Part::Joint => sized(one.joint_at(t)),
            // Too small to be seen until it is made.
            Part::Cut(k) => sized(one.cut_at(t, k).unwrap_or((one.joint_at(t).0, 0.01))),
            Part::Arm(side, bone) => {
                let (at, long) = one.arm(t, side, bone);
                Transform::from_isometry(at).with_scale(Vec3::new(long, 1.0, 1.0))
            }
        }
    }
}

/// Draws someone in the home or the shop under `root`.
pub(in crate::settlement) fn seat(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    root: Entity,
    (person, shape): &(Person, Shape),
    looks: Looks,
) -> Entity {
    let look = (MeshMaterial3d(looks.paint), looks.layers, looks.range);
    let mut drawn = Vec::new();
    let still = Mesh3d(meshes.add(shape.still.clone()));
    let at = Transform::from_isometry(person.at);
    let still = commands
        .spawn((
            still,
            at,
            look.clone(),
            Visibility::Inherited,
            ChildOf(root),
        ))
        .id();
    let mut moving = vec![(Part::Trunk, meshes.add(shape.trunk.clone()))];
    for (bone, mesh) in BONES.into_iter().zip(&shape.bones) {
        let mesh = meshes.add(mesh.clone());
        moving.extend([0, 1].map(|side| (Part::Arm(side, bone), mesh.clone())));
    }
    moving.extend((shape.held.iter()).map(|m| (Part::Held, meshes.add(m.clone()))));
    if let Some(joint) = &shape.joint {
        let [joint, across, along] = joint.clone().map(|m| meshes.add(m));
        moving.push((Part::Joint, joint));
        moving.extend((0..CUTS).map(|k| {
            let cut = if k < CUTS / 2 { &across } else { &along };
            (Part::Cut(k), cut.clone())
        }));
    }
    let mut parts = Vec::new();
    for (part, mesh) in moving {
        let place = part.place(person, 0.0);
        let entity = commands
            .spawn((Mesh3d(mesh), place, look.clone(), ChildOf(still)))
            .id();
        if let Part::Trunk = part {
            let head = commands.spawn((head_on(entity, person.head), look.clone()));
            drawn.push(head.id());
        }
        drawn.push(entity);
        parts.push((entity, part));
    }
    if let Some(words) = &shape.words {
        let mesh = Mesh3d(meshes.add(words.mesh.clone()));
        let place = Part::Held.place(person, 0.0);
        let page = (PrintedPage(words.print), MeshMaterial3d(looks.words));
        let entity = commands
            .spawn((mesh, place, look, ChildOf(still)))
            .insert(page)
            .id();
        parts.push((entity, Part::Held));
        drawn.push(entity);
    }
    drawn.push(still);
    if !looks.shaded {
        for entity in drawn {
            commands.entity(entity).insert(NotShadowCaster);
        }
    }
    commands.entity(still).insert(AtHome {
        person: person.clone(),
        parts,
        hushed_db: looks.hushed_db,
    });
    still
}

/// Moves those who are seen.
pub(super) fn live(
    time: Res<Time<Virtual>>,
    people: Query<(&AtHome, &ViewVisibility)>,
    mut parts: Query<&mut Transform, Without<AtHome>>,
) {
    let t = time.elapsed_secs();
    for (one, _) in people.iter().filter(|(_, seen)| seen.get()) {
        for (entity, part) in &one.parts {
            if let Ok(mut place) = parts.get_mut(*entity) {
                *place = part.place(&one.person, t);
            }
        }
    }
}

/// Makes the noise of their work, also behind the eye.
pub(super) fn work(
    mut commands: Commands,
    time: Res<Time<Virtual>>,
    origin: Option<Res<RenderOrigin>>,
    people: Query<(&AtHome, &GlobalTransform, &InheritedVisibility)>,
) {
    let (now, step) = (time.elapsed_secs(), time.delta_secs());
    let origin = origin.as_deref().copied().unwrap_or_default();
    for (one, at, there) in &people {
        let Some(noise) = one.person.noise(now - step, now).filter(|_| there.get()) else {
            continue;
        };
        let (cue, level_db) = match noise {
            Noise::Anvil => (Cue::Anvil, -4.0),
            Noise::Cleaver => (Cue::Cleaver, -3.0),
            Noise::Snip => (Cue::Scissors, -8.0),
        };
        let voice = Voice::of(cue).at(level_db + one.hushed_db);
        let at_m = origin.to_local(at.translation() + Vec3::Y);
        play_at(&mut commands, SoundAt { voice, at_m });
    }
}

//! The raccoons in the open dumpsters behind North America's bigger buildings. The street pieces
//! of the settlement tiles hold the dumpsters and say where each raccoon is
//! ([`timefly_settlement::street_detail::dumpsters`]); this spawns the ones near the camera: one
//! looks out over the rim, one stands on the lid and one rummages, head down in the rubbish, until
//! the fly comes near.
use super::attention::{Response, Style};
use super::street_animals::{Crowd, Drawn, Look, Reach, fur_or_feathers, head_on, put};
use super::*;
use crate::audio::SoundAt;
use crate::settlement::SettlementTiles;
use std::collections::HashMap;
use timefly_settlement::street_detail::Piece;
use timefly_settlement::street_detail::dumpsters::{Doing, RaccoonSpot};
use timefly_wildlife::raccoons::{LENGTH_M, Stance, body, head};

const REACH: Reach = Reach {
    spawn_m: 150.0,
    keep_m: 165.0,
};
/// They fade out over this distance (m).
const FADE_M: std::ops::Range<f32> = 120.0..145.0;
/// How long (s) one rummages and eats what it finds, and how much of that its head is down.
const RUMMAGE_S: f32 = 8.5;
const DOWN: f32 = 0.55;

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

fn stance(doing: Doing) -> Stance {
    match doing {
        Doing::Peeking => Stance::AtRim,
        Doing::Rummaging => Stance::Eating,
        Doing::OnLid => Stance::Fours,
    }
}

#[derive(Resource)]
struct Looks {
    of: HashMap<Stance, Look>,
    paint: Handle<StandardMaterial>,
}

fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let of = Stance::ALL.map(|stance| {
        let neck = stance.neck();
        let look = Look::new([body(stance), head().translated_by(neck)], &mut meshes);
        (stance, look)
    });
    commands.insert_resource(Looks {
        of: of.into(),
        paint: materials.add(fur_or_feathers(&mut images)),
    });
}

/// A raccoon's body or its head.
#[derive(Component, Clone, Copy)]
struct RaccoonPart;

struct Raccoons(Crowd<RaccoonSpot>);

impl Default for Raccoons {
    fn default() -> Self {
        Self(Crowd::new(REACH, |raccoon| raccoon.at))
    }
}

/// How far down in the rubbish (0 to 1) a rummaging raccoon is at `phase` (0 to 1) of its round.
fn down(phase: f32) -> f32 {
    let ease = |t: f32| {
        let t = t.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    ease(phase / 0.1) - ease((phase - DOWN) / 0.1)
}

/// Where a raccoon's body and head are at `clock` (s), and whether it has just noticed the fly.
fn pose(
    spot: &RaccoonSpot,
    (root, fly): (Vec3, Vec3),
    (clock, dt): (f32, f32),
    response: &mut Response,
) -> ([Transform; 2], bool) {
    let own = spot.own * std::f32::consts::TAU * 5.0;
    let neck = stance(spot.doing).neck();
    let mut body = Transform::from_translation(root)
        .with_rotation(Quat::from_rotation_y(spot.yaw) * Quat::from_rotation_z(-spot.slope));
    let to_fly = body.rotation.inverse() * (fly - root) - neck;
    let noticed = response.step(Style::Raccoon, to_fly, dt);
    let calm = 1.0 - response.weight;
    let mut idle = Quat::from_rotation_y(0.75 * (clock * 0.6 + own).sin().powi(3))
        * Quat::from_rotation_z(0.1 * (clock * 1.3 + own).sin() - 0.05);
    match spot.doing {
        Doing::Rummaging => {
            let down = down((clock / RUMMAGE_S + spot.own).fract()) * calm;
            let busy = (clock * 7.0).sin() * down;
            body.translation.y -= 0.26 * down;
            body.rotation *=
                Quat::from_rotation_y(0.09 * busy) * Quat::from_rotation_z(-0.85 * down);
            // Up again, it chews with its nose to its paws.
            let chews = 0.05 * (clock * 9.0).sin() * (1.0 - down);
            idle = Quat::from_rotation_z(-0.3 + chews);
        }
        // It breathes, and leans out a little further now and then.
        Doing::Peeking => {
            let lean = 0.05 * (clock * 0.45 + own).sin();
            body.rotation *= Quat::from_rotation_z(-0.03 - lean);
        }
        // It sniffs at the lid.
        Doing::OnLid => idle *= Quat::from_rotation_z(-0.25 * (clock * 0.35 + own).sin().max(0.0)),
    }
    let turn = response.turn(Style::Raccoon) * idle.slerp(Quat::IDENTITY, response.weight);
    ([body, head_on(body, neck, turn)], noticed)
}

fn spawn(commands: &mut Commands, looks: &Looks, spot: &RaccoonSpot) -> Drawn {
    let look = &looks.of[&stance(spot.doing)];
    let sight = Spottable::new(Find::raccoon(), LENGTH_M);
    let at = spot.at.as_dvec3();
    look.spawn(commands, RaccoonPart, &looks.paint, at, FADE_M, sight)
}

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn draw(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    tiles: Option<Res<SettlementTiles>>,
    looks: Option<Res<Looks>>,
    origin: Res<RenderOrigin>,
    time: Res<Time>,
    mut raccoons: Local<Raccoons>,
    mut calls: MessageWriter<SoundAt>,
    mut parts: Query<&mut Transform, With<RaccoonPart>>,
) {
    let raccoons = &mut raccoons.0;
    let (Some(view), Some(tiles), Some(looks)) = (view, tiles, looks) else {
        raccoons.chunks.clear();
        raccoons.drop_far(&mut commands, DVec3::ZERO);
        return;
    };
    let eye = view.camera_local_m;
    raccoons.follow(&tiles, eye.xz(), |chunk, _| {
        let dumpsters = chunk.street.iter().filter_map(|piece| match piece {
            Piece::Dumpster(dumpster) => Some(dumpster),
            _ => None,
        });
        dumpsters.flat_map(|d| d.raccoons()).collect()
    });
    raccoons.drop_far(&mut commands, eye);
    for (id, spot) in raccoons.arriving(eye) {
        let drawn = spawn(&mut commands, &looks, &spot);
        raccoons.drawn.insert(id, drawn);
    }
    let fly = origin.to_render(eye);
    let now = (time.elapsed_secs_wrapped(), time.delta_secs());
    let Crowd { chunks, drawn, .. } = raccoons;
    for ((chunk, i), raccoon) in drawn {
        let spot = &chunks[chunk][*i];
        let root = origin.to_render(spot.at.as_dvec3());
        let (poses, noticed) = pose(spot, (root, fly), now, &mut raccoon.response);
        for (part, to) in raccoon.parts.into_iter().zip(poses) {
            put(&mut commands, &mut parts, part, to);
        }
        // One chatters for them all.
        if noticed && *i == 0 {
            calls.write(SoundAt {
                voice: voices::of_raccoon(),
                at_m: spot.at.as_dvec3(),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spot(doing: Doing) -> RaccoonSpot {
        RaccoonSpot {
            doing,
            at: Vec3::ZERO,
            yaw: 0.0,
            slope: 0.0,
            own: 0.0,
        }
    }

    #[test]
    fn a_rummaging_raccoon_comes_up_to_look_at_the_fly() {
        let head_y = |fly: Vec3| {
            let mut response = Response::default();
            let mut heights = Vec::new();
            for i in 0..400 {
                let now = (i as f32 * 0.05, 0.05);
                let at = (Vec3::ZERO, fly);
                let ([body, _], _) = pose(&spot(Doing::Rummaging), at, now, &mut response);
                heights.push(body.transform_point(Stance::Eating.neck()).y);
            }
            // Once it has seen it.
            heights.split_off(40).into_iter().fold(f32::MAX, f32::min)
        };
        let alone = head_y(Vec3::X * 100.0);
        assert!(alone < 0.05, "its head goes down to {alone}");
        assert!(head_y(Vec3::new(2.0, 1.0, 0.0)) > 0.38);
    }

    #[test]
    fn every_raccoon_turns_its_head_to_the_fly_and_chatters_once() {
        for doing in [Doing::Peeking, Doing::Rummaging, Doing::OnLid] {
            let fly = Vec3::new(1.5, 1.0, -2.5);
            let mut response = Response::default();
            let mut noticed = 0;
            let mut last = [Transform::IDENTITY; 2];
            for i in 0..80 {
                let now = (i as f32 * 0.05, 0.05);
                let (poses, called) = pose(&spot(doing), (Vec3::ZERO, fly), now, &mut response);
                noticed += u32::from(called);
                last = poses;
            }
            assert_eq!(noticed, 1, "{doing:?}");
            let looks = last[1].rotation * Vec3::X;
            assert!(looks.z < -0.6 && looks.y > 0.1, "{doing:?} looks {looks}");
        }
    }

    #[test]
    fn every_stance_has_its_meshes() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<Image>>()
            .add_systems(Startup, setup);
        app.update();
        assert_eq!(app.world().resource::<Looks>().of.len(), Stance::ALL.len());
    }
}

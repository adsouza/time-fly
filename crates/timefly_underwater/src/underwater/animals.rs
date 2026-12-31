//! The small animals round the nymph ([`timefly_core::fauna::swimmers`]): each shoal is brought
//! in with its home tile and swims its loop while the nymph is near. The large ones are
//! [`crate::wildlife`]'s, in the air and under the water alike.

use std::collections::HashMap;

use bevy::camera::visibility::RenderLayers;
use bevy::light::NotShadowCaster;
use bevy::math::{DVec2, IVec2};
use bevy::mesh::MeshTag;
use bevy::prelude::*;
use timefly_core::discoveries::Find;
use timefly_core::fauna::swimmers::{
    COLONY_REACH_M, HOME_M, Shoal, SwimPose, Swimmer, homes_round, shoals,
};
use timefly_core::region::grid::RegionSpec;
use timefly_underwater_models::animal_models::{coats, model, scales};
use timefly_underwater_models::parts::Limb;
use timefly_underwater_models::{comb_jelly, electric_eel, firefly_squid, manta};

use super::growth::{HabitatHere, holds_on};
use super::looked_into::LookedInto;
use super::submerged::{SubmergedMaterial, clear_material, submerged_material};
use crate::application::dive::Waters;
use crate::application::flight::FlyEye;
use crate::application::view::{BedHere, Canals, DrawnRegion};
use crate::render_origin::RenderOrigin;
use crate::scene::{TERRAIN_LAYER, full_sun_illumination};
use crate::spotting::Spottable;
use crate::wildlife_bridge::Colonies;

/// Home tiles stocked in one frame at most.
const TILES_PER_FRAME: usize = 2;
/// A shoal that has just come in grows to its size in this long (s).
const COME_S: f32 = 1.2;
/// The least light on an animal, over that on a stone.
const FLANK_LIGHT: f32 = 1.8;
/// Most of one shoal on the web.
const WEB_SHOAL: u32 = 16;

/// A home tile that has been stocked, with its animals as children.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct HomeTile {
    tile: IVec2,
    spec: RegionSpec,
    /// Only what shows from the air.
    from_air: bool,
}

/// One animal of a shoal.
#[derive(Component, Clone, Copy, Debug)]
pub struct ShoalMember {
    shoal: Shoal,
    member: u32,
    age_s: f32,
}

/// A part of an animal that beats.
#[derive(Component, Clone, Copy, Debug)]
pub struct Beating(Limb);

/// An animal, where it is drawn, its limbs, and when it last flashed if it does.
type Swimming = (
    &'static mut ShoalMember,
    &'static mut Transform,
    Option<&'static Children>,
    Option<&'static mut MeshTag>,
);

/// A body and its limbs, ready to draw.
type Parts = (Handle<Mesh>, Vec<(Handle<Mesh>, Limb)>);

/// The models met so far and the material of each kind.
#[derive(Default)]
pub(super) struct Menagerie {
    models: HashMap<(Swimmer, usize), Parts>,
    pub(super) materials: HashMap<Swimmer, Handle<SubmergedMaterial>>,
    /// The haze a firefly squid lights round it.
    haze: Option<(Handle<Mesh>, Handle<SubmergedMaterial>)>,
}

impl Menagerie {
    pub(super) fn parts(
        &mut self,
        kind: Swimmer,
        coat: usize,
        meshes: &mut Assets<Mesh>,
    ) -> &Parts {
        self.models.entry((kind, coat)).or_insert_with(|| {
            let model = model(kind, coat);
            let limbs = model.limbs.into_iter();
            let limbs = limbs.map(|(mesh, limb)| (meshes.add(mesh), limb)).collect();
            (meshes.add(model.body), limbs)
        })
    }
}

/// The haze round a firefly squid and its material.
fn squid_haze(
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<SubmergedMaterial>,
) -> (Handle<Mesh>, Handle<SubmergedMaterial>) {
    let mut material = clear_material(1.0);
    material.extension.look.glow = firefly_squid::GLOW.over(full_sun_illumination());
    let mesh = firefly_squid::squid_haze(Swimmer::FireflySquid.long_m());
    (meshes.add(mesh), materials.add(material))
}

/// The animals' material: their dark flanks catch more of the light the water scatters than the
/// stones do, so they stand out from the murk. A fish's scales shimmer.
pub(super) fn coat_material(kind: Swimmer) -> SubmergedMaterial {
    let mut material = match kind {
        Swimmer::CombJelly => clear_material(0.45),
        _ => submerged_material(0.45),
    };
    let light = &mut material.extension.look.light;
    light.x *= FLANK_LIGHT;
    if let Some(scales) = scales(kind) {
        light.z = scales.along / kind.long_m();
        light.w = scales.shimmer;
    }
    let look = &mut material.extension.look;
    match kind {
        Swimmer::ElectricEel => look.wave = electric_eel::wave(kind.long_m()).into(),
        Swimmer::MantaRay => look.flap = manta::flap(kind.long_m()).into(),
        Swimmer::FireflySquid => look.glow = firefly_squid::GLOW.over(full_sun_illumination()),
        Swimmer::CombJelly => {
            look.glow = comb_jelly::GLOW.over(full_sun_illumination());
        }
        _ => {}
    }
    material
}

/// Brings in the shoals round the nymph, nearest first, and lets go of those left behind.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn stock(
    mut commands: Commands,
    looked: Res<LookedInto>,
    habitat: Res<HabitatHere>,
    bed: Res<BedHere>,
    region: Option<Res<DrawnRegion>>,
    canals: Option<Res<Canals>>,
    colonies: Option<Res<Colonies>>,
    mut menagerie: Local<Menagerie>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<SubmergedMaterial>>,
    stocked: Query<(Entity, &HomeTile)>,
) {
    let scene = looked.0.zip(habitat.0).zip(region);
    let Some(((looked, here), region)) = scene else {
        for (entity, _) in &stocked {
            commands.entity(entity).despawn();
        }
        return;
    };
    let eye = looked.at;
    let spec = region.grid.spec;
    let mut wanted: Vec<IVec2> = homes_round(eye, looked.water.murk.sight_m);
    for (entity, home) in &stocked {
        let kept = wanted.iter().position(|t| *t == home.tile);
        match kept.filter(|_| home.spec == spec && home.from_air == looked.from_air) {
            Some(k) => {
                wanted.swap_remove(k);
            }
            None => commands.entity(entity).despawn(),
        }
    }
    let away = |t: &IVec2| ((t.as_dvec2() + 0.5) * HOME_M).distance(eye);
    wanted.sort_by(|a, b| away(a).total_cmp(&away(b)));
    let waters = Waters::new(&region.grid, None, eye).with_canals(canals.as_deref());
    let near = |s: &bevy::math::DVec3| DVec2::new(s.x, s.z).distance(eye) < COLONY_REACH_M;
    let by_colony = colonies.is_some_and(|c| c.spots.iter().any(near));
    for tile in wanted.into_iter().take(TILES_PER_FRAME) {
        let home = commands
            .spawn((
                Name::new("Home of a shoal"),
                HomeTile {
                    tile,
                    spec,
                    from_air: looked.from_air,
                },
                Transform::IDENTITY,
                Visibility::default(),
            ))
            .id();
        let plants = |plot| {
            let bed = bed.0.as_ref();
            bed.map_or_else(Vec::new, |bed| holds_on(&waters, &here, bed, &region, plot))
        };
        let water = |p| waters.living(p).filter(|c| looked.holds(c.depth_m()));
        for shoal in shoals(tile, &here, by_colony, water, plants) {
            let count = if cfg!(target_arch = "wasm32") {
                shoal.count.min(WEB_SHOAL)
            } else {
                shoal.count
            };
            let coat = shoal.seed as usize % coats(shoal.kind);
            let (body, limbs) = menagerie.parts(shoal.kind, coat, &mut meshes).clone();
            let material = menagerie.materials.entry(shoal.kind);
            let material = material
                .or_insert_with(|| materials.add(coat_material(shoal.kind)))
                .clone();
            let haze = (shoal.kind == Swimmer::FireflySquid).then(|| {
                let haze = &mut menagerie.haze;
                haze.get_or_insert_with(|| squid_haze(&mut meshes, &mut materials))
                    .clone()
            });
            for member in 0..count {
                let shown = |mesh: &Handle<Mesh>, material: &Handle<SubmergedMaterial>| {
                    (
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(material.clone()),
                        RenderLayers::layer(TERRAIN_LAYER),
                        NotShadowCaster,
                    )
                };
                let drawn = |mesh| shown(mesh, &material);
                let animal = commands
                    .spawn((
                        Name::new(format!("{:?}", shoal.kind)),
                        Spottable::new(Find::swimmer(shoal.kind), shoal.kind.long_m()),
                        ShoalMember {
                            shoal,
                            member,
                            age_s: 0.0,
                        },
                        drawn(&body),
                        // Placed before it is first drawn ([`swim_about`]).
                        Transform::from_scale(Vec3::ZERO),
                        ChildOf(home),
                    ))
                    .id();
                if shoal.kind == Swimmer::CombJelly {
                    commands.entity(animal).insert(MeshTag::default());
                }
                if let Some((mesh, material)) = &haze {
                    commands.spawn((shown(mesh, material), Transform::IDENTITY, ChildOf(animal)));
                }
                for (mesh, limb) in &limbs {
                    commands.spawn((Beating(*limb), drawn(mesh), limb.at(0.0), ChildOf(animal)));
                }
            }
        }
    }
}

/// How `kind` is turned, stretched and set down at `pose`, `size` its share of its own size.
fn placed(kind: Swimmer, pose: &SwimPose, at: Vec3, size: f32) -> Transform {
    let beat = pose.beat as f32;
    let mut yaw = -(pose.heading.y as f32).atan2(pose.heading.x as f32);
    let mut scale = Vec3::splat(size);
    match kind {
        // The bell closes and opens.
        Swimmer::Jellyfish => {
            let squeeze = 0.13 * beat.sin();
            scale *= Vec3::new(1.0 - squeeze, 1.0 + squeeze, 1.0 - squeeze);
        }
        Swimmer::SeaTurtle
        | Swimmer::PondTurtle
        | Swimmer::CombJelly
        | Swimmer::FireflySquid
        | Swimmer::Penguin
        | Swimmer::Crab
        | Swimmer::Trilobite
        | Swimmer::Seahorse
        | Swimmer::ElectricEel
        | Swimmer::SeaStar
        | Swimmer::MantaRay
        | Swimmer::Manatee
        | Swimmer::Platypus => {}
        // It breathes: its body fills and empties.
        Swimmer::Octopus => {
            let breath = 0.035 * (2.0 * beat).sin();
            scale *= Vec3::new(1.0 - 0.5 * breath, 1.0 + breath, 1.0 - 0.5 * breath);
        }
        // The head swings a little against the tail; small fish bend all over.
        fish => {
            let sway = if fish.long_m() < 0.12 { 0.22 } else { 0.06 };
            yaw -= sway * beat.sin();
        }
    }
    // It leans on nothing: nose up or down, never on its side.
    Transform::from_translation(at)
        .with_rotation(Quat::from_rotation_y(yaw) * Quat::from_rotation_z(pose.pitch as f32))
        .with_scale(scale)
}

/// Swims every animal on.
pub(super) fn swim_about(
    fly: FlyEye,
    region: Option<Res<DrawnRegion>>,
    canals: Option<Res<Canals>>,
    origin: Option<Res<RenderOrigin>>,
    time: Res<Time<Virtual>>,
    mut animals: Query<Swimming, Without<Beating>>,
    mut limbs: Query<(&Beating, &mut Transform)>,
) {
    let Some(region) = region else {
        return;
    };
    let eye = fly.spot().map(|s| s.pos_m);
    let near = eye.map_or(DVec2::ZERO, |e| DVec2::new(e.x, e.z));
    let waters = Waters::new(&region.grid, None, near).with_canals(canals.as_deref());
    let origin = origin.as_deref().copied().unwrap_or_default();
    let t = time.elapsed_secs_f64();
    for (mut animal, mut transform, parts, tag) in &mut animals {
        animal.age_s += time.delta_secs();
        let bed = |p| waters.column(p).map(|c| c.bed_m);
        let pose = animal.shoal.pose(animal.member, t, eye, bed);
        if let Some((mut tag, eye)) = tag.zip(eye) {
            let away_m = pose.at.distance(eye);
            if let Some(lit) = comb_jelly::flash(tag.value, away_m, time.elapsed_secs_wrapped()) {
                tag.value = lit;
            }
        }
        let size = (animal.age_s / COME_S).clamp(0.02, 1.0);
        *transform = placed(animal.shoal.kind, &pose, origin.to_render(pose.at), size);
        for part in parts.into_iter().flatten() {
            if let Ok((limb, mut turned)) = limbs.get_mut(*part) {
                *turned = limb.0.at(pose.beat);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::math::DVec3;

    use super::*;

    #[test]
    fn an_animal_faces_the_way_it_swims() {
        for (heading, pitch) in [
            (DVec2::X, 0.0),
            (DVec2::Y, 0.3),
            (DVec2::new(-0.6, 0.8), -0.4),
        ] {
            let pose = SwimPose {
                at: DVec3::ZERO,
                heading,
                pitch,
                beat: 0.0,
            };
            for kind in [Swimmer::Trout, Swimmer::Penguin, Swimmer::Fry] {
                let ahead = placed(kind, &pose, Vec3::ZERO, 1.0).rotation * Vec3::X;
                let flat = heading.as_vec2() * (pitch as f32).cos();
                let want = Vec3::new(flat.x, (pitch as f32).sin(), flat.y);
                assert!(ahead.abs_diff_eq(want, 1e-5), "{kind:?}: {ahead} {want}");
            }
        }
    }
}

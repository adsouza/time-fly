//! The purple eyes that beckon the fly into the buildings it may enter, each with its bouncing
//! arrow (`landmark_eyes.wesl`): one entity a building of the region, where
//! [`timefly_landmarks::beckon`] puts its eye. A mine has a black spade in place of the eye, and
//! the canal ahead that the fly can dive into has a blue eye, its arrow pointing down. A tiny ship
//! floats over each famous wreck, and leads the nymph to it under the water. A train on a plate
//! stands over each subway stair by the fly, and the arrow alone in each open door of a train there
//! (`timefly_transport::subway`). They stand in regions
//! only: from the globe a city's own marker leads the way, or a spade or a ship among the
//! landmarks' markers.

use std::collections::HashMap;

use bevy::asset::{RenderAssetUsages, uuid_handle};
use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::ecs::system::SystemParam;
use bevy::math::DVec3;
use bevy::mesh::{Indices, MeshTag, PrimitiveTopology};
use bevy::prelude::*;
use timefly_landmarks::beckon::Sign;
pub use timefly_materials::landmarks::{EYE_SHADER, EyeLook, EyeMaterial};

use crate::application::dive::DiveState;
use crate::cloud::CloudDensity;
use crate::scatter::ScatterAnchor;
use crate::scene::FLY_LAYER;

/// `spade.wesl`, which the globe's markers draw with too.
const SPADE_SHADER: Handle<Shader> = uuid_handle!("5b0f3c71-9a2e-4c86-b4d7-1e8a60c3f925");

/// `ship.wesl`, likewise.
const SHIP_SHADER: Handle<Shader> = uuid_handle!("0d6c2f8e-71ab-4e59-9c34-b2f7e5a1d680");

/// `statue.wesl`, likewise.
const STATUE_SHADER: Handle<Shader> = uuid_handle!("c83a5e19-64d2-4f7b-8e0a-95b1d2f7046c");

/// `rowboat.wesl`, for the globe's markers and the region's.
const ROWBOAT_SHADER: Handle<Shader> = uuid_handle!("7e41b0a9-3c5d-4f16-8b72-d90c6ea2f358");
/// `droplet.wesl`, for the globe's markers and the region's.
const DROPLET_SHADER: Handle<Shader> = uuid_handle!("c25f8d13-90ab-4e67-a1f4-3b7e52d8069c");
/// `castle.wesl`, for the globe's markers and the region's.
const CASTLE_SHADER: Handle<Shader> = uuid_handle!("4f9a6b27-d1e8-4c03-92b5-a7c06e3f81d4");
/// `train.wesl`, for the region's subway entrances.
const TRAIN_SHADER: Handle<Shader> = uuid_handle!("91d7e2c4-5b38-4a6f-8d10-6ec3f7b2a095");

/// The eye's half width, or the spade's half height or ship's half length (logical pixels at 720 lines) from afar and near by.
const SIZE_PX: [f32; 2] = [11.0, 20.0];
/// The distances (m) where it starts to grow, and where it has grown.
const GROWS_M: [f32; 2] = [6_000.0, 400.0];
/// As those, for the train over a subway stair, of which a corner may have four: half its width,
/// and the distances (m) it grows between.
const TRAIN_PX: [f32; 2] = [8.0, 15.0];
const TRAIN_GROWS_M: [f32; 2] = [180.0, 40.0];
/// The arrow's bounces a second, and its turns through the spectrum.
const BOUNCES_HZ: f32 = 1.1;
const SPECTRUM_HZ: f32 = 0.35;
/// How fast (a second) an eye glides from one entrance to the next as the fly circles.
const GLIDE_HZ: f32 = 4.0;

/// An eye to draw this frame.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Beckon {
    /// Region-local (m), lowered by the Earth's curvature as its building is.
    pub at: DVec3,
    /// How strongly the eye and its arrow show, 0 to 1.
    pub shows: f32,
    pub arrow: f32,
    pub sign: Sign,
}

/// The region's eyes, by their buildings' places in its list of landmarks.
#[derive(Resource, Default)]
pub struct Beckons(pub HashMap<usize, Beckon>);

/// The eye over the canal ahead that the fly can dive into.
#[derive(Resource, Default)]
pub struct WaterBeckon(pub Option<Beckon>);

/// The ships over the region's famous wrecks.
#[derive(Resource, Default)]
pub struct WreckBeckons(pub Vec<Beckon>);

/// The trains over the subway's stairs near the fly, and the arrows in its trains' open doors.
#[derive(Resource, Default)]
pub struct SubwayBeckons(pub Vec<(BeckoningEye, Beckon)>);

/// What an eye is for.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BeckoningEye {
    /// The building at this place in the region's list.
    Landmark(usize),
    /// [`WaterBeckon`]'s.
    Canal,
    /// The wreck at this place among [`WreckBeckons`].
    Wreck(usize),
    /// A station's stop, and the place of the stair among its own.
    Stair(&'static str, usize),
    /// A train, the place of a car in it, and of a door in that.
    Door(Entity, usize, usize),
}

/// The mesh and material every eye draws with.
#[derive(Default)]
pub struct EyeAssets(Option<(Handle<Mesh>, Handle<EyeMaterial>)>);

/// Two billboards, the eye's and the arrow's: `x`, `y` the corner and `z` which.
fn mesh() -> Mesh {
    let corners = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    let positions: Vec<[f32; 3]> = [0.0, 1.0]
        .into_iter()
        .flat_map(|which| corners.map(|[x, y]| [x, y, which]))
        .collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_indices(Indices::U16(vec![0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7]))
}

fn look(shows: f32) -> EyeLook {
    EyeLook {
        size: Vec4::new(SIZE_PX[0], SIZE_PX[1], GROWS_M[0], GROWS_M[1]),
        train: Vec4::new(TRAIN_PX[0], TRAIN_PX[1], TRAIN_GROWS_M[0], TRAIN_GROWS_M[1]),
        pace: Vec4::new(BOUNCES_HZ, SPECTRUM_HZ, shows, 0.0),
    }
}

fn tag(b: &Beckon) -> MeshTag {
    let byte = |x: f32| (x.clamp(0.0, 1.0) * 255.0).round() as u32;
    let sign = match b.sign {
        Sign::Eye => 0,
        Sign::Spade => 1,
        Sign::Water => 2,
        Sign::Wreck => 4,
        Sign::Statue => 8,
        Sign::Train => 16,
        Sign::Door => 32,
    };
    MeshTag::new(byte(b.shows) | (byte(b.arrow) << 8) | (sign << 16))
}

/// All that beckons the fly just now.
#[derive(SystemParam)]
pub struct Signs<'w> {
    landmarks: Res<'w, Beckons>,
    subway: Option<Res<'w, SubwayBeckons>>,
    water: Option<Res<'w, WaterBeckon>>,
    wrecks: Option<Res<'w, WreckBeckons>>,
}

/// Draws [`Beckons`], [`SubwayBeckons`], [`WreckBeckons`] and [`WaterBeckon`]: an eye gliding to where each building's is, fading as the clouds close.
pub fn sync(
    mut commands: Commands,
    signs: Signs,
    (cloud, dive): (Option<Res<CloudDensity>>, Option<Res<DiveState>>),
    time: Res<Time<Virtual>>,
    mut assets: Local<EyeAssets>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<EyeMaterial>>),
    mut eyes: Query<(Entity, &BeckoningEye, &mut ScatterAnchor, &mut MeshTag)>,
) {
    let (mesh, material) = assets.0.get_or_insert_with(|| {
        (
            meshes.add(mesh()),
            materials.add(EyeMaterial { look: look(1.0) }),
        )
    });
    let want = look(1.0 - cloud.map_or(0.0, |c| c.0));
    if materials.get(&*material).is_some_and(|m| m.look != want)
        && let Some(mut m) = materials.get_mut(&*material)
    {
        m.look = want;
    }
    // Only the wrecks beckon through the water.
    let under = dive.is_some_and(|d| d.view().is_some());
    let canal = signs
        .water
        .and_then(|w| w.0)
        .map(|b| (BeckoningEye::Canal, b));
    let landmarks = signs.landmarks.0.iter();
    let landmarks = landmarks.map(|(k, b)| (BeckoningEye::Landmark(*k), *b));
    let subway = signs.subway.iter().flat_map(|s| &s.0).copied();
    let above = landmarks.chain(subway).chain(canal);
    let wrecks = signs.wrecks.iter().flat_map(|w| &w.0).enumerate();
    let mut waiting: HashMap<_, _> = above
        .filter(|_| !under)
        .chain(wrecks.map(|(k, b)| (BeckoningEye::Wreck(k), *b)))
        .collect();
    for (entity, eye, mut anchor, mut shown) in &mut eyes {
        let Some(b) = waiting.remove(eye) else {
            commands.entity(entity).despawn();
            continue;
        };
        let share = 1.0 - (-GLIDE_HZ * time.delta_secs()).exp();
        anchor.local_m = anchor.local_m.lerp(b.at, f64::from(share));
        shown.set_if_neq(tag(&b));
    }
    for (eye, b) in waiting {
        commands.spawn((
            Name::new("beckoning eye"),
            eye,
            ScatterAnchor { local_m: b.at },
            Transform::default(),
            Visibility::default(),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            tag(&b),
            NoFrustumCulling,
            RenderLayers::layer(FLY_LAYER),
        ));
    }
}

/// The spade's, the ship's, the statue's and the rowing boat's shapes, for the shaders that import
/// `package::spade`, `package::ship`, `package::statue`, `package::rowboat`,
/// `package::droplet`, `package::castle` and `package::train`.
pub fn add_shape_shaders(app: &mut App) {
    let spade = Shader::from_wesl(
        include_str!("../../../timefly/assets/shaders/spade.wesl"),
        "embedded://timefly/spade.wesl",
    );
    let ship = Shader::from_wesl(
        include_str!("../../../timefly/assets/shaders/ship.wesl"),
        "embedded://timefly/ship.wesl",
    );
    let statue = Shader::from_wesl(
        include_str!("../../../timefly/assets/shaders/statue.wesl"),
        "embedded://timefly/statue.wesl",
    );
    let rowboat = Shader::from_wesl(
        include_str!("../../../timefly/assets/shaders/rowboat.wesl"),
        "embedded://timefly/rowboat.wesl",
    );
    let mut shaders = app.world_mut().resource_mut::<Assets<Shader>>();
    let _ = shaders.insert(SPADE_SHADER.id(), spade);
    let _ = shaders.insert(SHIP_SHADER.id(), ship);
    let _ = shaders.insert(STATUE_SHADER.id(), statue);
    let droplet = Shader::from_wesl(
        include_str!("../../../timefly/assets/shaders/droplet.wesl"),
        "embedded://timefly/droplet.wesl",
    );
    let _ = shaders.insert(ROWBOAT_SHADER.id(), rowboat);
    let _ = shaders.insert(DROPLET_SHADER.id(), droplet);
    let castle = Shader::from_wesl(
        include_str!("../../../timefly/assets/shaders/castle.wesl"),
        "embedded://timefly/castle.wesl",
    );
    let _ = shaders.insert(CASTLE_SHADER.id(), castle);
    let train = Shader::from_wesl(
        include_str!("../../../timefly/assets/shaders/train.wesl"),
        "embedded://timefly/train.wesl",
    );
    let _ = shaders.insert(TRAIN_SHADER.id(), train);
}

/// The shader and the material's render plugin.
pub fn register(app: &mut App) {
    if !timefly_materials::landmarks::register_eye_material(app) {
        return;
    }
    add_shape_shaders(app);
    let shader = Shader::from_wesl(
        include_str!("../../../timefly/assets/shaders/landmark_eyes.wesl"),
        "embedded://timefly/landmark_eyes.wesl",
    );
    let _ = app
        .world_mut()
        .resource_mut::<Assets<Shader>>()
        .insert(EYE_SHADER.id(), shader);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tag_carries_the_eye_and_its_arrow() {
        let b = Beckon {
            at: DVec3::ZERO,
            shows: 1.0,
            arrow: 0.5,
            sign: Sign::Eye,
        };
        assert_eq!(tag(&b).value, 255 | (128 << 8));
        assert_eq!(tag(&Beckon { shows: 0.0, ..b }).value & 255, 0);
        let sign = Sign::Spade;
        assert_eq!(tag(&Beckon { sign, ..b }).value, tag(&b).value | (1 << 16));
        let sign = Sign::Water;
        assert_eq!(tag(&Beckon { sign, ..b }).value, tag(&b).value | (2 << 16));
        let sign = Sign::Wreck;
        assert_eq!(tag(&Beckon { sign, ..b }).value, tag(&b).value | (4 << 16));
        let sign = Sign::Train;
        assert_eq!(tag(&Beckon { sign, ..b }).value, tag(&b).value | (16 << 16));
        let sign = Sign::Door;
        assert_eq!(tag(&Beckon { sign, ..b }).value, tag(&b).value | (32 << 16));
    }

    #[test]
    fn the_shader_reads_the_look_it_is_given() {
        let wesl = include_str!("../../../timefly/assets/shaders/landmark_eyes.wesl");
        for field in [
            "size: vec4<f32>,",
            "pace: vec4<f32>,",
            "train: vec4<f32>,",
            "@binding(0) var<uniform> look: EyeLook;",
        ] {
            assert!(wesl.contains(field), "landmark_eyes.wesl lacks `{field}`");
        }
    }
}

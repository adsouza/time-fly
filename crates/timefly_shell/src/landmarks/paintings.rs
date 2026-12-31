//! The pictures on a landmark's walls ([`timefly_landmarks::paintings`]): photographs of the
//! Sistine Chapel's frescoes and the Guggenheim's parodies, the exceptions to the landmarks'
//! image-free colours (O16; Tony's rulings, 2026-12-22 and 2026-12-26).
//!
//! They are JPEGs under `landmarks/paintings/`, asked for only while the lamps of a building with
//! paintings burn, and let go once they are out, so nobody pays for them who only passes by. A
//! painting draws in the lamps' material ([`super::lamps`]) with its picture as the colour. Until
//! its picture has loaded its mesh stays hidden and the plaster behind it shows.

use std::io;

use bevy::asset::io::Reader;
use bevy::asset::{AssetLoader, LoadContext, RenderAssetUsages};
use bevy::camera::visibility::RenderLayers;
use bevy::image::{CompressedImageFormats, ImageSampler, ImageSamplerDescriptor, ImageType};
use bevy::prelude::*;
use timefly_landmarks::doors::Lamp;
use timefly_landmarks::models::Dusk;
use timefly_landmarks::paintings::Painting;

use super::lamps::{self, LampMaterial, Lights, Lit};
use crate::asset_retry::LateLoads;
use crate::scene::TERRAIN_LAYER;

/// The pictures' extension, which sends them to [`FrescoLoader`].
const EXTENSION: &str = "fresco.jpg";

/// Where the picture `name` lies among the assets.
pub fn path(name: &str) -> String {
    format!("landmarks/paintings/{name}.{EXTENSION}")
}

/// A painting whose picture may still be loading.
#[derive(Component)]
pub struct Hung(pub Handle<Image>);

/// A painting, and whether its picture is asked for.
#[derive(Component)]
pub struct Canvas {
    picture: &'static str,
    asked: bool,
}

/// A landmark's paintings: each one's mesh, its picture's name and its material, bare until the
/// picture is asked for.
pub(super) type Gallery = Vec<(Handle<Mesh>, &'static str, Handle<LampMaterial>)>;

/// Uploads `paintings`, of a building lit by `lamps` or a tomb where daylight dies away in `dusk`.
pub(super) fn hang(
    paintings: &[Painting],
    lamps: &[Lamp],
    dusk: Option<Dusk>,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<LampMaterial>,
) -> Gallery {
    paintings
        .iter()
        .map(|p| {
            let bare = materials.add(material(None, lamps, dusk));
            (meshes.add(p.mesh()), p.picture, bare)
        })
        .collect()
}

/// Puts `gallery` on the landmark `parent`, at `place` in the region's list, each painting hidden
/// until its picture is there.
pub(super) fn spawn(
    commands: &mut Commands,
    parent: Entity,
    place: usize,
    gallery: Option<&Gallery>,
) {
    for (mesh, picture, material) in gallery.into_iter().flatten() {
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Canvas {
                picture,
                asked: false,
            },
            Visibility::Hidden,
            Lit(place),
            RenderLayers::layer(TERRAIN_LAYER),
            ChildOf(parent),
        ));
    }
}

/// Asks for a building's pictures when its lamps come on, and lets them go when they are out.
/// Without a server the walls stay bare.
pub(super) fn ask(
    lights: Res<Lights>,
    server: Option<Res<AssetServer>>,
    materials: Option<ResMut<Assets<LampMaterial>>>,
    mut canvases: Query<(
        Entity,
        &mut Canvas,
        &Lit,
        &MeshMaterial3d<LampMaterial>,
        &mut Visibility,
    )>,
    mut commands: Commands,
) {
    let (Some(server), Some(mut materials)) = (server, materials) else {
        return;
    };
    for (e, mut canvas, lit, material, mut shows) in &mut canvases {
        let near = lights.0.get(&lit.0).is_some_and(|level| *level > 0.0);
        if near == canvas.asked {
            continue;
        }
        let Some(mut material) = materials.get_mut(&material.0) else {
            continue;
        };
        canvas.asked = near;
        if near {
            let picture = server.load::<Image>(path(canvas.picture));
            paint(&mut material, Some(picture.clone()));
            commands.entity(e).insert(Hung(picture));
        } else {
            paint(&mut material, None);
            *shows = Visibility::Hidden;
            commands.entity(e).remove::<Hung>();
        }
    }
}

/// Shows each painting once its picture is there.
pub(super) fn unveil(
    images: Option<Res<Assets<Image>>>,
    mut hung: Query<(Entity, &Hung, &mut Visibility)>,
    mut commands: Commands,
) {
    let Some(images) = images else { return };
    for (e, picture, mut shows) in &mut hung {
        if images.contains(&picture.0) {
            *shows = Visibility::Inherited;
            commands.entity(e).remove::<Hung>();
        }
    }
}

/// Asks again for the pictures that failed for a passing reason.
pub(super) fn retry_pictures(
    hung: Query<&Hung>,
    server: Res<AssetServer>,
    time: Res<Time<Real>>,
    mut late: Local<LateLoads>,
) {
    late.retry(
        &server,
        hung.iter().map(|picture| &picture.0),
        time.elapsed_secs_f64(),
    );
}

/// A picture's share (sRGB, of 255) of the light on it: the photographs were lit already, and at
/// full strength the lamps bleach their skies and skin.
const TONE: u8 = 215;

/// The material of `picture` in a building lit by `lamps`: the plaster's, coloured by the picture,
/// which also colours its share of the shade floor.
pub fn material(
    picture: Option<Handle<Image>>,
    lamps: &[Lamp],
    dusk: Option<Dusk>,
) -> LampMaterial {
    let mut m = lamps::material([TONE; 3], lamps, dusk);
    paint(&mut m, picture);
    m
}

fn paint(material: &mut LampMaterial, picture: Option<Handle<Image>>) {
    material.base.base_color_texture = picture.clone();
    material.base.emissive_texture = picture;
}

/// Loads a picture with a full chain of mips: a ceiling seen from the floor, or from the door, is
/// many texels to a pixel.
#[derive(Default, TypePath)]
pub(super) struct FrescoLoader;

impl AssetLoader for FrescoLoader {
    type Asset = Image;
    type Settings = ();
    type Error = io::Error;
    #[tracing::instrument(level = "debug", skip_all, fields(path = %load_context.path()), err)]
    async fn load(
        &self,
        reader: &mut dyn Reader,
        _: &(),
        load_context: &mut LoadContext<'_>,
    ) -> io::Result<Image> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        decode(&bytes)
    }
    fn extensions(&self) -> &[&str] {
        &[EXTENSION]
    }
}

fn decode(jpeg: &[u8]) -> io::Result<Image> {
    let mut image = Image::from_buffer(
        jpeg,
        ImageType::Extension("jpg"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::Descriptor(ImageSamplerDescriptor {
            anisotropy_clamp: 8,
            ..ImageSamplerDescriptor::linear()
        }),
        RenderAssetUsages::RENDER_WORLD,
    )
    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
    let size = [image.width() as usize, image.height() as usize];
    let base = image.data.take().unwrap_or_default();
    let (data, levels) = mips(base, size);
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = levels;
    Ok(image)
}

/// `base` (RGBA, sRGB) followed by each half-size level down to one texel, and how many levels
/// that makes. Each texel is the mean light of the four under it.
fn mips(base: Vec<u8>, [mut w, mut h]: [usize; 2]) -> (Vec<u8>, u32) {
    let linear: Vec<f32> = (0..=255)
        .map(|v| Color::srgb_u8(v, 0, 0).to_linear().red)
        .collect();
    let mut data = base;
    let mut levels = 1;
    let mut from = 0;
    while w > 1 || h > 1 {
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let to = data.len();
        for y in 0..nh {
            for x in 0..nw {
                let at = |dx: usize, dy: usize| {
                    let (x, y) = ((2 * x + dx).min(w - 1), (2 * y + dy).min(h - 1));
                    from + 4 * (y * w + x)
                };
                let four = [at(0, 0), at(1, 0), at(0, 1), at(1, 1)];
                for c in 0..3 {
                    let mean = four
                        .iter()
                        .map(|&i| linear[data[i + c] as usize])
                        .sum::<f32>()
                        / 4.0;
                    // The two halves of sRGB's curve, near enough to its table's entries.
                    let v = Color::linear_rgb(mean, 0.0, 0.0).to_srgba().red;
                    data.push((v * 255.0).round() as u8);
                }
                data.push(255);
            }
        }
        (w, h, from) = (nw, nh, to);
        levels += 1;
    }
    (data, levels)
}

#[cfg(test)]
#[path = "paintings_tests.rs"]
mod tests;

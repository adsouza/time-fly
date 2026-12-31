//! The shopfronts of a chunk in one draw, with its awnings, signs, bins, mailboxes, hydrants, kiosks and dumpsters; its bicycle racks take
//! the same material. They come in some 200 colours, so a mesh and a
//! material for each made hundreds of draws of a street of shops. Every colour is a texel of one
//! small texture instead, and a face's texture coordinates pick its own.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use timefly_core::settlement::city::sign_language::SignLanguage;
use timefly_landmarks::geometry::Builder;
use timefly_settlement::street_detail::{
    Piece, bike_racks, dumpsters, hydrants, link_kiosks, mailboxes, model, street_bins,
};
use timefly_wording::shopfronts::{PharmacyEmblem, SHOPS, ShopEra, allows_patio, shop_badge};

/// The texture's side in texels.
const SIDE: u32 = 32;

/// The shops' colours and the material that holds them all.
pub(super) struct ShopPaint {
    texels: BTreeMap<[u8; 3], u32>,
    pub(super) material: Handle<StandardMaterial>,
}

/// Every colour a shopfront, an awning, a sign, a bin, a mailbox, a hydrant, a dumpster, a kiosk or a bicycle rack is drawn in.
fn colours() -> BTreeSet<[u8; 3]> {
    let emblems = [
        PharmacyEmblem::GreenCross,
        PharmacyEmblem::RedApothekeA,
        PharmacyEmblem::RxBadge,
        PharmacyEmblem::EastAsiaKanji,
        PharmacyEmblem::MortarPestle,
    ];
    let mut found = BTreeSet::from([timefly_settlement::street_detail::ALCOVE_DARK]);
    for (shop_id, era) in every_shop() {
        // A shop is built alike in every language that gives it the same sign.
        let mut badges = Vec::new();
        for lang in SignLanguage::ALL {
            let badge = shop_badge(shop_id, lang);
            if badges.contains(&badge) {
                continue;
            }
            badges.push(badge);
            for emblem in emblems {
                let patios: &[bool] = if !era.is_open() && allows_patio(shop_id) {
                    &[false, true]
                } else {
                    &[false]
                };
                for &patio in patios {
                    let shop = Piece::Shopfront {
                        at: Vec3::ZERO,
                        facing: 0.0,
                        width: 5.0,
                        height: 3.4,
                        shop_id,
                        lang: Some(lang),
                        era,
                        emblem,
                        wire_to: Some(Vec3::new(8.0, 8.0, 0.0)),
                        patio,
                    };
                    found.extend(model(&[shop], default()).into_keys());
                }
            }
        }
    }
    found.extend(bike_racks::colours());
    let bins = street_bins::one_of_each().into_iter();
    let signs = timefly_settlement::street_signs::one_of_each();
    for piece in bins
        .chain(mailboxes::one_of_each())
        .chain(hydrants::one_of_each())
        .chain(dumpsters::one_of_each())
        .chain(link_kiosks::one_of_each())
        .chain(signs)
    {
        found.extend(model(&[piece], default()).into_keys());
    }
    found
}

/// Every shop, as each era builds it.
fn every_shop() -> impl Iterator<Item = (u16, ShopEra)> {
    let eras = [
        ShopEra::Ancient,
        ShopEra::Open,
        ShopEra::Paned,
        ShopEra::Historic,
        ShopEra::Modern,
    ];
    (0..SHOPS.len() as u16).flat_map(move |shop_id| eras.map(|era| (shop_id, era)))
}

/// The middle of a texel in texture coordinates.
fn middle(texel: u32) -> [f32; 2] {
    [texel % SIDE, texel / SIDE].map(|k| (k as f32 + 0.5) / SIDE as f32)
}

impl ShopPaint {
    pub(super) fn new(
        materials: &mut Assets<StandardMaterial>,
        images: &mut Assets<Image>,
    ) -> Self {
        let mut pixels = vec![255; (SIDE * SIDE * 4) as usize];
        let mut texels = BTreeMap::new();
        for (texel, colour) in (0..SIDE * SIDE).zip(colours()) {
            pixels[texel as usize * 4..][..3].copy_from_slice(&colour);
            texels.insert(colour, texel);
        }
        let image = images.add(Image::new(
            Extent3d {
                width: SIDE,
                height: SIDE,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            pixels,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        ));
        let material = materials.add(StandardMaterial {
            base_color_texture: Some(image.clone()),
            emissive_texture: Some(image),
            ..crate::landmarks::material([255; 3])
        });
        Self { texels, material }
    }

    /// The texture coordinates of `colour`, one of the shops'.
    pub(super) fn uv(&self, colour: [u8; 3]) -> [f32; 2] {
        middle(self.texels.get(&colour).copied().unwrap_or(0))
    }

    /// One mesh of the parts of `model` in the shops' colours, which leave it.
    pub(super) fn mesh(&self, model: &mut HashMap<[u8; 3], Builder>) -> Option<Mesh> {
        let mut whole: Option<Mesh> = None;
        for (colour, &texel) in &self.texels {
            let Some(part) = model.remove(colour).filter(|b| !b.is_empty()) else {
                continue;
            };
            let uv = middle(texel);
            let mut mesh = part.mesh();
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![uv; mesh.count_vertices()]);
            match &mut whole {
                Some(whole) => whole
                    .merge(&mesh)
                    .expect("every part has the same attributes"),
                None => whole = Some(mesh),
            }
        }
        whole
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    #[test]
    fn a_street_of_shops_is_one_mesh_that_keeps_its_colours() {
        let (mut materials, mut images) = (Assets::default(), Assets::default());
        let paint = ShopPaint::new(&mut materials, &mut images);
        assert_eq!(paint.texels.len(), colours().len(), "the texture is full");
        let street: Vec<Piece> = SignLanguage::ALL
            .into_iter()
            .flat_map(|lang| every_shop().map(move |(shop_id, era)| (lang, shop_id, era)))
            .map(|(lang, shop_id, era)| Piece::Shopfront {
                at: Vec3::Z * f32::from(shop_id) * 5.0,
                facing: 0.0,
                width: 5.0,
                height: 3.4,
                shop_id,
                lang: Some(lang),
                era,
                emblem: PharmacyEmblem::RxBadge,
                wire_to: None,
                patio: !era.is_open() && allows_patio(shop_id),
            })
            .collect();
        let mut parts = model(&street, default());
        let corners = |b: &Builder| b.mesh().count_vertices();
        let of: HashMap<[u8; 3], usize> = parts.iter().map(|(&c, b)| (c, corners(b))).collect();
        let mesh = paint.mesh(&mut parts).unwrap();
        assert!(parts.is_empty(), "{:?} have no texel", parts.keys());

        // Each corner reads the colour its part had.
        let (_, image) = images.iter().next().unwrap();
        let pixels = image.data.as_ref().unwrap();
        let Some(VertexAttributeValues::Float32x2(uv)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("texture coordinates");
        };
        let mut read: HashMap<[u8; 3], usize> = HashMap::new();
        for [u, v] in uv {
            let [x, y] = [u, v].map(|k| (k * SIDE as f32) as usize);
            let p = (y * SIDE as usize + x) * 4;
            *read
                .entry([pixels[p], pixels[p + 1], pixels[p + 2]])
                .or_default() += 1;
        }
        assert_eq!(read, of);
        for pieces in [
            street_bins::one_of_each(),
            mailboxes::one_of_each(),
            hydrants::one_of_each(),
        ] {
            let mut parts = model(&pieces, default());
            assert!(paint.mesh(&mut parts).is_some() && parts.is_empty());
        }
    }
}

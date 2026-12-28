//! What the trucks are drawn with, on the highways and at the container docks.

use std::collections::HashMap;

use bevy::prelude::*;
use timefly_core::transport::trucks::Tractor;
use timefly_core::transport::trucks::liveries::LIVERIES;
use timefly_settlement::trucks::{BLACK, PAINTS, container, tractor, trailer};

/// The one [`Look`], made when the first truck needs it.
#[derive(Resource, Default)]
pub(in crate::settlement) struct Looks(Option<Look>);

impl Looks {
    pub fn get(
        &mut self,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
        images: &mut Assets<Image>,
    ) -> &Look {
        self.0
            .get_or_insert_with(|| Look::new(meshes, materials, images))
    }
}

/// A mesh with its material, and whether it is one of the small parts.
pub(in crate::settlement) type Painted = (Handle<Mesh>, Handle<StandardMaterial>, bool);

/// What the trucks of one kind are drawn with.
pub(in crate::settlement) struct KindLook {
    pub paint: Handle<Mesh>,
    pub tractor: Vec<Painted>,
    pub trailer: Vec<Painted>,
}

/// What every truck is drawn with.
pub(in crate::settlement) struct Look {
    kinds: [KindLook; 2],
    pub paints: Vec<Handle<StandardMaterial>>,
    pub containers: Vec<Handle<Mesh>>,
    pub lettered: Handle<StandardMaterial>,
}

const KINDS: [Tractor; 2] = [Tractor::Conventional, Tractor::CabOver];

impl Look {
    fn new(
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
        images: &mut Assets<Image>,
    ) -> Look {
        let mut colours: HashMap<[u8; 3], Handle<StandardMaterial>> = HashMap::new();
        let mut material = |colour: [u8; 3], materials: &mut Assets<StandardMaterial>| {
            let held = colours.entry(colour).or_insert_with(|| {
                materials.add(StandardMaterial {
                    // Paint, glass and chrome shine a little, tires don't.
                    perceptual_roughness: if colour == BLACK { 0.95 } else { 0.45 },
                    alpha_mode: crate::scene::FADES,
                    ..crate::landmarks::material(colour)
                })
            });
            held.clone()
        };
        let kinds = KINDS.map(|kind| {
            let mut paint = Handle::default();
            let mut parts = |parts: Vec<timefly_settlement::trucks::Part>| {
                let mut painted = Vec::new();
                for (k, (colour, mesh)) in parts.into_iter().enumerate() {
                    let mesh = meshes.add(mesh);
                    match colour {
                        Some(colour) => {
                            painted.push((mesh, material(colour, materials), k > 2));
                        }
                        None => paint = mesh,
                    }
                }
                painted
            };
            let (tractor, trailer) = (parts(tractor(kind)), parts(trailer(kind)));
            KindLook {
                paint,
                tractor,
                trailer,
            }
        });
        let paints = PAINTS.map(|colour| material(colour, materials)).to_vec();
        let texture = images.add(super::lettering::texture());
        let lettered = materials.add(StandardMaterial {
            base_color_texture: Some(texture.clone()),
            emissive_texture: Some(texture),
            alpha_mode: crate::scene::FADES,
            ..crate::landmarks::material([255; 3])
        });
        Look {
            kinds,
            paints,
            containers: (0..LIVERIES.len())
                .map(|k| meshes.add(container(k)))
                .collect(),
            lettered,
        }
    }

    pub fn kind(&self, kind: Tractor) -> &KindLook {
        &self.kinds[usize::from(kind == Tractor::CabOver)]
    }
}

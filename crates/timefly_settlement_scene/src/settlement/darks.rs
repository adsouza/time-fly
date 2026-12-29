//! The dark behind the shopfronts that have no glass, where their rooms are not drawn. Those of a
//! street chunk are one mesh, and a shop that stands open ([`super::homes`]) is left out of it.

use std::collections::HashSet;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use timefly_settlement::street_detail::{Piece, dark_of};

/// A shopfront: its middle at the ground (mm), which tells it from any other, and its shop.
pub(super) type ShopKey = ([i64; 3], u16);

/// The key of the shop `shop_id` whose front stands at `at`.
pub(super) fn shop_key(at: Vec3, shop_id: u16) -> ShopKey {
    (at.to_array().map(|x| (f64::from(x) * 1e3) as i64), shop_id)
}

/// The shops whose rooms are drawn, and open to the fly.
#[derive(Resource, Default, PartialEq)]
pub(super) struct OpenShops(pub(super) HashSet<ShopKey>);

/// The dark openings of a chunk of street, on the entity that draws them.
#[derive(Component)]
pub(super) struct Darks {
    /// Each shop with its opening's corners, against the clock seen from the street.
    quads: Vec<(ShopKey, [Vec3; 4])>,
    uv: [f32; 2],
    /// Those of them that are left out.
    open: Vec<bool>,
}

impl Darks {
    /// Those of `pieces`, moved by `by`, in the colour at `uv` of the shops' texture.
    pub(super) fn of(pieces: &[Piece], by: Vec3, uv: [f32; 2]) -> Option<Self> {
        let quads: Vec<_> = pieces.iter().filter_map(|p| quad(p, by)).collect();
        (!quads.is_empty()).then(|| Self {
            open: vec![false; quads.len()],
            quads,
            uv,
        })
    }

    pub(super) fn mesh(&self) -> Mesh {
        let (mut at, mut normal, mut indices) = (Vec::new(), Vec::new(), Vec::new());
        for ((_, quad), open) in self.quads.iter().zip(&self.open) {
            let base = at.len() as u32;
            let out = (quad[1] - quad[0]).cross(quad[3] - quad[0]).normalize();
            // One left out is drawn together to a point.
            at.extend(quad.map(|p| if *open { quad[0] } else { p }.to_array()));
            normal.extend([out.to_array(); 4]);
            indices.extend([0, 1, 2, 0, 2, 3].map(|k| base + k));
        }
        let uv = vec![self.uv; at.len()];
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normal)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_indices(Indices::U32(indices))
    }

    /// Leaves out the shops of `open`. Whether that changes anything.
    fn leave(&mut self, open: &OpenShops) -> bool {
        let now: Vec<bool> = self.quads.iter().map(|q| open.0.contains(&q.0)).collect();
        let changed = now != self.open;
        self.open = now;
        changed
    }
}

fn quad(piece: &Piece, by: Vec3) -> Option<(ShopKey, [Vec3; 4])> {
    let Piece::Shopfront { at, shop_id, .. } = *piece else {
        return None;
    };
    let (middle, facing, [w, h]) = dark_of(piece)?;
    let turn = Quat::from_rotation_y(facing);
    let corner = |z: f32, y: f32| middle + by + turn * Vec3::new(0.0, y * h / 2.0, z * w / 2.0);
    // The front's own z runs from right to left as the street sees it.
    let quad = [(1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)].map(|(z, y)| corner(z, y));
    Some((shop_key(at, shop_id), quad))
}

/// Draws the dark behind every shut shop, and behind no open one.
pub(super) fn darken(
    open: Res<OpenShops>,
    mut all: Query<(&mut Mesh3d, &mut Darks)>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    for (mut mesh, mut darks) in &mut all {
        if (open.is_changed() || darks.is_added()) && darks.leave(&open) {
            mesh.0 = meshes.add(darks.mesh());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;
    use timefly_core::settlement::city::shopfronts::{PharmacyEmblem, ShopEra};

    fn front(at: Vec3, era: ShopEra) -> Piece {
        Piece::Shopfront {
            at,
            facing: 0.7,
            width: 5.0,
            height: 3.0,
            shop_id: 254,
            lang: None,
            era,
            emblem: PharmacyEmblem::RxBadge,
            wire_to: None,
            patio: false,
        }
    }

    /// The dark faces the street, and that of a shop that opens is gone.
    #[test]
    fn an_open_shop_has_no_dark_in_its_opening() {
        let (a, b) = (Vec3::new(3.0, 1.0, 2.0), Vec3::new(9.0, 1.0, 2.0));
        let street = [
            front(a, ShopEra::Open),
            front(b, ShopEra::Ancient),
            front(b, ShopEra::Paned),
        ];
        let mut darks = Darks::of(&street, Vec3::ZERO, [0.5; 2]).unwrap();
        assert_eq!(darks.quads.len(), 2);
        let out = Quat::from_rotation_y(0.7) * Vec3::X;
        for (_, q) in &darks.quads {
            assert!((q[1] - q[0]).cross(q[3] - q[0]).normalize().dot(out) > 0.99);
        }
        let open = OpenShops(HashSet::from([shop_key(a, 254)]));
        assert!(darks.leave(&open) && !darks.leave(&open));
        let mesh = darks.mesh();
        let Some(VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no positions");
        };
        assert!(at[..4].iter().all(|p| *p == at[0]) && at[4] != at[5]);
        assert!(darks.leave(&OpenShops::default()));
    }
}

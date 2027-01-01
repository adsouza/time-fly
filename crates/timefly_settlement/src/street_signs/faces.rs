//! The signs' models: their posts, boards and beams in plain colours, and the lettered faces,
//! which sample the atlas of their voice and paint.

use std::collections::{BTreeMap, HashMap};

use bevy_asset::RenderAssetUsages;
use bevy_math::{DVec2, Quat, Vec3};
use bevy_mesh::{Indices, Mesh, PrimitiveTopology};
use timefly_geom::Builder;
use timefly_wording::street_signs::{
    Atlas, HIGHWAY_ATLAS, HighwayPaint, STREET_ATLAS, StreetPaint, StreetVoice,
};

use super::{HighwaySign, Plate, Stand, StreetSign};
use crate::street_detail::Piece;
use crate::street_kit::turn;

const STEEL: [u8; 3] = [118, 122, 120];
const POST: [u8; 3] = [72, 76, 78];

/// A street sign's plate (m), in the proportions of its atlas's cells: larger than most real
/// ones, so that a fly over the street can read it.
const PLATE_M: [f32; 2] = [1.76, 0.44];
/// The length (m) of a finger's point.
const POINT_M: f32 = 0.22;
/// Half the width (m) of a street sign's post.
const POST_M: f32 = 0.035;
/// A highway sign's panel (m), and how high its foot is over the road.
const PANEL_M: [f32; 2] = [7.2, 3.6];
const PANEL_FOOT_M: f32 = 5.6;

/// The texture a lettered face samples.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Lettering {
    Street(StreetVoice, StreetPaint),
    Highway(StreetVoice, HighwayPaint),
}

/// The corners in a texture of all of it.
pub(crate) const WHOLE: ([f32; 2], [f32; 2]) = ([0.0; 2], [1.0; 2]);

/// Faces that share a texture, in one mesh.
#[derive(Default)]
pub(crate) struct Faces {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

impl Faces {
    /// Adds a flat face round `corners` (top left, top right, then down, as its reader sees
    /// them) with the texture between `uv`'s two corners.
    pub(crate) fn quad(&mut self, corners: [Vec3; 4], normal: Vec3, uv: ([f32; 2], [f32; 2])) {
        let ([u0, v0], [u1, v1]) = uv;
        let base = self.positions.len() as u32;
        self.positions.extend(corners.map(|p| p.to_array()));
        self.normals.extend([normal.to_array(); 4]);
        self.uvs.extend([[u0, v0], [u1, v0], [u1, v1], [u0, v1]]);
        self.indices
            .extend([0, 3, 2, 0, 2, 1].map(|k: u32| base + k));
    }

    /// Adds a triangle in the colour of the texture at `uv`, its corners in the order its reader
    /// sees them clockwise.
    fn triangle(&mut self, corners: [Vec3; 3], normal: Vec3, uv: [f32; 2]) {
        let base = self.positions.len() as u32;
        self.positions.extend(corners.map(|p| p.to_array()));
        self.normals.extend([normal.to_array(); 3]);
        self.uvs.extend([uv; 3]);
        self.indices.extend([base, base + 2, base + 1]);
    }

    pub(crate) fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_indices(Indices::U32(self.indices))
    }

    /// A lettered rectangle of `size` (m) round `middle`, facing `rot`'s x axis.
    fn plate(&mut self, middle: Vec3, rot: Quat, size: [f32; 2], (atlas, cell): (Atlas, u8)) {
        self.board(middle, rot, size, atlas.uv(cell));
    }

    /// The same with the texture between `uv`'s two corners.
    pub(crate) fn board(
        &mut self,
        middle: Vec3,
        rot: Quat,
        size: [f32; 2],
        uv: ([f32; 2], [f32; 2]),
    ) {
        let [w, h] = size.map(|m| m * 0.5);
        // The reader's left is the plate's +z.
        let at = |y: f32, z: f32| middle + rot * Vec3::new(0.0, y, z);
        let corners = [at(h, w), at(h, -w), at(-h, -w), at(-h, w)];
        self.quad(corners, rot * Vec3::X, uv);
    }
}

/// The lettered faces of the signs among `pieces`, a mesh for each texture, in order.
pub fn sign_faces(pieces: &[Piece], origin: DVec2) -> Vec<(Lettering, Mesh)> {
    let o = Vec3::new(origin.x as f32, 0.0, origin.y as f32);
    let mut faces = BTreeMap::<Lettering, Faces>::new();
    for piece in pieces {
        match piece {
            Piece::StreetSign(sign) => {
                for plate in &sign.plates {
                    let key = Lettering::Street(sign.voice, plate.paint);
                    letter_plate(faces.entry(key).or_default(), sign, plate, o);
                }
            }
            Piece::HighwaySign(sign) => {
                let key = Lettering::Highway(sign.voice, sign.paint);
                let rot = turn(sign.facing);
                let middle = panel_middle(sign, o) + rot * Vec3::X * 0.09;
                let cell = (HIGHWAY_ATLAS, sign.cell);
                faces
                    .entry(key)
                    .or_default()
                    .plate(middle, rot, PANEL_M, cell);
            }
            _ => {}
        }
    }
    faces.into_iter().map(|(key, f)| (key, f.mesh())).collect()
}

fn panel_middle(sign: &HighwaySign, o: Vec3) -> Vec3 {
    // Over the lanes, or by the only leg where the beam has no other end.
    let lean = match sign.legs {
        [Some([out, _]), None] => -(out - PANEL_M[0] * 0.5 - 0.8).max(0.0),
        [None, Some([out, _])] => (out - PANEL_M[0] * 0.5 - 0.8).max(0.0),
        _ => 0.0,
    };
    let up = PANEL_FOOT_M + PANEL_M[1] * 0.5;
    sign.at - o + turn(sign.facing) * Vec3::new(0.0, up, lean)
}

/// The middle of a plate on a sign with its foot at `at`: over it, but for a finger, which is
/// fixed to the post by its blunt end.
fn plate_middle(at: Vec3, plate: &Plate) -> Vec3 {
    let out = if plate.finger {
        PLATE_M[0] * 0.5 + POST_M
    } else {
        0.0
    };
    at + Vec3::Y * plate.up - turn(plate.facing) * Vec3::Z * out
}

/// How high (m) a sign's post reaches: up to the names, which sit on it, or past a lone finger.
fn post_top(plates: &[Plate]) -> f32 {
    let under = |p: &Plate| p.up - PLATE_M[1] * 0.5;
    let over = |p: &Plate| p.up + PLATE_M[1] * 0.5 + 0.06;
    let names = plates.iter().filter(|p| !p.finger).map(under);
    names
        .min_by(f32::total_cmp)
        .or_else(|| plates.iter().map(over).max_by(f32::total_cmp))
        .unwrap_or(0.0)
}

fn letter_plate(faces: &mut Faces, sign: &StreetSign, plate: &Plate, o: Vec3) {
    let middle = plate_middle(sign.at - o, plate);
    let sides: &[f32] = match sign.stand {
        Stand::Post => &[0.0, std::f32::consts::PI],
        Stand::Board | Stand::Wall => &[0.0],
    };
    for (i, &half_turn) in sides.iter().enumerate() {
        let rot = turn(plate.facing + half_turn);
        let at = middle + rot * Vec3::X * 0.02;
        faces.plate(at, rot, PLATE_M, (STREET_ATLAS, plate.cell));
        if plate.finger {
            // The point is at the front's right end, so at the back's left.
            let end = if i == 0 { -1.0 } else { 1.0 };
            let p = |y: f32, z: f32| at + rot * Vec3::new(0.0, y, z * end);
            let (w, h) = (PLATE_M[0] * 0.5, PLATE_M[1] * 0.5);
            let (top, tip, low) = (p(h, w), p(0.0, w + POINT_M), p(-h, w));
            let clockwise = if i == 0 {
                [top, tip, low]
            } else {
                [top, low, tip]
            };
            faces.triangle(clockwise, rot * Vec3::X, ground_uv(plate.cell));
        }
    }
}

/// A texel of a street sign's ground, between its frame and its letters.
fn ground_uv(cell: u8) -> [f32; 2] {
    let ([u0, v0], [u1, v1]) = STREET_ATLAS.uv(cell);
    let [w, h] = STREET_ATLAS.cell.map(|n| n as f32);
    [u0 + (u1 - u0) * 8.5 / w, v0 + (v1 - v0) * 8.5 / h]
}

/// The post, board or wall plate a street sign's faces are on.
pub(crate) fn street_model(out: &mut HashMap<[u8; 3], Builder>, sign: &StreetSign, o: Vec3) {
    let at = sign.at - o;
    let post = out.entry(POST).or_default();
    match sign.stand {
        Stand::Post => {
            let top = post_top(&sign.plates);
            post.prism(at - Vec3::Y * 0.2, at + Vec3::Y * top, POST_M);
        }
        Stand::Board => {
            for plate in &sign.plates {
                let rot = turn(plate.facing);
                for side in [-0.6, 0.6] {
                    let foot = at + rot * Vec3::new(-0.02, plate.up * 0.5 - 0.1, side);
                    post.cuboid(foot, Vec3::new(0.05, plate.up + 0.2, 0.06), rot);
                }
            }
        }
        Stand::Wall => {}
    }
    for plate in &sign.plates {
        let size = Vec3::new(0.03, PLATE_M[1] - 0.004, PLATE_M[0] - 0.004);
        post.cuboid(plate_middle(at, plate), size, turn(plate.facing));
    }
}

/// A highway sign's legs, beam and panel.
pub(crate) fn highway_model(out: &mut HashMap<[u8; 3], Builder>, sign: &HighwaySign, o: Vec3) {
    let steel = out.entry(STEEL).or_default();
    let (at, rot) = (sign.at - o, turn(sign.facing));
    let middle = panel_middle(sign, o);
    let size = Vec3::new(0.14, PANEL_M[1] - 0.01, PANEL_M[0] - 0.01);
    steel.cuboid(middle, size, rot);
    // The reader's right is the sign's -z.
    let ends = [-1.0, 1.0].map(|side| side * PANEL_M[0] * 0.5);
    let lean = (rot.inverse() * (middle - at)).z;
    let end = |k: usize| match sign.legs[k] {
        Some([out, _]) => out * [-1.0, 1.0][k],
        None => lean + ends[k],
    };
    let (right, left) = (end(0), end(1));
    let beam_up = PANEL_FOOT_M + PANEL_M[1] * 0.5;
    for up in [-0.55, 0.55] {
        let centre = at + rot * Vec3::new(-0.32, beam_up + up, (left + right) * 0.5);
        steel.cuboid(centre, Vec3::new(0.18, 0.18, left - right), rot);
    }
    for (k, leg) in sign.legs.iter().enumerate() {
        let Some([_, below]) = leg else { continue };
        let top = beam_up + 0.75;
        let centre = at + rot * Vec3::new(-0.32, (top - below) * 0.5, end(k));
        steel.cuboid(centre, Vec3::new(0.34, top + below, 0.34), rot);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::street_detail::{model, yaw};
    use bevy_mesh::VertexAttributeValues;

    fn floats<const N: usize>(mesh: &Mesh, id: bevy_mesh::MeshVertexAttribute) -> Vec<[f32; N]> {
        match mesh.attribute(id) {
            Some(VertexAttributeValues::Float32x3(v)) => {
                v.iter().map(|p| std::array::from_fn(|k| p[k])).collect()
            }
            Some(VertexAttributeValues::Float32x2(v)) => {
                v.iter().map(|p| std::array::from_fn(|k| p[k])).collect()
            }
            other => panic!("{other:?}"),
        }
    }

    fn plate(facing: DVec2, finger: bool) -> Plate {
        Plate {
            facing: yaw(facing),
            up: 2.8,
            cell: 9,
            paint: StreetPaint::Green,
            finger,
        }
    }

    fn sign(stand: Stand, plates: Vec<Plate>) -> Piece {
        Piece::StreetSign(StreetSign {
            at: Vec3::ZERO,
            stand,
            plates,
            voice: StreetVoice::German,
        })
    }

    /// Every triangle's corners turn the way its normal says, so none is seen from behind.
    fn assert_faces_out(mesh: &Mesh) {
        let p = floats::<3>(mesh, Mesh::ATTRIBUTE_POSITION);
        let n = floats::<3>(mesh, Mesh::ATTRIBUTE_NORMAL);
        let at = |i: usize| Vec3::from(p[i]);
        let indices: Vec<usize> = mesh.indices().expect("indices").iter().collect();
        for t in indices.chunks(3) {
            let turned = (at(t[1]) - at(t[0])).cross(at(t[2]) - at(t[0]));
            assert!(turned.dot(Vec3::from(n[t[0]])) > 0.0);
        }
    }

    #[test]
    fn a_plate_reads_from_left_to_right() {
        // Facing south (+z): its reader looks north, with the west (-x) on the left.
        let faces = sign_faces(
            &[sign(Stand::Wall, vec![plate(DVec2::Y, false)])],
            DVec2::ZERO,
        );
        assert_eq!(faces.len(), 1);
        let mesh = &faces[0].1;
        assert_faces_out(mesh);
        let p = floats::<3>(mesh, Mesh::ATTRIBUTE_POSITION);
        let uv = floats::<2>(mesh, Mesh::ATTRIBUTE_UV_0);
        assert_eq!(p.len(), 4, "a wall's plate has one face");
        for (p, uv) in p.iter().zip(&uv) {
            assert_eq!(p[0] > 0.0, uv[0] > 0.2, "{p:?} {uv:?}");
            assert_eq!(p[1] > 2.8, uv[1] < 0.3, "{p:?} {uv:?}");
        }
    }

    #[test]
    fn a_posts_plates_read_from_both_sides_and_a_finger_points_down_the_street() {
        // The finger on the front points right: east for a reader looking north.
        let faces = sign_faces(
            &[sign(Stand::Post, vec![plate(DVec2::Y, true)])],
            DVec2::ZERO,
        );
        let mesh = &faces[0].1;
        assert_faces_out(mesh);
        let p = floats::<3>(mesh, Mesh::ATTRIBUTE_POSITION);
        assert_eq!(p.len(), 2 * (4 + 3));
        let reach = |side: f32| p.iter().map(|p| p[0] * side).fold(0.0, f32::max);
        assert!((reach(1.0) - (POST_M + PLATE_M[0] + POINT_M)).abs() < 1e-4);
        assert!(reach(-1.0) < 1e-4, "it starts at the post");
    }

    #[test]
    fn a_post_ends_under_the_names_and_crosses_none() {
        let name = |up: f32| Plate {
            up,
            ..plate(DVec2::Y, false)
        };
        let finger = Plate {
            up: 2.1,
            ..plate(DVec2::Y, true)
        };
        assert!((post_top(&[name(3.0), name(2.6), finger]) - 2.38).abs() < 1e-4);
        assert!(post_top(&[finger]) > 2.1 + PLATE_M[1] * 0.5);
        assert_eq!(post_top(&[]), 0.0);
    }

    #[test]
    fn signs_group_by_voice_and_paint() {
        let two = vec![
            plate(DVec2::Y, false),
            Plate {
                paint: StreetPaint::Blue,
                ..plate(DVec2::X, false)
            },
        ];
        let pieces = [
            sign(Stand::Board, two.clone()),
            sign(Stand::Board, two),
            Piece::Flag { at: Vec3::ZERO },
        ];
        assert_eq!(sign_faces(&pieces, DVec2::ZERO).len(), 2);
    }

    #[test]
    fn a_highway_sign_hangs_over_the_road_on_its_legs() {
        let highway = |legs| {
            Piece::HighwaySign(HighwaySign {
                at: Vec3::ZERO,
                facing: yaw(-DVec2::X),
                legs,
                cell: 3,
                voice: StreetVoice::German,
                paint: HighwayPaint::Blue,
            })
        };
        let leg = Some([6.9, 0.3]);
        for legs in [[leg, leg], [leg, None], [None, leg]] {
            let piece = highway(legs);
            let faces = sign_faces(std::slice::from_ref(&piece), DVec2::ZERO);
            assert_faces_out(&faces[0].1);
            let letters = floats::<3>(&faces[0].1, Mesh::ATTRIBUTE_POSITION);
            assert!(letters.iter().all(|p| p[1] > 5.5 && p[2].abs() < 7.0));
            let built = model(&[piece], DVec2::ZERO);
            let points = built[&STEEL].positions();
            // The traffic to the east has its right to the south (+z), where the first leg is.
            let foot = |side: f32| points.iter().any(|p| p.y < 0.0 && p.z * side > 6.0);
            assert_eq!(
                [foot(1.0), foot(-1.0)],
                legs.map(|l| l.is_some()),
                "{legs:?}"
            );
        }
    }
}

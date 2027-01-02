//! Meshes for a beach volleyball court: solid poles, guy lines, net tapes, striped antennas and
//! sloped boundary tape; the alpha-masked net sheet; and the bright three-panel volleyball.

use std::f32::consts::{PI, TAU};

use bevy_asset::RenderAssetUsages;
use bevy_math::{Quat, Vec2, Vec3};
use bevy_mesh::{Mesh, PrimitiveTopology};
use timefly_geom::{Builder, painted_mesh, taper, vertex_colour};
use timefly_people::{Layers, Rgb, Surface};

use super::{
    BALL_M, HALF_LONG_M, HALF_WIDE_M, NET_BOTTOM_M, NET_HALF_WIDE_M, NET_TOP_M, POLE_Z_M, sand_y,
};

/// How many metres of net one repeat of the netting texture covers (for 8×8 cells ≈ 10 cm each).
const NET_TILE_M: f32 = 0.8;

const WHITE: Rgb = [242, 240, 234];
const YELLOW: Rgb = [246, 206, 52];
const BLUE: Rgb = [42, 114, 198];
const RED: Rgb = [214, 56, 50];
const POLE: Rgb = [210, 206, 194];
const CAP: Rgb = [46, 48, 54];
const LINE_BLUE: Rgb = [36, 98, 184];
const ROPE: Rgb = [188, 174, 146];

/// The solid court geometry (poles, net tapes, antennas, guy lines, boundary tape), draped onto
/// `slope` while keeping the poles vertical.
pub fn court_solid_mesh(slope: Vec2) -> Mesh {
    let mut parts: Vec<(Builder, Rgb)> = Vec::new();
    let mut poles = Builder::default();
    let mut caps = Builder::default();
    let mut ropes = Builder::default();
    for side in [-1.0_f32, 1.0] {
        let z = side * POLE_Z_M;
        let base_y = sand_y(slope, 0.0, z);
        taper(
            &mut poles,
            Vec3::new(0.0, base_y - 0.5, z),
            Vec3::new(0.0, NET_TOP_M + 0.2, z),
            0.045,
            0.04,
        );
        caps.cuboid(
            Vec3::new(0.0, NET_TOP_M + 0.21, z),
            Vec3::new(0.09, 0.04, 0.09),
            Quat::IDENTITY,
        );
        for gx in [-1.1_f32, 1.1] {
            let gz = side * 5.45;
            let anchor_y = sand_y(slope, gx, gz) - 0.15;
            ropes.prism(
                Vec3::new(0.0, NET_TOP_M + 0.1, z),
                Vec3::new(gx, anchor_y, gz),
                0.008,
            );
        }
    }
    parts.push((poles, POLE));
    parts.push((caps, CAP));
    parts.push((ropes, ROPE));

    // Top, bottom and side tapes around the net.
    let mut tape = Builder::default();
    let net_w = 2.0 * NET_HALF_WIDE_M;
    tape.cuboid(
        Vec3::new(0.0, NET_TOP_M, 0.0),
        Vec3::new(0.025, 0.08, net_w + 0.06),
        Quat::IDENTITY,
    );
    tape.cuboid(
        Vec3::new(0.0, NET_BOTTOM_M, 0.0),
        Vec3::new(0.025, 0.07, net_w + 0.06),
        Quat::IDENTITY,
    );
    let side_h = NET_TOP_M - NET_BOTTOM_M;
    let mid_y = 0.5 * (NET_TOP_M + NET_BOTTOM_M);
    for side in [-1.0_f32, 1.0] {
        tape.cuboid(
            Vec3::new(0.0, mid_y, side * NET_HALF_WIDE_M),
            Vec3::new(0.025, side_h, 0.06),
            Quat::IDENTITY,
        );
    }
    parts.push((tape, WHITE));

    // Red-and-white striped antennas above the sidelines.
    let mut ant_red = Builder::default();
    let mut ant_white = Builder::default();
    let ant_top = NET_TOP_M + 0.8;
    let segs = 9;
    for side in [-1.0_f32, 1.0] {
        let z = side * HALF_WIDE_M;
        for i in 0..segs {
            let y0 = NET_BOTTOM_M + (ant_top - NET_BOTTOM_M) * i as f32 / segs as f32;
            let y1 = NET_BOTTOM_M + (ant_top - NET_BOTTOM_M) * (i + 1) as f32 / segs as f32;
            let target = if i % 2 == 0 {
                &mut ant_red
            } else {
                &mut ant_white
            };
            target.prism(Vec3::new(0.0, y0, z), Vec3::new(0.0, y1, z), 0.012);
        }
    }
    parts.push((ant_red, RED));
    parts.push((ant_white, WHITE));

    // Boundary tape lying along the sloping sand.
    let mut lines = Builder::default();
    let add_line = |b: &mut Builder, a: Vec2, c: Vec2| {
        let mid = 0.5 * (a + c);
        let dir = c - a;
        let len = dir.length();
        let ay = sand_y(slope, a.x, a.y) + 0.015;
        let cy = sand_y(slope, c.x, c.y) + 0.015;
        let p0 = Vec3::new(a.x, ay, a.y);
        let p1 = Vec3::new(c.x, cy, c.y);
        let x = (p1 - p0).normalize_or(Vec3::X);
        let z = Vec3::new(-dir.y / len, 0.0, dir.x / len);
        let y = z.cross(x).normalize_or(Vec3::Y);
        let rot = Quat::from_mat3(&bevy_math::Mat3::from_cols(x, y, x.cross(y)));
        b.cuboid(
            Vec3::new(mid.x, 0.5 * (ay + cy), mid.y),
            Vec3::new(len + 0.06, 0.018, 0.06),
            rot,
        );
    };
    let (hl, hw) = (HALF_LONG_M, HALF_WIDE_M);
    add_line(&mut lines, Vec2::new(-hl, -hw), Vec2::new(hl, -hw));
    add_line(&mut lines, Vec2::new(-hl, hw), Vec2::new(hl, hw));
    add_line(&mut lines, Vec2::new(-hl, -hw), Vec2::new(-hl, hw));
    add_line(&mut lines, Vec2::new(hl, -hw), Vec2::new(hl, hw));
    parts.push((lines, LINE_BLUE));

    let (mut positions, mut normals, mut colours) = (vec![], vec![], vec![]);
    for (shape, colour) in parts {
        let c = vertex_colour(colour);
        for corners in shape.faces() {
            let [a, b, d] = corners;
            let normal = (b - a).cross(d - a).normalize_or(Vec3::Y);
            for p in corners {
                positions.push(p.to_array());
                normals.push(normal.to_array());
                colours.push(c);
            }
        }
    }
    painted_mesh(positions, normals, colours)
}

/// The UV-mapped alpha-masked netting sheet stretched between the tapes.
pub fn court_net_mesh() -> Mesh {
    let w = 2.0 * NET_HALF_WIDE_M;
    let h = NET_TOP_M - NET_BOTTOM_M;
    let corners = [
        Vec3::new(0.0, NET_BOTTOM_M, -NET_HALF_WIDE_M),
        Vec3::new(0.0, NET_BOTTOM_M, NET_HALF_WIDE_M),
        Vec3::new(0.0, NET_TOP_M, NET_HALF_WIDE_M),
        Vec3::new(0.0, NET_TOP_M, -NET_HALF_WIDE_M),
    ];
    let u = w / NET_TILE_M;
    let v = h / NET_TILE_M;
    let uvs = [
        Vec2::new(0.0, 0.0),
        Vec2::new(u, 0.0),
        Vec2::new(u, v),
        Vec2::new(0.0, v),
    ];
    let mut positions = Vec::with_capacity(6);
    let mut normals = Vec::with_capacity(6);
    let mut uv0 = Vec::with_capacity(6);
    for k in [0, 1, 2, 0, 2, 3] {
        positions.push(corners[k].to_array());
        normals.push([1.0, 0.0, 0.0]);
        uv0.push(uvs[k].to_array());
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv0)
}

/// A bright three-panel beach volleyball, centred at the origin.
pub fn volleyball_mesh() -> Mesh {
    let mut l = Layers::default();
    let palette = [WHITE, YELLOW, BLUE];
    let lat_steps = 8;
    let lon_steps = 12;
    let point = |i: usize, j: usize| {
        let theta = PI * i as f32 / lat_steps as f32;
        let phi = TAU * j as f32 / lon_steps as f32;
        let (st, ct) = theta.sin_cos();
        let (sp, cp) = phi.sin_cos();
        Vec3::new(st * cp, ct, st * sp) * BALL_M
    };
    for i in 0..lat_steps {
        for j in 0..lon_steps {
            let p00 = point(i, j);
            let p01 = point(i, j + 1);
            let p10 = point(i + 1, j);
            let p11 = point(i + 1, j + 1);
            let mid = (p00 + p01 + p10 + p11) * 0.25;
            // Three broad curved bands wrapped around the ball.
            let sector = ((mid.z.atan2(mid.x) + mid.y * 5.0) / (TAU / 3.0))
                .floor()
                .rem_euclid(3.0) as usize;
            let b = l.on(Surface::Plain, palette[sector]);
            b.add(&[p00, p01, p11, p10], &[[0, 2, 1], [0, 3, 2]]);
        }
    }
    l.mesh()
}

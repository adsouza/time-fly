//! The things on the bottom of a city's canals ([`Thing`]): their models, lying as they fell,
//! half in the silt and with more of it on whatever looks up.

use std::f32::consts::{PI, TAU};

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use timefly_core::landmarks::channels::{Lost, Thing};
use timefly_geom::{Builder, taper};

use super::submerged::{SubmergedMaterial, submerged_material};

/// The colours each thing comes in.
const SHADES: usize = 3;
/// Linear colour of the silt that has settled on them, and how much of an upward face it hides.
const SETTLED: Vec3 = Vec3::new(0.105, 0.095, 0.060);
const SETTLED_MOST: f32 = 0.6;
/// How far (radians) a thing has tipped from the way it usually lies.
const TIP: f32 = 0.22;

/// The things' meshes and the material they share, made when the first is seen.
pub(super) struct FindAssets {
    meshes: Vec<[Handle<Mesh>; SHADES]>,
    material: Handle<SubmergedMaterial>,
}

impl FindAssets {
    pub fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<SubmergedMaterial>) -> FindAssets {
        FindAssets {
            meshes: Thing::ALL
                .iter()
                .map(|&thing| std::array::from_fn(|shade| meshes.add(mesh(thing, shade))))
                .collect(),
            material: materials.add(submerged_material(0.8)),
        }
    }

    /// `lost` lying at `at` on the bed.
    pub fn lying(&self, lost: &Lost, at: Vec3) -> impl Bundle {
        let shade = ((lost.shade * SHADES as f32) as usize).min(SHADES - 1);
        (
            Name::new(format!("Lost{:?}", lost.thing)),
            Mesh3d(self.meshes[lost.thing as usize][shade].clone()),
            MeshMaterial3d(self.material.clone()),
            Transform::from_translation(at).with_rotation(
                Quat::from_rotation_y(lost.turn) * Quat::from_rotation_x(lost.tip * TIP),
            ),
        )
    }
}

/// A part in one colour.
type Layer = (Builder, [u8; 3]);

/// The model of `thing` in one of its colours, lying on the bed (y = 0).
fn mesh(thing: Thing, shade: usize) -> Mesh {
    let (layers, lay, up_m) = match thing {
        Thing::Amphora => (amphora(shade), Quat::from_rotation_z(1.45), 0.06),
        Thing::Bicycle => (bicycle(shade), Quat::from_rotation_x(0.85), 0.18),
        Thing::Bottle => (bottle(shade), Quat::from_rotation_z(1.5), 0.02),
        Thing::Bowl => (bowl(shade), Quat::from_rotation_z(0.10), 0.03),
        Thing::Bricks => (bricks(shade), Quat::IDENTITY, 0.0),
        Thing::Capital => (capital(shade), Quat::from_rotation_z(1.2), 0.08),
        Thing::Jar => (jar(shade), Quat::from_rotation_z(1.25), 0.05),
        Thing::Plank => (plank(shade), Quat::from_rotation_z(0.05), 0.02),
        Thing::Slab => (slab(shade), Quat::from_rotation_z(0.09), 0.05),
        Thing::Trolley => (trolley(shade), Quat::from_rotation_x(1.38), 0.12),
        Thing::Tyre => (tyre(), Quat::from_rotation_z(0.18), 0.03),
        // Its stock lies flat, so that one of its arms digs in and the other stands up.
        Thing::Anchor => (anchor(shade), Quat::from_rotation_z(1.50), 0.06),
        Thing::Cone => (cone(), Quat::from_rotation_z(1.25), 0.12),
        Thing::Safe => (safe(shade), Quat::from_rotation_z(0.16), 0.18),
    };
    painted(layers, lay, up_m)
}

/// The layers turned by `lay` about their middle, `up_m` over the bed, coloured in their vertices
/// with the silt that lies on them.
fn painted(layers: Vec<Layer>, lay: Quat, up_m: f32) -> Mesh {
    let points = || layers.iter().flat_map(|(b, _)| b.positions());
    let (lo, hi) = points().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(lo, hi), &p| {
        (lo.min(p), hi.max(p))
    });
    let middle = (lo + hi) / 2.0;
    let place = |p: Vec3| lay * (p - middle) + Vec3::Y * up_m;
    let mut parts = layers.iter().map(|(b, [r, g, blue])| {
        let mut laid = Builder::default();
        laid.append_with(b, place);
        let mut mesh = laid.smooth_mesh();
        let own = Color::srgb_u8(*r, *g, *blue).to_linear().to_vec3();
        let colours: Vec<[f32; 4]> = match mesh.attribute(Mesh::ATTRIBUTE_NORMAL) {
            Some(VertexAttributeValues::Float32x3(normals)) => normals
                .iter()
                .map(|n| {
                    let settled = SETTLED_MOST * n[1].clamp(0.0, 1.0).powi(2);
                    own.lerp(SETTLED, settled).extend(1.0).to_array()
                })
                .collect(),
            _ => Vec::new(),
        };
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
        mesh.remove_attribute(Mesh::ATTRIBUTE_UV_0);
        mesh.remove_attribute(Mesh::ATTRIBUTE_UV_1);
        mesh
    });
    let mut whole = parts.next().expect("a thing has a part");
    for part in parts {
        whole.merge(&part).expect("the parts share attributes");
    }
    whole
}

/// A shape turned on the wheel: `profile` gives its radius and height from the foot up the
/// outside, over the lip and down the inside.
fn turned(profile: &[[f32; 2]], sides: usize) -> Builder {
    let mut b = Builder::default();
    let rows = profile.len() - 1;
    b.sheet(rows, sides, |around, along| {
        let [r, y] = profile[(along * rows as f32).round() as usize];
        let (s, c) = (TAU * around).sin_cos();
        Vec3::new(r * c, y, -r * s)
    });
    b
}

/// A ring of round bar about the z axis.
fn ring(b: &mut Builder, centre: Vec3, radius: f32, bar: f32, sides: usize) {
    let at = |k: usize| {
        let (s, c) = (TAU * k as f32 / sides as f32).sin_cos();
        centre + Vec3::new(radius * c, radius * s, 0.0)
    };
    for k in 0..sides {
        b.prism(at(k), at(k + 1), bar);
    }
}

fn amphora(shade: usize) -> Vec<Layer> {
    let mut clay = turned(
        &[
            [0.015, 0.0],
            [0.05, 0.08],
            [0.13, 0.24],
            [0.165, 0.42],
            [0.15, 0.56],
            [0.07, 0.66],
            [0.05, 0.72],
            [0.05, 0.80],
            [0.068, 0.83],
            [0.045, 0.83],
            [0.036, 0.76],
            [0.0, 0.70],
        ],
        14,
    );
    for side in [-1.0, 1.0] {
        let x = |r: f32| Vec3::X * side * r;
        clay.prism(x(0.05) + Vec3::Y * 0.77, x(0.12) + Vec3::Y * 0.75, 0.016);
        clay.prism(x(0.12) + Vec3::Y * 0.75, x(0.12) + Vec3::Y * 0.60, 0.016);
    }
    vec![(clay, [[156, 104, 74], [176, 134, 98], [128, 84, 62]][shade])]
}

fn jar(shade: usize) -> Vec<Layer> {
    let clay = turned(
        &[
            [0.0, 0.0],
            [0.08, 0.0],
            [0.13, 0.08],
            [0.15, 0.18],
            [0.12, 0.28],
            [0.08, 0.32],
            [0.095, 0.35],
            [0.075, 0.35],
            [0.065, 0.31],
            [0.10, 0.24],
            [0.0, 0.14],
        ],
        14,
    );
    vec![(clay, [[134, 82, 56], [116, 104, 84], [92, 74, 58]][shade])]
}

fn bowl(shade: usize) -> Vec<Layer> {
    let part = |profile: &[[f32; 2]]| turned(profile, 20);
    let outside = part(&[
        [0.0, 0.0],
        [0.050, 0.0],
        [0.052, 0.014],
        [0.085, 0.030],
        [0.112, 0.056],
        [0.122, 0.074],
    ]);
    // The painted band under the lip, and the glaze inside.
    let band = part(&[[0.122, 0.074], [0.132, 0.098], [0.126, 0.100]]);
    let inside = part(&[[0.126, 0.100], [0.106, 0.058], [0.075, 0.032], [0.0, 0.022]]);
    let [clay, line, glaze] = [
        [[196, 200, 194], [34, 62, 128], [206, 210, 204]],
        [[150, 98, 62], [84, 48, 30], [186, 158, 112]],
        [[118, 142, 124], [70, 96, 84], [146, 170, 150]],
    ][shade];
    vec![(outside, clay), (band, line), (inside, glaze)]
}

fn bottle(shade: usize) -> Vec<Layer> {
    let glass = turned(
        &[
            [0.0, 0.0],
            [0.042, 0.0],
            [0.045, 0.02],
            [0.045, 0.16],
            [0.036, 0.19],
            [0.016, 0.22],
            [0.014, 0.28],
            [0.018, 0.285],
            [0.018, 0.30],
            [0.010, 0.30],
            [0.0, 0.26],
        ],
        10,
    );
    vec![(glass, [[42, 66, 44], [84, 66, 36], [98, 122, 112]][shade])]
}

fn bricks(shade: usize) -> Vec<Layer> {
    let mut b = Builder::default();
    for (k, [x, z, y]) in [
        [-0.10, 0.02, 0.0],
        [0.11, -0.06, 0.01],
        [0.02, 0.14, 0.0],
        [0.0, 0.0, 0.07],
        [-0.04, -0.15, 0.0],
    ]
    .into_iter()
    .enumerate()
    {
        let k = k as f32;
        let turn = Quat::from_euler(EulerRot::YXZ, 1.9 * k + 0.4, 0.12 * (k - 2.0), 0.08 * k);
        let whole = if k as usize == 2 { 0.12 } else { 0.21 };
        b.cuboid(Vec3::new(x, y, z), Vec3::new(whole, 0.055, 0.10), turn);
    }
    vec![(b, [[132, 72, 52], [150, 98, 68], [104, 66, 54]][shade])]
}

fn capital(shade: usize) -> Vec<Layer> {
    let mut stone = turned(
        &[
            [0.0, 0.0],
            [0.15, 0.0],
            [0.17, 0.02],
            [0.15, 0.05],
            [0.16, 0.20],
            [0.23, 0.33],
            [0.0, 0.33],
        ],
        16,
    );
    stone.cuboid(Vec3::Y * 0.36, Vec3::new(0.46, 0.07, 0.46), Quat::IDENTITY);
    // Two rows of leaves curling away from the bell.
    for k in 0..16 {
        let row = (k % 2) as f32;
        let way = Quat::from_rotation_y(TAU * k as f32 / 16.0);
        let foot = way * Vec3::new(0.155, 0.05, 0.0);
        let bend = way * Vec3::new(0.185 + 0.02 * row, 0.17 + 0.09 * row, 0.0);
        let tip = way * Vec3::new(0.235 + 0.02 * row, 0.16 + 0.10 * row, 0.0);
        taper(&mut stone, foot, bend, 0.030, 0.034);
        taper(&mut stone, bend, tip, 0.034, 0.012);
    }
    vec![(
        stone,
        [[192, 186, 172], [176, 172, 162], [202, 190, 168]][shade],
    )]
}

fn plank(shade: usize) -> Vec<Layer> {
    let mut wood = Builder::default();
    wood.cuboid(Vec3::ZERO, Vec3::new(1.75, 0.045, 0.19), Quat::IDENTITY);
    wood.cuboid(
        Vec3::new(0.35, 0.05, 0.05),
        Vec3::new(0.09, 0.07, 0.42),
        Quat::from_rotation_y(0.2),
    );
    let mut nails = Builder::default();
    for x in [-0.8, -0.72, 0.31, 0.38, 0.79] {
        nails.prism(Vec3::new(x, 0.0, 0.05), Vec3::new(x, 0.05, 0.05), 0.008);
    }
    let wood_colour = [[74, 58, 42], [92, 76, 56], [58, 48, 40]][shade];
    vec![(wood, wood_colour), (nails, [104, 60, 36])]
}

fn slab(shade: usize) -> Vec<Layer> {
    let mut stone = Builder::default();
    stone.cuboid(Vec3::ZERO, Vec3::new(1.10, 0.17, 0.42), Quat::IDENTITY);
    stone.cuboid(
        Vec3::new(0.12, -0.05, 0.30),
        Vec3::new(0.42, 0.14, 0.26),
        Quat::from_euler(EulerRot::YXZ, 0.7, 0.15, 0.1),
    );
    vec![(
        stone,
        [[132, 132, 126], [150, 146, 136], [116, 118, 116]][shade],
    )]
}

fn tyre() -> Vec<Layer> {
    let mut b = Builder::default();
    b.sheet(8, 24, |around, across| {
        let (s, c) = (TAU * around).sin_cos();
        let (up, out) = (TAU * across).sin_cos();
        let r = 0.255 + 0.075 * out;
        Vec3::new(r * c, 0.085 * up, -r * s)
    });
    vec![(b, [34, 34, 34])]
}

fn bicycle(shade: usize) -> Vec<Layer> {
    let at = |x: f32, y: f32| Vec3::new(x, y, 0.0);
    let (rear, front) = (at(-0.53, 0.34), at(0.55, 0.34));
    let (crank, seat, head) = (at(-0.08, 0.29), at(-0.24, 0.80), at(0.33, 0.78));
    let mut frame = Builder::default();
    for (a, b) in [
        (rear, crank),
        (rear, seat),
        (crank, seat),
        (crank, head),
        (seat - Vec3::Y * 0.06, head),
        (head, front),
        (head, at(0.30, 0.98)),
    ] {
        frame.prism(a, b, 0.016);
    }
    let mut worn = Builder::default();
    for side in [-1.0, 1.0] {
        let grip = Vec3::new(0.18, 1.02, 0.27 * side);
        worn.prism(at(0.30, 0.98), Vec3::new(0.32, 1.02, 0.2 * side), 0.012);
        worn.prism(Vec3::new(0.32, 1.02, 0.2 * side), grip, 0.014);
        let pedal = crank + Vec3::new(0.12 * side, -0.12 * side, 0.09 * side);
        worn.prism(crank + Vec3::Z * 0.05 * side, pedal, 0.010);
        worn.cuboid(pedal, Vec3::new(0.09, 0.02, 0.08), Quat::IDENTITY);
    }
    worn.prism(seat, at(-0.27, 0.90), 0.014);
    for wheel in [rear, front] {
        for k in 0..7 {
            let (s, c) = (PI * k as f32 / 7.0 + 0.2).sin_cos();
            let out = Vec3::new(c, s, 0.0) * 0.32;
            worn.prism(wheel - out, wheel + out, 0.005);
        }
    }
    let mut black = Builder::default();
    ring(&mut black, rear, 0.335, 0.026, 24);
    ring(&mut black, front, 0.335, 0.026, 24);
    ring(&mut black, crank + Vec3::Z * 0.03, 0.09, 0.009, 10);
    taper(&mut black, at(-0.38, 0.92), at(-0.12, 0.93), 0.075, 0.025);
    let paint = [[54, 58, 62], [44, 84, 70], [120, 48, 40]][shade];
    vec![(frame, paint), (worn, [118, 82, 56]), (black, [30, 30, 30])]
}

fn trolley(shade: usize) -> Vec<Layer> {
    // The basket's floor and rim, narrower toward the front.
    let floor = |x: f32, z: f32| Vec3::new(0.38 * x, 0.52, (0.20 - 0.04 * x) * z);
    let rim = |x: f32, z: f32| Vec3::new(0.46 * x, 0.95 - 0.05 * x, (0.27 - 0.05 * x) * z);
    let mut wire = Builder::default();
    const WIRE: f32 = 0.0055;
    for k in 0..=8 {
        let x = k as f32 / 4.0 - 1.0;
        for z in [-1.0, 1.0] {
            wire.prism(floor(x, z), rim(x, z), WIRE);
        }
        wire.prism(floor(x, -1.0), floor(x, 1.0), WIRE);
        let z = x;
        for end in [-1.0, 1.0] {
            wire.prism(floor(end, z), rim(end, z), WIRE);
        }
    }
    for level in [0.0, 0.33, 0.66] {
        let at = |x: f32, z: f32| floor(x, z).lerp(rim(x, z), level);
        for z in [-1.0, 1.0] {
            wire.prism(at(-1.0, z), at(1.0, z), WIRE);
            wire.prism(at(z, -1.0), at(z, 1.0), WIRE);
        }
    }
    let mut bars = Builder::default();
    let mut black = Builder::default();
    for z in [-1.0, 1.0] {
        bars.prism(rim(-1.0, z), rim(1.0, z), 0.012);
        bars.prism(rim(z, -1.0), rim(z, 1.0), 0.012);
        bars.prism(rim(-1.0, z), Vec3::new(-0.42, 0.14, 0.24 * z), 0.013);
        bars.prism(
            Vec3::new(-0.42, 0.14, 0.24 * z),
            Vec3::new(0.40, 0.14, 0.17 * z),
            0.013,
        );
        for x in [-0.42, 0.40] {
            let hub = Vec3::new(x, 0.06, 0.2 * z);
            black.prism(hub - Vec3::Z * 0.016, hub + Vec3::Z * 0.016, 0.06);
        }
    }
    let grip = [[150, 40, 36], [36, 66, 120], [40, 96, 60]][shade];
    let mut handle = Builder::default();
    handle.prism(
        Vec3::new(-0.56, 1.02, -0.27),
        Vec3::new(-0.56, 1.02, 0.27),
        0.018,
    );
    for z in [-1.0, 1.0] {
        bars.prism(rim(-1.0, z), Vec3::new(-0.56, 1.02, 0.25 * z), 0.012);
    }
    vec![
        (wire, [122, 112, 100]),
        (bars, [124, 104, 86]),
        (handle, grip),
        (black, [34, 34, 34]),
    ]
}

fn anchor(shade: usize) -> Vec<Layer> {
    let mut iron = Builder::default();
    let crown = Vec3::NEG_Y * 0.55;
    taper(&mut iron, crown, Vec3::Y * 0.48, 0.038, 0.026);
    ring(&mut iron, Vec3::Y * 0.56, 0.075, 0.012, 12);
    for side in [-1.0, 1.0] {
        let bend = Vec3::new(0.24 * side, -0.47, 0.0);
        let bill = Vec3::new(0.40 * side, -0.25, 0.0);
        taper(&mut iron, crown, bend, 0.038, 0.032);
        taper(&mut iron, bend, bill, 0.032, 0.012);
        // The fluke, a palm across the arm.
        iron.cuboid(
            bend.lerp(bill, 0.6) + Vec3::Y * 0.02,
            Vec3::new(0.19, 0.02, 0.16),
            Quat::from_rotation_z(side * 0.94),
        );
    }
    let mut stock = Builder::default();
    for side in [-1.0, 1.0] {
        let end = Vec3::new(0.0, 0.42, 0.48 * side);
        taper(&mut stock, Vec3::Y * 0.42, end, 0.055, 0.032);
    }
    let wood = [[78, 62, 46], [92, 74, 54], [60, 50, 42]][shade];
    vec![(iron, [92, 62, 46]), (stock, wood)]
}

fn cone() -> Vec<Layer> {
    // Its radius at the height `y`.
    let wide = |y: f32| 0.135 - 0.155 * y;
    let band = |from: f32, to: f32| turned(&[[wide(from), from], [wide(to), to]], 16);
    let mut orange = band(0.03, 0.24);
    for (from, to) in [(0.36, 0.48), (0.58, 0.70)] {
        orange.append_with(&band(from, to), |p| p);
    }
    let mut white = band(0.24, 0.36);
    white.append_with(&band(0.48, 0.58), |p| p);
    let mut foot = Builder::default();
    foot.cuboid(Vec3::Y * 0.015, Vec3::new(0.38, 0.03, 0.38), Quat::IDENTITY);
    vec![
        (orange, [206, 84, 34]),
        (white, [196, 194, 184]),
        (foot, [40, 38, 38]),
    ]
}

fn safe(shade: usize) -> Vec<Layer> {
    let (w, h, d) = (0.44, 0.50, 0.40);
    let wall = 0.045;
    let mut steel = Builder::default();
    let flat = Quat::IDENTITY;
    for side in [-1.0, 1.0] {
        let x = Vec3::X * side * (w - wall) / 2.0;
        steel.cuboid(x, Vec3::new(wall, h, d), flat);
        let y = Vec3::Y * side * (h - wall) / 2.0;
        steel.cuboid(y, Vec3::new(w, wall, d), flat);
    }
    // The door hangs open from its left edge.
    let hinge = Vec3::new(-w / 2.0, 0.0, d / 2.0);
    let swing = Quat::from_rotation_y(-1.9);
    let on_door = |p: Vec3| hinge + swing * p;
    let leaf = Vec3::new(w, h, wall);
    steel.cuboid(on_door(Vec3::new(w / 2.0, 0.0, 0.0)), leaf, swing);
    let mut dark = Builder::default();
    let back = Vec3::NEG_Z * (d - wall) / 2.0;
    dark.cuboid(back, Vec3::new(w, h, wall), flat);
    dark.cuboid(Vec3::ZERO, Vec3::new(w - 2.0 * wall, 0.015, d - 0.06), flat);
    let mut brass = Builder::default();
    let front = |x: f32, y: f32, out: f32| on_door(Vec3::new(x, y, out));
    brass.prism(front(0.26, 0.05, 0.02), front(0.26, 0.05, 0.05), 0.045);
    brass.prism(front(0.34, -0.12, 0.05), front(0.34, 0.0, 0.05), 0.012);
    let paint = [[62, 74, 66], [84, 86, 88], [70, 56, 48]][shade];
    vec![
        (steel, paint),
        (dark, [30, 30, 30]),
        (brass, [150, 122, 66]),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(mesh: &Mesh) -> Vec<Vec3> {
        let p = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        let p = p.as_float3().unwrap();
        p.iter().map(|p| Vec3::from_array(*p)).collect()
    }

    #[test]
    fn everything_lies_on_the_bed_within_the_room_it_is_given() {
        for (k, thing) in Thing::ALL.into_iter().enumerate() {
            // The meshes are found by the thing's own number.
            assert_eq!(thing as usize, k);
            for shade in 0..SHADES {
                let points = points(&mesh(thing, shade));
                let reach = points.iter().map(|p| p.xz().length()).fold(0.0, f32::max);
                assert!(
                    f64::from(reach) <= thing.reach_m() + 0.05,
                    "{thing:?} reaches {reach} m"
                );
                let top = points.iter().map(|p| p.y).fold(f32::MIN, f32::max);
                let low = points.iter().map(|p| p.y).fold(f32::MAX, f32::min);
                assert!(top > 0.03, "{thing:?} has sunk out of sight: {top}");
                assert!(low < 0.02, "{thing:?} hangs {low} m over the bed");
                assert!(top < 0.75, "{thing:?} stands {top} m tall");
                assert!(points.len() < 12_000, "{thing:?}: {}", points.len());
            }
        }
    }

    #[test]
    fn what_is_turned_on_the_wheel_looks_outward() {
        let pot = turned(&[[0.1, 0.0], [0.1, 0.2]], 12);
        for [a, b, c] in pot.faces() {
            assert!((b - a).cross(c - a).dot(a.with_y(0.0) + b.with_y(0.0)) > 0.0);
        }
    }

    #[test]
    fn silt_lies_on_what_looks_up() {
        let mesh = mesh(Thing::Slab, 0);
        let Some(VertexAttributeValues::Float32x4(colours)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("no colours");
        };
        let normals = mesh.attribute(Mesh::ATTRIBUTE_NORMAL).unwrap();
        let normals = normals.as_float3().unwrap();
        let mean = |up: bool| {
            let of: Vec<f32> = normals
                .iter()
                .zip(colours)
                .filter(|(n, _)| if up { n[1] > 0.9 } else { n[1] < 0.1 })
                .map(|(_, c)| Vec3::from_slice(c).distance(SETTLED))
                .collect();
            of.iter().sum::<f32>() / of.len() as f32
        };
        assert!(mean(true) < mean(false));
    }
}

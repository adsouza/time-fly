//! The turtles of ponds and rivers, sliders and painted turtles: a low oval shell, yellow stripes
//! along the head and neck, webbed feet with claws. One basks on a rock with its legs and its neck
//! stretched out to the sun ([`basking`]); one swims, its feet drawn apart so that they can row
//! ([`swimming`]). `+x` is ahead and `+y` up; a turtle is 1 long from its nose to its tail.

use std::f32::consts::TAU;

use super::*;
use timefly_geom::{scutes, shaded_mesh_in};

/// sRGB.
const SHELL: [u8; 3] = [66, 66, 40];
const SEAM: [u8; 3] = [140, 134, 90];
const PLASTRON: [u8; 3] = [204, 188, 138];
const SKIN: [u8; 3] = [76, 88, 58];
const STRIPE: [u8; 3] = [208, 190, 84];
const CHEEK: [u8; 3] = [168, 52, 34];
const DARK: [u8; 3] = [18, 18, 14];

/// The shell's half-length, half-width and height over its rim.
const HALF: Vec3 = Vec3::new(0.35, 0.155, 0.27);
/// How far its underside is below the rim.
const KEEL: f32 = 0.055;
/// How tall the turtle is, for the soft light and dark that is painted on it.
const TALL: f32 = 0.26;

type Layers = Vec<(Builder, [u8; 3])>;

/// A foot that rows, about its joint.
pub struct Foot {
    pub mesh: Mesh,
    pub joint: Vec3,
    /// Its side: 1 toward `+z`, -1 toward `-z`.
    pub side: f32,
    pub front: bool,
}

/// The top of the shell over the point `d` of the unit disc.
fn dome(d: Vec2) -> Vec3 {
    let out = d.length().min(1.0);
    // Broader behind than ahead, as a slider's is.
    let broad = 1.0 - 0.10 * d.x;
    let up = (1.0 - out.powf(2.6)).max(0.0).powf(0.62);
    Vec3::new(d.x * HALF.x, up * HALF.y, d.y * HALF.z * broad)
}

fn shell(layers: &mut Layers, rim: f32) {
    let up = Vec3::Y * rim;
    let mut seams = Builder::default();
    seams.sheet(7, 28, |around, along| {
        up + dome(along * Vec2::from_angle(TAU * around))
    });
    // The plates lie right on it.
    let mut plates = Builder::default();
    for scute in scutes(0.045, |d| up + 1.004 * dome(d) + Vec3::Y * 0.0015) {
        plates.append_shifted(&scute.plate, Vec3::ZERO);
    }
    let mut under = Builder::default();
    under.sheet(3, 20, |around, along| {
        let (s, c) = (-TAU * around).sin_cos();
        let flat = dome(Vec2::new(c, s) * along).with_y(0.0);
        // Up and a little in under the rim.
        up + flat * 0.97 - Vec3::Y * KEEL * (1.0 - along.powi(4))
    });
    layers.extend([(seams, SEAM), (plates, SHELL), (under, PLASTRON)]);
}

/// A three-sided point from `root` to `tip`, `r` thick at its root.
fn claw(b: &mut Builder, root: Vec3, tip: Vec3, r: f32) {
    let axis = (tip - root).normalize();
    let u = axis.any_orthonormal_vector();
    let v = axis.cross(u);
    let mut points: Vec<Vec3> = (0..3)
        .map(|k| {
            let (s, c) = (TAU * k as f32 / 3.0).sin_cos();
            root + r * (u * c + v * s)
        })
        .collect();
    points.push(tip);
    b.add(&points, &[[0, 1, 3], [1, 2, 3], [2, 0, 3]]);
}

/// An eight-sided bead round `at`, for what is too small to need an [`oval`].
fn bead(b: &mut Builder, at: Vec3, half: Vec3) {
    let points = [Vec3::X, Vec3::Y, Vec3::Z].map(|a| [at + a * half, at - a * half]);
    let mut tris = Vec::new();
    for corner in 0..8usize {
        let [x, y, z] = [corner & 1, 2 + (corner >> 1 & 1), 4 + (corner >> 2)];
        // Each mirror turns the face round.
        let mirrored = corner.count_ones() % 2 == 1;
        tris.push(if mirrored { [x, z, y] } else { [x, y, z] });
    }
    b.add(&points.concat(), &tris);
}

/// A leg from `hip` to `foot`, with a webbed foot that points along `toes`.
fn leg(skin: &mut Builder, claws: &mut Builder, [hip, foot]: [Vec3; 2], toes: Vec3) {
    taper(skin, hip, foot, 0.05, 0.034);
    let across = Vec3::Y.cross(toes).normalize_or(Vec3::Z);
    // The web: a flat fan with a toe at each corner.
    let tips: Vec<Vec3> = (-2..=2)
        .map(|k| {
            let k = k as f32;
            foot + toes * (0.095 - 0.008 * k * k) + across * 0.026 * k
        })
        .collect();
    let thick = Vec3::Y * 0.012;
    let mut fan = vec![foot + thick, foot - thick];
    fan.extend(&tips);
    let mut tris = Vec::new();
    for k in 2..6 {
        tris.extend([[0, k, k + 1], [1, k + 1, k]]);
    }
    skin.add(&fan, &tris);
    for tip in tips {
        claw(claws, tip - toes * 0.012, tip + toes * 0.028, 0.008);
    }
}

/// The neck from the shell to the head at `head`, held up or stretched ahead.
fn head(layers: &mut Layers, root: Vec3, head: Vec3) {
    let (mut skin, mut stripes) = (Builder::default(), Builder::default());
    let (mut cheeks, mut eyes) = (Builder::default(), Builder::default());
    taper(&mut skin, root, head, 0.062, 0.046);
    oval(
        &mut skin,
        head + Vec3::X * 0.028,
        Vec3::new(0.078, 0.046, 0.05),
    );
    let along = (head - root).normalize();
    for side in [-1.0f32, 1.0] {
        for (up, out) in [(0.022, 0.045), (-0.018, 0.050)] {
            let at = |t: f32| {
                let thick = 1.0 + (0.8 - 1.0) * t;
                root + along * t * root.distance(head) + Vec3::new(0.0, up, side * out) * thick
            };
            taper(&mut stripes, at(0.1), at(1.0), 0.009, 0.008);
        }
        bead(
            &mut cheeks,
            head + Vec3::new(0.005, 0.008, side * 0.046),
            Vec3::new(0.030, 0.011, 0.008),
        );
        bead(
            &mut eyes,
            head + Vec3::new(0.062, 0.018, side * 0.038),
            Vec3::splat(0.011),
        );
    }
    layers.extend([
        (skin, SKIN),
        (stripes, STRIPE),
        (cheeks, CHEEK),
        (eyes, DARK),
    ]);
}

/// A turtle that lies on a rock in the sun; it stands on `y = 0`.
pub fn basking() -> Mesh {
    let rim = KEEL + 0.012;
    let mut layers = Layers::new();
    shell(&mut layers, rim);
    head(
        &mut layers,
        Vec3::new(0.27, rim + 0.012, 0.0),
        Vec3::new(0.43, rim + 0.105, 0.0),
    );
    let (mut skin, mut claws) = (Builder::default(), Builder::default());
    for side in [-1.0f32, 1.0] {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, side * z);
        let front = [at(0.20, rim, 0.18), at(0.31, 0.016, 0.31)];
        leg(&mut skin, &mut claws, front, at(0.86, 0.0, 0.5));
        // The hind legs stretched out behind, soles to the sun.
        let hind = [at(-0.22, rim, 0.17), at(-0.37, 0.03, 0.27)];
        leg(&mut skin, &mut claws, hind, at(-0.88, 0.14, 0.46));
    }
    tail(&mut skin, rim);
    layers.extend([(skin, SKIN), (claws, DARK)]);
    shaded_mesh_in(&layers, TALL)
}

fn tail(skin: &mut Builder, rim: f32) {
    let root = Vec3::new(-0.31, rim - 0.015, 0.0);
    taper(skin, root, root - Vec3::new(0.15, 0.025, 0.0), 0.028, 0.006);
}

/// A turtle that swims, its rim at `y = 0`, and its four feet.
pub fn swimming() -> (Mesh, Vec<Foot>) {
    let mut layers = Layers::new();
    shell(&mut layers, 0.0);
    head(
        &mut layers,
        Vec3::new(0.27, 0.0, 0.0),
        Vec3::new(0.45, 0.022, 0.0),
    );
    let mut skin = Builder::default();
    tail(&mut skin, 0.0);
    layers.push((skin, SKIN));
    let mut feet = Vec::new();
    for side in [1.0f32, -1.0] {
        for (front, joint, foot, toes) in [
            (true, [0.21, 0.18], [0.05, 0.15], [0.35, 0.93]),
            (false, [-0.23, 0.16], [-0.09, 0.13], [-0.70, 0.71]),
        ] {
            let at = |[x, z]: [f32; 2], y: f32| Vec3::new(x, y, side * z);
            let (mut skin, mut claws) = (Builder::default(), Builder::default());
            leg(
                &mut skin,
                &mut claws,
                [Vec3::ZERO, at(foot, -0.02)],
                at(toes, 0.0).normalize(),
            );
            feet.push(Foot {
                mesh: shaded_mesh_in(&[(skin, SKIN), (claws, DARK)], TALL),
                joint: at(joint, -0.015),
                side,
                front,
            });
        }
    }
    (shaded_mesh_in(&layers, TALL), feet)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(mesh: &Mesh) -> Vec<Vec3> {
        let p = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        p.as_float3()
            .unwrap()
            .iter()
            .map(|p| Vec3::from(*p))
            .collect()
    }

    fn normals(mesh: &Mesh) -> Vec<Vec3> {
        let n = mesh.attribute(Mesh::ATTRIBUTE_NORMAL).unwrap();
        n.as_float3()
            .unwrap()
            .iter()
            .map(|n| Vec3::from(*n))
            .collect()
    }

    #[test]
    fn a_basking_turtle_is_one_long_and_lies_on_its_rock() {
        let p = points(&basking());
        let lo = p.iter().copied().fold(Vec3::INFINITY, Vec3::min);
        let hi = p.iter().copied().fold(Vec3::NEG_INFINITY, Vec3::max);
        assert!((0.95..1.12).contains(&(hi.x - lo.x)), "{lo} {hi}");
        assert!((-0.02..0.02).contains(&lo.y), "{lo}");
        assert!((lo.z + hi.z).abs() < 1e-3 && hi.z < 0.45, "{lo} {hi}");
    }

    #[test]
    fn the_shell_looks_outward() {
        let mut layers = Layers::new();
        shell(&mut layers, 0.0);
        let mesh = shaded_mesh_in(&layers, TALL);
        for (p, n) in points(&mesh).iter().zip(normals(&mesh)) {
            assert!(n.dot(*p - Vec3::Y * 0.01) > -0.02, "{p} {n}");
        }
    }

    #[test]
    fn beads_and_claws_look_outward() {
        let mut b = Builder::default();
        bead(&mut b, Vec3::ZERO, Vec3::new(0.3, 0.1, 0.2));
        claw(&mut b, Vec3::X * 0.5, Vec3::X, 0.1);
        let mesh = shaded_mesh_in(&[(b, DARK)], 1.0);
        for (p, n) in points(&mesh).iter().zip(normals(&mesh)) {
            let middle = if p.x > 0.4 { Vec3::X * 0.6 } else { Vec3::ZERO };
            assert!(n.dot(*p - middle) > 0.0, "{p} {n}");
        }
    }

    #[test]
    fn a_swimmers_feet_are_at_the_shells_sides() {
        let (_, feet) = swimming();
        assert_eq!(feet.len(), 4);
        for foot in feet {
            assert!(foot.joint.z * foot.side > 0.0);
            assert!((foot.joint.x > 0.0) == foot.front);
            let far = points(&foot.mesh)
                .iter()
                .map(|p| p.length())
                .fold(0.0, f32::max);
            assert!((0.15..0.35).contains(&far), "{far}");
        }
    }
}

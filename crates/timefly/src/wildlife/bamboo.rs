//! Understorey clumps and a sitting giant panda. The held shoot stays in
//! the paws when the animal stops chewing to look around.
use super::*;
use timefly_core::worldgen::biome::BiomeClass;
pub(super) const GROVE: usize = drinking::BASE + 2;
pub(super) fn habitat(age: f64, lat: f64, lon: f64, b: BiomeClass) -> bool {
    use BiomeClass::*;
    (0.0..=21000.).contains(&age)
        && matches!(
            b,
            TemperateBroadleaf | TemperateRainforest | TropicalRainforest
        )
        && ((21.0..=35.).contains(&lat) && (98.0..=121.).contains(&lon)
            || (15.0..=28.).contains(&lat) && (90.0..=105.).contains(&lon)
            || (30.0..=36.).contains(&lat) && (129.0..=140.).contains(&lon))
}
fn leaf(b: &mut Builder, p: Vec3, d: Vec3) {
    let side = Vec3::Y.cross(d).normalize_or_zero() * d.length() * 0.105;
    let mid = p + d * 0.42 + Vec3::Y * d.length() * 0.16;
    b.add(
        &[p, mid + side, p + d, mid - side],
        &[[0, 1, 2], [0, 2, 3], [0, 2, 1], [0, 3, 2]],
    );
}
pub(super) fn grove() -> Model {
    let (mut stems, mut joints, mut leaves, mut tips) = (
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
    );
    for i in 0..9 {
        let dir = Quat::from_rotation_y(2.4 * i as f32) * Vec3::X;
        let base = dir * (0.19 + 0.087 * (i % 4) as f32) - Vec3::Y * 0.18;
        let step = Vec3::Y * (0.31 + 0.034 * ((i * 5) % 7) as f32)
            + dir * (0.027 + 0.013 * (i % 3) as f32);
        let n = 9 + i % 4;
        taper(&mut stems, base, base + step * n as f32, 0.047, 0.019);
        for j in 1..n {
            let p = base + step * j as f32;
            let r = 0.053 - 0.027 * j as f32 / n as f32;
            taper(&mut joints, p, p + Vec3::Y * 0.028, r, r);
            if j < n - 4 {
                continue;
            }
            let out = Quat::from_rotation_y(j as f32 * 2.7) * dir;
            let end = p + out * 0.57 + Vec3::Y * 0.29;
            taper(&mut stems, p, end, 0.014, 0.003);
            for k in 0..6 {
                let a = if k % 2 == 0 { 0.81 } else { -0.81 };
                let d = Quat::from_rotation_y(a) * out * 0.36 - Vec3::Y * (0.05 + 0.033 * k as f32);
                leaf(
                    if (k + i) % 3 == 0 {
                        &mut tips
                    } else {
                        &mut leaves
                    },
                    p.lerp(end, 0.2 + 0.15 * k as f32),
                    d,
                );
            }
        }
    }
    [
        (stems, [97, 137, 55]),
        (joints, [179, 193, 93]),
        (leaves, [47, 110, 55]),
        (tips, [116, 163, 57]),
    ]
    .into_iter()
    .map(|(b, c)| (painted(b, c), Motion::Still))
    .collect()
}
pub(super) fn panda() -> Model {
    let (mut white, mut black, mut face, mut patches, mut jaw, mut shoot, mut eyes) = (
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
    );
    let v = Vec3::new;
    oval(&mut white, v(-0.08, 0.52, 0.), v(0.44, 0.56, 0.43));
    oval(&mut black, v(-0.06, 0.85, 0.), v(0.395, 0.267, 0.47));
    oval(&mut face, v(0.09, 1.19, 0.), v(0.355, 0.332, 0.389));
    oval(&mut face, v(0.382, 1.104, 0.), v(0.172, 0.127, 0.184));
    oval(&mut patches, v(0.535, 1.145, 0.), v(0.052, 0.046, 0.081));
    oval(&mut jaw, v(0.409, 1.003, 0.), v(0.127, 0.059, 0.125));
    for s in [-1., 1.] {
        oval(
            &mut black,
            v(0.21, 0.183, s * 0.365),
            v(0.329, 0.191, 0.179),
        );
        oval(
            &mut black,
            v(0.48, 0.165, s * 0.389),
            v(0.144, 0.183, 0.151),
        );
        oval(
            &mut patches,
            v(-0.024, 1.456, s * 0.262),
            v(0.125, 0.127, 0.107),
        );
        oval(
            &mut patches,
            v(0.369, 1.23, s * 0.194),
            v(0.067, 0.115, 0.098),
        );
        oval(&mut eyes, v(0.428, 1.251, s * 0.185), Vec3::splat(0.019));
        let elbow = v(0.24, 0.601, s * 0.375);
        let paw = v(0.51, 0.821 + s * 0.089, s * 0.104);
        taper(
            &mut black,
            v(-0.025, 0.87, s * (318.0 / 1000.0)),
            elbow,
            0.17,
            0.131,
        );
        taper(&mut black, elbow, paw, 0.135, 0.093);
        oval(&mut black, paw, Vec3::splat(0.105));
    }
    let a = v(0.55, 0.49, -0.351);
    let b = v(0.483, 1.194, 0.16);
    taper(&mut shoot, a, b, 0.026, 0.019);
    for i in 0..4 {
        leaf(&mut shoot, b, v(0.124, 0.09 * i as f32 - 0.11, 0.26));
    }
    let look = Motion::Head(v(0.05, 1.13, 0.), Style::Grazer);
    let pale = [235, 230, 211];
    let dark = [32, 30, 30];
    vec![
        (painted(white, pale), Motion::Breathe),
        (painted(black, dark), Motion::Still),
        (painted(shoot, [119, 162, 60]), Motion::Still),
        (painted(face, pale), look),
        (painted(patches, dark), look),
        (painted(eyes, pale), look),
        (painted(jaw, pale), Motion::Chew(v(0.29, 1.026, 0.))),
    ]
}

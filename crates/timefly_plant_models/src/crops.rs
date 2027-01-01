//! Shared meshes: every crop young and grown, and grown tulips in each colour. Crossed ribbons give thin stems a silhouette from any
//! direction, with no textures or individual stalk transforms.
use crate::look::{PlantPart, plant_vertex_colour};
use crate::prelude::*;
use timefly_core::landuse::crops::{
    Crop::{self, *},
    TULIP_COLOURS,
};
use timefly_geom::Builder;

/// How long a drawn run of a row is (m).
pub const LENGTH: f32 = 3.2;

fn stem(b: &mut Builder, a: Vec3, end: Vec3, w: f32) {
    for d in [Vec3::X * w, Vec3::Z * w] {
        b.add(&[a - d, a + d, end + d, end - d], &[[0, 1, 2], [0, 2, 3]]);
    }
}

fn blade(b: &mut Builder, a: Vec3, dir: Vec3, reach: f32, rise: f32, width: f32) {
    let mid = a + dir * reach * 0.53 + Vec3::Y * rise;
    let tip = a + dir * reach + Vec3::Y * (rise - reach * 0.48);
    let w = dir.cross(Vec3::Y) * width;
    b.add(&[a, mid - w, mid + w, tip], &[[0, 1, 2], [1, 3, 2]]);
}

// Pointed grain heads and ears with four contrasting facets.
fn ear(b: &mut Builder, a: Vec3, end: Vec3, r: f32) {
    let m = a.lerp(end, 0.45);
    let x = Vec3::X * r;
    let z = (end - a).normalize().cross(Vec3::X) * r;
    b.add(
        &[a, m + x, m + z, m - x, m - z, end],
        &[
            [0, 1, 2],
            [0, 2, 3],
            [0, 3, 4],
            [0, 4, 1],
            [5, 2, 1],
            [5, 3, 2],
            [5, 4, 3],
            [5, 1, 4],
        ],
    );
}

// Raised bands of kernels taper to a blunt tip above the open husk.
fn cob(b: &mut Builder, base: Vec3, tip: Vec3) {
    let axis = (tip - base).normalize();
    let u = axis.cross(Vec3::X).normalize();
    let v = axis.cross(u);
    let ring = |t: f32, r: f32| {
        std::array::from_fn::<_, 6, _>(|i| {
            let a = i as f32 * std::f32::consts::TAU / 6.;
            base.lerp(tip, t) + (u * a.cos() + v * a.sin()) * r
        })
    };
    let mut last = ring(0., 0.047);
    for i in 1..=10 {
        let t = i as f32 / 10.;
        let next = ring(
            t,
            (0.062 - 0.029 * t * t) * if i % 2 == 0 { 0.88 } else { 1. },
        );
        for j in 0..6 {
            let k = (j + 1) % 6;
            b.add(
                &[last[j], last[k], next[k], next[j]],
                &[[0, 1, 2], [0, 2, 3]],
            );
        }
        last = next;
    }
    for j in 0..6 {
        b.add(
            &[last[j], last[(j + 1) % 6], tip + axis * 0.012],
            &[[0, 1, 2]],
        );
    }
}

// A sunflower's head at `c`, looking along `face`: a disc `r` across its half, domed a little,
// `petals` round it, and the green bracts behind that hold them.
fn head(
    [disc, petals, bracts]: [&mut Builder; 3],
    c: Vec3,
    face: Vec3,
    r: f32,
    (count, reach): (usize, f32),
) {
    let u = face.cross(Vec3::Y).normalize();
    let v = u.cross(face);
    let round = |k: f32, of: usize, r: f32| {
        let a = k * std::f32::consts::TAU / of as f32;
        c + (u * a.cos() + v * a.sin()) * r
    };
    const SIDES: usize = 10;
    for k in 0..SIDES {
        let [a, b] = [k, k + 1].map(|k| round(k as f32, SIDES, r));
        disc.add(&[c + face * (0.3 * r), a, b], &[[0, 1, 2]]);
        let [a, b] = [k, k + 1].map(|k| round(k as f32, SIDES, 1.15 * r) - face * 0.004);
        bracts.add(&[c - face * (0.6 * r), b, a], &[[0, 1, 2]]);
    }
    for k in 0..count {
        let k = k as f32;
        // Every other petal shorter and further back.
        let long = if k as i32 % 2 == 0 { 1. } else { 0.86 };
        let back = face * (0.012 * (1. - long) / 0.14);
        let [left, right] = [-0.62, 0.62].map(|d| round(k + d, count, r + 0.45 * reach) - back);
        petals.add(
            &[
                round(k, count, 0.88 * r) - back,
                left,
                right,
                round(k, count, r + reach * long) - face * 0.02 - back,
            ],
            &[[0, 1, 2], [1, 3, 2]],
        );
    }
}

/// A maize plant: arching leaves, an ear in its husk, open once grown, and the tassel at the top.
fn corn(
    [leaf, grain]: [&mut Builder; 2],
    root: Vec3,
    top: Vec3,
    (t, dir): (f32, Vec3),
    ripe: bool,
) {
    for j in 0..8 {
        let a = t * 2.4 + j as f32 * 3.4;
        blade(
            leaf,
            root.lerp(top, 0.12 + j as f32 * 0.1),
            Vec3::new(a.cos(), 0., a.sin()),
            0.53,
            0.31,
            0.079,
        );
    }
    let base = root.lerp(top, 0.51);
    let end = base + dir * 0.13 + Vec3::Y * 0.3;
    ear(
        leaf,
        base,
        base.lerp(end, if ripe { 0.7 } else { 1. }),
        0.079,
    );
    if ripe {
        cob(
            grain,
            base.lerp(end, 0.36),
            end + dir * 0.026 + Vec3::Y * 0.054,
        );
        for sign in [-1., 1.] {
            blade(
                leaf,
                base,
                dir.cross(Vec3::Y) * sign + dir * 0.5,
                0.125,
                0.21,
                0.041,
            );
        }
    }
    for j in -2..=2 {
        stem(
            grain,
            top,
            top + dir * (j as f32 * 0.059) + Vec3::Y * (0.24 - 0.04 * (j as f32).abs()),
            0.008,
        );
    }
}

/// A sunflower: broad leaves up the stem, the lower ones larger, and its head or its bud.
fn sunflower([leaf, grain, petal]: [&mut Builder; 3], root: Vec3, top: Vec3, t: f32, ripe: bool) {
    for j in 0..7 {
        let a = t * 2.4 + j as f32 * 2.4;
        let size = 1. - 0.07 * j as f32;
        let out = Vec3::new(a.cos(), 0., a.sin());
        let at = root.lerp(top, 0.2 + j as f32 * 0.105);
        blade(leaf, at, out, 0.36 * size, 0.09, 0.125 * size);
    }
    // Grown heads hang a little and look one way across the row; buds look up.
    let sideways = 0.25 * (t * 5.3).sin();
    if ripe {
        let face = Vec3::new(sideways, -0.28 + 0.12 * (t * 1.9).cos(), -1.).normalize();
        let r = 0.09 + 0.012 * (t * 4.1).sin();
        head([grain, petal, leaf], top + face * 0.05, face, r, (16, 0.1));
    } else {
        let tip = top + Vec3::new(sideways * 0.2, 0.1, -0.03);
        ear(grain, top, tip, 0.05);
    }
}

/// The petals of a band of tulips, by its colour ([`tulip_colour`]): `TULIPS` in `terrain.wesl`,
/// without the leaf that shows between them from above.
const TULIP_PETALS: [[u8; 3]; TULIP_COLOURS] = [
    [214, 28, 34],
    [250, 204, 40],
    [232, 116, 150],
    [246, 244, 226],
    [118, 50, 130],
    [240, 112, 30],
];

/// The petals' colour (linear) in the bands of this `colour`.
pub fn tulip_petals(colour: usize) -> Vec3 {
    let [r, g, b] = TULIP_PETALS[colour];
    Color::srgb_u8(r, g, b).to_linear().to_vec3()
}

/// A tulip: broad leaves clasping the stem, and once grown the closed cup of its flower.
fn tulip([leaf, petal]: [&mut Builder; 2], root: Vec3, top: Vec3, t: f32, ripe: bool) {
    for j in 0..3 {
        let a = t * 2.4 + j as f32 * 2.2;
        let out = Vec3::new(a.cos(), 0., a.sin());
        blade(leaf, root.lerp(top, 0.04), out, 0.17, 0.2, 0.034);
    }
    if ripe {
        ear(petal, top - Vec3::Y * 0.01, top + Vec3::Y * 0.1, 0.056);
    } else {
        ear(leaf, top, top + Vec3::Y * 0.05, 0.016);
    }
}

/// One stem of a damask rose's bush: small leaves up it, and in flower three full blooms.
fn rose([leaf, petal]: [&mut Builder; 2], root: Vec3, top: Vec3, t: f32, ripe: bool) {
    for j in 0..7 {
        let a = t * 1.7 + j as f32 * 2.4;
        let out = Vec3::new(a.cos(), 0., a.sin());
        let at = root.lerp(top, 0.22 + j as f32 * 0.115);
        blade(leaf, at, out, 0.24, 0.1, 0.075);
    }
    if !ripe {
        return;
    }
    for j in 0..3 {
        let a = t * 2.9 + j as f32 * 2.1;
        let out = Vec3::new(a.cos(), 0., a.sin()) * (0.05 + 0.06 * j as f32);
        let at = root.lerp(top, 1. - 0.17 * j as f32) + out;
        ear(petal, at, at + Vec3::Y * 0.065 + out * 0.2, 0.048);
    }
}

/// A rapeseed plant: leaves clasping the stem, and once grown its branches, each ending in a
/// spike of small yellow flowers.
fn rapeseed([leaf, petal]: [&mut Builder; 2], root: Vec3, top: Vec3, t: f32, ripe: bool) {
    let out = |a: f32| Vec3::new(a.cos(), 0., a.sin());
    for j in 0..5 {
        let at = root.lerp(top, 0.08 + j as f32 * 0.12);
        blade(leaf, at, out(t * 1.9 + j as f32 * 2.4), 0.24, 0.07, 0.06);
    }
    if !ripe {
        ear(leaf, top, top + Vec3::Y * 0.07, 0.03);
        return;
    }
    ear(petal, top - Vec3::Y * 0.06, top + Vec3::Y * 0.09, 0.055);
    for j in 0..5 {
        let from = root.lerp(top, 0.5 + 0.07 * j as f32);
        let tip = from + out(t * 1.9 + j as f32 * 2.4) * 0.17 + Vec3::Y * 0.36;
        stem(leaf, from, tip, 0.005);
        ear(petal, tip - Vec3::Y * 0.05, tip + Vec3::Y * 0.08, 0.05);
    }
}

/// A poppy among the wheat: the open cup of its flower over a dark heart, at `top`.
fn poppy([dark, petal]: [&mut Builder; 2], top: Vec3, dir: Vec3) {
    let face = (Vec3::Y + dir * 0.35).normalize();
    let u = face.cross(Vec3::X).normalize();
    let v = u.cross(face);
    let rim = |k: usize| {
        let a = k as f32 * std::f32::consts::TAU / 6.;
        let r = [0.062, 0.05][k % 2];
        top + (u * a.cos() + v * a.sin()) * r + face * 0.035
    };
    for k in 0..6 {
        petal.add(&[top, rim(k), rim(k + 1)], &[[0, 1, 2]]);
    }
    ear(dark, top, top + face * 0.03, 0.012);
}

/// The spikes on a clump of lavender.
const SPIKES: usize = 17;

/// A clump of lavender: a mound of narrow grey leaves, and in flower the spikes that stand out of
/// it all round. `foot` is on the ground and `tall` the height of its middle spike (m).
fn lavender([leaf, petal]: [&mut Builder; 2], foot: Vec3, tall: f32, t: f32, ripe: bool) {
    for j in 0..SPIKES {
        // Evenly over the dome, by the golden angle.
        let share = (j as f32 + 0.5) / SPIKES as f32;
        let a = t * 1.3 + j as f32 * 2.4;
        let out = Vec3::new(a.cos(), 0., a.sin()) * share.sqrt();
        let lean = (out * 0.85 + Vec3::Y).normalize();
        let base = foot + out * 0.1;
        blade(
            leaf,
            base,
            (out + Vec3::Y * 0.02).normalize(),
            0.3,
            0.5 * tall,
            0.04,
        );
        if ripe {
            let long = tall * (1. - 0.22 * share);
            let neck = base + lean * (0.62 * long);
            stem(leaf, base + lean * (0.3 * long), neck, 0.005);
            ear(petal, neck, base + lean * long, 0.034);
        }
    }
}

/// The colours of a crop's stalk, leaves, grain and petals.
fn crop_colours(crop: Crop, ripe: bool, colour: usize) -> [[u8; 3]; 4] {
    let [stalk, leaf, grain] = match (crop, ripe) {
        (Sunflower, false) => [[96, 143, 52], [82, 142, 48], [126, 160, 62]],
        (Lavender, _) => [[128, 142, 112], [130, 146, 116], [0; 3]],
        (_, false) => [[87, 147, 44], [109, 171, 52], [151, 190, 65]],
        (Corn, true) => [[112, 141, 47], [67, 131, 39], [255, 193, 46]],
        (Wheat | Poppy, true) => [[198, 144, 54], [210, 171, 72], [255, 210, 105]],
        (Rice, true) => [[115, 151, 42], [78, 143, 43], [231, 190, 87]],
        // The disc last.
        (Sunflower, true) => [[108, 146, 58], [70, 124, 42], [84, 48, 20]],
        (Tulip, true) => [[118, 156, 84], [104, 150, 92], [0; 3]],
        (Rose, true) => [[104, 92, 50], [76, 122, 48], [0; 3]],
        (Rapeseed, true) => [[122, 158, 76], [104, 146, 78], [0; 3]],
        (Orchard, _) => [[0; 3]; 3],
    };
    let petals = match crop {
        Tulip => TULIP_PETALS[colour],
        Rose => [236, 128, 168],
        Rapeseed => [252, 232, 16],
        Lavender => [134, 104, 206],
        Poppy => [222, 34, 20],
        _ => [255, 216, 24],
    };
    [stalk, leaf, grain, petals]
}

fn crop_layout(crop: Crop) -> (usize, f32, f32) {
    match crop {
        Corn => (9, 1.92, 0.021),
        Wheat | Poppy => (32, 0.89, 0.007),
        Rice => (22, 0.84, 0.008),
        Sunflower => (10, 1.7, 0.016),
        Tulip => (24, 0.42, 0.007),
        Rose => (13, 1.25, 0.01),
        Rapeseed => (18, 1.2, 0.009),
        Lavender => (6, 0.62, 0.006),
        Orchard => unreachable!("no rows are sown in an orchard"),
    }
}

fn wheat([leaf, grain]: [&mut Builder; 2], root: Vec3, top: Vec3, dir: Vec3) {
    for j in 0..3 {
        blade(
            leaf,
            root.lerp(top, 0.2 + j as f32 * 0.22),
            if j == 1 { dir } else { -dir },
            0.21,
            0.21,
            0.022,
        );
    }
    let end = top + Vec3::Y * 0.17 + dir * 0.036;
    ear(grain, top, end, 0.032);
    for s in [-1., 1.] {
        let start = top.lerp(end, 0.45);
        grain.add(
            &[
                start,
                start + dir * s * 0.026,
                end + dir * s * 0.044 + Vec3::Y * 0.055,
            ],
            &[[0, 1, 2]],
        );
    }
}

fn rice([stalk, leaf, grain]: [&mut Builder; 3], root: Vec3, top: Vec3, h: f32, t: f32, dir: Vec3) {
    for j in 0..5 {
        let a = t + j as f32 * 2.4;
        blade(
            leaf,
            root,
            Vec3::new(a.cos(), 0., a.sin()),
            0.34,
            h * (0.53 + j as f32 * 0.088),
            0.027,
        );
    }
    let bend = top + dir * 0.12 + Vec3::Y * 0.065;
    stem(stalk, top, bend, 0.006);
    for j in -1..=1 {
        let tip = bend + dir * 0.14 + dir.cross(Vec3::Y) * (j as f32 * 0.06)
            - Vec3::Y * (0.12 + 0.045 * j as f32);
        ear(grain, bend, tip, 0.019);
    }
}

/// A run of `crop`, young or grown (`ripe`); of tulips, in one `colour`.
pub fn row(crop: Crop, ripe: bool, colour: usize) -> Mesh {
    let [mut stalk, mut leaf, mut grain, mut petal] = std::array::from_fn(|_| Builder::default());
    let (count, height, width) = crop_layout(crop);
    for i in 0..count {
        let t = i as f32;
        let root = Vec3::new(
            ((t + 0.5) / count as f32 - 0.5) * LENGTH,
            0.,
            (t * 2.78).sin() * 0.1,
        );
        let h = height * (0.95 + 0.09 * (t * 3.81).cos()) * if ripe { 1. } else { 0.65 };
        let dir = Vec3::new((t * 2.4).cos(), 0., (t * 2.4).sin());
        let top = root + Vec3::Y * h + dir * 0.065;
        stem(&mut stalk, root, top, width);
        match crop {
            Corn => corn([&mut leaf, &mut grain], root, top, (t, dir), ripe),
            Poppy if ripe && i % 4 == 1 => poppy([&mut leaf, &mut petal], top, dir),
            Wheat | Poppy => wheat([&mut leaf, &mut grain], root, top, dir),
            Sunflower => sunflower([&mut leaf, &mut grain, &mut petal], root, top, t, ripe),
            Tulip => tulip([&mut leaf, &mut petal], root, top, t, ripe),
            Rose => rose([&mut leaf, &mut petal], root, top, t, ripe),
            Lavender => lavender([&mut leaf, &mut petal], root, h, t, ripe),
            Rapeseed => rapeseed([&mut leaf, &mut petal], root, top, t, ripe),
            Orchard => {}
            Rice => rice([&mut stalk, &mut leaf, &mut grain], root, top, h, t, dir),
        }
    }
    let mut parts = [stalk, leaf, grain, petal]
        .into_iter()
        .zip(crop_colours(crop, ripe, colour))
        .filter(|(b, _)| b.faces().next().is_some())
        .map(|(b, [r, g, blue])| {
            let mut m = b.mesh();
            let c = Color::srgb_u8(r, g, blue).to_linear();
            let positions = m
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap();
            let data: Vec<_> = positions
                .iter()
                .map(|p| {
                    let mut attr =
                        plant_vertex_colour(PlantPart::Crop, p[1] / height.sqrt(), false);
                    attr[3] = c.blue;
                    attr
                })
                .collect();
            m.insert_attribute(Mesh::ATTRIBUTE_COLOR, data);
            m.insert_attribute(
                Mesh::ATTRIBUTE_UV_0,
                vec![[c.red, c.green]; m.count_vertices()],
            );
            m
        });
    let mut mesh = parts.next().unwrap();
    for part in parts {
        mesh.merge(&part).unwrap();
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_builds_every_sown_crop_young_and_ripe() {
        for crop in Crop::ALL {
            for ripe in [false, true] {
                let mesh = row(crop, ripe, 0);
                assert!(mesh.count_vertices() > 0, "{crop:?} ripe={ripe}");
            }
        }
        for colour in 0..TULIP_COLOURS {
            assert!(row(Crop::Tulip, true, colour).count_vertices() > 0);
        }
    }

    #[test]
    #[should_panic(expected = "no rows are sown in an orchard")]
    fn orchard_has_no_sown_rows() {
        let _ = row(Crop::Orchard, true, 0);
    }
}

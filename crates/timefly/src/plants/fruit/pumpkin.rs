//! Low squash vines on cultivated plots. The orange fruit represents
//! domesticated pumpkins and related squashes across the historical stops.
use super::*;

pub(super) fn in_range(age: f64, lat: f64, lon: f64, biome: BiomeClass) -> bool {
    use BiomeClass::*;
    if !matches!(
        biome,
        TemperateBroadleaf | Mediterranean | Steppe | MonsoonSavanna
    ) || !(0. ..=10000.).contains(&age)
    {
        return false;
    }
    let inside = |s: f64, n: f64, w: f64, e: f64| (s..=n).contains(&lat) && (w..=e).contains(&lon);
    inside(14., 24., -107., -88.)
        || age <= 5000. && inside(25., 45., -98., -72.)
        || age <= 3000. && inside(-35., 44., -119., -40.)
        || age <= f64::from(PRESENT_YEAR_CE - 1600) && (-45. ..=55.).contains(&lat)
}

// A fluted surface with a depressed stem socket and a flattened base.
fn squash(skin: &mut Builder, grooves: &mut Builder, stem: &mut Builder, at: Vec3, r: f32) {
    let profile = [
        (0., 0.05),
        (0.59, 0.07),
        (0.91, 0.31),
        (1., 0.73),
        (0.9, 1.17),
        (0.51, 1.44),
        (0.19, 1.36),
        (0., 1.31),
    ];
    let ring = |(radius, y): (f32, f32), i: usize| {
        let a = TAU * i as f32 / 40.;
        let rib = if i.is_multiple_of(4) { 0.89 } else { 1. };
        at + (radial(a) * (radius * rib) + Vec3::Y * y) * r
    };
    for i in 0usize..40 {
        let b = if i.is_multiple_of(4) {
            &mut *grooves
        } else {
            &mut *skin
        };
        for (k, pair) in profile.windows(2).enumerate() {
            let points = [
                ring(pair[0], i),
                ring(pair[1], i),
                ring(pair[1], i + 1),
                ring(pair[0], i + 1),
            ];
            let triangles: &[[usize; 3]] = if k == 0 {
                &[[0, 1, 2]]
            } else if k == profile.len() - 2 {
                &[[0, 2, 3]]
            } else {
                &[[0, 1, 2], [0, 2, 3]]
            };
            b.add(&points, triangles);
        }
    }
    let base = at + Vec3::Y * r * 1.29;
    let bend = base + Vec3::new(0.09, 0.33, 0.) * r;
    taper(stem, base, bend, 0.155 * r, 0.09 * r);
    taper(
        stem,
        bend,
        bend + Vec3::new(0.2, 0.1, 0.09) * r,
        0.09 * r,
        0.062 * r,
    );
}

fn leaf(b: &mut Builder, at: Vec3, dir: Vec3, size: f32) {
    let side = dir.cross(Vec3::Y);
    let point = |i: usize| {
        let (s, c) = (i as f32 * TAU / 12.).sin_cos();
        let length = if i == 6 {
            0.26
        } else if i.is_multiple_of(2) {
            1.
        } else {
            0.68
        };
        at + (dir * c + side * s - Vec3::Y * (0.18 + 0.11 * c)) * length * size
    };
    for i in 0..12 {
        b.add(&[at, point(i), point(i + 1)], &[[0, 1, 2]]);
    }
}

pub(super) fn mesh() -> Mesh {
    let [
        mut skin,
        mut grooves,
        mut stem,
        mut dark,
        mut light,
        mut yellow,
    ] = std::array::from_fn(|_| Builder::default());
    squash(
        &mut skin,
        &mut grooves,
        &mut stem,
        Vec3::new(-0.307, 0., 0.061),
        0.247,
    );
    squash(
        &mut skin,
        &mut grooves,
        &mut stem,
        Vec3::new(0.304, 0., -0.148),
        0.179,
    );
    let runner = |i: usize| {
        let x = i as f32 / 12.;
        Vec3::new(1.56 * x - 0.78, 0.041, 0.235 * (x * TAU + 0.47).sin())
    };
    for i in 0..12 {
        let node = runner(i);
        taper(&mut stem, node, runner(i + 1), 0.014, 0.013);
        let dir = radial(2.4 * i as f32);
        let at = node + dir * 0.128 + Vec3::Y * (0.104 + 0.036 * (i % 3) as f32);
        taper(&mut stem, node, at, 0.01, 0.006);
        leaf(
            if i % 3 == 0 { &mut light } else { &mut dark },
            at,
            dir,
            0.114 + 0.021 * (i % 3) as f32,
        );
        if i == 2 || i == 9 {
            let bud = node - dir * 0.07 + Vec3::Y * 0.12;
            taper(&mut stem, node, bud, 0.009, 0.006);
            for j in 0..5 {
                let out = radial(TAU * j as f32 / 5.);
                let rim = bud + out * 0.041 + Vec3::Y * 0.053;
                let side = out.cross(Vec3::Y) * 0.031;
                yellow.add(
                    &[bud, rim - side, rim + out * 0.032, rim + side],
                    &[[0, 1, 2], [0, 2, 3]],
                );
            }
        }
    }
    coloured_mesh([
        (skin, [249, 108, 16]),
        (grooves, [202, 66, 9]),
        (stem, [102, 120, 37]),
        (dark, [45, 108, 42]),
        (light, [97, 149, 43]),
        (yellow, [255, 198, 32]),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pumpkin_windows_and_biomes() {
        use BiomeClass::*;
        assert!(in_range(10000., 18., -97., MonsoonSavanna));
        assert!(!in_range(21000., 18., -97., MonsoonSavanna));
        assert!(in_range(3000., 40., -85., TemperateBroadleaf));
        assert!(!in_range(1000., 46., 3., TemperateBroadleaf));
        assert!(in_range(0., 46., 3., TemperateBroadleaf));
        assert!(!in_range(0., 46., 3., IceCap));
    }
    #[test]
    fn pumpkin_patch_is_low_and_coloured() {
        let m = mesh();
        let p = m
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        assert_eq!(p.len(), m.attribute(Mesh::ATTRIBUTE_COLOR).unwrap().len());
        assert!(
            p.iter()
                .all(|v| v.iter().all(|x| x.is_finite()) && (0. ..0.5).contains(&v[1]))
        );
        assert!(p.iter().any(|v| v[1] > 0.35));
        assert!(p.iter().any(|v| v[0].abs() > 0.75));
    }
}

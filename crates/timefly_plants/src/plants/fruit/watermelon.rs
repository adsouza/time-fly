//! Watermelons on their vines: striped, one of them cut open.
use super::*;

/// A melon lying along `yaw`, `r` its half width: pale and dark stripes from stalk to flower.
fn melon(pale: &mut Builder, dark: &mut Builder, at: Vec3, yaw: f32, r: f32) {
    let axis = radial(yaw);
    let side = axis.cross(Vec3::Y);
    let ring = |k: usize, i: usize| {
        let (sin, cos) = (PI * k as f32 / 8.).sin_cos();
        let (up, out) = (TAU * i as f32 / 32.).sin_cos();
        at + Vec3::Y * r + (axis * (-1.32 * cos) + (side * out + Vec3::Y * up) * sin) * r
    };
    for i in 0..32 {
        let b = if i % 4 < 2 { &mut *pale } else { &mut *dark };
        for k in 0..8 {
            b.add(
                &[
                    ring(k, i),
                    ring(k + 1, i),
                    ring(k + 1, i + 1),
                    ring(k, i + 1),
                ],
                &[[0, 1, 2], [0, 2, 3]],
            );
        }
    }
}

/// Half a melon on its back, cut face up: the rind, the white under it, the red flesh, the seeds.
fn half([rind, white, flesh, seeds]: [&mut Builder; 4], at: Vec3, yaw: f32, r: f32) {
    let axis = radial(yaw);
    let side = axis.cross(Vec3::Y);
    let tilt =
        |x: f32, z: f32, y: f32| at + (axis * (1.32 * x) + side * z + Vec3::Y * (y + 0.24 * z)) * r;
    let on = |i: usize, share: f32, y: f32| {
        let (s, c) = (TAU * i as f32 / 24.).sin_cos();
        tilt(c * share, s * share, y)
    };
    for i in 0..24 {
        for (from, to) in [((0., 0.1), (0.7, 0.3)), ((0.7, 0.3), (1., 0.95))] {
            rind.add(
                &[
                    on(i, from.0, from.1),
                    on(i, to.0, to.1),
                    on(i + 1, to.0, to.1),
                    on(i + 1, from.0, from.1),
                ],
                &[[0, 1, 2], [0, 2, 3]],
            );
        }
        white.add(
            &[
                on(i, 1., 0.95),
                on(i, 0.86, 0.96),
                on(i + 1, 0.86, 0.96),
                on(i + 1, 1., 0.95),
            ],
            &[[0, 1, 2], [0, 2, 3]],
        );
        flesh.add(
            &[on(i, 0.86, 0.96), tilt(0., 0., 0.98), on(i + 1, 0.86, 0.96)],
            &[[0, 1, 2]],
        );
        if i % 2 == 0 {
            let share = if i % 4 == 0 { 0.62 } else { 0.4 };
            let c = on(i, share, 1.);
            seeds.add(
                &[
                    c - axis * 0.012,
                    c + side * 0.007,
                    c + axis * 0.012,
                    c - side * 0.007,
                ],
                &[[0, 1, 2], [0, 2, 3]],
            );
        }
    }
}

/// A leaf cut deep into three lobes, as a watermelon's is.
fn leaf(b: &mut Builder, at: Vec3, dir: Vec3, size: f32) {
    let side = dir.cross(Vec3::Y);
    let reach = [0.3, 0.75, 0.32, 1., 0.32, 0.75, 0.3];
    let point = |i: usize| {
        let (s, c) = ((i as f32 - 3.) * 0.62).sin_cos();
        at + (dir * c + side * s - Vec3::Y * 0.16) * (reach[i] * size)
    };
    for i in 0..6 {
        b.add(&[at, point(i), point(i + 1)], &[[0, 1, 2]]);
    }
}

pub(super) fn mesh() -> Mesh {
    let [
        mut pale,
        mut dark,
        mut rind,
        mut white,
        mut flesh,
        mut seeds,
        mut stem,
        mut leaves,
        mut light,
    ] = std::array::from_fn(|_| Builder::default());
    melon(&mut pale, &mut dark, Vec3::new(-0.36, 0., 0.09), 0.4, 0.185);
    melon(&mut pale, &mut dark, Vec3::new(0.42, 0., -0.17), 2.2, 0.16);
    half(
        [&mut rind, &mut white, &mut flesh, &mut seeds],
        Vec3::new(0.08, 0., 0.3),
        -0.5,
        0.17,
    );
    let runner = |i: usize| {
        let x = i as f32 / 12.;
        Vec3::new(1.6 * x - 0.8, 0.03, 0.2 * (x * TAU + 2.1).sin())
    };
    for i in 0..12 {
        let node = runner(i);
        taper(&mut stem, node, runner(i + 1), 0.011, 0.01);
        let dir = radial(2.4 * i as f32);
        let at = node + dir * 0.11 + Vec3::Y * (0.08 + 0.03 * (i % 3) as f32);
        taper(&mut stem, node, at, 0.008, 0.005);
        leaf(
            if i % 3 == 0 { &mut light } else { &mut leaves },
            at,
            dir,
            0.15 + 0.02 * (i % 3) as f32,
        );
    }
    coloured_mesh([
        (pale, [142, 184, 88]),
        (dark, [28, 78, 36]),
        (rind, [44, 104, 46]),
        (white, [222, 236, 190]),
        (flesh, [226, 44, 52]),
        (seeds, [28, 20, 18]),
        (stem, [104, 128, 52]),
        (leaves, [66, 118, 62]),
        (light, [112, 156, 78]),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_watermelon_patch_lies_low() {
        let m = mesh();
        let p = m
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        assert_eq!(p.len(), m.attribute(Mesh::ATTRIBUTE_COLOR).unwrap().len());
        assert!(p.iter().flatten().all(|x| x.is_finite()));
        assert!(p.iter().all(|v| (-0.05..0.5).contains(&v[1])));
        assert!(p.iter().any(|v| v[1] > 0.3));
    }
}

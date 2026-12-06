//! Silhouettes for open woodlands and climbers on wet forest trees.
use super::*;

pub(in crate::plants::meshes) fn woodland(
    kind: PlantKind,
    v: usize,
    lod: PlantLod,
) -> PlantVariantMeshes {
    use PlantKind::*;
    let mut rng = Rng::new(kind, v);
    let turn = rng.range(0., TAU);
    let axis = heading(turn);
    // Height of the fork, lower trunk radius, crown centre and half extent.
    let (fork, r, y, w, h) = match kind {
        Acacia => (0.39, 0.039, 0.823, [0.46, 0.41, 0.48][v], 0.115),
        Baobab => (
            0.56,
            [0.132, 0.16, 0.122][v],
            0.84,
            [0.32, 0.36, 0.3][v],
            0.126,
        ),
        Eucalyptus => (0.63, 0.028, 0.758, [0.244, 0.212, 0.272][v], 0.214),
        _ => unreachable!(),
    };
    let crown = Vec3::Y * y;
    let extent = Vec3::new(w, h, w);
    if lod == PlantLod::Low {
        let mut b = PlantBuilder::new(Normals::OutOfAxis);
        low::trunk(
            &mut b,
            Vec3::Y * (y - h * 0.5),
            r * 1.15,
            if kind == Baobab { r * 0.57 } else { r * 0.36 },
            bark_sway(0.38),
        );
        low::dome_crown(&mut b, crown, extent, |y| 0.1 + 0.45 * y);
        return b.finish();
    }
    let mut b = PlantBuilder::new(Normals::AsGiven);
    let top = Vec3::Y * fork;
    let (spine, radii) = if kind == Baobab {
        // Flared roots, a swollen barrel and a short shoulder below the forks.
        (
            vec![Vec3::ZERO, top * 0.17, top * 0.55, top * 0.9, top],
            vec![1.27 * r, r, 1.04 * r, 0.86 * r, 0.55 * r],
        )
    } else {
        (
            trunk_spine(top, 0.052, axis, 4),
            trunk_radii(r, r * 0.58, 0.37, 4),
        )
    };
    b.tube(
        PlantPart::Bark,
        &Tube::along(spine, radii, 9, bark_sway(0.38)).top(0.45),
        |_, _| 1.,
    );
    for i in 0..8 {
        let angle = turn + i as f32 * 2.399963;
        let out = heading(angle);
        let reach = if i == 7 { 0.05 } else { rng.range(0.5, 0.76) };
        let level = match kind {
            Acacia => 0.038 - reach * 0.06 + rng.range(-0.027, 0.027),
            Eucalyptus => (i as f32 - 3.) * 0.045,
            _ => rng.range(-0.068, 0.045),
        };
        let end = crown + out * (w * reach) + Vec3::Y * level;
        let elbow = top.lerp(end, 0.53) + out * w * 0.13 - Vec3::Y * 0.047;
        let radius = if kind == Baobab { 0.044 } else { 0.018 };
        let limb = Tube::along(
            vec![top, elbow, end],
            vec![radius, radius * 0.68, 0.006],
            5,
            bark_sway(0.38),
        );
        b.tube(PlantPart::Bark, &limb, |_, _| 1.);
        if kind == Baobab {
            let twig = end + heading(angle + 1.4) * 0.084 - Vec3::Y * 0.016;
            branch(&mut b, elbow, twig, 0.023, (0.015, 0.006), 0.38);
        }
        for _ in 0..11 {
            let dir = heading(rng.range(0., TAU));
            let at = end + dir * w * rng.range(0.02, 0.29) + Vec3::Y * rng.range(-0.036, 0.036);
            let (facing, half, spin) = match kind {
                // Upright sprays of pendulous, narrow gum leaves.
                Eucalyptus => (
                    dir + Vec3::Y * 0.18,
                    Vec2::new(0.042, 0.114),
                    rng.range(-0.43, 0.43),
                ),
                // Horizontal pads with enough tilt to read from below.
                Acacia => (
                    dir + Vec3::Y * rng.range(0.4, 1.9),
                    Vec2::new(0.132, 0.076),
                    rng.range(-0.3, 0.3),
                ),
                _ => (
                    dir + Vec3::Y * 0.63,
                    Vec2::new(0.094, 0.076),
                    rng.range(0., PI),
                ),
            };
            b.leaf_card(
                at,
                facing,
                spin,
                half,
                (dir + Vec3::Y * 0.6).normalize(),
                0.1 + 0.45 * at.y,
            );
        }
    }
    b.finish()
}

// Anchor the strands at branch tips. Two form a sagging loop between
// neighbouring boughs, the others trail freely below the crown.
pub(super) fn vines(b: &mut PlantBuilder, l: &Broadleaf, v: usize) {
    let mut rng = Rng::new(PlantKind::VineTree, v);
    for i in 0..4 {
        let start = l.lobes[i].centre;
        let other = l.lobes[i + 1].centre;
        let side = heading(rng.range(0., TAU));
        let drop = start.y * rng.range(0.54, 0.83);
        let mut spine = Vec::new();
        for j in 0..=6 {
            let t = j as f32 / 6.;
            let p = if i % 2 == 0 {
                start.lerp(other, t) - Vec3::Y * (drop * 0.72 * (PI * t).sin())
            } else {
                start - Vec3::Y * (drop * t) + side * (0.025 * (TAU * t).sin())
            };
            spine.push(p);
            if j > 0 && j < 6 {
                let d = heading(j as f32 * 2.4);
                b.leaf_card(p + d * 0.012, d, 0.35, Vec2::new(0.018, 0.032), d, 0.38);
            }
        }
        b.tube(
            PlantPart::Bark,
            &Tube::along(spine, vec![0.003; 7], 3, bark_sway(0.45)),
            |_, _| 1.,
        );
    }
}

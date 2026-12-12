use super::*;

#[test]
fn a_star_fills_with_its_own_area() {
    // An eleven-pointed star, as Fort Wood's.
    let star: Vec<Vec2> = (0..22)
        .map(|k| {
            let a = std::f32::consts::TAU * k as f32 / 22.0;
            let r = if k % 2 == 0 { 50.0 } else { 32.0 };
            Vec2::new(r * a.cos(), r * a.sin())
        })
        .collect();
    let tris = triangulate(&star);
    assert_eq!(tris.len(), star.len() - 2);
    let filled: f32 = tris
        .iter()
        .map(|t| {
            (star[t[1]] - star[t[0]])
                .perp_dot(star[t[2]] - star[t[0]])
                .abs()
                / 2.0
        })
        .sum();
    assert!((filled - area2(&star).abs() / 2.0).abs() < 1.0, "{filled}");
    // Clockwise input fills the same.
    let mut back = star.clone();
    back.reverse();
    assert_eq!(triangulate(&back).len(), star.len() - 2);
}

#[test]
fn faces_turn_to_the_side_asked() {
    let mut b = Builder::default();
    face(
        &mut b,
        &[Vec3::ZERO, Vec3::X, Vec3::new(1.0, 0.0, 1.0)],
        Vec3::Y,
    );
    let p = b.positions();
    assert!((p[1] - p[0]).cross(p[2] - p[0]).y > 0.0);
}

#[test]
fn draped_paving_clears_the_drawn_terrain_on_a_grade() {
    let ground = |x: f32, z: f32| 12. + x * 0.08 - z * 0.02;
    let buried_sample = |x, z| ground(x, z) - crate::landmarks::EMBED_M as f32;
    let mut model = crate::landmarks::models::Model::default();
    paved_surface(
        &mut model,
        [180, 170, 147],
        [[0., 0.], [40., 0.], [0., 35.]],
        0.13,
        &buried_sample,
    );
    let tris: Vec<_> = model.triangles().collect();
    assert!(tris.len() > 1);
    for v in tris.into_iter().flatten() {
        assert!((v.y - ground(v.x, v.z) - 0.13).abs() < 1e-5);
    }
}

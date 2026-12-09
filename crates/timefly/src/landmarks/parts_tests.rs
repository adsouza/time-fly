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

use super::*;

#[test]
fn cells_round_holes_cover_everything_else_once() {
    let at = [0., 0., 20., 10.];
    let holes = [[-4., 0., 4., 4.], [5., 3., 6., 6.]];
    let cells = timefly_landmarks_kit::world::shared_site::round_holes(at, &holes);
    let inside =
        |r: &[f32; 4], p: Vec2| (p.x - r[0]).abs() < 0.5 * r[2] && (p.y - r[1]).abs() < 0.5 * r[3];
    for i in 0..40 {
        for j in 0..20 {
            let p = Vec2::new(i as f32 * 0.5 - 9.77, j as f32 * 0.5 - 4.77);
            let covered = cells.iter().filter(|c| inside(c, p)).count();
            let hole = holes.iter().any(|h| inside(h, p));
            assert_eq!(covered, usize::from(!hole), "{p}");
        }
    }
}

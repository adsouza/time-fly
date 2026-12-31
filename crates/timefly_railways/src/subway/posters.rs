//! The advertisements in the cars and on the stations' walls: faces with a place each on the
//! year's sheet of them ([`ads`]).

use bevy_math::{Vec2, Vec3};
use timefly_wording::ads;

use super::letters::Board;
use super::paint::{Colour, Paint, dim};

/// Half of a poster on a station's wall (m): as long as two sheets, twice as wide as high.
pub(super) const POSTER_M: Vec2 = Vec2::new(0.95, 0.475);
/// How wide its frame is (m).
const FRAME_M: f32 = 0.05;

/// The place of ad number `n`: those that hang side by side differ.
fn place(n: usize) -> usize {
    (n * 7 + n / ads::PLACES * 5) % ads::PLACES
}

/// Puts ad number `n` on a board, `light` as bright as it is printed.
pub(super) fn print(
    paint: &mut Paint,
    board: &Board,
    (at, half): (Vec2, Vec2),
    out: f32,
    n: usize,
    light: f32,
) {
    let [low, high] = ads::uv(place(n));
    let corner = |x: usize, y: usize| {
        let side = |end: usize| end as f32 * 2.0 - 1.0;
        let p = at + half * Vec2::new(side(x), -side(y));
        let uv = Vec2::new([low, high][x][0], [low, high][y][1]);
        (board.at(p, out), [light; 3], uv)
    };
    let corners = [corner(0, 1), corner(1, 1), corner(1, 0), corner(0, 0)];
    paint.face(&corners, board.out);
}

/// Hangs a poster in its `frame` on a wall: `walls` has the frame, and `ads` what is printed.
pub(super) fn poster(
    (walls, ads): (&mut Paint, &mut Paint),
    board: &Board,
    frame: Colour,
    n: usize,
    light: f32,
) {
    board.panel(
        walls,
        Vec2::ZERO,
        POSTER_M + FRAME_M,
        0.004,
        dim(frame, light),
    );
    print(ads, board, (Vec2::ZERO, POSTER_M), 0.01, n, light);
}

/// Where along a wall of `length` posters hang: two between each two of the `names`, which are
/// `wide`, and none where a name or an end is in the way.
pub(super) fn between(length: f32, names: &[f32], wide: f32) -> Vec<f32> {
    const APART_M: f32 = 2.6;
    const ROOM_M: f32 = 0.35;
    let clear = |s: f32| {
        let half = POSTER_M.x + ROOM_M;
        let by_name = names.iter().any(|n| (n - s).abs() < half + wide / 2.0);
        s > half && s < length - half && !by_name
    };
    let mut stops = vec![0.0];
    stops.extend(names);
    stops.push(length);
    let middles = stops.array_windows().map(|[a, b]| (a + b) / 2.0);
    let pairs = middles.flat_map(|m| {
        let two = [m - APART_M / 2.0, m + APART_M / 2.0];
        if two.into_iter().all(clear) {
            two.to_vec()
        } else {
            vec![m]
        }
    });
    pairs.filter(|&s| clear(s)).collect()
}

/// The board on a wall at `centre` that faces `out`, its lines running to the reader's right.
pub(super) fn facing(centre: Vec3, along: Vec3, out: Vec3) -> Board {
    let along = if out.cross(along).y > 0.0 {
        along
    } else {
        -along
    };
    Board { centre, along, out }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn posters_hang_clear_of_names_and_ends() {
        let names = [6.0, 19.7, 33.4];
        let at = between(39.4, &names, 2.4);
        assert!(at.len() >= 4, "{at:?}");
        for s in &at {
            assert!((0.95..39.4 - 0.95).contains(s));
            assert!(names.iter().all(|n| (n - s).abs() > 1.2 + 0.95));
        }
        for [a, b] in at.array_windows() {
            assert!(b - a > 2.0 * 0.95 + 0.1);
        }
        assert!(between(2.0, &[], 0.0).is_empty());
        assert_eq!(between(4.0, &[], 0.0), [2.0]);
    }

    #[test]
    fn neighbours_differ_and_every_ad_hangs_somewhere() {
        let mut seen = [0; ads::PLACES];
        for n in 0..ads::PLACES * 4 {
            seen[place(n)] += 1;
            assert_ne!(place(n), place(n + 1));
        }
        assert!(seen.iter().all(|&n| n > 0));
    }

    #[test]
    fn an_ad_reads_from_left_to_right_and_stands_upright() {
        let board = facing(Vec3::ZERO, -Vec3::X, Vec3::Z);
        assert_eq!(board.along, Vec3::X);
        let mut paint = Paint::default();
        print(&mut paint, &board, (Vec2::ZERO, POSTER_M), 0.0, 3, 1.0);
        let mesh = paint.mesh();
        let points = mesh.attribute(bevy_mesh::Mesh::ATTRIBUTE_POSITION).unwrap();
        let Some(bevy_mesh::VertexAttributeValues::Float32x2(uvs)) =
            mesh.attribute(bevy_mesh::Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("no places on the sheet");
        };
        let points = points.as_float3().unwrap();
        for (p, uv) in points.iter().zip(uvs) {
            for (q, other) in points.iter().zip(uvs) {
                assert!(p[0] >= q[0] || uv[0] <= other[0]);
                assert!(p[1] >= q[1] || uv[1] >= other[1]);
            }
        }
    }
}

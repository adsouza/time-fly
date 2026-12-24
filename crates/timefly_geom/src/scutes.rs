//! The horny plates of a turtle's shell, as nearly every turtle and tortoise has them: five down
//! the spine, four broad ones down each side and a ring of small ones round the rim.

use std::f32::consts::PI;

use bevy_math::prelude::*;

use crate::Builder;

/// One plate.
pub struct Scute {
    pub plate: Builder,
    /// Where it grew from.
    pub middle: Vec3,
}

/// How far out the rim's plates begin, of the way from the shell's middle to its edge.
const RIM: f32 = 0.83;
/// The rim's plates down one side, besides the one over the neck.
const MARGINALS: usize = 12;
/// Half the angle the plate over the neck takes up.
const NUCHAL: f32 = 0.13;
/// The angle from straight ahead to where the spine's first plate meets its neighbours at the rim,
/// and from straight behind to where its last one does.
const FRONT: f32 = 0.30;
const BACK: f32 = 0.35;
/// The longest side of a triangle along a plate's edge.
const STEP: f32 = 0.07;

/// The plates of the shell whose surface is `at`, which takes a disc of radius 1 to it, `+x` the
/// head's end and `+y` the shell's `+z`. The surface shows between them for a width of `gap` on
/// that disc.
pub fn scutes(gap: f32, at: impl Fn(Vec2) -> Vec3) -> Vec<Scute> {
    let outlines = outlines();
    outlines.iter().map(|o| scute(o, gap, &at)).collect()
}

/// Points round the circle of radius `r` from the angle `a` to `b` (0 ahead), both ends too.
fn arc(r: f32, a: f32, b: f32) -> Vec<Vec2> {
    let n = (r * (b - a).abs() / STEP).ceil().max(1.0) as usize;
    let angle = |k: usize| a + (b - a) * k as f32 / n as f32;
    (0..=n).map(|k| r * Vec2::from_angle(angle(k))).collect()
}

/// The plates' edges on the disc, clockwise as the disc is drawn with `+y` up.
fn outlines() -> Vec<Vec<Vec2>> {
    let v = Vec2::new;
    // Down one side of the spine: its plates are narrow where they meet and broadest halfway
    // along, where the seams between the side plates run out to the rim.
    let narrow = [v(0.50, 0.15), v(0.17, 0.15), v(-0.17, 0.15), v(-0.50, 0.14)];
    let broad = [v(0.335, 0.29), v(0.0, 0.30), v(-0.335, 0.28)];
    let seams = [FRONT, 1.07, 1.60, 2.10, PI - BACK];
    let mut spine = vec![[arc(RIM, 0.0, FRONT), vec![narrow[0]]].concat()];
    spine.extend((0..3).map(|k| vec![narrow[k], broad[k], narrow[k + 1]]));
    spine.push([vec![narrow[3]], arc(RIM, PI - BACK, PI)].concat());
    let mut sides: Vec<Vec<Vec2>> = Vec::new();
    for (k, seam) in seams.windows(2).enumerate() {
        let mut side = arc(RIM, seam[0], seam[1]);
        side.extend(broad.get(k));
        side.push(narrow[k]);
        side.extend(k.checked_sub(1).map(|k| broad[k]));
        sides.push(side);
    }
    let rim = |a, b| [arc(1.0, a, b), arc(RIM, b, a)].concat();
    let each = (PI - NUCHAL) / MARGINALS as f32;
    sides.extend((0..MARGINALS).map(|k| {
        let a = NUCHAL + each * k as f32;
        rim(a, a + each)
    }));
    let across = |p: &Vec2| v(p.x, -p.y);
    let mut all = vec![rim(-NUCHAL, NUCHAL)];
    all.extend(spine.into_iter().map(|half| {
        // A point on the midline has no twin.
        let twins = half.iter().rev().filter(|p| p.y.abs() > 1e-4).map(across);
        half.iter().copied().chain(twins).collect()
    }));
    all.extend(sides.iter().map(|s| s.iter().map(across).collect()));
    all.extend(sides);
    for outline in &mut all {
        if doubled_area(outline) > 0.0 {
            outline.reverse();
        }
    }
    all
}

/// Each corner of `outline` with the next.
fn edges(outline: &[Vec2]) -> impl Iterator<Item = (Vec2, Vec2)> + '_ {
    let next = outline.iter().cycle().skip(1);
    outline.iter().copied().zip(next.copied())
}

/// Twice the area inside `outline`, below 0 when it runs clockwise.
fn doubled_area(outline: &[Vec2]) -> f32 {
    edges(outline).map(|(a, b)| a.perp_dot(b)).sum()
}

/// `outline` (clockwise) with every side moved `by` inwards.
fn inset(outline: &[Vec2], by: f32) -> Vec<Vec2> {
    let inward: Vec<Vec2> = edges(outline)
        .map(|(a, b)| -(b - a).normalize_or_zero().perp())
        .collect();
    let before = inward.iter().cycle().skip(outline.len() - 1);
    let sides = before.zip(&inward);
    let moved = outline.iter().zip(sides);
    moved
        .map(|(p, (m, n))| p + by * (m + n) / (1.0 + m.dot(*n)))
        .collect()
}

/// The plate inside `outline`, half the `gap` short of it all round.
fn scute(outline: &[Vec2], gap: f32, at: &impl Fn(Vec2) -> Vec3) -> Scute {
    let mut edge = Vec::new();
    for (a, b) in edges(&inset(outline, 0.5 * gap)) {
        let n = (a.distance(b) / STEP).ceil().max(1.0) as usize;
        edge.extend((0..n).map(|k| a.lerp(b, k as f32 / n as f32)));
    }
    let n = edge.len();
    let middle = edge.iter().sum::<Vec2>() / n as f32;
    // Rings from the middle out, so that a broad plate bends with the shell.
    let broad = edge.iter().any(|p| p.distance(middle) > 0.16);
    let rings: &[f32] = if broad { &[0.4, 0.72, 1.0] } else { &[1.0] };
    let mut points = vec![at(middle)];
    for share in rings {
        points.extend(edge.iter().map(|p| at(middle.lerp(*p, *share))));
    }
    let mut triangles = Vec::new();
    for k in 0..n {
        let (a, b) = (1 + k, 1 + (k + 1) % n);
        triangles.push([0, a, b]);
        for ring in 1..rings.len() {
            let [inner, outer] = [n * (ring - 1), n * ring];
            triangles.push([inner + a, outer + a, outer + b]);
            triangles.push([inner + a, outer + b, inner + b]);
        }
    }
    let mut plate = Builder::default();
    plate.add(&points, &triangles);
    Scute {
        plate,
        middle: points[0],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(gap: f32) -> Vec<Scute> {
        scutes(gap, |p| Vec3::new(p.x, 0.0, p.y))
    }

    fn areas(plates: &[Scute]) -> Vec<f32> {
        let area = |[a, b, c]: [Vec3; 3]| 0.5 * (b - a).cross(c - a).y;
        let whole = |s: &Scute| s.plate.faces().map(area).sum();
        plates.iter().map(whole).collect()
    }

    #[test]
    fn a_shell_has_five_plates_down_the_spine_four_a_side_and_a_rim() {
        let plates = flat(0.03);
        let inner = |s: &&Scute| s.middle.length() < RIM;
        let spine = |s: &&Scute| s.middle.z.abs() < 1e-3;
        assert_eq!(plates.iter().filter(inner).filter(spine).count(), 5);
        for side in [-1.0, 1.0] {
            let own = |s: &&Scute| s.middle.z * side > 1e-3;
            assert_eq!(plates.iter().filter(inner).filter(own).count(), 4);
        }
        let rim = plates.iter().filter(|s| s.middle.length() > RIM);
        assert_eq!(rim.count(), 2 * MARGINALS + 1);
    }

    #[test]
    fn the_plates_cover_the_shell_but_for_the_gaps_and_face_up() {
        for triangle in flat(0.03).iter().flat_map(|s| s.plate.faces()) {
            let [a, b, c] = triangle;
            assert!((b - a).cross(c - a).y > -1e-7, "{triangle:?}");
        }
        // Without gaps they leave nothing out and nothing lies under another.
        let whole: f32 = areas(&flat(0.0)).iter().sum();
        assert!((whole - PI).abs() < 0.03, "{whole}");
        let gapped: f32 = areas(&flat(0.03)).iter().sum();
        assert!((0.75..0.93).contains(&(gapped / whole)), "{gapped}");
    }

    #[test]
    fn neighbours_lie_the_gap_apart() {
        let gap = 0.03;
        let plates = flat(gap);
        let nearest = |a: &Scute, b: &Scute| {
            let pairs = a.plate.positions().iter();
            pairs
                .flat_map(|p| b.plate.positions().iter().map(|q| p.distance(*q)))
                .fold(f32::MAX, f32::min)
        };
        for (k, a) in plates.iter().enumerate() {
            let others = plates.iter().enumerate().filter(|(j, _)| *j != k);
            let least = others.map(|(_, b)| nearest(a, b)).fold(f32::MAX, f32::min);
            assert!((0.9 * gap..2.5 * gap).contains(&least), "{k}: {least}");
        }
    }
}

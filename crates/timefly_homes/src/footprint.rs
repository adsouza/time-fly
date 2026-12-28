//! The room for homes in a building drawn from its mapped outline, which can have any plan: the
//! largest rectangle within it with its sides along one of the outline's longest walls. Where a
//! side of the rectangle runs along the outline's own walls it has their windows; the others
//! stand against the rest of the building, which stays shut.

use bevy_math::{Vec2, Vec3};

use crate::cut::Side;
use crate::facade::Rect;
use crate::shell::{Plan, Shell};

/// The least the rectangle measures (m), and the least it covers (m²).
const LEAST_M: f32 = 3.0;
const LEAST_M2: f32 = 24.0;
/// The most corners an outline may have.
const CORNERS: usize = 48;
/// How many of its longest walls the rectangle is tried along.
const WAYS: usize = 4;
/// A wall this near (m) to a side of the rectangle, all along it, is that side's; an open
/// window's frame reaches no farther.
const FLUSH_M: f32 = 0.12;
/// A side needs this much (m) of the outline along it for its windows to be used.
const LEAST_WALL_M: f32 = 1.2;
/// Outside of its walls (m) the rectangle's own sides leave nothing of the building solid.
const SLACK_M: f32 = 0.2;

/// Where the homes fit in an outline.
#[derive(Clone, Debug, PartialEq)]
pub struct Fit {
    /// The middle of the rectangle, and the way of its longer or its shorter sides: its x axis.
    pub mid: Vec2,
    pub along: Vec2,
    pub shell: Shell,
}

impl Fit {
    /// `p` in the rectangle's own axes.
    pub fn own(&self, p: Vec2) -> Vec2 {
        turned(self.along, p - self.mid)
    }

    /// The part of the building that the homes take the place of: the rectangle, and past its
    /// open sides what little of the outline stands out from it.
    pub fn taken(&self) -> Rect {
        let Plan::Block(mut r) = self.shell.plan else {
            return Rect::new(Vec2::ZERO, Vec2::ZERO);
        };
        for side in Side::ALL {
            if self.shell.blind.contains(&side) {
                continue;
            }
            match side {
                Side::Back => r.lo.y -= SLACK_M,
                Side::Right => r.hi.x += SLACK_M,
                Side::Front => r.hi.y += SLACK_M,
                Side::Left => r.lo.x -= SLACK_M,
            }
        }
        r
    }
}

fn turned(along: Vec2, p: Vec2) -> Vec2 {
    Vec2::new(p.dot(along), p.dot(along.perp()))
}

/// The edges of `rings`, end to end.
fn edges(rings: &[Vec<Vec2>]) -> impl Iterator<Item = [Vec2; 2]> {
    rings
        .iter()
        .flat_map(|r| (0..r.len()).map(|i| [r[i], r[(i + 1) % r.len()]]))
}

/// Whether `p` is within the outer ring of `rings` and outside its holes.
pub fn holds(rings: &[Vec<Vec2>], p: Vec2) -> bool {
    let crossed = edges(rings).filter(|[a, b]| {
        (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x)
    });
    crossed.count() % 2 == 1
}

/// Whether the stretch from `a` to `b` has a point in `r`.
fn crosses(a: Vec2, b: Vec2, r: &Rect) -> bool {
    let d = b - a;
    let (mut from, mut to) = (0.0_f32, 1.0_f32);
    for k in 0..2 {
        if d[k].abs() < 1e-6 {
            if a[k] <= r.lo[k] || a[k] >= r.hi[k] {
                return false;
            }
            continue;
        }
        let t = [(r.lo[k] - a[k]) / d[k], (r.hi[k] - a[k]) / d[k]];
        from = from.max(t[0].min(t[1]));
        to = to.min(t[0].max(t[1]));
    }
    from < to
}

/// The largest rectangle within `rings` whose sides run along x and y through their corners.
fn largest(rings: &[Vec<Vec2>]) -> Option<Rect> {
    let marks = |k: usize| {
        let mut all: Vec<f32> = rings.iter().flatten().map(|p| p[k]).collect();
        all.sort_by(f32::total_cmp);
        all.dedup_by(|a, b| (*a - *b).abs() < 0.03);
        all
    };
    let (xs, ys) = (marks(0), marks(1));
    let edges: Vec<[Vec2; 2]> = edges(rings).collect();
    let full = |i: usize, j: usize| {
        let cell = Rect::new([xs[i], ys[j]], [xs[i + 1], ys[j + 1]]);
        let least = cell.size().min_element();
        let within = cell.grown(-0.035_f32.min(least / 4.0));
        holds(rings, cell.mid()) && !edges.iter().any(|&[a, b]| crosses(a, b, &within))
    };
    let (n, m) = (xs.len().checked_sub(1)?, ys.len().checked_sub(1)?);
    let cells: Vec<bool> = (0..n * m).map(|c| full(c % n, c / n)).collect();
    let mut best: Option<(f32, Rect)> = None;
    for low in 0..m {
        let mut whole = vec![true; n];
        for high in low..m {
            let mut from = 0;
            for i in 0..n {
                whole[i] &= cells[high * n + i];
                if !whole[i] {
                    from = i + 1;
                    continue;
                }
                let r = Rect::new([xs[from], ys[low]], [xs[i + 1], ys[high + 1]]);
                let area = r.size().element_product();
                if r.size().min_element() >= LEAST_M && best.is_none_or(|b| area > b.0 + 0.01) {
                    best = Some((area, r));
                }
            }
        }
    }
    best.filter(|b| b.0 >= LEAST_M2).map(|b| b.1)
}

/// Whether enough of the outline runs along `side` of `r`.
fn flush(rings: &[Vec<Vec2>], r: &Rect, side: Side) -> bool {
    let place = |p: Vec2| side.place(Vec3::new(p.x, 0.0, p.y));
    let (at, span) = match side {
        Side::Back => (-r.lo.y, [r.lo.x, r.hi.x]),
        Side::Front => (r.hi.y, [r.lo.x, r.hi.x]),
        Side::Left => (-r.lo.x, [r.lo.y, r.hi.y]),
        Side::Right => (r.hi.x, [r.lo.y, r.hi.y]),
    };
    let along = edges(rings).filter_map(|e| {
        let [(a, out_a), (b, out_b)] = e.map(place);
        let d = b.x - a.x;
        if d.abs() < 0.1 {
            return None;
        }
        // The part of it across from the side, and how far out that is at both ends.
        let ends = [a.x, b.x].map(|x| x.clamp(span[0], span[1]));
        let near = ends.iter().all(|x| {
            let out = out_a + (x - a.x) / d * (out_b - out_a);
            (-0.04..=FLUSH_M).contains(&(out - at))
        });
        near.then(|| (ends[1] - ends[0]).abs())
    });
    along.sum::<f32>() >= LEAST_WALL_M
}

/// The room for homes in the building whose outline is `rings`, the outer one first, and whose
/// walls are `eaves` high (m); `None` where there isn't enough.
pub fn fit(rings: &[Vec<Vec2>], eaves: f32) -> Option<Fit> {
    if !(4..=CORNERS).contains(&rings.iter().map(Vec::len).sum()) {
        return None;
    }
    let mut long: Vec<Vec2> = edges(&rings[..1]).map(|[a, b]| b - a).collect();
    long.sort_by(|a, b| b.length_squared().total_cmp(&a.length_squared()));
    let along = long.iter().take(WAYS).filter_map(|d| d.try_normalize());
    let fits = along.filter_map(|way| along_wall(rings, way, eaves));
    // The more of its sides have windows the better.
    let worth = |f: &(f32, Fit)| f.0 * (5 - f.1.shell.blind.len()) as f32;
    // Along the longest wall unless another is worth more.
    let best = fits.reduce(|a, b| if worth(&b) > worth(&a) + 0.5 { b } else { a });
    best.map(|b| b.1)
}

/// The largest rectangle within `rings` with its sides `along` this way, and how large it is.
fn along_wall(rings: &[Vec<Vec2>], along: Vec2, eaves: f32) -> Option<(f32, Fit)> {
    let own: Vec<Vec<Vec2>> = rings
        .iter()
        .map(|r| r.iter().map(|&p| turned(along, p)).collect())
        .collect();
    let r = largest(&own)?;
    let blind: Vec<Side> = Side::ALL
        .into_iter()
        .filter(|&s| !flush(&own, &r, s))
        .collect();
    if blind.len() == 4 {
        return None;
    }
    let mid = r.mid();
    let fit = Fit {
        mid: along * mid.x + along.perp() * mid.y,
        along,
        shell: Shell {
            plan: Plan::Block(Rect::around(Vec2::ZERO, r.size())),
            ground: None,
            floor: 0.0,
            eaves,
            roof: Vec::new(),
            open: false,
            blind,
            balconies: None,
        },
    };
    Some((r.size().element_product(), fit))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ring(points: &[[f32; 2]], turn: f32) -> Vec<Vec2> {
        let way = Vec2::from_angle(turn);
        let moved = |p: &[f32; 2]| way.rotate(Vec2::from(*p)) + Vec2::new(120.0, -40.0);
        points.iter().map(moved).collect()
    }

    fn size(f: &Fit) -> Vec2 {
        match f.shell.plan {
            Plan::Block(r) => r.size(),
            _ => panic!("no block"),
        }
    }

    #[test]
    fn a_plain_block_is_filled_whatever_way_it_stands() {
        for turn in [0.0, 0.4, 1.9, -2.7] {
            let plain = ring(&[[0.0, 0.0], [14.0, 0.0], [14.0, 9.0], [0.0, 9.0]], turn);
            for rings in [plain.clone(), plain.into_iter().rev().collect()] {
                let f = fit(std::slice::from_ref(&rings), 9.0).unwrap();
                assert!((size(&f) - Vec2::new(14.0, 9.0)).length() < 0.05, "{f:?}");
                assert!(f.shell.blind.is_empty());
                assert!((f.mid - rings.iter().sum::<Vec2>() / 4.0).length() < 0.05);
                assert!(rings.iter().all(|&p| f.taken().holds(f.own(p))));
            }
        }
    }

    #[test]
    fn the_rest_of_an_l_stands_against_a_blind_side() {
        let l = [
            [0.0, 0.0],
            [16.0, 0.0],
            [16.0, 8.0],
            [6.0, 8.0],
            [6.0, 13.0],
            [0.0, 13.0],
        ];
        let f = fit(&[ring(&l, 0.7)], 9.0).unwrap();
        assert!((size(&f) - Vec2::new(16.0, 8.0)).length() < 0.05);
        // A side only part of which is open still has windows there.
        assert!(f.shell.blind.is_empty());
    }

    #[test]
    fn a_wing_beside_a_court_has_windows_to_it() {
        let court = ring(&[[4.0, 4.0], [12.0, 4.0], [12.0, 9.0], [4.0, 9.0]], 0.7);
        let outer = ring(&[[0.0, 0.0], [16.0, 0.0], [16.0, 13.0], [0.0, 13.0]], 0.7);
        let f = fit(&[outer, court], 9.0).unwrap();
        assert!((size(&f) - Vec2::new(16.0, 4.0)).length() < 0.05, "{f:?}");
        assert!(f.shell.blind.is_empty());
    }

    #[test]
    fn a_slanting_wall_is_left_outside() {
        let f = fit(
            &[ring(
                &[[0.0, 0.0], [14.0, 0.0], [14.0, 7.0], [0.0, 10.0]],
                0.2,
            )],
            9.0,
        )
        .unwrap();
        assert!((size(&f) - Vec2::new(14.0, 7.0)).length() < 0.05);
        assert_eq!(f.shell.blind.len(), 1);
        let hut = ring(&[[0.0, 0.0], [5.0, 0.0], [5.0, 2.5], [0.0, 2.5]], 0.2);
        assert_eq!(fit(&[hut], 9.0), None);
    }
}

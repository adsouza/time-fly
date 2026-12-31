//! Curved and pierced walls: thin upright shells along any line in plan, whose heads and
//! openings follow their own curves.
use super::*;
use crate::models::Collider;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

fn v2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// The outline of a round-headed opening `wide` across and `high` to its crown, standing on the
/// panel's own origin.
pub(super) fn arched(wide: f32, high: f32, n: usize) -> Vec<Vec2> {
    let half = wide / 2.;
    let arc = (0..=n).map(|k| {
        let a = PI * k as f32 / n as f32;
        v2(half * a.cos(), high - half + half * a.sin())
    });
    let mut line = vec![v2(-half, 0.), v2(half, 0.)];
    line.extend(arc);
    line.dedup_by(|a, b| a.distance(*b) < 1e-3);
    if line[0].distance(line[line.len() - 1]) < 1e-3 {
        line.pop();
    }
    line
}

/// The ends of a wall, and `n` steps round an arch of `half` its width about `mid`.
pub(super) fn samples([a, b]: [f32; 2], mid: f32, half: f32, n: usize) -> Vec<f32> {
    let arc = (0..=n).map(|k| mid - half * (PI * k as f32 / n as f32).cos());
    let mut us: Vec<f32> = arc.chain([a, b]).collect();
    sort(&mut us);
    us
}

pub(super) fn sort(us: &mut Vec<f32>) {
    us.sort_by(f32::total_cmp);
    us.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
}

/// One stretch of a wall between two samples: its plan at both ends (outer face, inner face) and
/// the heights of its foot and head there.
struct Stretch {
    plan: [[Vec2; 2]; 2],
    foot: [f32; 2],
    head: [f32; 2],
}

impl Stretch {
    fn draw(&self, m: &mut Model, [outer, inner, edge]: [Colour; 3], under: bool) {
        let [a, b] = self.plan;
        let high = (self.head[0] - self.foot[0]).max(self.head[1] - self.foot[1]);
        if high < 1e-3 {
            return;
        }
        let out = (a[0] + b[0] - a[1] - b[1]).normalize_or(Vec2::Y);
        for (side, colour, way) in [(0, outer, out), (1, inner, -out)] {
            let quad = [
                point(a[side], self.foot[0]),
                point(b[side], self.foot[1]),
                point(b[side], self.head[1]),
                point(a[side], self.head[0]),
            ];
            face(m.part(colour), &quad, point(way, 0.));
        }
        let mut level = |y: [f32; 2], up: Vec3| {
            let quad = [
                point(a[0], y[0]),
                point(b[0], y[1]),
                point(b[1], y[1]),
                point(a[1], y[0]),
            ];
            face(m.part(edge), &quad, up);
        };
        level(self.head, Vec3::Y);
        if under {
            level(self.foot, Vec3::NEG_Y);
        }
        let mid = (a[0] + a[1] + b[0] + b[1]) / 4.;
        let thick = (a[0] - a[1]).dot(out).abs().max(0.2);
        let (lo, hi) = (
            (self.foot[0] + self.foot[1]) / 2.,
            (self.head[0] + self.head[1]) / 2.,
        );
        m.colliders.push(Collider {
            shell: None,
            yaw: -out.to_angle(),
            centre: point(mid, (lo + hi) / 2.),
            half: v(
                thick / 2.,
                ((hi - lo) / 2.).max(0.05),
                (a[0] - b[0]).length().max((a[1] - b[1]).length()) / 2.,
            ),
        });
    }
}

/// An upright wall through `us`: `plan(u)` is a point of its outer face and one of its inner,
/// `top(u)` its head and `hole(u)` the foot and head of an opening there. It is painted on its
/// outer face, its inner face and its edges.
pub(super) fn screen(
    m: &mut Model,
    paint: [Colour; 3],
    us: &[f32],
    plan: &dyn Fn(f32) -> [Vec2; 2],
    foot: f32,
    top: &dyn Fn(f32) -> f32,
    hole: &dyn Fn(f32) -> Option<[f32; 2]>,
) {
    let upright = |m: &mut Model, u: f32, [lo, hi]: [f32; 2], toward: f32| {
        let [p, q] = plan(u);
        let way = (plan(u + 0.01 * toward)[0] - plan(u)[0]).normalize_or(Vec2::X);
        if hi - lo > 1e-3 {
            let quad = [point(p, lo), point(q, lo), point(q, hi), point(p, hi)];
            face(m.part(paint[2]), &quad, point(way, 0.));
        }
    };
    for w in us.windows(2) {
        let (a, b) = (w[0], w[1]);
        let near = 1e-3 * (b - a);
        let ends = [plan(a), plan(b)];
        let head = [top(a), top(b)];
        let open = [a + near, b - near].map(hole);
        let [Some(l), Some(r)] = open else {
            let whole = Stretch {
                plan: ends,
                foot: [foot; 2],
                head,
            };
            whole.draw(m, paint, foot > 0.);
            continue;
        };
        let below = Stretch {
            plan: ends,
            foot: [foot; 2],
            head: [l[0], r[0]],
        };
        below.draw(m, paint, false);
        let above = Stretch {
            plan: ends,
            foot: [l[1], r[1]],
            head,
        };
        above.draw(m, paint, true);
        // The opening's sides, where it begins and ends.
        if hole(a - near).is_none() {
            upright(m, a, l, 1.);
        }
        if hole(b + near).is_none() {
            upright(m, b, r, -1.);
        }
    }
    let (first, last) = (us[0], us[us.len() - 1]);
    upright(m, first, [foot, top(first)], -1.);
    upright(m, last, [foot, top(last)], 1.);
}

/// Part of a round skin about `c` from angle `a0` to `a1`, seen from outside or from `within`.
pub(super) fn arc(
    m: &mut Model,
    colour: Colour,
    c: Vec2,
    [a0, a1]: [f32; 2],
    n: usize,
    profile: &[(f32, f32)],
    within: bool,
) {
    let b = m.round_part(colour);
    let at = |k: usize| Vec2::from_angle(a0 + (a1 - a0) * k as f32 / n as f32);
    for w in profile.windows(2) {
        let ((r0, y0), (r1, y1)) = (w[0], w[1]);
        for k in 0..n {
            let (p, q) = (at(k), at(k + 1));
            let mut out = point((p + q).normalize() * (y1 - y0), r0 - r1);
            if within {
                out = -out;
            }
            let mut quad = vec![point(c + p * r0, y0), point(c + q * r0, y0)];
            if r1 > 1e-3 {
                quad.push(point(c + q * r1, y1));
            }
            quad.push(point(c + p * r1, y1));
            face(b, &quad, out);
        }
    }
}

/// Boxes that fill the ring between two radii about `c`, from angle `a0` to `a1`.
pub(super) fn ring(
    m: &mut Model,
    c: Vec2,
    [a0, a1]: [f32; 2],
    n: usize,
    [r_in, r_out]: [f32; 2],
    [y0, y1]: [f32; 2],
) {
    let step = (a1 - a0) / n as f32;
    for k in 0..n {
        let t = a0 + step * (k as f32 + 0.5);
        m.colliders.push(Collider {
            shell: None,
            yaw: -t,
            centre: point(
                c + Vec2::from_angle(t) * (r_in + r_out) / 2.,
                (y0 + y1) / 2.,
            ),
            half: v(
                (r_out - r_in) / 2.,
                (y1 - y0) / 2.,
                r_out * (step.abs() / 2.).tan(),
            ),
        });
    }
}

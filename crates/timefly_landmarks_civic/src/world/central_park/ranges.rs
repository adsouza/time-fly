//! Long houses under one ridge that bend with their plan.
use super::*;

/// A house along a line, `half` its width each side of it.
pub(super) struct Range<'a> {
    pub line: &'a [[f32; 2]],
    pub half: f32,
    pub foot: f32,
    pub eaves: f32,
    pub ridge: f32,
    /// How far its roof stands out over its walls.
    pub over: f32,
}

impl Range<'_> {
    /// The points `out` to one side of the line, mitred where it bends.
    fn side(&self, out: f32) -> Vec<Vec2> {
        let at: Vec<Vec2> = self.line.iter().map(|&p| Vec2::from(p)).collect();
        let last = at.len() - 1;
        (0..=last)
            .map(|i| {
                let before = (at[i] - at[i.saturating_sub(1)]).normalize_or_zero();
                let after = (at[(i + 1).min(last)] - at[i]).normalize_or_zero();
                let along = (before + after).normalize();
                let square = along.perp();
                let part = if i == 0 { after } else { before };
                at[i] + square * out / square.dot(part.perp()).max(0.4)
            })
            .collect()
    }

    /// Its walls and both slopes of its roof, with a gable at each end.
    pub(super) fn draw(&self, s: &mut Site, [wall, roof]: [(Colour, Finish); 2]) {
        let [left, right] = [self.side(-self.half), self.side(self.half)];
        let wide = self.half + self.over;
        let [low, high] = [self.side(-wide), self.side(wide)];
        let mid = self.side(0.);
        let drop = self.eaves - (self.ridge - self.eaves) * self.over / self.half;
        for i in 0..mid.len() - 1 {
            s.with_finish(wall.1, |s| {
                s.polygon(
                    wall.0,
                    &[left[i], left[i + 1], right[i + 1], right[i]],
                    self.foot,
                    self.eaves,
                );
            });
            s.with_finish(roof.1, |s| {
                for edge in [&low, &high] {
                    let quad = [
                        point(edge[i], drop),
                        point(edge[i + 1], drop),
                        point(mid[i + 1], self.ridge),
                        point(mid[i], self.ridge),
                    ];
                    face(s.m.part(roof.0), &quad, Vec3::Y);
                    face(s.m.part(roof.0), &quad, Vec3::NEG_Y);
                }
            });
            let long = mid[i].distance(mid[i + 1]);
            let n = (long / 3.).ceil() as usize;
            for k in 0..n {
                let at = mid[i].lerp(mid[i + 1], (k as f32 + 0.5) / n as f32);
                let up = self.ridge - self.eaves;
                s.m.collide(
                    point(at, self.eaves + 0.25 * up),
                    Vec3::new(2.4 * self.half.min(3.), 0.5 * up, 2.4 * self.half.min(3.)),
                );
                s.m.collide(
                    point(at, self.eaves + 0.7 * up),
                    Vec3::new(self.half, 0.5 * up, self.half),
                );
            }
        }
        for (i, j) in [(0, 1), (mid.len() - 1, mid.len() - 2)] {
            let gable = [
                point(left[i], self.eaves),
                point(right[i], self.eaves),
                point(mid[i], self.ridge - 0.05),
            ];
            let out = point(mid[i] - mid[j], 0.);
            s.with_finish(wall.1, |s| face(s.m.part(wall.0), &gable, out));
        }
    }

    /// Windows along both sides, about `gap` apart.
    pub(super) fn windows(
        &self,
        s: &mut Site,
        [pane, trim]: [Colour; 2],
        gap: f32,
        [w, lo, hi]: [f32; 3],
        head: Head,
    ) {
        if !s.near() {
            return;
        }
        for side in [-1., 1.] {
            for pair in self.side(side * self.half).windows(2) {
                let long = pair[0].distance(pair[1]);
                if long < w + 0.8 {
                    continue;
                }
                let out = (pair[1] - pair[0]).perp().normalize() * side;
                let wall = Wall::new((0.5 * (pair[0] + pair[1])).into(), out.into(), s.lod);
                for u in bays(long - 0.4, ((long / gap) as usize).max(1)) {
                    let hole = Opening::new(u, w, lo, hi, head);
                    wall.pane(s.m.part(pane), hole, 0.03);
                    wall.frame(s.m.part(trim), hole, 0.13, 0.08);
                }
            }
        }
    }
}

impl Range<'_> {
    /// A course of `c` that stands out from the walls from `foot` to `eaves`.
    pub(super) fn band(&self, s: &mut Site, c: Colour) {
        if !s.near() {
            return;
        }
        let mut sides = [self.side(-self.half), self.side(self.half)];
        let last = self.line.len() - 1;
        for (end, next) in [(0, 1), (last, last - 1)] {
            let [a, b] = [end, next].map(|i| Vec2::from(self.line[i]));
            for side in &mut sides {
                side[end] += 0.04 * (a - b).normalize();
            }
        }
        let [left, right] = sides;
        for i in 0..left.len() - 1 {
            let ring = [left[i], left[i + 1], right[i + 1], right[i]];
            prism(s.m.part(c), &ring, self.foot, self.eaves, false);
        }
    }
}

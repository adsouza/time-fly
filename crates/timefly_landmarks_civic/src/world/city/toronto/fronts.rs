//! A wall as it is seen from outside: distances along it from its left end, and out of it.
use super::*;
use timefly_landmarks_kit::interiors::deco_box;

#[derive(Clone, Copy)]
pub(super) struct Front {
    from: Vec2,
    along: Vec2,
    pub(super) long: f32,
}

impl Front {
    /// The wall from `a` to `b`, its left and right ends.
    pub(super) fn new(a: [f32; 2], b: [f32; 2]) -> Self {
        let [a, b] = [Vec2::from(a), Vec2::from(b)];
        Self {
            from: a,
            along: (b - a).normalize(),
            long: a.distance(b),
        }
    }
    pub(super) fn out(&self) -> Vec2 {
        self.along.perp()
    }
    pub(super) fn at(&self, s: f32, off: f32) -> Vec2 {
        self.from + self.along * s + self.out() * off
    }

    /// A flat patch of wall `off` metres proud of it.
    pub(super) fn quad(
        &self,
        s: &mut Site,
        c: Colour,
        [a, b]: [f32; 2],
        [lo, hi]: [f32; 2],
        off: f32,
    ) {
        let [p, q] = [self.at(a, off), self.at(b, off)];
        let corners = [point(p, lo), point(q, lo), point(q, hi), point(p, hi)];
        face(s.m.part(c), &corners, point(self.out(), 0.));
    }

    /// A level strip from `near` to `far` out of the wall.
    pub(super) fn ledge(
        &self,
        s: &mut Site,
        c: Colour,
        [a, b]: [f32; 2],
        [near, far]: [f32; 2],
        y: f32,
    ) {
        let corners =
            [(a, near), (b, near), (b, far), (a, far)].map(|(t, o)| point(self.at(t, o), y));
        face(s.m.part(c), &corners, Vec3::Y);
    }

    /// An opening `off` metres proud of the wall, its head an arch that rises `rise`.
    pub(super) fn arch(
        &self,
        s: &mut Site,
        c: Colour,
        [a, b]: [f32; 2],
        [lo, hi]: [f32; 2],
        rise: f32,
        off: f32,
    ) {
        let bends = s.steps(6, 2, 1);
        let [mid, half] = [(a + b) / 2., (b - a) / 2.];
        let mut ring = vec![point(self.at(a, off), lo), point(self.at(b, off), lo)];
        ring.extend((0..=bends).map(|k| {
            let t = PI * k as f32 / bends as f32;
            point(
                self.at(mid + half * t.cos(), off),
                hi - rise + rise * t.sin(),
            )
        }));
        face(s.m.part(c), &ring, point(self.out(), 0.));
    }

    /// The triangle under a gable's slopes over the whole wall, from `foot` up by `rise`.
    pub(super) fn gable(&self, s: &mut Site, c: Colour, [foot, rise]: [f32; 2], off: f32) {
        let corners = [
            point(self.at(0., off), foot),
            point(self.at(self.long, off), foot),
            point(self.at(self.long / 2., off), foot + rise),
        ];
        face(s.m.part(c), &corners, point(self.out(), 0.));
    }

    fn bounds(&self, [a, b]: [f32; 2], [near, far]: [f32; 2], y: [f32; 2]) -> [Vec3; 2] {
        let [p, q] = [self.at(a, near), self.at(b, far)];
        [point(p.min(q), y[0]), point(p.max(q), y[1])]
    }

    /// A box on a wall that runs along `x` or `z`, from `a` to `b` along it and `near` to `far`
    /// out of it.
    pub(super) fn block(&self, s: &mut Site, c: Colour, run: [f32; 2], out: [f32; 2], y: [f32; 2]) {
        let [lo, hi] = self.bounds(run, out, y);
        deco_box(&mut s.m, c, lo, hi);
    }

    /// Something solid that is drawn in smaller parts.
    pub(super) fn solid(&self, s: &mut Site, run: [f32; 2], out: [f32; 2], y: [f32; 2]) {
        let [lo, hi] = self.bounds(run, out, y);
        s.m.collide((lo + hi) / 2., hi - lo);
    }
}

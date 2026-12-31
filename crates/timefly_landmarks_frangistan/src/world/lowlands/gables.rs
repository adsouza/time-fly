//! The tall narrow houses of Flemish and Brabant towns: a gable to the street that hides the roof
//! behind steps or scrolls, and hardly any wall between the windows.
use super::*;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Gable {
    /// Goes up in steps, like stairs for a cat.
    Stepped,
    /// Curls in on both sides, with an urn on top.
    Scrolled,
    /// A plain triangle of boards.
    Plain,
}

#[derive(Clone, Copy)]
pub(super) struct House {
    pub wall: Colour,
    pub trim: Colour,
    pub roof: Colour,
    pub wide: f32,
    pub deep: f32,
    /// The top of the walls and of the gable.
    pub eaves: f32,
    pub top: f32,
    pub floors: usize,
    pub gable: Gable,
    /// Gold leaf on the capitals, rails and urns.
    pub gilt: bool,
}

impl House {
    /// Builds it with the middle of its front's foot at `at`, looking along `out`.
    pub fn build(&self, s: &mut Site, at: Vec2, out: Vec2) {
        s.placed(at, facing(out), |s| {
            let (w, d) = (self.wide, self.deep);
            s.block(self.wall, [0., -0.5 * d, w, d], 0., self.eaves);
            // The ridge runs back from the street.
            let roof = [0., -0.5 * d - 0.3, w, d - 0.6];
            s.taper(self.roof, roof, self.eaves, self.top - 0.8, [0.1, d - 0.6]);
            self.crown(s);
            self.front(s);
        });
    }

    fn crown(&self, s: &mut Site) {
        let (half, lo, h) = (0.5 * self.wide, self.eaves, self.top - self.eaves);
        match self.gable {
            Gable::Stepped => {
                let n = s.steps(6, 5, 3);
                for k in 0..n {
                    let wide = self.wide * (1. - k as f32 / (n as f32 + 0.4));
                    let y = |k: usize| lo + h * k as f32 / n as f32;
                    s.block(self.wall, [0., -0.35, wide, 0.7], y(k), y(k + 1));
                }
            }
            Gable::Scrolled => {
                const EDGE: [[f32; 2]; 9] = [
                    [1., 0.],
                    [1., 0.1],
                    [0.8, 0.2],
                    [0.7, 0.42],
                    [0.56, 0.5],
                    [0.5, 0.72],
                    [0.34, 0.8],
                    [0.26, 0.92],
                    [0., 1.],
                ];
                let right = EDGE.iter().map(|e| Vec2::new(e[0] * half, e[1] * h));
                let left = EDGE[..8]
                    .iter()
                    .rev()
                    .map(|e| Vec2::new(-e[0] * half, e[1] * h));
                let line: Vec<_> = right.chain(left).collect();
                s.pierced(self.trim, Vec3::new(0., lo, -0.35), Vec2::X, &line, 0.7);
                for (t, a, b) in [(1.6, 0., 0.42), (1.1, 0.42, 0.75), (0.6, 0.75, 1.)] {
                    s.m.collide(
                        Vec3::new(0., lo + 0.5 * (a + b) * h, -0.35),
                        Vec3::new(t * half, (b - a) * h, 0.7),
                    );
                }
                if s.near() {
                    let gay = if self.gilt { GOLD } else { self.trim };
                    let urn = |y: f32| [(0.12, y), (0.34, y + 0.5), (0.1, y + 1.), (0., y + 1.5)];
                    s.post(gay, Vec2::new(0., -0.35), &urn(self.top - 0.1), 6);
                    for side in [-1., 1.] {
                        let p = Vec2::new(side * 0.88 * half, -0.35);
                        s.post(gay, p, &urn(lo + 0.13 * h), 5);
                    }
                }
            }
            Gable::Plain => {
                let line = [Vec2::new(-half, 0.), Vec2::new(half, 0.), Vec2::new(0., h)];
                s.pierced(self.wall, Vec3::new(0., lo, -0.2), Vec2::X, &line, 0.4);
            }
        }
    }

    /// Rows of tall windows with pillars between them, and a door.
    fn front(&self, s: &mut Site) {
        let n = ((self.wide - 0.6) / if s.near() { 1.75 } else { 3.4 })
            .round()
            .max(1.) as usize;
        let tall = self.eaves / self.floors as f32;
        let step = (self.wide - 0.5) / n as f32;
        let gay = if self.gilt { GOLD } else { self.trim };
        for f in 0..self.floors {
            let y = LOW + tall * f as f32;
            for i in 0..n {
                let x = step * (i as f32 + 0.5 - 0.5 * n as f32);
                let door = f == 0 && i == n / 2;
                let (c, foot) = if door {
                    (OAK, y)
                } else {
                    (PANE, y + 0.16 * tall)
                };
                let high = 0.68 * tall - if f == 0 { 0.2 } else { 0. } + y + 0.16 * tall - foot;
                s.light(
                    c,
                    Vec3::new(x, foot, 0.),
                    Vec2::Y,
                    [0.68 * step, high],
                    false,
                );
            }
            if !s.near() {
                continue;
            }
            let top = LOW + tall * (f + 1) as f32 - 0.3;
            if top < self.eaves + 0.2 {
                s.block(self.trim, [0., 0.12, self.wide, 0.5], top - 0.3, top);
            }
            for i in 0..if s.full() && self.gable == Gable::Scrolled {
                n + 1
            } else {
                0
            } {
                let x = (step * (i as f32 - 0.5 * n as f32))
                    .clamp(0.2 - 0.5 * self.wide, 0.5 * self.wide - 0.2);
                let part = s.m.part(self.trim);
                crate::parts::block(
                    part,
                    Vec3::new(x - 0.14, y, 0.),
                    Vec3::new(x + 0.14, top - 0.3, 0.26),
                );
                let part = s.m.part(gay);
                crate::parts::block(
                    part,
                    Vec3::new(x - 0.2, top - 0.75, 0.),
                    Vec3::new(x + 0.2, top - 0.35, 0.34),
                );
            }
        }
        // Windows in the gable.
        let h = self.top - self.eaves;
        if h > 4. {
            let y = self.eaves + 0.12 * h;
            let xs: &[f32] = if self.wide > 6. {
                &[-0.17, 0., 0.17]
            } else {
                &[0.]
            };
            for x in xs {
                s.light(
                    PANE,
                    Vec3::new(x * self.wide, y, 0.),
                    Vec2::Y,
                    [0.12 * self.wide, 0.34 * h],
                    false,
                );
            }
        }
    }
}

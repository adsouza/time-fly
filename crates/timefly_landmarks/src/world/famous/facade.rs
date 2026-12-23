//! What a wall is dressed with: windows, blind arches, frames, cornices, pilasters, pediments,
//! battlements and open arcades, set out along the wall's face. Dressing never collides; the wall
//! behind it does.
use super::*;
use crate::geometry::Builder;

/// The top of an opening.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Head {
    Flat,
    Round,
    Pointed,
}

/// An opening on a wall: its middle along the wall, its width, and its foot and crown (m).
#[derive(Clone, Copy)]
pub(super) struct Opening {
    pub u: f32,
    pub w: f32,
    pub lo: f32,
    pub hi: f32,
    pub head: Head,
}

impl Opening {
    pub fn new(u: f32, w: f32, lo: f32, hi: f32, head: Head) -> Self {
        Opening { u, w, lo, hi, head }
    }

    /// Its outline grown by `t`, from the right of its foot round over its crown to the left.
    fn outline(&self, t: f32, lod: Lod) -> Vec<Vec2> {
        let half = 0.5 * self.w + t;
        let hi = self.hi + t;
        let n = match lod {
            Lod::Full => 4,
            _ => 2,
        };
        let mut right = vec![Vec2::new(half, self.lo)];
        match self.head {
            Head::Flat => right.push(Vec2::new(half, hi)),
            Head::Round => {
                let spring = hi - half;
                right.extend((0..=n).map(|k| {
                    let a = 0.5 * PI * k as f32 / n as f32;
                    Vec2::new(half * a.cos(), spring + half * a.sin())
                }));
            }
            Head::Pointed => {
                // Two arcs struck from the opposite springings: an equilateral arch.
                let spring = hi - half * 3_f32.sqrt();
                right.extend((0..=n).map(|k| {
                    let a = PI / 3. * k as f32 / n as f32;
                    Vec2::new(half * (2. * a.cos() - 1.), spring + 2. * half * a.sin())
                }));
            }
        }
        let left: Vec<Vec2> = right
            .iter()
            .rev()
            .filter(|p| p.x > 1e-3)
            .map(|p| Vec2::new(-p.x, p.y))
            .collect();
        right.extend(left);
        for p in &mut right {
            p.x += self.u;
        }
        right
    }
}

/// An upright wall's face: a point at its middle and the way it faces.
#[derive(Clone, Copy)]
pub(super) struct Wall {
    pub at: Vec2,
    pub out: Vec2,
    pub lod: Lod,
}

impl Wall {
    pub fn new(at: [f32; 2], out: [f32; 2], lod: Lod) -> Self {
        Wall {
            at: at.into(),
            out: Vec2::from(out).normalize(),
            lod,
        }
    }

    /// The face of a round wall of radius `r` about `c` at bearing `a` (from `+x` toward `+z`).
    pub fn round(c: Vec2, r: f32, a: f32, lod: Lod) -> Self {
        let out = Vec2::from_angle(a);
        Wall {
            at: c + out * r,
            out,
            lod,
        }
    }

    /// The four faces of a box `[x, z, w, d]`, each with its length.
    pub fn sides([x, z, w, d]: [f32; 4], lod: Lod) -> [(Wall, f32); 4] {
        [
            (Wall::new([x, z + d / 2.], [0., 1.], lod), w),
            (Wall::new([x, z - d / 2.], [0., -1.], lod), w),
            (Wall::new([x + w / 2., z], [1., 0.], lod), d),
            (Wall::new([x - w / 2., z], [-1., 0.], lod), d),
        ]
    }

    /// The point `u` along the wall (to the right of someone looking at it), `y` up and `proud` of
    /// it.
    pub fn point(&self, u: f32, y: f32, proud: f32) -> Vec3 {
        let along = Vec2::new(self.out.y, -self.out.x);
        point(self.at + along * u + self.out * proud, y)
    }

    fn outward(&self) -> Vec3 {
        point(self.out, 0.)
    }

    /// The opening's pane, `proud` of the wall.
    pub fn pane(&self, b: &mut Builder, o: Opening, proud: f32) {
        let pts: Vec<Vec3> = o
            .outline(0., self.lod)
            .iter()
            .map(|p| self.point(p.x, p.y, proud))
            .collect();
        face(b, &pts, self.outward());
    }

    /// A moulded frame `t` wide round the opening (its foot left open), `proud` of the wall.
    pub fn frame(&self, b: &mut Builder, o: Opening, t: f32, proud: f32) {
        let inner = o.outline(0., self.lod);
        let outer = o.outline(t, self.lod);
        // A pointed head's two outlines have the same number of points, as every head's do.
        for k in 0..inner.len().min(outer.len()) - 1 {
            let [p, q] = [inner[k], inner[k + 1]];
            let [r, s] = [outer[k], outer[k + 1]];
            let at = |p: Vec2, d: f32| self.point(p.x, p.y, d);
            face(
                b,
                &[at(p, proud), at(q, proud), at(s, proud), at(r, proud)],
                self.outward(),
            );
            if self.lod == Lod::Full {
                let mid = Vec2::new(o.u, 0.5 * (o.lo + o.hi));
                let away = at(0.5 * (r + s), 0.) - at(mid, 0.);
                face(b, &[at(r, 0.), at(s, 0.), at(s, proud), at(r, proud)], away);
            }
        }
    }

    /// A box on the wall from `[u0, y0]` to `[u1, y1]`, `proud` of it: a pilaster, a cornice, a
    /// sill, a merlon.
    pub fn rib(&self, b: &mut Builder, [u0, u1]: [f32; 2], [y0, y1]: [f32; 2], proud: f32) {
        self.bar(b, [u0, u1], [y0, y1], [0., proud]);
    }

    /// A box between `near` and `far` off the wall's face.
    pub fn bar(&self, b: &mut Builder, u: [f32; 2], y: [f32; 2], [near, far]: [f32; 2]) {
        let p = |i: usize, j: usize, d: f32| self.point(u[i], y[j], d);
        let out = self.outward();
        let along = p(1, 0, 0.) - p(0, 0, 0.);
        face(
            b,
            &[p(0, 0, far), p(1, 0, far), p(1, 1, far), p(0, 1, far)],
            out,
        );
        face(
            b,
            &[p(0, 1, near), p(1, 1, near), p(1, 1, far), p(0, 1, far)],
            Vec3::Y,
        );
        face(
            b,
            &[p(0, 0, near), p(1, 0, near), p(1, 0, far), p(0, 0, far)],
            Vec3::NEG_Y,
        );
        for (i, dir) in [(0, -along), (1, along)] {
            face(
                b,
                &[p(i, 0, near), p(i, 1, near), p(i, 1, far), p(i, 0, far)],
                dir,
            );
        }
        if near != 0. {
            let back = [p(0, 0, near), p(1, 0, near), p(1, 1, near), p(0, 1, near)];
            face(b, &back, -out);
        }
    }

    /// A triangular pediment `w` wide and `rise` high standing `proud` of the wall at `y`.
    pub fn gable(&self, b: &mut Builder, [u, w]: [f32; 2], [y, rise]: [f32; 2], proud: f32) {
        let foot = [
            self.point(u - w / 2., y, proud),
            self.point(u + w / 2., y, proud),
        ];
        let tip = self.point(u, y + rise, proud);
        let back = self.point(u, y + rise, 0.);
        face(b, &[foot[0], foot[1], tip], self.outward());
        for (i, s) in [(0, -1.), (1, 1.)] {
            let root = self.point(u + s * w / 2., y, 0.);
            face(b, &[foot[i], tip, back, root], Vec3::Y);
        }
        let roots = [self.point(u + w / 2., y, 0.), self.point(u - w / 2., y, 0.)];
        face(b, &[foot[0], foot[1], roots[0], roots[1]], Vec3::NEG_Y);
    }

    /// One bay of an open arcade: the wall over an arch `o`, filling `bay` metres from the arch's
    /// springing up to `top`, `near` to `far` off the face. Its columns are the caller's, and so is
    /// the box that keeps the fly out from behind it, where it has no back.
    pub fn arch(&self, b: &mut Builder, o: Opening, [bay, top]: [f32; 2], [near, far]: [f32; 2]) {
        let line = o.outline(0., self.lod);
        let arc = &line[1..line.len() - 1];
        let half = 0.5 * bay;
        let mut path = vec![Vec2::new(o.u + half, arc[0].y)];
        path.extend_from_slice(arc);
        path.push(Vec2::new(o.u - half, arc[arc.len() - 1].y));
        let out = self.outward();
        for w in path.windows(2) {
            let at = |p: Vec2, d: f32| self.point(p.x, p.y, d);
            let up = |p: Vec2, d: f32| self.point(p.x, top, d);
            let [p, q] = [w[0], w[1]];
            if (p.x - q.x).abs() > 1e-3 {
                face(b, &[at(p, far), at(q, far), up(q, far), up(p, far)], out);
            }
            let mid = Vec2::new(o.u, arc[0].y - 0.1);
            let inward = at(mid, 0.) - at(0.5 * (p + q), 0.);
            face(
                b,
                &[at(p, near), at(q, near), at(q, far), at(p, far)],
                inward,
            );
        }
    }

    /// Merlons `m` wide with gaps between them along `len` metres of wall top.
    pub fn merlons(&self, b: &mut Builder, len: f32, [y, rise]: [f32; 2], m: f32, thick: f32) {
        if self.lod != Lod::Full {
            return;
        }
        for u in bays(len - m, (len / (2. * m)).round().max(1.) as usize) {
            self.bar(b, [u - m / 2., u + m / 2.], [y, y + rise], [-thick, 0.02]);
        }
    }
}

/// The middles of `n` equal bays along `len` metres.
pub(super) fn bays(len: f32, n: usize) -> impl Iterator<Item = f32> + Clone {
    (0..n).map(move |i| len * ((i as f32 + 0.5) / n as f32 - 0.5))
}

/// A slim column from `y0` to `y1` with a capital.
pub(super) fn column(b: &mut Builder, c: Vec2, r: f32, [y0, y1]: [f32; 2], lod: Lod) {
    let n = if lod == Lod::Full { 6 } else { 4 };
    let shaft = [(r, y0), (0.86 * r, y1)];
    crate::parts::lathe_sides(b, c, &shaft, n, PI / n as f32);
    if lod == Lod::Full {
        let half = Vec3::new(1.3 * r, 0., 1.3 * r);
        crate::parts::block(b, point(c, y1 - 1.1 * r) - half, point(c, y1) + half);
    }
}

impl Site<'_> {
    /// Rows of openings on the four sides of a box: `floors` of `(foot, crown, head)`, each side's
    /// windows about `pitch` apart and `w` wide, framed in `trim`.
    pub(super) fn windows(
        &mut self,
        [pane, trim]: [Colour; 2],
        rect: [f32; 4],
        floors: &[(f32, f32, Head)],
        [pitch, w]: [f32; 2],
    ) {
        for (wall, len) in Wall::sides(rect, self.lod) {
            self.window_rows([pane, trim], wall, len, floors, [pitch, w]);
        }
    }

    /// [`Site::windows`] on one wall `len` long.
    pub(super) fn window_rows(
        &mut self,
        [pane, trim]: [Colour; 2],
        wall: Wall,
        len: f32,
        floors: &[(f32, f32, Head)],
        [pitch, w]: [f32; 2],
    ) {
        if !self.near() {
            return;
        }
        let n = (len / pitch).round().max(1.) as usize;
        for &(lo, hi, head) in floors {
            for u in bays(len, n) {
                self.window([pane, trim], wall, Opening::new(u, w, lo, hi, head));
            }
        }
    }

    /// One window: its pane, and close by its frame and sill.
    pub(super) fn window(&mut self, [pane, trim]: [Colour; 2], wall: Wall, o: Opening) {
        if !self.near() {
            return;
        }
        wall.pane(self.m.part(pane), o, 0.05);
        if self.full() {
            let t = (0.14 * o.w).clamp(0.12, 0.4);
            let part = self.m.part(trim);
            wall.frame(part, o, t, 0.16);
            wall.rib(
                part,
                [o.u - o.w / 2. - t, o.u + o.w / 2. + t],
                [o.lo - t, o.lo],
                0.24,
            );
        }
    }

    /// A cornice or string course round a box, from `y0` to `y1` and `proud` of it.
    pub(super) fn course(&mut self, c: Colour, rect: [f32; 4], [y0, y1]: [f32; 2], proud: f32) {
        if !self.near() {
            return;
        }
        let [x, z, w, d] = rect;
        let half = Vec3::new(w / 2. + proud, 0., d / 2. + proud);
        crate::parts::block(
            self.m.part(c),
            Vec3::new(x, y0, z) - half,
            Vec3::new(x, y1, z) + half,
        );
    }

    /// A battlemented wall top round a box.
    pub(super) fn battlements(&mut self, c: Colour, rect: [f32; 4], y: f32, rise: f32) {
        for (wall, len) in Wall::sides(rect, self.lod) {
            wall.merlons(self.m.part(c), len, [y, rise], 1.1, 0.6);
        }
    }

    /// A gabled roof over `[x, z, w, d]`, its ridge along the longer side unless `across`.
    pub(in crate::world) fn gabled(
        &mut self,
        c: Colour,
        [x, z, w, d]: [f32; 4],
        [y, ridge]: [f32; 2],
    ) {
        let cap = if w > d { [w, 0.4] } else { [0.4, d] };
        self.taper(c, [x, z, w, d], y, ridge, cap);
    }

    /// A pyramid or hipped roof whose head is `cap` of its foot.
    pub(super) fn hipped(&mut self, c: Colour, [x, z, w, d]: [f32; 4], [y, top]: [f32; 2]) {
        let m = w.min(d);
        self.taper(c, [x, z, w, d], y, top, [w - m + 0.3, d - m + 0.3]);
    }
}

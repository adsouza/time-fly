//! A long church with its altar toward `+x` and its south side toward `+z`: a nave between aisles,
//! a transept, a choir and a round end with a ring of chapels. Up close it is hollow.
use super::*;

/// The colours of a church, and whether its arches come to a point.
#[derive(Clone, Copy)]
pub(in crate::world) struct Look {
    pub stone: Colour,
    pub inside: Colour,
    pub roof: Colour,
    /// The windows from outside, and two colours of them from inside.
    pub pane: Colour,
    pub glass: [Colour; 2],
    pub pointed: bool,
    /// Whether the glass has pictures in it.
    pub pictures: bool,
}

#[derive(Clone, Copy)]
pub(in crate::world) struct Church {
    pub look: Look,
    /// Where the nave starts, how long a bay is and how many there are.
    pub west: f32,
    pub bay: f32,
    pub bays: usize,
    /// How wide the transept is and how far it reaches from the middle; 0 if there is none.
    pub cross: f32,
    pub arm: f32,
    /// How wide the aisles beside the transept are; 0 if it has none.
    pub wing: f32,
    /// The straight bays beyond the crossing.
    pub choir: usize,
    /// From the middle to the arcade, to the outer wall of the nave, and to that of the choir.
    pub nave: f32,
    pub side: f32,
    pub chevet: f32,
    /// The crown of the arcade, the top of the aisles' walls, the foot of the upper windows, the top
    /// of the upper walls, the crown of the vault and the ridge of the roof.
    pub arcade: f32,
    pub aisle: f32,
    pub sill: f32,
    pub wall: f32,
    pub vault: f32,
    pub ridge: f32,
    /// The sides of the round end; 0 for a flat wall.
    pub facets: usize,
    /// How wide the chapels round it are; 0 if there are none.
    pub chapel: f32,
    /// How many flying arches stand one over another.
    pub flying: usize,
    /// Whether a dark gallery runs over the arcade.
    pub gallery: bool,
    /// A lower, outer aisle: how far its wall is from the middle, and how high.
    pub outer: Option<[f32; 2]>,
}

const THICK: f32 = 1.3;
/// The small pictures in the windows.
const MEDALS: [Colour; 3] = [[222, 178, 78], [64, 132, 98], [206, 196, 214]];

impl Church {
    /// The west and east sides of the crossing, and where the round end starts.
    pub fn stops(&self) -> [f32; 3] {
        let a = self.west + self.bay * self.bays as f32;
        let b = a + self.cross;
        [a, b, b + self.bay * self.choir as f32]
    }

    pub fn build(&self, s: &mut Site) {
        self.body(s);
        let e = self.stops()[2];
        if self.facets == 0 {
            self.flat_end(s, e);
        } else {
            self.round_end(s, e);
        }
    }

    /// The church without its east end, for one that goes on in another style.
    pub fn body(&self, s: &mut Site) {
        self.floor(s);
        let [a, b, e] = self.stops();
        for (x0, n, out) in [
            (self.west, self.bays, self.side),
            (b, self.choir, self.chevet),
        ] {
            if n > 0 {
                self.run(s, [x0, x0 + n as f32 * self.bay], n, out);
            }
        }
        if self.cross > 0. {
            for side in [-1., 1.] {
                s.placed(Vec2::new(0.5 * (a + b), 0.), side * 0.5 * PI, |s| {
                    self.transept(s, -side)
                });
            }
            self.piers(s, [a, b]);
            self.vault(s, [a, b], 1, self.nave);
        }
        let tall = [self.wall, self.ridge];
        if self.cross > 0. {
            // The four roofs meet over the crossing.
            let mid = 0.5 * (a + b);
            let half = 0.5 * self.cross + 1.;
            s.slopes(
                self.look.roof,
                [[self.west - 1., mid], [self.west - 1., mid - half]],
                self.nave + 1.2,
                tall,
            );
            s.slopes(
                self.look.roof,
                [[mid, e], [mid + half, e.max(mid + half + 0.1)]],
                self.nave + 1.2,
                tall,
            );
        } else {
            s.slopes(
                self.look.roof,
                [[self.west - 1., e]; 2],
                self.nave + 1.2,
                tall,
            );
        }
    }

    fn floor(&self, s: &mut Site) {
        let [a, b, e] = self.stops();
        let west = self.west - 1.;
        s.block(
            FLAGS,
            [0.5 * (west + a), 0., a - west, 2. * self.side],
            0.,
            LOW,
        );
        if self.cross > 0. {
            s.block(
                FLAGS,
                [0.5 * (a + b), 0., self.cross, 2. * self.arm],
                0.,
                LOW,
            );
        }
        if self.choir > 0 {
            s.block(FLAGS, [0.5 * (b + e), 0., e - b, 2. * self.chevet], 0., LOW);
        }
        if self.facets > 0 {
            let line: Vec<_> = (0..=self.facets)
                .map(|i| {
                    let turn = PI * (i as f32 / self.facets as f32 - 0.5);
                    let far = self.outer.map_or(self.chevet, |o| o[0]).max(self.nave);
                    Vec2::new(e, 0.) + Vec2::from_angle(turn) * far
                })
                .collect();
            s.polygon(FLAGS, &line, 0., LOW);
        }
    }

    /// The nave or the choir, `n` bays from end to end of `x`, its outer walls at `out`.
    fn run(&self, s: &mut Site, x: [f32; 2], n: usize, out: f32) {
        let l = self.look;
        let mid = 0.5 * (x[0] + x[1]);
        let long = x[1] - x[0];
        if !s.near() {
            s.block(l.stone, [mid, 0., long, 2. * out], 0., self.aisle);
            s.block(
                l.stone,
                [mid, 0., long, 2. * self.nave + THICK],
                0.,
                self.wall,
            );
        }
        for side in [-1., 1.] {
            let way = Vec2::new(0., side);
            for i in 0..n {
                let u = x[0] + self.bay * (i as f32 + 0.5);
                let p = Vec2::new(u, side * self.nave);
                if out <= self.nave {
                    self.bare_side(s, p, way, self.bay);
                    continue;
                }
                if s.near() {
                    self.arcade(s, p, way, self.bay);
                }
                self.upper(s, Vec2::new(u, side * self.nave), way, self.bay);
                self.aisle_wall(s, Vec2::new(u, side * out), way, self.bay);
            }
            if out > self.nave {
                self.lean_to(
                    s,
                    x,
                    [side * self.nave, side * out],
                    [self.sill, self.aisle],
                    self.arcade,
                );
            }
            for i in 0..=n {
                let u = x[0] + self.bay * i as f32;
                self.buttress(s, Vec2::new(u, 0.), way, [self.nave, out]);
            }
            if let Some([far, top]) = self.outer {
                self.low_aisle(s, x, n, side, [out, far, top]);
            }
        }
        self.vault(s, x, n, self.nave);
    }

    /// One bay of the arcade about `p` in a wall that looks along `out`.
    pub fn arcade(&self, s: &mut Site, p: Vec2, out: Vec2, wide: f32) {
        let l = self.look;
        let pier = (0.26 * wide).clamp(1.2, 2.2);
        s.placed(p, facing(out), |s| {
            s.bay(
                l.inside,
                Vec2::ZERO,
                LOW,
                [wide - pier, self.arcade, self.sill],
                [pier, THICK],
                l.pointed,
            );
            if !s.full() {
                return;
            }
            // A dark gallery of small arches, seen from the nave.
            let foot = self.arcade + 0.22 * (self.sill - self.arcade);
            let high = 0.62 * (self.sill - self.arcade);
            for k in -1..=1 {
                if !self.gallery {
                    break;
                }
                let at = Vec3::new(k as f32 * 0.24 * wide, foot, -0.5 * THICK);
                s.light(DARK, at, Vec2::NEG_Y, [0.17 * wide, high], l.pointed);
            }
            // The shaft that runs up to the vault, and the round pier under it.
            let line = [(0.36, LOW), (0.3, self.spring(self.nave))];
            s.post(l.inside, Vec2::new(-0.5 * wide, -0.5 * THICK), &line, 6);
            let line = [
                (0.62 * pier, LOW),
                (0.55 * pier, LOW + 1.),
                (0.55 * pier, self.arcade - 0.5 * (wide - pier)),
            ];
            s.post(l.inside, Vec2::new(-0.5 * wide, 0.), &line, 10);
        });
    }

    /// Where a vault over a space `half` wide on each side starts to curve.
    fn spring(&self, half: f32) -> f32 {
        self.vault - half * if self.look.pointed { 1.2 } else { 1. }
    }

    /// The upper wall over one bay, with its window.
    pub fn upper(&self, s: &mut Site, p: Vec2, out: Vec2, wide: f32) {
        let l = self.look;
        s.placed(p, facing(out), |s| {
            s.block(l.stone, [0., 0., wide, THICK], self.sill, self.wall);
            let high = self.wall - self.sill - 1.6;
            if high < 1. {
                return;
            }
            self.window(
                s,
                Vec3::new(0., self.sill + 0.6, 0.),
                [0.6 * wide, high],
                THICK,
            );
        });
    }

    /// A window through a wall that looks along `+z`, drawn on both faces.
    fn window(&self, s: &mut Site, at: Vec3, [wide, high]: [f32; 2], thick: f32) {
        let l = self.look;
        s.light(
            l.pane,
            at + Vec3::Z * 0.5 * thick,
            Vec2::Y,
            [wide, high],
            l.pointed,
        );
        if !s.near() {
            return;
        }
        let back = at - Vec3::Z * 0.5 * thick;
        if !s.full() || !l.pointed || wide < 2. {
            s.light(l.glass[0], back, Vec2::NEG_Y, [wide, high], l.pointed);
            return;
        }
        // Two lights and a round one over them, in stone.
        s.light(l.glass[0], back, Vec2::NEG_Y, [wide, high], true);
        for k in [-1., 1.] {
            let foot = back + Vec3::new(0.25 * k * wide, 0.4, -0.04);
            s.light(
                l.glass[1],
                foot,
                Vec2::NEG_Y,
                [0.34 * wide, 0.62 * high],
                true,
            );
            for i in 0..if l.pictures { 4 } else { 0 } {
                let up = Vec3::Y * high * (0.09 + 0.13 * i as f32);
                s.medal(
                    MEDALS[i % 3],
                    foot + up - Vec3::Z * 0.09,
                    Vec2::NEG_Y,
                    0.12 * wide,
                );
            }
        }
        for z in [0.5 * thick + 0.08, -0.5 * thick - 0.12] {
            let p = |x: f32, y: f32| at + Vec3::new(x * wide, y * high, z);
            s.rod(l.stone, p(0., 0.), p(0., 0.64), 0.12);
            s.rod(l.stone, p(0., 0.62), p(-0.26, 0.76), 0.1);
            s.rod(l.stone, p(0., 0.62), p(0.26, 0.76), 0.1);
        }
    }

    /// One bay of the aisle's outer wall. A lower aisle beyond it opens through it.
    fn aisle_wall(&self, s: &mut Site, p: Vec2, out: Vec2, wide: f32) {
        let l = self.look;
        s.placed(p, facing(out), |s| {
            let foot = match self.outer {
                Some([_, top]) if s.near() => {
                    let pier = 0.3 * wide;
                    s.bay(
                        l.inside,
                        Vec2::ZERO,
                        LOW,
                        [wide - pier, top - 1.6, top + 1.4],
                        [pier, THICK],
                        l.pointed,
                    );
                    top + 1.4
                }
                Some([_, top]) => top + 1.4,
                None => 0.,
            };
            s.block(l.stone, [0., 0., wide, THICK], foot, self.aisle);
            let sill = foot.max(LOW) + if foot > 0. { 0.6 } else { 0.24 * self.aisle };
            let high = self.aisle - sill - 1.4;
            self.window(s, Vec3::new(0., sill, 0.), [0.52 * wide, high], THICK);
        });
    }

    fn low_aisle(
        &self,
        s: &mut Site,
        x: [f32; 2],
        n: usize,
        side: f32,
        [near, far, top]: [f32; 3],
    ) {
        let l = self.look;
        let long = x[1] - x[0];
        s.block(
            l.stone,
            [0.5 * (x[0] + x[1]), side * far, long, THICK],
            0.,
            top,
        );
        for i in 0..n {
            let at = Vec2::new(x[0] + self.bay * (i as f32 + 0.5), side * far);
            s.placed(at, facing(Vec2::new(0., side)), |s| {
                self.window(
                    s,
                    Vec3::new(0., 2.6, 0.),
                    [0.5 * self.bay, top - 3.6],
                    THICK,
                );
            });
        }
        s.block(
            FLAGS,
            [
                0.5 * (x[0] + x[1]),
                side * 0.5 * (near + far),
                long,
                far - near,
            ],
            0.,
            LOW,
        );
        self.lean_to(s, x, [side * near, side * far], [top + 1.3, top], top - 1.4);
    }

    /// A roof that leans from one wall to a lower one, `z` out, with a ceiling under it.
    fn lean_to(&self, s: &mut Site, [x0, x1]: [f32; 2], z: [f32; 2], y: [f32; 2], under: f32) {
        let quad = |d: f32| {
            [(x0, 0), (x1, 0), (x1, 1), (x0, 1)].map(|(x, i)| Vec3::new(x, y[i] + d, z[i]))
        };
        face(s.m.part(self.look.roof), &quad(0.), Vec3::Y);
        if !s.near() {
            return;
        }
        let at = [
            0.5 * (x0 + x1),
            0.5 * (z[0] + z[1]),
            x1 - x0,
            (z[1] - z[0]).abs(),
        ];
        s.block(self.look.inside, at, under + 0.3, under + 0.7);
        for t in [0.25, 0.75] {
            let p = Vec3::new(
                at[0],
                y[0] + (y[1] - y[0]) * t - 0.2,
                z[0] + (z[1] - z[0]) * t,
            );
            s.m.collide(
                p,
                Vec3::new(at[2], 0.5 * (y[0] - y[1]).abs() + 0.3, 0.5 * at[3]),
            );
        }
    }

    /// A buttress beside the outer wall and the arches that fly from it. `p` is on the middle line
    /// and `[from, to]` how far out the upper and the outer walls stand.
    pub fn buttress(&self, s: &mut Site, p: Vec2, out: Vec2, [from, to]: [f32; 2]) {
        let l = self.look;
        let to = self.outer.map_or(to, |o| o[0]);
        let thick = 0.17 * self.bay + 0.3;
        let deep = if self.flying > 0 { 2.6 } else { 1.3 };
        let base = to + 0.5 * THICK;
        let top = if to - from < 3. {
            0.8 * self.wall
        } else if self.flying > 0 {
            self.sill + 0.45 * (self.wall - self.sill)
        } else {
            self.aisle - 0.8
        };
        s.placed(p, facing(out), |s| {
            if self.flying == 0 || to - from < 3. {
                s.block(l.stone, [0., base + 0.5 * deep, thick, deep], 0., top);
                let cap = [thick, 0.4];
                s.taper(
                    l.stone,
                    [0., base + 0.5 * deep, thick, deep],
                    top,
                    top + 0.7,
                    cap,
                );
                return;
            }
            // The pier stands on the outer wall and steps back once.
            let (inner, outer) = (base - 1.6, base + deep);
            let step = 0.62 * top;
            let mid = 0.5 * (inner + outer);
            s.block(l.stone, [0., mid, thick, outer - inner], 0., step);
            let back = outer - 0.9;
            s.block(
                l.stone,
                [0., 0.5 * (inner + back), thick, back - inner],
                step,
                top,
            );
            s.taper(
                l.stone,
                [0., 0.5 * (inner + back), thick, thick],
                top,
                top + 0.17 * self.wall,
                [0., 0.],
            );
            for k in 0..self.flying {
                let high = self.wall - 2. - k as f32 * 0.42 * (self.wall - self.sill);
                let low =
                    (top - 1. - k as f32 * 0.42 * (self.wall - self.sill)).max(self.aisle + 1.);
                self.flyer(s, [from + 0.5 * THICK, inner], [high, low], 0.62 * thick);
            }
        });
    }

    /// An arch from a pier at `z[1]` up to the wall at `z[0]`.
    fn flyer(&self, s: &mut Site, z: [f32; 2], [high, low]: [f32; 2], thick: f32) {
        let long = z[1] - z[0];
        let n = s.steps(4, 2, 1);
        let mut line = vec![Vec2::new(z[0], high), Vec2::new(z[1], low)];
        for i in 0..=n {
            let t = i as f32 / n as f32;
            // A quarter of an arch, steep at the pier and level at the wall.
            let drop = 1. - (1. - (1. - t).powi(2)).max(0.).sqrt();
            line.push(Vec2::new(
                z[1] - long * t,
                high - 1.3 - (high - low + 1.2) * drop,
            ));
        }
        line.pop();
        line.push(Vec2::new(z[0], high - 1.3));
        s.fin(self.look.stone, Vec2::ZERO, Vec2::Y, &line, thick);
        for t in [0.17, 0.5, 0.83] {
            let y = high + (low - high) * t;
            s.m.collide(
                Vec3::new(0., y - 0.7, z[0] + long * t),
                Vec3::new(thick, 1.8, long / 3.),
            );
        }
    }

    /// The four piers of the crossing.
    fn piers(&self, s: &mut Site, x: [f32; 2]) {
        if !s.near() {
            return;
        }
        let r = 0.11 * self.cross + 0.3;
        for x in x {
            for z in [-self.nave, self.nave] {
                let line = [(1.15 * r, LOW), (r, LOW + 1.2), (r, self.spring(self.nave))];
                s.post(self.look.inside, Vec2::new(x, z), &line, s.steps(12, 8, 4));
                s.block(
                    self.look.inside,
                    [x, z, 1.4 * r, 1.4 * r],
                    self.spring(self.nave),
                    self.wall - 0.4,
                );
            }
        }
    }

    /// How high a vault over a space `half` wide on each side is at the share `t` of the way out.
    fn curve(&self, half: f32, t: f32) -> f32 {
        let spring = self.spring(half);
        let t = t.abs().min(1.);
        let shape = if self.look.pointed {
            (1. - t.powf(1.45)).max(0.).powf(0.72)
        } else {
            (1. - t * t).max(0.).sqrt()
        };
        spring + (self.vault - spring) * shape
    }

    /// How high the vault of the nave is `z` from its middle.
    pub fn crown(&self, z: f32) -> f32 {
        self.curve(self.nave, z / self.nave)
    }

    /// The vaults over `n` bays between `x`, `half` out from the middle on each side.
    pub fn vault(&self, s: &mut Site, [x0, x1]: [f32; 2], n: usize, half: f32) {
        if !s.near() {
            return;
        }
        let l = self.look;
        let curve = |t: f32| self.curve(half, t);
        // Where the walls are lower than the crown, the vault is one long tunnel.
        let groin = n == 1 || (l.pointed && self.wall >= self.vault - 0.5);
        let k = s.steps(6, 3, 1);
        let bay = (x1 - x0) / n as f32;
        let part = s.m.round_part(l.inside);
        for i in 0..n {
            let mid = x0 + bay * (i as f32 + 0.5);
            let at = |a: usize, b: usize| {
                let (u, v) = (2. * a as f32 / k as f32 - 1., 2. * b as f32 / k as f32 - 1.);
                let y = if groin {
                    curve(u).max(curve(v))
                } else {
                    curve(v)
                };
                Vec3::new(mid + 0.5 * bay * u, y, half * v)
            };
            for a in 0..k {
                for b in 0..k {
                    let q = [at(a, b), at(a + 1, b), at(a + 1, b + 1), at(a, b + 1)];
                    // Fold each cell along the groin.
                    let across = (2 * a + 1 < k) == (2 * b + 1 < k);
                    let tris = if across {
                        [[0, 1, 2], [0, 2, 3]]
                    } else {
                        [[0, 1, 3], [1, 2, 3]]
                    };
                    for t in tris {
                        face(part, &t.map(|i: usize| q[i]), Vec3::NEG_Y);
                    }
                }
            }
        }
        for (t, wide) in [
            (0., 0.7),
            (0.6, 0.5),
            (-0.6, 0.5),
            (0.92, 0.2),
            (-0.92, 0.2),
        ] {
            let y = curve(t) + 0.3;
            s.m.collide(
                Vec3::new(0.5 * (x0 + x1), y, half * t),
                Vec3::new(x1 - x0, 0.5, half * wide),
            );
        }
        if !s.full() {
            return;
        }
        let m = 6;
        for i in 0..=n {
            let x = x0 + bay * i as f32;
            for b in 0..m {
                let p = |b: usize| {
                    let v = 2. * b as f32 / m as f32 - 1.;
                    Vec3::new(x, curve(v) - 0.12, half * v)
                };
                s.rod(l.stone, p(b), p(b + 1), 0.24);
            }
            if i == n || !groin {
                continue;
            }
            for turn in [-1., 1.] {
                for b in 0..m {
                    let p = |b: usize| {
                        let v = 2. * b as f32 / m as f32 - 1.;
                        Vec3::new(x + 0.5 * bay * (1. + v), curve(v) - 0.1, turn * half * v)
                    };
                    s.rod(l.stone, p(b), p(b + 1), 0.15);
                }
            }
        }
    }

    /// One arm of the transept, reaching along `+x` from the middle of the crossing. `east` is the
    /// sign of its altar side along `z`.
    fn transept(&self, s: &mut Site, east: f32) {
        let l = self.look;
        let half = 0.5 * self.cross;
        let end = self.arm;
        let long = end - self.nave;
        if !s.near() {
            s.block(
                l.stone,
                [0.5 * end, 0., end, self.cross + THICK],
                0.,
                self.wall,
            );
        }
        let arches = if self.wing > 0. {
            ((long / self.bay).round() as usize).max(1)
        } else {
            1
        };
        for side in [-1., 1.] {
            let out = Vec2::new(0., side);
            // The aisles of the nave open into the west side, those of the choir into the east.
            let aisles = if side == east { self.chevet } else { self.side };
            let open = if self.wing > 0. {
                long
            } else {
                (aisles - self.nave).max(0.)
            };
            let shut = (long - open).max(0.);
            if s.near() {
                for i in 0..if open > 0. { arches } else { 0 } {
                    let wide = open / arches as f32;
                    self.arcade(
                        s,
                        Vec2::new(self.nave + wide * (i as f32 + 0.5), side * half),
                        out,
                        wide,
                    );
                }
                if shut > 0.4 {
                    let at = Vec2::new(end - 0.5 * shut, side * half);
                    s.placed(at, facing(out), |s| {
                        s.block(l.stone, [0., 0., shut, THICK], 0., self.sill);
                        if shut > 3. {
                            self.window(
                                s,
                                Vec3::new(0., 0.2 * self.aisle, 0.),
                                [0.5 * shut, 0.6 * self.aisle],
                                THICK,
                            );
                        }
                    });
                }
            }
            if self.wing > 0. {
                self.side_wing(s, [end - long, end], side, [half, half + self.wing]);
            }
            let n = ((long / self.bay).round() as usize).max(1);
            for i in 0..n {
                let wide = long / n as f32;
                self.upper(
                    s,
                    Vec2::new(self.nave + wide * (i as f32 + 0.5), side * half),
                    out,
                    wide,
                );
            }
            // The corner of the end wall.
            s.block(
                l.stone,
                [end + 0.4, side * (half - 0.2), 2.6, 2.4],
                0.,
                self.wall + 1.,
            );
            s.taper(
                l.stone,
                [end + 0.4, side * (half - 0.2), 2.6, 2.4],
                self.wall + 1.,
                self.wall + 0.22 * self.wall,
                [0., 0.],
            );
        }
        self.end_wall(s, end, half);
        s.slopes(
            l.roof,
            [[0., end], [self.nave + 1.2, end]],
            half + 1.,
            [self.wall, self.ridge],
        );
        self.vault(
            s,
            [self.nave, end - 0.5 * THICK],
            (long / self.bay).round().max(1.) as usize,
            half,
        );
    }

    /// The aisle beside an arm of the transept, between `x`, from `z[0]` out to `z[1]`.
    fn side_wing(&self, s: &mut Site, x: [f32; 2], side: f32, z: [f32; 2]) {
        let l = self.look;
        let from = (self.side.min(self.chevet) - THICK).max(x[0]);
        let (long, mid) = (x[1] - from, 0.5 * (x[1] + from));
        let wide = z[1] - z[0];
        s.block(
            FLAGS,
            [mid, side * 0.5 * (z[0] + z[1]), long, wide],
            0.,
            LOW,
        );
        s.placed(
            Vec2::new(mid, side * z[1]),
            facing(Vec2::new(0., side)),
            |s| {
                s.block(l.stone, [0., 0., long, THICK], 0., self.aisle);
                let n = ((long / self.bay).round() as usize).max(1);
                for i in 0..n {
                    let u = long * ((i as f32 + 0.5) / n as f32 - 0.5);
                    self.window(
                        s,
                        Vec3::new(u, 0.24 * self.aisle, 0.),
                        [0.5 * self.bay, 0.76 * self.aisle - 1.4],
                        THICK,
                    );
                }
            },
        );
        let at = Vec2::new(x[1], side * 0.5 * (z[0] + z[1]));
        s.placed(at, -0.5 * PI, |s| {
            s.block(l.stone, [0., 0., wide, THICK], 0., self.aisle);
            self.window(
                s,
                Vec3::new(0., 0.24 * self.aisle, 0.),
                [0.4 * wide, 0.76 * self.aisle - 1.4],
                THICK,
            );
        });
        self.lean_to(
            s,
            [from, x[1]],
            [side * z[0], side * z[1]],
            [self.sill, self.aisle],
            self.arcade,
        );
        let q = Vec2::new(x[1] + 0.6, side * (z[1] + 0.3));
        s.block(l.stone, [q.x, q.y, 2., 2.], 0., self.aisle + 2.);
        s.taper(
            l.stone,
            [q.x, q.y, 2., 2.],
            self.aisle + 2.,
            self.aisle + 7.,
            [0., 0.],
        );
    }

    /// The end of the transept: a door, a rose window or tall windows, and a gable.
    fn end_wall(&self, s: &mut Site, end: f32, half: f32) {
        let l = self.look;
        s.placed(Vec2::new(end, 0.), -0.5 * PI, |s| {
            let wide = 2. * half;
            let door = [0.3 * wide, 0.5 * self.arcade, 0.72 * self.arcade];
            if s.near() {
                s.bay(
                    l.stone,
                    Vec2::ZERO,
                    0.,
                    door,
                    [wide - door[0], THICK],
                    l.pointed,
                );
                s.block(l.stone, [0., 0., wide, THICK], door[2], self.wall);
            }
            s.light(
                DARK,
                Vec3::new(0., LOW, -0.1),
                Vec2::Y,
                [door[0] - 0.2, door[1] - 0.2],
                l.pointed,
            );
            for k in [-1., 1.] {
                let at = Vec3::new(k * 0.3 * wide, LOW, 0.5 * THICK);
                s.light(DARK, at, Vec2::Y, [0.17 * wide, 0.8 * door[1]], l.pointed);
            }
            let r = (0.36 * wide).min(0.42 * (self.wall - door[2]));
            let y = self.wall - 1.5 - r;
            for d in [1., -1.] {
                let out = Vec2::Y * d;
                let glass = if d > 0. { [l.pane; 2] } else { l.glass };
                if l.pointed {
                    s.round_window(l.stone, glass, Vec3::new(0., y, d * 0.5 * THICK), out, r);
                } else {
                    for k in [-1., 1.] {
                        let at = Vec3::new(k * 0.22 * wide, self.sill, d * 0.5 * THICK);
                        s.light(
                            glass[0],
                            at,
                            out,
                            [0.14 * wide, self.wall - self.sill - 2.],
                            false,
                        );
                    }
                }
            }
            if l.pointed && s.near() {
                let n = 5;
                for i in 0..n {
                    let x = wide * 0.76 * ((i as f32 + 0.5) / n as f32 - 0.5);
                    let high = y - r - door[2] - 1.2;
                    if high > 2. {
                        for d in [1., -1.] {
                            let c = if d > 0. { l.pane } else { l.glass[i % 2] };
                            s.light(
                                c,
                                Vec3::new(x, door[2] + 0.6, d * 0.5 * THICK),
                                Vec2::Y * d,
                                [0.11 * wide, high],
                                true,
                            );
                        }
                    }
                }
            }
        });
        s.roof_end(
            l.stone,
            end,
            half + 0.8,
            [self.wall, self.ridge + 0.6],
            THICK,
        );
    }

    fn flat_end(&self, s: &mut Site, e: f32) {
        let l = self.look;
        s.placed(Vec2::new(e, 0.), -0.5 * PI, |s| {
            s.block(
                l.stone,
                [0., 0., 2. * self.nave + THICK, THICK],
                0.,
                self.wall,
            );
            for (y, high) in [
                (0.2 * self.wall, 0.3 * self.wall),
                (0.58 * self.wall, 0.28 * self.wall),
            ] {
                for k in [-1., 0., 1.] {
                    self.window(
                        s,
                        Vec3::new(k * 0.52 * self.nave, y, 0.),
                        [0.26 * self.nave, high],
                        THICK,
                    );
                }
            }
        });
        s.roof_end(
            l.stone,
            e,
            self.nave + 0.8,
            [self.wall, self.ridge + 0.4],
            THICK,
        );
    }

    /// The round end about `x = e`, with a way round behind its arcade.
    fn round_end(&self, s: &mut Site, e: f32) {
        let l = self.look;
        let n = self.facets;
        let mid = Vec2::new(e, 0.);
        let turn = |i: f32| Vec2::from_angle(PI * (i / n as f32 - 0.5));
        let share = (0.5 * PI / n as f32).tan() * 2.;
        for i in 0..n {
            let out = turn(i as f32 + 0.5);
            let flat = (0.5 * PI / n as f32).cos();
            let at = |r: f32| mid + out * r * flat;
            let wide = |r: f32| share * r * flat;
            let (p, w) = (at(self.nave), wide(self.nave) + 0.3);
            if s.near() && self.chevet > self.nave {
                self.arcade(s, p, out, w);
            } else if i == 0 && !s.near() {
                s.block(
                    l.stone,
                    [e + 0.25 * self.nave, 0., 0.9 * self.nave, 1.5 * self.nave],
                    0.,
                    self.wall,
                );
            }
            if self.chevet <= self.nave {
                self.bare_side(s, p, out, w);
                self.ring_roofs(s, mid, [turn(i as f32), turn(i as f32 + 1.)]);
                continue;
            }
            self.upper(s, p, out, w);
            if let Some([far, top]) = self.outer {
                self.low_ring(
                    s,
                    mid,
                    [turn(i as f32), turn(i as f32 + 1.)],
                    [self.chevet, far, top],
                );
                self.aisle_wall(s, at(self.chevet), out, wide(self.chevet) + 0.3);
                self.ring_roofs(s, mid, [turn(i as f32), turn(i as f32 + 1.)]);
                continue;
            }
            self.chapel_side(s, at(self.chevet), out, wide(self.chevet) + 0.4);
            let ring = [turn(i as f32), turn(i as f32 + 1.)];
            self.ring_roofs(s, mid, ring);
        }
        for i in 0..=n {
            self.buttress(
                s,
                mid,
                turn(i as f32),
                [self.nave, self.chevet.max(self.nave)],
            );
        }
    }

    /// One side of a round end that has no way round it: a wall from the ground to the roof.
    fn bare_side(&self, s: &mut Site, p: Vec2, out: Vec2, wide: f32) {
        let l = self.look;
        s.placed(p, facing(out), |s| {
            s.block(l.stone, [0., 0., wide, THICK], 0., self.wall);
            let foot = 0.34 * self.wall;
            self.window(
                s,
                Vec3::new(0., foot, 0.),
                [0.56 * wide, 0.6 * self.wall - 1.],
                THICK,
            );
        });
    }

    /// One side of the lower way round, between two lines out from the middle.
    fn low_ring(&self, s: &mut Site, mid: Vec2, ring: [Vec2; 2], [near, far, top]: [f32; 3]) {
        let l = self.look;
        let p = mid + (ring[0] + ring[1]) * 0.5 * far;
        let out = (ring[0] + ring[1]).normalize();
        let wide = (ring[1] - ring[0]).length() * far + 0.4;
        s.placed(p, facing(out), |s| {
            s.block(l.stone, [0., 0., wide, THICK], 0., top);
            for k in [-0.3, 0.3] {
                self.window(
                    s,
                    Vec3::new(k * wide, 2.6, 0.),
                    [0.22 * wide, top - 3.6],
                    THICK,
                );
            }
            if self.chapel > 0. {
                let cap = [
                    (0.8 * self.chapel, 0.),
                    (0.8 * self.chapel, top - 1.5),
                    (0., top + 3.),
                ];
                s.post(l.stone, Vec2::new(0., 0.6), &cap, s.steps(10, 8, 5));
            }
        });
        let at = |i: usize, r: f32, y: f32| point(mid + ring[i] * r, y);
        let quad = |a: f32, b: f32| [at(0, near, a), at(1, near, a), at(1, far, b), at(0, far, b)];
        face(s.m.part(l.roof), &quad(top + 1.3, top), Vec3::Y);
        if s.near() {
            face(s.m.part(l.inside), &quad(top - 1., top - 1.), Vec3::NEG_Y);
            let size = Vec3::new(far - near, 1.2, far - near);
            s.m.collide(point(mid + out * 0.5 * (near + far), top), size);
        }
    }

    /// One side of the outer wall round the end, with or without a chapel.
    fn chapel_side(&self, s: &mut Site, p: Vec2, out: Vec2, wide: f32) {
        let l = self.look;
        if self.chapel <= 0. {
            self.aisle_wall(s, p, out, wide);
            return;
        }
        let r = self.chapel;
        let top = self.aisle - 1.;
        s.placed(p, facing(out), |s| {
            if s.near() {
                let pier = (wide - 1.5 * r).max(1.2);
                s.bay(
                    l.inside,
                    Vec2::ZERO,
                    LOW,
                    [wide - pier, self.arcade.min(top - 1.), self.aisle],
                    [pier, THICK],
                    l.pointed,
                );
            } else {
                s.block(l.stone, [0., 0., wide, THICK], 0., self.aisle);
            }
            // Five sides of a chapel, each with a window.
            let m = 5;
            let half = PI / m as f32 * 0.5;
            for k in 0..m {
                let out = Vec2::from_angle(PI * (k as f32 + 0.5) / m as f32);
                let at = Vec2::new(0., 0.35 * r) + out * r * half.cos();
                s.placed(at, facing(out), |s| {
                    let w = 2. * r * half.sin() + 0.2;
                    s.block(l.stone, [0., 0., w, 0.8], 0., top);
                    self.window(s, Vec3::new(0., 0.3 * top, 0.), [0.5 * w, 0.52 * top], 0.8);
                });
            }
            let cap = [(1.12 * r, top), (0., top + 0.62 * r)];
            s.post(l.roof, Vec2::new(0., 0.35 * r), &cap, s.steps(10, 10, 6));
            s.block(FLAGS, [0., 0.5 * r, 1.7 * r, 1.4 * r], 0., LOW);
        });
    }

    /// The roofs over one side of the way round, and over the altar, and the vault under them.
    pub fn ring_roofs(&self, s: &mut Site, mid: Vec2, ring: [Vec2; 2]) {
        let l = self.look;
        let at = |i: usize, r: f32, y: f32| point(mid + ring[i] * r, y);
        let quad = |[r0, y0]: [f32; 2], [r1, y1]: [f32; 2]| {
            [at(0, r0, y0), at(1, r0, y0), at(1, r1, y1), at(0, r1, y1)]
        };
        let way = self.chevet > self.nave;
        if way {
            face(
                s.m.part(l.roof),
                &quad([self.nave, self.sill], [self.chevet, self.aisle]),
                Vec3::Y,
            );
        }
        face(
            s.m.part(l.roof),
            &[
                point(mid, self.ridge),
                at(0, self.nave + 1.2, self.wall),
                at(1, self.nave + 1.2, self.wall),
            ],
            Vec3::Y,
        );
        if s.near() {
            if way {
                let y = self.arcade + 0.3;
                face(
                    s.m.part(l.inside),
                    &quad([self.nave, y], [self.chevet, y]),
                    Vec3::NEG_Y,
                );
            }
            let spring = self.spring(self.nave);
            let line = [(1., 0.), (0.72, 0.66), (0.36, 0.93), (0., 1.)]
                .map(|(r, h): (f32, f32)| [self.nave * r, spring + h * (self.vault - spring)]);
            for w in line.windows(2) {
                if w[1][0] <= 0. {
                    let tri = [
                        at(0, w[0][0], w[0][1]),
                        at(1, w[0][0], w[0][1]),
                        point(mid, w[1][1]),
                    ];
                    face(s.m.part(l.inside), &tri, Vec3::NEG_Y);
                } else {
                    face(s.m.part(l.inside), &quad(w[0], w[1]), Vec3::NEG_Y);
                }
            }
        }
        let out = (ring[0] + ring[1]).normalize();
        let span = |r: f32| Vec2::splat(0.9 * (ring[0] - ring[1]).length() * r);
        for (r, y, h) in [
            (
                0.5 * (self.nave + self.chevet),
                0.5 * (self.sill + self.aisle),
                1.6,
            ),
            (
                0.7 * self.nave,
                self.wall + 0.3 * (self.ridge - self.wall),
                1.6,
            ),
            (
                0.35 * self.nave,
                self.wall + 0.62 * (self.ridge - self.wall),
                1.6,
            ),
        ] {
            if !way && r > self.nave {
                continue;
            }
            let size = span(r).min(Vec2::splat((self.chevet - self.nave).max(0.) + 3.));
            s.m.collide(point(mid + out * r, y - 0.8), Vec3::new(size.x, h, size.y));
        }
    }
}

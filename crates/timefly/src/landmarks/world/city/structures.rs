use super::*;

impl Site<'_> {
    pub(super) fn bowl(&mut self, c: Colour, [x, z, w, d]: [f32; 4], a: f32, b: f32) {
        let n = self.steps(48, 24, 12);
        let pos = |i: usize, r: f32| Vec2::new(x, z) + radial(i, n) * Vec2::new(w, d) * r;
        self.oval(GRASS, [x, z, w * 0.86, d * 0.86], a, a + 0.74);
        for i in 0..n {
            let wedge = |r, t| [pos(i, r), pos(i, t), pos(i + 1, t), pos(i + 1, r)];
            self.polygon(c, &wedge(0.42, 0.5), a, b);
            if self.near() {
                for j in 0..3 {
                    let r = 0.3 + j as f32 * 0.04;
                    self.polygon(
                        if j == 1 { WHITE } else { TILE },
                        &wedge(r, r + 0.041),
                        a,
                        a + (b - a) * (0.24 + j as f32 * 0.21),
                    );
                }
            }
        }
    }
    pub(super) fn field(&mut self, c: Colour, [x, z, w, d]: [f32; 4], a: f32, b: f32) {
        self.bowl(c, [x, z, w, d], a, b);
        if self.near() {
            for t in [-1., 1.] {
                self.block(
                    WHITE,
                    [x + w * 0.19 * t, z, 0.24, d * 0.45],
                    a + 0.74,
                    a + 0.8,
                );
                self.block(
                    WHITE,
                    [x, z + d * 0.225 * t, w * 0.38, 0.24],
                    a + 0.74,
                    a + 0.8,
                );
            }
            self.block(WHITE, [x, z, w * 0.38, 0.22], a + 0.74, a + 0.8);
        }
    }
    pub(super) fn arena(&mut self, c: Colour, p: [f32; 4], a: f32, b: f32) {
        let [x, z, w, d] = p;
        let h = a + 0.77 * (b - a);
        self.drum(c, p, a, h);
        self.vault(METAL, [x, z, w * 1.02, d * 1.02], h, b);
    }
    pub(super) fn lawn(&mut self, c: Colour, [x, z, w, d]: [f32; 4], a: f32, b: f32) {
        self.block(c, [x, z, w, d], a, b);
        for side in [-1., 1.] {
            grove(
                self,
                (d / 9.).clamp(3., 22.) as usize,
                |u| [x + side * w * 0.42, z + d * (u - 0.45)],
                b,
                8.,
            );
        }
    }
    pub(super) fn pool(&mut self, c: Colour, [x, z, w, d]: [f32; 4], a: f32, b: f32) {
        self.oval(STONE, [x, z, w, d], a, b - 0.14);
        self.oval(c, [x, z, w * 0.93, d * 0.93], b - 0.14, b);
    }
    pub(super) fn statue(&mut self, c: Colour, [x, z, w, d]: [f32; 4], a: f32, b: f32) {
        let h = b - a;
        self.taper(STONE, [x, z, w, d], a, a + h * 0.33, [w * 0.7, d * 0.7]);
        let r = h * 0.074;
        self.turn(
            c,
            [x, z],
            &[
                (r * 1.74, a + h * 0.33),
                (r * 0.96, a + h * 0.65),
                (r * 1.46, b - r * 2.4),
                (r * 0.51, b - r * 1.8),
            ],
        );
        self.roundel(
            c,
            [x, z],
            &[(r * 0.6, b - 2. * r), (r, b - r), (r * 0.74, b)],
        );
        for i in [-1., 1.] {
            self.beam(
                c,
                Vec3::new(x + i * r, b - 3. * r, z),
                Vec3::new(x + i * r * 2., b - r * (3.5 + i * 1.9), z + r * 1.35),
                r * 0.5,
            );
        }
    }
    pub(super) fn column(&mut self, c: Colour, [x, z, w, d]: [f32; 4], a: f32, b: f32) {
        let h = b - a;
        self.block(STONE, [x, z, w, d], a, a + h * 0.18);
        self.turn(
            c,
            [x, z],
            &[
                (w * 0.29, a + h * 0.18),
                (w * 0.17, b - h * 0.15),
                (w * 0.31, b - h * 0.13),
                (w * 0.31, b - h * 0.11),
            ],
        );
        self.statue(COPPER, [x, z, w * 0.36, d * 0.36], b - h * 0.11, b);
    }
    pub(super) fn gate(&mut self, c: Colour, [x, z, w, d]: [f32; 4], a: f32, b: f32) {
        let h = b - a;
        for side in [-1., 1.] {
            self.block(c, [x + side * w * 0.365, z, 0.27 * w, d], a, b - h * 0.22);
        }
        self.block(c, [x, z, w * 1.04, d * 1.05], b - h * 0.22, b);
        self.shell(c, self.steps(16, 8, 4), 1, |u, v| {
            Vec3::new(
                x + w * 0.23 * (u * PI).cos(),
                a + h * (0.5 + 0.28 * (u * PI).sin()),
                z + d * (v - 0.5),
            )
        });
    }
    pub(super) fn wheel(&mut self, c: Colour, [x, z, w, d]: [f32; 4], a: f32, b: f32) {
        let n = self.steps(48, 24, 12);
        let hub = Vec3::new(x, b - w * 0.5, z);
        for side in [-1., 1.] {
            for sign in [-1., 1.] {
                self.beam(
                    METAL,
                    Vec3::new(x + side * w * 0.16, a, z + sign * d * 0.5),
                    hub,
                    w * 0.012,
                );
            }
        }
        for i in 0..n {
            let p = hub + (radial(i, n) * w * 0.5).extend(0.);
            self.beam(
                c,
                p,
                hub + (radial(i + 1, n) * w * 0.5).extend(0.),
                w * 0.01,
            );
            if i % 2 == 0 {
                self.rod(WHITE, p, hub, w * 0.002);
                self.block(
                    GLASS,
                    [p.x, p.z, w * 0.036, w * 0.036],
                    p.y - w * 0.016,
                    p.y + w * 0.016,
                );
            }
        }
    }
    pub(super) fn globe(&mut self, c: Colour, [x, z, w, d]: [f32; 4], a: f32, b: f32) {
        let n = self.steps(32, 16, 8);
        let at = |u: f32, v: f32| {
            let t = (v - 0.5) * PI;
            Vec3::new(
                x + w * 0.5 * (u * TAU).cos() * t.cos(),
                a + (b - a) * (0.5 + 0.5 * t.sin()),
                z + d * 0.5 * (u * TAU).sin() * t.cos(),
            )
        };
        self.shell(c, n, n / 2, at);
        if self.near() {
            for i in 0..n {
                for j in 1..n / 2 - 1 {
                    let p = |i, j| at(i as f32 / n as f32, j as f32 * 2. / n as f32);
                    self.rod(METAL, p(i, j), p(i + 1, j + 1), w * 0.0028);
                    self.rod(METAL, p(i + 1, j), p(i, j + 1), w * 0.0028);
                }
            }
        }
    }
    pub(super) fn truss(&mut self, c: Colour, [x, z, w, d]: [f32; 4], a: f32, b: f32) {
        let n = self.steps(18, 12, 6);
        let corner = |i, j| {
            let t = i as f32 / n as f32;
            let q = radial(j, 4) * Vec2::new(w, d) * (1. - 0.96 * t) * 0.5;
            Vec3::new(x + q.x, a + (b - a) * t, z + q.y)
        };
        for j in 0..4 {
            self.beam(c, corner(0, j), corner(n, j), w * 0.038);
            for i in 0..n {
                self.rod(c, corner(i, j), corner(i + 1, j + 1), w * 0.016);
                self.rod(c, corner(i, j), corner(i, j + 1), w * 0.012);
            }
        }
    }
    pub(super) fn span(&mut self, c: Colour, [x, z, w, d]: [f32; 4], a: f32, b: f32) {
        let n = (w / (b * 2.).max(24.)).round().clamp(2., 32.) as usize;
        self.block(c, [x, z, w, d], b * 0.89, b);
        for i in 1..n {
            self.block(
                STONE,
                [
                    x + w * (i as f32 / n as f32 - 0.5),
                    z,
                    (w / n as f32) * 0.073,
                    d * 0.9,
                ],
                a,
                b * 0.89,
            );
        }
    }
    pub(super) fn suspension(&mut self, c: Colour, [x, z, w, d]: [f32; 4], deck: f32, b: f32) {
        self.block(TILE, [x, z, w, d], deck - 4., deck);
        for side in [-1., 1.] {
            let u = x + side * w * 0.27;
            for sign in [-1., 1.] {
                self.taper(
                    c,
                    [u, z + sign * d * 0.52, d * 0.28, d * 0.23],
                    0.,
                    b,
                    [d * 0.16, d * 0.16],
                );
            }
            for t in [0., 0.48, 0.93] {
                let y = deck + (b - deck) * t;
                self.block(c, [u, z, d * 0.17, d], y - d * 0.12, y);
            }
            let n = self.steps(40, 20, 10);
            for (l, r, mid) in [
                (-0.5, -0.27, false),
                (-0.27, 0.27, true),
                (0.27, 0.5, false),
            ] {
                let at = |i: usize| {
                    let t = i as f32 / n as f32;
                    let f = if mid {
                        (2. * t - 1.).powi(2)
                    } else if l < -0.27 {
                        t * t
                    } else {
                        (1. - t).powi(2)
                    };
                    Vec3::new(
                        x + w * (l + (r - l) * t),
                        deck + 4. + (b - deck - 4.) * f,
                        z + side * d * 0.52,
                    )
                };
                for i in 0..n {
                    let p = at(i);
                    self.beam(c, p, at(i + 1), d * 0.025);
                    if self.near() {
                        self.rod(METAL, p, Vec3::new(p.x, deck, p.z), 0.19);
                    }
                }
            }
        }
    }
}
impl Site<'_> {
    pub(super) fn ballpark(&mut self, c: Colour, [x, z, w, d]: [f32; 4], a: f32, b: f32) {
        self.bowl(c, [x, z, w, d], a, b);
        let centre = Vec2::new(x, z + d * 0.095);
        let diamond = |r: f32| [0, 1, 2, 3].map(|i| centre + radial(i, 4) * r);
        self.polygon(BRICK, &diamond(24.), a + 0.74, a + 0.86);
        self.polygon(GRASS, &diamond(17.), a + 0.86, a + 0.95);
        self.oval(SAND, [x, centre.y, 6., 6.], a + 0.95, a + 1.18);
        for v in diamond(19.4) {
            self.block(WHITE, [v.x, v.y, 1.7, 1.7], a + 0.86, a + 1.);
        }
        for side in [-1., 1.] {
            self.rod(
                WHITE,
                point(centre + Vec2::Y * 19.4, a + 1.),
                point(centre + Vec2::new(side * 46., -27.), a + 1.),
                0.14,
            );
        }
    }
    pub(super) fn arcades(&mut self, c: Colour, [x, z, w, d]: [f32; 4], a: f32, b: f32, n: usize) {
        let l = w / n as f32;
        self.block(c, [x, z, w, d], b - 1., b);
        for i in 0..n {
            let u = x - w / 2. + i as f32 * l;
            if i != 0 {
                self.block(STONE, [u, z, l * 0.09, d], a, b - 1.);
            }
            for sign in [-1., 1.] {
                let slices = self.steps(16, 8, 4);
                let at = |j: usize| {
                    let t = j as f32 / slices as f32;
                    Vec3::new(
                        u + l * t,
                        b - 1. - (b - a) * 0.56 * (2. * t - 1.).powi(2),
                        z + sign * d * 0.46,
                    )
                };
                for j in 0..slices {
                    self.beam(c, at(j), at(j + 1), 0.55);
                }
            }
        }
    }
}

impl Site<'_> {
    // Grade the approach separately from the level suspended span. The
    // outer pier and road meet the fitted bank in the same vertical datum.
    pub(super) fn viaduct(&mut self, [start, end]: [f32; 2], [deck, bank]: [f32; 2], width: f32) {
        let at = |t: f32| Vec3::new(start + (end - start) * t, deck + (bank - deck) * t, 0.);
        let bays = ((end - start).abs() / 60.).ceil() as usize;
        self.roadway(TILE, [width, 3.], bays * self.steps(6, 4, 2), at);
        for i in 0..bays {
            let p = at(i as f32 / bays as f32);
            self.block(STONE, [p.x, 0., 4., width * 0.65], -3., p.y - 2.9);
        }
    }
}

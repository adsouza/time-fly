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
}

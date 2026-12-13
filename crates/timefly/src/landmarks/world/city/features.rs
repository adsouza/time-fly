use super::*;
impl Site<'_> {
    pub(super) fn hollywood(&mut self) {
        // Stroke pairs on a three by five grid.
        for (i, glyph) in [
            "062835",
            "02288660",
            "0668",
            "0668",
            "042447",
            "06644882",
            "02288660",
            "02288660",
            "0601155767",
        ]
        .iter()
        .enumerate()
        {
            let x = (i as f32 - 4.) * 14.;
            let p = |c: u8| {
                let n = (c - b'0') as f32;
                Vec3::new(x + (n % 3. - 1.) * 4.9, 14. - (n / 3.).floor() * 6., 0.)
            };
            for pair in glyph.as_bytes().as_chunks::<2>().0 {
                self.beam(WHITE, p(pair[0]), p(pair[1]), 1.44);
            }
            self.block(TILE, [x, -1.5, 0.6, 0.5], 0., 12.);
        }
    }
    pub(super) fn lacma(&mut self) {
        for (x, z, w, d) in [
            (-54., -19., 89., 56.),
            (6., -8., 72., 45.),
            (45., 21., 59., 61.),
            (78., 48., 56., 47.),
        ] {
            self.oval(SAND, [x, z, w * 0.44, d * 0.45], 0., 9.);
            self.oval(GLASS, [x, z, w, d], 9., 15.);
            self.oval(PALE, [x, z, w + 5., d + 5.], 15., 17.);
        }
    }
    pub(super) fn theme(&mut self) {
        self.drum(WHITE, [0., 0., 26., 26.], 0., 21.);
        self.drum(GLASS, [0., 0., 47., 47.], 18., 23.);
        self.dome_on(WHITE, [0., 0.], 23., 23., 4.);
        for v in [Vec2::new(1., 1.), Vec2::new(1., -1.)] {
            let n = self.steps(32, 16, 8);
            let p = |i: usize| {
                let t = PI * i as f32 / n as f32;
                point(v * 40. * t.cos(), 41. * t.sin())
            };
            for i in 0..n {
                self.beam(WHITE, p(i), p(i + 1), 1.45);
            }
        }
    }
    pub(super) fn forum(&mut self) {
        for i in 0..60 {
            let q = radial(i, 60) * 62.;
            self.block(WHITE, [q.x, q.y, 1.6, 1.6], 0., 23.);
        }
    }
    pub(super) fn queen(&mut self) {
        self.oval(DARK, [0., 0., 310., 37.], 0., 16.);
        self.masonry(WHITE, [-6., 0., 224., 31.], 16., 28.);
        self.masonry(WHITE, [8., 0., 166., 26.], 28., 34.);
        for x in [-48., 4., 56.] {
            self.oval(RED, [x, 0., 16., 12.], 34., 50.);
            self.oval(DARK, [x, 0., 16., 12.], 50., 54.);
        }
        for x in [-105., 105.] {
            self.needle(METAL, [x, 0., 2., 3.], 27., 63.);
        }
    }
    pub(super) fn donut(&mut self) {
        let n = self.steps(28, 14, 8);
        let at = |i| Vec3::new(0., 9., 0.) + (radial(i, n) * 3.5).extend(0.);
        for i in 0..n {
            self.beam(SAND, at(i), at(i + 1), 1.29);
        }
    }
    pub(super) fn sailroof(&mut self) {
        for side in [-1., 1.] {
            self.shell(WHITE, self.steps(18, 12, 6), 8, |u, v| {
                let t = u * PI;
                Vec3::new(
                    side * t.sin() * (73. + 58. * v),
                    29. + 20. * t.sin() - 13. * v * v,
                    157. * t.cos(),
                )
            });
        }
    }
    pub(super) fn cube(&mut self) {
        self.block(GLASS, [0., 0., 9.8, 9.8], 0., 9.8);
        for i in -2..=2 {
            let t = i as f32 * 2.43;
            for sign in [-1., 1.] {
                for v in [Vec2::new(t, sign * 4.91), Vec2::new(sign * 4.91, t)] {
                    self.rod(METAL, point(v, 0.), point(v, 9.8), 0.07);
                }
            }
        }
    }
}

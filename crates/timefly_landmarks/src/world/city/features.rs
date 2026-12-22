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
            let x = (i as f32 - 4.) * 13.9;
            let p = |c: u8| {
                let n = (c - b'0') as f32;
                Vec3::new(x + (n % 3. - 1.) * 4.9, 14. - (n / 3.).floor() * 6., 0.)
            };
            for pair in glyph.as_bytes().as_chunks::<2>().0 {
                self.stroke(p(pair[0]), p(pair[1]));
            }
            self.block(TILE, [x, -1.5, 0.6, 0.5], 0., 12.);
        }
    }
    // A flat sheet-metal stroke in the sign's plane. Each end runs on by half the
    // stroke's width, so strokes meeting at a corner close it.
    fn stroke(&mut self, a: Vec3, b: Vec3) {
        let along = (b - a).normalize() * 1.3;
        let across = Vec3::new(-along.y, along.x, 0.);
        let outline = [
            a - along - across,
            b + along - across,
            b + along + across,
            a - along + across,
        ];
        let depth = Vec3::Z * 0.45;
        let part = self.m.part(WHITE);
        for side in [-1., 1.] {
            face(part, &outline.map(|p| p + depth * side), depth * side);
        }
        let centre = (a + b) * 0.5;
        for i in 0..4 {
            let [p, q] = [outline[i], outline[(i + 1) % 4]];
            face(
                part,
                &[p - depth, q - depth, q + depth, p + depth],
                (p + q) * 0.5 - centre,
            );
        }
        let steps = ((b - a).length() / 2.6).ceil();
        for i in 0..steps as usize {
            self.m.collide(
                a.lerp(b, (i as f32 + 0.5) / steps),
                (b - a).abs() / steps + Vec3::new(2.6, 2.6, 0.9),
            );
        }
    }
    // A steel core inside leaning sheets of glass that never meet: open corners all the
    // way up, and an open spire where the sheets run on past the last floor.
    pub(super) fn splinters(&mut self, [w, d]: [f32; 2], top: f32) {
        self.taper(
            METAL,
            [0., 0., w * 0.88, d * 0.88],
            0.,
            top * 0.87,
            [9., 7.],
        );
        for (i, rise) in [1., 0.955, 0.98, 0.93].into_iter().enumerate() {
            let out = radial(i, 4);
            let along = out.perp();
            let [span, depth] = if i % 2 == 0 { [d, w] } else { [w, d] };
            // Each side is two sheets folded slightly apart, one a little taller.
            for (half, share) in [(-1., 1.), (1., 0.972)] {
                let at = |u: f32, lift: f32, inset: f32| {
                    let t = lift / top;
                    let reach = depth * 0.5 * (1. - 0.93 * t) - inset;
                    let side = half * (0.02 + u * (0.45 - 0.4 * t)) * span;
                    point(out * (reach - u * 1.2) + along * side, lift)
                };
                let h = top * rise * share;
                let front = [at(0., 0., 0.), at(1., 0., 0.), at(1., h, 0.), at(0., h, 0.)];
                let back = [
                    at(0., 0., 0.6),
                    at(1., 0., 0.6),
                    at(1., h, 0.6),
                    at(0., h, 0.6),
                ];
                let normal = point(out, 0.);
                let part = self.m.glass_part(GLAZING);
                face(part, &front, normal);
                face(part, &back, -normal);
                for (a, b) in [(1, 2), (2, 3), (3, 0)] {
                    let mid = (front[0] + front[1] + front[2] + front[3]) * 0.25;
                    face(
                        part,
                        &[front[a], front[b], back[b], back[a]],
                        (front[a] + front[b]) * 0.5 - mid,
                    );
                }
            }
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
    pub(super) fn flatiron(&mut self) {
        let tri = [
            Vec2::new(-10., -27.),
            Vec2::new(17., -27.),
            Vec2::new(-7., 28.),
        ];
        self.polygon(PALE, &tri, 0., 93.);
        for i in 1..=22 {
            let y = i as f32 * 4.2;
            self.polygon(
                if i % 5 == 2 { STONE } else { TILE },
                &tri.map(|v| v * 1.012),
                y - 1.35,
                y,
            );
        }
    }
    pub(super) fn island(&mut self) {
        for i in -5i32..=5 {
            for j in -5i32..=5 {
                if i * i + j * j > 27 {
                    continue;
                }
                let h = 8. + ((i + j) * 2).abs() as f32 * 0.5;
                let p = [i as f32 * 9., j as f32 * 9.];
                self.turn(WHITE, p, &[(0.9, 0.), (1., h - 5.), (5.6, h)]);
                self.roundel(GRASS, p, &[(5.6, h), (5.6, h + 1.)]);
            }
        }
    }
    pub(super) fn oculus(&mut self) {
        let n = self.steps(52, 26, 12);
        for i in 0..=n {
            let t = 2. * i as f32 / n as f32 - 1.;
            for sign in [-1., 1.] {
                self.beam(
                    WHITE,
                    Vec3::new(t * 47., 5., sign * 9.),
                    Vec3::new(t * 70., 23. + 24. * t.abs(), sign * (29. - 18. * t * t)),
                    0.7,
                );
            }
        }
    }
    pub(super) fn apple(&mut self) {
        self.ring(GLASS, Vec2::ZERO, [186., 230.], 0., 17.);
        for i in 1..=4 {
            let y = i as f32 * 4.3;
            self.ring(WHITE, Vec2::ZERO, [184., 232.], y - 0.74, y);
        }
        self.ring(TILE, Vec2::ZERO, [188., 228.], 17.2, 17.8);
        grove(
            self,
            56,
            |t| (Vec2::from_angle(t * TAU) * 156.).into(),
            0.,
            10.,
        );
    }
    pub(super) fn coit(&mut self) {
        for i in 0..12 {
            let p = radial(i, 12) * 4.5;
            self.roundel(PALE, p.into(), &[(0.94, 5.), (0.5, 60.)]);
        }
    }
    pub(super) fn ladies(&mut self) {
        for (i, c) in [SAND, COPPER, ROSE, WHITE, GLASS, PALE, BRICK]
            .into_iter()
            .enumerate()
        {
            let x = (i as f32 - 3.) * 8.2;
            let h = 14. + i as f32 * 0.48;
            self.pitched(c, [x, 0., 7.6, 18.], h);
            self.drum(c, [x - 1., 9., 4., 3.], 1., h - 3.);
            self.shard(TILE, [x - 1., 9., 4., 3.], h - 3., h);
        }
    }
    pub(super) fn palace(&mut self) {
        for i in 0..12 {
            let p = radial(i, 12) * 13.;
            self.roundel(PALE, p.into(), &[(1.6, 0.), (1.3, 23.)]);
        }
        self.ring(SAND, Vec2::ZERO, [10., 16.], 23., 27.);
        self.dome_on(BRICK, [0., 0.], 27., 16., 13.);
        for i in 0..24 {
            let p = Vec2::from_angle(-PI * i as f32 / 23.) * 49.;
            self.block(PALE, [p.x, p.y, 2., 2.], 0., 14.);
            self.block(SAND, [p.x, p.y, 8., 8.], 14., 16.);
        }
    }
    pub(super) fn salesforce(&mut self) {
        self.turn(
            GLASS,
            [0., 0.],
            &[
                (31., 0.),
                (31., 110.),
                (28., 242.),
                (23., 296.),
                (20., 326.),
            ],
        );
        for i in 1..=65 {
            let y = i as f32 * 5.;
            let r = if y <= 110. {
                31.
            } else if y <= 242. {
                31. - (y - 110.) / 44.
            } else {
                28. - (y - 242.) * 0.095
            };
            self.turn(METAL, [0., 0.], &[(r + 0.64, y - 0.65), (r + 0.64, y)]);
        }
    }
    pub(super) fn pyramid(&mut self) {
        for i in -2..=2 {
            for z in [-1., 1.] {
                for t in [-1., 1.] {
                    self.beam(
                        WHITE,
                        Vec3::new(i as f32 * 10., 0., z * 28.),
                        Vec3::new(i as f32 * 10. + 5. * t, 17., z * 26.),
                        0.9,
                    );
                }
            }
        }
        for i in 1..=48 {
            let y = i as f32 * 4.;
            let w = 55. - y * 0.21;
            self.block(TILE, [0., 0., w, w], y, y + 1.1);
        }
    }
}
impl Site<'_> {
    pub(super) fn zebra(&mut self) {
        for i in -3..=3 {
            self.block(WHITE, [i as f32 * 2., 0., 1., 5.], 0.7, 0.77);
        }
        for t in [-1., 1.] {
            self.block(TILE, [t * 7., 3., 0.22, 0.22], 0., 3.);
            self.roundel(GOLD, [t * 7., 3.], &[(0.26, 3.), (0.26, 3.5)]);
        }
    }
    pub(super) fn chimney(&mut self) {
        for x in [-62., 62.] {
            for z in [-65., 65.] {
                self.setback(BRICK, [x, z, 25., 24.], 35., 52.);
                self.turn(WHITE, [x, z], &[(6., 52.), (4., 103.)]);
            }
        }
    }
    pub(super) fn gherkin(&mut self) {
        self.turn(
            GLASS,
            [0., 0.],
            &[
                (24., 0.),
                (28., 32.),
                (28., 76.),
                (24., 113.),
                (17., 146.),
                (10., 168.),
                (4., 178.),
                (0., 180.),
            ],
        );
        for i in 0..14 {
            for sign in [-1., 1.] {
                let p = |j: usize| {
                    let t = j as f32 / 30.;
                    let r = 28.5 - ((t - 0.29) * 6.9).powi(2) - 4. * t.powi(12);
                    point(
                        Vec2::from_angle(i as f32 * TAU / 14. + sign * t * 3.) * r,
                        177. * t,
                    )
                };
                for j in 0..30 {
                    self.rod(if i % 2 == 0 { METAL } else { TILE }, p(j), p(j + 1), 0.45);
                }
            }
        }
    }
    pub(super) fn tent(&mut self) {
        for i in 0..12 {
            let u = radial(i, 12);
            self.beam(GOLD, point(u * 103., 32.), point(u * 111., 100.), 1.7);
            for r in [24., 178.] {
                self.rod(
                    METAL,
                    point(u * 111., 100.),
                    point(u * r, if r > 100. { 11. } else { 52. }),
                    0.55,
                );
            }
        }
    }
    pub(super) fn curtainwall(&mut self) {
        for v in [-1., 1.] {
            self.block(STONE, [0., v * 56., 137., 3.], 0., 10.);
            self.block(STONE, [v * 68., 0., 3., 112.], 0., 10.);
            for i in -2..=2 {
                self.turn(
                    PALE,
                    [i as f32 * 33., v * 56.],
                    &[(6., 0.), (6., 15.), (0., 22.)],
                );
            }
        }
    }
    fn circular_temple(&mut self, r: f32, h: f32, y: f32) {
        for i in 0..20 {
            let p = radial(i, 20) * r;
            self.roundel(WHITE, p.into(), &[(r * 0.069, y), (r * 0.056, y + h)]);
        }
        self.ring(PALE, Vec2::ZERO, [r * 0.81, r * 1.1], y + h, y + h * 1.17);
        self.dome_on(WHITE, [0., 0.], y + h * 1.17, r * 1.08, h * 0.61);
    }
    pub(super) fn memorial(&mut self) {
        self.circular_temple(6., 8., 0.);
    }
    pub(super) fn memoriallarge(&mut self) {
        self.circular_temple(21., 16., 4.);
        self.statue(DARK, [0., 0., 4., 4.], 4., 13.);
    }
    pub(super) fn veterans(&mut self) {
        for i in 0..19 {
            self.statue(
                METAL,
                [((i * 7) % 5) as f32 * 4. - 8., i as f32 * 1.4 - 12., 1., 1.],
                1.,
                3.5,
            );
        }
        self.block(DARK, [-13., 0., 1., 35.], 0., 4.);
    }
    pub(super) fn corona(&mut self) {
        for i in 0..3 {
            let y = 5. + i as f32 * 9.;
            let w = 64. + i as f32 * 4.;
            self.taper(BRICK, [0., 0., w, w], y, y + 8., [w + 8., w + 8.]);
            self.block(DARK, [0., 0., w, w], y + 8., y + 9.);
        }
        self.curtain(GLASS, [0., 0., 62., 62.], 0., 5.);
    }
    pub(super) fn pentagon(&mut self) {
        for band in 0..5 {
            let r = 93. + band as f32 * 35.;
            for i in 0..5 {
                let u = radial(i, 5);
                let v = radial(i + 1, 5);
                let panel = [u * r, v * r, v * (r + 24.), u * (r + 24.)];
                self.polygon(PALE, &panel, 0., 23.);
                self.polygon(TILE, &panel, 23., 24.);
                if band < 4 {
                    let t = (u + v) * 0.5;
                    self.polygon(
                        STONE,
                        &[
                            t * (r + 24.) - u * 8.,
                            t * (r + 24.) + u * 8.,
                            t * (r + 35.) + u * 8.,
                            t * (r + 35.) - u * 8.,
                        ],
                        0.,
                        20.,
                    );
                }
            }
        }
    }
    pub(super) fn wall(&mut self) {
        for sign in [-1., 1.] {
            for i in 0..24 {
                let x = i as f32 * 3.;
                self.block(DARK, [sign * x, x * 0.42, 3.1, 1.4], 0., 3.2 - x * 0.035);
            }
        }
    }
    pub(super) fn pillars(&mut self) {
        for i in 0..56 {
            let p = radial(i, 56) * Vec2::new(44., 31.);
            self.block(PALE, [p.x, p.y, 1.8, 1.8], 0., 5.);
            self.block(COPPER, [p.x, p.y, 2., 2.], 4., 4.6);
        }
    }
}
impl Site<'_> {
    pub(super) fn blades(&mut self) {
        for i in -8..=8 {
            self.rod(
                WHITE,
                Vec3::new(48., 146., -99.),
                Vec3::new(i as f32 * 7., 48., -25.),
                0.54,
            );
        }
    }
    pub(super) fn twist(&mut self) {
        let n = self.steps(52, 26, 13);
        for i in 0..n {
            let t = i as f32 / n as f32;
            let ring: Vec<_> = (0..16)
                .map(|j| (radial(j, 16) * Vec2::new(23., 15.)).rotate(Vec2::from_angle(t * 3.65)))
                .collect();
            let y = t * 180.;
            let h = 180. / n as f32;
            self.polygon(GLASS, &ring, y, y + h * 0.86);
            self.polygon(WHITE, &ring, y + h * 0.86, y + h);
        }
    }
    pub(super) fn toronto(&mut self) {
        for (side, height) in [(-1., 80.), (1., 100.)] {
            let at = |i: usize, r: f32| {
                let t = i as f32 / 12. - 0.5;
                Vec2::new(side * r * (t * 1.93).cos(), r * (t * 1.93).sin())
            };
            for j in 0..12 {
                self.polygon(
                    WHITE,
                    &[at(j, 33.), at(j, 52.), at(j + 1, 52.), at(j + 1, 33.)],
                    0.,
                    height,
                );
                self.polygon(
                    GLASS,
                    &[at(j, 32.), at(j, 33.), at(j + 1, 33.), at(j + 1, 32.)],
                    3.,
                    height - 2.,
                );
            }
        }
        self.arena(METAL, [0., 0., 53., 53.], 0., 23.);
    }
    pub(super) fn torontosign(&mut self) {
        self.block(STONE, [0., 0., 24., 2.], 0., 0.7);
        for (i, g) in [
            "0217",
            "02288660",
            "066302243448",
            "02288660",
            "060828",
            "0217",
            "02288660",
        ]
        .iter()
        .enumerate()
        {
            let p = |c: u8| {
                let n = (c - b'0') as f32;
                Vec3::new(
                    i as f32 * 3.3 + n % 3. - 11.,
                    3.6 - (n / 3.).floor() * 1.35,
                    0.,
                )
            };
            for t in g.as_bytes().as_chunks::<2>().0 {
                self.beam(
                    [RED, BLUE, GOLD, COPPER, ROSE, GLASS, RED][i],
                    p(t[0]),
                    p(t[1]),
                    0.28,
                );
            }
        }
    }
    pub(super) fn sails(&mut self) {
        for i in -2..=2 {
            let x = i as f32 * 37.;
            for sign in [-1., 1.] {
                self.shell(WHITE, 8, 6, |u, v| {
                    Vec3::new(
                        x + 18. * (2. * u - 1.) * (1. - v),
                        19. + 29. * v * v + 8. * u,
                        sign * 29. * (1. - v),
                    )
                });
            }
        }
    }
    pub(super) fn capilano(&mut self) {
        let n = self.steps(64, 32, 16);
        for j in 0..n {
            let at = |i: usize| {
                let t = 2. * i as f32 / n as f32 - 1.;
                Vec3::new(t * 68.5, 70. + 6. * t * t, 0.)
            };
            self.beam(BRICK, at(j), at(j + 1), 0.7);
            for side in [-1., 1.] {
                let v = Vec3::new(0., 1.8, side * 0.75);
                self.rod(METAL, at(j) + v, at(j + 1) + v, 0.09);
                self.rod(METAL, at(j), at(j) + v, 0.08);
            }
        }
    }
    pub(super) fn hancock(&mut self) {
        self.taper(DARK, [0., 0., 80., 49.], 0., 344., [48., 28.]);
        for sign in [-1., 1.] {
            self.shard(METAL, [sign * 13., 0., 3., 3.], 344., 457.);
            for j in 0..5 {
                for k in [-1., 1.] {
                    let p = |t: f32, r: f32| {
                        Vec3::new(r * (40. - 16. * t), 344. * t, sign * (25. - 10.5 * t))
                    };
                    self.rod(METAL, p(j as f32 / 5., k), p((j + 1) as f32 / 5., -k), 1.);
                }
            }
        }
    }
    pub(super) fn willis(&mut self) {
        for (i, h) in [201., 347., 270., 347., 442., 347., 270., 442., 201.]
            .into_iter()
            .enumerate()
        {
            self.curtain(
                DARK,
                [
                    ((i % 3) as f32 - 1.) * 23.,
                    ((i / 3) as f32 - 1.) * 23.,
                    23.,
                    23.,
                ],
                0.,
                h,
            );
        }
        for z in [0., 23.] {
            self.shard(WHITE, [0., z, 4., 4.], 442., 527.);
        }
    }
}
impl Site<'_> {
    pub(super) fn stelae(&mut self) {
        // Keep the orthogonal passages between the memorial's individual blocks.
        for i in 0..54 {
            for j in 0..51 {
                if (i == 0 && !(11..=39).contains(&j)) || (i == 53 && !(10..=39).contains(&j)) {
                    continue;
                }
                let x = i as f32 - 26.5;
                let z = j as f32 - 25.;
                let y = 0.62 + 3.8 * (1. - (x * x + z * z) / 1130.).max(0.);
                self.block(TILE, [x * 2., z * 3.25, 0.95, 2.38], 0., y);
            }
        }
    }
    pub(super) fn obelisk(&mut self) {
        self.taper(STONE, [0., 0., 9., 9.], 0., 62., [4.6, 4.6]);
        self.shard(STONE, [0., 0., 4.6, 4.6], 62., 67.);
    }
    pub(super) fn bubbles(&mut self) {
        for i in 0..20 {
            let v = radial(i, 20) * Vec2::new(57., 78.);
            self.vault(WHITE, [v.x, v.y, 38., 37.], 21., 34.);
        }
    }
}
impl Site<'_> {
    pub(super) fn bercy(&mut self) {
        self.taper(GRASS, [0., 0., 147., 144.], 0., 27., [101., 98.]);
        self.block(TILE, [0., 0., 112., 108.], 27., 31.);
        for i in -2..=2 {
            let x = i as f32 * 19.;
            self.beam(METAL, Vec3::new(x, 31., -58.), Vec3::new(x, 31., 58.), 1.);
        }
    }
    pub(super) fn library(&mut self) {
        self.lawn(GRASS, [0., 0., 201., 81.], 0., 1.);
        for i in [-1., 1.] {
            for j in [-1., 1.] {
                self.curtain(GLASS, [i * 112., j * 74., 61., 17.], 0., 79.);
                self.curtain(GLASS, [i * 134., j * 43., 17., 53.], 0., 79.);
            }
        }
    }
    pub(super) fn pompidou(&mut self) {
        for i in -7..=7 {
            let x = i as f32 * 11.;
            self.rod(WHITE, Vec3::new(x, 0., 31.), Vec3::new(x, 43., 31.), 0.83);
            self.rod(
                [BLUE, GOLD, RED][((i + 7) % 3) as usize],
                Vec3::new(x, 0., -31.),
                Vec3::new(x, 44., -31.),
                1.6,
            );
        }
        for i in 0..5 {
            let a = Vec3::new(i as f32 * 30. - 75., i as f32 * 7. + 2., 34.);
            self.beam(RED, a, a + Vec3::new(21., 7., 0.), 2.);
            self.beam(
                METAL,
                a + Vec3::new(21., 7., 0.),
                a + Vec3::new(30., 7., 0.),
                2.,
            );
        }
    }
    pub(super) fn rouge(&mut self) {
        self.rotor(RED, Vec3::new(-6., 21., 18.), 9.);
    }
    fn rotor(&mut self, c: Colour, p: Vec3, r: f32) {
        for i in 0..4 {
            let v = Vec2::from_angle(i as f32 * PI / 2. + 0.58).extend(0.);
            self.beam(c, p, p + v * r, r * 0.046);
            self.beam(c, p + v * r * 0.4, p + v * r, r * 0.091);
        }
    }
    pub(super) fn saddle(&mut self) {
        self.shell(SAND, 18, 8, |u, v| {
            Vec3::new(
                (u - 0.5) * 102.,
                16. + 11. * (2. * u - 1.).powi(2),
                122. * (v - 0.5),
            )
        });
    }
    pub(super) fn balconies(&mut self) {
        for i in 0..4 {
            for x in [-5., 0., 5.] {
                let y = i as f32 * 4. + 6.;
                self.oval(WHITE, [x, 14., 3.6, 2.6], y, y + 1.2);
            }
        }
    }
    pub(super) fn kio(&mut self) {
        for sign in [-1., 1.] {
            self.loft(
                GLASS,
                Vec3::new(sign * 61., 0., 0.),
                Vec3::new(sign * 31., 114., 0.),
                Vec2::splat(35.),
            );
            for z in [-18., 18.] {
                for k in [-1., 1.] {
                    self.rod(
                        WHITE,
                        Vec3::new(sign * 61. + k * 17., 0., z),
                        Vec3::new(sign * 31. - k * 17., 114., z),
                        1.,
                    );
                }
            }
        }
    }
}
impl Site<'_> {
    pub(super) fn windmill(&mut self) {
        self.rotor(BRICK, Vec3::new(0., 21., 8.), 12.);
    }
    pub(super) fn circles(&mut self) {
        for i in -2..=2 {
            let x = i as f32 * 8.;
            let z = if i % 2 == 0 { 1. } else { -1. };
            // Seat the fixed platforms on piles and leave the central
            // navigation opening clear under the swinging section.
            if i != 0 {
                self.oval(METAL, [x, z, 1.2, 1.2], -3., 2.);
            }
            self.oval(BRICK, [x, z, 10., 10.], 2., 3.);
            self.needle(WHITE, [x, z, 0.55, 0.7], 3., 16.);
            for j in 0..10 {
                self.rod(
                    METAL,
                    Vec3::new(x, 14., z),
                    point(Vec2::new(x, z) + radial(j, 10) * 5., 3.),
                    0.07,
                );
            }
        }
    }
    pub(super) fn slope(&mut self) {
        for i in 0..24 {
            let t = i as f32 / 24.;
            let h = 82. - 44. * t;
            let z = t * 160. - 77.;
            self.block(METAL, [0., z, 66., 6.7], 37., h);
            self.block(GRASS, [0., z, 66., 6.7], h, h + 0.5);
        }
    }
    pub(super) fn bastions(&mut self) {
        for i in 0..5 {
            let u = radial(i, 5);
            let v = radial(i + 1, 5);
            self.polygon(GRASS, &[u * 93., v * 93., v * 115., u * 115.], 0., 8.);
            self.polygon(
                GRASS,
                &[
                    u * 91.,
                    u * 110. + u.perp() * 30.,
                    u * 152.,
                    u * 110. - u.perp() * 30.,
                ],
                0.,
                9.,
            );
        }
    }
    pub(super) fn lotus(&mut self) {
        for i in 0..10 {
            let r = radial(i, 10);
            let h = if i % 3 == 0 { 38. } else { 27. };
            self.shell(WHITE, 8, 6, |u, v| {
                let t = 2. * v - 1.;
                point(
                    r * (6. + u * 35.) + r.perp() * t * (1. + u * 10.),
                    13. + h * u * u + 3. * t * t,
                )
            });
        }
    }
    pub(super) fn helix(&mut self) {
        let n = self.steps(240, 120, 60);
        for side in [-1., 1.] {
            let p = |i: usize| {
                let t = i as f32 / n as f32;
                let v = Vec2::from_angle(t * TAU * 10.) * side * 5.;
                Vec3::new(280. * (t - 0.5), 10. + v.x, v.y)
            };
            for i in 0..n {
                self.beam(METAL, p(i), p(i + 1), 0.35);
            }
        }
    }
    pub(super) fn merlion(&mut self) {
        self.turn(
            WHITE,
            [0., 0.],
            &[
                (2., 1.),
                (1.3, 3.),
                (1., 5.),
                (1.8, 6.),
                (1.4, 8.),
                (0., 8.6),
            ],
        );
        self.oval(WHITE, [0., 1.5, 2., 2.], 6., 7.4);
        for i in 0..12 {
            let p = |i: usize| {
                let t = i as f32 / 12.;
                Vec3::new(0., 6.4 - 5.8 * t * t, 2. + t * 8.)
            };
            self.rod(METAL, p(i), p(i + 1), 0.19);
        }
    }
    pub(super) fn books(&mut self) {
        for i in 0..22 {
            let x = (i as f32 - 10.5) * 2.1;
            let h = 8. + (i % 3) as f32;
            self.block(
                [RED, COPPER, SAND, TILE, BLUE][i % 5],
                [x, 12., 2., 1.],
                0.,
                h,
            );
            for y in [1., h - 1., h - 2.] {
                self.block(GOLD, [x, 12.6, 1.8, 0.15], y, y + 0.17);
            }
        }
    }
    pub(super) fn milan(&mut self) {
        for sign in [-1., 1.] {
            for i in -5..=5 {
                let z = i as f32 * 13.;
                for (x, h) in [(27., 47.), (16., 61.)] {
                    self.belfry(WHITE, [x * sign, z, 3., 3.], 24., h);
                }
            }
        }
    }
}
impl Site<'_> {
    pub(super) fn deck(&mut self) {
        for x in [-98., -63., -28., 7., 42., 77.] {
            self.block(WHITE, [x, -12., 13., 2.], 18., 19.8);
            self.block(METAL, [x - 1., -12., 4., 11.], 18., 19.4);
            self.shard(TILE, [x - 6., -12., 2., 1.], 18., 22.);
        }
    }
    pub(super) fn love(&mut self) {
        for (dx, h, strokes) in [
            (-1., 2.5, "0668"),
            (1., 2.5, "02288660"),
            (-1., 1., "0727"),
            (1., 1., "0668033502"),
        ] {
            let at = |c: u8| {
                let t = (c - b'0') as f32;
                Vec3::new(
                    dx + (t % 3. - 1.) * 0.72,
                    h + 1.42 - (t / 3.).floor() * 0.7,
                    19.,
                )
            };
            for pair in strokes.as_bytes().as_chunks::<2>().0 {
                self.beam(RED, at(pair[0]), at(pair[1]), 0.22);
            }
        }
    }
    pub(super) fn rainbow(&mut self) {
        for (i, c) in [RED, ROSE, GOLD, GRASS, BLUE, TILE].into_iter().enumerate() {
            let y = 6. + i as f32 * 0.27;
            self.block(c, [0., 7.6, 3., 0.15], y, y + 0.27);
        }
    }
    pub(super) fn cascade(&mut self) {
        let n = self.steps(40, 20, 10);
        let at = |i: usize, r: f32| Vec2::from_angle(-PI * i as f32 / n as f32) * r;
        for i in 0..n {
            self.polygon(
                STONE,
                &[at(i, 23.), at(i, 26.), at(i + 1, 26.), at(i + 1, 23.)],
                0.,
                20.,
            );
            self.polygon(
                WATER,
                &[at(i, 22.6), at(i, 23.), at(i + 1, 23.), at(i + 1, 22.6)],
                1.,
                19.,
            );
        }
    }
    pub(super) fn anderson(&mut self) {
        for z in [-12., 0., 12.] {
            for j in 0..3 {
                let at = |i: usize| {
                    let t = i as f32 / 12.;
                    Vec3::new((j as f32 + t - 1.5) * 23., 5. + 5. * (t * PI).sin(), z)
                };
                for i in 0..12 {
                    let q = at(i);
                    self.beam(WHITE, q, at(i + 1), 0.38);
                    if i > 0 {
                        self.rod(WHITE, q, Vec3::new(q.x, 5., z), 0.13);
                    }
                }
            }
        }
    }
}

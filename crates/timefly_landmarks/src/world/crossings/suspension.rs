use super::*;

// Shared geometry of the two parabolic cables and their suspenders.
// Each design supplies the deck, towers, stiffening and anchorages.
pub(super) struct Suspension {
    pub(super) half_span: f32,
    pub(super) anchor: f32,
    pub(super) width: f32,
    pub(super) deck: f32,
    pub(super) crown: f32,
    pub(super) sag: f32,
    pub(super) cable: f32,
    pub(super) paint: Colour,
}

impl Suspension {
    fn hang(&self, s: &mut Site, chains: bool) {
        let r = self.cable;
        let n = s.steps(48, 32, 16);
        for z in SIDES.map(|side| self.width * side * 0.5) {
            for side in SIDES {
                let at = |t: f32| {
                    if t <= 1. {
                        Vec3::new(
                            side * self.half_span * t,
                            self.crown - self.sag * (1. - t * t),
                            z,
                        )
                    } else {
                        let u = t - 1.;
                        Vec3::new(
                            side * (self.half_span + u * (self.anchor - self.half_span)),
                            self.deck + (self.crown - self.deck) * (1. - u) * (1. - 0.27 * u),
                            z,
                        )
                    }
                };
                for i in 0..2 * n {
                    let [a, b] = [i, i + 1].map(|j| at(j as f32 / n as f32));
                    s.beam(self.paint, a, b, r);
                    if i % n != 0 {
                        s.rod(self.paint, a, a.with_y(self.deck), r * 0.34);
                        if s.full() && chains {
                            s.rod(self.paint, a - Vec3::Y * 0.72, b - Vec3::Y * 0.72, r);
                            s.rod(DARK, a - Vec3::Y, a + Vec3::Y * 0.3, r * 1.26);
                        }
                    }
                }
            }
        }
    }

    pub(super) fn steel(&self, s: &mut Site, foot: f32, depth: f32, braced: bool) {
        let c = self.paint;
        let w = self.width;
        let y = self.deck;
        self.hang(s, false);
        s.block(IRON, [0., 0., self.anchor * 2., w], y - 1.6, y);
        for side in SIDES {
            let x = self.half_span * side;
            s.taper(
                STONE,
                [x, 0., 29., w + 26.],
                foot - 12.,
                foot + 10.,
                [24., w + 18.],
            );
            for z in SIDES {
                s.taper(
                    c,
                    [x, z * w * 0.5, 15., 10.],
                    foot + 10.,
                    self.crown,
                    [8., 6.],
                );
            }
            let panel = |t: f32| {
                let h = foot + 10. + t * (self.crown - foot - 10.);
                [Vec3::new(x, h, -w * 0.5), Vec3::new(x, h, w * 0.5)]
            };
            for i in 0..=5 {
                let [a, b] = panel(i as f32 / 5.);
                if (a.y - y).abs() > 7. {
                    s.beam(c, a, b, 3.);
                }
                if i > 0 && braced && (a.y < y || panel((i - 1) as f32 / 5.)[0].y > y + 6.) {
                    let [p, q] = panel((i - 1) as f32 / 5.);
                    s.beam(c, a, q, 1.35);
                    s.beam(c, b, p, 1.35);
                }
            }
            s.lattice(c, 0.92, s.steps(144, 96, 48), |t| {
                let p = Vec3::new(self.anchor * (2. * t - 1.), y - 1., side * w * 0.49);
                [p, p - Vec3::Y * (depth - 1.)]
            });
            s.taper(
                STONE,
                [side * (self.anchor - 15.), 0., 44., w + 15.],
                foot - 8.,
                y + 2.,
                [26., w + 4.],
            );
        }
    }
}

pub(super) fn akashi(s: &mut Site) {
    Suspension {
        half_span: 995.5,
        anchor: 1955.5,
        width: 35.5,
        deck: 79.,
        crown: 283.,
        sag: 190.,
        cable: 1.15,
        paint: [170, 193, 185],
    }
    .steel(s, 0., 14., true);
    // Continue beyond the gravity anchorages onto the hills above the coast.
    for (end, height) in [(-2380., 67.), (2900., 50.)] {
        let ramp = |t: f32| {
            Vec3::new(
                end * t + 1955.5 * f32::signum(end) * (1. - t),
                79. + (height - 79.) * t,
                0.,
            )
        };
        s.roadway(IRON, [35.5, 3.], s.steps(32, 24, 16), |t| {
            ramp(if end < 0. { 1. - t } else { t })
        });
        let bays = if end < 0. { 6 } else { 13 };
        for i in 1..bays {
            let p = ramp(i as f32 / bays as f32);
            s.taper(STONE, [p.x, 0., 7., 20.], -6., p.y - 2., [5., 18.]);
        }
    }
}

pub(super) fn huajiang(s: &mut Site) {
    let jade = [71, 155, 149];
    Suspension {
        half_span: 710.,
        anchor: 1070.,
        width: 31.,
        deck: 625.,
        crown: 792.,
        sag: 143.,
        cable: 1.04,
        paint: jade,
    }
    .steel(s, 530., 10., false);
    // The entire suspended truss is well above the river. Only the
    // lighter end viaducts need intermediate supports on the rim.
    for side in SIDES {
        s.block(jade, [1257.5 * side, 0., 375., 31.], 621., 625.);
        for i in 1..=5 {
            let x = side * (1070. + i as f32 * 75.);
            s.taper(
                STONE,
                [x, 0., 10., 22.],
                530. + i as f32 * 13.,
                621.,
                [6., 16.],
            );
        }
    }
}

pub(super) fn budapest(s: &mut Site) {
    let green = [66, 98, 89];
    for side in SIDES {
        let x = side * 101.;
        s.taper(STONE, [x, 0., 20., 27.], -4., 12., [14., 22.]);
        for z in SIDES {
            s.taper(PALE, [x, z * 7., 14., 6.], 12., 31., [12., 5.]);
            // Recumbent lions on plinths beyond the ends of the chains.
            let a = side * 185.;
            s.block(STONE, [a, z * 9., 6., 3.], -2., 13.);
            s.taper(PALE, [a, z * 9., 4., 1.7], 13., 14.5, [3., 1.4]);
            s.roundel(
                PALE,
                [a + side * 1.3, z * 9.],
                &[(0.6, 14.), (1., 15.), (0.56, 15.9)],
            );
            if s.near() {
                s.block(PALE, [a + side * 2., z * 9., 1.2, 1.1], 14.5, 15.3);
            }
        }
        s.block(PALE, [x, 0., 12., 19.], 27., 36.);
        s.block(STONE, [x, 0., 14., 21.], 35., 37.);
        s.block(PALE, [x, 0., 10., 16.], 37., 39.);
    }
    if s.phase == Some("gap") {
        return;
    }
    Suspension {
        half_span: 101.,
        anchor: 187.5,
        width: 14.8,
        deck: 12.,
        crown: 34.,
        sag: 17.,
        cable: 0.34,
        paint: green,
    }
    .hang(s, true);
    s.block(IRON, [0., 0., 375., 15.], 10., 12.);
    for z in [-7., 7.] {
        s.lattice(green, 0.17, s.steps(100, 50, 20), |t| {
            [
                Vec3::new(375. * t - 187.5, 12., z),
                Vec3::new(375. * t - 187.5, 13.7, z),
            ]
        });
    }
}

pub(super) fn clifton(s: &mut Site) {
    Suspension {
        half_span: 107.,
        anchor: 171.,
        width: 9.5,
        deck: 77.,
        crown: 101.,
        sag: 19.,
        cable: 0.3,
        paint: IRON,
    }
    .hang(s, true);
    s.block(IRON, [0., 0., 412., 10.], 75., 77.);
    for side in SIDES {
        let x = side * 107.;
        let low = if side < 0. { 42. } else { 65. };
        s.taper(STONE, [x, 0., 26., 29.], low, 77., [13., 17.]);
        for z in [-5., 5.] {
            s.taper(PALE, [x, z, 9., 4.6], 77., 100., [6., 3.]);
            if s.full() {
                s.block(STONE, [x, z, 9.5, 5.], 80., 81.);
            }
        }
        s.block(STONE, [x, 0., 8., 14.], 94., 101.);
        s.block(PALE, [x, 0., 9., 15.], 100., 102.);
        s.block(STONE, [side * 189., 0., 34., 13.], 69., 75.);
    }
}

pub(super) fn maputo(s: &mut Site, ends: Option<[f32; 2]>) {
    let blue = [115, 164, 182];
    Suspension {
        half_span: 340.,
        anchor: 540.,
        width: 26.,
        deck: 65.,
        crown: 141.,
        sag: 65.,
        cable: 0.75,
        paint: blue,
    }
    .steel(s, 0., 5., false);
    // Sweep the northern viaduct back into the city past the anchorage.
    for (side, end) in SIDES.into_iter().zip(ends.unwrap_or([6., 20.])) {
        let approach = |t: f32| {
            // The street survey has two carriageways at each end. Follow
            // their midpoint, leaving the suspended span on its own axis.
            let (x, z) = if side < 0. {
                (-540. - 996. * t, 6. * t * t - 240. * t.powi(3) * (1. - t))
            } else {
                // A cubic from the straight viaduct to the northbound trunk.
                let u = ((t - 0.4) / 0.6).max(0.);
                (
                    540. + 1150. * t - 350. * u * u + 86. * u.powi(3),
                    -330. * u * u - 95. * u.powi(3),
                )
            };
            Vec3::new(x, 65. + t * (end - 65.), z)
        };
        s.roadway(PALE, [26., 3.], s.steps(64, 40, 24), |t| {
            approach(if side < 0. { 1. - t } else { t })
        });
        for i in 1..16 {
            let p = approach(i as f32 / 16.);
            s.taper(STONE, [p.x, p.z, 4., 11.], -5., p.y - 2., [5., 17.]);
        }
    }
}

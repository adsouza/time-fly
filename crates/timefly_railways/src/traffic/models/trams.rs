//! Wooden single cars, streamlined PCCs and five independently posed
//! low-floor sections. The articulation bellows belong to the suspended cars.
use super::{
    Car::{self, *},
    Model, Paint, block,
};
use crate::prelude::*;
use timefly_geom::profile;

struct TramDim {
    half: f32,
    modern: bool,
    cab: bool,
    vintage: bool,
    w: f32,
    sill: f32,
    roof: f32,
    base: f32,
    lo: f32,
    hi: f32,
    a: f32,
    b: f32,
    mid: f32,
    span: f32,
}

fn tram_palette(engine: Car) -> ([u8; 3], [u8; 3]) {
    let cream = [255, 235, 181];
    match engine {
        Lisbon => ([255, 180, 12], cream),
        StCharles => ([31, 98, 66], [224, 195, 123]),
        Canal => ([187, 39, 32], cream),
        Trolley => ([146, 46, 29], cream),
        Pcc => ([74, 159, 134], cream),
        Toronto => ([225, 27, 36], [247, 246, 237]),
        _ => ([30, 116, 177], [239, 242, 234]),
    }
}

fn tram_dim(car: Car, engine: Car) -> TramDim {
    let half = car.length() * 0.5;
    let modern = matches!(engine, Toronto | Tram);
    let cab = matches!(car, Toronto | Tram);
    let vintage = !modern && car != Pcc;
    let w = if car == Lisbon { 1.07 } else { 1.22 };
    let sill = if modern { 1.1 } else { 1.48 };
    let roof = if vintage { 3.13 } else { 2.94 };
    let base = if modern { 0.23 } else { 0.65 };
    let end = if modern { 0.23 } else { 0.15 };
    let lo = -half + end;
    let hi = half - end;
    let a = if modern { lo } else { lo + 0.86 };
    let b = if modern && !cab { hi } else { hi - 0.86 };
    TramDim {
        half,
        modern,
        cab,
        vintage,
        w,
        sill,
        roof,
        base,
        lo,
        hi,
        a,
        b,
        mid: (a + b) * 0.5,
        span: b - a,
    }
}

impl Paint {
    pub(super) fn tram(mut self, car: Car, engine: Car) -> Mesh {
        let (body, trim) = tram_palette(engine);
        let d = tram_dim(car, engine);
        self.tram_trucks(car, &d);
        self.tram_shell(&d);
        self.tram_ends(car, &d);
        self.tram_doors(car, &d);
        self.tram_roof(car, &d);
        self.tram_pantograph(car, &d);
        self.finish(body, trim)
    }

    fn tram_trucks(&mut self, car: Car, d: &TramDim) {
        if car == Joint {
            return;
        }
        let trucks: &[f32] = match car {
            Toronto | Tram => &[0.7],
            Centre => &[0.],
            Lisbon | Trolley => &[-1.42, 1.42],
            _ => &[-4.4, 4.4],
        };
        for &x in trucks {
            block(&mut self.black, [x, 0.45, 0.], [2.1, 0.32, d.w * 1.84]);
            if matches!(car, Lisbon | Trolley) {
                self.wheels(x, 0.38, false);
            } else {
                for offset in [-0.71, 0.71] {
                    self.wheels(x + offset, 0.32, false);
                }
            }
        }
    }

    fn tram_shell(&mut self, d: &TramDim) {
        // Dashboard, waist stripe, glazing, fascia and overhanging roof.
        for (layer, y, top, width) in [
            (&mut self.body, d.base, d.sill, d.w),
            (&mut self.trim, d.sill - 0.09, d.sill + 0.06, d.w + 0.015),
            (&mut self.glass, d.sill + 0.06, d.roof - 0.29, d.w - 0.044),
        ] {
            block(
                layer,
                [d.mid, (y + top) / 2., 0.],
                [d.span, top - y, width * 2.],
            );
        }
        block(
            &mut self.trim,
            [d.mid, d.roof - 0.17, 0.],
            [d.span, 0.26, d.w * 2.],
        );
        block(
            if d.vintage {
                &mut self.steel
            } else {
                &mut self.body
            },
            [d.mid, d.roof, 0.],
            [d.span + 0.04, 0.14, d.w * 2. + 0.09],
        );
        let n = (d.span / if d.vintage { 0.83 } else { 1.3 }).round() as usize;
        for i in 0..=n {
            let x = d.a + 0.06 + (d.span - 0.12) * i as f32 / n as f32;
            block(
                if d.vintage {
                    &mut self.trim
                } else {
                    &mut self.black
                },
                [x, (d.sill + d.roof - 0.3) / 2., 0.],
                [0.092, d.roof - d.sill - 0.3, 2. * d.w],
            );
        }
    }

    fn tram_ends(&mut self, car: Car, d: &TramDim) {
        for side in [-1., 1.] {
            if d.vintage {
                block(
                    &mut self.trim,
                    [d.mid, 2.49, side * d.w],
                    [d.span, 0.06, 0.06],
                );
                block(
                    &mut self.trim,
                    [d.mid, 0.79, side * d.w],
                    [d.span, 0.054, 0.045],
                );
            }
            if car == Joint {
                for i in -2..=2 {
                    block(
                        if i % 2 == 0 {
                            &mut self.black
                        } else {
                            &mut self.steel
                        },
                        [side * (d.half + 0.115 * i as f32), 1.56, 0.],
                        [0.116, 2.65, 2.26],
                    );
                }
            }
            if d.modern && (!d.cab || side < 0.) {
                continue;
            }
            self.tram_end_platform(side, d);
        }
    }

    fn tram_end_platform(&mut self, side: f32, d: &TramDim) {
        // Recessed front platform and a narrower, framed windscreen.
        let x = side * (d.hi - 0.43);
        if d.vintage {
            block(&mut self.steel, [x, d.roof, 0.], [0.98, 0.14, d.w * 2.]);
            block(&mut self.trim, [x, d.sill, 0.], [0.93, 0.1, d.w * 1.81]);
        } else if d.cab {
            // Sloped black windshield, with a red or blue visor.
            self.glass.cuboid(
                Vec3::new(d.hi + 0.08, 1.86, 0.),
                Vec3::new(0.23, 1.49, 1.93),
                Quat::from_rotation_z(0.19),
            );
            block(&mut self.body, [x, d.roof, 0.], [0.95, 0.15, 2.22]);
            block(&mut self.body, [d.hi + 0.12, 0.69, 0.], [0.34, 0.86, 1.92]);
        }
        block(
            &mut self.body,
            [x, (d.base + d.sill) / 2., 0.],
            [0.86, d.sill - d.base, d.w * 1.75],
        );
        block(
            &mut self.glass,
            [x, (d.sill + d.roof - 0.2) / 2., 0.],
            [0.84, d.roof - 0.19 - d.sill, d.w * 1.69],
        );
        block(
            &mut self.trim,
            [x, d.roof - 0.135, 0.],
            [0.9, 0.17, d.w * 1.78],
        );
        block(
            &mut self.black,
            [side * d.hi, d.roof - 0.34, 0.],
            [0.045, 0.28, 1.33],
        );
        block(
            &mut self.light,
            [side * (d.hi + 0.03), d.roof - 0.34, 0.],
            [0.03, 0.092, 0.93],
        );
        block(
            &mut self.black,
            [side * d.hi, d.base + 0.07, 0.],
            [0.19, 0.21, d.w * 1.9],
        );
        for z in [-1., 1.] {
            block(
                if d.vintage {
                    &mut self.trim
                } else {
                    &mut self.body
                },
                [side * (d.hi - 0.05), (d.sill + d.roof) / 2., z * d.w * 0.84],
                [0.09, d.roof - d.sill, 0.096],
            );
            if d.modern {
                block(
                    &mut self.light,
                    [d.hi + 0.29, 0.74, z * 0.78],
                    [0.08, 0.15, 0.35],
                );
            }
        }
        if !d.modern {
            block(&mut self.trim, [side * d.hi, 2.12, 0.], [0.048, 1.28, 0.06]);
            self.light.prism(
                Vec3::new(side * d.hi, 1.12, 0.),
                Vec3::new(side * (d.hi + 0.12), 1.12, 0.),
                0.167,
            );
        }
    }

    fn tram_doors(&mut self, car: Car, d: &TramDim) {
        if car == Centre {
            return;
        }
        for x in [d.a + 0.63, d.b - 0.63] {
            if d.modern && x < d.mid {
                continue;
            }
            for z in [-d.w, d.w] {
                block(&mut self.black, [x, 1.54, z], [1.06, 2.21, 0.035]);
                for dx in [-0.25, 0.25] {
                    block(
                        if d.vintage {
                            &mut self.body
                        } else {
                            &mut self.trim
                        },
                        [x + dx, 1.55, z * 1.024],
                        [0.46, 2.09, 0.04],
                    );
                    block(
                        &mut self.glass,
                        [x + dx, 1.89, z * 1.047],
                        [0.36, 1.23, 0.045],
                    );
                }
                if d.vintage {
                    block(&mut self.steel, [x, 0.39, z], [1.18, 0.12, 0.32]);
                }
            }
        }
    }

    fn tram_roof(&mut self, car: Car, d: &TramDim) {
        if d.vintage {
            block(
                &mut self.body,
                [0., d.roof + 0.17, 0.],
                [d.span - 0.52, 0.22, 1.24],
            );
            block(
                &mut self.trim,
                [0., d.roof + 0.32, 0.],
                [d.span - 0.32, 0.11, 1.4],
            );
        } else if car == Pcc {
            profile(
                &mut self.trim,
                &[
                    [d.lo, d.roof - 0.11, 0.11, 0.97],
                    [d.a, d.roof - 0.09, 0.39, 1.25],
                    [d.b, d.roof - 0.09, 0.39, 1.25],
                    [d.hi, d.roof - 0.11, 0.11, 0.97],
                ],
                0.,
            );
            for side in [-1., 1.] {
                block(
                    &mut self.trim,
                    [d.mid, 0.84, side * d.w],
                    [d.span, 0.09, 0.04],
                );
            }
        } else {
            block(
                &mut self.trim,
                [d.mid, d.roof + 0.14, 0.],
                [d.span - 0.26, 0.19, 1.94],
            );
        }
    }

    fn tram_pantograph(&mut self, car: Car, d: &TramDim) {
        if car == Centre {
            let elbow = Vec3::new(-1.64, 4.14, 0.);
            self.black.prism(Vec3::new(0., 3.15, 0.), elbow, 0.064);
            for z in [-0.55, 0.55] {
                self.steel.prism(elbow, Vec3::new(0., 5.24, z), 0.043);
            }
            self.black
                .prism(Vec3::new(0., 5.24, -0.95), Vec3::new(0., 5.24, 0.95), 0.053);
        } else if !d.modern {
            self.black.prism(
                Vec3::new(0., d.roof + 0.24, 0.),
                Vec3::new(-4.1, 5.16, 0.),
                0.053,
            );
        }
    }
}

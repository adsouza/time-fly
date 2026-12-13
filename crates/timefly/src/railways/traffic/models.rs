//! Original low-poly rolling stock. +X faces the direction of travel, y=0
//! is the rail head. Car lengths include the space between buffers.
mod metros;
mod trams;
mod urban;

use crate::geometry::{Builder, coloured_mesh, oval, profile, taper};
use bevy::prelude::*;
use std::f32::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Car {
    Pioneer,
    American,
    Pacific,
    Tender,
    Saloon,
    Coach,
    Diesel,
    Electric,
    Hood,
    Boxcar,
    Tank,
    Bullet,
    Express,
    Trailer,
    Lisbon,
    StCharles,
    Canal,
    Trolley,
    Pcc,
    Toronto,
    Tram,
    Joint,
    Centre,
    ChicagoCab,
    Chicago,
    NewYorkCab,
    NewYork,
    SkyTrainCab,
    SkyTrain,
    MetroCab,
    Metro,
    LightCab,
    MonoCab,
    Mono,
    HangingCab,
    Hanging,
}
use Car::*;

impl Car {
    /// Keep running gear and narrow roof equipment separate from the cabin.
    /// Each articulated section has its own mesh and follows its own pose.
    pub(super) fn body(self, mesh: &Mesh) -> crate::plants::obstacles::mobile::Body {
        let tram = matches!(
            self,
            Lisbon | StCharles | Canal | Trolley | Pcc | Toronto | Tram | Joint | Centre
        );
        let roof = if tram { 3.35 } else { 4.2 };
        crate::plants::obstacles::mobile::Body::grouped::<9>(mesh, |p| {
            let level = if p.y < 0.7 {
                0
            } else if p.y < roof {
                1
            } else {
                2
            };
            let end = self.length() * 0.24;
            3 * level
                + if p.x < -end {
                    0
                } else if p.x > end {
                    2
                } else {
                    1
                }
        })
    }

    pub fn length(self) -> f32 {
        match self {
            Lisbon | Trolley => 8.4,
            Canal | StCharles => 14.,
            Pcc => 14.5,
            Tram | Toronto => 7.2,
            Joint => 5.,
            Centre => 5.8,
            Pioneer | Saloon => 6.,
            American => 11.,
            Pacific | Tank => 15.,
            Tender => 8.,
            Boxcar => 14.,
            Hood | Diesel | Electric => 19.,
            Coach => 20.,
            ChicagoCab | Chicago => 14.7,
            NewYorkCab | NewYork => 15.6,
            SkyTrainCab | SkyTrain => 17.,
            MetroCab | Metro => 17.,
            LightCab => 13.,
            MonoCab | Mono => 12.,
            HangingCab | Hanging => 9.,
            Bullet | Express | Trailer => 24.,
        }
    }
    // Driver radius and axle centres. The crank pins describe the same
    // circle on every coupled wheel, keeping the side rod horizontal.
    fn drivers(self) -> (f32, &'static [f32]) {
        match self {
            Pioneer => (0.74, &[0.65]),
            American => (0.86, &[-3.25, -1.17]),
            Pacific => (0.96, &[-3.25, -1.1, 1.05]),
            _ => (0., &[]),
        }
    }
    pub fn funnel(self) -> Option<Vec3> {
        let h = match self {
            Pioneer => 4.75,
            American => 4.45,
            Pacific => 4.15,
            _ => return None,
        };
        Some(Vec3::new(self.length() / 2. - 1.25, h, 0.))
    }
    pub fn rods(self) -> Option<(Mesh, f32)> {
        let (radius, axles) = self.drivers();
        if axles.len() < 2 {
            return None;
        }
        let mut b = Builder::default();
        for z in [-1.09, 1.09] {
            b.prism(
                Vec3::new(axles[0], radius, z),
                Vec3::new(*axles.last().unwrap(), radius, z),
                0.095,
            );
            for &x in axles {
                block(&mut b, [x, radius, z], [0.24, 0.24, 0.16]);
            }
        }
        Some((coloured_mesh([(b, [238, 211, 159])]), radius))
    }

    pub fn mesh(self, engine: Car) -> Mesh {
        if matches!(engine, ChicagoCab | NewYorkCab | SkyTrainCab) {
            return metros::mesh(self, engine);
        }
        if matches!(engine, MetroCab | LightCab | MonoCab | HangingCab) {
            return urban::mesh(self, engine);
        }
        let mut p = Paint::default();
        if matches!(
            self,
            Lisbon | Trolley | StCharles | Canal | Pcc | Toronto | Tram | Centre | Joint
        ) {
            return p.tram(self, engine);
        }
        let l = self.length() - 0.45;
        block(
            &mut p.steel,
            [0., 0.93, 0.],
            [l, 0.27, if self == Pioneer { 1.7 } else { 2.58 }],
        );
        block(&mut p.black, [0., 0.81, 0.], [self.length(), 0.22, 0.35]);
        if let Some(stack) = self.funnel() {
            p.steam(self, l, stack);
        } else {
            for x in [-l * 0.35, l * 0.35] {
                if l > 8. {
                    for dx in [-0.95, 0.95] {
                        p.wheels(x + dx, 0.45, false);
                    }
                    block(&mut p.steel, [x, 0.59, 0.], [2.9, 0.37, 2.05]);
                } else {
                    p.wheels(x, 0.48, false);
                }
            }
            match self {
                Tender => {
                    block(&mut p.body, [0., 1.97, 0.], [l, 1.89, 2.72]);
                    oval(
                        &mut p.black,
                        Vec3::new(0., 2.8, 0.),
                        Vec3::new(3.42, 0.53, 1.22),
                    );
                    block(&mut p.trim, [0., 2.5, 0.], [l, 0.12, 2.78]);
                }
                Boxcar => {
                    block(&mut p.body, [0., 2.55, 0.], [l, 3., 2.86]);
                    for i in -6..=6 {
                        block(&mut p.steel, [i as f32, 2.55, 0.], [0.09, 3.02, 2.94]);
                    }
                    block(&mut p.body, [0., 2.54, 0.], [3.1, 2.89, 3.]);
                    block(&mut p.steel, [0., 4.05, 0.], [l, 0.14, 3.]);
                }
                Tank => {
                    let x = l * 0.49;
                    profile(
                        &mut p.steel,
                        &[
                            [-x, 2.45, 0.55, 0.55],
                            [0.85 * -x, 2.45, 1.38, 1.38],
                            [0.85 * x, 2.45, 1.38, 1.38],
                            [x, 2.45, 0.55, 0.55],
                        ],
                        0.,
                    );
                    block(&mut p.black, [0., 3.9, 0.], [1., 0.43, 1.]);
                    for x in [-3.9, 3.9] {
                        block(&mut p.trim, [x, 2.45, 0.], [0.24, 0.3, 2.82]);
                    }
                }
                Diesel | Hood | Electric => p.locomotive(self, l),
                Bullet | Express => p.nose(self, l),
                Saloon | Coach | Trailer => p.coach(self, l),
                _ => unreachable!(),
            }
        }
        let (body, trim) = match (self, engine) {
            (Boxcar, _) => ([158, 66, 40], [241, 216, 162]),
            (_, Pioneer) => ([245, 175, 32], [184, 52, 27]),
            (_, American) => ([147, 39, 31], [255, 193, 70]),
            (_, Pacific) => ([37, 105, 78], [235, 202, 116]),
            (_, Hood) => ([237, 128, 26], [254, 210, 42]),
            (_, Diesel) => ([46, 90, 137], [243, 209, 104]),
            (_, Electric) => ([193, 44, 38], [232, 220, 187]),
            (_, Bullet) => ([244, 245, 238], [36, 78, 167]),
            _ => ([224, 228, 232], [218, 38, 43]),
        };
        p.finish(body, trim)
    }
}

impl Paint {
    fn finish(self, body: [u8; 3], trim: [u8; 3]) -> Mesh {
        let mut mesh = coloured_mesh([
            (self.body, body),
            (self.trim, trim),
            (self.black, [32, 31, 34]),
            (self.steel, [84, 91, 99]),
            (self.glass, [22, 49, 65]),
            (self.light, [255, 245, 189]),
        ]);
        // The terrain camera has no ambient fill. Follow the viaducts'
        // fixed face shading so both sides of a passing train remain legible.
        let normals = mesh.remove_attribute(Mesh::ATTRIBUTE_NORMAL).unwrap();
        if let Some(bevy::mesh::VertexAttributeValues::Float32x4(colors)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR)
        {
            for (color, n) in colors.iter_mut().zip(normals.as_float3().unwrap()) {
                let shade = 0.73 + 0.27 * n[1] + 0.14 * n[0] + 0.06 * n[2];
                for c in &mut color[..3] {
                    *c *= shade;
                }
            }
        }
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
        mesh
    }
}

fn block(b: &mut Builder, c: [f32; 3], s: [f32; 3]) {
    b.cuboid(c.into(), s.into(), Quat::IDENTITY);
}

#[derive(Default)]
struct Paint {
    body: Builder,
    trim: Builder,
    black: Builder,
    steel: Builder,
    glass: Builder,
    light: Builder,
}

impl Paint {
    fn wheels(&mut self, x: f32, r: f32, driver: bool) {
        for side in [-1., 1.] {
            let pos = |z: f32| Vec3::new(x, r, z * side);
            taper(&mut self.black, pos(0.64), pos(0.91), r, r);
            let hub = if driver { r * 0.76 } else { 0.21 };
            taper(
                if driver {
                    &mut self.body
                } else {
                    &mut self.steel
                },
                pos(0.91),
                pos(0.98),
                hub,
                hub,
            );
            if driver {
                for i in 0..5 {
                    self.trim.cuboid(
                        pos(1.),
                        Vec3::new(1.5 * r, 0.048, 0.045),
                        Quat::from_rotation_z(i as f32 * PI / 5.),
                    );
                }
            }
        }
    }

    fn steam(&mut self, car: Car, l: f32, stack: Vec3) {
        let (r, axles) = car.drivers();
        for &x in axles {
            self.wheels(x, r, true);
        }
        if car == Pioneer {
            self.wheels(-1.98, 0.46, false);
        } else {
            for dx in [1.3, 3.05] {
                self.wheels(l / 2. - dx, 0.47, false);
            }
            if car == Pacific {
                self.wheels(-5.74, 0.57, false);
            }
            let cab = 1.4 - l / 2.;
            block(&mut self.body, [cab, 2.45, 0.], [2.75, 2.82, 2.79]);
            block(&mut self.glass, [cab, 3.02, 0.], [1.8, 0.95, 2.85]);
            block(&mut self.black, [cab, 3.96, 0.], [3.2, 0.2, 3.]);
            block(&mut self.trim, [cab, 2.35, 0.], [2.8, 0.1, 2.85]);
        }
        let (back, h, r) = if car == Pioneer {
            (-1.48, 1.84, 0.68)
        } else {
            (2.6 - l / 2., 2.33, 1.03)
        };
        let front = l / 2. - 0.24;
        let section = |x| [x, h, r, r];
        profile(&mut self.body, &[section(back), section(front - 1.25)], 0.);
        profile(
            &mut self.black,
            &[section(front - 1.25), section(front)],
            0.,
        );
        for t in [0.1, 0.42, 0.74] {
            let x = back + (front - back - 1.25) * t;
            profile(
                &mut self.trim,
                &[[x, h, r + 0.03, r + 0.03], [x + 0.1, h, r + 0.03, r + 0.03]],
                0.,
            );
        }
        taper(
            &mut self.black,
            Vec3::new(stack.x, h, 0.),
            stack,
            0.24,
            0.21,
        );
        let flare = if car == American { 0.55 } else { 0.3 };
        taper(&mut self.black, stack - Vec3::Y * 0.53, stack, 0.19, flare);
        taper(
            &mut self.trim,
            Vec3::new(back + 0.8, h, 0.),
            Vec3::new(back + 0.8, h + r + 0.35, 0.),
            0.32,
            0.26,
        );
        block(&mut self.trim, [front, 1., 0.], [0.38, 0.44, 2.62]);
        oval(
            &mut self.light,
            Vec3::new(front, h + 0.5, 0.),
            Vec3::splat(0.2),
        );
    }

    fn windows(&mut self, centre: f32, length: f32, n: usize) {
        let step = length / n as f32;
        for i in 0..n {
            let x = centre - length / 2. + step * (i as f32 + 0.5);
            block(&mut self.glass, [x, 2.85, 0.], [step * 0.78, 0.79, 2.93]);
        }
    }
    fn coach(&mut self, car: Car, l: f32) {
        block(&mut self.body, [0., 2.38, 0.], [l, 2.65, 2.88]);
        block(&mut self.trim, [0., 2.2, 0.], [l, 0.24, 2.94]);
        self.windows(0., l - 1., if car == Saloon { 3 } else { 12 });
        for x in [-l / 2. + 0.55, l / 2. - 0.55] {
            block(&mut self.steel, [x, 2.29, 0.], [0.85, 2.21, 2.96]);
            block(&mut self.glass, [x, 2.82, 0.], [0.59, 0.78, 3.]);
        }
        if car == Trailer {
            block(&mut self.body, [0., 0.76, 0.], [l, 0.68, 2.85]);
            block(&mut self.body, [0., 3.77, 0.], [l, 0.19, 2.58]);
        } else {
            profile(
                &mut self.steel,
                &[[-l / 2., 3.68, 0.36, 1.56], [l / 2., 3.68, 0.36, 1.56]],
                0.,
            );
        }
    }
    fn locomotive(&mut self, car: Car, l: f32) {
        let w = if car == Hood { 1.92 } else { 2.79 };
        block(&mut self.body, [0., 2.4, 0.], [l, 2.72, w]);
        block(&mut self.trim, [0., 1.58, 0.], [l, 0.38, w + 0.04]);
        block(&mut self.steel, [0., 3.8, 0.], [l, 0.22, w]);
        for i in -8..=8 {
            block(
                &mut self.black,
                [i as f32 * 0.5, 3., 0.],
                [0.22, 1., w + 0.05],
            );
        }
        let cab = l / 2. - if car == Hood { 3.4 } else { 1.61 };
        block(&mut self.body, [cab, 2.68, 0.], [3.25, 3.18, 2.97]);
        block(&mut self.glass, [cab, 3.46, 0.], [3.3, 0.86, 3.]);
        block(&mut self.steel, [cab, 4.24, 0.], [3.44, 0.24, 3.07]);
        for s in [-1., 1.] {
            block(&mut self.body, [cab + 1.6, 3.5, 1.47 * s], [0.18, 1., 0.15]);
            block(
                &mut self.light,
                [l / 2., 2.16, 0.62 * s],
                [0.16, 0.28, 0.38],
            );
            if car == Hood {
                self.steel.prism(
                    Vec3::new(-9., 1.98, s * 1.34),
                    Vec3::new(4.2, 1.98, s * 1.34),
                    0.05,
                );
                for i in -4..=2 {
                    block(
                        &mut self.steel,
                        [i as f32 * 2., 1.51, s * 1.34],
                        [0.07, 1., 0.07],
                    );
                }
            }
        }
        if car == Electric {
            for s in [-1., 1.] {
                let elbow = Vec3::new(-3., 4.64, 0.);
                self.black
                    .prism(Vec3::new(-3. + s * 1.55, 3.86, 0.), elbow, 0.075);
                self.black
                    .prism(elbow, Vec3::new(-3. + s * 1.55, 5.3, 0.), 0.075);
                block(&mut self.steel, [-3. + s * 1.55, 5.3, 0.], [0.16, 0.12, 2.]);
            }
        }
    }
    fn nose(&mut self, car: Car, l: f32) {
        let x = l / 2.;
        let b = if car == Bullet { x - 9. } else { x - 5.5 };
        let len = b + x;
        block(&mut self.body, [-x + len / 2., 2.13, 0.], [len, 3.45, 2.88]);
        self.windows(-x + len / 2., len - 1., 7);
        block(&mut self.trim, [-x + len / 2., 2.2, 0.], [len, 0.24, 2.94]);
        profile(
            &mut self.body,
            &[
                [b - 0.1, 2.13, 1.72, 1.52],
                [b + 1.5, 2.05, 1.62, 1.49],
                [b + 3.5, 1.58, 1.06, 1.37],
                [x - 0.5, 1.23, 0.58, 0.87],
                [x, 1.21, 0.26, 0.38],
            ],
            0.,
        );
        profile(
            &mut self.glass,
            &[
                [b + 0.4, 3.05, 0.72, 1.22],
                [b + 1.5, 2.91, 0.83, 1.21],
                [b + 3.6, 2.4, 0.32, 0.95],
            ],
            0.,
        );
        for s in [-1., 1.] {
            self.trim.prism(
                Vec3::new(b, 2.2, s * 1.44),
                Vec3::new(x - 0.4, 1.26, s * 0.79),
                0.112,
            );
            oval(
                &mut self.light,
                Vec3::new(x - 1., 1.66, s * 0.65),
                Vec3::new(0.42, 0.14, 0.24),
            );
        }
    }
}

#[cfg(test)]
mod collision_tests {
    use super::*;
    use bevy::math::DVec3;

    #[test]
    fn individual_cars_cover_the_cabin_but_leave_the_track_ahead_open() {
        for (car, engine) in [
            (Coach, Diesel),
            (Lisbon, Lisbon),
            (Joint, Toronto),
            (Centre, Tram),
            (Pacific, Pacific),
            (Chicago, ChicagoCab),
            (NewYork, NewYorkCab),
            (SkyTrain, SkyTrainCab),
            (Metro, MetroCab),
            (LightCab, LightCab),
            (Mono, MonoCab),
            (Hanging, HangingCab),
        ] {
            let mut body = car.body(&car.mesh(engine));
            let mut boxes = vec![];
            body.publish(default(), GlobalTransform::IDENTITY, 0., &mut boxes);
            let hit = |x, y| boxes.iter().any(|o| o.holds(DVec3::new(x, y, 0.), 0.1));
            assert!(hit(0., if car == Hanging { -2. } else { 1.8 }), "{car:?}");
            assert!(!hit(f64::from(car.length()) / 2. + 1., 1.8), "{car:?}");
            assert!(!hit(0., 8.), "{car:?}");
        }
    }
}

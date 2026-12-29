//! What a cart, carriage or horse bus stands on: its wheels, and the measures of its body.
use super::*;
use std::f32::consts::TAU;

/// How a wheel is made.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Rim {
    /// Wooden spokes of this paint, so many of them, in an iron tyre.
    Spoked(Paint, u8),
    /// Planks pegged together.
    Solid([u8; 3]),
    /// The same with a star of many colours, as in Costa Rica.
    Star,
}

/// The measures of a body that animals draw.
#[derive(Copy, Clone, Debug)]
pub struct Body {
    /// Its highest point, and half its width (m).
    pub top: f32,
    pub side: f32,
    /// Where it starts behind its animals, and where it ends (m along it).
    pub front: f32,
    pub back: f32,
    /// The radii (m) of its front and back wheels, and how far each stands from the middle. The
    /// front one is 0 where there are but two.
    pub(super) wheels: [f32; 2],
    pub(super) apart: f32,
    pub(super) rim: Rim,
    /// Where the driver sits.
    pub(super) seat: [f32; 3],
}

impl Body {
    /// Where the driver's hands are.
    pub(super) fn hands(&self) -> [f32; 3] {
        let [x, y, z] = self.seat;
        [x + 0.36, y + 0.28, z]
    }
}

/// The body of what animals draw.
pub fn body(kind: Kind) -> Option<Body> {
    match kind {
        Kind::Knifeboard => Some(horses::KNIFEBOARD),
        Kind::GardenSeat => Some(horses::GARDEN_SEAT),
        Kind::Cart(cart) => Some(carts::body(cart)),
        _ => None,
    }
}

pub(super) fn back_axle(kind: Kind, body: &Body) -> Vec3 {
    let build = kind.build();
    let x = build.length_m / 2.0 - build.front_m - build.wheelbase_m;
    Vec3::new(x as f32, body.wheels[1], 0.0)
}

/// The points of a wheel's face about its axle, `z` along it.
fn face(z: f32) -> impl Fn(f32, f32) -> Vec3 {
    move |t: f32, r: f32| {
        let (sin, cos) = (TAU * t).sin_cos();
        Vec3::new(cos * r, sin * r, z)
    }
}

/// A wheel about the axle, its middle `z` along it.
pub(super) fn wheel(shapes: &mut Shapes, rim: Rim, radius: f32, z: f32) {
    match rim {
        Rim::Spoked(spokes, count) => spoked(shapes, radius, z, (spokes, count)),
        Rim::Solid(wood) => solid(shapes, radius, z, wood),
        Rim::Star => {
            solid(shapes, radius, z, [196, 74, 30]);
            star(shapes, radius, z);
        }
    }
}

fn spoked(shapes: &mut Shapes, radius: f32, z: f32, (spokes, count): (Paint, u8)) {
    const FELLOES: usize = 20;
    let at = face(z);
    for k in 0..FELLOES {
        let t = k as f32 / FELLOES as f32;
        let turn = Quat::from_rotation_z(TAU * t);
        let long = TAU * radius / FELLOES as f32 * 1.04;
        for (paint, r, deep, wide) in [
            (Paint::Fixed(BLACK), radius - 0.012, 0.024, 0.07),
            (spokes, radius - 0.05, 0.055, 0.06),
        ] {
            let size = Vec3::new(deep, long, wide);
            shapes.of(paint).cuboid(at(t, r), size, turn);
        }
    }
    let wood = shapes.of(spokes);
    for k in 0..count {
        let t = f32::from(k) / f32::from(count);
        taper(wood, at(t, 0.05), at(t, radius - 0.05), 0.022, 0.016);
    }
    hub(wood, z);
}

fn hub(b: &mut Builder, z: f32) {
    let (axle, hub) = (Vec3::Z * 0.1, Vec3::Z * z);
    taper(b, hub - axle, hub + axle, 0.085, 0.085);
}

fn solid(shapes: &mut Shapes, radius: f32, z: f32, wood: [u8; 3]) {
    const THICK_M: f32 = 0.09;
    let out = z + z.signum() * THICK_M / 2.0;
    disc(shapes.fixed(BLACK), 0.0, 0.0, out, radius, THICK_M);
    let out = out + z.signum() * 0.008;
    disc(
        shapes.fixed(wood),
        0.0,
        0.0,
        out,
        radius - 0.03,
        THICK_M + 0.016,
    );
    // The battens that hold its planks.
    let dark = shapes.fixed(wood.map(|c| c / 3 * 2));
    if wood != [196, 74, 30] {
        for y in [-0.36, 0.36] {
            let long = 1.7 * radius;
            block(dark, [0.0, y * radius, z], [long, 0.09, THICK_M + 0.05]);
        }
    }
    hub(dark, z);
}

/// The rays that Costa Rica's painters lay on a wheel, light on one side and dark on the other,
/// within a ring of dots.
fn star(shapes: &mut Shapes, radius: f32, z: f32) {
    const RAYS: usize = 16;
    const RINGS: [([u8; 3], [u8; 3], f32, f32); 2] = [
        ([250, 246, 232], [30, 92, 150], 0.88, 0.4),
        ([246, 200, 40], [24, 120, 74], 0.56, 0.2),
    ];
    let out = z.signum();
    for (coat, (light, dark, tip, foot)) in RINGS.into_iter().enumerate() {
        let at = face(z + out * (0.058 + 0.006 * coat as f32));
        for k in 0..RAYS {
            let t = |half: i32| (2 * k as i32 + half) as f32 / (2 * RAYS) as f32;
            let (point, root) = (at(t(0), radius * tip), at(t(0), radius * 0.1));
            for (paint, side) in [(light, -1), (dark, 1)] {
                let corner = at(t(side), radius * foot);
                let ends = if (side > 0) == (out > 0.0) {
                    [root, point, corner]
                } else {
                    [root, corner, point]
                };
                shapes.fixed(paint).add(&ends, &[[0, 1, 2]]);
            }
        }
    }
    let at = face(z + out * 0.056);
    for k in 0..RAYS {
        let p = at((k as f32 + 0.5) / RAYS as f32, radius * 0.86);
        disc(shapes.fixed([250, 246, 232]), p.x, p.y, p.z, 0.028, 0.004);
    }
}

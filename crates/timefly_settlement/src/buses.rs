//! London's double-deckers of every age, Karachi's minibus, New York's ambulances and cabs, cars
//! that drive themselves, three-wheelers for hire, and the carts and carriages of any town
//! ([`Kind`]). Each model looks along +X with y = 0 the road and its middle at the origin; the
//! pavement is on its left (−Z) where one keeps left. What animals draw is modelled in parts, for
//! they and its wheels move ([`beasts`]).
use crate::prelude::*;
use bevy_mesh::Mesh;
use canvas::Canvas;
use timefly_core::transport::buses::carts::Cart;
use timefly_core::transport::buses::kinds::Kind;
use timefly_geom::{Builder, taper};

mod ambulance;
pub mod beasts;
mod canvas;
pub mod cars;
mod carts;
mod display;
mod driver;
mod half_cab;
mod horses;
pub mod lands;
mod low_floor;
mod metrobus;
mod minibus;
mod ns;
mod passengers;
mod trikes;
mod wheels;

pub use display::routes;
pub use driver::{DRIVERS, Locals, driver};
pub use passengers::{Seat, passenger, seats, taken};

const RED: [u8; 3] = [200, 24, 32];
const GLASS: [u8; 3] = [46, 56, 66];
const BLACK: [u8; 3] = [26, 27, 30];
const GREY: [u8; 3] = [150, 153, 156];
const WHITE: [u8; 3] = [240, 240, 232];
const TAIL: [u8; 3] = [150, 14, 18];
const YELLOW: [u8; 3] = [236, 196, 40];
const CREAM: [u8; 3] = [226, 214, 180];
const WOOD: [u8; 3] = [132, 98, 62];

/// What a part is painted.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Paint {
    /// Paint, glass or metal of this colour, the same on every bus of its kind.
    Fixed([u8; 3]),
    /// Lit from within.
    Lit([u8; 3]),
    /// The bus's own two colours ([`livery`]).
    Livery,
    Trim,
    /// A lamp that flashes while an ambulance is on a call, in one of two turns.
    Flash([u8; 3], bool),
    /// Its animals' coats, and their manes and tails ([`beasts::coat`]).
    Coat,
    Mane,
}

/// One mesh for each paint.
pub type Parts = Vec<(Paint, Mesh)>;

/// The shapes of a model as they are built up, by paint.
#[derive(Default)]
struct Shapes(Vec<(Paint, Builder)>);

impl Shapes {
    fn of(&mut self, paint: Paint) -> &mut Builder {
        let k = self.0.iter().position(|(p, _)| *p == paint);
        let k = k.unwrap_or_else(|| {
            self.0.push((paint, Builder::default()));
            self.0.len() - 1
        });
        &mut self.0[k].1
    }

    fn fixed(&mut self, colour: [u8; 3]) -> &mut Builder {
        self.of(Paint::Fixed(colour))
    }

    /// The parts of something round all over: a person, or a car.
    fn round_parts(self) -> Parts {
        let mesh = |(paint, b): (Paint, Builder)| (paint, b.smooth_mesh());
        self.0.into_iter().map(mesh).collect()
    }

    fn parts(self) -> Parts {
        let mesh = |(paint, b): (Paint, Builder)| match paint {
            // A horse is round.
            Paint::Coat | Paint::Mane => (paint, b.smooth_mesh()),
            _ => (paint, b.mesh()),
        };
        self.0.into_iter().map(mesh).collect()
    }
}

/// The body's outline at one height: its front, back and sides, and how far its corners are cut.
#[derive(Copy, Clone, Debug)]
struct Level {
    y: f32,
    front: f32,
    back: f32,
    side: f32,
    cut: f32,
}

const fn level(y: f32, front: f32, back: f32, side: f32, cut: f32) -> Level {
    Level {
        y,
        front,
        back,
        side,
        cut,
    }
}

impl Level {
    fn ring(self) -> [Vec3; 8] {
        let (f, b, s, c) = (self.front, -self.back, self.side, self.cut);
        // A short body's back corners are cut less, or they would cross the front ones.
        let e = c.min(f - c - b).max(0.0);
        [
            (f, -s + c),
            (f, s - c),
            (f - c, s),
            (b + e, s),
            (b, s - e),
            (b, -s + e),
            (b + e, -s),
            (f - c, -s),
        ]
        .map(|(x, z)| Vec3::new(x, self.y, z))
    }
}

/// A closed body through `levels`, from the bottom up.
fn hull(b: &mut Builder, levels: &[Level]) {
    for pair in levels.windows(2) {
        let (low, high) = (pair[0].ring(), pair[1].ring());
        for k in 0..8 {
            let j = (k + 1) % 8;
            b.add(&[low[k], high[k], high[j], low[j]], &[[0, 1, 2], [0, 2, 3]]);
        }
    }
    let fan: Vec<[usize; 3]> = (1..7).map(|k| [0, k + 1, k]).collect();
    let under: Vec<[usize; 3]> = fan.iter().map(|&[a, b, c]| [a, c, b]).collect();
    let (bottom, top) = (levels[0], levels[levels.len() - 1]);
    b.add(&bottom.ring(), &under);
    b.add(&top.ring(), &fan);
}

fn block(b: &mut Builder, centre: [f32; 3], size: [f32; 3]) {
    b.cuboid(centre.into(), size.into(), Quat::IDENTITY);
}

/// The block between two opposite corners.
fn span(b: &mut Builder, low: [f32; 3], high: [f32; 3]) {
    let (low, high) = (Vec3::from(low), Vec3::from(high));
    b.cuboid((low + high) * 0.5, high - low, Quat::IDENTITY);
}

/// A disc on the bus's side `z` (its outer face), `thick` deep.
fn disc(b: &mut Builder, x: f32, y: f32, z: f32, radius: f32, thick: f32) {
    const SIDES: usize = 20;
    let face = |z: f32| {
        std::array::from_fn::<Vec3, SIDES, _>(|k| {
            // Counter-clockwise as seen from its outer side.
            let turn = std::f32::consts::TAU * k as f32 / SIDES as f32 * z.signum();
            Vec3::new(x + radius * turn.cos(), y + radius * turn.sin(), z)
        })
    };
    let (outer, inner) = (face(z), face(z - z.signum() * thick));
    for k in 0..SIDES {
        let j = (k + 1) % SIDES;
        let rim = [inner[k], inner[j], outer[j], outer[k]];
        b.add(&rim, &[[0, 1, 2], [0, 2, 3]]);
    }
    let fan: Vec<[usize; 3]> = (1..SIDES - 1).map(|k| [0, k, k + 1]).collect();
    b.add(&outer, &fan);
    let back: Vec<[usize; 3]> = fan.iter().map(|&[a, b, c]| [a, c, b]).collect();
    b.add(&inner, &back);
}

/// A motor bus's axles (m along it) and half its length and width.
#[derive(Copy, Clone)]
struct Frame {
    end: f32,
    side: f32,
    axles: [f32; 2],
}

impl Frame {
    fn of(kind: Kind, side: f32) -> Frame {
        let build = kind.build();
        let end = build.length_m / 2.0;
        let front = end - build.front_m;
        Frame {
            end: end as f32,
            side,
            axles: [front, front - build.wheelbase_m].map(|x| x as f32),
        }
    }

    /// Its four wheels, `radius` m, each in a dark arch, with hubs painted `hub`.
    fn wheels(self, shapes: &mut Shapes, radius: f32, hub: [u8; 3]) {
        for x in self.axles {
            for side in [-self.side, self.side] {
                let out = |m: f32| side + side.signum() * m;
                let black = shapes.fixed(BLACK);
                disc(black, x, radius + 0.14, out(0.008), radius + 0.12, 0.3);
                disc(black, x, radius, out(0.02), radius, 0.35);
                disc(shapes.fixed(hub), x, radius, out(0.035), radius * 0.56, 0.1);
            }
        }
    }
}

/// A motor bus's meshes without its signs; the body of what animals draw without them, its wheels
/// and its driver.
pub fn model(kind: Kind) -> Parts {
    let mut shapes = Shapes::default();
    match kind {
        Kind::Knifeboard => horses::knifeboard(&mut shapes),
        Kind::GardenSeat => horses::garden_seat(&mut shapes),
        Kind::Ns => ns::build(&mut shapes),
        Kind::Rt | Kind::Routemaster => half_cab::build(kind, &mut shapes),
        Kind::Metrobus => metrobus::build(&mut shapes),
        Kind::LowFloor => low_floor::build(&mut shapes),
        Kind::Minibus => minibus::build(&mut shapes),
        Kind::NycEms | Kind::Fdny => ambulance::build(kind, &mut shapes),
        Kind::Car(car) => {
            cars::build(car, &mut shapes);
            return shapes.round_parts();
        }
        Kind::Trike(trike, _) => {
            trikes::build(trike, &mut shapes);
            return shapes.round_parts();
        }
        Kind::Cart(cart) => carts::build(cart, &mut shapes),
    }
    shapes.parts()
}

/// The mesh of a bus's signs as it runs on `routes(kind)[route]`.
pub fn displays(kind: Kind, route: usize) -> (Paint, Mesh) {
    display::signs(kind, route)
}

/// The two colours of the bus `id` of `kind`, which runs on `routes(kind)[id % routes.len()]`:
/// the horse buses of a line were known by theirs, and no two of Karachi's minibuses are alike.
pub fn livery(kind: Kind, id: usize) -> [[u8; 3]; 2] {
    match kind {
        Kind::Minibus => minibus::colours(id),
        Kind::Knifeboard | Kind::GardenSeat => [horses::livery(id % routes(kind).len()); 2],
        Kind::Car(car) => cars::livery(car, id),
        Kind::Trike(_, hue) => trikes::livery(hue, id),
        Kind::Cart(cart) => carts::livery(cart, id),
        _ => [RED; 2],
    }
}

/// How high (m) a bus is.
pub fn height_m(kind: Kind) -> f32 {
    match kind {
        Kind::Knifeboard => horses::KNIFEBOARD.top,
        Kind::GardenSeat => horses::GARDEN_SEAT.top,
        Kind::Ns => ns::HEIGHT_M,
        Kind::Rt => half_cab::RT.height,
        Kind::Routemaster => half_cab::ROUTEMASTER.height,
        Kind::Metrobus => metrobus::HEIGHT_M,
        Kind::LowFloor => low_floor::HEIGHT_M,
        Kind::Minibus => minibus::HEIGHT_M,
        Kind::NycEms | Kind::Fdny => ambulance::HEIGHT_M,
        Kind::Car(car) => cars::size(car)[0],
        Kind::Trike(trike, _) => trikes::size(trike)[0],
        Kind::Cart(cart) => carts::body(cart).top,
    }
}

/// Half a bus's width (m).
fn half_width_m(kind: Kind) -> f32 {
    match kind {
        Kind::Knifeboard => horses::KNIFEBOARD.side,
        Kind::GardenSeat => horses::GARDEN_SEAT.side,
        Kind::Ns => ns::SIDE,
        Kind::Rt => half_cab::RT.side,
        Kind::Routemaster => half_cab::ROUTEMASTER.side,
        Kind::Metrobus => metrobus::SIDE,
        Kind::LowFloor => low_floor::SIDE,
        Kind::Minibus => minibus::SIDE,
        Kind::NycEms | Kind::Fdny => ambulance::SIDE,
        Kind::Car(car) => cars::size(car)[1],
        Kind::Trike(trike, _) => trikes::size(trike)[1],
        Kind::Cart(cart) => carts::body(cart).side,
    }
}

/// The boxes (centre and half size, m) that a fly bumps into, without the animals that draw it
/// ([`beasts::solid`]).
pub fn solid(kind: Kind) -> [(Vec3, Vec3); 1] {
    let low = 0.24;
    let end = kind.build().length_m as f32 / 2.0;
    let [front, back] = match (kind, wheels::body(kind)) {
        (Kind::Cart(_), Some(body)) => [body.front, body.back],
        (_, Some(body)) => [body.front, -end],
        _ => [end, -end],
    };
    let half = Vec3::new(
        (front - back) / 2.0,
        (height_m(kind) - low) / 2.0,
        half_width_m(kind),
    );
    [(Vec3::new(front - half.x, low + half.y, 0.0), half)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::transport::buses::cars::Car;

    pub(super) fn points(mesh: &Mesh) -> Vec<Vec3> {
        let p = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        p.as_float3()
            .unwrap()
            .iter()
            .map(|&p| Vec3::from(p))
            .collect()
    }

    #[test]
    fn a_bus_is_as_big_as_its_box_and_stands_on_its_wheels() {
        for kind in Kind::every() {
            let mut all: Vec<Vec3> = model(kind).iter().flat_map(|(_, m)| points(m)).collect();
            if let Some(lidar) = cars::spinner(kind) {
                let up = lidar.parts.iter().flat_map(|(_, m)| points(m));
                all.extend(up.map(|p| p + lidar.at));
            }
            if let (Kind::Cart(_), Some(body)) = (kind, wheels::body(kind)) {
                // Without its shafts, which the animals' own box holds.
                all.retain(|p| p.x < body.front + 0.14);
            }
            let low = all.iter().copied().reduce(Vec3::min).unwrap();
            let high = all.iter().copied().reduce(Vec3::max).unwrap();
            let [(centre, half)] = solid(kind);
            assert!((high.y - height_m(kind)).abs() < 0.02, "{kind:?} {high}");
            assert!((high.x - low.x - half.x * 2.0).abs() < 0.25, "{kind:?}");
            if kind.is_drawn() {
                assert!(low.y > 0.2, "{kind:?} {low}");
            } else {
                assert!(low.y.abs() < 0.06, "{kind:?} {low}");
            }
            // Only the mirrors, steps and lamps stand out of it, and the board that the driver
            // of a Conestoga wagon rides on.
            let aside = if kind == Kind::Cart(Cart::Conestoga) {
                0.45
            } else {
                0.3
            };
            for p in &all {
                let out = (*p - centre).abs() - half;
                assert!(
                    out.x < 0.15 && out.y < 0.25 && out.z < aside,
                    "{kind:?} {p}"
                );
            }
        }
    }

    #[test]
    fn faces_of_the_hull_look_outward() {
        let mut b = Builder::default();
        let l = |y| level(y, 3.0, 3.0, 1.0, 0.2);
        hull(&mut b, &[l(0.0), l(2.0)]);
        for [p, q, r] in b.faces() {
            let normal = (q - p).cross(r - p);
            let out = (p + q + r) / 3.0 - Vec3::Y;
            assert!(normal.dot(out) > 0.0, "{p} {q} {r}");
        }
    }

    #[test]
    fn every_route_is_signed_where_it_can_be_read() {
        for kind in Kind::ALL {
            let [(centre, half)] = solid(kind);
            for route in 0..routes(kind).len() {
                let (_, mesh) = displays(kind, route);
                let all = points(&mesh);
                assert!(all.iter().any(|p| p.z < -half.z * 0.8), "{kind:?}");
                if !kind.is_drawn() {
                    let front = all.iter().any(|p| p.x > half.x - 0.7);
                    let back = all.iter().any(|p| p.x < -half.x + 0.7);
                    assert!(front && back, "{kind:?}");
                }
                for p in &all {
                    let out = (*p - centre).abs() - half;
                    assert!(out.max_element() < 0.12, "{kind:?} {p}");
                }
            }
        }
    }

    #[test]
    fn only_what_is_painted_in_many_colours_comes_in_many() {
        for kind in Kind::every() {
            let painted = model(kind)
                .iter()
                .any(|(p, _)| matches!(p, Paint::Livery | Paint::Trim));
            let colours: std::collections::HashSet<_> = (0..5).map(|id| livery(kind, id)).collect();
            assert_eq!(painted, colours.len() > 1, "{kind:?}");
            if !matches!(kind, Kind::Cart(_)) {
                // A cab could be any colour before 1967.
                let old = matches!(kind, Kind::Car(Car::ModelK | Car::CheckerA4));
                let any = matches!(kind, Kind::Minibus | Kind::Trike(..));
                let differ = kind.is_drawn() || any || old;
                assert_eq!(painted, differ, "{kind:?}");
            }
        }
    }
}

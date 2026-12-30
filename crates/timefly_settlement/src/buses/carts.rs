//! The carts, wagons and carriages of the towns before the motor car
//! ([`timefly_core::transport::buses::carts`]), without their animals ([`beasts`]), wheels
//! ([`wheels`]) and drivers ([`driver`]). The sizes are close to photographs, prints and pieces in
//! museums; the paints are those most often seen.
use super::*;
use beasts::reins;
use wheels::{Body, Rim};

mod carriages;
mod farm;
mod tilted;

pub(super) const TIMBER: [u8; 3] = [142, 110, 74];
pub(super) const OLD_TIMBER: [u8; 3] = [118, 98, 76];
pub(super) const CANVAS: [u8; 3] = [224, 216, 194];
pub(super) const SACKING: [u8; 3] = [178, 154, 114];
pub(super) const LAMP: [u8; 3] = [214, 178, 92];

/// Where a cart's axles are along it (m): the front one, or the middle of the animals of one with
/// two wheels, and the back one.
#[derive(Copy, Clone)]
struct Plan {
    front: f32,
    back: f32,
}

/// Where the back axle of a cart is.
pub(super) fn back(cart: Cart) -> f32 {
    Plan::of(cart).back
}

impl Plan {
    fn of(cart: Cart) -> Plan {
        let build = Kind::Cart(cart).build();
        let front = build.length_m / 2.0 - build.front_m;
        Plan {
            front: front as f32,
            back: (front - build.wheelbase_m) as f32,
        }
    }
}

/// The measures of a cart: from its back axle, but for the top.
struct Size {
    top: f32,
    side: f32,
    /// How far (m) it reaches before its back axle and behind it.
    reach: [f32; 2],
    wheels: [f32; 2],
    apart: f32,
    rim: Rim,
    seat: [f32; 3],
}

const fn spoked(colour: [u8; 3]) -> Rim {
    Rim::Spoked(Paint::Fixed(colour), 12)
}

fn size(cart: Cart) -> Size {
    let livery = Rim::Spoked(Paint::Trim, 12);
    let size = |top, side, reach, wheels, apart, rim, seat| Size {
        top,
        side,
        reach,
        wheels,
        apart,
        rim,
        seat,
    };
    match cart {
        Cart::FarmCart => size(
            1.67,
            0.84,
            [1.12, 1.15],
            [0.0, 0.66],
            0.84,
            livery,
            [0.98, 1.42, 0.0],
        ),
        Cart::FarmWagon => size(
            2.3,
            0.97,
            [2.75, 0.8],
            [0.48, 0.62],
            0.88,
            livery,
            [2.42, 1.62, 0.0],
        ),
        Cart::Stagecoach => size(
            2.74,
            0.88,
            [2.45, 0.9],
            [0.52, 0.68],
            0.88,
            livery,
            [2.1, 2.12, 0.0],
        ),
        Cart::Dray => size(
            1.88,
            0.92,
            [2.8, 0.85],
            [0.46, 0.58],
            0.9,
            livery,
            [2.45, 1.78, 0.0],
        ),
        Cart::Hansom => size(
            2.34,
            0.84,
            [1.05, 1.0],
            [0.0, 0.7],
            0.84,
            livery,
            [-0.86, 2.02, 0.0],
        ),
        Cart::Cab => size(
            2.2,
            0.8,
            [2.2, 0.62],
            [0.42, 0.56],
            0.8,
            livery,
            [1.78, 1.62, 0.0],
        ),
        Cart::Omnibus => size(
            2.53,
            0.99,
            [2.3, 1.05],
            [0.44, 0.58],
            0.94,
            livery,
            [1.88, 2.2, 0.0],
        ),
        Cart::DeliveryVan => size(
            2.46,
            0.86,
            [2.3, 0.74],
            [0.44, 0.58],
            0.86,
            livery,
            [1.7, 1.4, 0.0],
        ),
        Cart::Conestoga => size(
            3.32,
            0.92,
            [3.6, 1.45],
            [0.56, 0.74],
            0.92,
            spoked([176, 48, 36]),
            [0.72, 1.12, -1.12],
        ),
        Cart::CapeWagon => size(
            2.87,
            0.88,
            [3.3, 0.95],
            [0.5, 0.72],
            0.88,
            spoked([150, 52, 40]),
            [2.86, 1.62, 0.0],
        ),
        Cart::BullockCart => size(
            1.97,
            0.9,
            [1.3, 1.4],
            [0.0, 0.78],
            0.9,
            spoked(TIMBER),
            [1.0, 1.2, 0.0],
        ),
        Cart::SolidCart => size(
            1.66,
            0.8,
            [1.1, 1.2],
            [0.0, 0.62],
            0.8,
            Rim::Solid([128, 98, 64]),
            [0.92, 1.22, 0.0],
        ),
        Cart::PaintedCart => size(
            1.58,
            0.84,
            [1.05, 1.1],
            [0.0, 0.68],
            0.84,
            Rim::Star,
            [0.88, 1.24, 0.0],
        ),
        Cart::Tonga => size(
            2.48,
            0.92,
            [0.95, 0.85],
            [0.0, 0.68],
            0.84,
            livery,
            [0.42, 1.18, 0.0],
        ),
        Cart::PekingCart => size(
            2.15,
            0.86,
            [1.0, 1.1],
            [0.0, 0.66],
            0.78,
            Rim::Spoked(Paint::Fixed([120, 72, 44]), 16),
            [0.96, 1.08, -0.3],
        ),
        Cart::OxDray => size(
            1.88,
            0.86,
            [1.35, 1.75],
            [0.0, 0.8],
            0.86,
            Rim::Spoked(Paint::Fixed([112, 78, 50]), 18),
            [1.12, 1.2, 0.0],
        ),
        Cart::Araba => size(
            2.36,
            0.9,
            [1.25, 1.3],
            [0.0, 0.74],
            0.9,
            spoked([124, 84, 52]),
            [1.02, 1.22, 0.0],
        ),
        Cart::HighCart => size(
            2.12,
            1.02,
            [1.15, 1.5],
            [0.0, 1.12],
            1.02,
            Rim::Spoked(Paint::Fixed([136, 104, 70]), 16),
            [0.94, 1.62, 0.0],
        ),
    }
}

/// The measures of `cart` in its own place.
pub(super) fn body(cart: Cart) -> Body {
    let (size, plan) = (size(cart), Plan::of(cart));
    let [x, y, z] = size.seat;
    Body {
        top: size.top,
        side: size.side,
        front: plan.back + size.reach[0],
        back: plan.back - size.reach[1],
        wheels: size.wheels,
        apart: size.apart,
        rim: size.rim,
        seat: [plan.back + x, y, z],
    }
}

/// The two colours, of the body and of its wheels or trim, that carts of a kind are painted in.
pub(super) fn livery(cart: Cart, id: usize) -> [[u8; 3]; 2] {
    let all: &[[[u8; 3]; 2]] = match cart {
        Cart::FarmCart | Cart::FarmWagon => &[
            [[72, 98, 128], [168, 66, 46]],
            [[148, 112, 70], [122, 92, 58]],
            [[86, 112, 74], [180, 140, 62]],
        ],
        Cart::Stagecoach => &[
            [[122, 28, 30], [196, 146, 48]],
            [[34, 74, 58], [170, 50, 40]],
            [[38, 54, 104], [184, 60, 44]],
            [[176, 130, 40], [120, 34, 30]],
        ],
        Cart::Dray => &[
            [[38, 78, 54], [170, 50, 40]],
            [[146, 40, 34], [206, 160, 62]],
            [[44, 62, 104], [176, 58, 44]],
        ],
        Cart::Hansom | Cart::Cab => &[
            [[30, 30, 34], [168, 132, 58]],
            [[34, 58, 46], [150, 48, 40]],
            [[84, 26, 32], [40, 36, 36]],
            [[32, 42, 72], [152, 122, 66]],
        ],
        Cart::Omnibus => &[
            [[198, 152, 46], [160, 52, 38]],
            [[40, 86, 62], [200, 166, 72]],
            [[44, 70, 124], [204, 170, 80]],
            [[150, 40, 36], [206, 172, 84]],
        ],
        Cart::DeliveryVan => &[
            [[222, 212, 186], [156, 46, 40]],
            [[46, 74, 118], [214, 180, 96]],
            [[54, 94, 66], [212, 190, 128]],
            [[158, 44, 38], [224, 212, 176]],
        ],
        Cart::Tonga => &[
            [[176, 44, 38], [226, 184, 60]],
            [[34, 104, 74], [208, 70, 48]],
            [[40, 76, 142], [228, 190, 70]],
        ],
        Cart::Araba => &[
            [[160, 40, 44], [214, 172, 80]],
            [[40, 96, 88], [206, 180, 110]],
        ],
        _ => &[[TIMBER, OLD_TIMBER]],
    };
    all[id % all.len()]
}

pub(super) fn build(cart: Cart, shapes: &mut Shapes) {
    let plan = Plan::of(cart);
    match cart {
        Cart::FarmCart => farm::cart(shapes, plan),
        Cart::FarmWagon => farm::wagon(shapes, plan),
        Cart::Dray => farm::dray(shapes, plan),
        Cart::BullockCart => farm::bullock_cart(shapes, plan),
        Cart::SolidCart | Cart::PaintedCart => farm::ox_cart(shapes, plan, cart),
        Cart::OxDray => farm::ox_dray(shapes, plan),
        Cart::HighCart => farm::high_cart(shapes, plan),
        Cart::Stagecoach => carriages::stagecoach(shapes, plan),
        Cart::Hansom => carriages::hansom(shapes, plan),
        Cart::Cab => carriages::cab(shapes, plan),
        Cart::Omnibus => carriages::omnibus(shapes, plan),
        Cart::DeliveryVan => carriages::van(shapes, plan),
        Cart::Tonga => carriages::tonga(shapes, plan),
        Cart::Conestoga => tilted::conestoga(shapes, plan),
        Cart::CapeWagon => tilted::cape_wagon(shapes, plan),
        Cart::PekingCart => tilted::peking_cart(shapes, plan),
        Cart::Araba => tilted::araba(shapes, plan),
    }
    axle(shapes, plan, &body(cart));
    if cart.two_wheeled() {
        draught(shapes, plan, cart);
    }
}

/// The back axle, with a block on it for each side of the bed.
fn axle(shapes: &mut Shapes, plan: Plan, body: &Body) {
    let (x, y) = (plan.back, body.wheels[1]);
    let dark = shapes.fixed(BLACK);
    let [left, right] = [-body.apart, body.apart].map(|z| Vec3::new(x, y, z));
    taper(dark, left, right, 0.04, 0.04);
    block(dark, [x, y + 0.09, 0.0], [0.14, 0.16, 1.1]);
}

/// What the animals before two wheels pull by: a pole to the yoke of a pair, or a pair of shafts
/// and the reins.
fn draught(shapes: &mut Shapes, plan: Plan, cart: Cart) {
    let body = body(cart);
    let team = cart.team();
    let (from, high) = (plan.back + 0.5, body.wheels[1] + 0.2);
    let wood = shapes.fixed(OLD_TIMBER);
    if team.abreast > 1 {
        let tip = Vec3::new(plan.front + 0.72, 1.46, 0.0);
        taper(wood, Vec3::new(from, high, 0.0), tip, 0.06, 0.045);
        return;
    }
    for z in [-0.4, 0.4] {
        let tip = Vec3::new(plan.front + 0.62, 1.08, z * 0.92);
        taper(wood, Vec3::new(from, high, z), tip, 0.048, 0.032);
    }
    if cart == Cart::OxDray {
        // One ox has its own yoke, at the shafts' ends.
        let x = plan.front + 0.62;
        let ends = [-0.4, 0.4].map(|z| Vec3::new(x, 1.12, z));
        let top = Vec3::new(x, 1.42, 0.0);
        for end in ends {
            taper(wood, end, top, 0.045, 0.045);
        }
        return;
    }
    let (black, mut hands) = (shapes.fixed(BLACK), Vec3::from(body.hands()));
    if cart == Cart::Hansom {
        // Over the roof, and through the hoop at its front.
        let hoop = Vec3::new(plan.back + 0.5, 2.33, 0.0);
        taper(black, hands, hoop, 0.009, 0.009);
        hands = hoop;
    }
    reins(black, Vec3::X * plan.front, hands);
}

/// A flat bed of planks from `x[0]` to `x[1]`, its top `y` high.
fn bed(b: &mut Builder, x: [f32; 2], y: f32, side: f32) {
    span(b, [x[0], y - 0.07, -side], [x[1], y, side]);
}

/// Upright boards round a bed: its sides, and its ends if `ends`.
fn boards(b: &mut Builder, x: [f32; 2], y: [f32; 2], side: f32, ends: [bool; 2]) {
    const THICK_M: f32 = 0.035;
    for z in [-side, side - THICK_M] {
        span(b, [x[0], y[0], z], [x[1], y[1], z + THICK_M]);
    }
    for (x, stands) in [(x[0], ends[0]), (x[1] - THICK_M, ends[1])] {
        if stands {
            span(b, [x, y[0], -side], [x + THICK_M, y[1], side]);
        }
    }
}

/// Stakes in a row along both sides.
fn stakes(b: &mut Builder, x: [f32; 2], y: [f32; 2], z: [f32; 2], count: usize) {
    for k in 0..count {
        let x = x[0].lerp(x[1], k as f32 / (count - 1) as f32);
        for side in [-1.0, 1.0] {
            let (low, high) = (
                Vec3::new(x, y[0], z[0] * side),
                Vec3::new(x, y[1], z[1] * side),
            );
            taper(b, low, high, 0.022, 0.018);
        }
    }
}

/// A rail along both sides.
fn rails(b: &mut Builder, x: [f32; 2], y: f32, z: f32) {
    for side in [-z, z] {
        let ends = x.map(|x| Vec3::new(x, y, side));
        taper(b, ends[0], ends[1], 0.024, 0.024);
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::points;
    use super::*;

    #[test]
    fn a_cart_has_the_measures_of_its_body() {
        for cart in Cart::ALL {
            let mut shapes = Shapes::default();
            build(cart, &mut shapes);
            let body = body(cart);
            let all: Vec<Vec3> = shapes.parts().iter().flat_map(|(_, m)| points(m)).collect();
            let high = all.iter().map(|p| p.y).fold(0.0, f32::max);
            assert!(
                (high - body.top).abs() < 0.12,
                "{cart:?} {high} {}",
                body.top
            );
            let back = all.iter().map(|p| p.x).fold(9.0, f32::min);
            assert!(
                (back - body.back).abs() < 0.12,
                "{cart:?} {back} {}",
                body.back
            );
            let half = (Kind::Cart(cart).build().length_m / 2.0) as f32;
            assert!(body.back > -half - 0.05, "{cart:?}");
            assert!(all.iter().all(|p| p.x < half), "{cart:?}");
        }
    }

    #[test]
    fn a_cart_of_one_kind_may_be_painted_differently_from_the_next() {
        let looks = |cart| {
            let all = (0..12).map(|id| livery(cart, id));
            all.collect::<std::collections::HashSet<_>>().len()
        };
        assert!(looks(Cart::Tonga) > 2);
        assert!(looks(Cart::Stagecoach) > 2);
        // Pennsylvania's wagons were all blue and red.
        assert_eq!(looks(Cart::Conestoga), 1);
    }
}

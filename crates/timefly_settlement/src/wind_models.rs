//! Models of wind turbines and windmills ([`timefly_core::settlement::wind`]).
//!
//! In every model +X looks into the wind, +Y is up and y = 0 the ground. The rotors are apart
//! from the rest, about their hubs, to be turned. Colours are in the vertices.
use bevy_mesh::{Mesh, VertexAttributeValues};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use timefly_core::settlement::wind::Mill;
use timefly_geom::{Builder, oval};

use crate::farm_machines::{Colour, Parts};
use crate::prelude::*;

const TIMBER: Colour = [104, 84, 62];
const DARK_TIMBER: Colour = [66, 54, 44];
const TARRED: Colour = [48, 46, 46];
const WHITE_PAINT: Colour = [222, 220, 212];
const LIMEWASH: Colour = [232, 228, 218];
const GREEN_PAINT: Colour = [52, 84, 66];
const THATCH: Colour = [124, 104, 74];
const BRICK: Colour = [142, 86, 64];
const PALE_STONE: Colour = [176, 162, 138];
const MUD: Colour = [178, 144, 104];
const CANVAS: Colour = [214, 200, 170];
const TANNED: Colour = [142, 84, 58];
const REED: Colour = [170, 142, 92];
const GLASS: Colour = [52, 60, 66];
const IRON: Colour = [70, 70, 72];
/// A turbine's light grey, its warning red, and the yellow of its foot at sea.
const TURBINE: Colour = [226, 229, 230];
const WARNING: Colour = [186, 44, 40];
const SEA_YELLOW: Colour = [226, 176, 38];
const GALVANISED: Colour = [148, 152, 154];

/// How far (m) a mill's foot goes into the ground, for a slope.
const FOOT_M: f32 = 3.0;

/// Something that turns in the wind.
pub struct Rotor {
    pub at: Vec3,
    /// What it turns about: a windmill's shaft leans back a little.
    pub axis: Vec3,
    /// How far (m) it reaches from there.
    pub reach: f32,
    /// How fast it turns (radians a second), against the clock as seen from `axis`'s end.
    pub speed: f32,
}

/// A windmill: its rotors are all alike.
pub struct Windmill {
    pub body: Mesh,
    pub rotor: Mesh,
    pub rotors: Vec<Rotor>,
    /// Boxes about its solid parts: middles and half sizes.
    pub solid: Vec<(Vec3, Vec3)>,
    /// Its height (m) to the top of the sails.
    pub height: f32,
}

/// How many looks a kind of mill has at most. The others' fourth is their first.
pub const LOOKS: usize = 4;

/// The windmill of this kind and `look` (under [`LOOKS`]).
pub fn windmill(mill: Mill, look: usize) -> Windmill {
    let look = if mill == Mill::Smock { look } else { look % 3 };
    match mill {
        Mill::Post => post_mill(look),
        Mill::Smock => smock_mill(look),
        Mill::Tower => tower_mill(look),
        Mill::Stone => stone_mill(look, false),
        Mill::Cloth => stone_mill(look, true),
        Mill::Panemone => panemones(),
        Mill::FarmPump => farm_pump(look),
        Mill::WoodPump => wood_pump(look),
        Mill::SailPump => sail_pump(look),
    }
}

/// The mean colour (linear) of a mesh's faces: what its shaded side shows of the sky's light.
pub fn mean_colour(mesh: &Mesh) -> Vec3 {
    let at = mesh.attribute(Mesh::ATTRIBUTE_POSITION);
    let (Some(at), Some(VertexAttributeValues::Float32x4(colours))) = (
        at.and_then(VertexAttributeValues::as_float3),
        mesh.attribute(Mesh::ATTRIBUTE_COLOR),
    ) else {
        return Vec3::ONE;
    };
    let faces = at.as_chunks::<3>().0.iter().zip(colours.as_chunks::<3>().0);
    let (area, sum) = faces.fold((0., Vec3::ZERO), |(area, sum), (at, colours)| {
        let [a, b, c] = at.map(Vec3::from);
        let own = (b - a).cross(c - a).length();
        let [r, g, b, _] = colours[0];
        (area + own, sum + own * Vec3::new(r, g, b))
    });
    sum / f32::max(area, 1e-6)
}

/// A round (or many-sided) body about the y axis through the `(y, radius)` points of `outline`,
/// from the bottom up. Its first side faces +X.
pub(crate) fn turned(b: &mut Builder, outline: &[(f32, f32)], sides: usize, middle: Vec3) {
    let point = |(y, r): (f32, f32), k: usize| {
        let (s, c) = (TAU * ((k % sides) as f32 + 0.5) / sides as f32).sin_cos();
        middle + Vec3::new(r * c, y, r * s)
    };
    for pair in outline.windows(2) {
        for k in 0..sides {
            let corners = [
                point(pair[0], k),
                point(pair[1], k),
                point(pair[1], k + 1),
                point(pair[0], k + 1),
            ];
            b.add(&corners, &[[0, 1, 2], [0, 2, 3]]);
        }
    }
}

/// A hub height, and the shaft's lean back (radians) with its end's place.
fn shaft(at: Vec3, reach: f32, speed: f32) -> Rotor {
    const LEAN: f32 = 0.14;
    Rotor {
        at,
        axis: Vec3::new(LEAN.cos(), LEAN.sin(), 0.),
        reach,
        speed,
    }
}

/// What a sail is dressed with.
#[derive(Clone, Copy, PartialEq)]
enum Dress {
    /// Cloth spread on the lattice, so far (a share of its length).
    Spread(Colour, f32),
    /// White shutters that a rod opens and closes.
    Shutters,
}

/// A cross of four lattice sails `reach` m long and `width` wide about the x axis.
fn lattice_sails(reach: f32, width: f32, dress: Dress, wood: Colour) -> Mesh {
    let mut parts = Parts::default();
    for k in 0..4 {
        let turn = Quat::from_rotation_x(FRAC_PI_2 * k as f32);
        lattice_sail(&mut parts, turn, reach, width, dress, wood);
    }
    oval(parts.of(IRON), Vec3::X * 0.1, Vec3::new(0.7, 0.55, 0.55));
    parts.mesh()
}

fn lattice_sail(parts: &mut Parts, turn: Quat, reach: f32, width: f32, dress: Dress, wood: Colour) {
    // Its foot is twisted more into the wind than its tip.
    let twist = |r: f32| 0.36 - 0.26 * r / reach;
    let on = |r: f32, across: f32, out: f32| {
        let (s, c) = twist(r).sin_cos();
        turn * Vec3::new(across * s + out * c + 0.12, r, across * c - out * s)
    };
    let foot = 0.2 * reach;
    let long = reach - foot;
    // The stock, and the lattice behind the cloth with a board along the leading edge.
    timefly_geom::taper(
        parts.of(wood),
        turn * Vec3::new(0., 0., 0.),
        turn * Vec3::new(0., reach * 0.98, 0.),
        0.2,
        0.1,
    );
    let bars = (long / 0.62).round() as usize;
    for k in 0..=bars {
        let r = foot + long * k as f32 / bars as f32;
        let way = (on(r, 1., 0.) - on(r, 0., 0.)).normalize();
        let up = turn * Vec3::Y;
        let turned = Quat::from_mat3(&Mat3::from_cols(way.cross(up).normalize(), up, way));
        let middle = on(r, width * 0.42, 0.);
        parts
            .of(wood)
            .cuboid(middle, Vec3::new(0.05, 0.06, width * 1.16), turned);
    }
    for across in [-0.16, 0.5, 1.] {
        let ends = [on(foot, width * across, 0.), on(reach, width * across, 0.)];
        parts.of(wood).prism(ends[0], ends[1], 0.035);
    }
    match dress {
        Dress::Spread(colour, share) => {
            let far = foot + long * share;
            parts.of(colour).sheet(10, 4, |s, t| {
                let r = far + (foot - far) * t;
                // It fills a little.
                on(r, width * s, 0.06 + 0.18 * (PI * s).sin())
            });
        }
        Dress::Shutters => {
            let count = (long / 0.36) as usize;
            for k in 0..count {
                let r = foot + long * (k as f32 + 0.5) / count as f32;
                let colour = if k % 2 == 0 {
                    WHITE_PAINT
                } else {
                    [204, 204, 198]
                };
                parts.of(colour).sheet(1, 1, |s, t| {
                    on(
                        r + 0.3 * (t - 0.5),
                        width * (0.06 + 0.92 * s),
                        0.05 + 0.1 * t,
                    )
                });
            }
        }
    }
    // The leading boards.
    parts.of(wood).sheet(3, 1, |s, t| {
        on(reach + (foot - reach) * t, -width * 0.16 * (1. - s), 0.03)
    });
}

/// Eight or more poles about the x axis, each with a three-cornered sail sheeted to the next.
fn cloth_sails(reach: f32, poles: usize, cloth: Colour) -> Mesh {
    let mut parts = Parts::default();
    let tip = |k: usize, r: f32| {
        let (s, c) = (TAU * k as f32 / poles as f32).sin_cos();
        Vec3::new(0., c * r, s * r)
    };
    let nose = Vec3::X * 1.9;
    timefly_geom::taper(parts.of(DARK_TIMBER), Vec3::NEG_X * 0.4, nose, 0.2, 0.09);
    for k in 0..poles {
        let end = tip(k, reach);
        timefly_geom::taper(parts.of(DARK_TIMBER), Vec3::ZERO, end, 0.085, 0.045);
        // Stays from the nose of the shaft, and a rope from tip to tip.
        parts.of(CANVAS).prism(nose, end, 0.018);
        parts.of(CANVAS).prism(end, tip(k + 1, reach), 0.018);
        // The sail is wound about its pole, and its corner tied toward the next one's tip.
        let clew = tip(k, reach * 0.93).lerp(tip(k + 1, reach * 0.93), 0.62) + Vec3::NEG_X * 0.55;
        let head = tip(k, reach * 0.95);
        let foot = tip(k, reach * 0.24);
        parts.of(cloth).sheet(6, 6, |s, t| {
            let luff = head.lerp(foot, t);
            let leech = clew.lerp(foot, t);
            let belly = 0.35 * (PI * s).sin() * (1. - t);
            luff.lerp(leech, s) - Vec3::X * belly
        });
    }
    parts.mesh()
}

/// Weatherboards round a box from `lo` to `hi`: courses that take turns in shade.
fn boarded(parts: &mut Parts, colour: Colour, lo: Vec3, hi: Vec3) {
    let courses = ((hi.y - lo.y) / 0.42).round().max(1.) as usize;
    let high = (hi.y - lo.y) / courses as f32;
    let shade = colour.map(|c| (f32::from(c) * 0.88) as u8);
    for k in 0..courses {
        let y = lo.y + high * (k as f32 + 0.5);
        let out = if k % 2 == 0 { 0.04 } else { 0. };
        let size = Vec3::new(hi.x - lo.x + out, high, hi.z - lo.z + out);
        let middle = Vec3::new((lo.x + hi.x) / 2., y, (lo.z + hi.z) / 2.);
        let paint = if k % 2 == 0 { colour } else { shade };
        parts.of(paint).cuboid(middle, size, Quat::IDENTITY);
    }
}

/// The whole wooden body turns on a post: its steps and its tail pole lie to the lee.
fn post_mill(look: usize) -> Windmill {
    let mut p = Parts::default();
    let (paint, roof) = [
        (TIMBER, DARK_TIMBER),
        (WHITE_PAINT, TIMBER),
        (DARK_TIMBER, TIMBER),
    ][look];
    if look == 1 {
        // A round house about the trestle.
        turned(p.of(BRICK), &[(-FOOT_M, 3.3), (2.7, 3.2)], 16, Vec3::ZERO);
        turned(p.of(DARK_TIMBER), &[(2.6, 3.6), (3.7, 0.7)], 16, Vec3::ZERO);
        p.block(GREEN_PAINT, [-3.2, 1., 0.], [0.3, 2., 1.1]);
    } else {
        // The trestle: a post held up on crossed beams.
        for turn in [PI / 4., 3. * PI / 4.] {
            let way = Quat::from_rotation_y(turn) * Vec3::X;
            let [a, b] = [way * 3.1, way * -3.1].map(|v| v + Vec3::Y * 0.55);
            p.bar(TIMBER, a.into(), b.into(), 0.24);
            for end in [a, b] {
                p.bar(TIMBER, end.into(), [0., 3., 0.], 0.2);
                let pier = Vec3::new(end.x * 0.93, 0.2 - FOOT_M / 2., end.z * 0.93);
                p.block(PALE_STONE, pier.into(), [0.9, FOOT_M + 0.5, 0.9]);
            }
        }
    }
    p.bar(TIMBER, [0., 0.4, 0.], [0., 4.4, 0.], 0.38);
    let (lo, hi) = (Vec3::new(-2.6, 3.4, -1.9), Vec3::new(2.4, 10., 1.9));
    boarded(&mut p, paint, lo, hi);
    // The roof: a barrel over the great wheel.
    let over = [(9.9, 2.15), (10.9, 1.7), (11.6, 0.95), (11.9, 0.)];
    for side in [-1., 1.] {
        for pair in over.windows(2) {
            let [(y0, z0), (y1, z1)] = [pair[0], pair[1]];
            let q = [
                (-2.95, y0, z0),
                (2.75, y0, z0),
                (2.75, y1, z1),
                (-2.95, y1, z1),
            ];
            let q = q.map(|(x, y, z)| Vec3::new(x, y, z * side));
            let faces = if side > 0. {
                [[0, 1, 2], [0, 2, 3]]
            } else {
                [[0, 2, 1], [0, 3, 2]]
            };
            p.of(roof).add(&q, &faces);
        }
    }
    for (x, way) in [(-2.9, -1.), (2.7, 1.)] {
        let mut ring: Vec<Vec3> = over.iter().map(|&(y, z)| Vec3::new(x, y, z)).collect();
        ring.extend(over.iter().rev().skip(1).map(|&(y, z)| Vec3::new(x, y, -z)));
        let fan: Vec<[usize; 3]> = (1..ring.len() - 1)
            .map(|k| {
                if way > 0. {
                    [0, k + 1, k]
                } else {
                    [0, k, k + 1]
                }
            })
            .collect();
        p.of(paint).add(&ring, &fan);
    }
    p.block(GLASS, [-2.62, 8.2, 0.], [0.1, 0.8, 0.7]);
    p.block(DARK_TIMBER, [-2.62, 4.6, 0.6], [0.12, 1.9, 0.9]);
    // The steps up to its door, and the pole that it is pushed round by.
    let (top, foot) = (Vec3::new(-2.7, 3.7, 0.6), Vec3::new(-7.2, 0.1, 0.6));
    for z in [-0.5, 0.5] {
        let rail = Vec3::Z * z;
        p.bar(TIMBER, (top + rail).into(), (foot + rail).into(), 0.09);
    }
    for k in 0..13 {
        let at = top.lerp(foot, (k as f32 + 0.5) / 13.);
        p.block(TIMBER, at.into(), [0.3, 0.06, 1.]);
    }
    p.bar(TIMBER, [-2., 3.2, -0.6], [-9.2, 1., -0.6], 0.13);
    let at = Vec3::new(3.1, 9.5, 0.);
    let reach = 8.7;
    let dress = [
        Dress::Spread(CANVAS, 1.),
        Dress::Shutters,
        Dress::Spread(TANNED, 0.75),
    ][look];
    Windmill {
        body: p.mesh(),
        rotor: lattice_sails(reach, 1.75, dress, TIMBER),
        rotors: vec![shaft(at, reach, 1.35)],
        solid: vec![
            ((lo + hi) / 2. + Vec3::Y, (hi - lo) / 2. + Vec3::Y),
            (Vec3::Y * 1.6, Vec3::new(2., 1.8, 2.)),
            (Vec3::new(-5., 1.9, 0.4), Vec3::new(2.2, 1.6, 0.6)),
        ],
        height: at.y + reach,
    }
}

/// A gallery round the tower at height `y`, on braces.
fn gallery(p: &mut Parts, y: f32, inner: f32, outer: f32, sides: usize) {
    let rim = [(y, inner), (y, outer), (y + 0.16, outer), (y + 0.16, inner)];
    turned(p.of(TIMBER), &rim, sides, Vec3::ZERO);
    for k in 0..sides * 2 {
        let way = Quat::from_rotation_y(TAU * (k as f32 + 0.5) / (sides * 2) as f32) * Vec3::X;
        let post = way * (outer - 0.1);
        let up = |h: f32| (post + Vec3::Y * (y + h)).into();
        p.bar(WHITE_PAINT, up(0.1), up(1.1), 0.035);
        if k % 2 == 0 {
            let low = way * inner + Vec3::Y * (y - 1.9);
            p.bar(TIMBER, low.into(), up(0.), 0.08);
        }
    }
    let rail = [
        (y + 1.05, outer - 0.14),
        (y + 1.05, outer - 0.05),
        (y + 1.13, outer - 0.05),
    ];
    turned(p.of(WHITE_PAINT), &rail, sides, Vec3::ZERO);
}

/// Windows up a round tower whose radius at a height is `radius`, on three sides.
fn windows(p: &mut Parts, heights: &[f32], radius: impl Fn(f32) -> f32) {
    for (k, &y) in heights.iter().enumerate() {
        for j in 0..3 {
            let turn = Quat::from_rotation_y(TAU * (j as f32 + 0.5 * (k % 2) as f32) / 3. + 0.8);
            let at = turn * Vec3::X * (radius(y) - 0.03) + Vec3::Y * y;
            p.of(WHITE_PAINT)
                .cuboid(at, Vec3::new(0.16, 1.15, 0.85), turn);
            p.of(GLASS).cuboid(at, Vec3::new(0.22, 0.9, 0.62), turn);
        }
    }
}

/// The boat-shaped cap of a Dutch mill at `y`, `r` m about, with its brake pole to the lee.
fn dutch_cap(p: &mut Parts, y: f32, r: f32, colour: Colour, down_to: f32) {
    turned(
        p.of(DARK_TIMBER),
        &[(y - 0.1, r + 0.12), (y + 0.45, r + 0.12)],
        16,
        Vec3::ZERO,
    );
    let ribs = |s: f32| {
        // Its length from the lee to the wind, and how high and wide it is there.
        let x = -r * 1.25 + (r * 2.75) * s;
        let full = (1. - (2. * s - 1.).powi(4)).max(0.).sqrt();
        (
            x,
            0.35 + 2.2 * (0.45 + 0.55 * s) * full.max(0.3),
            (r + 0.25) * full.max(0.42),
        )
    };
    p.of(colour).sheet(10, 10, |s, t| {
        let (x, high, half) = ribs(1. - t);
        let (sin, cos) = (PI * s).sin_cos();
        Vec3::new(x, y + 0.4 + high * sin.max(0.).powf(0.8), -half * cos)
    });
    for s in [0., 1.] {
        let (x, high, half) = ribs(s);
        p.block(
            GREEN_PAINT,
            [x, y + 0.4 + high * 0.42, 0.],
            [0.2, high * 0.9, half * 1.7],
        );
    }
    // The braces from the cap to the pole that turns it.
    let foot = Vec3::new(-r - 6.2, down_to + 0.7, 0.);
    for z in [-1., 1.] {
        p.bar(
            WHITE_PAINT,
            [-0.6, y + 0.7, z * (r + 0.9)],
            foot.into(),
            0.12,
        );
        p.bar(WHITE_PAINT, [-r, y + 0.6, z * 0.9], foot.into(), 0.09);
    }
    p.bar(
        WHITE_PAINT,
        [-0.6, y + 0.7, -r - 1.2],
        [-0.6, y + 0.7, r + 1.2],
        0.12,
    );
    p.bar(WHITE_PAINT, [-r * 1.1, y + 0.9, 0.], foot.into(), 0.14);
}

/// The cap of a tower `radius` m wide at its `top`, in England's way: an ogee, with a fantail that
/// keeps it in the wind.
fn english_cap(p: &mut Parts, top: f32, radius: f32) {
    // An ogee with a ball on top.
    let ogee = [
        (-0.1, 2.9),
        (0.5, 2.95),
        (1.1, 2.75),
        (1.9, 2.1),
        (2.6, 1.2),
        (3.1, 0.55),
        (3.7, 0.16),
        (4.3, 0.1),
        (4.35, 0.),
    ];
    let ogee = ogee.map(|(y, r)| (y, r * radius / 2.6));
    turned(p.of(WHITE_PAINT), &ogee, 20, Vec3::Y * top);
    oval(p.of(WHITE_PAINT), Vec3::Y * (top + 4.4), Vec3::splat(0.32));
    p.block(DARK_TIMBER, [2.2, top + 1., 0.], [2.4, 0.9, 0.9]);
    // The fantail.
    let hub = Vec3::new(-5.2, top + 2.6, 0.);
    for z in [-0.7, 0.7] {
        p.bar(WHITE_PAINT, [-2., top + 0.4, z], [hub.x, hub.y, z], 0.1);
        p.bar(
            WHITE_PAINT,
            [-2.4, top + 0.1, z],
            [hub.x - 0.6, top + 0.3, z],
            0.1,
        );
        p.bar(
            WHITE_PAINT,
            [hub.x - 0.5, top + 0.3, z],
            [hub.x, hub.y, z],
            0.08,
        );
    }
    for k in 0..8 {
        let turn = Quat::from_rotation_z(TAU * k as f32 / 8.);
        let out = turn * Vec3::Y;
        let slant = turn * Quat::from_rotation_y(0.6);
        let paint = if k % 2 == 0 { WHITE_PAINT } else { GREEN_PAINT };
        p.of(paint)
            .cuboid(hub + out * 1.15, Vec3::new(0.55, 1.5, 0.05), slant);
    }
}

/// Eight sides of thatch or boards on a base of brick.
fn smock_mill(look: usize) -> Windmill {
    let mut p = Parts::default();
    let (tall, english) = (look == 0, look == 3);
    // The tall ones stand on a storehouse, with a gallery to reach the sails from.
    let base = if tall { 5.6 } else { 1.7 };
    let clad = [THATCH, THATCH, TARRED, WHITE_PAINT][look];
    let top = base + 9.6;
    turned(p.of(BRICK), &[(-FOOT_M, 4.5), (base, 4.2)], 8, Vec3::ZERO);
    let smock = [
        (base - 0.05, 4.5),
        (base + 0.9, 4.05),
        (top, 2.35),
        (top, 0.),
    ];
    turned(p.of(clad), &smock, 8, Vec3::ZERO);
    if tall {
        gallery(&mut p, base + 0.3, 4., 6.4, 16);
    }
    let radius = move |y: f32| {
        // The middle of a side is nearer than its corners.
        0.924
            * if y < base {
                4.3
            } else {
                4.05 - 1.7 * (y - base - 0.9) / 8.7
            }
    };
    windows(&mut p, &[base + 2.4, base + 5.4], radius);
    if tall {
        windows(&mut p, &[2.4], radius);
    }
    p.block(GREEN_PAINT, [-4.0, 1.1, 0.], [0.5, 2.3, 1.5]);
    let ground = if tall { base + 0.4 } else { 0. };
    if english {
        english_cap(&mut p, top, 2.35);
    } else {
        let cap = if look == 2 { TARRED } else { THATCH };
        dutch_cap(&mut p, top, 2.35, cap, ground);
    }
    let at = Vec3::new(4.0, top + if english { 1.2 } else { 1.5 }, 0.);
    let reach = if tall || english { 10.3 } else { 11.2 };
    let (dress, wood) = match look {
        1 => (Dress::Spread(TANNED, 1.), DARK_TIMBER),
        3 => (Dress::Shutters, WHITE_PAINT),
        _ => (Dress::Spread(CANVAS, 1.), DARK_TIMBER),
    };
    Windmill {
        body: p.mesh(),
        rotor: lattice_sails(reach, 2.05, dress, wood),
        rotors: vec![shaft(at, reach, 1.15)],
        solid: round_solid(base, top, 4.1, 2.5),
        height: at.y + reach,
    }
}

/// Boxes for a tower `low` m about at its foot and `high` at its `top`, with its cap.
fn round_solid(base: f32, top: f32, low: f32, high: f32) -> Vec<(Vec3, Vec3)> {
    const STEPS: usize = 4;
    let mut out = vec![
        (
            Vec3::Y * (base / 2.),
            Vec3::new(low * 0.9, base / 2., low * 0.9),
        ),
        (
            Vec3::Y * (top + 1.2),
            Vec3::new(high * 1.2, 1.2, high * 0.9),
        ),
    ];
    for k in 0..STEPS {
        let s = (k as f32 + 0.5) / STEPS as f32;
        let half = (low + (high - low) * s) * 0.88;
        let tall = (top - base) / STEPS as f32;
        out.push((
            Vec3::Y * (base + tall * (k as f32 + 0.5)),
            Vec3::new(half, tall / 2., half),
        ));
    }
    out
}

/// A tall round tower of brick with a cap: with a fantail in England and Denmark's way.
fn tower_mill(look: usize) -> Windmill {
    let mut p = Parts::default();
    let wall = [BRICK, TARRED, LIMEWASH][look];
    let top = 14.5;
    turned(
        p.of(wall),
        &[(-FOOT_M, 4.1), (0., 4.1), (top, 2.6), (top, 0.)],
        20,
        Vec3::ZERO,
    );
    let radius = move |y: f32| 4.1 - 1.5 * y / top;
    windows(&mut p, &[2.6, 5.6, 8.6, 11.4], radius);
    p.block(GREEN_PAINT, [-3.9, 1.1, 0.], [0.5, 2.3, 1.4]);
    gallery(&mut p, 4.4, radius(4.4) - 0.1, 5.4, 16);
    let at = Vec3::new(3.8, top + 1.2, 0.);
    if look == 0 {
        dutch_cap(&mut p, top, 2.6, TARRED, 4.6);
    } else {
        english_cap(&mut p, top, 2.6);
    }
    let reach = 10.8;
    let dress = if look == 0 {
        Dress::Spread(CANVAS, 1.)
    } else {
        Dress::Shutters
    };
    let wood = if look == 0 { DARK_TIMBER } else { WHITE_PAINT };
    Windmill {
        body: p.mesh(),
        rotor: lattice_sails(reach, 2., dress, wood),
        rotors: vec![shaft(at, reach, 1.15)],
        solid: round_solid(0.5, top, 4., 2.6),
        height: at.y + reach,
    }
}

/// A short whitewashed tower with a cone of a roof: four lattice sails in La Mancha and
/// Provence, and a ring of `cloth` ones in Portugal and the Aegean.
fn stone_mill(look: usize, cloth: bool) -> Windmill {
    let mut p = Parts::default();
    let wall = if look == 2 { PALE_STONE } else { LIMEWASH };
    let top = 7.4;
    turned(
        p.of(wall),
        &[(-FOOT_M, 3.4), (0., 3.35), (top, 3.05), (top, 0.)],
        20,
        Vec3::ZERO,
    );
    let roof = match (cloth, look) {
        (false, _) => DARK_TIMBER,
        (true, 1) => [150, 82, 58],
        (true, _) => THATCH,
    };
    let cone = [
        (top - 0.25, 3.5),
        (top + 0.1, 3.42),
        (top + 2.9, 0.25),
        (top + 3., 0.),
    ];
    turned(p.of(roof), &cone, 20, Vec3::ZERO);
    p.block(
        if look == 1 {
            [44, 84, 128]
        } else {
            DARK_TIMBER
        },
        [-3.3, 1.1, 0.],
        [0.3, 2.2, 1.2],
    );
    for k in 0..8 {
        let turn = Quat::from_rotation_y(TAU * (k as f32 + 0.5) / 8.);
        let at = turn * Vec3::X * 3.08 + Vec3::Y * 6.4;
        p.of(GLASS).cuboid(at, Vec3::new(0.16, 0.45, 0.4), turn);
    }
    // The opening for the shaft, and a pole to turn the roof by.
    p.block(DARK_TIMBER, [2.3, top + 0.85, 0.], [2.2, 1.1, 1.]);
    if !cloth {
        let foot = [-8., 0.9, 0.];
        p.bar(TIMBER, [-2., top + 1.2, 0.], foot, 0.14);
    }
    let at = Vec3::new(3.9, top + 0.95, 0.);
    let (reach, rotor, speed) = if cloth {
        let poles = [12, 8, 10][look];
        (
            6.2,
            cloth_sails(6.2, poles, if look == 1 { WHITE_PAINT } else { CANVAS }),
            1.3,
        )
    } else {
        let dress = Dress::Spread(CANVAS, [1., 0.6, 1.][look]);
        (7.6, lattice_sails(7.6, 1.8, dress, DARK_TIMBER), 1.35)
    };
    Windmill {
        body: p.mesh(),
        rotor,
        rotors: vec![shaft(at, reach, speed)],
        solid: vec![
            (Vec3::Y * (top / 2.), Vec3::new(2.95, top / 2., 2.95)),
            (Vec3::Y * (top + 1.1), Vec3::new(1.8, 1.1, 1.8)),
        ],
        height: at.y + reach,
    }
}

/// Persian mills in a row, sharing their walls. Each has a chamber for the stones, and over it
/// upright vanes that the wind drives through the gap in the wall before them.
fn panemones() -> Windmill {
    const BAYS: usize = 3;
    const BAY: f32 = 5.2;
    const FLOOR: f32 = 3.4;
    const TOP: f32 = 9.6;
    const WALL: f32 = 0.8;
    let mut p = Parts::default();
    let wide = BAYS as f32 * BAY + WALL;
    let mut solid = Vec::new();
    let mut wall = |p: &mut Parts, centre: [f32; 3], size: [f32; 3]| {
        p.block(MUD, centre, size);
        solid.push((Vec3::from(centre), Vec3::from(size) / 2.));
    };
    let foot = FLOOR + FOOT_M;
    wall(&mut p, [0., foot / 2. - FOOT_M, 0.], [6.4, foot, wide]);
    for k in 0..=BAYS {
        let z = (k as f32 - BAYS as f32 / 2.) * BAY;
        wall(
            &mut p,
            [0., (FLOOR + TOP) / 2., z],
            [6.4, TOP - FLOOR, WALL],
        );
    }
    let mut rotors = Vec::new();
    for k in 0..BAYS {
        let z = (k as f32 + 0.5 - BAYS as f32 / 2.) * BAY;
        // The half of the front that would drive them back is walled up.
        let half = (BAY - WALL) / 2.;
        wall(
            &mut p,
            [2.9, (FLOOR + TOP) / 2., z - half / 2.],
            [0.6, TOP - FLOOR, half],
        );
        p.bar(
            TIMBER,
            [0., TOP - 0.1, z - half - 0.3],
            [0., TOP - 0.1, z + half + 0.3],
            0.17,
        );
        p.block(DARK_TIMBER, [-3.2, 1., z], [0.2, 1.9, 1.1]);
        rotors.push(Rotor {
            at: Vec3::new(0., FLOOR, z),
            axis: Vec3::Y,
            reach: 2.,
            speed: 1.6,
        });
    }
    let mut vanes = Parts::default();
    vanes.bar(DARK_TIMBER, [0., 0., 0.], [0., TOP - FLOOR, 0.], 0.14);
    for k in 0..8 {
        let way = Quat::from_rotation_y(TAU * k as f32 / 8.) * Vec3::X;
        for y in [0.5, 2.9, 5.3] {
            let arm = |r: f32| (way * r + Vec3::Y * y).into();
            vanes.bar(TIMBER, arm(0.), arm(1.95), 0.05);
        }
        vanes.of(REED).sheet(6, 3, |s, t| {
            // Bundles of reed, a little uneven.
            let ripple = 0.04 * (t * 40.).sin();
            way * (0.8 + 1.1 * s) + Vec3::Y * (0.4 + 5. * t) + way.cross(Vec3::Y) * ripple
        });
    }
    Windmill {
        body: p.mesh(),
        rotor: vanes.mesh(),
        rotors,
        solid,
        height: TOP,
    }
}

/// A tower of four legs `high` m, `half` m to either side at its foot, that narrow to `top`, with
/// a rod down its middle; and the boxes about it.
fn legs(
    p: &mut Parts,
    colour: Colour,
    [high, half, top]: [f32; 3],
    thick: f32,
) -> Vec<(Vec3, Vec3)> {
    let at = |y: f32| half + (top - half) * y / high;
    let corner = |k: usize, y: f32| {
        let (x, z) = [(1., 1.), (1., -1.), (-1., -1.), (-1., 1.)][k % 4];
        Vec3::new(x * at(y), y, z * at(y))
    };
    let stages = (high / 2.1).round() as usize;
    for k in 0..4 {
        p.of(colour).prism(corner(k, -0.6), corner(k, high), thick);
        for s in 0..stages {
            let [low, up] = [s, s + 1].map(|s| high * s as f32 / stages as f32);
            p.of(colour)
                .prism(corner(k, up), corner(k + 1, up), thick * 0.8);
            p.of(colour)
                .prism(corner(k, low), corner(k + 1, up), thick * 0.35);
            p.of(colour)
                .prism(corner(k + 1, low), corner(k, up), thick * 0.35);
        }
    }
    p.bar(colour, [0., 0., 0.], [0., high, 0.], thick * 0.45);
    // A ladder up one side to a platform under the wheel.
    for side in [-0.16, 0.16] {
        let [foot, head] = [0.1, high - 1.].map(|y| Vec3::new(-at(y) - 0.05, y, side));
        p.of(colour).prism(foot, head, 0.02);
    }
    for k in 0..(high / 0.42) as usize {
        let y = 0.3 + 0.42 * k as f32;
        if y < high - 1. {
            p.block(colour, [-at(y) - 0.05, y, 0.], [0.03, 0.03, 0.32]);
        }
    }
    p.block(TIMBER, [0., high - 1.1, 0.], [1.3, 0.06, 1.3]);
    (0..3)
        .map(|k| {
            let y = high * (k as f32 + 0.5) / 3.;
            let half = at(y) * 0.9;
            (Vec3::Y * y, Vec3::new(half, high / 6., half))
        })
        .collect()
}

/// A round tank for the stock beside the tower, kept full from the well by a pipe.
fn stock_tank(p: &mut Parts, wall: Colour, at: Vec3, r: f32) -> (Vec3, Vec3) {
    const HIGH: f32 = 0.62;
    const WATER: Colour = [58, 82, 84];
    let ring = [(-0.4, r), (HIGH, r), (HIGH, r - 0.07), (0.1, r - 0.07)];
    turned(p.of(wall), &ring, 20, at);
    turned(
        p.of(WATER),
        &[(HIGH - 0.12, r - 0.06), (HIGH - 0.12, 0.)],
        20,
        at,
    );
    p.bar(IRON, [0., -0.3, 0.], [0., 1.3, 0.], 0.07);
    let out = at.normalize() * (at.length() - r + 0.3);
    p.bar(IRON, [0., 0.95, 0.], [out.x, 0.95, out.z], 0.035);
    (
        at + Vec3::Y * HIGH / 2.,
        Vec3::new(r * 0.8, HIGH / 2., r * 0.8),
    )
}

/// The wheel of a pump, `reach` m about the x axis: `blades` from a share `from` of that out,
/// each turned `pitch` (radians) out of the wheel and hollowed by a share `hollow` of its width.
struct Wheel {
    reach: f32,
    blades: usize,
    from: f32,
    pitch: f32,
    hollow: f32,
    /// The colours that its blades take in turn, and their outer ends'.
    paints: [Colour; 2],
    tips: Colour,
    frame: Colour,
    /// How many blades in a row stand together, with a gap between the rows.
    section: usize,
}

fn wheel(w: &Wheel) -> Mesh {
    let mut p = Parts::default();
    let step = TAU / w.blades as f32;
    let sheets = if w.hollow > 0. { 4 } else { 1 };
    for k in 0..w.blades {
        if w.section > 0 && k % w.section == 0 {
            continue;
        }
        let turn = Quat::from_rotation_x(step * k as f32);
        let point = |r: f32, s: f32| {
            let wide = step * r * 0.92;
            let along = wide * (s - 0.5);
            let deep = w.hollow * wide * (PI * s).sin();
            let (sin, cos) = w.pitch.sin_cos();
            turn * Vec3::new(-along * sin + deep * cos, r, along * cos + deep * sin)
        };
        let part = |p: &mut Parts, colour: Colour, from: f32, to: f32| {
            p.of(colour)
                .sheet(sheets, 1, |s, t| point(w.reach * (to + (from - to) * t), s));
        };
        part(&mut p, w.paints[k % 2], w.from, 0.86);
        part(&mut p, w.tips, 0.86, 1.);
    }
    // The rims that hold the blades, and the arms.
    let rim = |a: f32, r: f32, x: f32| {
        let (s, c) = a.sin_cos();
        Vec3::new(x, c * r, s * r)
    };
    for r in [w.from + 0.06, 0.84] {
        for k in 0..18 {
            let [a, b] = [k, k + 1].map(|k| rim(TAU * k as f32 / 18., w.reach * r, -0.04));
            p.of(w.frame).prism(a, b, 0.018);
        }
    }
    for k in 0..6 {
        let a = TAU * (k as f32 + 0.5) / 6.;
        p.of(w.frame)
            .prism(Vec3::X * 0.22, rim(a, w.reach * 0.84, -0.04), 0.02);
        p.of(w.frame)
            .prism(Vec3::NEG_X * 0.12, rim(a, w.reach * 0.84, -0.04), 0.02);
    }
    p.bar(w.frame, [-0.3, 0., 0.], [0.28, 0., 0.], 0.07);
    p.mesh()
}

/// The steel pump of the ranches, beside its tank.
fn farm_pump(look: usize) -> Windmill {
    let mut p = Parts::default();
    let (high, reach) = [(10.4, 1.55), (12.6, 2.2), (8.4, 1.3)][look];
    let steel = [GALVANISED, [138, 128, 118], GALVANISED][look];
    let mut solid = legs(&mut p, steel, [high, 0.13 * high, 0.14], 0.055);
    let wall = [GALVANISED, [150, 146, 136], [150, 146, 136]][look];
    solid.push(stock_tank(
        &mut p,
        wall,
        Vec3::new(1.4, 0., 5.2),
        [2.1, 2.9, 1.8][look],
    ));
    // The gears, and the tail that keeps the wheel in the wind.
    let hub = Vec3::new(0.55, high + 0.35, 0.);
    p.block(IRON, [0., high + 0.3, 0.], [0.62, 0.5, 0.4]);
    let far = -reach * 1.75;
    p.bar(steel, [-0.2, high + 0.42, 0.], [far, high + 0.5, 0.], 0.035);
    p.bar(
        steel,
        [-0.2, high + 0.1, 0.],
        [far * 0.8, high + 0.44, 0.],
        0.025,
    );
    let vane = [[196, 198, 196], [168, 58, 46], [206, 204, 192]][look];
    let (long, tall) = (reach * 0.95, reach * 0.62);
    let y = high + 0.5;
    let shape = [
        Vec3::new(far + long * 0.35, y + tall * 0.24, 0.02),
        Vec3::new(far + long * 0.35, y - tall * 0.24, 0.02),
        Vec3::new(far - long * 0.65, y - tall * 0.62, 0.02),
        Vec3::new(far - long * 0.5, y, 0.02),
        Vec3::new(far - long * 0.65, y + tall * 0.62, 0.02),
    ];
    let front = [[0, 1, 3], [1, 2, 3], [0, 3, 4]];
    p.of(vane).add(&shape, &front.map(|[a, b, c]| [a, c, b]));
    p.of(vane).add(&shape.map(|v| v - Vec3::Z * 0.04), &front);
    let rotor = wheel(&Wheel {
        reach,
        blades: 18,
        from: 0.36,
        pitch: 0.5,
        hollow: 0.13,
        paints: [[186, 190, 190], [174, 178, 178]],
        tips: [[186, 190, 190], [176, 170, 160], [172, 62, 48]][look],
        frame: steel,
        section: 0,
    });
    solid.push((Vec3::new(-0.1, high + 0.3, 0.), Vec3::new(0.4, 0.3, 0.25)));
    Windmill {
        body: p.mesh(),
        rotor,
        rotors: vec![Rotor {
            at: hub,
            axis: Vec3::X,
            reach,
            speed: 5.2 / reach,
        }],
        solid,
        height: hub.y + reach,
    }
}

/// The wooden pump of the railways and the first homesteads: rows of thin slats.
fn wood_pump(look: usize) -> Windmill {
    let mut p = Parts::default();
    let (high, reach) = [(9.4, 1.8), (11., 2.4), (8.2, 1.6)][look];
    let mut solid = legs(&mut p, TIMBER, [high, 0.15 * high, 0.2], 0.1);
    solid.push(stock_tank(&mut p, TIMBER, Vec3::new(1.4, 0., 5.), 1.7));
    let hub = Vec3::new(0.6, high + 0.35, 0.);
    p.block(DARK_TIMBER, [0., high + 0.25, 0.], [0.9, 0.3, 0.3]);
    let far = -reach * 1.5;
    p.bar(TIMBER, [0.2, high + 0.4, 0.], [far, high + 0.5, 0.], 0.06);
    let paint = [WHITE_PAINT, [150, 58, 46], [104, 122, 132]][look];
    if look == 1 {
        // The kind without a tail, held by a weight.
        p.block(IRON, [far * 0.8, high + 0.5, 0.], [0.7, 0.5, 0.12]);
    } else {
        for k in 0..5 {
            let z = if k % 2 == 0 { 0.02 } else { 0. };
            let y = high + 0.5 + 0.21 * (k as f32 - 2.);
            let long = reach * (0.8 + 0.06 * k as f32);
            p.block(paint, [far - long / 2. + 0.3, y, z], [long, 0.2, 0.04]);
        }
    }
    let rotor = wheel(&Wheel {
        reach,
        blades: 72,
        from: 0.34,
        pitch: 0.6,
        hollow: 0.,
        paints: [[186, 172, 148], [166, 152, 128]],
        tips: paint,
        frame: DARK_TIMBER,
        section: 12,
    });
    solid.push((Vec3::new(-0.1, high + 0.3, 0.), Vec3::new(0.5, 0.3, 0.25)));
    Windmill {
        body: p.mesh(),
        rotor,
        rotors: vec![Rotor {
            at: hub,
            axis: Vec3::X,
            reach,
            speed: 4.4 / reach,
        }],
        solid,
        height: hub.y + reach,
    }
}

/// A small pump with a ring of cloth sails, on a tower of angle iron over an open cistern.
fn sail_pump(look: usize) -> Windmill {
    const SCALE: f32 = 0.4;
    let mut p = Parts::default();
    let high = [5.6, 6.2, 5.2][look];
    let mut solid = legs(
        &mut p,
        [[150, 148, 144], [134, 116, 98], [150, 148, 144]][look],
        [high, 0.85, 0.12],
        0.05,
    );
    p.block(PALE_STONE, [2.6, 0.35, 0.], [2.4, 1.5, 3.2]);
    p.block([58, 82, 84], [2.6, 1.08, 0.], [2., 0.06, 2.8]);
    solid.push((Vec3::new(2.6, 0.5, 0.), Vec3::new(1.1, 0.6, 1.5)));
    p.bar(IRON, [-0.3, high + 0.2, 0.], [-2.2, high + 0.3, 0.], 0.035);
    p.block(WHITE_PAINT, [-2.4, high + 0.3, 0.], [0.9, 0.62, 0.04]);
    p.block(IRON, [0.1, high + 0.2, 0.], [0.9, 0.24, 0.24]);
    let hub = Vec3::new(0.78, high + 0.2, 0.);
    let reach = 6.2 * SCALE;
    Windmill {
        body: p.mesh(),
        rotor: cloth_sails(6.2, [8, 8, 6][look], WHITE_PAINT).scaled_by(Vec3::splat(SCALE)),
        rotors: vec![Rotor {
            at: hub,
            axis: Vec3::X,
            reach,
            speed: 1.9,
        }],
        solid,
        height: hub.y + reach,
    }
}

/// The parts of every wind turbine, each to be stretched to its size.
pub struct TurbineParts {
    /// A tube 1 m high and 1 m about at its foot, going some way into the ground.
    pub tower: Mesh,
    /// A lattice 1 m high and 1 m wide at its foot.
    pub lattice: Mesh,
    /// The yellow foot of one at sea, in m, up to [`SEA_FOOT_M`].
    pub sea_foot: Mesh,
    /// The house of the machine for a rotor 2 m across, about the hub.
    pub nacelle: Mesh,
    /// The rotor, 2 m across, plain and with red bands.
    pub rotor: Mesh,
    pub banded: Mesh,
}

/// How far (m) over the water the tower of a turbine at sea begins.
pub const SEA_FOOT_M: f32 = 17.0;
/// How far the hub is ahead of its tower's middle, for a rotor 2 m across.
pub const HUB_AHEAD: f32 = 0.085;

pub fn turbine_parts() -> TurbineParts {
    let mut tower = Parts::default();
    turned(
        tower.of(TURBINE),
        &[(-0.12, 1.), (0., 1.), (1., 0.6)],
        14,
        Vec3::ZERO,
    );
    let mut sea_foot = Parts::default();
    let tube = [(-40., 3.4), (SEA_FOOT_M, 3.4), (SEA_FOOT_M, 0.)];
    turned(sea_foot.of(SEA_YELLOW), &tube, 14, Vec3::ZERO);
    let deck = SEA_FOOT_M - 0.6;
    turned(
        sea_foot.of(SEA_YELLOW),
        &[(deck, 3.), (deck, 5.4), (deck + 0.3, 5.4), (deck + 0.3, 3.)],
        14,
        Vec3::ZERO,
    );
    for k in 0..14 {
        let way = Quat::from_rotation_y(TAU * k as f32 / 14.) * Vec3::X * 5.3;
        let up = |y: f32| (way + Vec3::Y * (deck + y)).into();
        sea_foot.bar(SEA_YELLOW, up(0.2), up(1.5), 0.05);
    }
    sea_foot.pair(
        SEA_YELLOW,
        [3.7, SEA_FOOT_M / 2., 0.5],
        [0.2, SEA_FOOT_M + 4., 0.2],
    );
    let mut nacelle = Parts::default();
    // Along x from the hub back past the tower, with its cooler on top.
    let house = [
        [0.052, -0.03, 0.03, 0.03],
        [0.02, -0.036, 0.038, 0.036],
        [-0.15, -0.038, 0.042, 0.038],
        [-0.2, -0.026, 0.038, 0.032],
    ];
    let house = house.map(|[x, a, b, c]| [x - HUB_AHEAD * 0.6, a, b, c]);
    nacelle.body(TURBINE, &house, 0.012);
    nacelle.block(GALVANISED, [-0.21, 0.055, 0.], [0.02, 0.03, 0.05]);
    TurbineParts {
        tower: tower.mesh(),
        lattice: lattice_tower(),
        sea_foot: sea_foot.mesh(),
        nacelle: nacelle.mesh(),
        rotor: turbine_rotor(false),
        banded: turbine_rotor(true),
    }
}

fn lattice_tower() -> Mesh {
    const STAGES: usize = 7;
    let mut p = Parts::default();
    // Every bar is thin across and as long as it must be, whatever the tower's height.
    let half = |y: f32| 0.5 - 0.34 * y;
    let corner = |k: usize, y: f32| {
        let (x, z) = [(1., 1.), (1., -1.), (-1., -1.), (-1., 1.)][k % 4];
        Vec3::new(x * half(y), y, z * half(y))
    };
    for k in 0..4 {
        p.of(GALVANISED).prism(corner(k, -0.1), corner(k, 1.), 0.03);
        for s in 0..STAGES {
            let [low, high] = [s, s + 1].map(|s| s as f32 / STAGES as f32);
            p.of(GALVANISED)
                .prism(corner(k, low), corner(k + 1, high), 0.017);
            p.of(GALVANISED)
                .prism(corner(k + 1, low), corner(k, high), 0.017);
        }
    }
    p.mesh()
}

/// Three blades about the x axis, of 1 m, turning with the clock as seen from ahead.
fn turbine_rotor(banded: bool) -> Mesh {
    const STATIONS: [(f32, f32, f32); 9] = [
        // Along the blade, its chord, and its thickness as a share of that.
        (0.03, 0.045, 0.95),
        (0.08, 0.048, 0.8),
        (0.2, 0.082, 0.34),
        (0.35, 0.068, 0.26),
        (0.55, 0.05, 0.22),
        (0.7, 0.04, 0.2),
        (0.85, 0.03, 0.18),
        (0.96, 0.02, 0.18),
        (1., 0.006, 0.18),
    ];
    const ROUND: usize = 10;
    let section = |(r, chord, thick): (f32, f32, f32)| -> [Vec3; ROUND] {
        let (s, c) = (0.24 * (1. - r).powi(2) + 0.02).sin_cos();
        std::array::from_fn(|k| {
            let a = TAU * k as f32 / ROUND as f32;
            // A drop: its thick edge leads.
            let along = 0.5 * a.cos();
            let up = 0.5 * thick * a.sin() * (1. - 0.75 * (0.5 - along) * (1. - thick));
            let (along, up) = ((along - 0.18 * (1. - thick)) * chord, up * chord);
            // It leans a little into the wind, to clear the tower.
            Vec3::new(up * c + along * s + 0.03 * r * r, r, along * c - up * s)
        })
    };
    let mut p = Parts::default();
    for k in 0..3 {
        let turn = Quat::from_rotation_x(TAU * k as f32 / 3.);
        for pair in STATIONS.windows(2) {
            let red = banded && matches!(pair[0].0, r if r == 0.96 || (0.7..0.84).contains(&r));
            let [a, b] = [section(pair[0]), section(pair[1])];
            let b_mesh = p.of(if red { WARNING } else { TURBINE });
            for j in 0..ROUND {
                let i = (j + 1) % ROUND;
                let corners = [a[j], b[j], b[i], a[i]].map(|v| turn * v);
                b_mesh.add(&corners, &[[0, 2, 1], [0, 3, 2]]);
            }
        }
    }
    // The nose.
    let nose = [(-0.035, 0.034), (0.01, 0.036), (0.035, 0.026), (0.05, 0.)];
    let mut cap = Builder::default();
    turned(&mut cap, &nose, 12, Vec3::ZERO);
    let ahead = Quat::from_rotation_z(-FRAC_PI_2);
    p.of(TURBINE).append_with(&cap, |v| ahead * v);
    p.mesh()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(mesh: &Mesh) -> Vec<Vec3> {
        let p = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        p.as_float3()
            .unwrap()
            .iter()
            .map(|p| Vec3::from(*p))
            .collect()
    }

    #[test]
    fn sails_clear_the_ground_and_the_tower() {
        for mill in Mill::ALL {
            for look in 0..LOOKS {
                let model = windmill(mill, look);
                assert!(points(&model.body).len() < 40_000);
                assert!(points(&model.rotor).len() < 20_000);
                for r in &model.rotors {
                    if mill == Mill::Panemone {
                        continue;
                    }
                    assert!(
                        r.at.y - r.reach > 0.6,
                        "{mill:?} {look}: {}",
                        r.at.y - r.reach
                    );
                    // Where the tips pass, the tower is well behind them.
                    let lean = Quat::from_rotation_arc(Vec3::X, r.axis);
                    let behind = points(&model.rotor)
                        .into_iter()
                        .filter(|p| p.y < -0.45 * r.reach && p.z.abs() < 1.5)
                        .map(|p| r.at + lean * p);
                    for p in behind {
                        let tower = model.solid.iter().find(|(c, h)| {
                            let d = (p - *c).abs() - *h;
                            d.max_element() < 0.
                        });
                        assert!(tower.is_none(), "{mill:?} {look}: {p}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_rotor_is_about_its_hub_and_of_its_size() {
        for mill in Mill::ALL {
            let model = windmill(mill, 0);
            let r = &model.rotors[0];
            let far = points(&model.rotor)
                .into_iter()
                .map(|p| {
                    if mill == Mill::Panemone {
                        p.xz().length()
                    } else {
                        p.yz().length()
                    }
                })
                .fold(0., f32::max);
            assert!((far - r.reach).abs() < 0.7, "{mill:?}: {far} {}", r.reach);
        }
        let parts = turbine_parts();
        for rotor in [&parts.rotor, &parts.banded] {
            let far = points(rotor)
                .into_iter()
                .map(|p| p.yz().length())
                .fold(0., f32::max);
            assert!((far - 1.).abs() < 0.02, "{far}");
        }
        let top = points(&parts.tower)
            .into_iter()
            .map(|p| p.y)
            .fold(0., f32::max);
        assert!((top - 1.).abs() < 1e-5);
    }

    #[test]
    fn faces_look_outward() {
        // The signed volume of a closed body is positive where its faces wind outward.
        let volume = |mesh: &Mesh| -> f32 {
            let p = points(mesh);
            let faces = p.as_chunks::<3>().0;
            faces.iter().map(|[a, b, c]| a.dot(b.cross(*c)) / 6.).sum()
        };
        let parts = turbine_parts();
        for (name, mesh) in [
            ("tower", &parts.tower),
            ("rotor", &parts.rotor),
            ("nacelle", &parts.nacelle),
            ("sea foot", &parts.sea_foot),
            ("lattice", &parts.lattice),
        ] {
            assert!(volume(mesh) > 0., "{name}: {}", volume(mesh));
        }
        for mill in Mill::ALL {
            for look in 0..LOOKS {
                let v = volume(&windmill(mill, look).body);
                assert!(
                    v > if mill.pumps() { 0.5 } else { 100. },
                    "{mill:?} {look}: {v}"
                );
            }
        }
    }
}

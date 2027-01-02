//! Models of pylons ([`timefly_core::settlement::power`]) and of the yards where lines end, and
//! where on them the wires hang.
//!
//! In every model the line runs along X, +Y is up, y = 0 is the ground and the whole is 1 high:
//! a pylon is scaled by its height, all ways alike. Colours are in the vertices.
use bevy_asset::RenderAssetUsages;
use bevy_mesh::{Indices, Mesh, PrimitiveTopology};
use timefly_core::settlement::power::{Pylon, Voltage};
use timefly_geom::{Builder, taper};

use crate::farm_machines::{Colour, Parts};
use crate::power::Wire;
use crate::prelude::*;
use crate::street_signs::faces::{Faces, WHOLE};

const GALVANISED: Colour = [138, 143, 146];
const TUBE_GREY: Colour = [150, 152, 150];
const WOOD: Colour = [146, 126, 104];
const GLASS: Colour = [88, 104, 100];
const CERAMIC: Colour = [120, 78, 58];
const CONCRETE: Colour = [166, 162, 154];
const TANK: Colour = [128, 138, 134];
const GRAVEL: Colour = [148, 142, 130];
const BOARD: Colour = [24, 34, 56];

/// How far a pylon's foot goes into the ground, for a slope.
const FOOT: f32 = -0.07;
/// A wire's insulators are this long.
const INSULATOR: f32 = 0.055;

/// How closely a model is seen: from afar a lattice has fewer bars, each thicker.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Detail {
    Near,
    Far,
}

/// An arm: how high it is, and how far out its tip.
type Arm = (f32, f32);

/// A lattice tower's shape: half its width at each height, from the ground up.
struct Lattice {
    waist: &'static [(f32, f32)],
    /// Arms to both sides, or to the one of their sign.
    pairs: &'static [Arm],
    singles: &'static [Arm],
}

const BARREL: Lattice = Lattice {
    waist: &[(0., 0.09), (0.56, 0.026), (0.93, 0.018), (1., 0.003)],
    pairs: &[(0.6, 0.125), (0.74, 0.165), (0.88, 0.115)],
    singles: &[],
};
const DANUBE: Lattice = Lattice {
    waist: &[(0., 0.09), (0.62, 0.026), (0.9, 0.018), (1., 0.003)],
    pairs: &[(0.66, 0.24), (0.84, 0.15)],
    singles: &[],
};
const TRIANGLE: Lattice = Lattice {
    waist: &[(0., 0.075), (0.64, 0.02), (0.93, 0.015), (1., 0.003)],
    pairs: &[],
    singles: &[(0.66, 0.13), (0.76, -0.12), (0.87, 0.105)],
};

/// Half the width of a [`Pylon::Delta`]'s crossbar and how high it is, and half its waist's.
const DELTA_BAR: (f32, f32) = (0.27, 0.9);
const DELTA_WAIST: (f32, f32) = (0.026, 0.6);
/// Half the way between a [`Pylon::HFrame`]'s poles, and its crossbar's height and half length.
const H_POLES: f32 = 0.115;
const H_BAR: (f32, f32) = (0.86, 0.25);
/// A [`Pylon::Guyed`]'s crossbar.
const V_BAR: (f32, f32) = (0.93, 0.33);
const TUBE_ARMS: [Arm; 3] = [(0.62, 0.1), (0.76, 0.12), (0.9, 0.1)];
const POLE_ARMS: [Arm; 3] = [(0.7, 0.085), (0.8, -0.085), (0.9, 0.085)];
/// A gantry's height is as much of its line's pylons', and half its width of its own height.
pub const GANTRY_SHARE: f32 = 0.42;
const GANTRY_HALF: f32 = 0.62;
/// The board on top of a gantry's beam with the power company's logo on both sides: its middle
/// and its size.
pub const GANTRY_BOARD: [Vec3; 2] = [Vec3::new(0., 1.05, 0.), Vec3::new(0.024, 0.32, 0.32)];
/// A yard's transformer: the middle and the size of its tank, and how wide the logos on it are.
const TRANSFORMER: [Vec3; 2] = [Vec3::new(1.46, 0.12, 0.), Vec3::new(0.26, 0.24, 0.6)];
const TANK_LOGO: f32 = 0.2;
/// How far a logo stands off what it is on.
const LOGO_OFF: f32 = 0.003;

/// Where a wire is held, from the pylon's foot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hold {
    pub at: Vec3,
    /// A wire over the others that takes the lightning, and hangs from no insulator.
    pub ground: bool,
}

/// Where the wires hang on a `pylon` of height 1, those of one side after the other's. One made
/// for two circuits has wires on its +Z side only, if `one_side`.
pub fn holds(pylon: Pylon, one_side: bool) -> Vec<Hold> {
    let hung = |(y, z): Arm| Hold {
        at: Vec3::new(0., y - INSULATOR, z * 0.96),
        ground: false,
    };
    let over = |y: f32, z: f32| Hold {
        at: Vec3::new(0., y, z),
        ground: true,
    };
    let both = |arms: &[Arm]| {
        let sides = if one_side { &[1.][..] } else { &[-1., 1.] };
        let of = |side: &f32| {
            let side = *side;
            arms.iter().map(move |&(y, z)| hung((y, z * side)))
        };
        sides.iter().flat_map(of).collect::<Vec<_>>()
    };
    let beam = |(y, half): (f32, f32), out: f32| {
        [-out, 0., out].map(|z| hung((y, z * half / 0.96))).to_vec()
    };
    let (mut wires, tops) = match pylon {
        Pylon::Barrel => (both(BARREL.pairs), vec![over(1., 0.)]),
        Pylon::Danube => {
            // The lower arm carries two to a side.
            let arms = [(0.66, 0.24), (0.66, 0.13), (0.84, 0.15)];
            (both(&arms), vec![over(1., 0.)])
        }
        Pylon::Triangle => {
            let arms = TRIANGLE.singles.iter().copied().map(hung);
            (arms.collect(), vec![over(1., 0.)])
        }
        Pylon::Tube => (both(&TUBE_ARMS), vec![over(1., 0.)]),
        Pylon::Pole => {
            let arms = POLE_ARMS.into_iter().map(hung);
            (arms.collect(), vec![over(1., 0.)])
        }
        Pylon::Delta => {
            let (half, y) = DELTA_BAR;
            let tops = [-1., 1.].map(|s| over(1., s * half * 0.62));
            (beam((y, half), 0.96), tops.to_vec())
        }
        Pylon::HFrame => {
            let tops = [-1., 1.].map(|s| over(1., s * H_POLES));
            (beam(H_BAR, 0.92), tops.to_vec())
        }
        Pylon::Guyed => {
            let tops = [-1., 1.].map(|s| over(1., s * 0.2));
            (beam(V_BAR, 0.94), tops.to_vec())
        }
    };
    wires.extend(tops);
    wires
}

/// The same for the gantry that a line of such pylons ends at, whose own height is 1: as many, in
/// the same order.
pub fn gantry_holds(pylon: Pylon, one_side: bool) -> Vec<Hold> {
    let held = holds(pylon, one_side);
    let wires = held.iter().filter(|h| !h.ground).count();
    let grounds = held.len() - wires;
    let spread = |k: usize, of: usize, half: f32| {
        if of < 2 {
            half
        } else {
            half * (2. * k as f32 / (of - 1) as f32 - 1.)
        }
    };
    // From -Z to +Z, whichever arms they come from.
    let mut order: Vec<usize> = (0..wires).collect();
    order.sort_by(|&a, &b| held[a].at.z.total_cmp(&held[b].at.z));
    let mut out = vec![held[0]; wires];
    for (place, wire) in order.into_iter().enumerate() {
        out[wire].at = Vec3::new(0., 0.8, spread(place, wires, GANTRY_HALF * 0.82));
    }
    out.extend((0..grounds).map(|k| Hold {
        at: Vec3::new(0., 1., spread(k, grounds, GANTRY_HALF)),
        ground: true,
    }));
    out
}

/// A `pylon` of height 1.
pub fn pylon(pylon: Pylon, detail: Detail) -> Mesh {
    let mut p = Parts::default();
    match pylon {
        Pylon::Barrel => lattice(&mut p, &BARREL, detail),
        Pylon::Danube => lattice(&mut p, &DANUBE, detail),
        Pylon::Triangle => lattice(&mut p, &TRIANGLE, detail),
        Pylon::Delta => delta(&mut p, detail),
        Pylon::HFrame => h_frame(&mut p),
        Pylon::Tube => tube(&mut p, &TUBE_ARMS, true),
        Pylon::Pole => tube(&mut p, &POLE_ARMS, false),
        Pylon::Guyed => guyed(&mut p, detail),
    }
    if detail == Detail::Near {
        // Wires on both sides or not, the arms have their insulators.
        for hold in holds(pylon, false).iter().filter(|h| !h.ground) {
            insulator(&mut p, hold.at + Vec3::Y * INSULATOR, hold.at);
        }
    }
    p.mesh()
}

fn insulator(p: &mut Parts, from: Vec3, to: Vec3) {
    const DISCS: usize = 5;
    taper(p.of(GLASS), from, to, 0.0012, 0.0012);
    for k in 0..DISCS {
        let at = from.lerp(to, (k as f32 + 0.7) / DISCS as f32);
        let down = (to - from).normalize() * 0.003;
        taper(p.of(GLASS), at - down, at + down, 0.0028, 0.0048);
    }
}

/// How thick (its radius) a lattice's leg is, and its other bars.
fn bars(detail: Detail) -> [f32; 2] {
    match detail {
        Detail::Near => [0.0042, 0.0019],
        Detail::Far => [0.0062, 0.0034],
    }
}

/// A bar of angle iron: three sides are enough.
fn bar(b: &mut Builder, from: Vec3, to: Vec3, radius: f32) {
    let ahead = (to - from).normalize_or(Vec3::Y);
    let (u, v) = ahead.any_orthonormal_pair();
    let rim = [0., 1., 2.].map(|k: f32| {
        let (s, c) = (k * std::f32::consts::TAU / 3.).sin_cos();
        (u * c + v * s) * radius
    });
    let points: Vec<Vec3> = rim
        .iter()
        .map(|r| from + r)
        .chain(rim.iter().map(|r| to + r))
        .collect();
    // Wound so that its sides face out.
    let sides: Vec<[usize; 3]> = (0..3)
        .flat_map(|k| {
            let n = (k + 1) % 3;
            [[k, n, 3 + n], [k, 3 + n, 3 + k]]
        })
        .collect();
    b.add(&points, &sides);
}

/// Half a mast's width at the height `y`, by its `outline`.
fn half_at(outline: &[(f32, f32)], y: f32) -> f32 {
    let after = outline.partition_point(|&(h, _)| h < y);
    if after == 0 || after == outline.len() {
        return outline[after.min(outline.len() - 1)].1;
    }
    let [(y0, a), (y1, b)] = [outline[after - 1], outline[after]];
    a + (b - a) * (y - y0) / (y1 - y0)
}

/// A square lattice mast from `from` to `to`, `half` its width at each share of the way, cut into
/// `stages` that are as high as they are wide.
fn mast(
    b: &mut Builder,
    [from, to]: [Vec3; 2],
    half: &dyn Fn(f32) -> f32,
    detail: Detail,
    stages: usize,
) {
    let [leg, brace] = bars(detail);
    let axis = (to - from).normalize();
    // Its sides lie along the line and across it.
    let x = Vec3::X;
    let z = x.cross(axis).normalize();
    let corner = |k: usize, t: f32| {
        let (i, j) = [(1., 1.), (1., -1.), (-1., -1.), (-1., 1.)][k % 4];
        from.lerp(to, t) + (x * i + z * j) * half(t)
    };
    // Shorter towards the top, as the mast gets slimmer.
    let mut cuts = vec![0.];
    let whole: f32 = (0..64)
        .map(|k| 1. / (half((k as f32 + 0.5) / 64.) + 0.008))
        .sum();
    let (mut sum, mut next) = (0., 1);
    for k in 0..64 {
        sum += 1. / (half((k as f32 + 0.5) / 64.) + 0.008);
        if next < stages && sum >= whole * next as f32 / stages as f32 {
            cuts.push((k + 1) as f32 / 64.);
            next += 1;
        }
    }
    cuts.push(1.);
    for k in 0..4 {
        for pair in cuts.windows(2) {
            let [low, high] = [pair[0], pair[1]];
            bar(b, corner(k, low), corner(k, high), leg);
            bar(b, corner(k, low), corner(k + 1, high), brace);
            if detail == Detail::Near {
                bar(b, corner(k + 1, low), corner(k, high), brace);
                bar(b, corner(k, high), corner(k + 1, high), brace);
            }
        }
    }
}

/// An arm out to `tip` from a mast `half` wide there, its foot `deep` below.
fn arm(b: &mut Builder, tip: Vec3, half: f32, deep: f32, detail: Detail) {
    let [_, brace] = bars(detail);
    let side = tip.z.signum() * half;
    let root = |x: f32, up: f32| Vec3::new(x * half, tip.y + up, side);
    for x in [-1., 1.] {
        bar(b, root(x, 0.), tip, brace * 1.3);
        bar(b, root(x, deep), tip, brace * 1.3);
    }
    if detail == Detail::Near {
        for k in 1..4 {
            let t = k as f32 / 4.;
            let [low, high] = [0., deep].map(|up| [-1., 1.].map(|x| root(x, up).lerp(tip, t)));
            bar(b, low[0], low[1], brace);
            for i in 0..2 {
                bar(b, low[i], high[i], brace);
                bar(
                    b,
                    high[i],
                    root([-1., 1.][i], 0.).lerp(tip, t - 0.25),
                    brace,
                );
            }
        }
    }
}

fn feet(p: &mut Parts, half: f32) {
    for (x, z) in [(1., 1.), (1., -1.), (-1., -1.), (-1., 1.)] {
        let at = Vec3::new(x * half, 0., z * half);
        p.of(CONCRETE).cuboid(
            at + Vec3::Y * (FOOT / 2. + 0.004),
            Vec3::new(0.02, 0.008 - FOOT, 0.02),
            Quat::IDENTITY,
        );
    }
}

fn lattice(p: &mut Parts, shape: &Lattice, detail: Detail) {
    let stages = match detail {
        Detail::Near => 11,
        Detail::Far => 6,
    };
    let half = |t: f32| half_at(shape.waist, t);
    mast(
        p.of(GALVANISED),
        [Vec3::ZERO, Vec3::Y],
        &half,
        detail,
        stages,
    );
    let sides = shape.pairs.iter().flat_map(|&(y, z)| [(y, z), (y, -z)]);
    for (y, z) in sides.chain(shape.singles.iter().copied()) {
        let half = half_at(shape.waist, y);
        arm(p.of(GALVANISED), Vec3::new(0., y, z), half, 0.045, detail);
    }
    feet(p, shape.waist[0].1);
}

/// A crossbar of lattice at the height `y`, `half` to each side.
fn beam(b: &mut Builder, y: f32, half: f32, deep: f32, detail: Detail) {
    let [_, brace] = bars(detail);
    let bays = match detail {
        Detail::Near => 12,
        Detail::Far => 6,
    };
    let at = |k: usize, x: f32, up: f32| {
        let z = half * (2. * k as f32 / bays as f32 - 1.);
        // It thins towards its ends.
        let own = 1. - 0.75 * (z / half).abs().powi(4);
        Vec3::new(x * deep / 2. * own, y + up * deep * own, z)
    };
    for k in 0..bays {
        for x in [-1., 1.] {
            bar(b, at(k, x, 0.), at(k + 1, x, 0.), brace * 1.4);
            bar(b, at(k, x, 1.), at(k + 1, x, 1.), brace * 1.4);
            let [low, high] = if k % 2 == 0 { [0., 1.] } else { [1., 0.] };
            bar(b, at(k, x, low), at(k + 1, x, high), brace);
        }
        if detail == Detail::Near {
            bar(b, at(k, -1., 0.), at(k + 1, 1., 0.), brace);
        }
    }
}

fn delta(p: &mut Parts, detail: Detail) {
    let (half, y) = DELTA_BAR;
    let (waist, neck) = DELTA_WAIST;
    let stages = match detail {
        Detail::Near => [7, 5],
        Detail::Far => [4, 2],
    };
    let b = p.of(GALVANISED);
    let body = |t: f32| 0.085 + (waist - 0.085) * t;
    mast(b, [Vec3::ZERO, Vec3::Y * neck], &body, detail, stages[0]);
    for side in [-1., 1.] {
        // The head opens like a window round the middle wire.
        let shoulder = Vec3::new(0., y, side * half * 0.55);
        let from = Vec3::new(0., neck, side * waist * 0.4);
        mast(
            b,
            [from, shoulder],
            &|t| 0.012 + 0.006 * t,
            detail,
            stages[1],
        );
        let peak = Vec3::new(0., 1., side * half * 0.62);
        for z in [0.42, 0.72] {
            bar(
                b,
                Vec3::new(0., y + 0.02, side * half * z),
                peak,
                bars(detail)[1] * 1.6,
            );
        }
    }
    beam(b, y, half, 0.032, detail);
    feet(p, 0.085);
}

fn h_frame(p: &mut Parts) {
    let (y, half) = H_BAR;
    for side in [-1., 1.] {
        let z = side * H_POLES;
        taper(
            p.of(WOOD),
            Vec3::new(0., FOOT, z),
            Vec3::new(0., 1., z),
            0.011,
            0.0075,
        );
    }
    let across = |x: f32| Vec3::new(x, y + 0.004, 0.);
    for x in [-0.011, 0.011] {
        p.of(WOOD).cuboid(
            across(x),
            Vec3::new(0.008, 0.013, 2. * half),
            Quat::IDENTITY,
        );
    }
    // Braced with a cross, as the taller ones are.
    for side in [-1., 1.] {
        let ends = [
            Vec3::new(0.01 * side, 0.48, -H_POLES),
            Vec3::new(0.01 * side, 0.74, H_POLES),
        ];
        let turned = ends.map(|e| e * Vec3::new(1., 1., side));
        taper(p.of(WOOD), turned[0], turned[1], 0.0045, 0.0045);
        // And its arms from below.
        let knee = Vec3::new(0., y - 0.07, side * H_POLES);
        taper(
            p.of(WOOD),
            knee,
            Vec3::new(0., y, side * half * 0.8),
            0.004,
            0.004,
        );
    }
}

fn tube(p: &mut Parts, arms: &[Arm], both: bool) {
    taper(p.of(TUBE_GREY), Vec3::Y * FOOT, Vec3::Y, 0.0215, 0.0085);
    let sides = if both { &[1., -1.][..] } else { &[1.] };
    for side in sides {
        for &(y, z) in arms {
            // An arm rises a little to its tip.
            let root = Vec3::new(0., y - 0.022, 0.);
            taper(
                p.of(TUBE_GREY),
                root,
                Vec3::new(0., y, z * side),
                0.0065,
                0.0032,
            );
        }
    }
    taper(
        p.of(CONCRETE),
        Vec3::Y * FOOT,
        Vec3::Y * 0.006,
        0.034,
        0.034,
    );
}

fn guyed(p: &mut Parts, detail: Detail) {
    let (y, half) = V_BAR;
    let stages = match detail {
        Detail::Near => 16,
        Detail::Far => 7,
    };
    let b = p.of(GALVANISED);
    for side in [-1., 1.] {
        let head = Vec3::new(0., y, side * half * 0.6);
        // Slim at both ends.
        let slim = |t: f32| 0.005 + 0.015 * (4. * t * (1. - t)).sqrt();
        mast(b, [Vec3::ZERO, head], &slim, detail, stages);
        let peak = Vec3::new(0., 1., side * 0.2);
        for z in [0.45, 0.75] {
            bar(
                b,
                Vec3::new(0., y + 0.02, side * half * z),
                peak,
                bars(detail)[1] * 1.6,
            );
        }
    }
    beam(b, y, half, 0.036, detail);
    let guy = match detail {
        Detail::Near => 0.0007,
        Detail::Far => 0.0014,
    };
    for (x, z) in [(1., 1.), (1., -1.), (-1., -1.), (-1., 1.)] {
        let head = Vec3::new(0., y, z * half * 0.6);
        bar(b, head, Vec3::new(x * 0.42, FOOT, z * 0.36), guy);
    }
    p.of(CONCRETE).cuboid(
        Vec3::Y * (FOOT / 2. + 0.008),
        Vec3::new(0.05, 0.016 - FOOT, 0.05),
        Quat::IDENTITY,
    );
}

/// The gantry, 1 high, that the wires of a line end at in a substation.
pub fn gantry() -> Mesh {
    let mut p = Parts::default();
    for side in [-1., 1.] {
        let z = side * GANTRY_HALF;
        let post = |t: f32| 0.05 - 0.028 * t;
        let ends = [Vec3::new(0., 0., z), Vec3::new(0., 0.84, z)];
        gantry_post(p.of(GALVANISED), ends, &post);
        bar(p.of(GALVANISED), ends[1], Vec3::new(0., 1., z), 0.012);
        p.of(CONCRETE).cuboid(
            Vec3::new(0., -0.07, z),
            Vec3::new(0.16, 0.18, 0.16),
            Quat::IDENTITY,
        );
    }
    for (x, y) in [(-1., 0.), (1., 0.), (-1., 1.), (1., 1.)] {
        let at = |z: f32| Vec3::new(x * 0.03, 0.8 + y * 0.06, z);
        bar(p.of(GALVANISED), at(-GANTRY_HALF), at(GANTRY_HALF), 0.008);
    }
    for k in 0..12 {
        let z = |k: usize| GANTRY_HALF * (k as f32 / 6. - 1.);
        for x in [-0.03, 0.03] {
            let [low, high] = if k % 2 == 0 { [0.8, 0.86] } else { [0.86, 0.8] };
            bar(
                p.of(GALVANISED),
                Vec3::new(x, low, z(k)),
                Vec3::new(x, high, z(k + 1)),
                0.005,
            );
        }
    }
    let [middle, size] = GANTRY_BOARD;
    p.of(BOARD).cuboid(middle, size, Quat::IDENTITY);
    for z in [-0.1, 0.1] {
        bar(
            p.of(GALVANISED),
            Vec3::new(0., 0.8, z),
            Vec3::new(0., middle.y, z),
            0.01,
        );
    }
    p.mesh()
}

/// The logos on a [`gantry`]'s board, one to the line and one to the yard.
pub fn gantry_logos() -> Mesh {
    let [middle, size] = GANTRY_BOARD;
    let mut faces = Faces::default();
    for yaw in [0., std::f32::consts::PI] {
        let turn = Quat::from_rotation_y(yaw);
        let at = middle + turn * Vec3::X * (size.x / 2. + LOGO_OFF);
        faces.board(at, turn, [size.z, size.y], WHOLE);
    }
    faces.mesh()
}

/// The logos on the transformer of a [`yard`], on all its sides but the one with the radiators.
pub fn yard_logos() -> Mesh {
    use std::f32::consts::{FRAC_PI_2, PI};
    let [middle, size] = TRANSFORMER;
    let mut faces = Faces::default();
    for (yaw, deep) in [(PI, size.x), (FRAC_PI_2, size.z), (-FRAC_PI_2, size.z)] {
        let turn = Quat::from_rotation_y(yaw);
        let at = middle + turn * Vec3::X * (deep / 2. + LOGO_OFF);
        faces.board(at, turn, [TANK_LOGO; 2], WHOLE);
    }
    faces.mesh()
}

/// The yard behind it, along +X, on its gravel, whose top is at y = 0: posts for the switches, and
/// a transformer.
pub fn yard() -> Mesh {
    let mut p = Parts::default();
    let [size, middle] = pad_box();
    p.of(GRAVEL).cuboid(middle, size, Quat::IDENTITY);
    // Two rows of posts with the switches on them, and the pipes from one to the next.
    for lane in [-0.36, 0., 0.36] {
        for x in [0.4, 0.85] {
            let foot = Vec3::new(x, -0.12, lane);
            taper(p.of(GALVANISED), foot, foot + Vec3::Y * 0.3, 0.018, 0.018);
            for ring in 0..5 {
                let at = foot + Vec3::Y * (0.31 + 0.028 * ring as f32);
                taper(p.of(CERAMIC), at, at + Vec3::Y * 0.02, 0.026, 0.014);
            }
        }
        let bus = |x: f32, y: f32| Vec3::new(x, y, lane);
        taper(
            p.of(TUBE_GREY),
            bus(0.36, 0.335),
            bus(1.3, 0.335),
            0.007,
            0.007,
        );
        bar(p.of(TUBE_GREY), bus(0., 0.76), bus(0.4, 0.335), 0.004);
        // Down to the transformer, through its lid.
        taper(
            p.of(CERAMIC),
            bus(1.42, 0.24).with_z(lane * 0.6),
            bus(1.38, 0.38).with_z(lane * 0.6),
            0.024,
            0.01,
        );
        bar(
            p.of(TUBE_GREY),
            bus(1.3, 0.335),
            bus(1.38, 0.38).with_z(lane * 0.6),
            0.004,
        );
    }
    let [middle, size] = TRANSFORMER;
    p.of(TANK).cuboid(middle, size, Quat::IDENTITY);
    p.of(CONCRETE).cuboid(
        Vec3::new(1.5, -0.07, 0.),
        Vec3::new(0.56, 0.16, 0.86),
        Quat::IDENTITY,
    );
    for k in 0..9 {
        let z = 0.27 * (k as f32 / 4. - 1.);
        p.of(TANK).cuboid(
            Vec3::new(1.66, 0.12, z),
            Vec3::new(0.1, 0.2, 0.018),
            Quat::IDENTITY,
        );
    }
    let drum = |z: f32| Vec3::new(1.56, 0.31, z);
    taper(p.of(TANK), drum(-0.2), drum(0.2), 0.04, 0.04);
    p.mesh()
}

/// The size and the middle of a yard's ground, in its gantry's heights.
pub fn pad_box() -> [Vec3; 2] {
    [Vec3::new(2.3, 0.3, 1.6), Vec3::new(0.75, -0.15, 0.)]
}

fn gantry_post(b: &mut Builder, [from, to]: [Vec3; 2], half: &dyn Fn(f32) -> f32) {
    let corner = |k: usize, t: f32| {
        let (i, j) = [(1., 1.), (1., -1.), (-1., -1.), (-1., 1.)][k % 4];
        from.lerp(to, t) + Vec3::new(i, 0., j) * half(t)
    };
    const STAGES: usize = 6;
    for k in 0..4 {
        bar(b, corner(k, 0.), corner(k, 1.), 0.008);
        for s in 0..STAGES {
            let [low, high] = [s, s + 1].map(|s| s as f32 / STAGES as f32);
            let [low, high] = if s % 2 == 0 { [low, high] } else { [high, low] };
            bar(b, corner(k, low), corner(k + 1, high), 0.004);
        }
    }
}

/// The wires as ribbons that `wire.wesl` turns to the viewer, measured from `origin`: the way each
/// runs in the normals, and its side and radius (m) in the texture coordinates.
pub fn wires(wires: &[Wire], voltage: Voltage, origin: Vec3) -> Mesh {
    /// A wire is straight for about so long (m).
    const STEP_M: f32 = 18.;
    // The stronger lines have two, three or four wires close together to a circuit's third.
    let carries = match voltage {
        Voltage::Low | Voltage::Kv100 => 0.022,
        Voltage::Kv200 => 0.032,
        Voltage::Kv300 => 0.045,
        Voltage::Kv600 => 0.06,
    };
    let (mut at, mut along) = (Vec::<Vec3>::new(), Vec::<Vec3>::new());
    let mut side: Vec<Vec2> = Vec::new();
    let mut index: Vec<u32> = Vec::new();
    for wire in wires {
        let steps = (wire.from.distance(wire.to) / STEP_M).ceil().clamp(2., 48.) as u32;
        let radius = if wire.ground { 0.012 } else { carries };
        let first = at.len() as u32;
        for k in 0..=steps {
            let t = k as f32 / steps as f32;
            let slope = wire.to - wire.from - Vec3::Y * 4. * wire.sag * (1. - 2. * t);
            for s in [-1., 1.] {
                at.push(wire.at(t) - origin);
                along.push(slope.normalize_or(Vec3::X));
                side.push(Vec2::new(s, radius));
            }
        }
        for k in 0..steps {
            let [a, b, c, d] = [0, 1, 2, 3].map(|i| first + 2 * k + i);
            index.extend([a, b, c, b, d, c]);
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, along)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, side)
    .with_inserted_indices(Indices::U32(index))
}

/// Boxes about a pylon's solid parts, 1 high: their middles and half sizes. The wires and the
/// open lattice of an arm let the fly through.
pub fn solid(pylon: Pylon) -> Vec<(Vec3, Vec3)> {
    let stack = |outline: &[(f32, f32)]| {
        const BOXES: usize = 6;
        let outline = outline.to_vec();
        (0..BOXES)
            .map(move |k| {
                let y = (k as f32 + 0.5) / BOXES as f32;
                let half = half_at(&outline, y).max(0.004);
                (Vec3::Y * y, Vec3::new(half, 0.5 / BOXES as f32, half))
            })
            .collect::<Vec<_>>()
    };
    let across = |y: f32, half: f32| (Vec3::Y * y, Vec3::new(0.012, 0.018, half));
    match pylon {
        Pylon::Barrel => stack(BARREL.waist),
        Pylon::Danube => stack(DANUBE.waist),
        Pylon::Triangle => stack(TRIANGLE.waist),
        Pylon::Tube | Pylon::Pole => stack(&[(0., 0.021), (1., 0.009)]),
        Pylon::Delta => {
            let mut out = stack(&[(0., 0.085), (0.6, 0.026)]);
            out.truncate(4);
            out.push(across(DELTA_BAR.1, DELTA_BAR.0));
            out
        }
        Pylon::HFrame => {
            let mut out = Vec::from([-1., 1.].map(|side| {
                let middle = Vec3::new(0., 0.5, side * H_POLES);
                (middle, Vec3::new(0.01, 0.5, 0.01))
            }));
            out.push(across(H_BAR.0, H_BAR.1));
            out
        }
        Pylon::Guyed => {
            let mut out: Vec<_> = (0..6)
                .flat_map(|k| {
                    let t = (k as f32 + 0.5) / 6.;
                    [-1., 1.].map(|side| {
                        let middle = Vec3::new(0., t * V_BAR.0, side * t * V_BAR.1 * 0.6);
                        (middle, Vec3::new(0.018, V_BAR.0 / 12., 0.034))
                    })
                })
                .collect();
            out.push(across(V_BAR.0, V_BAR.1));
            out
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_mesh::VertexAttributeValues;

    fn corners(mesh: &Mesh) -> Vec<Vec3> {
        let Some(VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no places");
        };
        at.iter().copied().map(Vec3::from).collect()
    }

    #[test]
    fn a_pylon_is_one_high_and_holds_its_wires() {
        for kind in Pylon::ALL {
            for detail in [Detail::Near, Detail::Far] {
                let at = corners(&pylon(kind, detail));
                let top = at.iter().map(|p| p.y).fold(0., f32::max);
                assert!((0.99..1.02).contains(&top), "{kind:?}: {top}");
                assert!(
                    at.len() / 3 < 9_000,
                    "{kind:?} {detail:?}: {}",
                    at.len() / 3
                );
                // Every wire hangs just under something, or lies on it.
                for hold in holds(kind, false) {
                    let up = if hold.ground { 0. } else { INSULATOR };
                    // Along the bars' edges as well as at their ends.
                    let edges = at.as_chunks::<3>().0.iter().flat_map(|&[a, b, c]| {
                        (0..=20).flat_map(move |k| {
                            [(a, b), (b, c), (c, a)].map(|(p, q)| p.lerp(q, k as f32 / 20.))
                        })
                    });
                    let near = edges
                        .map(|p| p.distance(hold.at + Vec3::Y * up))
                        .fold(f32::MAX, f32::min);
                    assert!(near < 0.03, "{kind:?} {detail:?} {hold:?}: {near}");
                }
            }
            let far = corners(&pylon(kind, Detail::Far)).len();
            assert!(far <= corners(&pylon(kind, Detail::Near)).len());
        }
    }

    #[test]
    fn a_line_ends_with_as_many_wires_as_it_has() {
        for kind in Pylon::ALL {
            for one_side in [false, true] {
                let wires = holds(kind, one_side);
                let ends = gantry_holds(kind, one_side);
                assert_eq!(wires.len(), ends.len());
                let phases = wires.iter().filter(|h| !h.ground).count();
                let double = matches!(kind, Pylon::Barrel | Pylon::Danube | Pylon::Tube);
                assert_eq!(phases, if double && !one_side { 6 } else { 3 }, "{kind:?}");
                for (a, b) in wires.iter().zip(&ends) {
                    assert_eq!(a.ground, b.ground);
                }
                // They don't cross on the way.
                for (a, b) in wires.iter().zip(&ends) {
                    for (c, d) in wires.iter().zip(&ends) {
                        if !a.ground && !c.ground && a.at.z < c.at.z {
                            assert!(b.at.z < d.at.z);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_pylons_boxes_lie_within_it() {
        for kind in Pylon::ALL {
            let at = corners(&pylon(kind, Detail::Near));
            let wide = at.iter().map(|p| p.z.abs()).fold(0., f32::max);
            for (middle, half) in solid(kind) {
                assert!(
                    middle.y - half.y > -0.01 && middle.y + half.y < 1.01,
                    "{kind:?}"
                );
                assert!(middle.z.abs() + half.z < wide + 0.01, "{kind:?}");
            }
        }
    }

    /// Each looks out from the side it is on, just off it.
    #[test]
    fn a_substations_logos_lie_on_its_board_and_transformer() {
        for (logos, [middle, size], count) in [
            (gantry_logos(), GANTRY_BOARD, 2),
            (yard_logos(), TRANSFORMER, 3),
        ] {
            let normals = logos.attribute(Mesh::ATTRIBUTE_NORMAL).unwrap();
            let normals = normals.as_float3().unwrap();
            let at = corners(&logos);
            assert_eq!(at.len(), 4 * count);
            for (k, four) in at.as_chunks::<4>().0.iter().enumerate() {
                let out = Vec3::from(normals[4 * k]);
                for p in four {
                    let from = *p - middle;
                    let off = from.dot(out) - (size / 2.).dot(out.abs());
                    assert!((off - LOGO_OFF).abs() < 1e-4, "{off}");
                    let along = from - out * from.dot(out);
                    assert!(along.abs().cmple(size / 2. + 1e-4).all(), "{along}");
                }
                // Upright, and its right is the reader's.
                let [a, b, _, d] = *four;
                assert!(a.y > d.y && (b - a).cross(Vec3::Y).dot(out) > 0.);
            }
        }
    }

    #[test]
    fn a_bars_sides_face_out() {
        let mut b = Builder::default();
        bar(&mut b, Vec3::ZERO, Vec3::new(1., 2., 3.), 0.1);
        for [p, q, r] in b.faces() {
            let middle = (p + q + r) / 3.;
            let ahead = Vec3::new(1., 2., 3.).normalize();
            let out = middle - ahead * middle.dot(ahead);
            assert!((q - p).cross(r - p).dot(out) > 0.);
        }
    }

    #[test]
    fn gantry_spans_its_half_width_and_yard_builds() {
        let g = corners(&gantry());
        assert!(!g.is_empty());
        let top = g.iter().map(|p| p.y).fold(f32::MIN, f32::max);
        let bottom = g.iter().map(|p| p.y).fold(f32::MAX, f32::min);
        let wide = g.iter().map(|p| p.z.abs()).fold(0., f32::max);
        assert!((1.0..1.3).contains(&top), "{top}");
        assert!(bottom < 0.0, "{bottom}");
        assert!(wide >= GANTRY_HALF - 0.01, "{wide}");
        for hold in gantry_holds(Pylon::Barrel, false) {
            assert!(hold.at.z.abs() <= wide + 0.02, "{hold:?}");
        }
        assert!(yard().count_vertices() > 0);
    }

    #[test]
    fn wires_build_ribbons_for_every_voltage() {
        let origin = Vec3::new(10., 2., -5.);
        let empty = wires(&[], Voltage::Low, origin);
        assert_eq!(empty.count_vertices(), 0);
        let sample = [
            Wire {
                from: origin + Vec3::new(0., 20., 0.),
                to: origin + Vec3::new(100., 20., 0.),
                sag: 4.,
                ground: true,
            },
            Wire {
                from: origin + Vec3::new(0., 16., 3.),
                to: origin + Vec3::new(100., 16., 3.),
                sag: 4.,
                ground: false,
            },
        ];
        for (voltage, want_radius) in [
            (Voltage::Low, 0.022),
            (Voltage::Kv100, 0.022),
            (Voltage::Kv200, 0.032),
            (Voltage::Kv300, 0.045),
            (Voltage::Kv600, 0.06),
        ] {
            let m = wires(&sample, voltage, origin);
            let pos = corners(&m);
            let normals = m
                .attribute(Mesh::ATTRIBUTE_NORMAL)
                .unwrap()
                .as_float3()
                .unwrap();
            let Some(bevy_mesh::VertexAttributeValues::Float32x2(uvs)) =
                m.attribute(Mesh::ATTRIBUTE_UV_0)
            else {
                panic!("expected Float32x2 uvs");
            };
            let Some(Indices::U32(idx)) = m.indices() else {
                panic!("expected u32 indices");
            };
            assert!(!idx.is_empty() && idx.len() % 6 == 0);
            assert!(idx.iter().all(|&i| (i as usize) < pos.len()));
            assert!((pos[0] - Vec3::new(0., 20., 0.)).length() < 1e-4);
            assert!(
                normals
                    .iter()
                    .all(|n| (Vec3::from(*n).length() - 1.0).abs() < 1e-3)
            );
            let radii: Vec<f32> = uvs.iter().map(|uv| uv[1]).collect();
            assert!(radii.iter().any(|&r| (r - 0.012).abs() < 1e-5));
            assert!(radii.iter().any(|&r| (r - want_radius).abs() < 1e-5));
            assert!(uvs.iter().all(|uv| uv[0] == -1.0 || uv[0] == 1.0));
        }
    }
}

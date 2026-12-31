//! The first boat lift of the Canal du Centre: two iron baths, each big enough for a barge, stand on two
//! pistons. The one at the top takes a little more water and sinks, and its weight lifts the other.
//! `+x` is upstream, where the canal lies 15.4 m higher.
use super::*;

const IRON: Colour = [92, 116, 110];
const RUST: Colour = [118, 92, 74];
const STONE: Colour = [186, 178, 160];
const WATER: Colour = [84, 104, 98];
const HULL: Colour = [70, 66, 64];
const RISE: f32 = 15.4;
/// Where the baths' middles run, half of how long they are, and half of how wide.
const LANE: f32 = 5.2;
const HALF: f32 = 21.5;
const WIDE: f32 = 2.9;
/// The low water's top, over the ground.
const LEVEL: f32 = 1.2;

pub(super) fn lift(s: &mut Site) {
    let stuck = s.phase == Some("stuck");
    ground(s);
    let up = [RISE, 0.];
    for (side, y) in [1., -1.].into_iter().zip(up) {
        bath(s, side * LANE, y, stuck);
    }
    towers(s);
    ends(s);
    aqueduct(s);
    pump_house(s);
    if !stuck {
        barge(s, Vec2::new(-1., LANE), LEVEL + RISE);
        barge(s, Vec2::new(-1., -LANE), LEVEL);
        barge(s, Vec2::new(-52., -LANE), LEVEL);
    } else {
        launch(s, Vec2::new(-50., LANE), LEVEL);
        launch(s, Vec2::new(-2., -LANE), LEVEL);
    }
}

/// The low canal, the dry pit under the baths, and the hill that the high canal comes out of.
fn ground(s: &mut Site) {
    s.with_finish(Finish::Glass, |s| {
        s.block(WATER, [-50., 0., 56., 17.], 0., LEVEL)
    });
    s.with_finish(Finish::Stone, |s| {
        for side in [-1., 1.] {
            s.block(STONE, [-28., side * 9.4, 100., 1.8], 0., 2.);
        }
        s.block(STONE, [0., 0., 46., 17.], 0., 0.62);
        s.block(STONE, [42., 0., 5., 30.], 0., RISE + 1.4);
    });
    let bank = |x: f32| [Vec2::new(x, -30.), Vec2::new(x, 30.)];
    let (a, b) = (bank(44.4), bank(77.));
    let n = s.steps(4, 3, 2);
    for i in 0..n {
        let t = i as f32 / n as f32;
        let wide = 60. - 32. * t;
        let (lo, hi) = ((RISE + 1.) * t, (RISE + 1.) * (t + 1. / n as f32));
        let mid = 0.5 * (a[0].x + b[0].x);
        s.taper(
            TURF,
            [mid, 0., b[0].x - a[0].x, wide],
            lo,
            hi,
            [b[0].x - a[0].x, wide - 32. / n as f32],
        );
    }
    s.with_finish(Finish::Glass, |s| {
        s.block(WATER, [61., 0., 32., 14.], RISE + 0.4, RISE + 1.3);
    });
    for side in [-1., 1.] {
        s.block(FLAGS, [61., side * 7.8, 32., 1.6], RISE + 0.8, RISE + 1.7);
    }
}

/// One bath full of water, on its piston.
fn bath(s: &mut Site, z: f32, y: f32, stuck: bool) {
    let foot = y - 1.6 + LEVEL;
    let c = if stuck { RUST } else { IRON };
    let base = foot.max(0.66);
    s.block(c, [0., z, 2. * HALF, 2. * WIDE], base, base + 0.4);
    for side in [-1., 1.] {
        s.block(
            c,
            [0., z + side * WIDE, 2. * HALF, 0.3],
            base,
            y + LEVEL + 1.1,
        );
        s.block(c, [side * HALF, z, 0.3, 2. * WIDE], base, y + LEVEL + 0.8);
    }
    s.with_finish(Finish::Glass, |s| {
        s.block(
            WATER,
            [0., z, 2. * HALF - 0.4, 2. * WIDE - 0.3],
            base + 0.3,
            y + LEVEL,
        );
    });
    if s.near() {
        let n = s.steps(17, 9, 1);
        for i in 0..n {
            let x = 2. * HALF * ((i as f32 + 0.5) / n as f32 - 0.5);
            for side in [-1., 1.] {
                s.block(
                    c,
                    [x, z + side * (WIDE + 0.25), 0.22, 0.3],
                    base,
                    y + LEVEL + 1.1,
                );
            }
        }
    }
    if y > 2. {
        s.post(
            STEEL,
            Vec2::new(0., z),
            &[(1., 0.2), (1., foot + 0.1)],
            s.steps(14, 9, 6),
        );
        // Deep under its middle, where the piston pushes, the frame is strongest.
        for side in [-1., 1.] {
            let a = Vec3::new(side * 2., foot - 2.2, z);
            s.beam(c, a, Vec3::new(side * 0.94 * HALF, foot - 0.2, z), 0.3);
        }
        s.block(c, [0., z, 5., 3.4], foot - 2.4, foot + 0.1);
    }
}
const STEEL: Colour = [150, 156, 158];

/// A tower of four legs with crosses between them.
fn lattice(s: &mut Site, p: Vec2, [l, w]: [f32; 2], [lo, hi]: [f32; 2]) {
    let leg = |i: usize| {
        let sx = if i == 0 || i == 3 { -0.5 } else { 0.5 };
        let sz = if i < 2 { -0.5 } else { 0.5 };
        p + Vec2::new(sx * l, sz * w)
    };
    if !s.near() {
        s.block(IRON, [p.x, p.y, 0.7 * l, 0.7 * w], lo, hi);
        return;
    }
    let n = s.steps(5, 3, 1);
    for i in 0..4 {
        let (a, b) = (leg(i), leg(i + 1 - 4 * (i / 3)));
        s.beam(IRON, point(a, lo), point(a, hi), 0.17);
        for k in 0..n {
            let y = |k: usize| lo + (hi - lo) * k as f32 / n as f32;
            s.rod(IRON, point(a, y(k)), point(b, y(k + 1)), 0.08);
            s.rod(IRON, point(b, y(k)), point(a, y(k + 1)), 0.08);
            s.rod(IRON, point(a, y(k + 1)), point(b, y(k + 1)), 0.1);
        }
    }
}

/// The towers that keep the baths upright on their way, and the bridge that ties their heads.
fn towers(s: &mut Site) {
    let top = RISE + 7.6;
    for z in [-10.2, 0., 10.2] {
        s.block(STONE, [0., z, 5., 2.4], 0., 1.4);
        lattice(s, Vec2::new(0., z), [4., 1.7], [1.4, top]);
    }
    for x in [-1.8, 1.8] {
        for y in [top, top + 1.8] {
            s.beam(IRON, Vec3::new(x, y, -11.), Vec3::new(x, y, 11.), 0.2);
        }
        for i in 0..s.steps(10, 6, 0) {
            let z = -11. + 2.2 * i as f32;
            let (a, b) = if i % 2 == 0 { (0., 1.8) } else { (1.8, 0.) };
            s.rod(
                IRON,
                Vec3::new(x, top + a, z),
                Vec3::new(x, top + b, z + 2.2),
                0.09,
            );
        }
    }
    s.block(OAK, [0., 0., 3., 22.], top - 0.1, top + 0.1);
}

/// The frames at both ends that hold the gates.
fn ends(s: &mut Site) {
    for (x, lo, hi) in [(-22.8, 2., 9.6), (23.2, 0.2, RISE + 8.4)] {
        for z in [-9.4, 0., 9.4] {
            lattice(s, Vec2::new(x, z), [1.6, 1.4], [lo, hi]);
        }
        s.block(IRON, [x, 0., 1.4, 20.4], hi - 0.5, hi);
        s.block(OAK, [x, 0., 2.4, 20.4], hi, hi + 0.2);
        for side in [-1., 1.] {
            let y = if x > 0. { RISE } else { 0. };
            // The gate of the bath that has come is up; the other is down.
            let here = (side > 0.) == (x > 0.);
            let foot = y + LEVEL + if here { 3.6 } else { -1. };
            s.block(IRON, [x, side * LANE, 0.4, 2. * WIDE], foot, foot + 2.6);
        }
        for side in [-1., 1.] {
            let (a, b) = (
                Vec3::new(x - 0.9, hi + 1.2, -10.),
                Vec3::new(x - 0.9, hi + 1.2, 10.),
            );
            let shift = Vec3::X * if side > 0. { 1.8 } else { 0. };
            s.beam(IRON, a + shift, b + shift, 0.05);
        }
    }
}

/// Two iron troughs carry the water from the hill to the baths.
fn aqueduct(s: &mut Site) {
    for side in [-1., 1.] {
        let z = side * LANE;
        s.block(IRON, [32., z, 16.6, 2. * WIDE], RISE - 1.4, RISE - 0.6);
        for k in [-1., 1.] {
            s.block(
                IRON,
                [32., z + k * WIDE, 16.6, 0.3],
                RISE - 1.4,
                RISE + LEVEL + 1.1,
            );
        }
        s.with_finish(Finish::Glass, |s| {
            s.block(
                WATER,
                [32., z, 16.6, 2. * WIDE - 0.3],
                RISE - 0.7,
                RISE + LEVEL,
            );
        });
        lattice(s, Vec2::new(33., z), [1.6, 5.], [0.2, RISE - 1.4]);
    }
}

/// The house where the river itself pumped the water for the presses, with a tower for its weight.
fn pump_house(s: &mut Site) {
    let (x, z) = (12.5, 18.4);
    s.with_finish(Finish::Brick, |s| {
        s.block(BRICK, [x, z, 16., 8.], 0., 7.2);
        s.block(BRICK, [x + 11., z, 6., 6.4], 0., 13.);
    });
    s.ridged(SLATE, [x, z, 16.8, 8.8], 7.2, 3.4);
    s.taper(SLATE, [x + 11., z, 7., 7.4], 13., 16.4, [0.4, 0.4]);
    s.block(STONE, [x, z, 16.3, 8.3], 6.6, 7.2);
    s.block(STONE, [x + 11., z, 6.3, 6.7], 12.4, 13.);
    for i in 0..5 {
        let u = x - 6.2 + 3.1 * i as f32;
        for side in [-1., 1.] {
            let out = Vec2::new(0., side);
            s.light(
                PANE,
                Vec3::new(u, 2., z + side * 4.02),
                out,
                [1.5, 3.6],
                true,
            );
        }
    }
    for y in [2., 7.6] {
        s.light(
            PANE,
            Vec3::new(x + 11., y, z + 3.22),
            Vec2::Y,
            [1.6, 3.6],
            true,
        );
    }
}

/// A barge of 300 tonnes, full of coal.
fn barge(s: &mut Site, p: Vec2, y: f32) {
    let line = [
        (-19., 0.),
        (-18., 1.6),
        (-15., 2.4),
        (15., 2.4),
        (18.4, 1.4),
        (19., 0.),
    ];
    let there = line.iter().map(|&(x, z)| p + Vec2::new(x, z));
    let back = line[1..5].iter().rev().map(|&(x, z)| p + Vec2::new(x, -z));
    let hull: Vec<_> = there.chain(back).collect();
    s.polygon(HULL, &hull, y - 0.3, y + 1.);
    s.taper(DARK, [p.x + 2.5, p.y, 23., 4.], y + 1., y + 1.9, [20., 1.2]);
    s.block([214, 206, 188], [p.x - 13., p.y, 4., 3.4], y + 1., y + 2.6);
    s.block([120, 58, 48], [p.x - 13., p.y, 4.4, 3.8], y + 2.6, y + 2.8);
}

/// A white boat for people on a day out.
fn launch(s: &mut Site, p: Vec2, y: f32) {
    let line = [(-9., 1.7), (6., 1.9), (10., 0.), (6., -1.9), (-9., -1.7)];
    let hull: Vec<_> = line.iter().map(|&(x, z)| p + Vec2::new(x, z)).collect();
    s.polygon([236, 236, 230], &hull, y - 0.2, y + 1.);
    s.block(PANE, [p.x - 1.6, p.y, 12., 3.], y + 1., y + 2.1);
    s.block(
        [236, 236, 230],
        [p.x - 1.6, p.y, 13., 3.6],
        y + 2.1,
        y + 2.35,
    );
}

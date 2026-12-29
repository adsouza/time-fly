//! Fort Sumter: five walls of brick on an island of granite in the mouth of Charleston's harbour,
//! and the black battery of concrete built in what the Civil War left. `+x` is east and `+z`
//! south.
use super::*;
use timefly_landmarks_kit::world::anatolia::arch;
use timefly_landmarks_kit::world::masonry::arabia::pane;

const BRICKS: Colour = [158, 98, 76];
const GRANITE: Colour = [150, 146, 138];
const SAND: Colour = [206, 190, 154];
const TURF: Colour = [116, 140, 82];
const SLATE: Colour = [92, 96, 104];
const IRON: Colour = [46, 46, 48];
const CARRIAGE: Colour = [112, 82, 56];
const CONCRETE: Colour = [62, 62, 64];
const PLANKS: Colour = [150, 128, 100];
const STRIPE: Colour = [178, 42, 52];
const CANTON: Colour = [44, 58, 110];
const LINEN: Colour = [236, 232, 222];

const BED: f32 = -4.;
/// The island's top and the parade ground.
const FLOOR: f32 = 2.2;
/// The second tier of guns, the platform for the third, and the top of the wall.
const SECOND: f32 = 7.1;
const THIRD: f32 = 12.;
const TOP: f32 = 13.9;
/// How deep the gun rooms go behind the outer wall.
const DEEP: f32 = 9.;

/// The outer corners, from the south end of the gorge round by the sea to its other end.
const CORNERS: [[f32; 2]; 5] = [
    [26., 58.5],
    [61.5, 7.],
    [32., -50.5],
    [-34., -54.],
    [-65.5, 3.],
];

/// The five sides, each with its middle, the way it looks and its length. The last is the gorge,
/// the side away from the sea.
fn sides() -> [(Vec2, Vec2, f32); 5] {
    let mid = CORNERS.iter().map(|&p| Vec2::from(p)).sum::<Vec2>() / 5.;
    [0, 1, 2, 3, 4].map(|i| {
        let [a, b] = [i, (i + 1) % 5].map(|k| Vec2::from(CORNERS[k]));
        let out = (b - a).normalize().perp();
        let out = if out.dot(a - mid) < 0. { -out } else { out };
        (0.5 * (a + b), out, a.distance(b))
    })
}

/// The corners moved `d` outward from the fort's middle.
fn outline(d: f32) -> [Vec2; 5] {
    CORNERS.map(|p| Vec2::from(p) + Vec2::from(p).normalize() * d)
}

pub(super) fn fort(s: &mut Site) {
    let phase = s.phase.unwrap_or("park");
    island(s, phase);
    let great = phase == "great";
    for (i, (mid, out, long)) in sides().into_iter().enumerate() {
        fronting(s, mid, out, |s| match (great, i) {
            (true, 4) => gorge(s, long),
            (true, _) => casemates(s, long),
            // The way in today is through the left flank.
            _ => stump(s, long, i, (phase == "park" && i == 3).then_some(0.)),
        });
    }
    if great {
        s.with_finish(Finish::Stone, |s| {
            s.block(GRANITE, [4., -14., 1.6, 1.6], FLOOR, FLOOR + 0.8);
        });
        mast(s, Vec2::new(4., -14.), FLOOR + 0.8, 26.);
        for i in 0..s.steps(9, 4, 0) {
            let p = Vec2::new(-12. + 3.4 * (i % 5) as f32, 6. + 3. * (i / 5) as f32);
            s.roundel(
                IRON,
                p.into(),
                &[(1.1, FLOOR), (0.7, FLOOR + 0.6), (0., FLOOR + 1.1)],
            );
        }
    } else {
        battery(s, phase == "park");
    }
}

/// The island: a mole of granite with loose blocks along its edge, later a spit of sand too.
fn island(s: &mut Site, phase: &str) {
    s.with_finish(Finish::Stone, |s| {
        s.polygon(GRANITE, &outline(9.), BED, 0.9);
        s.polygon(GRANITE, &outline(4.), 0.8, FLOOR);
        let n = s.steps(90, 46, 0);
        for i in 0..n {
            let t = 5. * i as f32 / n as f32;
            let [a, b] = [t as usize, (t as usize + 1) % 5].map(|k| outline(9.5)[k]);
            let p = a.lerp(b, t.fract());
            let r = 1. + 1.1 * spread(i * 13 + 1);
            s.boulder(
                GRANITE,
                p + p.normalize() * 1.5 * spread(i * 7),
                r,
                0.7 * r + 0.5,
            );
        }
    });
    if phase == "great" {
        // The wharf on the side toward the city.
        let (mid, out, _) = sides()[4];
        fronting(s, mid, out, |s| {
            s.block(GRANITE, [0., 26., 9., 46.], BED, 1.9);
            s.block(PLANKS, [0., 47., 26., 7.], 1.2, 1.9);
            s.block(CARRIAGE, [0., 6., 4.4, 9.], 1.8, FLOOR + 0.1);
        });
        return;
    }
    let spit = [
        [-60., 12.],
        [-94., -2.],
        [-117., 8.],
        [-138., 16.],
        [-145., 32.],
        [-128., 43.],
        [-123., 56.],
        [-133., 72.],
        [-124., 91.],
        [-102., 98.],
        [-62., 74.],
        [-44., 57.],
        [-10., 56.],
        [6., 66.],
        [20., 60.],
    ];
    s.polygon(SAND, &spit.map(Vec2::from), BED, 1.1);
    if phase == "park" {
        s.with_finish(Finish::Timber, |s| {
            // The ferry's pier, north of the fort.
            s.block(PLANKS, [-71., -78., 3.6, 86.], 1.7, 2.1);
            s.block(PLANKS, [-66.5, -123., 40., 6.4], 1.7, 2.1);
            for i in 0..s.steps(15, 8, 4) {
                let z = -37. - 84. * i as f32 / (s.steps(15, 8, 4) - 1) as f32;
                for side in [-1.5, 1.5] {
                    s.block(CARRIAGE, [-71. + side, z, 0.4, 0.4], BED, 3.);
                }
            }
        });
        s.block(GRANITE, [-67., -30., 12., 14.], BED, 2.1);
    }
}

/// A wall along `x` with a way through it, `[where, wide, crown]`.
fn holed(
    s: &mut Site,
    c: Colour,
    [z, long, deep]: [f32; 3],
    [lo, hi]: [f32; 2],
    way: Option<[f32; 3]>,
) {
    let Some([at, wide, crown]) = way else {
        brickwork(s, c, [0., z, long, deep], lo, hi);
        return;
    };
    let (left, right) = (-0.5 * long, 0.5 * long);
    for [a, b] in [[left, at - 0.5 * wide], [at + 0.5 * wide, right]] {
        brickwork(s, c, [0.5 * (a + b), z, b - a, deep], lo, hi);
    }
    if lo < FLOOR {
        brickwork(s, c, [at, z, wide, deep], lo, FLOOR);
    }
    brickwork(s, c, [at, z, wide, deep], crown, hi);
}

/// A gun on its carriage at `p`, aimed along `+z`.
fn gun(s: &mut Site, p: Vec3, long: f32) {
    let r = 0.1 * long;
    s.block(
        CARRIAGE,
        [p.x, p.z - 0.2 * long, 0.36 * long, 0.8 * long],
        p.y,
        p.y + 0.42 * long,
    );
    let muzzle = p + Vec3::new(0., 0.62 * long, 0.6 * long);
    let breech = p + Vec3::new(0., 0.56 * long, -0.5 * long);
    s.with_finish(Finish::PaintedSteel, |s| {
        s.rod(IRON, breech, breech.lerp(muzzle, 0.5), 1.35 * r);
        s.rod(IRON, breech, muzzle, r);
    });
}

/// A side with two tiers of gun rooms and a third row of guns on top.
fn casemates(s: &mut Site, long: f32) {
    let bays = (long / 7.2) as usize;
    let at = |i: usize| ((i as f32 + 0.5) / bays as f32 - 0.5) * (long - 14.);
    s.with_finish(Finish::Stone, |s| {
        brickwork(s, BRICKS, [0., -0.8, long, 1.6], 0.8, TOP);
        s.block(GRANITE, [0., -0.7, long + 0.2, 1.8], TOP - 0.3, TOP);
        brickwork(
            s,
            BRICKS,
            [0., -0.5 * DEEP, long - 9., DEEP - 1.6],
            FLOOR,
            THIRD,
        );
        if !s.near() {
            return;
        }
        for i in 0..bays {
            for y in [FLOOR, SECOND] {
                pane(
                    &mut s.0,
                    NIGHT,
                    Vec3::new(at(i), y + 1.4, 0.),
                    Vec2::Y,
                    [1.1, 1.],
                );
                let hole = arch(4.8, 4., false, s.steps(6, 3, 3));
                let foot = Vec3::new(at(i), y + 0.1, 0.8 - DEEP);
                s.relief(NIGHT, foot, Vec2::NEG_Y, &hole, 0.06);
            }
        }
    });
    if s.near() {
        for i in (0..bays).step_by(if s.full() { 1 } else { 2 }) {
            gun(s, Vec3::new(at(i), THIRD, -3.6), 3.4);
        }
    }
}

/// The gorge, with the officers' quarters inside it and the gate through both to the wharf.
fn gorge(s: &mut Site, long: f32) {
    let way = Some([0., 4., FLOOR + 4.4]);
    s.with_finish(Finish::Stone, |s| {
        holed(s, BRICKS, [-0.8, long, 1.6], [0.8, TOP], way);
        holed(s, BRICKS, [-6.6, long - 26., 10.], [FLOOR, TOP + 0.6], way);
        s.block(GRANITE, [0., 0.1, 5.4, 0.3], FLOOR + 4.4, FLOOR + 5.2);
        for side in [-1., 1.] {
            s.block(GRANITE, [side * 2.4, 0.1, 0.7, 0.3], FLOOR, FLOOR + 4.4);
        }
    });
    s.with_finish(Finish::Matte, |s| {
        masonry::rumelia::hip(&mut s.0, SLATE, [0., -6.6, long - 26., 10.], TOP + 0.6, 3.6);
    });
    if !s.near() {
        return;
    }
    let bays = 16;
    for i in 0..bays {
        let x = ((i as f32 + 0.5) / bays as f32 - 0.5) * (long - 27.);
        for (k, y) in [FLOOR + 1., FLOOR + 5.2, FLOOR + 9.2]
            .into_iter()
            .enumerate()
        {
            if k == 0 && x.abs() < 3.5 {
                continue;
            }
            let at = Vec3::new(x, y, -11.6);
            pane(&mut s.0, NIGHT, at, Vec2::NEG_Y, [1.2, 2.]);
            if k > 0 {
                pane(&mut s.0, NIGHT, Vec3::new(x, y, 0.), Vec2::Y, [0.7, 1.3]);
            }
        }
    }
    for k in [-0.3, 0.3] {
        brickwork(s, BRICKS, [k * long, -6.6, 1.6, 2.4], TOP + 1., TOP + 6.2);
    }
}

/// What the war left of a side: the lowest tier, cut level and patched.
fn stump(s: &mut Site, long: f32, seed: usize, way: Option<f32>) {
    let top = SECOND + 0.6;
    let way = way.map(|x| [x, 4., FLOOR + 3.6]);
    s.with_finish(Finish::Stone, |s| {
        holed(s, BRICKS, [-0.8, long, 1.6], [0.8, top - 0.6], way);
        let n = s.steps(12, 6, 3);
        for i in 0..n {
            let l = (long - 0.4) / n as f32;
            let x = (i as f32 + 0.5) * l - 0.5 * (long - 0.4);
            let up = 0.9 * spread(seed * 31 + i * 5);
            brickwork(s, BRICKS, [x, -0.8, l, 1.5], top - 0.7, top + up);
        }
        if seed == 4 {
            return;
        }
        holed(
            s,
            BRICKS,
            [-0.5 * DEEP, long - 9., DEEP - 1.6],
            [FLOOR, top - 0.7],
            way,
        );
        let bays = (long / 7.2) as usize;
        for i in 0..if s.near() { bays } else { 0 } {
            let x = ((i as f32 + 0.5) / bays as f32 - 0.5) * (long - 14.);
            if way.is_some_and(|[at, ..]| (x - at).abs() < 4.6) {
                continue;
            }
            pane(
                &mut s.0,
                NIGHT,
                Vec3::new(x, FLOOR + 1.4, 0.),
                Vec2::Y,
                [1.1, 1.],
            );
            let hole = arch(4.8, 3.9, false, s.steps(6, 3, 3));
            let foot = Vec3::new(x, FLOOR + 0.1, 0.8 - DEEP);
            s.relief(NIGHT, foot, Vec2::NEG_Y, &hole, 0.06);
        }
    });
}

/// Battery Huger, black concrete across the middle of the fort. Its two guns went in 1943, and
/// then the sand was dug out of the parade round it.
fn battery(s: &mut Site, dug: bool) {
    let block = [
        [-34., 24.],
        [-18., 34.],
        [0., 20.],
        [9., 1.],
        [20., -10.],
        [32., -29.],
        [16., -43.],
        [6., -32.],
        [-9., -11.],
        [-22., 8.],
    ];
    if !dug {
        s.polygon(TURF, &outline(-13.), FLOOR, SECOND);
    } else {
        s.polygon(TURF, &outline(-14.), FLOOR, FLOOR + 0.12);
    }
    let top = 10.8;
    s.with_finish(Finish::Stone, |s| {
        s.polygon(CONCRETE, &block.map(Vec2::from), FLOOR, top);
        for (x, z) in [(-13., 12.), (15., -22.)] {
            s.ring(CONCRETE, Vec2::new(x, z), [5.6, 6.6], top, top + 1.1);
        }
        s.block(CONCRETE, [1.5, -5., 6., 7.], top, top + 3.2);
    });
    for (x, z) in [(-13., 12.), (15., -22.)] {
        if !dug {
            // Aimed out to sea.
            fronting(s, Vec2::new(x, z), Vec2::new(0.92, 0.39), |s| {
                gun(s, Vec3::new(0., top, 0.), 7.6);
            });
        }
    }
    let at = Vec2::new(1.5, -5.);
    mast(s, at, top + 3.2, if dug { 19. } else { 12. });
    if dug {
        for i in 0..s.steps(11, 5, 0) {
            let p = Vec2::new(-30. + 2.6 * i as f32, -22. + 9. * (spread(i * 3) - 0.5));
            s.figure([STRIPE, CANTON, LINEN][i % 3], p, FLOOR + 0.1, 1.7);
        }
        // Old guns set out on the grass.
        for i in 0..s.steps(5, 3, 0) {
            let p = Vec3::new(-38. + 7. * i as f32, FLOOR + 0.1, -33.);
            gun(s, p, 3.2);
        }
    }
}

/// A flagstaff with the Stars and Stripes, flying to the east.
fn mast(s: &mut Site, p: Vec2, lo: f32, high: f32) {
    s.rod(LINEN, point(p, lo), point(p, lo + high), 0.16);
    s.m.collide(point(p, lo + 0.5 * high), Vec3::new(0.4, high, 0.4));
    let [wide, tall] = [6.4, 3.4];
    let foot = lo + high - tall - 0.2;
    let n = s.steps(13, 7, 3);
    for i in 0..n {
        let y = foot + tall * i as f32 / n as f32;
        let c = if i % 2 == 0 { STRIPE } else { LINEN };
        let at = [p.x + 0.2 + 0.5 * wide, p.y, wide, 0.05];
        s.block(c, at, y, y + tall / n as f32);
    }
    let blue = [p.x + 0.2 + 0.2 * wide, p.y, 0.4 * wide, 0.09];
    s.block(CANTON, blue, foot + 0.46 * tall, foot + tall);
}

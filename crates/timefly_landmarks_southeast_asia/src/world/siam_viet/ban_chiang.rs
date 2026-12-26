//! Ban Chiang: a village of rice farmers on a low mound, with graves under and beside its houses
//! full of red painted pots, and the same ground dug open thirty-five centuries later. `+x` east.
use super::*;

const HALF: Vec2 = Vec2::new(34., 28.);
const EARTH: Colour = [158, 118, 84];
const DUG: Colour = [138, 98, 70];
const POT: Colour = [186, 92, 62];
const CREAM: Colour = [222, 200, 164];
const BONE: Colour = [230, 222, 204];

pub(super) fn village(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let floor = match phase {
        "lost" => TURF,
        "now" => PATH,
        _ => EARTH,
    };
    s.ground(floor, HALF);
    match phase {
        "stone" | "bronze" => {
            houses(s, phase == "bronze");
            fires(s, phase == "bronze");
            s.grove(HALF, 9, |p| p.x.abs() > 29. || p.y.abs() > 23.);
        }
        "lost" => s.grove(HALF, 34, |_| true),
        _ => museum(s),
    }
}

/// Where the houses stand, and which way their ridges run.
const PLACES: [([f32; 2], bool); 7] = [
    ([-21., -15.], true),
    ([-3., -17.], true),
    ([17., -14.], false),
    ([-23., 6.], false),
    ([21., 9.], true),
    ([-9., 18.], true),
    ([11., 20.], false),
];

/// Houses on posts under steep thatch, with a ladder up to the door and jars in the shade below.
fn houses(s: &mut Site, grown: bool) {
    let n = if grown { 7 } else { 4 };
    for (i, &(at, turned)) in PLACES[..n].iter().enumerate() {
        let yaw = if turned { 0. } else { 0.5 * PI } + 0.2 * (spread(i) - 0.5);
        s.placed(Vec2::from(at), yaw, |s| {
            let (l, w, deck) = (8.4, 5.2, 2.5);
            for x in [-1., -0.33, 0.33, 1.] {
                for z in [-1., 0., 1.] {
                    let p = [x * 0.46 * l, z * 0.44 * w, 0.26, 0.26];
                    s.block(TIMBER, p, LOW, 5.);
                }
            }
            s.block(TIMBER, [0., 0., l, w], deck, deck + 0.18);
            let y = [deck + 0.18, 5.];
            let none = [0.; 2];
            s.room(
                THATCH,
                [0., 0., 0.8 * l, 0.9 * w],
                0.16,
                y,
                [none, [1.1, 1.9], none, none],
            );
            s.gabled(THATCH, [0., 0., l + 1.6, w + 1.8], [4.6, 8.4]);
            for z in [-0.3, 0.3] {
                let foot = Vec3::new(0.5 * l + 1.5, LOW, z);
                s.beam(TIMBER, foot, Vec3::new(0.5 * l - 0.1, deck + 0.2, z), 0.06);
            }
            if s.near() {
                for k in 0..4 {
                    let y = LOW + 0.45 * (k as f32 + 0.6);
                    let x = 0.5 * l + 1.4 - 0.36 * (k as f32 + 0.6);
                    s.beam(TIMBER, Vec3::new(x, y, -0.36), Vec3::new(x, y, 0.36), 0.045);
                }
                for (k, x) in [-2.6, -1.2, 1.4].into_iter().enumerate() {
                    pot(s, Vec2::new(x, 0.8 - 0.7 * k as f32), LOW, 0.7, grown);
                }
            }
        });
    }
}

/// A round pot; the late ones are cream with red whorls.
fn pot(s: &mut Site, p: Vec2, lo: f32, h: f32, painted: bool) {
    let line = [
        (0.2 * h, lo),
        (0.5 * h, lo + 0.4 * h),
        (0.44 * h, lo + 0.62 * h),
        (0.22 * h, lo + 0.78 * h),
        (0.36 * h, lo + h),
    ];
    let c = if painted { CREAM } else { DUG };
    s.post(c, p, &line, s.steps(12, 8, 5));
    if painted && s.near() {
        let band = [(0.51 * h, lo + 0.36 * h), (0.51 * h, lo + 0.46 * h)];
        s.post(POT, p, &band, s.steps(12, 8, 5));
    }
}

/// The open ground between the houses: a pottery fire, a grave, and later a bronze caster's hearth.
fn fires(s: &mut Site, bronze: bool) {
    let p = Vec2::new(3., 1.);
    for i in 0..s.steps(14, 9, 6) {
        let way = radial(i, s.steps(14, 9, 6));
        let a = point(p + way * 1.8, LOW);
        s.beam(TIMBER, a, a + point(way * -0.9, 0.9), 0.08);
    }
    for i in 0..6 {
        pot(s, p + radial(i, 6) * 0.8, LOW + 0.1, 0.7, bronze);
    }
    // An open grave, with the dead person's pots at the feet.
    let g = Vec2::new(-9., 3.);
    trench(s, [g.x, g.y, 3.2, 1.6], 0.5);
    skeleton(s, g, LOW + 0.02, bronze);
    if bronze {
        let q = Vec2::new(10., 4.);
        s.post(DUG, q, &[(0.8, LOW), (0.6, LOW + 0.5), (0.4, LOW + 0.5)], 9);
        s.post([232, 132, 48], q, &[(0.36, LOW + 0.45), (0., LOW + 1.1)], 6);
        for z in [-1., 1.] {
            s.block(DUG, [q.x + 1.4, q.y + z, 0.6, 0.4], LOW, LOW + 0.4);
        }
        // A buffalo's pen.
        for i in 0..s.steps(16, 12, 8) {
            let n = s.steps(16, 12, 8);
            let p = Vec2::new(-1., -5.) + radial(i, n) * 3.2;
            s.block(TIMBER, [p.x, p.y, 0.16, 0.16], LOW, LOW + 1.3);
        }
    }
}

/// A low rim of thrown-up earth round a grave.
fn trench(s: &mut Site, at: [f32; 4], rim: f32) {
    s.room(DUG, at, 0.35, [LOW, LOW + rim], [[0.; 2]; 4]);
}

fn skeleton(s: &mut Site, p: Vec2, lo: f32, painted: bool) {
    let y = lo + 0.1;
    let at = |x: f32, z: f32| Vec3::new(p.x + x, y, p.y + z);
    if s.near() {
        s.beam(BONE, at(-0.6, 0.), at(0.1, 0.), 0.09);
        for z in [-0.1, 0.1] {
            s.beam(BONE, at(0.1, z), at(0.9, z), 0.04);
            s.beam(BONE, at(-0.5, 2.2 * z), at(0.1, 2.6 * z), 0.035);
        }
        s.post(
            BONE,
            p - Vec2::X * 0.78,
            &[(0.11, y - 0.05), (0.12, y + 0.08), (0., y + 0.18)],
            6,
        );
    }
    for z in [-0.4, 0.35] {
        pot(s, p + Vec2::new(1.1, z), lo, 0.5, painted);
    }
}

/// The dig at Wat Pho Si Nai under its open roof: a deep square of earth with the graves left as
/// they were found, and a rail for the visitors.
fn museum(s: &mut Site) {
    let (l, w) = (30., 18.);
    s.block(LIME, [0., 0., l + 5., w + 5.], LOW, 1.);
    let bank = 2.7;
    s.block(EARTH, [0., 0., l - 1., w - 1.], 1., 1.1);
    // The ground stands higher here than the floor of the dig.
    s.room(DUG, [0., 0., l, w], 1., [1., bank], [[0.; 2]; 4]);
    s.room(
        LIME,
        [0., 0., l + 5., w + 5.],
        2.4,
        [1., bank + 0.1],
        [[0.; 2]; 4],
    );
    for (i, x) in [-10., -5., 0., 5., 10.].into_iter().enumerate() {
        for (k, z) in [-5., 0., 5.].into_iter().enumerate() {
            let p = Vec2::new(x + 0.8 * spread(i + k * 5), z);
            s.block(
                EARTH,
                [p.x, p.y, 3.2, 1.7],
                1.,
                1.2 + 0.4 * spread(i * 3 + k),
            );
            skeleton(s, p, 1.25 + 0.4 * spread(i * 3 + k), true);
        }
    }
    for x in [-1., -0.34, 0.34, 1.] {
        for z in [-1., 1.] {
            let p = [x * (0.5 * l + 1.6), z * (0.5 * w + 1.6), 0.45, 0.45];
            s.block(LIME, p, bank, 7.);
        }
    }
    s.gabled(TILE, [0., 0., l + 9., w + 8.], [6.8, 11.4]);
    for side in [-1., 1.] {
        for y in [bank + 0.6, bank + 1.1] {
            let z = side * (0.5 * w + 0.2);
            s.beam(
                TIMBER,
                Vec3::new(-0.5 * l, y, z),
                Vec3::new(0.5 * l, y, z),
                0.05,
            );
            let x = side * (0.5 * l + 0.2);
            s.beam(
                TIMBER,
                Vec3::new(x, y, -0.5 * w),
                Vec3::new(x, y, 0.5 * w),
                0.05,
            );
        }
    }
    // Steps up to the walk, and a great painted pot by them, as at every gate in the village.
    for i in 0..4 {
        let y = 1. + 0.45 * (i as f32 + 1.);
        s.block(LIME, [0.5 * l + 5.2 - 0.7 * i as f32, 0., 1., 4.], LOW, y);
    }
    for z in [-3.6, 3.6] {
        pot(s, Vec2::new(0.5 * l + 6., z), LOW, 2.2, true);
    }
    s.grove(HALF, 12, |p| p.x.abs() > 24. || p.y.abs() > 18.);
}

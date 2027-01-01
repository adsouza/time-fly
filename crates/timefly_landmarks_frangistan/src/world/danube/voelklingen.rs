//! The Völklingen Ironworks: six blast furnaces in a row on one long platform, with the stoves that heated
//! their wind. `+x` runs along the row to the north-east.
use super::*;

const IRON: Colour = [132, 88, 66];
const DARK_IRON: Colour = [84, 70, 64];
const BRICK: Colour = [142, 92, 74];
const DUST: Colour = [126, 114, 104];
/// The charging platform is just this high, which stopped the furnaces from growing.
const PLATFORM: f32 = 27.;

pub(super) fn works(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let furnaces = bays(192., 6);
    if phase == "first" {
        s.block(DUST, [-60., 0., 110., 56.], 0., LOW);
        for x in furnaces.take(2) {
            old_furnace(s, x);
        }
        shed(s, [-60., 32., 60., 15.], 8.);
        chimney(s, Vec2::new(-20., 26.), 38., true);
        return;
    }
    s.block(DUST, [0., 0., 222., 66.], 0., LOW);
    let hot = phase == "six";
    platform(s);
    for (i, x) in furnaces.enumerate() {
        furnace(s, x);
        for k in 0..3 {
            stove(
                s,
                Vec2::new(x - 9. + 9. * k as f32, 25.),
                36. + (i % 2) as f32 * 3.,
            );
        }
        if hot && i % 2 == 0 {
            smoke(s, [116, 108, 104], Vec3::new(x, 47., 0.), 26.);
        }
    }
    mains(s);
    coke_lift(s);
    for (x, h) in [(-100., 62.), (-32., 58.), (36., 64.), (102., 56.)] {
        chimney(s, Vec2::new(x, 35.5), h, hot);
    }
    shed(s, [-8., -29., 168., 12.], 11.);
}

fn old_furnace(s: &mut Site, x: f32) {
    let p = Vec2::new(x, 0.);
    let n = s.steps(16, 12, 8);
    s.with_finish(Finish::Stone, |s| {
        s.block(BRICK, [x, 0., 14., 14.], 0., 6.);
        s.post(BRICK, p, &[(5.4, 6.), (4.2, 17.)], n);
    });
    for y in [8., 11., 14.] {
        s.post(
            DARK_IRON,
            p,
            &[(5.3 - 0.1 * (y - 6.), y), (5.3 - 0.1 * (y - 6.), y + 0.3)],
            n,
        );
    }
    s.block(DARK_IRON, [x, 0., 12., 12.], 17., 17.5);
    s.post(DARK_IRON, p, &[(1.8, 17.5), (1.8, 21.)], n);
    smoke(s, [96, 90, 88], Vec3::new(x, 21., 0.), 20.);
    for z in [-7.05_f32, 7.05] {
        let out = Vec2::new(0., z.signum());
        s.light([224, 122, 52], Vec3::new(x, LOW, z), out, [3., 3.4], false);
    }
    s.block(OAK, [x - 9.5, 0., 5., 6.], 0., 17.4);
}

/// Bars in an X between posts, along `x`.
fn trestle(s: &mut Site, [x0, x1, z]: [f32; 3], [lo, hi]: [f32; 2], n: usize) {
    let step = (x1 - x0) / n as f32;
    for i in 0..=n {
        let x = x0 + step * i as f32;
        s.block(IRON, [x, z, 0.6, 0.6], lo, hi);
        if i < n && s.near() {
            for [a, b] in [[lo, hi], [hi, lo]] {
                s.beam(IRON, Vec3::new(x, a, z), Vec3::new(x + step, b, z), 0.14);
            }
        }
    }
}

fn platform(s: &mut Site) {
    s.block(IRON, [0., -2., 212., 20.], PLATFORM - 1.4, PLATFORM);
    for z in [-11.6, 7.6] {
        trestle(s, [-104., 104., z], [0., PLATFORM - 1.4], 24);
        s.block(
            DARK_IRON,
            [0., z, 212., 0.16],
            PLATFORM + 1.,
            PLATFORM + 1.2,
        );
        for x in bays(212., if s.near() { 70 } else { 0 }) {
            s.block(DARK_IRON, [x, z, 0.12, 0.12], PLATFORM, PLATFORM + 1.1);
        }
    }
    // The hanging railway that fed them, with its buckets.
    s.block(
        DARK_IRON,
        [0., -9., 212., 0.4],
        PLATFORM + 5.,
        PLATFORM + 5.6,
    );
    for x in bays(204., s.steps(30, 18, 0)) {
        s.block(DARK_IRON, [x, -9., 0.2, 0.2], PLATFORM + 2.6, PLATFORM + 5.);
        s.taper(
            IRON,
            [x, -9., 1.6, 1.2],
            PLATFORM + 1.4,
            PLATFORM + 2.7,
            [2., 1.6],
        );
    }
}

fn furnace(s: &mut Site, x: f32) {
    let p = Vec2::new(x, 0.);
    let n = s.steps(18, 12, 8);
    let body = [
        (5., 3.),
        (5., 8.),
        (5.6, 10.),
        (5.6, 13.),
        (3.8, 25.),
        (3., 28.5),
        (1.6, 31.),
    ];
    s.post(BRICK, p, &[(7.4, 0.), (7., 3.)], n);
    s.post(IRON, p, &body, n);
    s.post(DARK_IRON, p, &[(6.5, 10.4), (6.5, 11.8)], n);
    for i in 0..6 {
        let v = Vec2::from_angle(TAU * i as f32 / 6.);
        s.block(
            DARK_IRON,
            [p.x + 6.2 * v.x, p.y + 6.2 * v.y, 0.8, 0.8],
            0.,
            10.6,
        );
    }
    // The head: two bent pipes that take the gas down again.
    s.block(DARK_IRON, [x, 0., 8., 8.], 33., 33.5);
    trestle(s, [x - 4., x + 4., -4.], [PLATFORM, 44.], 1);
    trestle(s, [x - 4., x + 4., 4.], [PLATFORM, 44.], 1);
    s.block(DARK_IRON, [x, 0., 9., 9.], 44., 44.6);
    for side in [-1., 1.] {
        let a = Vec3::new(x + side * 1.6, 30., 1.);
        let b = Vec3::new(x + side * 2.6, 40., 2.);
        s.rod(IRON, a, b, 0.9);
        s.rod(IRON, b, Vec3::new(x, 42.6, 5.), 0.9);
    }
    s.rod(
        IRON,
        Vec3::new(x, 42.6, 5.),
        Vec3::new(x + 3., 17., 15.),
        1.3,
    );
    let q = Vec2::new(x + 3., 15.4);
    s.post(IRON, q, &[(0.8, 6.), (3., 9.), (3., 16.), (1.2, 19.)], n);
    // The casting floor, with the iron still red.
    s.block(BRICK, [x, -15.5, 20., 9.], 0., 4.);
    s.block([228, 128, 56], [x, -15.5, 1., 8.6], 3.9, 4.08);
}

fn stove(s: &mut Site, p: Vec2, top: f32) {
    let n = s.steps(16, 12, 8);
    let line = [
        (3.5, 0.),
        (3.5, top - 3.),
        (2.9, top - 1.),
        (1.4, top),
        (0., top + 0.3),
    ];
    s.post(IRON, p, &line, n);
    for k in 1..s.steps(5, 3, 0) {
        let y = (top - 3.) * k as f32 / 5.;
        s.post(DARK_IRON, p, &[(3.6, y), (3.6, y + 0.3)], n);
    }
    s.post(DARK_IRON, p, &[(0.5, top), (0.5, top + 2.)], 6);
}

/// The thick pipes for wind and gas along the whole row.
fn mains(s: &mut Site) {
    for (y, z, r) in [(9., 19.4, 1.3), (14., 19.8, 1.), (31., 19.6, 1.5)] {
        s.rod(IRON, Vec3::new(-104., y, z), Vec3::new(106., y, z), r);
    }
    for x in bays(208., 13) {
        s.block(DARK_IRON, [x, 19.6, 0.7, 0.7], 0., 29.6);
    }
    s.rod(
        IRON,
        Vec3::new(106., 31., 19.6),
        Vec3::new(106., 6., 19.6),
        1.5,
    );
}

/// The slope that carries the coke up from its ovens to the platform.
fn coke_lift(s: &mut Site) {
    let x = -78.;
    let [a, b] = [Vec3::new(x, 1.4, -92.), Vec3::new(x, PLATFORM - 1., -11.)];
    s.m.collide(0.5 * (a + b), Vec3::new(5., 4., 60.));
    for u in [-2.6, 2.6] {
        for lift in [0., 4.] {
            s.beam(
                IRON,
                a + Vec3::new(u, lift, 0.),
                b + Vec3::new(u, lift, 0.),
                0.3,
            );
        }
        let n = 13;
        for i in 0..n {
            let [p, q] = [i, i + 1].map(|i| a.lerp(b, i as f32 / n as f32) + Vec3::X * u);
            s.beam(IRON, p, p + Vec3::Y * 4., 0.16);
            if s.near() {
                s.beam(IRON, p + Vec3::Y * 4., q, 0.13);
            }
            if i % 3 == 1 {
                s.block(IRON, [p.x, p.z, 0.7, 0.7], 0., p.y);
            }
        }
    }
    for i in 0..s.steps(26, 14, 7) {
        let n = s.steps(26, 14, 7) as f32;
        let p = a.lerp(b, (i as f32 + 0.5) / n);
        s.block(
            DARK_IRON,
            [x, p.z, 5., 81. / n + 0.05],
            p.y - 0.5,
            p.y + 0.1,
        );
    }
    s.block(BRICK, [x, -94., 12., 12.], 0., 9.);
    s.gable(DARK_IRON, [x, -94., 12.6, 12.6], 9., 3.);
}

fn chimney(s: &mut Site, p: Vec2, top: f32, hot: bool) {
    let n = s.steps(14, 10, 8);
    s.post(
        BRICK,
        p,
        &[(2.9, 0.), (1.7, top - 1.), (2., top - 0.8), (2., top)],
        n,
    );
    for y in [0.35, 0.65] {
        let r = 2.9 - 1.2 * y + 0.06;
        s.post(DARK_IRON, p, &[(r, y * top), (r, y * top + 0.4)], n);
    }
    if hot {
        smoke(s, [104, 98, 96], point(p, top), 24.);
    }
}

fn shed(s: &mut Site, [x, z, l, w]: [f32; 4], h: f32) {
    s.with_finish(Finish::Stone, |s| {
        s.block(BRICK, [x, z, l, w], 0., h);
        s.gable(BRICK, [x, z, l, w], h, 3.4);
    });
    s.ridged(DARK_IRON, [x, z, l + 0.6, w + 1.], h, 3.9);
    for side in [-1., 1.] {
        let ends = [-0.5, 0.5].map(|u| Vec2::new(x + u * l, z + side * (0.5 * w + 0.03)));
        for i in 0..s.steps((l / 6.) as usize, (l / 9.) as usize, 0) {
            let p = ends[0].lerp(
                ends[1],
                (i as f32 + 0.5) / (l / if s.full() { 6. } else { 9. }).floor(),
            );
            s.light(
                PANE,
                point(p, 2.),
                Vec2::new(0., side),
                [2.6, 0.55 * h],
                false,
            );
        }
    }
}

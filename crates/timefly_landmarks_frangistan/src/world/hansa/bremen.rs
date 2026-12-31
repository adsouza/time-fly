//! The town hall of Bremen, a plain brick hall of 1410 that got a new face two hundred years later, and
//! the stone giant Roland who minds the market's freedom before it. `+z` is the market.
use super::*;

const LONG: f32 = 41.5;
const DEEP: f32 = 15.8;
const FRONT: f32 = 0.5 * DEEP;
const EAVES: f32 = 13.6;
const PALE: Colour = [214, 200, 168];
const ROLAND: Vec2 = Vec2::new(-9., 24.6);

pub(super) fn hall(s: &mut Site) {
    s.placed(Vec2::new(0., -9.), 0., whole);
}

fn whole(s: &mut Site) {
    let old = s.phase == Some("gothic");
    s.block(COBBLES, [0., 9., 52., 38.], 0., LOW);
    s.with_finish(Finish::Plaster, |s| {
        s.block(BRICK, [0., 0., LONG, DEEP], 0., EAVES);
        s.block(PALE, [0., 0., LONG + 0.7, DEEP + 0.7], EAVES - 0.5, EAVES);
        arcade(s, old);
        if old {
            gothic(s);
        } else {
            renaissance(s);
        }
        ends(s, old);
    });
    let roof = if old { LEAD } else { COPPER };
    let y = if old { EAVES - 0.4 } else { EAVES };
    let w = if old { 2.4 } else { -1. };
    s.taper(
        roof,
        [0., 0., LONG - w, DEEP - w],
        y,
        26.4,
        [LONG - 13., 0.3],
    );
    roland(s, old);
}

/// The open walk along the market: eleven arches on round columns, and a rail over them.
fn arcade(s: &mut Site, old: bool) {
    let n = 11;
    let bay = LONG / n as f32;
    let z = FRONT + 3.;
    for x in bays(LONG, n) {
        if s.near() {
            s.bay(
                PALE,
                Vec2::new(x, z),
                2.7,
                [bay - 0.7, 4.7, 5.4],
                [0.7, 0.7],
                false,
            );
            s.post(
                PALE,
                Vec2::new(x + 0.5 * bay, z),
                &[(0.42, LOW), (0.34, LOW + 0.4), (0.3, 2.5), (0.46, 2.8)],
                s.steps(9, 6, 4),
            );
        }
        let at = Vec3::new(x, LOW, FRONT);
        s.light(PANE, at + Vec3::Y * 0.8, Vec2::Y, [1.7, 3.], old);
    }
    if !s.near() {
        s.block(PALE, [0., z, LONG, 0.7], 3.4, 5.4);
    }
    s.block(PALE, [0., FRONT + 1.6, LONG + 0.4, 3.8], 5.4, 5.9);
    let rail = [
        Vec2::new(-0.5 * LONG, z + 0.1),
        Vec2::new(0.5 * LONG, z + 0.1),
    ];
    if old {
        s.merlons(BRICK, rail, 5.9, 0.9, [0.9, 1.1, 0.4]);
    } else {
        s.strip(PALE, rail, [5.9, 6.9], 0.3);
    }
}

fn gothic(s: &mut Site) {
    for x in bays(LONG - 2., 10) {
        let at = Vec3::new(x, 7., FRONT);
        s.light(PALE, at - Vec3::Y * 0.2, Vec2::Y, [2.4, 5.4], true);
        s.light(PANE, at + Vec3::Z * 0.06, Vec2::Y, [1.8, 4.8], true);
    }
    for x in bays(LONG, 9) {
        statue(s, Vec3::new(x, 7.6, FRONT + 0.3), 2.2, 0);
    }
    let [a, b] = [0.5 * LONG, FRONT];
    for [p, q] in [
        [Vec2::new(-a, b), Vec2::new(a, b)],
        [Vec2::new(-a, -b), Vec2::new(a, -b)],
        [Vec2::new(-a, -b), Vec2::new(-a, b)],
        [Vec2::new(a, -b), Vec2::new(a, b)],
    ] {
        s.merlons(BRICK, [p, q], EAVES, 1., [1., 1.3, 0.5]);
    }
    // The stairs up to the walk behind the teeth ran in four small towers.
    for x in [-a, a] {
        for z in [-b, b] {
            let p = Vec2::new(x, z);
            s.post(BRICK, p, &[(1.5, 5.9), (1.5, 17.)], 8);
            s.steep(LEAD, p, [1.8, 17., 21.6], 8);
        }
    }
}

/// A person of stone in a niche: a robe, a head and a hat.
fn statue(s: &mut Site, at: Vec3, h: f32, i: usize) {
    if !s.near() {
        return;
    }
    let p = Vec2::new(at.x, at.z);
    let c = [[196, 178, 142], [180, 164, 132]][i % 2];
    s.post(
        c,
        p,
        &[
            (0.18 * h, at.y),
            (0.13 * h, at.y + 0.5 * h),
            (0.16 * h, at.y + 0.76 * h),
            (0.05 * h, at.y + 0.84 * h),
            (0.09 * h, at.y + 0.92 * h),
            (0., at.y + h),
        ],
        s.steps(7, 5, 3),
    );
    s.block(PALE, [p.x, p.y, 0.4 * h, 0.4 * h], at.y - 0.3, at.y);
    s.steep(PALE, p, [0.22 * h, at.y + 1.12 * h, at.y + 1.5 * h], 4);
}

/// The front of 1612: tall square windows, a bay that is nearly all glass, and three gables in curls.
fn renaissance(s: &mut Site) {
    let wall = FRONT + 0.02;
    for (i, x) in bays(LONG - 2., 10).enumerate() {
        if !(4..6).contains(&i) {
            cross_window(s, Vec3::new(x, 7., wall), [2.5, 5.2]);
        }
    }
    for (i, x) in bays(LONG - 2. + 3.95, 11).enumerate() {
        if !(5..6).contains(&i) {
            statue(s, Vec3::new(x, 8., FRONT + 0.3), 2.2, i);
        }
    }
    // The middle bay stands on the arcade.
    let z = FRONT + 1.6;
    s.block(PALE, [0., z, 11.6, 3.4], 5.9, 14.2);
    for (y, h) in [(6.7, 2.7), (10.2, 3.)] {
        for x in bays(11., 4) {
            cross_window(s, Vec3::new(x, y, z + 1.72), [2.3, h]);
        }
    }
    for x in [-5.4, -2.75, 0., 2.75, 5.4] {
        let p = Vec2::new(x, z + 1.9);
        s.post(SAND, p, &[(0.2, 5.9), (0.2, 14.)], s.steps(7, 5, 4));
    }
    for (y, c) in [(9.7, SAND), (14.2, PALE)] {
        s.block(c, [0., z, 12.4, 4.], y, y + 0.4);
    }
    curly(s, 0., [5.6, 14.6, 13.2]);
    for x in [-14.2, 14.2] {
        curly(s, x, [2.9, EAVES, 7.2]);
    }
}

fn cross_window(s: &mut Site, at: Vec3, [w, h]: [f32; 2]) {
    s.square_pane(PANE, at, Vec2::Y, [w, h]);
    if s.full() {
        let [x, y, z] = at.to_array();
        s.block(PLASTER, [x, z + 0.06, 0.14, 0.12], y, y + h);
        s.block(
            PLASTER,
            [x, z + 0.06, w, 0.12],
            y + 0.6 * h,
            y + 0.6 * h + 0.14,
        );
        s.taper(
            SAND,
            [x, z + 0.1, w + 0.4, 0.3],
            y + h,
            y + h + 0.6,
            [0.2, 0.3],
        );
    }
}

/// A gable at `x` on the market side in four storeys, each with a scroll at its sides and a small
/// obelisk: `[half, lo, high]`.
fn curly(s: &mut Site, x: f32, [half, lo, high]: [f32; 3]) {
    let z = FRONT - 0.2;
    let n = 4;
    let step = high / (n as f32 + 0.6);
    for i in 0..n {
        let w = half * (1. - 0.23 * i as f32);
        let y = lo + step * i as f32;
        s.block(BRICK, [x, z, 2. * w, 0.9], y, y + step - 0.3);
        s.block(PALE, [x, z, 2. * w + 0.5, 1.3], y + step - 0.3, y + step);
        if !s.near() {
            continue;
        }
        for side in [-1., 1.] {
            let p = Vec2::new(x + side * (w + 0.1), z);
            s.steep(PALE, p, [0.3, y + step, y + 1.7 * step], 4);
            let curl = Vec3::new(x + side * w, y + 0.3 * step, z + 0.55);
            s.medal(PALE, curl, Vec2::Y, 0.28 * step);
        }
        let k = ((w / 1.3) as usize).max(1);
        for u in bays(1.7 * w, k) {
            let at = Vec3::new(x + u, y + 0.24 * step, z + 0.47);
            s.square_pane(PANE, at, Vec2::Y, [0.55 * w / k as f32 + 0.4, 0.46 * step]);
        }
    }
    let top = lo + step * n as f32;
    s.taper(PALE, [x, z, 0.8 * half, 0.8], top, lo + high, [0.1, 0.4]);
    // The gable's own roof runs back into the big one.
    s.taper(
        COPPER,
        [x, 0.5 * z, 1.7 * half, z],
        lo,
        lo + 0.72 * high,
        [0.2, z],
    );
}

fn ends(s: &mut Site, old: bool) {
    for side in [-1., 1.] {
        let out = Vec2::new(side, 0.);
        for z in [-4.6, 0., 4.6] {
            let at = Vec3::new(side * 0.5 * LONG, 7., z);
            if old {
                s.light(PANE, at, out, [1.9, 4.8], true);
            } else {
                s.square_pane(PANE, at, out, [2.2, 4.8]);
            }
        }
        let door = Vec3::new(side * 0.5 * LONG, LOW, 0.);
        s.light(PALE, door, out, [3.2, 4.6], true);
        s.light(OAK, door + point(out * 0.06, 0.), out, [2.2, 3.9], true);
    }
    for x in bays(LONG - 2., 9) {
        let at = Vec3::new(x, 7.2, -FRONT);
        s.light(PANE, at, Vec2::NEG_Y, [1.6, 4.4], true);
    }
}

/// Roland, five and a half metres of knight. He looks along `+x`, at the cathedral.
fn roland(s: &mut Site, old: bool) {
    let p = ROLAND;
    let steel = if old {
        [176, 180, 186]
    } else {
        [172, 168, 158]
    };
    let coat = if old { [166, 60, 52] } else { [186, 172, 142] };
    let at = |x: f32, y: f32, z: f32| Vec3::new(p.x + x, y, p.y + z);
    s.block(SAND, [p.x, p.y, 3.2, 3.2], 0., 1.2);
    s.block(SAND, [p.x - 0.8, p.y, 0.9, 1.1], 1.2, 9.);
    s.steep(SAND, p + Vec2::new(-0.2, 0.), [1.1, 8.2, 10.8], 4);
    for z in [-0.36, 0.36] {
        s.beam(steel, at(0.2, 1.2, z), at(0.2, 3.6, z), 0.3);
        s.beam(steel, at(0.1, 1.35, z), at(0.75, 1.3, z), 0.18);
    }
    s.post(
        coat,
        p + Vec2::X * 0.2,
        &[(0.74, 3.4), (0.6, 4.2), (0.78, 5.2), (0.3, 5.7)],
        s.steps(9, 7, 5),
    );
    s.post(
        [222, 184, 150],
        p + Vec2::X * 0.25,
        &[(0.24, 5.6), (0.38, 6.), (0.36, 6.4), (0., 6.7)],
        s.steps(9, 7, 5),
    );
    s.post(
        [150, 112, 66],
        p + Vec2::X * 0.12,
        &[(0.46, 5.8), (0.48, 6.3), (0., 6.86)],
        s.steps(9, 7, 5),
    );
    s.beam(steel, at(0.3, 5.2, 0.8), at(0.9, 4., 0.9), 0.2);
    // The sword, straight up in his right hand, and the emperor's eagle on his shield.
    s.beam(steel, at(1., 3.6, 0.9), at(1., 6.9, 0.9), 0.08);
    s.beam(GOLD, at(1., 4.2, 0.55), at(1., 4.2, 1.25), 0.08);
    s.block([206, 172, 84], [p.x + 0.95, p.y - 0.75, 0.16, 1.], 3.7, 5.1);
    if s.near() {
        s.medal(DARK, at(1.05, 4.45, -0.75), Vec2::X, 0.34);
    }
}

//! St James's Cathedral in Šibenik, all stone from the floor to the roof: long slabs bent over the nave like
//! the lid of a chest, so that the front has three round tops because the church has. `+x` is the choir end.
use super::*;

const HALF: f32 = 8.8;
const NAVE: f32 = 3.9;
const AISLE: f32 = 11.6;
const HIGH: f32 = 18.4;
const WHITE: Colour = [230, 226, 214];
const LID: Colour = [206, 202, 190];

pub(super) fn cathedral(s: &mut Site) {
    let begun = s.phase == Some("begun");
    s.block(FLAGS, [0., 0., 62., 42.], 0., 0.62);
    if begun {
        rising(s);
        return;
    }
    s.with_finish(Finish::Stone, |s| {
        s.block(WHITE, [-3., 0., 33., 2. * HALF], 0., AISLE);
        s.block(WHITE, [-3., 0., 33., 2. * NAVE], AISLE - 0.1, HIGH);
        // The crossing arms, as high as the nave.
        s.block(WHITE, [9., 0., 9., 2. * HALF + 0.8], 0., HIGH);
    });
    let pi = std::f32::consts::PI;
    barrel(
        s,
        LID,
        [-19.4, 13.6],
        [0., HIGH],
        [NAVE + 0.3, 4.2],
        [0., pi],
    );
    for side in [-1., 1.] {
        let turn = if side > 0. {
            [0., 0.5 * pi]
        } else {
            [0.5 * pi, pi]
        };
        let mid = [side * NAVE, AISLE];
        barrel(s, LID, [-19.4, 4.5], mid, [HALF - NAVE + 0.3, 5.4], turn);
        s.placed(Vec2::new(9., 0.), 0.5 * side * pi, |s| {
            barrel(s, LID, [0., HALF + 0.6], [0., HIGH], [4.7, 4.2], [0., pi]);
            lobe(s, Vec2::new(HALF + 0.42, 0.), Vec2::X, [4.5, HIGH, 4.4]);
        });
        let v = Vec2::new(0., side);
        for x in bays(22., 5) {
            s.light(
                PANE,
                Vec3::new(x - 8.4, 4.2, side * HALF),
                v,
                [1.2, 4.6],
                true,
            );
            s.block(WHITE, [x - 6.2, side * (HALF + 0.3), 0.9, 0.8], 0., AISLE);
            s.light(
                PANE,
                Vec3::new(x - 8.4, HIGH - 1.9, side * (NAVE + 0.02)),
                v,
                [0.8, 1.5],
                false,
            );
        }
        s.block(LID, [-3., side * HALF, 33., 0.7], AISLE - 0.5, AISLE);
    }
    front(s);
    choir(s);
    dome(s);
    // The Lions' Door on the north side, with Adam and Eve over the lions.
    let z = -HALF - 0.06;
    s.block(WHITE, [-6., z - 0.7, 5., 1.5], 0., 0.9);
    s.light(DARK, Vec3::new(-6., 0.9, z), Vec2::NEG_Y, [2., 3.8], false);
    for u in [-1.9, 1.9] {
        s.block(LID, [-6. + u, z - 0.9, 0.7, 1.4], 0.9, 1.9);
        s.block(WHITE, [-6. + u, z - 0.7, 0.4, 0.4], 1.9, 4.6);
        s.figure(WHITE, Vec2::new(-6. + u, z - 0.7), 4.6, 1.5);
    }
}

/// A half-round top on a wall: `[half, lo, rise]`.
fn lobe(s: &mut Site, p: Vec2, out: Vec2, [half, lo, rise]: [f32; 3]) {
    let n = s.steps(12, 8, 5);
    let line: Vec<_> = arc([0., std::f32::consts::PI], n)
        .map(|v| Vec2::new(half * v.x, rise * v.y))
        .collect();
    standing(s, WHITE, point(p, lo), out, &line, 0.5);
}

/// The west front: a middle that is round at the top, and two shoulders that are a quarter round.
fn front(s: &mut Site) {
    let x = -19.5;
    let n = s.steps(8, 6, 4);
    let half_pi = 0.5 * std::f32::consts::PI;
    let quarter: Vec<_> = arc([0., half_pi], n)
        .map(|v| Vec2::new(NAVE + (HALF - NAVE + 0.5) * v.x, AISLE + 5.9 * v.y))
        .collect();
    let crown: Vec<_> = arc([0., std::f32::consts::PI], 2 * n)
        .map(|v| Vec2::new((NAVE + 0.5) * v.x, HIGH + 4.7 * v.y))
        .collect();
    let left = quarter.iter().rev().map(|p| Vec2::new(-p.x, p.y));
    let mut line = vec![Vec2::new(HALF + 0.5, 0.)];
    line.extend(&quarter);
    line.extend(&crown);
    line.extend(left);
    line.push(Vec2::new(-HALF - 0.5, 0.));
    standing(s, WHITE, Vec3::new(x, 0., 0.), Vec2::NEG_X, &line, 0.6);
    let at = |y: f32, z: f32| Vec3::new(x - 0.66, y, z);
    rose(s, at(14.8, 0.), 2.3);
    rose(s, at(HIGH + 1.6, 0.), 1.3);
    s.light(LID, at(LOW, 0.), Vec2::NEG_X, [4.4, 7.6], true);
    s.light(
        DARK,
        at(LOW, 0.) - 0.06 * Vec3::X,
        Vec2::NEG_X,
        [2.4, 5.4],
        true,
    );
    for side in [-1., 1.] {
        s.light(PANE, at(4.8, side * 6.3), Vec2::NEG_X, [1.4, 4.6], true);
        for z in [side * (NAVE + 0.4), side * (HALF + 0.1)] {
            let top = if z.abs() > NAVE + 1. {
                AISLE + 1.2
            } else {
                HIGH
            };
            s.block(WHITE, [x - 0.6, z, 1., 0.8], 0., top);
            s.steep(WHITE, Vec2::new(x - 0.6, z), [0.6, top, top + 1.6], 4);
        }
    }
    s.figure(WHITE, Vec2::new(x - 0.3, 0.), HIGH + 4.6, 2.);
}

fn rose(s: &mut Site, at: Vec3, r: f32) {
    s.medal(LID, at, Vec2::NEG_X, r);
    s.medal(PANE, at - 0.05 * Vec3::X, Vec2::NEG_X, 0.84 * r);
    if !s.near() {
        return;
    }
    let mid = at - 0.1 * Vec3::X;
    for i in 0..12 {
        let v = Vec2::from_angle(std::f32::consts::TAU * i as f32 / 12.);
        s.beam(WHITE, mid, mid + 0.84 * r * Vec3::new(0., v.y, v.x), 0.05);
    }
}

/// Three many-sided apses with the famous row of 71 heads round them, a stone's throw from the street.
fn choir(s: &mut Site) {
    for (z, r, top) in [(0., 4.2, 14.), (-6.4, 2.6, 8.6), (6.4, 2.6, 8.6)] {
        let p = Vec2::new(13.6, z);
        s.post(WHITE, p, &[(r, 0.), (r, top)], 10);
        s.post(
            LID,
            p,
            &[(r + 0.4, top), (r + 0.4, top + 0.5), (0.1, top + 0.5 * r)],
            10,
        );
        s.post(LID, p, &[(r + 0.25, 3.4), (r + 0.25, 3.9)], 10);
        let n = s.steps(if r > 3. { 13 } else { 8 }, 0, 0);
        for v in arc([-1.4, 1.4], n.max(1)).take(n) {
            s.boulder([222, 208, 184], p + v * (r + 0.35), 3.6, 0.22);
        }
        for v in arc([-1.1, 1.1], 3) {
            s.light(
                PANE,
                point(p + v * (0.96 * r), 5.),
                v,
                [0.9, 0.4 * top - 1.],
                false,
            );
        }
    }
}

fn dome(s: &mut Site) {
    let p = Vec2::new(9., 0.);
    s.block(WHITE, [p.x, 0., 8.6, 8.2], HIGH, HIGH + 3.6);
    s.post(WHITE, p, &[(4., HIGH + 3.), (4., 28.)], 8);
    for i in 0..8 {
        let v = Vec2::from_angle(std::f32::consts::FRAC_PI_4 * (i as f32 + 0.5));
        s.light(PANE, point(p + v * 3.74, HIGH + 4.6), v, [1.3, 3.6], false);
    }
    let line = [
        (4.4, 27.8),
        (4.2, 28.6),
        (3.8, 31.),
        (2.8, 33.4),
        (1.4, 35.2),
        (0.6, 35.8),
        (0.5, 37.2),
    ];
    s.post(LID, p, &line, 8);
    s.steep(LID, p, [0.7, 37.1, 37.9], 8);
    for (x, z) in [(5.2, -4.), (5.2, 4.), (12.8, -4.), (12.8, 4.)] {
        s.block(WHITE, [x, z, 1., 1.], HIGH + 3.4, HIGH + 4.8);
        s.figure(WHITE, Vec2::new(x, z), HIGH + 4.8, 2.);
    }
}

/// Ten years in: walls to the window sills, scaffolding, and a great many blocks lying about.
fn rising(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        for side in [-1., 1.] {
            s.block(WHITE, [-3., side * (HALF - 0.6), 33., 1.2], 0., 5.4 + side);
        }
        s.block(WHITE, [-19., 0., 1.2, 2. * HALF], 0., 8.4);
        s.block(WHITE, [13., 0., 1.2, 2. * HALF], 0., 2.4);
    });
    s.light(
        DARK,
        Vec3::new(-19.66, LOW, 0.),
        Vec2::NEG_X,
        [2.4, 5.4],
        true,
    );
    for z in [-6., -2., 2., 6.] {
        s.beam(
            WOOD,
            Vec3::new(-20.6, 0.6, z),
            Vec3::new(-20.6, 11., z),
            0.12,
        );
    }
    for y in [4., 7.4, 10.4] {
        s.block(WOOD, [-20.5, 0., 1.2, 13.], y, y + 0.14);
    }
    let base = Vec3::new(2., 0.6, 2.);
    s.beam(WOOD, base, base + Vec3::new(0., 11., 0.), 0.2);
    s.beam(
        WOOD,
        base + 10. * Vec3::Y,
        base + Vec3::new(-7., 12., 0.),
        0.16,
    );
    s.beam(
        WOOD,
        base + Vec3::new(-7., 5., 0.),
        base + Vec3::new(-7., 12., 0.),
        0.04,
    );
    s.block(WHITE, [-5., 2., 1.6, 1.], 4.6, 5.7);
    for i in 0..12 {
        let at = [
            -22. + 4. * (i % 4) as f32,
            13. + 2. * (i / 4) as f32,
            2.2,
            1.1,
        ];
        s.block(WHITE, at, 0.6, 1.4 + 0.3 * (i % 3) as f32);
    }
}

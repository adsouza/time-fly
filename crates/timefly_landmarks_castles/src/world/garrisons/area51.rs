//! Area 51 by the dry bed of Groom Lake: the row of hangars built for the A-12 spy plane, and
//! Hangar 18, where something round stands under a sheet. `+z` is south.
use super::*;
use timefly_landmarks_kit::beckon::WayIn;

const SHEET: Colour = [196, 190, 172];
const ROOFING: Colour = [158, 160, 156];
const STEEL: Colour = [172, 178, 180];
const CEMENT: Colour = [176, 172, 160];
const JET: Colour = [36, 38, 42];
const TARP: Colour = [96, 104, 88];
const GLOW: Colour = [126, 226, 178];
const SIGN: Colour = [238, 236, 228];
const WARN: Colour = [190, 44, 40];
const OVERALLS: Colour = [222, 222, 214];

const FLOOR: f32 = 0.6;

/// A hangar `[along x, deep, wall's height, ridge]` about the origin, its doors at `+z` slid
/// `open` metres apart. Its roof is a low arch.
fn hangar(s: &mut Site, [long, deep, eaves, ridge]: [f32; 4], open: f32, back: f32) {
    let t = 0.8;
    let arc = |u: f32| eaves + (ridge - eaves) * (1. - u * u);
    s.with_finish(Finish::PaintedSteel, |s| {
        for side in [-1., 1.] {
            s.block(SHEET, [side * 0.5 * (long - t), 0., t, deep], 0., eaves);
        }
        for (z, gap) in [(0.5 * (deep - t), open), (-0.5 * (deep - t), back)] {
            let head = eaves - 2.4;
            s.block(SHEET, [0., z, long, t], head, eaves);
            // The leaves of the doors, slid back over each other.
            let leaves = 4;
            for side in [-1., 1.] {
                let l = 0.5 * (long - gap);
                for k in 0..leaves {
                    let w = l / leaves as f32;
                    let x = side * (0.5 * gap + (k as f32 + 0.5) * w);
                    let dz = if k % 2 == 0 { 0. } else { 0.3 };
                    // Each reaches a little way behind the one before it.
                    let lap = if k > 0 { 0.4 } else { 0. };
                    let at = [x - side * 0.5 * lap, z + dz, w + lap, 0.5];
                    s.block(STEEL, at, FLOOR, head);
                }
            }
            // The arched wall over the doors.
            let n = s.steps(12, 8, 4);
            let mut line = vec![Vec2::new(-0.5 * long, 0.), Vec2::new(0.5 * long, 0.)];
            line.extend((0..=n).map(|i| {
                let u = 1. - 2. * i as f32 / n as f32;
                Vec2::new(0.5 * long * u, arc(u) - eaves)
            }));
            line.dedup_by(|a, b| a.distance(*b) < 0.01);
            line.pop();
            s.pierced(SHEET, Vec3::new(0., eaves, z), Vec2::X, &line, t);
        }
        let n = s.steps(12, 8, 4);
        for i in 0..n {
            let [u, v] = [i, i + 1].map(|k| 2. * k as f32 / n as f32 - 1.);
            let half = 0.5 * deep + 0.4;
            let at = |u: f32, z: f32| Vec3::new(0.5 * (long + 0.6) * u, arc(u) + 0.2, z);
            let quad = [at(u, -half), at(v, -half), at(v, half), at(u, half)];
            let up = Vec3::new(u + v, 4., 0.);
            face(s.m.part(ROOFING), &quad, up);
            face(s.m.part(ROOFING), &quad.map(|p| p - Vec3::Y * 0.4), -up);
            let mid = 0.25 * (quad[0] + quad[1] + quad[2] + quad[3]);
            let size = Vec3::new(0.5 * long * (v - u), 0.5 + (arc(u) - arc(v)).abs(), deep);
            s.m.collide(mid - Vec3::Y * 0.2, size);
        }
    });
}

/// Lamps under the roof of a hangar at `at` whose doors look along `out`, and the doors as the way
/// in.
fn lit(s: &mut Site, at: Vec2, out: Vec2, [long, deep, eaves, _]: [f32; 4], open: f32) {
    let across = out.perp();
    let half = (across * (0.5 * long - 1.) + out * (0.5 * deep - 1.)).abs();
    let room = [point(at - half, FLOOR), point(at + half, eaves + 3.)];
    for x in [-0.25, 0.25] {
        let lamp = point(at + across * x * long, eaves - 1.5);
        s.m.light(lamp, 0.4 * long, room);
    }
    s.m.ways_in.push(WayIn {
        at: at + out * 0.5 * deep,
        inward: -out,
        y: [FLOOR, (eaves - 2.4).min(FLOOR + open)],
    });
}

/// Hangar 18: the tallest on the base, with its helpers beside it.
pub(super) fn hangar_18(s: &mut Site) {
    let old = s.phase == Some("stealth");
    s.block(CEMENT, [10., 0., 220., 220.], 0., FLOOR);
    let size = [84., 66., 19., 25.];
    let open = 26.;
    hangar(s, size, open, 0.);
    lit(s, Vec2::ZERO, Vec2::Y, size, open);
    saucer(s);
    s.with_finish(Finish::PaintedSteel, |s| {
        for [x, z, l, w, h] in [
            [-64., 0., 34., 60., 11.],
            [-86., -20., 10., 94., 7.],
            [80., 8., 22., 40., 8.],
            [84., -58., 30., 22., 6.],
        ] {
            s.block(SHEET, [x, z, l, w], FLOOR, h);
            s.block(ROOFING, [x, z, l + 0.6, w + 0.6], h, h + 0.5);
        }
    });
    // A water tower, a lamp mast at each corner of the ground, and the signs nobody should pass.
    let p = Vec2::new(-78., -88.);
    s.with_finish(Finish::PaintedSteel, |s| {
        for i in 0..4 {
            let q = p + 4.4 * Vec2::from_angle(PI * (0.25 + 0.5 * i as f32));
            s.beam(STEEL, point(q, FLOOR), point(p + 0.6 * (q - p), 22.), 0.3);
        }
        s.turn(
            SHEET,
            p.into(),
            &[(0.6, 21.), (5.2, 23.), (5.2, 29.), (0., 32.)],
        );
    });
    for (x, z) in [(112., 102.), (-92., 102.), (112., -102.)] {
        s.beam(STEEL, Vec3::new(x, FLOOR, z), Vec3::new(x, 17., z), 0.18);
        s.block(SIGN, [x, z, 2.4, 0.6], 17., 18.);
    }
    for x in [-60., -20., 30., 74.] {
        keep_out(s, Vec2::new(x, 107.));
    }
    if old {
        nighthawk(s, Vec2::new(24., 74.), 0.5);
        nighthawk(s, Vec2::new(54., 78.), 0.5);
    }
    for i in 0..s.steps(7, 3, 0) {
        let p = Vec2::new(-16. + 5.6 * i as f32, 14. + 9. * spread(i * 5 + 1));
        s.figure(OVERALLS, p, FLOOR, 1.75);
    }
}

/// A white board on two legs with red lines, about the use of deadly force.
fn keep_out(s: &mut Site, p: Vec2) {
    for x in [-1., 1.] {
        s.rod(
            STEEL,
            point(p + Vec2::X * x, FLOOR),
            point(p + Vec2::X * x, FLOOR + 2.8),
            0.06,
        );
    }
    s.block(SIGN, [p.x, p.y, 2.5, 0.08], FLOOR + 1.1, FLOOR + 2.8);
    if s.near() {
        s.block(WARN, [p.x, p.y, 2.3, 0.14], FLOOR + 2.3, FLOOR + 2.65);
        for k in 0..4 {
            let y = FLOOR + 1.3 + 0.24 * k as f32;
            s.block(
                JET,
                [p.x, p.y, 1.9 - 0.25 * (k % 2) as f32, 0.12],
                y,
                y + 0.08,
            );
        }
    }
}

/// Something 15 m across under a tarpaulin that is a little too short, on trestles.
fn saucer(s: &mut Site) {
    let [x, z] = [0., -8.];
    let y = FLOOR + 1.6;
    for i in 0..6 {
        let p = Vec2::new(x, z) + 4.6 * radial(i, 6);
        s.block(STEEL, [p.x, p.y, 0.7, 0.7], FLOOR, y + 0.4);
    }
    let rim = [(2.6, y), (6.9, y + 1.05), (7.5, y + 1.4)];
    s.with_finish(Finish::PaintedSteel, |s| s.turn(STEEL, [x, z], &rim));
    s.turn(
        GLOW,
        [x, z],
        &[(7.42, y + 1.34), (7.56, y + 1.5), (7.3, y + 1.6)],
    );
    let cloth = [
        (7.7, y + 1.55),
        (6.4, y + 2.),
        (3.4, y + 2.7),
        (2.9, y + 3.9),
        (1.6, y + 4.6),
        (0., y + 4.8),
    ];
    s.turn(TARP, [x, z], &cloth);
    if s.near() {
        for i in 0..8 {
            let out = radial(i, 8);
            let p = Vec2::new(x, z) + out * 7.6;
            s.rod(SHEET, point(p, y + 1.6), point(p + out * 1.6, FLOOR), 0.04);
            s.block(
                CEMENT,
                [p.x + 1.6 * out.x, p.y + 1.6 * out.y, 0.5, 0.5],
                FLOOR,
                FLOOR + 0.35,
            );
        }
    }
}

/// An F-117, all flat faces, 20 m long and 13 m across, with its nose toward `+z` and turned by
/// `yaw`.
fn nighthawk(s: &mut Site, p: Vec2, yaw: f32) {
    s.placed(p, yaw, |s| {
        let v = |x: f32, y: f32, z: f32| Vec3::new(x, FLOOR + y, z);
        let (nose, top) = (v(0., 1.9, 10.), v(0., 3.7, 2.6));
        let tail = v(0., 2.2, -6.4);
        for k in [-1., 1.] {
            let shoulder = v(2.3 * k, 2.1, 1.6);
            let (tip, heel) = (v(6.6 * k, 1.9, -7.2), v(5.6 * k, 1.9, -8.2));
            let notch = v(1.6 * k, 2., -4.8);
            let engine = v(1.7 * k, 2.9, -1.6);
            let up = Vec3::new(0.5 * k, 1., 0.);
            for f in [
                vec![nose, shoulder, top],
                vec![top, shoulder, engine],
                vec![top, engine, tail],
                vec![engine, notch, tail],
                vec![shoulder, tip, heel, notch],
                vec![shoulder, notch, engine],
            ] {
                face(s.m.part(JET), &f, up);
            }
            let belly = [nose, shoulder, tip, heel, notch, tail].map(|q| v(q.x, 1.6, q.z));
            face(
                s.m.part(JET),
                &[belly[0], belly[1], belly[4], belly[5]],
                Vec3::NEG_Y,
            );
            face(
                s.m.part(JET),
                &[belly[1], belly[2], belly[3], belly[4]],
                Vec3::NEG_Y,
            );
            for w in [
                [nose, shoulder],
                [shoulder, tip],
                [tip, heel],
                [heel, notch],
                [notch, tail],
            ] {
                let low = w.map(|q| v(q.x, 1.6, q.z));
                face(
                    s.m.part(JET),
                    &[w[0], w[1], low[1], low[0]],
                    Vec3::new(k, 0., 0.2),
                );
            }
            // The two tails lean out in a V.
            let fin = [
                v(0.3 * k, 2.2, -5.4),
                v(0.4 * k, 2.2, -8.4),
                v(2.6 * k, 4., -10.),
                v(2.5 * k, 4., -8.4),
            ];
            face(s.m.part(JET), &fin, Vec3::new(-k, 1., 0.));
            face(s.m.part(JET), &fin, Vec3::new(k, -1., 0.));
            s.rod(STEEL, v(2. * k, 0., -2.), v(2. * k, 1.7, -2.), 0.2);
            let glass = [v(0., 3.45, 3.6), v(0.75 * k, 2.95, 4.), v(0., 2.75, 6.2)];
            let lift = Vec3::new(0.05 * k, 0.12, 0.);
            face(s.m.part(GLASS), &glass.map(|q| q + lift), up);
        }
        s.rod(STEEL, v(0., 0., 6.4), v(0., 1.7, 6.4), 0.18);
        s.m.collide(v(0., 2.2, 0.), Vec3::new(4.6, 2.2, 17.));
        s.m.collide(v(0., 1.8, -5.), Vec3::new(12.4, 0.6, 5.6));
    });
}

/// The four hangars of the early sixties, two on either side of a lane, with a plane rolled out
/// of one of them.
pub(super) fn first_hangars(s: &mut Site) {
    s.block(CEMENT, [0., 0., 212., 140.], 0., FLOOR);
    let size = [55., 71., 12., 16.];
    for (x, z, open) in [
        (-1., -1., 14.),
        (-1., 1., 0.),
        (1., -1., 12.),
        (1., 1., 30.),
    ] {
        let (at, out) = (Vec2::new(65. * x, 34. * z), Vec2::X * -x);
        fronting(s, at, out, |s| hangar(s, size, open, 0.));
        if open > 20. {
            lit(s, at, out, size, open);
        }
    }
    // From 1968 there is no A-12 any more, only something of its shape under a sheet.
    let plane = match s.phase {
        Some("oxcart") => Some(JET),
        Some("sheet") => Some(TARP),
        _ => None,
    };
    if let Some(paint) = plane {
        s.placed(Vec2::new(26., 34.), 0.5 * PI, |s| oxcart(s, paint));
    }
    keep_out(s, Vec2::new(-14., 68.));
    keep_out(s, Vec2::new(14., 68.));
    for i in 0..s.steps(5, 2, 0) {
        let p = Vec2::new(8. + 6. * i as f32, 44. + 3. * (i % 3) as f32);
        s.figure(OVERALLS, p, FLOOR, 1.75);
    }
}

/// An A-12, 31 m long, black, its nose toward `+z` and out of the doors.
fn oxcart(s: &mut Site, paint: Colour) {
    let y = FLOOR + 2.2;
    let v = |x: f32, dy: f32, z: f32| Vec3::new(x, y + dy, z);
    let body = [
        (15.6, 0.05),
        (11., 0.5),
        (6., 0.85),
        (-6., 0.9),
        (-13., 0.5),
        (-15.4, 0.06),
    ];
    let n = s.steps(12, 8, 6);
    for w in body.windows(2) {
        for i in 0..n {
            let ring = |(z, r): (f32, f32), k: usize| {
                let q = radial(k, n) * r;
                v(q.x, q.y, z)
            };
            let quad = [
                ring(w[0], i),
                ring(w[0], i + 1),
                ring(w[1], i + 1),
                ring(w[1], i),
            ];
            let out = radial(i, n) + radial(i + 1, n);
            face(s.m.round_part(paint), &quad, out.extend(0.));
        }
        let (a, b) = (w[0], w[1]);
        s.m.collide(
            v(0., 0., 0.5 * (a.0 + b.0)),
            Vec3::new(a.1 + b.1, a.1 + b.1, a.0 - b.0),
        );
    }
    for k in [-1., 1.] {
        // The chine along the forebody, then the round-tipped delta wing.
        let plan = [
            (0., 15.),
            (1.7 * k, 5.),
            (2.2 * k, 0.),
            (8.2 * k, -10.4),
            (7.6 * k, -12.2),
            (0., -13.),
        ];
        for (dy, up) in [(0.12, Vec3::Y), (-0.12, Vec3::NEG_Y)] {
            let ring: Vec<Vec3> = plan.iter().map(|&(x, z)| v(x, dy, z)).collect();
            for i in 1..ring.len() - 1 {
                face(s.m.part(paint), &[ring[0], ring[i], ring[i + 1]], up);
            }
        }
        s.m.collide(v(4. * k, 0., -8.), Vec3::new(7., 0.4, 8.));
        // An engine in each wing, its spike ahead of it and a leaning fin on top.
        let x = 4.7 * k;
        s.beam(paint, v(x, 0., 0.2), v(x, 0., -13.6), 0.82);
        s.rod(STEEL, v(x, 0., 1.9), v(x, 0., 0.2), 0.3);
        let fin = [
            v(x, 0.7, -8.),
            v(x, 0.7, -13.2),
            v(x - 0.7 * k, 3.2, -13.4),
            v(x - 0.7 * k, 3.2, -11.),
        ];
        face(s.m.part(paint), &fin, Vec3::X);
        face(s.m.part(paint), &fin, Vec3::NEG_X);
        s.rod(STEEL, v(2.4 * k, -2.2, -5.), v(2.4 * k, 0., -5.), 0.22);
    }
    s.rod(STEEL, v(0., -2.2, 7.), v(0., 0., 7.), 0.2);
    if paint == TARP {
        return;
    }
    let glass = [
        v(0., 1.1, 9.4),
        v(0.42, 0.78, 10.4),
        v(0., 0.7, 11.8),
        v(-0.42, 0.78, 10.4),
    ];
    face(s.m.part(GLASS), &glass, Vec3::Y);
}

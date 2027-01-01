//! Berne's minster, whose tower waited 372 years for its top. `+x` is east, toward the choir; the tower is
//! in the west.
use super::*;

const STONE: Colour = [176, 176, 150];
const PALE: Colour = [198, 194, 168];
const ROOF: Colour = [142, 82, 62];
const NAVE: [f32; 2] = [-6., 41.];

pub(super) fn minster(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(FLAGS, [-26., 0., 20., 44.], 0., LOW);
    s.with_finish(Finish::Stone, |s| {
        choir(s);
        if phase == "choir" {
            begun(s);
            return;
        }
        nave(s);
        let whole = phase == "now";
        west(s, whole);
    });
    for side in [-1., 1.] {
        for x in [-10., 6., 22., 38.] {
            tree(s, Vec2::new(x, side * 30.), 9., 1);
        }
    }
}

fn lancet(s: &mut Site, p: Vec2, out: Vec2, y: f32, [w, h]: [f32; 2]) {
    let at = point(p, y);
    s.light(PALE, at, out, [w + 0.7, h + 0.6], true);
    s.light(PANE, at + point(out * 0.07, 0.3), out, [w, h], true);
    if s.near() {
        let q = at + point(out * 0.12, 0.3);
        s.beam(PALE, q, q + Vec3::Y * h * 0.8, 0.11);
    }
}

fn pinnacle(s: &mut Site, p: Vec2, [half, lo, hi]: [f32; 3]) {
    s.block(STONE, [p.x, p.y, 2. * half, 2. * half], 0., lo);
    s.taper(PALE, [p.x, p.y, 2.3 * half, 2.3 * half], lo, hi, [0.1, 0.1]);
}

/// The choir's end has five sides, nearly all glass.
fn choir(s: &mut Site) {
    let line = [
        Vec2::new(41., -6.6),
        Vec2::new(58., -6.6),
        Vec2::new(64.5, -3.),
        Vec2::new(64.5, 3.),
        Vec2::new(58., 6.6),
        Vec2::new(41., 6.6),
    ];
    s.polygon(STONE, &line, 0., 22.);
    let grown: Vec<Vec2> = line.iter().map(|p| *p * Vec2::new(1., 1.06)).collect();
    s.polygon(PALE, &grown, 21.4, 22.6);
    for w in line.windows(2) {
        let [a, b] = [w[0], w[1]];
        let out = -(b - a).normalize().perp();
        let n = (a.distance(b) / 5.4).round().max(1.) as usize;
        for i in 0..n {
            let p = a.lerp(b, (i as f32 + 0.5) / n as f32) + out * 0.04;
            lancet(s, p, out, 5., [2.6, 13.6]);
            pinnacle(
                s,
                a.lerp(b, i as f32 / n as f32) + out * 1.,
                [0.7, 20., 26.],
            );
        }
    }
    s.taper(ROOF, [48., 0., 32., 14.], 22.5, 34., [20., 0.3]);
    s.post(
        COPPER,
        Vec2::new(46., 0.),
        &[(0.7, 32.), (0.5, 38.), (0.05, 46.)],
        6,
    );
}

/// In 1455 the choir stood, the old church had just gone, and the rest was walls and a crane.
fn begun(s: &mut Site) {
    for side in [-1., 1.] {
        let ends = [Vec2::new(-20., side * 16.), Vec2::new(41., side * 16.)];
        s.strip(STONE, ends, [0., 6.], 1.6);
        for x in [-6., 8., 22., 36.] {
            pinnacle(s, Vec2::new(x, side * 17.4), [0.9, 7., 8.]);
        }
    }
    for z in [-12., 0., 12.] {
        s.block(STONE, [-20., z, 5., 6.], 0., 5. + 0.2 * z.abs());
    }
    s.with_finish(Finish::Timber, |s| {
        let p = Vec2::new(-10., 4.);
        s.beam(OAK, point(p, 0.), point(p, 17.), 0.3);
        s.beam(OAK, point(p, 16.), Vec3::new(-19., 20., 4.), 0.24);
        s.beam(OAK, point(p, 16.), Vec3::new(-5., 13., 4.), 0.24);
        s.rod(
            DARK,
            Vec3::new(-19., 20., 4.),
            Vec3::new(-19., 7., 4.),
            0.05,
        );
        s.block(PALE, [-19., 4., 1.4, 1.2], 6., 7.);
    });
    for (x, z) in [(6., -4.), (14., 5.), (24., -3.), (30., 6.)] {
        s.block(PALE, [x, z, 3., 1.6], 0., 1.1);
    }
}

fn nave(s: &mut Site) {
    let mid = 0.5 * (NAVE[0] + NAVE[1]);
    let long = NAVE[1] - NAVE[0];
    s.block(STONE, [mid, 0., long, 12.6], 0., 22.);
    s.block(STONE, [mid, 0., long, 32.], 0., 11.);
    s.taper(
        ROOF,
        [mid, 0., long + 0.4, 14.4],
        22.,
        33.,
        [long + 0.4, 0.3],
    );
    for side in [-1., 1.] {
        let out = Vec2::new(0., side);
        // The aisles' lean-to roofs.
        let [a, b] = [side * 16.4, side * 6.2];
        let quad = [
            Vec3::new(NAVE[0], 11., a),
            Vec3::new(NAVE[1], 11., a),
            Vec3::new(NAVE[1], 15.4, b),
            Vec3::new(NAVE[0], 15.4, b),
        ];
        face(s.m.part(ROOF), &quad, Vec3::new(0., 1., side * 0.4));
        s.block(PALE, [mid, side * 16., long, 0.6], 10.6, 11.6);
        for x in bays(long, 6) {
            let x = mid + x;
            lancet(s, Vec2::new(x, side * 16.02), out, 2.6, [3.2, 7.]);
            lancet(s, Vec2::new(x, side * 6.34), out, 16., [2.6, 4.6]);
            let q = x + 0.5 * long / 6.;
            pinnacle(s, Vec2::new(q, side * 17.2), [0.8, 13., 19.]);
            let [lo, hi] = [
                Vec3::new(q, 12., side * 16.8),
                Vec3::new(q, 18.6, side * 6.6),
            ];
            s.beam(PALE, lo, hi, 0.4);
        }
    }
}

/// The tower stands over the three doors, the middle one with the Last Judgement.
fn west(s: &mut Site, whole: bool) {
    let p = Vec2::new(-13., 0.);
    let half = 8.;
    for side in [-1., 1.] {
        s.block(STONE, [p.x, side * 12., 14., 8.], 0., 12.);
        s.ridged(ROOF, [p.x, side * 12., 14.6, 8.6], 12., 4.);
    }
    s.block(STONE, [p.x, 0., 16., 16.], 0., 46.);
    for y in [13., 27., 45.2] {
        s.block(PALE, [p.x, 0., 17., 17.], y, y + 0.9);
    }
    for (x, z) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        let q = p + Vec2::new(x, z) * half;
        s.block(STONE, [q.x, q.y, 3.4, 3.4], 0., 42.);
        s.taper(PALE, [q.x, q.y, 3.4, 3.4], 42., 51., [0.4, 0.4]);
    }
    for v in [Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        for u in [-2.9, 2.9] {
            lancet(s, p + v * 8.04 + v.perp() * u, v, 29., [2.6, 13.]);
        }
    }
    lancet(s, p + Vec2::NEG_X * 8.04, Vec2::NEG_X, 14.6, [5.6, 10.]);
    for (z, w, h) in [(0., 6.4, 9.8), (-12., 3.8, 6.4), (12., 3.8, 6.4)] {
        let at = Vec3::new(if z == 0. { -21.1 } else { -20.1 }, LOW, z);
        s.light(PALE, at, Vec2::NEG_X, [w, h], true);
        s.light(
            OAK,
            at - Vec3::X * 0.1,
            Vec2::NEG_X,
            [w - 1.8, h - 2.6],
            true,
        );
        if z == 0. {
            let c = at + Vec3::new(-0.16, 6.2, 0.);
            for k in [-1.3, -0.45, 0.45, 1.3] {
                s.medal(GOLD, c + Vec3::Z * k, Vec2::NEG_X, 0.36);
            }
        }
    }
    let n = 8;
    if !whole {
        // The stump with a tiled cap, as it was for more than three hundred years.
        s.post(STONE, p, &[(7., 46.), (7., 53.)], n);
        s.post(ROOF, p, &[(7.8, 53.), (5., 57.), (0.2, 61.)], n);
        return;
    }
    s.post(STONE, p, &[(6.6, 46.), (6.2, 68.)], n);
    for i in 0..8 {
        let v = Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.);
        lancet(s, p + v * 6.06, v, 49., [2.4, 15.]);
        let q = p + Vec2::from_angle(TAU * i as f32 / 8.) * 6.6;
        s.steep(PALE, q, [0.8, 62., 74.], 5);
    }
    s.post(PALE, p, &[(7., 67.4), (7., 68.8)], n);
    // The spire is stone lace: eight ribs with rings between them.
    s.post([150, 150, 130], p, &[(4.2, 68.8), (0.4, 97.)], n);
    for i in 0..8 {
        let v = Vec2::from_angle(TAU * i as f32 / 8.);
        s.beam(
            PALE,
            point(p + v * 5.6, 68.8),
            point(p + v * 0.3, 98.),
            0.34,
        );
        if s.near() {
            for k in 1..7 {
                let t = k as f32 / 7.;
                let q = p + v * (5.6 - 5.3 * t);
                s.boulder(PALE, q, 68.6 + 29.2 * t, 0.45);
            }
        }
    }
    s.post(PALE, p, &[(0.3, 97.), (0.9, 98.4), (0.2, 99.4)], 6);
    cross(s, p, 98.6, 2.);
}

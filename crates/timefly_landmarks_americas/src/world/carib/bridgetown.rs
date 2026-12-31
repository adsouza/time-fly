//! The Parliament Buildings of Barbados: two halves with a yard between, and a clock tower that's moved
//! house. `+z` is the end by the harbour.
use super::*;

const GREEN: Colour = [74, 112, 92];

pub(super) fn parliament(s: &mut Site) {
    let east = s.phase == Some("east");
    s.block(PAVING, [2., 4., 84., 84.], 0., 0.63);
    s.block([112, 150, 92], [2., -12., 26., 34.], 0.6, 0.7);
    // The west wing, long and thin, and the east wing, which goes round a corner.
    wing(s, [-15., 0., 14., 70.]);
    wing(s, [24., 16., 32., 13.]);
    wing(s, [34., -9., 13., 38.]);
    for (z, w) in [(-30., 9.), (30., 9.)] {
        porch(s, [-24., z, 6., w]);
    }
    for i in 0..9 {
        s.light(
            DARK,
            Vec3::new(-7.9, 0.6, -28. + 7. * i as f32),
            Vec2::X,
            [3.4, 4.2],
            true,
        );
    }
    if east {
        clock(s, Vec2::new(12., 16.), [15., 27.]);
        // It leans, because there's nothing under it but mud.
        s.block([150, 126, 98], [5., 16., 0.5, 12.], 0.6, 9.);
        for z in [11., 16., 21.] {
            s.beam(OAK, Vec3::new(-1., 0.6, z), Vec3::new(5.6, 9., z), 0.24);
        }
    } else {
        clock(s, Vec2::new(-26., -3.), [16., 29.]);
    }
    for i in 0..15 {
        s.rod(
            GREEN,
            Vec3::new(-36. + 5.4 * i as f32, 0.6, 45.),
            Vec3::new(-36. + 5.4 * i as f32, 2.4, 45.),
            0.09,
        );
    }
    s.beam(
        GREEN,
        Vec3::new(-36., 2.2, 45.),
        Vec3::new(40., 2.2, 45.),
        0.07,
    );
    for (x, z, h) in [
        (-34., 38., 13.),
        (38., 40., 14.),
        (12., 40., 12.),
        (2., -34., 15.),
    ] {
        palm(s, Vec2::new(x, z), 0.6, h);
    }
    folk(
        s,
        &[
            (2., 24.),
            (3., 25.),
            (0., 40.),
            (-2., -2.),
            (14., 42.),
            (-30., 42.),
            (22., 38.),
        ],
        0.7,
    );
}

/// Two floors of coral stone with pointed windows, red shutters and a sort of castle edge.
fn wing(s: &mut Site, c: [f32; 4]) {
    let [x, z, l, w] = c;
    s.block(CORAL, c, 0., 12.4);
    s.block(tone(CORAL, 14), [x, z, l + 0.5, w + 0.5], 6., 6.4);
    s.hipped([158, 76, 62], [x, z, l - 1.6, w - 1.6], [12.2, 15.4]);
    let q = |a: f32, b: f32| Vec2::new(x + 0.5 * a * l, z + 0.5 * b * w);
    for (a, b) in [
        (q(-1., -1.), q(1., -1.)),
        (q(1., -1.), q(1., 1.)),
        (q(1., 1.), q(-1., 1.)),
        (q(-1., 1.), q(-1., -1.)),
    ] {
        s.merlons(CORAL, [a, b], 12.4, 2.1, [1.2, 0.8, 0.6]);
        let out = -(b - a).normalize().perp();
        let n = (a.distance(b) / 4.4) as usize;
        for i in 0..n {
            let p = a.lerp(b, (i as f32 + 0.5) / n as f32) + 0.03 * out;
            for (y, h) in [(1.6, 3.4), (7.2, 3.8)] {
                s.light(
                    tone(CORAL, 20),
                    point(p, y - 0.2),
                    out,
                    [2.2, h + 0.5],
                    true,
                );
                s.light(GREEN, point(p + 0.05 * out, y), out, [1.5, h], true);
            }
        }
    }
}

fn porch(s: &mut Site, c: [f32; 4]) {
    s.block(CORAL, c, 0., 7.);
    cornice(s, CORAL, c, 7.);
    s.light(
        OAK,
        Vec3::new(c[0] - 0.5 * c[2] - 0.05, 0.6, c[1]),
        Vec2::NEG_X,
        [3., 4.8],
        true,
    );
}

fn clock(s: &mut Site, p: Vec2, [mid, top]: [f32; 2]) {
    s.block(CORAL, [p.x, p.y, 8.6, 8.6], 0., mid);
    cornice(s, tone(CORAL, 14), [p.x, p.y, 8.6, 8.6], mid);
    s.block(CORAL, [p.x, p.y, 7.2, 7.2], mid + 0.6, top);
    cornice(s, tone(CORAL, 14), [p.x, p.y, 7.2, 7.2], top);
    for v in SIDES {
        s.light(DARK, point(p + 3.64 * v, mid + 1.4), v, [2.6, 4.2], true);
        s.medal(OAK, point(p + 3.66 * v, top - 3.), v, 1.9);
        s.medal(LIME, point(p + 3.72 * v, top - 3.), v, 1.6);
        if s.near() {
            let at = |a: f32, r: f32| {
                point(p + 3.8 * v + r * a.sin() * v.perp(), top - 3. + r * a.cos())
            };
            s.rod(DARK, at(0., 0.), at(0.4, 1.3), 0.07);
            s.rod(DARK, at(0., 0.), at(4.9, 0.9), 0.09);
        }
        for w in [-1., 1.] {
            let q = p + 3.9 * (v + w * v.perp());
            s.post(
                CORAL,
                q,
                &[(0.5, top), (0.45, top + 2.4), (0., top + 4.4)],
                4,
            );
        }
    }
    s.beam(LIME, point(p, top), point(p, top + 9.), 0.12);
    s.block(
        [44, 70, 140],
        [p.x + 1.7, p.y, 3.4, 0.06],
        top + 6.8,
        top + 8.8,
    );
    s.block(
        [238, 192, 66],
        [p.x + 1.7, p.y, 1.1, 0.1],
        top + 6.8,
        top + 8.8,
    );
}

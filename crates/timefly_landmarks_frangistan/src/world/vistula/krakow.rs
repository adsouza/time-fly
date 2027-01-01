//! St Mary's in Kraków, brick, with two towers that don't match. A trumpeter plays from the taller one every
//! hour and stops in the middle of a note. `+x` is east.
use super::*;

const WALL: Colour = [166, 92, 66];
const PALE: Colour = [222, 208, 180];
const LEAD: Colour = [78, 96, 92];

pub(super) fn church(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(FLAGS, [2., 0., 100., 52.], 0., LOW);
    s.with_finish(Finish::Brick, |s| {
        nave(s);
        choir(s);
        for (z, high) in [(-8.4, 55.), (8.4, 53.)] {
            shaft(s, Vec2::new(-33.6, z), high);
        }
        s.block(WALL, [-33.6, 0., 9., 9.], 0., 29.);
        s.taper(TILES, [-33.6, 0., 9., 9.], 29., 38., [9., 0.3]);
        s.light(
            PANE,
            Vec3::new(-38.2, 11., 0.),
            Vec2::NEG_X,
            [4.6, 14.],
            true,
        );
    });
    trumpet_tower(s, phase != "gothic");
    bell_tower(s, phase != "gothic");
    if phase == "now" {
        porch(s);
    } else {
        s.light(
            OAK,
            Vec3::new(-38.2, LOW, 0.),
            Vec2::NEG_X,
            [3.4, 5.6],
            true,
        );
    }
}

fn nave(s: &mut Site) {
    s.block(WALL, [-12., 0., 38., 11.6], 0., 28.);
    s.taper(TILES, [-12., 0., 38.6, 13.], 28., 40., [38.6, 0.3]);
    s.block(WALL, [-12., 0., 38., 24.], 0., 14.);
    s.block(WALL, [-12., 0., 36., 37.], 0., 8.6);
    for side in [-1., 1.] {
        let out = Vec2::new(0., side);
        let slope = |s: &mut Site, far: f32, near: f32, lo: f32, hi: f32| {
            let quad = [
                Vec3::new(-31.2, lo, side * far),
                Vec3::new(7.2, lo, side * far),
                Vec3::new(7.2, hi, side * near),
                Vec3::new(-31.2, hi, side * near),
            ];
            face(s.m.part(TILES), &quad, Vec3::new(0., 1., side * 0.4));
        };
        slope(s, 12.4, 5.8, 14., 18.6);
        slope(s, 18.9, 12., 8.6, 11.6);
        for u in bays(36., 6) {
            let x = u - 12.;
            for (z, y, w, h) in [(18.55, 1.8, 2.4, 5.2), (5.85, 19.4, 2.2, 7.)] {
                let at = Vec3::new(x, y, side * z);
                s.light(PALE, at, out, [w + 0.7, h + 0.5], true);
                s.light(
                    PANE,
                    at + Vec3::new(0., 0.2, side * 0.07),
                    out,
                    [w, h],
                    true,
                );
            }
            s.block(WALL, [x + 3., side * 19., 1.1, 1.4], 0., 7.6);
            s.block(WALL, [x + 3., side * 6.4, 1.1, 1.6], 16., 26.6);
        }
    }
}

/// Tall narrow windows all the way round, with a buttress between every two.
fn choir(s: &mut Site) {
    let end = [
        Vec2::new(7., -5.8),
        Vec2::new(37., -5.8),
        Vec2::new(42.6, -2.6),
        Vec2::new(42.6, 2.6),
        Vec2::new(37., 5.8),
        Vec2::new(7., 5.8),
    ];
    s.polygon(WALL, &end, 0., 26.);
    s.taper(TILES, [22., 0., 31., 12.8], 26., 39., [31., 0.3]);
    s.steep(TILES, Vec2::new(37.2, 0.), [6.4, 26., 39.], 8);
    for i in 0..5 {
        let [a, b] = [end[i], end[i + 1]];
        let out = -(b - a).perp().normalize();
        let n = if a.distance(b) > 20. { 5 } else { 1 };
        for k in 0..n {
            let p = a.lerp(b, (k as f32 + 0.5) / n as f32) + out * 0.05;
            s.light(PALE, point(p, 6.6), out, [2.6, 16.6], true);
            s.light(PANE, point(p + out * 0.07, 7.), out, [1.8, 15.6], true);
            let q = a.lerp(b, (k + 1) as f32 / n as f32) + out * 0.7;
            s.block(WALL, [q.x, q.y, 1.3, 1.3], 0., 23.);
            s.steep(PALE, q, [0.9, 23., 25.6], 4);
        }
    }
    // A low sacristy leans on the north side.
    s.block(WALL, [16., -9.4, 15., 7.4], 0., 8.);
    s.taper(TILES, [16., -9.4, 15.6, 8.], 8., 12., [15.6, 0.3]);
}

fn shaft(s: &mut Site, p: Vec2, high: f32) {
    s.block(WALL, [p.x, p.y, 9.6, 9.6], 0., high.min(46.));
    for y in [9., 17., 25., 33., 41.] {
        s.block(PALE, [p.x, p.y, 10., 10.], y, y + 0.4);
        if s.near() {
            for v in SIDES {
                for u in [-2.1, 2.1] {
                    let at = p + v * 4.85 + v.perp() * u;
                    s.light(DARK, point(at, y + 1.6), v, [1.4, 4.6], true);
                }
            }
        }
    }
}

/// The taller tower turns from four sides to eight. Its spire of 1478 has eight small ones round it, and a
/// gold crown since 1666.
fn trumpet_tower(s: &mut Site, crowned: bool) {
    let p = Vec2::new(-33.6, -8.4);
    s.with_finish(Finish::Brick, |s| {
        s.post(WALL, p, &[(5., 46.), (4.9, 62.)], 8);
        for i in 0..8 {
            let v = Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.);
            for y in [47., 54.6] {
                s.light(DARK, point(p + v * 4.62, y), v, [1.5, 5.8], true);
            }
        }
    });
    s.post(PALE, p, &[(5.4, 61.4), (5.5, 62.4)], 8);
    s.post(LEAD, p, &[(4., 62.4), (3.6, 66.), (0.1, 81.4)], 8);
    for i in 0..8 {
        let q = p + Vec2::from_angle(TAU * i as f32 / 8.) * 4.4;
        s.post(WALL, q, &[(0.8, 61.6), (0.8, 64.4)], 6);
        s.steep(LEAD, q, [1., 64.4, 70.4], 6);
        s.post(GOLD, q, &[(0.05, 70.), (0.22, 70.5), (0.05, 71.)], 5);
    }
    if crowned {
        s.post(GOLD, p, &[(1.5, 71.4), (1.9, 73.)], 8);
        for i in 0..8 {
            let q = p + Vec2::from_angle(TAU * i as f32 / 8.) * 1.8;
            s.steep(GOLD, q, [0.3, 73., 74.], 4);
        }
    }
    s.post(GOLD, p, &[(0.1, 81.), (0.5, 81.7), (0.1, 82.2)], 6);
}

/// The shorter tower has the bells and, since 1592, a cap like a helmet with a lantern on it.
fn bell_tower(s: &mut Site, capped: bool) {
    let p = Vec2::new(-33.6, 8.4);
    s.with_finish(Finish::Brick, |s| {
        s.block(WALL, [p.x, p.y, 9.6, 9.6], 46., 53.);
        s.louvres(p, 4.85, [2., 1.5, 47., 4.6], true);
    });
    if !capped {
        s.steep(TILES, p, [7., 53., 65.], 4);
        return;
    }
    s.block(PALE, [p.x, p.y, 10.4, 10.4], 53., 53.8);
    s.post(LEAD, p, &[(3.7, 53.8), (3.6, 57.4)], 8);
    let dome = [
        (4., 57.4),
        (4.2, 59.),
        (3.6, 61.),
        (2., 62.6),
        (1.4, 63.),
        (1.3, 65.6),
        (1.7, 65.8),
        (0.1, 68.),
    ];
    s.post(LEAD, p, &dome, 8);
    for (x, z) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        let q = p + 4. * Vec2::new(x, z);
        s.post(PALE, q, &[(0.7, 53.8), (0.7, 55.6)], 6);
        s.post(LEAD, q, &[(1., 55.6), (0.9, 56.8), (0.1, 58.6)], 6);
    }
    cross(s, p, 67.8, 1.4);
}

/// The round-fronted porch of the 1750s.
fn porch(s: &mut Site) {
    let p = Vec2::new(-39., 0.);
    s.post(PALE, p, &[(4.4, 0.), (4.4, 6.6)], 6);
    s.post(
        COPPER,
        p,
        &[(4.9, 6.6), (3., 9.), (1., 10.4), (0.2, 12.)],
        6,
    );
    for i in 0..6 {
        let v = Vec2::from_angle(TAU * (i as f32 + 0.5) / 6.);
        if v.x < 0.2 {
            let c = if v.x < -0.95 { OAK } else { DARK };
            s.light(c, point(p + v * 3.86, LOW), v, [2.2, 4.4], false);
        }
    }
}

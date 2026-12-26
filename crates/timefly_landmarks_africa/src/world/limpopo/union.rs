//! The Union Buildings in Pretoria, by Herbert Baker: two long wings of sandstone joined by a curved
//! colonnade with a domed tower at each end, on terraces cut into the ridge. Nelson Mandela took his
//! oath as president here on 10 May 1994, and stands on the lawn in bronze with his arms wide open.
//!
//! `+z` is the front, toward the city.
use super::*;

const SAND: Colour = [214, 184, 142];
const PALE: Colour = [230, 208, 172];
const GRANITE_BASE: Colour = [158, 146, 132];
const TILE: Colour = [172, 92, 66];
const LEAD: Colour = [122, 142, 132];
const LAWN: Colour = [106, 142, 78];
const BRONZE: Colour = [124, 96, 66];
const NIGHT: Colour = [58, 62, 68];
/// The top of the walls over three floors on a basement.
const EAVES: f32 = 19.;
/// The colonnade's middle and the line its columns stand on.
const TURN: Vec2 = Vec2::new(0., -4.);
const BOW: f32 = 46.;

pub(super) fn offices(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        for side in [-1., 1.] {
            wing(s, side);
            tower(s, side);
        }
        colonnade(s);
        theatre(s);
        terraces(s);
    });
    if s.phase == Some("now") {
        s.with_finish(Finish::Timber, |s| statue(s, Vec2::new(0., 67.), LOW + 0.2));
    }
}

/// One wing: a long block round four courts, with a porch of columns toward the city and a
/// pavilion at its far end.
fn wing(s: &mut Site, side: f32) {
    let x = side * 92.;
    for (at, high) in [
        ([x, -21., 71., 13.], EAVES),
        ([x, 13., 71., 14.], EAVES),
        ([side * 62., -4., 11., 22.], EAVES),
        ([x, -4., 12., 22.], EAVES),
        ([side * 122., -4., 11., 22.], EAVES),
        ([side * 134., -4.5, 14., 67.], EAVES + 1.4),
    ] {
        let [px, pz, l, w] = at;
        s.block(GRANITE_BASE, [px, pz, l + 0.8, w + 0.8], -4., 3.4);
        s.block(SAND, at, 3.4, high);
        s.block(PALE, [px, pz, l + 1.4, w + 1.4], high, high + 0.9);
        let ridge = if l > w {
            [l - 0.6 * w, 0.4]
        } else {
            [0.4, w - 0.6 * l]
        };
        s.taper(
            TILE,
            [px, pz, l + 1., w + 1.],
            high + 0.9,
            high + 5.4,
            ridge,
        );
    }
    windows(s, side);
    // The porch: a block standing forward with a balcony of columns.
    s.block(GRANITE_BASE, [x, 24.5, 18., 10.], -4., 3.4);
    s.block(SAND, [x, 22.4, 17., 6.], 3.4, EAVES);
    s.block(SAND, [x, 26., 17., 6.], 3.4, 9.);
    for i in 0..s.steps(6, 4, 2) {
        let n = s.steps(6, 4, 2) as f32 - 1.;
        let q = Vec2::new(x - 7.4 + 14.8 * i as f32 / n, 28.);
        s.post(
            PALE,
            q,
            &[(0.7, 9.), (0.58, EAVES - 0.6)],
            s.steps(10, 7, 4),
        );
    }
    s.block(PALE, [x, 25.6, 18.4, 7.4], EAVES - 0.6, EAVES + 1.);
    s.taper(
        TILE,
        [x, 24.6, 18.6, 9.4],
        EAVES + 1.,
        EAVES + 5.,
        [12., 0.4],
    );
}

/// Three rows of windows along the front and back, the lowest arched.
fn windows(s: &mut Site, side: f32) {
    if !s.near() {
        return;
    }
    let n = s.steps(17, 9, 0);
    for i in 0..n {
        let x = side * (59.5 + 66. * (i as f32 + 0.5) / n as f32);
        for (z, out) in [(20.05, Vec2::Y), (-27.55, Vec2::NEG_Y)] {
            if out.y > 0. && (x.abs() - 92.).abs() < 9.6 {
                continue;
            }
            s.panel(NIGHT, Vec2::new(x, z), out, [2., 3.6], 4.2);
            for y in [11., 15.8] {
                pane(s, NIGHT, Vec3::new(x, y, z), out, [1.7, 2.8]);
            }
        }
    }
    // The ends of the pavilions that look over the city.
    for (x, z) in [(51., 30.05), (134., 29.05)] {
        for u in [-3.4, 0., 3.4] {
            s.panel(NIGHT, Vec2::new(side * x + u, z), Vec2::Y, [2., 3.6], 4.2);
            for y in [11., 15.8] {
                let at = Vec3::new(side * x + u, y, z);
                pane(s, NIGHT, at, Vec2::Y, [1.7, 2.8]);
            }
        }
    }
    for i in 0..s.steps(14, 7, 0) {
        let z = -36. + 63. * (i as f32 + 0.5) / s.steps(14, 7, 1) as f32;
        for y in [6., 11., 16.] {
            let at = Vec3::new(side * 141.05, y, z);
            pane(s, NIGHT, at, Vec2::X * side, [1.7, 2.6]);
        }
    }
}

/// A tower at the end of the colonnade: square, then an open lantern with a dome, and Atlas on top.
fn tower(s: &mut Site, side: f32) {
    let p = Vec2::new(side * 51., -3.);
    s.block(GRANITE_BASE, [p.x, p.y, 13., 68.], -4., 3.4);
    s.block(SAND, [p.x, p.y, 12.4, 66.], 3.4, EAVES + 1.);
    s.taper(
        TILE,
        [p.x, p.y, 13., 67.],
        EAVES + 1.,
        EAVES + 5.,
        [0.4, 60.],
    );
    s.block(SAND, [p.x, p.y + 4., 12., 12.], EAVES, 34.);
    s.block(PALE, [p.x, p.y + 4., 13.2, 13.2], 34., 35.2);
    let q = Vec2::new(p.x, p.y + 4.);
    if s.near() {
        for out in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
            s.panel(NIGHT, q + out * 6.02, out, [3.4, 8.], 24.);
        }
    }
    let n = s.steps(8, 8, 4);
    for i in 0..n {
        let c = q + radial(i, n) * 4.6;
        s.post(PALE, c, &[(0.62, 35.2), (0.52, 43.)], s.steps(8, 6, 4));
    }
    let round = s.steps(20, 12, 8);
    s.post(SAND, q, &[(2.6, 35.2), (2.6, 43.)], round);
    s.post(PALE, q, &[(5.6, 43.), (5.6, 44.2)], round);
    s.post(
        LEAD,
        q,
        &[
            (5., 44.2),
            (4.7, 46.6),
            (3.6, 49.),
            (1.8, 50.7),
            (0.9, 51.2),
        ],
        round,
    );
    s.post(PALE, q, &[(0.9, 51.), (0.7, 53.4)], n);
    s.post(BRONZE, q, &[(0.3, 53.4), (0.45, 55.4), (0.3, 56.4)], n);
    s.post(
        BRONZE,
        q,
        &[(0.2, 56.3), (0.9, 57.1), (0.9, 57.7), (0., 58.5)],
        n,
    );
}

/// Two rows of paired columns on a bow between the towers, under one curved roof.
fn colonnade(s: &mut Site) {
    let n = s.steps(28, 16, 8);
    let on = |k: f32, r: f32| {
        let a = std::f32::consts::PI * (1. + k / n as f32);
        TURN + Vec2::from_angle(a) * r
    };
    for k in 0..n {
        let i = k as f32;
        let (a, b) = (on(i, BOW), on(i + 1., BOW));
        segment(&mut s.m, GRANITE_BASE, a, b, -4., 3.4, 14.);
        segment(&mut s.m, PALE, a, b, 15., 17., 13.);
        segment(&mut s.m, TILE, a, b, 17., 18.2, 10.);
        segment(&mut s.m, TILE, a, b, 18.2, 19.4, 5.);
        // Offices behind, with doors.
        let (u, v) = (on(i, BOW + 6.), on(i + 1., BOW + 6.));
        segment(&mut s.m, SAND, u, v, 3.4, 15., 3.);
        if s.near() {
            for r in [BOW - 5.2, BOW - 4.] {
                s.post(
                    PALE,
                    on(i + 0.5, r),
                    &[(0.55, 3.4), (0.46, 15.)],
                    s.steps(9, 6, 4),
                );
            }
            let out = (TURN - on(i + 0.5, BOW)).normalize();
            let at = on(i + 0.5, BOW + 4.45);
            s.panel(NIGHT, at, out, [1.8, 4.6], 3.4);
        }
    }
}

/// The open-air theatre in the old quarry: rings of stone seats down to a stage with a domed stand
/// where Mercury flies.
fn theatre(s: &mut Site) {
    let n = s.steps(24, 14, 8);
    for (i, r) in [36., 31., 26., 21., 16.]
        .into_iter()
        .enumerate()
        .take(s.steps(5, 5, 3))
    {
        for k in 0..n {
            let on = |k: usize| {
                let a = std::f32::consts::PI * (1. + k as f32 / n as f32);
                TURN + Vec2::from_angle(a) * r
            };
            let y = 3.4 - 0.55 * i as f32;
            segment(&mut s.m, PALE, on(k), on(k + 1), -2., y, 4.9);
        }
    }
    s.block(GRANITE_BASE, [0., 14., 89., 32.], -3., LOW);
    let ring: Vec<Vec2> = (0..n)
        .map(|k| TURN + Vec2::from_angle(std::f32::consts::TAU * k as f32 / n as f32) * 14.2)
        .collect();
    s.polygon(PALE, &ring, -2., LOW + 0.03);
    let p = Vec2::new(0., -2.);
    s.block(PALE, [p.x, p.y, 6.4, 6.4], 0., 1.4);
    for i in 0..6 {
        let q = p + radial(i, 6) * 2.3;
        s.post(PALE, q, &[(0.3, 1.4), (0.26, 5.)], s.steps(8, 5, 4));
    }
    let round = s.steps(16, 10, 6);
    s.post(PALE, p, &[(2.8, 5.), (2.8, 5.6)], round);
    s.cupola(LEAD, p, 5.6, 2.5, 1.9);
    s.post(BRONZE, p, &[(0.25, 7.4), (0.3, 8.6), (0.12, 9.6)], 5);
}

/// The gardens' terraces before the buildings, held by walls of the ridge's own stone.
fn terraces(s: &mut Site) {
    s.block(GRANITE_BASE, [0., 44., 288., 28.], -8., LOW - 0.1);
    s.block(LAWN, [-76., 44., 128., 24.], LOW - 0.1, LOW);
    s.block(LAWN, [76., 44., 128., 24.], LOW - 0.1, LOW);
    s.block(GRANITE_BASE, [0., 67., 120., 20.], -14., LOW - 0.1);
    s.block(LAWN, [0., 67., 116., 17.], LOW - 0.1, LOW);
    for i in 0..s.steps(20, 12, 6) {
        let n = s.steps(20, 12, 6) as f32;
        let x = -136. + 272. * (i as f32 + 0.5) / n;
        if x.abs() > 14. {
            s.tree(Vec2::new(x, 53.), LOW, 3.4 + 1.8 * spread(i));
        }
    }
}

/// A man nine metres tall in a loose shirt, his arms spread to everyone.
fn statue(s: &mut Site, p: Vec2, lo: f32) {
    let [x, z] = p.to_array();
    s.block(GRANITE_BASE, [x, z, 5., 4.4], lo - 0.4, lo + 1.);
    let y = lo + 1.;
    let n = s.steps(12, 8, 5);
    for (side, step) in [(-1., 0.5), (1., -0.4)] {
        let q = Vec2::new(x + 0.62 * side, z + step);
        s.post(BRONZE, q, &[(0.5, y), (0.44, y + 2.), (0.62, y + 4.2)], n);
        s.block(BRONZE, [q.x, q.y + 0.35, 0.8, 1.7], y, y + 0.4);
    }
    s.post(
        BRONZE,
        p,
        &[
            (1.2, y + 3.5),
            (1.12, y + 4.6),
            (1.3, y + 6.3),
            (1.1, y + 7.),
            (0.42, y + 7.4),
            (0.4, y + 7.7),
        ],
        n,
    );
    s.post(
        BRONZE,
        p,
        &[
            (0.38, y + 7.6),
            (0.62, y + 8.),
            (0.64, y + 8.5),
            (0.4, y + 8.95),
            (0., y + 9.05),
        ],
        n,
    );
    for side in [-1., 1.] {
        let shoulder = Vec3::new(x + 1.05 * side, y + 6.6, z);
        let elbow = Vec3::new(x + 2.7 * side, y + 6.3, z + 0.5);
        let hand = Vec3::new(x + 4.2 * side, y + 6.9, z + 1.1);
        s.rod(BRONZE, shoulder, elbow, 0.46);
        s.rod(BRONZE, elbow, hand, 0.34);
        s.rod(BRONZE, hand, hand + Vec3::new(0.55 * side, 0.25, 0.2), 0.24);
    }
}

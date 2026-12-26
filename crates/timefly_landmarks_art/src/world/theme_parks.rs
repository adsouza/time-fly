//! Static park landmarks, centered on a ride, entrance or roof.
use super::parks::grove;
use super::*;
const SAND: Colour = [193, 156, 108];
const SILVER: Colour = [202, 211, 218];
const OCHRE: Colour = [159, 107, 65];
const ROCK: Colour = [103, 85, 74];

// Each crag has sloping bands with a shared irregular edge. The summit
// can lean away from its base. Fit collision strips to the bands.
fn crag(s: &mut Site, [x, z, r, h]: [f32; 4], drift: Vec2, snow: bool) {
    let n = s.steps(26, 16, 10);
    let origin = Vec2::new(x, z);
    let crater = !snow && h > 40.;
    let layers = [
        (1., 0.),
        (0.86, 0.26),
        (0.56, 0.55),
        (0.32, 0.78),
        (if crater { 0.23 } else { 0.09 }, 1.),
    ];
    let ring = |i: usize, j: usize| {
        let a = radial(i % n, n);
        let (radius, y) = layers[j];
        let rough = ((i % n * 37 + j * 13) % 23) as f32 / 23.;
        let height = match j {
            0 => 0.,
            4 if snow => 0.95 + 0.046 * a.x,
            4 if crater => 0.95 + 0.065 * a.x + 0.06 * (rough - 0.5),
            _ => y + 0.16 * (rough - 0.5),
        };
        point(
            origin + drift * y + a * r * radius * (0.76 + 0.3 * rough),
            height * h,
        )
    };
    for j in 0..4 {
        for i in 0..n {
            let a = ring(i, j);
            let b = ring(i + 1, j);
            let c = ring(i + 1, j + 1);
            let d = ring(i, j + 1);
            let colour = if snow && (j >= 2 || (j == 1 && i % 4 == 0)) {
                WHITE
            } else if snow {
                [STONE, GREY_ROCK, ROCK][i % 3]
            } else {
                [ROCK, OXIDE, OCHRE][(i + j) % 3]
            };
            let out = point(radial(i, n), 0.25);
            face(s.m.part(colour), &[a, d, c], out);
            face(s.m.part(colour), &[a, c, b], out);
            if j == 3 {
                let cap = if crater { ROCK } else { colour };
                let y = if crater { h * 0.82 } else { h };
                face(s.m.part(cap), &[c, d, point(origin + drift, y)], Vec3::Y);
                if crater {
                    let mid = (c + d) * 0.5;
                    let floor = h * 0.82;
                    s.m.collide(
                        mid.with_y((floor + mid.y) * 0.5),
                        Vec3::new(4., mid.y - floor, 4.),
                    );
                }
            }
        }
        let (r0, y0) = layers[j];
        let (r1, y1) = layers[j + 1];
        let y1 = if crater && j == 3 { 0.82 } else { y1 };
        let radius = r * 0.45 * (r0 + r1);
        let centre = origin + drift * (y0 + y1) * 0.5;
        for i in -2..=2 {
            let dx = i as f32 * 0.4 * radius;
            s.m.collide(
                point(centre + Vec2::X * dx, h * (y0 + y1) * 0.5),
                Vec3::new(
                    radius * 0.4,
                    h * (y1 - y0),
                    2. * (radius * radius - dx * dx).sqrt(),
                ),
            );
        }
    }
}
const GREY_ROCK: Colour = [122, 121, 117];
const OXIDE: Colour = [128, 71, 47];

pub(super) fn disneyland_matterhorn(s: &mut Site) {
    s.turn(WATER, [0., 0.], &[(43., 0.), (43., 0.65)]);
    crag(s, [0., -4., 34., 45.], Vec2::new(6., -2.), true);
    for (x, z, r, h) in [
        (-23., 2., 16., 22.),
        (11., 19., 15., 18.),
        (23., -6., 14., 29.),
        (-11., -25., 16., 26.),
    ] {
        crag(s, [x, z, r, h], Vec2::new(-x, -z) * 0.16, true);
    }
    // Twin runouts over the splash pools and two visible tunnel mouths.
    for sign in [-1., 1.] {
        let via = |t: f32| {
            Vec3::new(
                sign * (12. + 24. * (PI * t).sin()),
                2. + 4. * t,
                29. - 48. * t,
            )
        };
        let n = s.steps(32, 16, 8);
        for i in 0..n {
            let a = via(i as f32 / n as f32);
            let b = via((i + 1) as f32 / n as f32);
            s.beam(TILE, a, b, 0.87);
            if s.near() && i % 4 == 0 {
                s.beam(STONE, a.with_y(0.), a, 0.6);
            }
        }
        s.block(DARK, [sign * 12., 28., 5., 3.], 1., 6.);
        s.taper(STONE, [sign * 12., 28., 8., 5.], 6., 10., [4., 1.]);
        grove(
            s,
            6,
            |u| [sign * (28. + u * 18.), 12. + 15. * (u * PI).sin()],
            0.,
            8.,
        );
    }
    s.range([SAND, RED], [0., 38., 34., 10.], 6., 4.);
    for x in [-13., 13.] {
        s.block(TILE, [x, 43., 3., 0.3], 0., 4.);
    }
}

// Subdivide the octahedron on the unit sphere. Each final triangle has
// a raised centre to make three differently lit facets.
fn panel(s: &mut Site, [a, b, c]: [Vec3; 3], depth: usize) {
    if depth > 0 {
        let ab = (a + b).normalize();
        let bc = (b + c).normalize();
        let ca = (c + a).normalize();
        for tri in [[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]] {
            panel(s, tri, depth - 1);
        }
        return;
    }
    let centre = Vec3::Y * 29.5;
    let d = (a + b + c).normalize();
    let raised = centre + d * 25.7;
    for (x, y) in [(a, b), (b, c), (c, a)] {
        face(
            s.m.part(SILVER),
            &[centre + x * 25., centre + y * 25., raised],
            d,
        );
    }
}

pub(super) fn epcot_sphere(s: &mut Site) {
    for i in 0..4 {
        for pole in [Vec3::Y, Vec3::NEG_Y] {
            panel(
                s,
                [point(radial(i, 4), 0.), point(radial(i + 1, 4), 0.), pole],
                s.steps(4, 3, 2),
            );
        }
    }
    // Stack strips rather than boxing the entire sphere down to the plaza.
    for i in 0..16 {
        let y = (i as f32 - 7.5) * 3.125;
        let r = (625. - y * y).sqrt();
        for j in -3..=3 {
            let x = j as f32 * r / 3.5;
            s.m.collide(
                Vec3::new(x, y + 29.5, 0.),
                Vec3::new(r / 3.5, 3.125, 2. * (r * r - x * x).sqrt()),
            );
        }
    }
    for i in 0..6 {
        let dir = radial(i, 6);
        s.loft(
            WHITE,
            point(dir * 19., 0.),
            point(dir * 17., 14.),
            Vec2::new(3.6, 3.6),
        );
    }
    s.block([185, 185, 173], [0., 0., 80., 94.], 0., 0.65);
    s.block([99, 114, 130], [0., -23., 46., 25.], 0., 7.);
    s.roundel(WATER, [0., 37.], &[(8., 0.65), (8., 1.2)]);
    for i in 0..3 {
        let p = radial(i, 3);
        s.loft(
            [148, 206, 211],
            point(Vec2::new(0., 37.) + p * 1.4, 1.),
            point(Vec2::new(0., 37.) + p * 3., 6.),
            Vec2::splat(1.),
        );
    }
    for sign in [-1., 1.] {
        grove(s, 5, |t| [sign * 32., t * 54. - 17.], 0.65, 9.);
    }
}

pub(super) fn islands_coaster(s: &mut Site) {
    const GREEN: Colour = [110, 161, 51];
    s.block(WATER, [-14., 7., 135., 93.], 0., 0.7);
    s.range([GREY_ROCK, TILE], [-65., -46., 61., 21.], 10., 3.);
    // A closed spline preserves tangent continuity through the paired
    // inversions, the vertical loop and the banked return to the station.
    let route = [
        [-84., 6., -45.],
        [-45., 6., -45.],
        [-10., 21., -39.],
        [17., 32., -30.],
        [53., 4., -21.],
        [72., 9., -7.],
        [70., 25., -1.],
        [57., 27., 1.],
        [50., 17., 7.],
        [55., 11., 18.],
        [62., 20., 26.],
        [76., 26., 26.],
        [87., 14., 20.],
        [72., 3., 20.],
        [33., 4., 18.],
        [9., 4., 18.],
        [-5., 14., 17.],
        [-2., 26., 14.],
        [10., 30., 11.],
        [22., 20., 8.],
        [18., 7., 6.],
        [4., 4., 4.],
        [-39., 6., 1.],
        [-63., 23., 10.],
        [-53., 14., 35.],
        [-19., 6., 41.],
        [4., 14., 49.],
        [27., 9., 39.],
        [13., 5., 31.],
        [-32., 10., 28.],
        [-76., 15., 30.],
        [-93., 6., 2.],
        [-94., 6., -29.],
    ]
    .map(Vec3::from_array);
    let n = s.steps(8, 5, 3);
    let len = route.len();
    for i in 0..len {
        let a = route[(i + len - 1) % len];
        let b = route[i];
        let c = route[(i + 1) % len];
        let d = route[(i + 2) % len];
        let along = |j: usize| {
            let t = j as f32 / n as f32;
            b.lerp(c, t * t * (3. - 2. * t))
                + ((c - a) * (1. - t) - (d - b) * t) * t * (1. - t) * 0.5
        };
        for j in 0..n {
            let p = along(j);
            let q = along(j + 1);
            if i == 1 || i == 2 {
                s.beam(GREY_ROCK, p, q, 2.2);
            } else {
                s.beam(GREEN, p, q, 0.84);
                if s.full() {
                    s.rod(GREEN, p + Vec3::Y * 0.87, q + Vec3::Y * 0.87, 0.28);
                }
            }
        }
        if !matches!(i, 0 | 7 | 11 | 16..=19) {
            let foot = b.with_y(0.);
            s.beam(TILE, foot, b, 0.68);
            if b.y > 15. {
                s.beam(TILE, foot + Vec3::Z * 7., b, 0.6);
            }
        }
    }
    for x in [-5., 22.] {
        s.beam(
            TILE,
            Vec3::new(x, 0., -3.),
            Vec3::new(
                x,
                if x < 0. { 14. } else { 20. },
                if x < 0. { 17. } else { 8. },
            ),
            0.8,
        );
    }
}

pub(super) fn disneysea_volcano(s: &mut Site) {
    crag(s, [0., -38., 56., 50.], Vec2::new(7., -6.), false);
    let lagoon = Vec2::new(0., 27.);
    s.turn(WATER, lagoon.into(), &[(57., 0.), (57., 0.77)]);
    for i in 0..16 {
        if i == 4 || i == 5 || i == 12 {
            continue;
        }
        let d = radial(i, 16);
        let p = lagoon + d * 53.;
        crag(s, [p.x, p.y, 19., 12. + (i % 5) as f32 * 3.], d * 3., false);
    }
    // Shoreline walkways and industrial gantries within the caldera.
    s.ring(STONE, lagoon, [33., 40.], 0., 3.);
    s.block(OCHRE, [16., 34., 26., 7.], 0., 2.);
    for x in [-38., 38.] {
        s.roundel(ROCK, [x, 28.], &[(6., 0.), (6., 9.), (4., 11.), (4., 18.)]);
        s.dome_on([152, 106, 60], [x, 28.], 18., 5., 4.);
    }
    for x in [-32., 32.] {
        s.block(TILE, [x, 62., 3., 4.], 0., 14.);
        s.beam(OCHRE, Vec3::new(x, 14., 62.), Vec3::new(0., 9., 62.), 1.);
    }
    s.block(TILE, [0., 62., 73., 6.], 6., 8.);
}

pub(super) fn efteling_entrance(s: &mut Site) {
    let straw = [154, 113, 65];
    // Five sweeping thatch peaks share low valleys and a rear ridge.
    let tips = [
        (-60., 8.),
        (-49., 24.),
        (-35., 9.),
        (-23., 32.),
        (-12., 10.),
        (0., 43.),
        (12., 10.),
        (23., 32.),
        (35., 9.),
        (49., 24.),
        (60., 8.),
    ];
    let n = s.steps(7, 4, 2);
    for (i, pair) in tips.windows(2).enumerate() {
        let [(x0, y0), (x1, y1)] = [pair[0], pair[1]];
        let roof = |t: f32, v: f32| {
            let x = x0 + (x1 - x0) * t;
            let f = if i % 2 == 0 {
                t * t
            } else {
                1. - (1. - t) * (1. - t)
            };
            let y = y0 + (y1 - y0) * f;
            Vec3::new(
                x * (1. - v * 0.14),
                7. + (y - 7.) * (1. - v).powi(2) + 8. * (PI * v).sin(),
                22. + y * 0.24 - 53. * v,
            )
        };
        s.shell(straw, n, n, roof);
        for j in 0..n {
            let a = j as f32 / n as f32;
            let b = (j + 1) as f32 / n as f32;
            s.beam(OCHRE, roof(a, 0.), roof(b, 0.), 0.9);
            s.beam(ROCK, roof(0., a), roof(0., b), 0.52);
        }
        if i % 2 == 0 {
            let p = roof(0., 0.);
            s.beam(ROCK, p.with_y(0.), p, 1.);
        }
    }
    for sign in [-1., 1.] {
        s.block(BRICK, [sign * 39., -1., 29., 38.], 0., 7.);
        s.block(OCHRE, [sign * 14., -6., 5., 40.], 0., 7.);
        s.colonnade(ROCK, [sign * 34., -25., 42.], 0., 7., 6, 1.);
    }
}

pub(super) fn tivoli_flyer(s: &mut Site) {
    let blue = [45, 78, 123];
    let gold = castles::GOLD;
    s.turn(GRASS, [0., 0.], &[(24., 0.), (24., 0.65)]);
    s.turn(
        blue,
        [0., 0.],
        &[
            (10., 0.65),
            (10., 2.),
            (5., 3.),
            (2., 9.),
            (1.2, 74.),
            (2.7, 76.),
            (0.9, 78.),
        ],
    );
    for j in 0..10 {
        let y = 9. + j as f32 * 6.;
        s.roundel(gold, [0., 0.], &[(2.1, y), (2.1, y + 0.6)]);
    }
    s.turn(RED, [0., 0.], &[(2., 61.), (7., 64.), (7., 66.), (2., 68.)]);
    s.ring(gold, Vec2::ZERO, [8.6, 9.], 64., 64.6);
    for i in 0..12 {
        let dir = radial(i, 12);
        let hub = point(dir * 5., 65.);
        let end = point(dir * 10., 64.);
        let seat = point(dir * 17., 51.);
        s.beam(gold, hub, end, 0.36);
        for sign in [-1., 1.] {
            let offset = point(dir.perp() * sign * 0.65, 0.);
            s.rod(DARK, end + offset, seat + offset, 0.09);
        }
        s.block(RED, [seat.x, seat.z, 1.8, 1.8], 50., 51.3);
    }
    for i in 0..8 {
        let ray = Vec2::from_angle(PI * i as f32 / 4.) * 3.;
        s.beam(gold, Vec3::Y * 78., Vec3::Y * 78. + ray.extend(0.), 0.44);
    }
    grove(
        s,
        14,
        |t| (Vec2::from_angle(t * TAU) * 20.).to_array(),
        0.65,
        10.,
    );
}

pub(super) fn ferrari_world(s: &mut Site) {
    let red = [199, 36, 40];
    let n = s.steps(114, 72, 36);
    // The roof fans into three tapered arms. Model the open funnel with
    // its own inner wall instead of capping the whole building with a disc.
    let at = |t: f32, u: f32| {
        let theta = TAU * t;
        let wing = (0.5 + 0.5 * (3. * theta).cos()).powi(5);
        let r = 48. + u * (108. + 221. * wing);
        let y = 8. + 38. * (1. - (-0.033 * (r - 48.)).exp())
            - 0.055 * (r - 148.).max(0.)
            - 17. * u.powi(6);
        point(Vec2::from_angle(theta) * r, y)
    };
    s.shell(red, n, 12, at);
    s.shell(GLASS, n, 1, |t, u| at(t, 0.).with_y(u * 8.));
    s.shell(GLASS, n, 1, |t, u| {
        let p = at(t, 11. / 12.);
        p.with_y(p.y * u)
    });
    for j in 0..n {
        let a = j as f32 / n as f32;
        let b = (j + 1) as f32 / n as f32;
        s.beam(SILVER, at(a, 1.), at(b, 1.), 1.2);
        if j % 2 == 0 {
            let p = at(a, 11. / 12.);
            s.beam(WHITE, p.with_y(0.), p, 1.6);
        }
    }
    for i in 0..3 {
        let t = i as f32 / 3.;
        for sign in [-1., 1.] {
            for j in 0..12 {
                let p = |k: usize| at(t + sign * 0.013, k as f32 / 12.) + Vec3::Y * 0.6;
                s.rod([144, 29, 32], p(j), p(j + 1), 0.95);
            }
        }
    }
    s.turn(PALE, [0., 0.], &[(47., 0.), (47., 0.7)]);
}

pub(super) fn lotte_adventure(s: &mut Site) {
    s.block([194, 176, 153], [0., 0., 248., 164.], 0., 20.);
    for y in [7., 14.] {
        s.block(GLASS, [0., 0., 249., 165.], y, y + 3.);
    }
    s.block(WHITE, [0., 0., 255., 172.], 20., 22.);
    let roof = |t: f32, u: f32| {
        Vec3::new(
            218. * (t - 0.5),
            22. + 32. * (PI * u).sin(),
            -64. * (PI * u).cos(),
        )
    };
    let n = s.steps(24, 16, 10);
    s.shell([90, 141, 153], 8, n, roof);
    for t in [0., 1.] {
        s.shell(GLASS, n, 1, |u, v| {
            let p = roof(t, u);
            p.with_y(22. + (p.y - 22.) * v)
        });
    }
    let ribs = s.steps(22, 14, 8);
    for i in 0..=ribs {
        for j in 0..n {
            let p = |k: usize| roof(i as f32 / ribs as f32, k as f32 / n as f32);
            s.rod(WHITE, p(j), p(j + 1), 0.84);
        }
    }
    for i in 1..n {
        let u = i as f32 / n as f32;
        s.rod(SILVER, roof(0., u), roof(1., u), 0.42);
    }
    for x in [-104., 104.] {
        s.block(PALE, [x, 73., 34., 28.], 0., 28.);
        s.taper([101, 128, 141], [x, 73., 36., 30.], 28., 36., [24., 2.]);
    }
}

//! College courts, belfries and modern university ensembles.
use super::*;
use super::{campuses::SAND, stations::clock};
const GREY: Colour = [100, 101, 94];

pub(super) fn kings_cambridge(s: &mut Site) {
    // Buttresses and full-height traceried windows alternate along the chapel.
    s.block(PALE, [0., -40., 86., 15.], 0., 28.);
    s.taper(TILE, [0., -40., 86., 15.], 28., 30., [86., 0.5]);
    for sign in [-1., 1.] {
        for i in 0..=12 {
            let x = -42. + 7. * i as f32;
            let z = -40. + sign * 8.;
            s.taper(PALE, [x, z, 1.6, 6.], 0., 29., [1., 1.6]);
            s.roundel(SAND, [x, z], &[(0.8, 29.), (0., 33.)]);
            if i < 12 && s.near() {
                s.block(GLASS, [x + 3.5, z, 5., 1.1], 8., 25.);
                if s.full() {
                    for dx in [2., 3.5, 5.] {
                        s.block(PALE, [x + dx, z + sign * 0.6, 0.26, 0.35], 8., 25.);
                    }
                }
            }
        }
        for z in [-47., -33.] {
            s.roundel(
                SAND,
                [42. * sign, z],
                &[(2.3, 0.), (2.3, 31.), (2.6, 33.), (1.5, 38.), (0., 44.)],
            );
        }
    }
    if s.phase == Some("chapel") {
        return;
    }
    s.block(GRASS, [0., 8., 68., 65.], 0., 0.67);
    for z in [-14., 29.] {
        s.range([PALE, GREY], [-42., z, 15., 36.], 16., 4.);
    }
    s.block(PALE, [-42., 7.5, 17., 12.], 7., 19.);
    s.taper(GREY, [-42., 7.5, 18., 12.], 19., 23., [12., 0.4]);
    if s.phase.is_some() {
        return;
    }
    s.range([SAND, GREY], [0., 46., 73., 13.], 15., 3.);
    for z in [-14., 29.] {
        s.block(PALE, [41., z, 3., 35.], 0., 7.);
        for j in 0..6 {
            s.block(SAND, [41., z + j as f32 * 6. - 15., 4., 1.], 0., 9.);
        }
    }
    s.block(SAND, [41., 7.5, 9., 13.], 6., 15.);
    s.pinnacles(PALE, [41., 7.5], 9., 14., 8.);
    s.turn(
        PALE,
        [0., 8.],
        &[(5., 0.67), (5., 1.7), (1., 2.), (0.65, 7.)],
    );
}

pub(super) fn princeton_college(s: &mut Site) {
    let walls = [[144, 124, 103], TILE];
    s.block(GRASS, [-6., 0., 84., 70.], 0., 0.7);
    for z in [-38., 37.] {
        s.range(walls, [-5., z, 100., 14.], 13., 7.);
    }
    for x in [-48., 4., 41.] {
        s.range(walls, [x, 0., 14., 61.], 13., 6.);
    }
    s.range(walls, [-22., -36., 39., 19.], 19., 10.);
    for x in [-45., -8., 38.] {
        for z in [-39., 40.] {
            s.block(SAND, [x, z, 3., 3.], 11., 23.);
        }
    }
    // Cleveland Tower's belfry has a pierced parapet and four tall corner piers.
    let p = [49., 36.];
    s.block(walls[0], [49., 36., 13., 13.], 0., 50.);
    for y in [19., 33., 48., 50.] {
        s.block(PALE, [49., 36., 14., 14.], y, y + 0.65);
    }
    for dx in [-6., 6.] {
        for dz in [-6., 6.] {
            s.block(SAND, [49. + dx, 36. + dz, 2., 2.], 0., 52.);
        }
    }
    s.pinnacles(PALE, p, 12., 51., 5.);
    for sign in [-1., 1.] {
        for u in [-2., 2.] {
            s.block(DARK, [49. + u, 36. + 6.5 * sign, 2.9, 0.3], 36., 46.);
            s.block(DARK, [49. + 6.5 * sign, 36. + u, 0.3, 2.9], 36., 46.);
        }
        for i in 0..6 {
            let d = i as f32 * 2. - 5.;
            s.block(SAND, [49. + d, 36. + sign * 6., 1., 1.], 50., 52.);
            s.block(SAND, [49. + sign * 6., 36. + d, 1., 1.], 50., 52.);
        }
    }
}

pub(super) fn moscow_university(s: &mut Site) {
    let ivory = [214, 199, 174];
    for sign in [-1., 1.] {
        s.block(ivory, [sign * 145., 0., 170., 46.], 0., 63.);
        if s.near() {
            for i in 0..26 {
                let x = sign * (67. + i as f32 * 6.);
                s.block(GREY, [x, 0., 2., 46.4], 6., 59.);
                if i > 11 {
                    for z in [-121., 121.] {
                        s.block(GREY, [x, z, 2., 26.4], 4., 34.);
                    }
                }
            }
        }
        for dir in [-1., 1.] {
            s.block(ivory, [sign * 145., dir * 65., 37., 120.], 0., 48.);
            s.block(ivory, [sign * 187., dir * 121., 115., 26.], 0., 38.);
            s.block(SAND, [sign * 221., dir * 121., 27., 26.8], 0., 55.);
            s.taper(RED, [sign * 221., dir * 121., 28., 28.], 55., 67., [4., 4.]);
        }
        let x = sign * 128.;
        s.block(ivory, [x, 0., 51., 52.], 0., 84.);
        s.block(SAND, [x, 0., 33., 33.], 84., 103.);
        clock(s, x, 16.6, 93., 5.);
        s.taper(RED, [x, 0., 35., 35.], 103., 113., [9., 9.]);
        s.roundel(castles::GOLD, [x, 0.], &[(2.5, 113.), (0., 126.)]);
    }
    for (w, d, lo, hi) in [
        (173., 110., 0., 48.),
        (112., 86., 48., 94.),
        (79., 74., 94., 150.),
        (59., 56., 150., 171.),
        (36., 34., 171., 184.),
    ] {
        s.block(ivory, [0., 0., w, d], lo, hi);
        s.block(SAND, [0., 0., w + 3., d + 3.], hi - 3., hi + 0.3);
        if s.near() {
            for i in 1..(w / 6.) as usize {
                for sign in [-1., 1.] {
                    s.block(
                        GREY,
                        [6. * i as f32 - w * 0.5, sign * d * 0.5, 2., 1.],
                        lo + 3.,
                        hi - 4.,
                    );
                }
            }
        }
    }
    s.taper(RED, [0., 0., 36., 36.], 184., 198., [9., 9.]);
    s.turn(SAND, [0., 0.], &[(5., 198.), (1., 230.), (2., 234.)]);
    for i in 0..5 {
        let v = Vec2::from_angle(TAU * i as f32 / 5. + PI / 2.);
        s.beam(
            castles::GOLD,
            Vec3::new(0., 234., 0.),
            (v * 6. + Vec2::new(0., 234.)).extend(0.),
            1.6,
        );
    }
}

pub(super) fn caracas_aula(s: &mut Site) {
    // Fan-shaped auditorium with folding perimeter walls, radial ribs and
    // the sheltered pedestrian route through the Plaza Cubierta.
    let centre = Vec2::new(-26., -34.);
    let n = s.steps(30, 18, 10);
    let edge = |t: f32| centre + Vec2::from_angle(0.39 + 2.36 * t) * 48.;
    let mut plan = vec![centre];
    plan.extend((0..=n).map(|i| edge(i as f32 / n as f32)));
    s.polygon([171, 137, 104], &plan, 0., 14.);
    s.shell(GLASS, n, 1, |u, v| point(edge(u), 14. + v * 2.));
    for end in [0., 1.] {
        s.shell(STONE, 5, 1, |u, v| {
            point(
                centre.lerp(edge(end), u),
                14. + v * (6. * (PI * u).sin() + 2. * u),
            )
        });
    }
    s.shell(WHITE, n, 5, |u, v| {
        point(centre.lerp(edge(u), v), 14. + 6. * (PI * v).sin() + 2. * v)
    });
    for i in 0..=12 {
        let p = edge(i as f32 / 12.);
        s.beam(STONE, point(p, 0.), point(p, 16.), 0.72);
        for j in 0..6 {
            let q = |t: f32| point(centre.lerp(p, t), 14.3 + 6. * (PI * t).sin() + 2. * t);
            s.rod(STONE, q(j as f32 / 6.), q((j + 1) as f32 / 6.), 0.44);
        }
    }
    for z in [-43., -9., 25.] {
        s.block(PALE, [39., z, 55., 32.], 5.9, 6.9);
        for x in [16., 38., 62.] {
            s.block(STONE, [x, z, 1., 1.], 0., 6.);
        }
    }
    s.block([120, 64, 53], [5., 60., 62., 19.], 0., 49.);
    for y in 0..11 {
        let h = y as f32 * 4. + 4.;
        s.block(GLASS, [5., 60., 61., 19.4], h, h + 2.3);
    }
    s.block(WHITE, [5., 60., 66., 23.], 49., 50.);
    s.block([167, 95, 55], [0., 37., 89., 20.], 0., 6.);
    s.block(WHITE, [0., 37., 92., 23.], 6., 7.);
}

pub(super) fn mumbai_fort(s: &mut Site) {
    s.range([SAND, TILE], [-36., 0., 56., 25.], 17., 12.);
    s.range([SAND, TILE], [25., -8., 71., 19.], 15., 8.);
    for i in 0..7 {
        let x = -60. + 8. * i as f32;
        s.block(PALE, [x, 12., 2., 4.], 0., 18.);
        s.roundel(SAND, [x, 12.], &[(1., 18.), (0., 22.)]);
    }
    let p = [25., 4.];
    s.block(SAND, [25., 4., 12., 12.], 0., 44.);
    for y in [19., 34., 43.] {
        s.block(PALE, [25., 4., 14., 14.], y, y + 1.);
    }
    for dx in [-4., 0., 4.] {
        for y in [6., 24., 36.] {
            s.block(DARK, [25. + dx, 10., 1.4, 0.4], y, y + 6.);
        }
    }
    s.pinnacles(SAND, p, 11., 43., 9.);
    castles::round(
        &mut s.m,
        SAND,
        p.into(),
        &[
            (6., 44.),
            (5., 59.),
            (6.6, 60.),
            (5.4, 62.),
            (5.4, 70.),
            (5.8, 71.),
        ],
        8,
    );
    clock(s, 25., 9.55, 66., 3.5);
    s.roundel(TILE, p, &[(5.8, 71.), (3., 76.), (0., 85.)]);
    for i in 0..8 {
        let dir = radial(i, 8);
        s.roundel(
            PALE,
            (Vec2::from_array(p) + dir * 5.3).to_array(),
            &[(0.69, 44.), (0.63, 58.), (1., 60.)],
        );
    }
}

pub(super) fn otago_clocktower(s: &mut Site) {
    let grey = [GREY, TILE];
    s.range(grey, [-11., -9., 80., 16.], 12., 7.);
    for x in [-43., 17.] {
        s.range(grey, [x, -4., 14., 30.], 14., 9.);
        for dx in [-4., 0., 4.] {
            for y in [2., 9.] {
                s.block(PALE, [x + dx, 11., 2.7, 0.4], y, y + 4.7);
                s.block(DARK, [x + dx, 11.3, 1.9, 0.3], y + 0.3, y + 4.4);
            }
        }
        for dx in [-7., 7.] {
            s.block(PALE, [x + dx, 11., 1., 1.], 0., 14.);
            s.beam(
                PALE,
                Vec3::new(x + dx, 14., 11.5),
                Vec3::new(x, 23., 11.5),
                0.48,
            );
        }
    }
    s.block(GREY, [0., 0., 9., 10.], 0., 25.);
    for y in [13., 18., 24.] {
        s.block(PALE, [0., 0., 10., 11.], y, y + 0.62);
    }
    s.pinnacles(PALE, [0., 0.], 8., 23., 6.);
    s.taper(TILE, [0., 0., 9., 10.], 25., 37., [0.3, 0.3]);
    if s.phase == Some("registry") {
        return;
    }
    s.range(grey, [37., -9., 23., 16.], 12., 7.);
    if s.phase == Some("oliver") {
        return;
    }
    s.range(grey, [44., 3., 17., 57.], 13., 7.);
    if s.phase.is_none() {
        clock(s, 0., 5.15, 21., 2.4);
    }
}

pub(super) fn curzon_hall(s: &mut Site) {
    let red = [171, 66, 44];
    s.range([red, RED], [0., -6., 103., 19.], 12., 5.);
    s.range([red, TILE], [0., -8., 26., 40.], 17., 8.);
    for sign in [-1., 1.] {
        let x = sign * 46.;
        s.block(red, [x, 0., 18., 32.], 0., 15.);
        s.taper(RED, [x, 0., 19., 33.], 15., 20., [3., 19.]);
        for dx in [-7., 7.] {
            let p = [x + dx, 15.];
            s.roundel(red, p, &[(2., 0.), (2., 15.), (2.6, 15.5), (1.75, 19.)]);
            s.dome_on(PALE, p, 19., 2.2, 2.7);
        }
        for y in [0., 6.] {
            s.colonnade(red, [sign * 25., 10., 25.], y, y + 5.4, 6, 1.);
            s.block(PALE, [sign * 25., 7., 26., 8.], y + 5.4, y + 6.);
        }
        s.block(red, [sign * 10., 15., 4., 8.], 0., 21.);
        s.dome_on(SAND, [sign * 10., 15.], 21., 3.2, 4.);
    }
    s.block(DARK, [0., 12., 13., 0.4], 1., 12.);
    s.block(red, [0., 16., 23., 6.], 13., 18.);
    s.stairs([0., 22., 19., 6.], 0., 1.5);
    for j in 0..16 {
        let point = |i: usize| {
            let a = i as f32 * PI / 16.;
            Vec3::new(8. * a.cos(), 6. + 8. * a.sin(), 19.)
        };
        s.beam(PALE, point(j), point(j + 1), 0.62);
    }
}

pub(super) fn glasgow_gilmorehill(s: &mut Site) {
    for x in [-88., 88.] {
        s.range([SAND, TILE], [x, 0., 18., 90.], 21., 8.);
    }
    for z in [-47., 47.] {
        s.range([SAND, TILE], [0., z, 194., 19.], 20., 9.);
    }
    for sign in [-1., 1.] {
        s.block(GRASS, [sign * 44., 0., 59., 65.], 0., 0.75);
        s.block(SAND, [sign * 6., 0., 2., 78.], 0., 17.);
        for x in [-89., 89.] {
            let z = sign * 47.;
            s.roundel(SAND, [x, z], &[(8., 0.), (8., 27.), (9., 29.)]);
            s.roundel(TILE, [x, z], &[(9., 29.), (0., 43.)]);
        }
    }
    s.block(SAND, [0., 0., 19., 78.], 7., 23.);
    s.taper(TILE, [0., 0., 20., 79.], 23., 33., [1., 78.]);
    if s.phase.is_some() {
        return;
    }
    s.block(SAND, [0., 46., 20., 21.], 19., 52.);
    s.pinnacles(PALE, [0., 46.], 19., 50., 12.);
    for y in [35., 50.] {
        s.block(PALE, [0., 46., 22., 23.], y, y + 1.);
    }
    let p = Vec2::new(0., 46.);
    for i in 0..8 {
        let v = radial(i, 8);
        let base = point(p + v * 10., 52.);
        let joint = point(p + v * 5., 63.);
        s.beam(SAND, base, joint, 1.1);
        s.beam(SAND, joint, point(p, 85.), 0.82);
        if s.near() {
            s.rod(PALE, base, point(p + radial(i + 1, 8) * 5., 63.), 0.46);
        }
    }
    s.ring(SAND, p, [4., 6.], 62., 64.);
    s.roundel(STONE, p.into(), &[(1.3, 83.), (0., 88.)]);
}

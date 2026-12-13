//! Civic buildings and museums.
use super::*;

pub(super) fn cctv_headquarters(s: &mut Site) {
    // A folded loop in two planes. The upper elbow turns the other way from the podium.
    let a = Vec3::new(-65., 0., 47.);
    let b = Vec3::new(66., 0., -52.);
    let u = Vec3::new(-44., 234., 47.);
    let v = Vec3::new(66., 211., -30.);
    s.block(GLASS, [-3., -52., 171., 48.], 0., 28.);
    s.block(GLASS, [-65., 0., 48., 114.], 0., 28.);
    for (lo, hi) in [(a, u), (b, v)] {
        s.loft(GLASS, lo, hi, Vec2::splat(48.));
        for side in [-1., 1.] {
            for normal in [Vec3::X, Vec3::Z] {
                let span = Vec3::new(normal.z, 0., normal.x);
                let n = s.steps(14, 7, 2);
                for j in 0..n {
                    let edge = |t| lo.lerp(hi, t as f32 / n as f32) + normal * 24.15 * side;
                    let (p, q) = (edge(j), edge(j + 1));
                    s.rod(METAL, p - span * 24., q + span * 24., 0.55);
                    if s.near() {
                        s.rod(METAL, p + span * 24., q - span * 24., 0.55);
                    }
                }
            }
        }
    }
    s.block(GLASS, [12., 47., 110., 48.], 186., 234.);
    s.block(GLASS, [66., 16., 48., 110.], 166., 211.);
    s.block(METAL, [66., 47., 48., 48.], 211., 234.);
    for i in 0..s.steps(10, 5, 2) {
        let count = s.steps(10, 5, 2) as f32;
        for z in [22.8, 71.2] {
            s.rod(
                METAL,
                Vec3::new(-44. + 110. * i as f32 / count, 186., z),
                Vec3::new(-44. + 110. * (i + 1) as f32 / count, 234., z),
                0.6,
            );
        }
    }
}
pub(super) fn tjibaou_centre(s: &mut Site) {
    s.block(BRICK, [0., -6., 252., 5.], 0., 5.);
    for (x, h) in [
        (-113., 20.),
        (-90., 28.),
        (-66., 22.),
        (-43., 20.),
        (-11., 22.),
        (12., 28.),
        (37., 20.),
        (69., 22.),
        (92., 28.),
        (116., 20.),
    ] {
        let z = 11. + x * x * 0.00045;
        s.block(PALE, [x, (-6. + z) / 2., 12., 6. + z], 0., 6.);
        s.turn(DARK, [x, z], &[(7., 0.), (7., h * 0.48), (5., h * 0.66)]);
        let ribs = s.steps(26, 15, 9);
        let node = |i: usize, t: f32| {
            let a = -0.75 + 4.65 * i as f32 / ribs as f32;
            let r = 6.8 + 2. * (t * PI).sin() - t * 1.5;
            point(
                Vec2::new(x, z) + Vec2::from_angle(a) * r,
                h * t * (0.88 + 0.12 * a.sin()),
            )
        };
        for i in 0..=ribs {
            let n = s.steps(7, 4, 2);
            for j in 0..n {
                let t = j as f32 / n as f32;
                s.rod(
                    [179, 112, 64],
                    node(i, t),
                    node(i, (j + 1) as f32 / n as f32),
                    if s.full() { 0.34 } else { 0.45 },
                );
                if i < ribs && j > 0 {
                    s.rod(BRICK, node(i, t), node(i + 1, t), 0.19);
                }
            }
        }
    }
}

pub(super) fn mac_niteroi(s: &mut Site) {
    let p = [7., 0.];
    s.turn(WATER, p, &[(25., 0.), (25., 0.6)]);
    s.turn(WHITE, p, &[(5., 0.6), (4.5, 4.), (20., 9.), (24., 12.)]);
    s.turn(GLASS, p, &[(24., 12.), (25., 15.)]);
    s.turn(WHITE, p, &[(25., 15.), (25.5, 16.), (21., 17.), (0., 18.)]);
    // A climbing red walk with white parapets. The upper end enters the gallery.
    let n = s.steps(56, 30, 16);
    let path = |u: f32, v: f32| {
        let a = 0.35 + 5.66 * u;
        let r = 36. - 18. * u.powi(3) + 3.6 * (v - 0.5);
        point(Vec2::from_angle(a) * r + Vec2::new(7., 0.), 0.6 + 9. * u)
    };
    s.shell([180, 49, 37], n, 1, path);
    for edge in [0., 1.] {
        s.shell(WHITE, n, 1, |u, v| {
            path(u, edge) + Vec3::Y * (v * 1.4 - 0.4)
        });
    }
    for i in 1..10 {
        let p = path(i as f32 / 10., 0.5);
        s.beam(WHITE, p * Vec3::new(1., 0., 1.), p, 0.36);
    }
}

// Closed walls below a curved roof. Ends and sides use the very same boundary
// samples as the top, so the changes of resolution cannot tear the silhouette.
fn canopy(s: &mut Site, c: Colour, wall: Colour, base: f32, at: impl Fn(f32, f32) -> Vec3) {
    let n = s.steps(16, 9, 5);
    s.shell(c, n, n, &at);
    for edge in [0., 1.] {
        for swap in [false, true] {
            s.shell(wall, n, 1, |t, h| {
                let q = if swap { at(edge, t) } else { at(t, edge) };
                q.with_y(base + (q.y - base) * h)
            });
        }
    }
}
pub(super) fn guggenheim_bilbao(s: &mut Site) {
    // Long gallery parallel to the river, limestone city blocks, glazed atrium,
    // and a fan of curved titanium sheets with independent ridges.
    s.block(PALE, [0., 0., 244., 142.], 0., 1.);
    s.block(WATER, [0., -58., 239., 26.], 1., 1.3);
    s.block([172, 186, 191], [48., -23., 141., 35.], 1., 20.);
    s.block(PALE, [-46., 28., 87., 55.], 1., 26.);
    for [x, z, h, r] in [
        [-32., -8., 56., 16.],
        [-55., 9., 47., 19.],
        [-27., 31., 51., 15.],
        [3., 7., 40., 21.],
    ] {
        let n = s.steps(18, 10, 6);
        let sail = |u: f32, v: f32| {
            let a = TAU * u + v * 0.63;
            let radius = r * (0.72 + 0.42 * (PI * v).sin());
            Vec3::new(
                x + radius * a.cos() + v * 9.,
                v * (h + 10. * a.sin()),
                z + radius * a.sin() + v * v * 8.,
            )
        };
        s.shell(METAL, n, 6, sail);
        s.shell([131, 155, 168], n, 2, |u, v| {
            sail(u, 1.).lerp(Vec3::new(x + 8., h + 4., z + 8.), v)
        });
    }
    s.turn(GLASS, [-27., 2.], &[(21., 1.), (26., 37.), (16., 48.)]);
    for (i, [x, z, a, l, w, h]) in [
        [-76., -21., 0.31, 63., 30., 34.],
        [-45., -29., 1.34, 42., 33., 45.],
        [-13., -23., 0.86, 51., 31., 42.],
        [18., -22., -0.26, 48., 39., 32.],
        [-12., 19., 1.22, 55., 31., 41.],
        [23., 24., 0.6, 48., 27., 31.],
        [68., -21., 0.05, 94., 28., 20.],
        [-80., 29., -0.1, 45., 36., 28.],
    ]
    .into_iter()
    .enumerate()
    {
        let d = Vec2::from_angle(a);
        let shape = |u: f32, v: f32| {
            let arch = (u * PI).sin();
            let p = Vec2::new(x, z)
                + d * l * (u - 0.5)
                + d.perp() * w * ((v - 0.5) * (0.6 + arch * 0.5) + 0.18 * arch);
            point(p, h + arch * 13. - v * 12. + 7. * (v * PI).sin())
        };
        canopy(
            s,
            if i % 2 == 0 { [190, 192, 182] } else { METAL },
            [146, 161, 165],
            1.,
            shape,
        );
        if s.full() {
            for j in 1..10 {
                let t = j as f32 / 10.;
                for k in 0..6 {
                    s.rod(
                        WHITE,
                        shape(t, k as f32 / 6.),
                        shape(t, (k + 1) as f32 / 6.),
                        0.11,
                    );
                }
            }
        }
    }
}
pub(super) fn zeitz_mocaa(s: &mut Site) {
    for i in 0..7 {
        for j in 0..6 {
            let p = [-9. + 6. * i as f32, -15. + 6. * j as f32];
            s.turn([172, 155, 132], p, &[(3., 0.), (3., 32.), (3.1, 33.)]);
        }
    }
    s.block(STONE, [-26., 0., 24., 36.], 0., 57.);
    s.block(PALE, [9., 0., 44., 8.], 33., 37.);
    if s.phase.is_some() {
        return;
    }
    for i in 0..5 {
        for j in 0..3 {
            let z = -14. + 7. * i as f32;
            let y = 36. + 7. * j as f32;
            for side in [-1., 1.] {
                let mid = Vec3::new(-26. + 12. * side, y, z);
                let corners = [(-3., -3.), (3., -3.), (3., 3.), (-3., 3.)]
                    .map(|(dy, dz)| mid + Vec3::new(0., dy, dz));
                let peak = mid + Vec3::X * side * 1.9;
                for k in 0..4 {
                    face(
                        s.m.part(if k % 2 == 0 { GLASS } else { [115, 163, 181] }),
                        &[corners[k], corners[(k + 1) % 4], peak],
                        Vec3::X * side,
                    );
                    if s.full() {
                        s.rod(WHITE, corners[k], peak, 0.13);
                    }
                }
            }
        }
    }
}
pub(super) fn habitat_67(s: &mut Site) {
    let concrete = [209, 201, 179];
    // Three connected stepped clusters. Half-module staggers leave roof terraces.
    for (i, x) in [-84., 0., 84.].into_iter().enumerate() {
        let z = if i == 1 { -9. } else { 7. };
        s.block(STONE, [x, z, 11., 12.], 0., 39.);
        for floor in 0..12 {
            let y = 3.2 * floor as f32;
            let reach = 3 - floor / 4;
            for j in -reach..=reach {
                let px = x + j as f32 * 10.9;
                for side in [-1., 1.] {
                    if (j + floor) % 4 == 0 && j != 0 && floor > 0 {
                        continue;
                    }
                    let pz = z + side * (7. + ((floor + j + 4) % 3) as f32 * 2.7);
                    let colour = if (floor + j) % 3 == 0 { PALE } else { concrete };
                    s.block(colour, [px, pz, 10.7, 5.3], y, y + 3.2);
                    // Cantilever the units off the pedestrian spine and plant exposed terraces.
                    s.block(STONE, [px, (pz + z) / 2., 7., (pz - z).abs()], y, y + 0.65);
                    if s.near() && (j + floor + 1) % 4 == 0 {
                        s.block(GRASS, [px, pz + side, 8., 2.], y + 3.2, y + 3.48);
                    }
                    if s.near() {
                        s.block(GLASS, [px, pz + side * 2.65, 7.6, 0.18], y + 0.8, y + 2.6);
                    }
                    if s.full() {
                        s.block(colour, [px, pz + side * 2.75, 0.23, 0.2], y + 0.8, y + 2.6);
                    }
                }
            }
            s.block(
                STONE,
                [x, z, (reach * 2 + 1) as f32 * 10.85, 11.],
                y,
                y + 2.9,
            );
        }
    }
    for x in [-42., 42.] {
        for y in [8., 17.] {
            castles::segment(
                &mut s.m,
                PALE,
                Vec2::new(x - 23., if x < 0. { 7. } else { -9. }),
                Vec2::new(x + 23., if x < 0. { -9. } else { 7. }),
                y,
                y + 2.6,
                5.,
            );
        }
    }
}
pub(super) fn fallingwater(s: &mut Site) {
    s.block(WATER, [0., 0., 65., 61.], 0., 0.65);
    let rock = [143, 124, 95];
    for i in 0..5 {
        let t = i as f32;
        s.block(rock, [0., -12. - t * 1.5, 65., 36. - 3. * t], 0., 1.5 + t);
        s.block(
            [159, 200, 200],
            [0., 6.1 - 3. * t, 10. + t, 4.],
            0.7,
            1.7 + t,
        );
    }
    for side in [-1., 1.] {
        for i in 0..7 {
            let x = side * (18. + (i % 3) as f32 * 1.8);
            let z = 4. + i as f32 * 3.6;
            let h = 1.3 + (i * 5 % 7) as f32 * 0.61;
            s.taper(
                if i % 2 == 0 { STONE } else { rock },
                [x, z, 21., 7.],
                0.,
                h,
                [18., 4.],
            );
            if s.near() {
                s.block(GRASS, [x, z, 15., 3.], h, h + 0.3);
                s.turn(
                    [53, 100, 63],
                    [x, z],
                    &[
                        (0.4, h),
                        (0.4, h + 2.),
                        (3., h + 2.2),
                        (1.6, h + 6.),
                        (0., h + 8.),
                    ],
                );
            }
        }
    }
    s.block(rock, [1., -6., 8., 11.], 5., 17.);
    s.block(rock, [-9., -4., 4., 10.], 5., 12.);
    let ochre = [239, 202, 140];
    for (i, [x, z, l, w]) in [
        [-2., 0., 27., 14.],
        [1., 2., 19., 16.],
        [-3., -2., 15., 11.],
    ]
    .into_iter()
    .enumerate()
    {
        let y = 6. + i as f32 * 3.3;
        s.block(ochre, [x, z, l, w], y, y + 0.76);
        s.block(GLASS, [x, z - 2., l - 4., w - 5.], y + 0.76, y + 3.3);
        s.block(ochre, [x, z + w / 2., l, 0.35], y + 0.7, y + 1.6);
        if s.full() {
            for j in 1..7 {
                s.block(
                    RED,
                    [
                        x + (j as f32 - 3.5) * (l - 5.) / 7.,
                        z + w / 2. - 4.45,
                        0.15,
                        0.3,
                    ],
                    y + 0.76,
                    y + 3.3,
                );
            }
        }
    }
    s.block(ochre, [-3., -4., 16., 10.], 15.9, 16.6);
    s.block(rock, [1., -8., 3., 3.], 16., 20.);
}
pub(super) fn heydar_aliyev_centre(s: &mut Site) {
    s.block(WHITE, [0., 0., 239., 155.], 0., 0.65);
    let shape = |u: f32, v: f32| {
        let crest = 1. - (u - 0.38).abs() * 0.72;
        let fold = (PI * (u * 1.51 + 0.15 * v - 0.19)).sin().powi(2);
        Vec3::new(
            215. * (u - 0.5),
            1. + (12. + 55. * fold) * crest * (PI * u).sin() * (0.82 + 0.18 * (PI * v).sin()),
            102. * (v - 0.5) + 5. * (u * TAU).sin(),
        )
    };
    canopy(s, WHITE, GLASS, 0.6, shape);
    let n = s.steps(30, 16, 6);
    for edge in [0., 1.] {
        s.shell(WHITE, n, 5, |u, v| {
            let p = shape(u, edge);
            let reveal = if edge > 0. {
                (u * PI).sin().powi(3) * 0.91
            } else {
                0.
            };
            let v = v * (1. - reveal);
            Vec3::new(
                p.x + 4. * v,
                p.y * (1. - v).powi(2) + 0.65 * v,
                p.z + (2. * edge - 1.) * (3. + 19. * (u * PI).sin()) * v,
            )
        });
    }
}

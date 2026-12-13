//! Ta Prohm's central enclosures and the Bayon's raised temple mountain.
//! Both plans have their processional route along +X, towards the east.
use super::*;
const LATERITE: Colour = [139, 100, 72];
const SANDSTONE: Colour = [167, 151, 119];
const MOSS: Colour = [107, 113, 76];
const BARK: Colour = [164, 145, 109];

fn gallery(s: &mut Site, [x, z, l, w]: [f32; 4], y: f32, fallen: bool) {
    let along_x = l > w;
    let breadth = l.min(w);
    let length = l.max(w);
    let axis = if along_x { Vec2::X } else { Vec2::Y };
    let centre = Vec2::new(x, z);
    s.block(LATERITE, [x, z, l, w], y, y + 0.85);
    if fallen {
        let count = s.steps(3, 2, 1) * (length / 4.).ceil() as usize;
        for j in 0..count {
            let u = (j as f32 + 0.5) / count as f32;
            let p = centre
                + axis * (u - 0.5) * length
                + axis.perp() * (j as f32 * 4.).sin() * breadth * 0.45;
            let h = 1.6 + (j * 11 % 7) as f32 * 0.31;
            s.taper(
                if j % 3 == 0 { MOSS } else { STONE },
                [p.x, p.y, 2.4, 2.1],
                y + 0.6,
                y + h,
                [1.4, 1.6],
            );
        }
        return;
    }
    s.block(
        STONE,
        [x, z, l - axis.y * 2., w - axis.x * 2.],
        y + 0.8,
        y + 4.9,
    );
    if s.near() {
        let bays = (length / 3.).ceil() as usize;
        for i in 0..bays {
            let p = centre + axis * ((i as f32 + 0.5) / bays as f32 - 0.5) * length;
            s.block(
                SANDSTONE,
                [
                    p.x,
                    p.y,
                    0.74 + axis.y * (l - 0.74),
                    0.74 + axis.x * (w - 0.74),
                ],
                y + 0.8,
                y + 5.,
            );
        }
    }
    s.taper(
        MOSS,
        [x, z, l + 0.6, w + 0.6],
        y + 4.9,
        y + 7.4,
        [l - axis.y * (l - 1.), w - axis.x * (w - 1.)],
    );
    s.block(
        STONE,
        [x, z, l * axis.x + axis.y, w * axis.y + axis.x],
        y + 7.4,
        y + 7.86,
    );
}

fn sanctuary(s: &mut Site, p: Vec2, base: f32, height: f32) {
    let width = height * 0.57;
    for j in 0..5 {
        let t = j as f32 * 0.2;
        let w = width * (1. - t * 0.77);
        let y = base + height * t;
        s.taper(
            if j == 3 { MOSS } else { STONE },
            [p.x, p.y, w, w],
            y,
            y + height * 0.2,
            [w * 0.74, w * 0.74],
        );
        s.block(SANDSTONE, [p.x, p.y, w + 0.45, w + 0.45], y, y + 0.45);
    }
    for sign in [-1., 1.] {
        s.block(
            DARK,
            [p.x, p.y + width * 0.47 * sign, width * 0.3, 0.5],
            base,
            base + height * 0.32,
        );
    }
}

fn strangler(s: &mut Site, c: Vec2, h: f32) {
    // Buttress roots fan out on the roof, turn over its edge, then run
    // along the paving. Vary the bends so the roots split at the lintels.
    let roots = s.steps(15, 10, 6);
    for j in 0..roots {
        let d = radial(j, roots);
        let side = d.perp() * (j as f32 * 1.9).sin();
        let r = 6. + (j % 4) as f32;
        let root = [
            point(c + d, h * 0.46),
            point(c + d * 1.7 + side * 0.4, 9.7),
            point(c + d * 3.8, 7.5),
            point(c + d * 4.4 + side, 4.6),
            point(c + d * 5.5, 1.4),
            point(c + d * r + side * 1.4, 0.92),
        ];
        for (k, ab) in root.windows(2).enumerate() {
            s.beam(BARK, ab[0], ab[1], 0.72 - 0.12 * k as f32);
        }
        if s.full() {
            s.rod(PALE, root[2], root[3] + point(side, 0.), 0.18);
            s.rod(PALE, root[3] + point(side, 0.), root[4], 0.15);
        }
    }
    s.roundel(
        BARK,
        c.into(),
        &[(2.4, 7.), (1.5, h * 0.49), (1.25, h * 0.77)],
    );
    s.roundel(
        [64, 117, 56],
        c.into(),
        &[
            (3., h * 0.74),
            (h * 0.22, h * 0.89),
            (h * 0.14, h * 1.04),
            (0., h * 1.08),
        ],
    );
    for j in 0..6 {
        let d = Vec2::from_angle(c.x * 0.17).rotate(radial(j, 6));
        let end = c + d * (h * 0.23);
        let y = h * (0.79 + 0.065 * (j % 3) as f32);
        let fork = point(c + d * 3., h * 0.68);
        s.beam(BARK, point(c, h * 0.52), fork, 0.76);
        s.beam(BARK, fork, point(end, y), 0.58);
        let r = h * 0.17;
        s.roundel(
            [[51, 100, 58], [85, 132, 68], [65, 116, 59]][j % 3],
            end.into(),
            &[
                (r * 0.5, y - 1.6),
                (r, y + 1.),
                (r * 0.8, y + 4.),
                (r * 0.2, y + 6.),
            ],
        );
    }
}

pub(super) fn ta_prohm(s: &mut Site) {
    let overgrown = s.phase != Some("monastery");
    s.block(
        if overgrown { MOSS } else { PALE },
        [0., 0., 121., 113.],
        0.,
        0.72,
    );
    // Three inner enclosures. Keep their gates and the courtyards distinct.
    for (a, b) in [(56., 54.), (25., 25.), (14., 14.)] {
        for sign in [-1., 1.] {
            for half in [-1., 1.] {
                let x = half * (a + 5.) * 0.5;
                gallery(
                    s,
                    [x, sign * b, a - 5., 4.],
                    0.72,
                    overgrown && sign < 0. && half < 0. && a > 20.,
                );
                let z = half * (b + 5.) * 0.5;
                gallery(
                    s,
                    [sign * a, z, 4., b - 5.],
                    0.72,
                    overgrown && sign > 0. && half > 0. && a > 30.,
                );
            }
            for (x, z, w, d) in [(sign * a, 0., 7., 10.), (0., sign * b, 10., 7.)] {
                s.block(SANDSTONE, [x, z, w, d], 5., 7.);
                for side in [-1., 1.] {
                    s.block(
                        STONE,
                        [
                            x + if w > d { 4. * side } else { 0. },
                            z + if d > w { 4. * side } else { 0. },
                            if d > w { w } else { 1.6 },
                            if w > d { d } else { 1.6 },
                        ],
                        0.7,
                        5.,
                    );
                }
                sanctuary(s, Vec2::new(x, z), 7., if a > 30. { 9. } else { 6. });
            }
        }
    }
    sanctuary(s, Vec2::ZERO, 0.7, 19.);
    for x in [-14., 14.] {
        for z in [-14., 14.] {
            sanctuary(s, Vec2::new(x, z), 0.72, 11.);
        }
    }
    for z in [-32., 32.] {
        gallery(s, [-37., z, 15., 8.], 0.72, false);
    }
    // Hall of Dancers east of the central shrine.
    let damaged = s.phase == Some("forest");
    s.block(LATERITE, [40., 0., 22., 38.], 0.72, 1.6);
    for j in -3..=3 {
        let z = j as f32 * 5.;
        s.colonnade(STONE, [40., z, 16.], 1.6, 6.3, 4, 1.);
        if !damaged || j < 0 {
            s.block(SANDSTONE, [40., z, 18., 1.4], 6.3, 7.3);
        }
    }
    if !damaged {
        for x in [32., 40., 48.] {
            s.block(STONE, [x, 0., 1.5, 32.], 7.3, 8.);
        }
    }
    if overgrown {
        // Lower vegetation grows in the open corners of the outer gallery.
        for (x, z) in [(-41., -45.), (34., 39.), (35., -39.), (-45., 42.)] {
            for j in 0..6 {
                let p = Vec2::new(x, z) + radial(j, 6) * 6.;
                let h = 5. + (j * 7 % 4) as f32 * 1.8;
                s.block(ROCK_SHADOW, [p.x, p.y, 0.65, 0.65], 0.72, h * 0.7);
                s.roundel(
                    [79, 114, 64],
                    p.into(),
                    &[(1., h * 0.44), (3.2, h * 0.68), (2.5, h), (0., h + 1.3)],
                );
            }
        }
        for (x, z, h) in [
            (-34., 54., 36.),
            (18., 25., 31.),
            (-25., 8., 35.),
            (47., -54., 33.),
            (56., -23., 28.),
            (-56., -36., 40.),
            (-11., -25., 27.),
        ] {
            strangler(s, Vec2::new(x, z), h);
        }
    }
}

/// Four reliefs project from each tower, with separate brows, eyes and lips
/// near the camera. The underlying stone mass supplies collision at every LOD.
fn face_tower(s: &mut Site, c: Vec2, y: f32, r: f32) {
    let h = r * 2.4;
    s.block(STONE, [c.x, c.y, 2. * r, 2. * r], y, y + h);
    for j in 0..4 {
        let d = radial(j, 4);
        let pos = |u: f32, v: f32, out: f32| point(c + (d * out + d.perp() * u) * r, y + v * h);
        let relief = |s: &mut Site, col: Colour, p: Vec3, w: f32, height: f32, depth: f32| {
            let size = (d.abs() * depth + d.perp().abs() * w) * r;
            s.m.part(col)
                .cuboid(p, Vec3::new(size.x, height * h, size.y), Quat::IDENTITY);
        };
        // Sloping cheeks meet a narrower chin beneath the temple band.
        let profile = [
            (0.12, 0.25, 1.06),
            (0.25, 0.5, 1.19),
            (0.52, 0.66, 1.2),
            (0.77, 0.64, 1.16),
            (0.86, 0.49, 1.08),
        ];
        for pair in profile.windows(2) {
            let ring = |(v, half, depth): (f32, f32, f32)| {
                [
                    pos(-half, v, 0.99),
                    pos(-half * 0.63, v, depth),
                    pos(half * 0.63, v, depth),
                    pos(half, v, 0.99),
                ]
            };
            let a = ring(pair[0]);
            let b = ring(pair[1]);
            for k in 0..3 {
                face(
                    s.m.part(SANDSTONE),
                    &[a[k], a[k + 1], b[k + 1], b[k]],
                    point(d, 0.),
                );
            }
        }
        relief(s, STONE, pos(0., 0.5, 1.21), 0.19, 0.24, 0.26);
        relief(s, SANDSTONE, pos(0., 0.39, 1.27), 0.27, 0.065, 0.27);
        if s.near() {
            for side in [-1., 1.] {
                relief(s, MOSS, pos(side * 0.29, 0.59, 1.204), 0.32, 0.042, 0.05);
                relief(s, PALE, pos(side * 0.29, 0.66, 1.21), 0.5, 0.065, 0.09);
                relief(s, SANDSTONE, pos(side * 0.76, 0.42, 1.), 0.18, 0.36, 0.28);
                s.rod(
                    ROCK_SHADOW,
                    pos(0., 0.28, 1.21),
                    pos(0.28 * side, 0.31, 1.21),
                    0.049 * r,
                );
            }
        }
    }
    for i in 0..4 {
        let w = (2.5 - 0.46 * i as f32) * r;
        let base = y + h + r * 0.38 * i as f32;
        s.taper(
            if i % 2 == 0 { SANDSTONE } else { STONE },
            [c.x, c.y, w, w],
            base,
            base + 0.4 * r,
            [w - 0.65 * r, w - 0.65 * r],
        );
    }
}
const ROCK_SHADOW: Colour = [100, 85, 61];

pub(super) fn bayon(s: &mut Site) {
    s.block(LATERITE, [0., 0., 158., 138.], 0., 1.1);
    // An eastern approach crosses the two successively higher terraces.
    s.block(SANDSTONE, [65., 0., 27., 13.], 1.1, 2.);
    for i in 0..8 {
        s.block(
            STONE,
            [59. + i as f32, 0., 1., 10.],
            2.,
            4.4 - i as f32 * 0.3,
        );
    }
    for side in [-1., 1.] {
        for sign in [-1., 1.] {
            gallery(s, [sign * 41., side * 64., 66., 5.], 1.1, false);
            gallery(s, [side * 74., sign * 36., 5., 56.], 1.1, false);
            gallery(s, [sign * 30., side * 43., 46., 5.], 4., false);
            gallery(s, [side * 53., sign * 25., 5., 36.], 4., false);
        }
        for i in -2..=2 {
            let p = Vec2::new(26. * i as f32, side * 43.);
            face_tower(
                s,
                p,
                if i == 0 { 4. } else { 10. },
                if i == 0 { 4.7 } else { 3.1 },
            );
        }
        for i in -1..=1 {
            face_tower(
                s,
                Vec2::new(side * 53., 21. * i as f32),
                if i == 0 { 4. } else { 10. },
                3.6,
            );
        }
    }
    s.taper(SANDSTONE, [0., 0., 121., 104.], 1., 4., [114., 97.]);
    s.taper(LATERITE, [0., 0., 84., 73.], 4., 10., [76., 65.]);
    s.stairs([0., 42., 11., 20.], 4., 10.);
    for j in 0..12 {
        let p = radial(j, 12) * Vec2::new(31., 26.);
        face_tower(s, p, 10., if j % 3 == 0 { 4.5 } else { 3.75 });
    }
    s.turn(STONE, [0., 0.], &[(18., 10.), (15., 15.), (14., 19.)]);
    for i in 0..8 {
        face_tower(s, radial(i, 8) * 11., 17., 3.5);
    }
    face_tower(s, Vec2::ZERO, 19., 6.);
}

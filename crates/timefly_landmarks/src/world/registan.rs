//! Samarkand. The schools face into the square, each with an open internal court.
use super::*;
use castles::GOLD;
use tilya_kori::{GALLERY_Z, OUT};

const LAPIS: Colour = [33, 66, 122];
const CYAN: Colour = [37, 158, 173];
const OCHRE: Colour = [193, 152, 98];
const GLAZE: Colour = [122, 206, 196];

/// The middle of the gilded mosque from the middle of Tilya-Kori's front, over the west range.
const MOSQUE: [f32; 2] = [-34.4, -40.];

/// Recessed pointed arches painted onto a vertical wall. Keep the relief out
/// of the collision mesh, especially along the two-storey loggias.
pub(super) fn niches(s: &mut Site, start: Vec2, end: Vec2, normal: Vec2, count: usize) {
    let pitch = (end - start) / count as f32;
    let n = if s.full() { 2 } else { 1 };
    for i in 0..count {
        let c = start + pitch * (i as f32 + 0.5);
        for level in 0..n {
            let base = 1.3 + level as f32 * 5.15;
            let h = 10. / n as f32;
            for (size, offset, col) in [(1., 0.05, CYAN), (0.8, 0.09, LAPIS), (0.55, 0.13, DARK)] {
                let wall = |x: f32, y: f32| {
                    point(
                        c + pitch * (x * size) + normal * offset,
                        base + y * h * size,
                    )
                };
                let panel = [
                    wall(-0.46, 0.),
                    wall(0.46, 0.),
                    wall(0.46, 0.56),
                    wall(0.33, 0.78),
                    wall(0., 0.97),
                    wall(-0.33, 0.78),
                    wall(-0.46, 0.56),
                ];
                face(s.m.part(col), &panel, point(normal, 0.));
            }
        }
    }
}

fn portal(s: &mut Site, [x, z]: [f32; 2], h: f32, solar: bool) {
    // Two solid piers and a pointed arch leave a passage through the iwan.
    for sign in [-1., 1.] {
        s.block(LAPIS, [x + sign * 9., z, 5., 7.], 0.8, h);
        for (d, c, w) in [(11.2, GLAZE, 0.56), (10.5, GOLD, 0.24), (7.1, CYAN, 0.86)] {
            s.block(c, [x + sign * d, z + 3.6, w, 0.28], 1., h - 0.65);
        }
        let n = s.steps(16, 8, 4);
        let curve = |index: usize| {
            let t = index as f32 / n as f32;
            Vec3::new(
                x + sign * 6.5 * t,
                h * (0.81 - 0.15 * t - 0.25 * t.powi(3)),
                z + 3.5,
            )
        };
        let depth = 7. * Vec3::Z;
        for i in 0..n {
            let (a, b) = (curve(i), curve(i + 1));
            let panel = [a, b, b.with_y(h), a.with_y(h)];
            let wall = s.m.part(LAPIS);
            face(wall, &panel, Vec3::Z);
            face(wall, &panel.map(|p| p - depth), Vec3::NEG_Z);
            face(wall, &[a, b, b - depth, a - depth], Vec3::NEG_Y);
            let border = Vec3::Z * 0.05;
            face(
                s.m.part(CYAN),
                &[
                    a + border,
                    b + border,
                    b + border + Vec3::Y,
                    a + border + Vec3::Y,
                ],
                Vec3::Z,
            );
            let bottom = (a.y + b.y) * 0.5;
            s.m.collide(
                Vec3::new((a.x + b.x) * 0.5, (h + bottom) * 0.5, z),
                Vec3::new((a.x - b.x).abs(), h - bottom, 7.),
            );
        }
        if s.near() {
            let sun = Vec2::new(x + 4.8 * sign, h * 0.81);
            let front = z + 3.74;
            let spikes = if solar { 16 } else { 8 };
            let colour = if solar { GOLD } else { GLAZE };
            for i in 0..spikes {
                let ray = radial(i, spikes);
                let a = (sun + ray * 0.95).extend(front);
                let b = (sun + radial(i + 1, spikes) * 0.95).extend(front);
                let tip =
                    (sun + Vec2::from_angle(PI / spikes as f32).rotate(ray) * 2.12).extend(front);
                face(s.m.part(colour), &[a, b, tip], Vec3::Z);
                face(
                    s.m.part(if solar { OCHRE } else { CYAN }),
                    &[a, b, sun.extend(front)],
                    Vec3::Z,
                );
            }
        }
    }
    s.block(GLAZE, [x, z + 3.6, 23., 0.3], h - 0.8, h);
    s.block(PALE, [x, z, 23.6, 7.6], h, h + 0.55);
}

fn minaret(s: &mut Site, p: [f32; 2], top: f32) {
    s.turn(
        OCHRE,
        p,
        &[
            (2.5, 0.8),
            (2.15, 6.),
            (1.55, top - 3.),
            (2.5, top - 1.8),
            (2.45, top),
        ],
    );
    for (y, r) in [(4., 2.45), (11., 2.16), (top - 7., 1.89), (top - 1.4, 2.56)] {
        s.roundel(LAPIS, p, &[(r, y), (r, y + 1.)]);
        s.roundel(CYAN, p, &[(r, y + 1.), (r, y + 1.34)]);
    }
}

/// A dome on a tall drum, from the roof at 15 m up.
fn cupola(s: &mut Site, p: [f32; 2], ribbed: bool) {
    s.turn(LAPIS, p, &[(7.8, 15.), (7.8, 21.), (8.35, 21.7)]);
    s.turn(
        CYAN,
        p,
        &[(7., 21.7), (8.2, 24.), (7.65, 27.), (5.6, 30.), (0.5, 33.)],
    );
    if ribbed && s.near() {
        let n = s.steps(36, 18, 8);
        for i in 0..n {
            let at = |r, y| point(Vec2::from(p) + radial(i, n) * r, y);
            let rib = [
                at(7., 21.7),
                at(8.2, 24.),
                at(7.65, 27.),
                at(5.6, 30.),
                at(0.5, 33.),
            ];
            for pair in rib.windows(2) {
                s.rod(GLAZE, pair[0], pair[1], 0.25);
            }
        }
    }
    s.roundel(GOLD, p, &[(0.65, 32.9), (0., 35.)]);
}

#[derive(Clone, Copy)]
enum School {
    UlughBeg,
    SherDor,
    TilyaKori,
}

fn madrasa(s: &mut Site, school: School, front: Vec2, angle: f32) {
    let mut wing = Site {
        founded: false,
        m: Model::default(),
        lod: s.lod,
        phase: s.phase,
    };
    let north = matches!(school, School::TilyaKori);
    let (w, d) = if north { (44., 66.) } else { (29., 78.) };
    let Vec2 { x, y: z } = front;
    wing.block(PALE, [x, z - d * 0.5, w * 2., d + 10.], 0., 0.93);
    for sign in [-1., 1.] {
        let edge = x + w * sign;
        // The gilded mosque fills the middle of Tilya-Kori's west range.
        let mosque = north && sign < 0.;
        if mosque && s.near() {
            for [a, b] in [[-d, MOSQUE[1] - GALLERY_Z], [MOSQUE[1] + GALLERY_Z, 0.]] {
                let at = [edge + 5., z + 0.5 * (a + b), 10., b - a];
                wing.block(OCHRE, at, 0.9, 12.);
            }
        } else {
            wing.block(OCHRE, [edge - 5. * sign, z - d * 0.5, 10., d], 0.9, 12.);
        }
        wing.block(
            OCHRE,
            [x + sign * (w + 7.) * 0.5, z - 2., w - 7., 9.],
            0.9,
            12.,
        );
        wing.block(
            CYAN,
            [x + sign * (w + 7.) * 0.5, z - 2., w - 6.75, 9.25],
            11.5,
            12.25,
        );
        // Brick parapets and the low vaulted roofs of the students' cells.
        let spans = if mosque && s.near() {
            vec![[-d, MOSQUE[1] - OUT], [MOSQUE[1] + OUT, 0.]]
        } else {
            vec![[-d, 0.]]
        };
        for [a, b] in spans {
            let at = [edge - 5. * sign, z + 0.5 * (a + b), 10.3, b - a];
            wing.block(PALE, at, 12., 12.4);
        }
        if s.near() {
            for i in 0..9 {
                let along = z - 15. - i as f32 * (d - 28.) / 8.;
                if mosque && (along - z - MOSQUE[1]).abs() < OUT + 2.5 {
                    continue;
                }
                wing.roundel(
                    [200, 163, 116],
                    [edge - 5. * sign, along],
                    &[(2.3, 12.4), (1.85, 13.3), (0., 14.)],
                );
                wing.block(LAPIS, [edge, along, 0.24, 1.6], 6.3, 9.5);
                wing.block(PALE, [edge, along, 0.28, 2.2], 9.5, 10.);
            }
        }
        let row = |u: f32, v: f32| Vec2::new(x + u * sign, z + v);
        if s.near() {
            niches(
                &mut wing,
                row(11.5, 2.5),
                row(w, 2.5),
                Vec2::Y,
                if north { 7 } else { 4 },
            );
            let court = if mosque {
                let [a, b] = [MOSQUE[1] + OUT, MOSQUE[1] - OUT];
                vec![(-9., a, 4), (b, -d + 10., 2)]
            } else {
                vec![(-9., -d + 10., 11)]
            };
            for (a, b, n) in court {
                niches(
                    &mut wing,
                    row(w - 10., a),
                    row(w - 10., b),
                    -Vec2::X * sign,
                    n,
                );
            }
        }
        minaret(&mut wing, [edge, z + 1.], if north { 16. } else { 33. });
        match school {
            School::UlughBeg => minaret(&mut wing, [edge, z - d + 3.], 25.),
            School::SherDor => {
                let p = [x + sign * 20., z - 7.];
                wing.block(OCHRE, [p[0], p[1], 16., 16.], 0.8, 15.);
                cupola(&mut wing, p, true);
            }
            School::TilyaKori => {}
        }
    }
    wing.block(OCHRE, [x, z - d + 3., w * 2., 10.], 1., 13.);
    if s.near() {
        niches(
            &mut wing,
            Vec2::new(x - w + 10., z - d + 8.),
            Vec2::new(x + w - 10., z - d + 8.),
            Vec2::Y,
            8,
        );
    }
    // The opposite end of the court contains a raised teaching hall.
    wing.block(OCHRE, [x, z - d + 4., 18., 12.], 1., 16.);
    wing.block(CYAN, [x, z - d + 10., 16., 0.45], 1., 15.);
    wing.block(LAPIS, [x, z - d + 10.4, 11., 0.55], 1., 9.);
    wing.taper(LAPIS, [x, z - d + 10.4, 11., 0.55], 9., 14., [0.2, 0.55]);
    if north {
        let p = [x + MOSQUE[0], z + MOSQUE[1]];
        if s.near() {
            let hall = tilya_kori::mosque(s.lod);
            wing.m.extend_placed(hall, p.into(), 0.);
        } else {
            let side = 2. * OUT;
            wing.block(OCHRE, [p[0], p[1], side, side], 0.8, 15.);
        }
        if s.phase.is_none() {
            cupola(&mut wing, p, false);
        } else {
            wing.dome_on(STONE, p, 15., 8., 4.);
        }
    }
    portal(
        &mut wing,
        [x, z + 3.],
        if north { 22. } else { 29. },
        matches!(school, School::SherDor),
    );
    s.m.extend_turned(wing.m, front, angle);
}

pub(super) fn registan(s: &mut Site) {
    s.block([209, 182, 145], [0., 27., 88., 98.], 0., 0.81);
    for x in [-37., 37.] {
        s.block(STONE, [x, 26., 1.5, 92.], 0.81, 0.96);
    }
    madrasa(s, School::UlughBeg, Vec2::new(-44., 25.), -PI * 0.5);
    if s.phase == Some("ulugh-beg") {
        return;
    }
    madrasa(s, School::SherDor, Vec2::new(44., 25.), PI * 0.5);
    if s.phase != Some("sher-dor") {
        madrasa(s, School::TilyaKori, Vec2::new(0., -16.), 0.);
    }
}

//! Selected runs of rimstone, travertine and silica pools. Local model metres,
//! dry-season colours and drops are illustrative. See each catalogue entry for
//! the footprint and sources. A row has one water level across all its basins.
use super::models::{Lod, Model};
use super::parts::face;
use bevy::prelude::*;

type Tint = [u8; 3];
// Along, centre across, half-width, water height, basins to next section.
// The last section closes the toe of the deposit.
type Section = (f32, f32, f32, f32, usize);

struct Run {
    rows: &'static [Section],
    water: [Tint; 7],
    rim: Tint,
    bank: Tint,
    falls: bool,
    fan: f32,
}

fn site(id: &str) -> Option<Run> {
    Some(match id {
        "millpu" => Run {
            rows: &[
                (-178., 2., 4., 18., 1),
                (-166., 4., 7., 17.5, 1),
                (-148., 3., 6., 16., 1),
                (-128., 2., 8., 15., 1),
                (-107., 1., 6., 14.4, 1),
                (-96., -2., 5., 13., 1),
                (-73., -4., 8., 12.6, 1),
                (-53., -3., 7., 12., 1),
                (-36., 0., 9., 11., 1),
                (-20., 3., 7., 10.4, 1),
                (-7., 5., 5., 9., 1),
                (11., 6., 6., 8., 1),
                (28., 4., 9., 7.4, 1),
                (47., 1., 7., 7., 1),
                (69., 0., 5., 6.5, 1),
                (90., -2., 7., 5., 1),
                (104., -4., 6., 4.6, 1),
                (124., -3., 9., 4., 1),
                (140., 0., 7., 3.3, 1),
                (157., 2., 5., 1.4, 1),
                (179., 3., 5., 0., 0),
            ],
            water: [
                [6, 100, 98],
                [6, 130, 120],
                [12, 160, 141],
                [35, 185, 163],
                [78, 202, 178],
                [129, 219, 191],
                [183, 227, 203],
            ],
            rim: [224, 221, 190],
            bank: [147, 134, 104],
            falls: true,
            fan: 1.4,
        },
        "huanglong" => Run {
            rows: &[
                (-82., 0., 14., 14., 2),
                (-73., -6., 25., 13.4, 4),
                (-64., -4., 32., 13., 5),
                (-50., 3., 39., 12., 7),
                (-39., 4., 48., 11.4, 9),
                (-26., 0., 55., 10., 8),
                (-15., 3., 49., 9.3, 8),
                (-6., 1., 53., 8.8, 10),
                (5., -4., 57., 8., 8),
                (15., -6., 53., 7., 10),
                (28., -4., 45., 6.2, 7),
                (38., 0., 48., 5., 9),
                (48., 5., 42., 4., 6),
                (57., 8., 32., 3.3, 5),
                (70., 5., 23., 2., 4),
                (78., 3., 12., 1., 2),
                (84., 2., 10., 0., 0),
            ],
            water: [
                [17, 91, 128],
                [18, 136, 167],
                [23, 162, 184],
                [62, 187, 184],
                [106, 197, 166],
                [163, 207, 143],
                [204, 219, 160],
            ],
            rim: [231, 198, 119],
            bank: [160, 134, 77],
            falls: false,
            fan: 3.2,
        },
        "pamukkale" => Run {
            rows: &[
                (-87., -12., 23., 29., 2),
                (-71., -4., 52., 27., 3),
                (-56., 4., 62., 24., 5),
                (-40., 7., 78., 22., 4),
                (-31., 0., 83., 20., 6),
                (-17., -3., 79., 18., 4),
                (-1., -11., 64., 15., 5),
                (15., -4., 73., 12., 4),
                (24., 3., 68., 9., 5),
                (40., 10., 58., 7., 3),
                (57., 7., 51., 5., 3),
                (68., 0., 44., 2., 4),
                (82., -4., 34., 0., 0),
            ],
            water: [
                [43, 148, 184],
                [73, 174, 205],
                [102, 195, 216],
                [133, 211, 227],
                [163, 224, 234],
                [190, 234, 238],
                [220, 242, 240],
            ],
            rim: [250, 248, 239],
            bank: [216, 214, 211],
            falls: false,
            fan: 8.,
        },
        "plitvice" => Run {
            rows: &[
                (-98., 5., 14., 29., 1),
                (-60., 0., 24., 28., 1),
                (-25., -5., 22., 26., 1),
                (-13., -4., 23., 21., 2),
                (-5., 0., 25., 18., 3),
                (5., 4., 21., 6., 2),
                (15., 1., 19., 2., 1),
                (43., -4., 16., 1., 1),
                (87., -8., 10., 0., 0),
            ],
            water: [
                [7, 76, 87],
                [7, 105, 111],
                [17, 135, 127],
                [41, 161, 137],
                [82, 177, 141],
                [131, 196, 154],
                [175, 210, 170],
            ],
            rim: [135, 155, 90],
            bank: [79, 108, 55],
            falls: true,
            fan: 3.,
        },
        "pink-terrace" => Run {
            rows: &[
                (-56., -2., 10., 26., 1),
                (-40., -4., 18., 23., 1),
                (-30., -1., 23., 21., 2),
                (-20., 1., 28., 18., 2),
                (-7., 4., 30., 14., 3),
                (6., 1., 33., 11., 2),
                (16., 2., 38., 9., 3),
                (27., -2., 42., 6., 2),
                (39., 0., 47., 3., 3),
                (52., 2., 51., 0., 0),
            ],
            water: [
                [54, 129, 145],
                [91, 161, 175],
                [138, 190, 198],
                [176, 204, 202],
                [209, 206, 198],
                [229, 196, 179],
                [243, 189, 167],
            ],
            rim: [242, 175, 152],
            bank: [193, 122, 103],
            falls: false,
            fan: 8.,
        },
        "white-terrace" => Run {
            rows: &[
                (-107., 0., 15., 31., 1),
                (-89., -3., 26., 29., 2),
                (-69., 5., 39., 26., 3),
                (-53., 8., 47., 22., 2),
                (-40., 12., 54., 19., 3),
                (-23., 9., 63., 17., 4),
                (-4., 4., 65., 13., 3),
                (17., 0., 72., 10., 5),
                (33., -4., 68., 8., 4),
                (48., -3., 73., 6., 5),
                (67., 1., 78., 4., 4),
                (82., 1., 86., 2., 5),
                (97., 0., 90., 0., 0),
            ],
            water: [
                [43, 122, 155],
                [72, 159, 186],
                [94, 181, 198],
                [134, 201, 214],
                [155, 211, 226],
                [182, 222, 232],
                [217, 235, 240],
            ],
            rim: [246, 244, 239],
            bank: [195, 189, 175],
            falls: false,
            fan: 11.,
        },
        _ => return None,
    })
}

impl Run {
    // Each lip curves downstream. Both levels evaluate the same edge.
    fn lip(&self, i: usize, t: f32) -> Vec2 {
        let (x, centre, half, _, _) = self.rows[i];
        let phase = i as f32 * 2.3;
        let bend =
            self.fan * (1. - t * t) + 0.95 * (phase + 9. * t).sin() + 0.4 * (phase + 23. * t).cos();
        Vec2::new(x + bend, centre + half * t)
    }

    fn edge(&self, i: usize, u: f32, t: f32) -> Vec2 {
        let mut p = self.lip(i, t).lerp(self.lip(i + 1, t), u);
        p.y += (u * std::f32::consts::PI).sin()
            * (1.1 * (i as f32 + t * 4.).sin() + 0.5 * (t * 9.).cos());
        p
    }
}

pub(super) fn blend_water(id: &str, parts: &mut [(Tint, Mesh)]) {
    if let Some(run) = site(id) {
        super::semuc::blend_bands(parts, &run.water);
    }
}

fn at(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}

pub(super) fn build(id: &str, lod: Lod) -> Option<Model> {
    let run = site(id)?;
    let (length, width) = match lod {
        Lod::Full => (12, 12),
        Lod::Mid => (7, 7),
        Lod::Far => (3, 4),
    };
    let mut m = Model::default();
    for i in 0..run.rows.len() - 1 {
        let (x, _, _, h, cells) = run.rows[i];
        let (end, _, _, next, _) = run.rows[i + 1];
        let level = h + 0.12;
        let split = |j: usize| {
            let shift = if j == 0 || j == cells {
                0.
            } else {
                0.26 * (i as f32 * 1.3 + j as f32 * 2.7).sin()
            };
            2. * (j as f32 + shift) / cells as f32 - 1.
        };
        for j in 0..cells {
            let (left, right) = (split(j), split(j + 1));
            let phase = (i * 37 + j * 17) as f32;
            let shallow = ((phase * 1.31).cos() + 1.) * 0.95;
            let dry = id == "pamukkale" && (i + 3 * j) % 7 == 0;
            let across = |v: f32| left + (right - left) * v;
            // Concentric rounded contours with an off-centre deep shelf.
            let surface = |u: f32, v: f32| {
                let r = (2. * u - 1.).abs().max((2. * v - 1.).abs());
                let a = (2. * u - 1.) * (1. - 0.22 * (2. * v - 1.).powi(2) * (1. - r));
                let b = (2. * v - 1.) * (1. - 0.22 * (2. * u - 1.).powi(2) * (1. - r));
                let t = (b + 1.) * 0.5 + 0.11 * (1. - r) * (phase + 2. * a).sin();
                let p = run.edge(i, (a + 1.) * 0.5, across(t));
                at(p, if r >= 0.999 { level } else { h })
            };
            for a in 0..length {
                let u = a as f32 / length as f32;
                let u1 = (a + 1) as f32 / length as f32;
                for b in 0..width {
                    let v = b as f32 / width as f32;
                    let v1 = (b + 1) as f32 / width as f32;
                    let dx = u + u1 - 1.;
                    let dz = v + v1 - 1.;
                    let radius = (dx.powi(4) + dz.powi(4)).sqrt().sqrt();
                    let depth = (shallow + 6.2 * radius + 0.38 * (phase + dx * 4. + dz * 5.).sin())
                        .clamp(0., 6.);
                    let tint = if dry || radius > 0.9 {
                        run.rim
                    } else {
                        run.water[depth as usize]
                    };
                    face(
                        m.part(tint),
                        &[
                            surface(u, v),
                            surface(u, v1),
                            surface(u1, v1),
                            surface(u1, v),
                        ],
                        Vec3::Y,
                    );
                }
            }
            for b in 0..width {
                let v = b as f32 / width as f32;
                let v1 = (b + 1) as f32 / width as f32;
                let lip = |k, t| run.lip(k, across(t));
                let p = lip(i + 1, v);
                let q = lip(i + 1, v1);
                let toe = if next > 0. { next + 0.12 } else { -0.5 };
                let spray = run.falls && next > 0. && (phase + v * 18.).sin() > -0.34;
                let spill = if spray {
                    [212, 241, 228]
                } else if (phase + v * 9.).cos() > 0. {
                    run.rim
                } else {
                    run.bank
                };
                face(
                    m.part(spill),
                    &[at(p, level), at(q, level), at(q, toe), at(p, toe)],
                    Vec3::X,
                );
                if i == 0 {
                    let p = lip(0, v);
                    let q = lip(0, v1);
                    face(
                        m.part(run.bank),
                        &[at(p, level), at(q, level), at(q, -0.5), at(p, -0.5)],
                        Vec3::NEG_X,
                    );
                }
            }
        }
        // Skirts meet the pad. The collision strips follow the changing width
        // independently of the visual level of detail.
        for k in 0..length {
            let (u, v) = (k as f32 / length as f32, (k + 1) as f32 / length as f32);
            for side in [-1., 1.] {
                let a = run.edge(i, u, side);
                let b = run.edge(i, v, side);
                let foot = |p| at(p + Vec2::Y * side * (2.5 + level * 0.24), -0.5);
                face(
                    m.part(run.bank),
                    &[at(a, level), at(b, level), foot(b), foot(a)],
                    Vec3::Y,
                );
            }
        }
        for k in 0..4 {
            let u = (k as f32 + 0.5) / 4.;
            let lo = run.edge(i, u, -1.).y;
            let hi = run.edge(i, u, 1.).y;
            m.collide(
                Vec3::new(x + (end - x) * u, level * 0.5, (lo + hi) * 0.5),
                Vec3::new((end - x) * 0.25, level, hi - lo),
            );
        }
    }
    Some(m)
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::{
        deep_time::YearsBp,
        landmarks::{standing_at, table::shipped},
    };

    #[test]
    fn terraced_water_has_dated_levels_and_consistent_flight_floors() {
        let mut count = 0;
        for e in shipped()
            .entries
            .iter()
            .filter(|e| e.stages[0].model == "terraced_water")
        {
            count += 1;
            let past = standing_at(e, YearsBp::of_year(1885)).unwrap();
            let lost = matches!(e.id.as_str(), "pink-terrace" | "white-terrace");
            for year in [1886, 2026] {
                assert_eq!(
                    standing_at(e, YearsBp::of_year(year)).is_none(),
                    lost,
                    "{}",
                    e.id
                );
            }
            let run = site(&e.id).unwrap();
            assert!(
                run.rows
                    .windows(2)
                    .all(|w| w[0].0 < w[1].0 && w[0].3 > w[1].3)
            );
            let mut last = 0;
            for lod in [Lod::Far, Lod::Mid, Lod::Full] {
                let m = super::super::models::build(&past.model, &past.params, lod).unwrap();
                assert_eq!(m.colliders.len(), (run.rows.len() - 1) * 4);
                let mut parts = m.meshes();
                blend_water(&e.id, &mut parts);
                assert!(
                    parts
                        .iter()
                        .any(|(_, mesh)| mesh.contains_attribute(Mesh::ATTRIBUTE_COLOR))
                );
                let n = m.triangles().count();
                assert!(n > last && n < 40000, "{} {lod:?} {n}", e.id);
                last = n;
                let [l, w] = e.footprint.rect;
                assert!(
                    m.triangles().flatten().all(|v| v.is_finite()
                        && v.x.abs() < l as f32 / 2.
                        && v.z.abs() < w as f32 / 2.),
                    "{}",
                    e.id
                );
            }
        }
        assert_eq!(count, 6);
    }
}

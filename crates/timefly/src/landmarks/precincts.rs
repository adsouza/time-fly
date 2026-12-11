//! Dated, dimensioned parts for compounds with a mixture of building forms.
//! Each site describes its layout once. A stage selects the parts that stood
//! in its year. All dimensions are metres in the landmark's own frame.
use super::models::{Collider, Lod, Model, text};
use super::parts::{battered, face, lathe, slab, solid};
use bevy::prelude::*;
use serde::Deserialize;
use serde_json::{Map, Value};

use std::{collections::HashMap, sync::LazyLock};

static SITES: LazyLock<HashMap<String, Vec<Part>>> = LazyLock::new(|| {
    serde_json::from_str(timefly_core::landmarks::historic_precincts_json())
        .expect("valid dated precinct plans")
});

type Colour = [u8; 3];
#[derive(Deserialize)]
struct Part {
    #[serde(default)]
    at: [f32; 2],
    #[serde(default)]
    yaw: f32,
    #[serde(default)]
    from: Option<i32>,
    #[serde(default)]
    until: Option<i32>,
    #[serde(default)]
    detail: u8,
    colour: Colour,
    #[serde(flatten)]
    shape: Shape,
}
#[derive(Deserialize)]
#[serde(tag = "form", rename_all = "snake_case")]
enum Shape {
    Block {
        size: [f32; 2],
        levels: [f32; 2],
    },
    Terrace {
        foot: [f32; 2],
        crown: [f32; 2],
        levels: [f32; 2],
    },
    Turned {
        profile: Vec<[f32; 2]>,
        #[serde(default)]
        sides: Option<usize>,
    },
    Gable {
        size: [f32; 2],
        levels: [f32; 2],
    },
    Arcade(Arcade),
}

#[derive(Deserialize)]
struct Arcade {
    length: f32,
    width: f32,
    levels: [f32; 2],
    spans: usize,
    pier: f32,
}

fn arcade(m: &mut Model, c: Vec2, col: Colour, arch: &Arcade, lod: Lod) {
    let Arcade {
        length,
        width,
        levels,
        spans,
        pier,
    } = *arch;
    let [base, top] = levels;
    let span = length / spans as f32;
    let r = (span - pier) * 0.5;
    let spring = (top - r - 0.8).max(base + 0.2);
    for i in 0..=spans {
        let x = c.x - length * 0.5 + i as f32 * span;
        solid(
            m,
            col,
            Vec3::new(x, (top + base) / 2., c.y),
            Vec3::new(pier, top - base, width),
        );
        if i == spans {
            break;
        }
        let steps = if lod == Lod::Far { 4 } else { 12 };
        for j in 0..steps {
            let point = |k: usize| {
                let a = std::f32::consts::PI * k as f32 / steps as f32;
                Vec2::new(
                    x + span * 0.5 - r * a.cos(),
                    spring + (top - spring - 0.3) * a.sin(),
                )
            };
            let a = point(j);
            let b = point(j + 1);
            let z0 = c.y - width / 2.;
            let z1 = c.y + width / 2.;
            let profile = |z| {
                [
                    Vec3::new(a.x, a.y, z),
                    Vec3::new(b.x, b.y, z),
                    Vec3::new(b.x, top, z),
                    Vec3::new(a.x, top, z),
                ]
            };
            let near = profile(z0);
            let far = profile(z1);
            let mesh = m.part(col);
            face(mesh, &near, Vec3::NEG_Z);
            face(mesh, &far, Vec3::Z);
            face(mesh, &[near[0], near[1], far[1], far[0]], Vec3::NEG_Y);
            face(mesh, &[near[2], near[3], far[3], far[2]], Vec3::Y);
            let floor = (a.y + b.y) * 0.5;
            m.collide(
                Vec3::new((a.x + b.x) * 0.5, (floor + top) * 0.5, c.y),
                Vec3::new(b.x - a.x, top - floor, width),
            );
        }
    }
}

fn draw(part: &Part, lod: Lod) -> Model {
    let mut m = Model::default();
    let c = Vec2::from_array(part.at);
    let col = part.colour;
    match &part.shape {
        Shape::Block {
            size,
            levels: [a, b],
        } => solid(
            &mut m,
            col,
            Vec3::new(c.x, (a + b) / 2., c.y),
            Vec3::new(size[0], b - a, size[1]),
        ),
        Shape::Terrace {
            foot,
            crown,
            levels: [a, b],
        } => battered(
            &mut m,
            col,
            c,
            (*a, Vec2::from_array(*foot)),
            (*b, Vec2::from_array(*crown)),
        ),
        Shape::Turned { profile, sides } => {
            let n = sides.unwrap_or(match lod {
                Lod::Full => 32,
                Lod::Mid => 16,
                Lod::Far => 8,
            });
            let points: Vec<_> = profile.iter().map(|&[radius, y]| (radius, y)).collect();
            lathe(m.part(col), c, &points, n, 0.);
            for band in profile.windows(2) {
                let ([r0, y0], [r1, y1]) = (band[0], band[1]);
                if y1 <= y0 {
                    continue;
                }
                // Four strips approximate the circular section without boxing its corners.
                let r = (r0 + r1) * 0.5;
                for i in 0..4 {
                    let offset = (i as f32 - 1.5) * 0.5;
                    let width = 2. * r * (1. - offset * offset).sqrt();
                    m.collide(
                        Vec3::new(c.x + r * offset, (y0 + y1) * 0.5, c.y),
                        Vec3::new(r * 0.5, y1 - y0, width),
                    );
                }
            }
        }
        Shape::Gable {
            size,
            levels: [a, b],
        } => {
            let w = size[1] * 0.5;
            slab(
                m.part(col),
                c.x - size[0] * 0.5,
                c.x + size[0] * 0.5,
                &[
                    Vec2::new(c.y - w, *a),
                    Vec2::new(c.y + w, *a),
                    Vec2::new(c.y, *b),
                ],
            );
            for i in 0..8 {
                let t = (i as f32 + 0.5) / 4. - 1.;
                let h = (b - a) * (1. - t.abs());
                m.collide(
                    Vec3::new(c.x, a + h / 2., c.y + t * w),
                    Vec3::new(size[0], h, w / 4.),
                );
            }
        }
        Shape::Arcade(arch) => arcade(&mut m, c, col, arch, lod),
    }
    m
}

/// A long box turned diagonally has a much wider axis-aligned bounding box. Split
/// it along its length first so roads, curtain walls and wings keep their open sides.
fn split_diagonal_boxes(model: &mut Model) {
    let mut boxes = Vec::with_capacity(model.colliders.len());
    for collider in model.colliders.drain(..) {
        let along_x = collider.half.x >= collider.half.z;
        let (long, short) = if along_x {
            (collider.half.x, collider.half.z)
        } else {
            (collider.half.z, collider.half.x)
        };
        let n = (long / short.clamp(1., 6.)).ceil().max(1.) as usize;
        let half_length = long / n as f32;
        let mut half = collider.half;
        let axis = if along_x {
            half.x = half_length;
            Vec3::X
        } else {
            half.z = half_length;
            Vec3::Z
        };
        for i in 0..n {
            let offset = (2. * i as f32 + 1.) * half_length - long;
            boxes.push(Collider {
                centre: collider.centre + axis * offset,
                half,
            });
        }
    }
    model.colliders = boxes;
}

pub fn precinct(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let name = text(params, "site")?;
    let year = params.get("year")?.as_i64()? as i32;
    let parts = SITES.get(name)?;
    let mut m = Model::default();
    let detail = match lod {
        Lod::Full => 2,
        Lod::Mid => 1,
        Lod::Far => 0,
    };
    for p in parts.iter().filter(|p| {
        p.from.is_none_or(|a| year >= a) && p.until.is_none_or(|b| year < b) && p.detail <= detail
    }) {
        let mut model = draw(p, lod);
        if p.yaw == 0. {
            m.extend(model);
        } else {
            if p.yaw.rem_euclid(90.) > 0.01 {
                split_diagonal_boxes(&mut model);
            }
            m.extend_turned(model, Vec2::from_array(p.at), p.yaw.to_radians());
        }
    }
    m.batch_flat_parts();
    (!m.colliders.is_empty()).then_some(m)
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::landmarks::table::shipped;

    fn site(id: &str, year: i32) -> Model {
        let params = serde_json::json!({"site":id,"year":year});
        precinct(params.as_object().unwrap(), Lod::Full).unwrap()
    }
    fn hits(m: &Model, point: Vec3) -> bool {
        m.colliders
            .iter()
            .any(|c| ((point - c.centre).abs() - c.half).max_element() <= 0.)
    }
    #[test]
    fn task29_baghdad_avenues_leave_the_inner_fields_open() {
        let city = site("baghdad", 766);
        assert!(hits(&city, Vec3::new(230., 0.5, 230.)));
        assert!(!hits(&city, Vec3::new(230., 0.5, 350.)));
    }

    #[test]
    fn task29_stages_fit_their_footprints_and_keep_their_openings() {
        for entry in shipped()
            .entries
            .iter()
            .filter(|e| (50..=53).contains(&e.rank))
        {
            for stage in entry.stages.iter().filter(|s| s.state.has_footprint()) {
                for lod in [Lod::Full, Lod::Mid, Lod::Far] {
                    let m = precinct(&stage.params, lod).unwrap();
                    assert!(
                        m.triangles().flatten().all(|p| p.is_finite()
                            && f64::from(p.x.abs()) <= entry.footprint.rect[0] / 2.
                            && f64::from(p.z.abs()) <= entry.footprint.rect[1] / 2.),
                        "{} {}",
                        entry.id,
                        stage.from
                    );
                }
            }
        }
        let fort = site("castle-nick", 128);
        assert!(!hits(&fort, Vec3::new(0., 1.5, -10.4)));
        assert!(hits(&fort, Vec3::new(0., 6.7, -10.4)));
        assert!(!hits(&site("castle-nick", 2026), Vec3::new(0., 6.7, -10.4)));
        let mecca = site("mecca", 2026);
        assert!(hits(&mecca, Vec3::new(0., 9., 0.)));
        assert!(!hits(&mecca, Vec3::new(20., 2., 0.)));
        assert!(!hits(&mecca, Vec3::new(-201. + 201. / 28., 4., 142.)));
        assert!(hits(&site("baghdad", 766), Vec3::new(0., 39., 0.)));
        assert!(!hits(&site("baghdad", 1026), Vec3::new(0., 39., 0.)));
        let burj = site("burj-khalifa", 2026);
        let top = burj.triangles().flatten().map(|p| p.y).fold(0., f32::max);
        assert_eq!(top, 828.);
    }
}

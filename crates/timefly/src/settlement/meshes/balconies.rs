//! Apartment façades. Keep outer piers at the footprint edge so neither
//! projecting slabs nor recesses require extra street or collision clearance.
use super::{
    Builder, Building, COURTYARD_SHARE, LOW_RISE_MESH, MESHES, Mesh, Openings, Part, Vec3,
    court_and_roof,
};

const FIRST: usize = 3;
const LAST: usize = 13;
const STYLES: [Openings; 2] = [Openings::Recessed, Openings::Projecting];

/// The first two meshes are the distant boxes. Then each storey count
/// has a pair for a solid wing and a pair with an open courtyard.
pub(crate) fn variants() -> impl Iterator<Item = Mesh> {
    STYLES
        .into_iter()
        .map(|style| build(style, 0, false))
        .chain((FIRST..=LAST).flat_map(|floors| {
            [false, true].into_iter().flat_map(move |court| {
                STYLES
                    .into_iter()
                    .map(move |style| build(style, floors, court))
            })
        }))
}

pub(crate) fn variant(mesh: u16, b: &Building, distant: bool) -> Option<usize> {
    let court = MESHES.get(usize::from(mesh)) == Some(&"flats");
    if !court && mesh != LOW_RISE_MESH {
        return None;
    }
    let [x, z] = b.footprint.half;
    let width = 2. * x.max(z);
    let depth = 2. * x.min(z);
    // The modern survey has no occupancy field. Limit inference to
    // apartment-sized wings. Neither towers nor detached houses qualify.
    if !(16.0..=32.0).contains(&width)
        || !(9.0..=21.0).contains(&depth)
        || !(9.0..=41.0).contains(&b.height_m)
    {
        return None;
    }
    // Hash measured dimensions, independent of the current camera origin.
    // Identical wings get the same treatment. Flats are more likely to have balconies.
    let choice = (width * 5.).round() as usize * 3 + (depth * 5.).round() as usize * 7;
    let style = choice % if court { 3 } else { 5 };
    if style >= 2 {
        return None;
    }
    let floors = (b.height_m / 3.1).round() as usize;
    let offset = if distant {
        0
    } else {
        2 + (floors - FIRST) * 4 + usize::from(court) * 2
    };
    Some(offset + style)
}

fn build(style: Openings, floors: usize, court: bool) -> Mesh {
    let mut b = Builder::default();
    let v = Vec3::new;
    let distant = floors == 0;
    let wall = if distant { Part::Roof } else { Part::Wall };
    for sign in [-1., 1.] {
        let x = 0.5 * sign;
        b.openings = Openings::Flats;
        b.polygon(
            &[v(x, 0., x), v(x, 0., -x), v(x, 1., -x), v(x, 1., x)],
            wall,
            distant,
        );
        if distant {
            b.openings = style;
            b.polygon(
                &[v(-x, 0., x), v(x, 0., x), v(x, 1., x), v(-x, 1., x)],
                wall,
                true,
            );
        } else {
            frontage(&mut b, style, floors, sign);
        }
    }
    if court {
        court_and_roof(
            &mut b,
            COURTYARD_SHARE,
            Openings::Flats,
            Part::Wall,
            Part::Roof,
        );
    } else {
        b.openings = Openings::None;
        for (y, x) in [(1., 0.5), (0., -0.5)] {
            b.polygon(
                &[v(-x, y, 0.5), v(x, y, 0.5), v(x, y, -0.5), v(-x, y, -0.5)],
                Part::Roof,
                distant,
            );
        }
    }
    b.mesh()
}

fn frontage(b: &mut Builder, style: Openings, floors: usize, sign: f32) {
    let step = 1. / floors as f32;
    let back = 0.42;
    let edge = 0.5;
    let point = |x: f32, y: f32, z: f32| Vec3::new(x * sign, y, z * sign);
    // Seven window bays. The second and sixth have glazed doors onto
    // balconies. Continuous upper storey setbacks leave the sides open.
    let recessed = style == Openings::Recessed;
    let mut last = edge;
    for bay in 0..7 {
        let left = bay as f32 / 7. - 0.5;
        let right = (bay + 1) as f32 / 7. - 0.5;
        let balcony = bay == 1 || bay == 5;
        let z = if balcony || (!recessed && (1..=5).contains(&bay)) {
            back
        } else {
            edge
        };
        if last != z {
            b.openings = Openings::None;
            b.polygon(
                &[
                    point(left, step, last),
                    point(left, step, z),
                    point(left, 1., z),
                    point(left, 1., last),
                ],
                Part::Wall,
                false,
            );
        }
        last = z;
        b.openings = style;
        let plinth = if z == edge { step } else { step * 0.94 };
        for (y0, y1, depth) in [(0., plinth, edge), (step, 1., z)] {
            b.polygon(
                &[
                    point(left, y0, depth),
                    point(right, y0, depth),
                    point(right, y1, depth),
                    point(left, y1, depth),
                ],
                Part::Wall,
                false,
            );
        }
        // A continuous sill closes the top of the ground floor.
        if z == edge {
            continue;
        }
        let mut slab = |x0: f32, x1: f32, y0: f32, y1: f32, z0: f32, z1: f32, code| {
            let lo = point(x0, y0, z0);
            let hi = point(x1, y1, z1);
            b.openings = code;
            b.cuboid(lo.min(hi), lo.max(hi), Part::Wall, Part::Wall, false);
        };
        for level in 1..floors {
            if !balcony && level > 1 {
                break;
            }
            let y = level as f32 * step;
            slab(
                left,
                right,
                y - step * 0.06,
                y,
                back,
                edge,
                Openings::BalconySlab,
            );
            if balcony {
                let top = y + step * 0.35;
                slab(
                    left,
                    right,
                    y,
                    top,
                    edge - 0.005,
                    edge,
                    Openings::BalconyRail,
                );
                if !recessed {
                    let (x0, x1) = if bay == 1 {
                        (right - 0.003, right)
                    } else {
                        (left, left + 0.003)
                    };
                    slab(x0, x1, y, top, back, edge - 0.005, Openings::BalconyRail);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;
    use timefly_core::settlement::OrientedRect;
    use timefly_core::settlement::city::skyline::mapped_building;

    fn wing(width: f64, depth: f64, height: f32) -> Building {
        mapped_building(
            OrientedRect {
                centre: [100., -30.],
                half: [width * 0.5, depth * 0.5],
                yaw: 0.45,
            },
            height,
        )
    }

    #[test]
    fn only_flats_and_apartment_sized_wings_get_balconies() {
        let b = wing(25.2, 12.2, 18.);
        let flats = super::super::mesh_index("flats").unwrap() as u16;
        assert!(variant(LOW_RISE_MESH, &b, false).is_some());
        assert!((16..=32).any(|w| variant(flats, &wing(f64::from(w), 12., 18.), false).is_some()));
        for kind in ["tower", "porch_house", "courtyard_house", "shelter"] {
            assert_eq!(
                variant(super::super::mesh_index(kind).unwrap() as u16, &b, false),
                None
            );
        }
        for unsuitable in [
            wing(25.2, 12.2, 6.),
            wing(25.2, 12.2, 47.),
            wing(25.2, 5.2, 20.),
            wing(60.2, 12.2, 20.),
        ] {
            assert_eq!(variant(LOW_RISE_MESH, &unsuitable, false), None);
        }
    }

    #[test]
    fn both_tiers_match_and_guards_stay_above_grade_inside_the_footprint() {
        let meshes: Vec<_> = variants().collect();
        assert_eq!(meshes.len(), 2 + 4 * (LAST - FIRST + 1));
        let mut active = [false; 2];
        for (index, mesh) in meshes.iter().enumerate() {
            let Some(VertexAttributeValues::Float32x3(pos)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!()
            };
            let Some(VertexAttributeValues::Float32x4(tags)) =
                mesh.attribute(Mesh::ATTRIBUTE_COLOR)
            else {
                panic!()
            };
            let distant = index < 2;
            let court = !distant && (index - 2) % 4 >= 2;
            let floors = if distant { 0 } else { FIRST + (index - 2) / 4 };
            let mut guards = 0;
            let mut walls = 0;
            for ([x, y, z], colour) in pos.iter().zip(tags) {
                assert!(x.abs() <= 0.5 && z.abs() <= 0.5 && (0.0..=1.0).contains(y));
                if court {
                    assert!(x.abs().max(z.abs()) >= COURTYARD_SHARE / 2.);
                }
                let code = (colour[2] * 255.).round() as u8;
                if code == Openings::BalconyRail as u8 {
                    guards += 1;
                    assert!(!distant && y * floors as f32 >= 0.999 && *y < 1.);
                }
                if STYLES.iter().any(|s| *s as u8 == code) {
                    walls += 1;
                    assert_eq!(code, STYLES[index % 2] as u8);
                    assert_eq!(colour[1] > 0.5, distant);
                }
            }
            assert!(walls > 0);
            assert_eq!(guards > 0, !distant);
            if distant {
                assert_eq!(mesh.indices().unwrap().len(), 36);
            }
        }
        for width in 80..=160 {
            let b = wing(f64::from(width) / 5., 11., 18.);
            if let Some(close) = variant(LOW_RISE_MESH, &b, false) {
                let far = variant(LOW_RISE_MESH, &b, true).unwrap();
                assert_eq!(close % 2, far);
                assert_eq!(
                    variant(LOW_RISE_MESH, &wing(11., f64::from(width) / 5., 18.), false),
                    Some(close)
                );
                active[far] = true;
            }
        }
        assert_eq!(active, [true, true]);
    }
}

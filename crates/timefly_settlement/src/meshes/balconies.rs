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
pub fn variants() -> impl Iterator<Item = Mesh> {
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

pub fn variant(mesh: u16, b: &Building, distant: bool) -> Option<usize> {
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

/// How far back from the middle the set back bays stand, and the others.
const BACK: f32 = 0.42;
const EDGE: f32 = 0.5;

/// Whether the second and the sixth of the seven bays, which have glazed doors onto balconies.
fn has_balcony(bay: usize) -> bool {
    bay == 1 || bay == 5
}

/// How far from the middle a bay stands over the ground floor.
fn stands(style: Openings, bay: usize) -> f32 {
    let recessed = style == Openings::Recessed;
    if has_balcony(bay) || (!recessed && (1..=5).contains(&bay)) {
        BACK
    } else {
        EDGE
    }
}

fn bay_span(bay: usize) -> [f32; 2] {
    [bay, bay + 1].map(|k| k as f32 / 7. - 0.5)
}

/// A box from `lo` to `hi` before the front of `sign`.
fn before([x0, x1]: [f32; 2], [y0, y1]: [f32; 2], [z0, z1]: [f32; 2], sign: f32) -> [Vec3; 2] {
    let lo = Vec3::new(x0 * sign, y0, z0 * sign);
    let hi = Vec3::new(x1 * sign, y1, z1 * sign);
    [lo.min(hi), lo.max(hi)]
}

/// The balconies' slabs and rails on the front of `sign`, and what each is.
fn slabs(style: Openings, floors: usize, sign: f32) -> Vec<(Openings, [Vec3; 2])> {
    let step = 1. / floors as f32;
    let mut out = Vec::new();
    for bay in (0..7).filter(|&bay| stands(style, bay) < EDGE) {
        let across = bay_span(bay);
        let balcony = has_balcony(bay);
        for level in 1..if balcony { floors } else { 2 } {
            let y = level as f32 * step;
            let slab = before(across, [y - step * 0.06, y], [BACK, EDGE], sign);
            out.push((Openings::BalconySlab, slab));
            if !balcony {
                continue;
            }
            let up = [y, y + step * 0.35];
            let rail = before(across, up, [EDGE - 0.005, EDGE], sign);
            out.push((Openings::BalconyRail, rail));
            if style != Openings::Recessed {
                let end = if bay == 1 {
                    [across[1] - 0.003, across[1]]
                } else {
                    [across[0], across[0] + 0.003]
                };
                let rail = before(end, up, [BACK, EDGE - 0.005], sign);
                out.push((Openings::BalconyRail, rail));
            }
        }
    }
    out
}

/// The open air within the footprint of a near mesh of [`variants`], in the unit form.
pub struct Air {
    /// Whether its wings stand round a court.
    pub court: bool,
    /// How far from the middle its set back bays stand along z.
    pub back: f32,
    /// The space before those bays, from the ground floor's top to the roof.
    pub recesses: Vec<[Vec3; 2]>,
    /// The slabs, the rails and the roof there.
    pub solid: Vec<[Vec3; 2]>,
}

/// The [`Air`] of the mesh `variant` ([`variant`]), or `None` for a distant one.
pub fn air(variant: usize) -> Option<Air> {
    let near = variant.checked_sub(STYLES.len())?;
    let style = STYLES[near % 2];
    let floors = FIRST + near / 4;
    let mut out = Air {
        court: near % 4 >= 2,
        back: BACK,
        recesses: Vec::new(),
        solid: Vec::new(),
    };
    for sign in [-1., 1.] {
        for bay in (0..7).filter(|&bay| stands(style, bay) < EDGE) {
            let over = |y| before(bay_span(bay), y, [BACK, EDGE], sign);
            out.recesses.push(over([1. / floors as f32, 1.]));
            out.solid.push(over([0.995, 1.]));
        }
        let slabs = slabs(style, floors, sign);
        out.solid.extend(slabs.into_iter().map(|s| s.1));
    }
    Some(out)
}

fn frontage(b: &mut Builder, style: Openings, floors: usize, sign: f32) {
    let step = 1. / floors as f32;
    let point = |x: f32, y: f32, z: f32| Vec3::new(x * sign, y, z * sign);
    // Seven window bays. Continuous upper storey setbacks leave the sides open.
    let mut last = EDGE;
    for bay in 0..7 {
        let [left, right] = bay_span(bay);
        let z = stands(style, bay);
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
        // A continuous sill closes the top of the ground floor.
        let plinth = if z == EDGE { step } else { step * 0.94 };
        for (y0, y1, depth) in [(0., plinth, EDGE), (step, 1., z)] {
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
    }
    for (code, [lo, hi]) in slabs(style, floors, sign) {
        b.openings = code;
        b.cuboid(lo, hi, Part::Wall, Part::Wall, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_mesh::VertexAttributeValues;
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

    /// Every slab and rail drawn stands in a recess, and nothing else does.
    #[test]
    fn the_air_before_the_balcony_doors_is_open_but_for_their_slabs_and_rails() {
        assert!(air(0).is_none() && air(1).is_none());
        for (index, mesh) in variants().enumerate().skip(2) {
            let air = air(index).unwrap();
            let Some(VertexAttributeValues::Float32x3(pos)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!()
            };
            let holds = |[lo, hi]: &[Vec3; 2], p: Vec3, by: f32| {
                p.cmpge(*lo - by).all() && p.cmple(*hi + by).all()
            };
            for p in pos.iter().map(|p| Vec3::from(*p)) {
                let within = air.recesses.iter().any(|r| holds(r, p, -1e-4));
                assert!(
                    !within || air.solid.iter().any(|s| holds(s, p, 1e-4)),
                    "{p}"
                );
            }
            let floors = FIRST + (index - 2) / 4;
            let decks = air
                .solid
                .iter()
                .filter(|[lo, hi]| hi.z - lo.z > 0.07 && hi.x - lo.x > 0.1 && hi.y < 0.99);
            let ledge = if index % 2 == 0 { 0 } else { 2 * 3 };
            assert_eq!(decks.count(), 4 * (floors - 1) + ledge);
            assert_eq!(air.court, (index - 2) % 4 >= 2);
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

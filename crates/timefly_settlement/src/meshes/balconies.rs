//! Apartment façades. Keep outer piers at the footprint edge so neither
//! projecting slabs nor recesses require extra street or collision clearance.
use super::{
    Builder, Building, COURTYARD_SHARE, LOW_RISE_MESH, MESHES, Mesh, Openings, Part, Vec3,
    court_and_roof, regional_index,
};
use timefly_core::settlement::architecture::Design;
use timefly_core::settlement::city::slab_flats::STOREYS;

const FIRST: usize = 3;
const LAST: usize = 13;
const STYLES: [Openings; 2] = [Openings::Recessed, Openings::Projecting];

/// A front longer (m) than this is a slab's: its balconies run on from bay to bay, four at a
/// time, with a bay of wall between.
pub const SLAB_M: f32 = 36.;
/// A front longer (m) than this has five runs of balconies and not three.
pub const LONG_SLAB_M: f32 = 66.;
/// How many bays from one bay of wall to the next.
const RUN: usize = 5;
/// The runs of a slab's two lengths.
const RUNS: [usize; 2] = [3, 5];

/// How many bays a front `span` m long is set out in.
pub fn bays(span: f32) -> usize {
    if span > SLAB_M {
        RUN * RUNS[usize::from(span > LONG_SLAB_M)] + 1
    } else {
        7
    }
}

/// Whether the bay `bay` of a front `span` m long has doors onto balconies over the ground floor.
pub fn has_doors(span: f32, bay: usize) -> bool {
    if span > SLAB_M {
        !bay.is_multiple_of(RUN)
    } else {
        has_balcony(bay)
    }
}

/// A near mesh of [`variants`].
#[derive(Clone, Copy)]
struct Near {
    style: Openings,
    floors: usize,
    court: bool,
    /// How many runs of balconies a slab has.
    runs: Option<usize>,
}

fn nears() -> impl Iterator<Item = Near> {
    let flats = (FIRST..=LAST).flat_map(|floors| {
        [false, true].into_iter().flat_map(move |court| {
            STYLES.into_iter().map(move |style| Near {
                style,
                floors,
                court,
                runs: None,
            })
        })
    });
    let slabs = (STOREYS[0]..=STOREYS[1]).step_by(2).flat_map(|floors| {
        RUNS.into_iter().map(move |runs| Near {
            style: Openings::Recessed,
            floors,
            court: false,
            runs: Some(runs),
        })
    });
    flats.chain(slabs)
}

/// Where a slab's meshes start.
const SLABS: usize = STYLES.len() + 4 * (LAST - FIRST + 1);

/// The first two meshes are the distant boxes. Then each storey count
/// has a pair for a solid wing and a pair with an open courtyard, and after them each pair of
/// storeys a slab of each length.
pub fn variants() -> impl Iterator<Item = Mesh> {
    STYLES
        .into_iter()
        .map(|style| build(style, None))
        .chain(nears().map(|near| build(near.style, Some(near))))
}

pub fn variant(mesh: u16, b: &Building, distant: bool) -> Option<usize> {
    let [x, z] = b.footprint.half;
    let width = 2. * x.max(z);
    if mesh == regional_index(Design::SlabFlats) {
        let floors = (b.height_m / 3.1).round() as usize;
        // Only a slab's front has room for its runs of bays.
        if width <= f64::from(SLAB_M) || !(STOREYS[0]..=STOREYS[1]).contains(&floors) {
            return None;
        }
        if distant {
            return Some(0);
        }
        let pair = floors - STOREYS[0];
        let long = usize::from(width > f64::from(LONG_SLAB_M));
        return Some(SLABS + pair / 2 * RUNS.len() + long);
    }
    let court = MESHES.get(usize::from(mesh)) == Some(&"flats");
    if !court && mesh != LOW_RISE_MESH {
        return None;
    }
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

fn build(style: Openings, near: Option<Near>) -> Mesh {
    let mut b = Builder::default();
    let v = Vec3::new;
    let distant = near.is_none();
    let wall = if distant { Part::Roof } else { Part::Wall };
    for sign in [-1., 1.] {
        let x = 0.5 * sign;
        b.openings = Openings::Flats;
        b.polygon(
            &[v(x, 0., x), v(x, 0., -x), v(x, 1., -x), v(x, 1., x)],
            wall,
            distant,
        );
        if let Some(near) = near {
            frontage(&mut b, &near, sign);
        } else {
            b.openings = style;
            b.polygon(
                &[v(-x, 0., x), v(x, 0., x), v(x, 1., x), v(-x, 1., x)],
                wall,
                true,
            );
        }
    }
    if near.is_some_and(|n| n.court) {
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

/// A stretch of a front over the ground floor.
struct Bay {
    across: [f32; 2],
    /// How far from the middle it stands.
    z: f32,
    balcony: bool,
}

impl Near {
    fn front(&self) -> Vec<Bay> {
        if let Some(runs) = self.runs {
            let bays = (RUN * runs + 1) as f32;
            let at = |bay: usize| bay as f32 / bays - 0.5;
            return (0..=2 * runs)
                .map(|k| {
                    let [wall, balcony] = [k / 2 * RUN, k % 2];
                    let end = if balcony == 1 { RUN } else { 1 };
                    Bay {
                        across: [at(wall + balcony), at(wall + end)],
                        z: if balcony == 1 { BACK } else { EDGE },
                        balcony: balcony == 1,
                    }
                })
                .collect();
        }
        let recessed = self.style == Openings::Recessed;
        (0..7)
            .map(|bay| {
                let balcony = has_balcony(bay);
                let back = balcony || (!recessed && (1..=5).contains(&bay));
                Bay {
                    across: [bay, bay + 1].map(|k| k as f32 / 7. - 0.5),
                    z: if back { BACK } else { EDGE },
                    balcony,
                }
            })
            .collect()
    }
}

/// A box from `lo` to `hi` before the front of `sign`.
fn before([x0, x1]: [f32; 2], [y0, y1]: [f32; 2], [z0, z1]: [f32; 2], sign: f32) -> [Vec3; 2] {
    let lo = Vec3::new(x0 * sign, y0, z0 * sign);
    let hi = Vec3::new(x1 * sign, y1, z1 * sign);
    [lo.min(hi), lo.max(hi)]
}

/// The balconies' slabs and rails on the front of `sign`, and what each is.
fn slabs(near: &Near, sign: f32) -> Vec<(Openings, [Vec3; 2])> {
    let floors = near.floors;
    let step = 1. / floors as f32;
    let mut out = Vec::new();
    let mut ends = [false, true].into_iter().cycle();
    for Bay {
        across, balcony, ..
    } in near.front().into_iter().filter(|bay| bay.z < EDGE)
    {
        let left = balcony && ends.next() == Some(false);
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
            if near.style != Openings::Recessed {
                let end = if left {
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
    let near = nears().nth(variant.checked_sub(STYLES.len())?)?;
    let mut out = Air {
        court: near.court,
        back: BACK,
        recesses: Vec::new(),
        solid: Vec::new(),
    };
    for sign in [-1., 1.] {
        for bay in near.front().into_iter().filter(|bay| bay.z < EDGE) {
            let over = |y| before(bay.across, y, [BACK, EDGE], sign);
            out.recesses.push(over([1. / near.floors as f32, 1.]));
            out.solid.push(over([0.995, 1.]));
        }
        out.solid
            .extend(slabs(&near, sign).into_iter().map(|s| s.1));
    }
    Some(out)
}

fn frontage(b: &mut Builder, near: &Near, sign: f32) {
    let step = 1. / near.floors as f32;
    let point = |x: f32, y: f32, z: f32| Vec3::new(x * sign, y, z * sign);
    // Continuous upper storey setbacks leave the sides open.
    let mut last = EDGE;
    for bay in near.front() {
        let ([left, right], z) = (bay.across, bay.z);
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
        b.openings = near.style;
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
    for (code, [lo, hi]) in slabs(near, sign) {
        b.openings = code;
        if near.runs.is_some() {
            long_balcony(b, code, [lo, hi]);
        } else {
            b.cuboid(lo, hi, Part::Wall, Part::Wall, false);
        }
    }
}

/// A slab's balcony, whose ends are walls: without the faces nobody sees, for a high slab has
/// hundreds of them.
fn long_balcony(b: &mut Builder, code: Openings, [lo, hi]: [Vec3; 2]) {
    let v = Vec3::new;
    let front = |z: f32, out: f32| {
        [
            v(lo.x, lo.y, z),
            v(hi.x, lo.y, z),
            v(hi.x, hi.y, z),
            v(lo.x, hi.y, z),
        ]
        .map(|p| (p, out))
    };
    let mut faces = Vec::new();
    if code == Openings::BalconyRail {
        faces.extend([front(hi.z, 1.), front(lo.z, -1.)]);
    } else {
        faces.push(if hi.z > 0. {
            front(hi.z, 1.)
        } else {
            front(lo.z, -1.)
        });
    }
    for face in faces {
        let mut face = face.to_vec();
        if face[0].1 < 0. {
            face.reverse();
        }
        let face: Vec<Vec3> = face.into_iter().map(|p| p.0).collect();
        b.polygon(&face, Part::Wall, false);
    }
    if code == Openings::BalconySlab {
        for (y, near, far) in [(hi.y, hi.z, lo.z), (lo.y, lo.z, hi.z)] {
            let floor = [
                v(lo.x, y, near),
                v(hi.x, y, near),
                v(hi.x, y, far),
                v(lo.x, y, far),
            ];
            b.polygon(&floor, Part::Wall, false);
        }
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
            let near = nears().nth(index - 2).unwrap();
            let floors = near.floors;
            let decks = air
                .solid
                .iter()
                .filter(|[lo, hi]| hi.z - lo.z > 0.07 && hi.x - lo.x > 0.1 && hi.y < 0.99);
            let ledge = if near.style == Openings::Recessed {
                0
            } else {
                2 * 3
            };
            let stacks = 2 * near.runs.unwrap_or(2);
            assert_eq!(decks.count(), stacks * (floors - 1) + ledge);
            assert_eq!(air.court, near.court);
        }
    }

    #[test]
    fn both_tiers_match_and_guards_stay_above_grade_inside_the_footprint() {
        let meshes: Vec<_> = variants().collect();
        assert_eq!(meshes.len(), SLABS + 14 * RUNS.len());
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
            let near = index.checked_sub(2).and_then(|k| nears().nth(k));
            let court = near.is_some_and(|n| n.court);
            let floors = near.map_or(0, |n| n.floors);
            let style = near.map_or(STYLES[index % 2], |n| n.style);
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
                    assert_eq!(code, style as u8);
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

    /// The faces at the front look out, and a floor's top looks up.
    #[test]
    fn a_slabs_balconies_face_outward() {
        for mesh in variants().skip(SLABS) {
            let three = |at| match mesh.attribute(at) {
                Some(VertexAttributeValues::Float32x3(v)) => v.clone(),
                _ => panic!("three floats"),
            };
            let (at, normal) = (
                three(Mesh::ATTRIBUTE_POSITION),
                three(Mesh::ATTRIBUTE_NORMAL),
            );
            let index: Vec<usize> = mesh.indices().unwrap().iter().collect();
            let mut out = 0;
            for t in index.chunks(3) {
                let [a, b, c] = [t[0], t[1], t[2]].map(|k| Vec3::from(at[k]));
                let n = Vec3::from(normal[t[0]]);
                assert!((b - a).cross(c - a).dot(n) > 0., "the winding");
                if n.z.abs() > 0.5 && [a, b, c].iter().all(|p| p.z.abs() == EDGE) {
                    assert!(n.z * a.z > 0.);
                    out += 1;
                }
            }
            assert!(out > 100);
        }
    }

    #[test]
    fn a_slab_has_a_mesh_of_its_storeys_and_length() {
        let slab = |width: f64, floors: usize, distant: bool| {
            let b = wing(width, 18., floors as f32 * 3.1);
            variant(regional_index(Design::SlabFlats), &b, distant).unwrap()
        };
        assert!(slab(80., 20, true) < 2);
        for (width, runs) in [(40., 3), (66., 3), (67., 5), (110., 5)] {
            assert_eq!(bays(width as f32), RUN * runs + 1);
            for floors in (STOREYS[0]..=STOREYS[1]).step_by(2) {
                let near = nears().nth(slab(width, floors, false) - 2).unwrap();
                assert_eq!((near.floors, near.runs), (floors, Some(runs)));
                for bay in near.front() {
                    // The middle of each stretch lies in a bay with doors, or not, as it has.
                    let mid = (bay.across[0] + bay.across[1]) / 2. + 0.5;
                    let at = (mid * bays(width as f32) as f32) as usize;
                    assert_eq!(has_doors(width as f32, at), bay.balcony);
                }
            }
        }
    }
}

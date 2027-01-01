//! Where the drawn roads' surface is: what the buses drive on
//! ([`timefly_core::transport::buses::drive::Roads`]).
use std::collections::HashMap;

use crate::prelude::*;
use crate::survey_types::Chunk;
use crate::survey_types::Piece;
use timefly_core::lookup::examined;

/// The side (m) of the squares the strips are filed under.
const CELL_M: f64 = 16.0;
/// How far (m) past its edges a strip still holds a point: neighbours meet at an angle.
const SLACK_M: f32 = 0.4;
/// A road that runs another way is taken only when it lies this much (m) nearer in height, or
/// there is no other.
const ASKEW_M: f64 = 1.0;
/// How nearly along it a road must run (a cosine).
const ALONG: f64 = 0.8;

/// The strips of road drawn in one survey chunk, filed by the ground they cover, and where its
/// traffic signals stand.
#[derive(Clone, Debug, Default)]
pub struct Surface {
    cells: HashMap<IVec2, Vec<[Vec3; 4]>>,
    slabs: HashMap<IVec2, Vec<[Vec3; 4]>>,
    signals: Vec<DVec2>,
}

fn cell(at: DVec2) -> IVec2 {
    (at / CELL_M).floor().as_ivec2()
}

fn insert_quad(cells: &mut HashMap<IVec2, Vec<[Vec3; 4]>>, corners: [Vec3; 4]) {
    let ground = corners.map(|p| p.as_dvec3().xz());
    let low = ground.into_iter().fold(DVec2::MAX, DVec2::min);
    let high = ground.into_iter().fold(DVec2::MIN, DVec2::max);
    let (from, to) = (cell(low), cell(high));
    for x in from.x..=to.x {
        for z in from.y..=to.y {
            cells.entry(IVec2::new(x, z)).or_default().push(corners);
        }
    }
}

impl Surface {
    pub fn new(chunk: &Chunk) -> Surface {
        let strips = chunk.roads.iter().map(|s| s.corners);
        let spans = chunk.freeways.iter().map(|s| s.corners);
        let mut cells: HashMap<IVec2, Vec<[Vec3; 4]>> = HashMap::new();
        for corners in strips.chain(spans) {
            insert_quad(&mut cells, corners);
        }
        let mut slabs: HashMap<IVec2, Vec<[Vec3; 4]>> = HashMap::new();
        let mut signals = Vec::new();
        for piece in &chunk.street {
            match piece {
                Piece::Slab {
                    edge,
                    rise,
                    outer,
                    colour,
                    ..
                } if crate::paving::is_walk(*colour) => {
                    insert_quad(
                        &mut slabs,
                        [
                            edge[0] + Vec3::Y * *rise,
                            edge[1] + Vec3::Y * *rise,
                            outer[1],
                            outer[0],
                        ],
                    );
                }
                Piece::Signal { at, .. } => signals.push(at.as_dvec3().xz()),
                _ => {}
            }
        }
        Surface {
            cells,
            slabs,
            signals,
        }
    }

    /// Whether a traffic signal stands within `reach_m` of `at`.
    pub fn signal_near(&self, at: DVec2, reach_m: f64) -> bool {
        examined("Surface::signal_near", &self.signals).any(|p| p.distance(at) < reach_m)
    }

    /// The heights (m) of the roads drawn at `at`, each with whether it runs along `way`.
    fn heights(&self, at: DVec2, way: DVec2) -> impl Iterator<Item = (f64, bool)> {
        let strips = self.cells.get(&cell(at)).into_iter().flatten();
        examined("Surface::heights", strips).filter_map(move |corners| {
            let along = (corners[1] - corners[0]).as_dvec3().xz();
            let runs = along.normalize_or_zero().dot(way).abs() > ALONG;
            Some((f64::from(height_on(corners, at)?), runs))
        })
    }

    /// Whether a road runs along `way` at `at`.
    pub fn runs(&self, at: DVec2, way: DVec2) -> bool {
        self.heights(at, way).any(|(_, runs)| runs)
    }

    /// The height (m) of the road at `at` that runs along `way`, the nearest to `from` or else
    /// the highest.
    pub fn height_m(&self, at: DVec2, way: DVec2, from: Option<f64>) -> Option<f64> {
        let off = |&(h, runs): &(f64, bool)| match from {
            Some(from) => (h - from).abs() + if runs { 0.0 } else { ASKEW_M },
            None if runs => -h,
            None => f64::MAX,
        };
        let nearest = self
            .heights(at, way)
            .min_by(|a, b| off(a).total_cmp(&off(b)));
        nearest.map(|(h, _)| h)
    }

    /// The top height (m) of the sidewalk slab at `at`, nearest to `from` or else the highest.
    pub fn slab_height_m(&self, at: DVec2, from: Option<f64>) -> Option<f64> {
        let quads = self.slabs.get(&cell(at))?;
        let off = |&h: &f64| match from {
            Some(from) => (h - from).abs(),
            None => -h,
        };
        examined("Surface::slab_height_m", quads)
            .filter_map(|corners| Some(f64::from(height_on(corners, at)?)))
            .min_by(|a, b| off(a).total_cmp(&off(b)))
    }
}

/// The height of a strip at a point, if it covers it. Its corners go up one side and back down
/// the other.
fn height_on([a, b, c, d]: &[Vec3; 4], at: DVec2) -> Option<f32> {
    // From the strip's own corner: the region is too wide for single precision.
    let p = (at - a.as_dvec3().xz()).as_vec2();
    let [b2, c2, d2] = [b, c, d].map(|q| (*q - *a).xz());
    let along = |from: Vec2, to: Vec2| {
        let d = to - from;
        let length = d.length().max(0.01);
        ((p - from).dot(d) / (length * length), SLACK_M / length)
    };
    let (t, slack) = along(d2 * 0.5, (b2 + c2) * 0.5);
    if !(-slack..=1.0 + slack).contains(&t) {
        return None;
    }
    let (u, slack) = along(b2 * t, d2.lerp(c2, t));
    (-slack..=1.0 + slack)
        .contains(&u)
        .then(|| a.y.lerp(b.y, t).lerp(d.y.lerp(c.y, t), u))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strip(from: [f32; 3], to: [f32; 3]) -> [Vec3; 4] {
        let (a, b) = (Vec3::from(from), Vec3::from(to));
        let side = (b - a).with_y(0.0).normalize().cross(Vec3::Y) * 4.0;
        [a - side, b - side, b + side, a + side]
    }

    fn surface(strips: &[[Vec3; 4]]) -> Surface {
        let mut chunk = Chunk::default();
        let dark = [50; 3];
        chunk.freeways = strips
            .iter()
            .map(|&s| crate::roads::freeway::Span::ordinary(s, dark, None))
            .collect();
        Surface::new(&chunk)
    }

    #[test]
    fn a_sloping_road_has_its_height_at_every_point_and_none_beside_it() {
        let s = surface(&[strip([1000.0, 10.0, 50.0], [1040.0, 14.0, 50.0])]);
        let at = |x, z| s.height_m(DVec2::new(x, z), DVec2::X, None);
        for (x, h) in [(1000.0, 10.0), (1010.0, 11.0), (1040.0, 14.0)] {
            for z in [46.5, 50.0, 53.9] {
                assert!((at(x, z).unwrap() - h).abs() < 1e-3, "{x} {z}");
            }
        }
        assert_eq!(at(1010.0, 55.0), None);
        assert_eq!(at(1045.0, 50.0), None);
        assert_eq!(at(-90.0, 50.0), None);
    }

    #[test]
    fn signals_are_found_only_near_where_they_stand() {
        let mut chunk = Chunk::default();
        chunk.street.push(Piece::Signal {
            at: Vec3::new(30.0, 1.0, 40.0),
            arm: 0.0,
            reach: 0.0,
            faces: vec![0.0],
            pedestrian: vec![],
            style: Default::default(),
        });
        let s = Surface::new(&chunk);
        assert!(s.signal_near(DVec2::new(20.0, 40.0), 12.0));
        assert!(!s.signal_near(DVec2::new(10.0, 40.0), 12.0));
    }

    #[test]
    fn a_bus_stays_on_its_own_road_under_and_over_a_bridge() {
        let s = surface(&[
            strip([0.0, 1.0, 0.0], [40.0, 1.0, 0.0]),
            strip([20.0, 7.0, -20.0], [20.0, 7.0, 20.0]),
        ]);
        let at = DVec2::new(20.0, 0.0);
        assert_eq!(s.height_m(at, DVec2::X, Some(1.2)), Some(1.0));
        assert_eq!(s.height_m(at, DVec2::Y, Some(6.8)), Some(7.0));
        // Coming on, it takes the road that runs its way.
        assert_eq!(s.height_m(at, -DVec2::X, None), Some(1.0));
        assert_eq!(s.height_m(at, DVec2::Y, None), Some(7.0));
    }

    #[test]
    fn walk_slabs_return_sloped_top_height_and_ignore_cycle_tracks() {
        let mut chunk = Chunk::default();
        chunk.street.push(Piece::Slab {
            edge: [Vec3::new(0.0, 2.0, 0.0), Vec3::new(20.0, 4.0, 0.0)],
            rise: 0.15,
            outer: [Vec3::new(0.0, 2.15, 3.0), Vec3::new(20.0, 4.15, 3.0)],
            back: 0.15,
            quay: false,
            colour: crate::paving::CONCRETE,
        });
        chunk.street.push(Piece::Slab {
            edge: [Vec3::new(0.0, 2.0, 4.0), Vec3::new(20.0, 4.0, 4.0)],
            rise: 0.08,
            outer: [Vec3::new(0.0, 2.08, 6.0), Vec3::new(20.0, 4.08, 6.0)],
            back: 0.0,
            quay: false,
            colour: crate::street_kit::CYCLE_PAVING[1],
        });
        let s = Surface::new(&chunk);
        assert!((s.slab_height_m(DVec2::new(0.0, 1.5), None).unwrap() - 2.15).abs() < 1e-3);
        assert!((s.slab_height_m(DVec2::new(10.0, 1.5), None).unwrap() - 3.15).abs() < 1e-3);
        assert!((s.slab_height_m(DVec2::new(20.0, 1.5), None).unwrap() - 4.15).abs() < 1e-3);
        assert_eq!(s.slab_height_m(DVec2::new(10.0, 5.0), None), None);
    }
}

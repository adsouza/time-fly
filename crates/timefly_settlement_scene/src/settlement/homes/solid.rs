//! What the fly meets of the open homes, put in the place of their buildings' own boxes.

use std::sync::Arc;

use bevy::prelude::*;
use timefly_core::flight::obstacles::{Obstacle, SlabBottom};
use timefly_homes::build::Inside;
use timefly_homes::facade::Rect;
use timefly_homes::patch::Solid;
use timefly_homes::solids::outside_of;

use super::{Key, Stand};
use crate::scene::obstacles::BoxObstacles;

type Chunks = Arc<Vec<Arc<[Obstacle]>>>;

/// The settlements' list of boxes as this module last found it and left it.
#[derive(Default)]
pub(super) struct Boxes {
    /// Theirs, with every building shut.
    base: Chunks,
    /// Ours, for the homes entered then.
    ours: Option<Chunks>,
    entered: Vec<Key>,
}

/// One building's change of boxes.
pub(super) struct Instead<'a> {
    /// Its tile's own boxes, the chunk of the list it is in; none for a mapped building, whose
    /// boxes the survey's own chunks keep.
    pub tile: Option<&'a Arc<[Obstacle]>>,
    pub own: &'a [Obstacle],
    pub outer: &'a [Obstacle],
    pub inner: &'a [Obstacle],
}

impl Boxes {
    /// Writes the list with the `homes` open, if they have `changed`, the fly has come near the
    /// inside of others, or the settlements have written a list of their own since.
    pub(super) fn publish(
        &mut self,
        boxes: &mut BoxObstacles,
        homes: &[Instead],
        entered: Vec<Key>,
        changed: bool,
    ) {
        let theirs = self
            .ours
            .as_ref()
            .is_none_or(|ours| !Arc::ptr_eq(ours, &boxes.0));
        if theirs {
            self.base = Arc::clone(&boxes.0);
        } else if !changed && entered == self.entered {
            return;
        }
        self.entered = entered;
        if homes.is_empty() {
            self.ours = None;
            if !theirs {
                boxes.0 = Arc::clone(&self.base);
            }
            return;
        }
        let mapped = homes.iter().filter(|h| h.tile.is_none());
        let mapped: Arc<[Obstacle]> = mapped
            .flat_map(|h| h.outer.iter().chain(h.inner).copied())
            .collect();
        let settled = self.base.iter().map(|c| edited(c, homes));
        let ours: Chunks = Arc::new(settled.chain([mapped]).collect());
        boxes.0 = Arc::clone(&ours);
        self.ours = Some(ours);
    }
}

/// A tile's boxes with its `homes` open.
fn edited(chunk: &Arc<[Obstacle]>, homes: &[Instead]) -> Arc<[Obstacle]> {
    let here = || {
        homes
            .iter()
            .filter(|h| h.tile.is_some_and(|t| Arc::ptr_eq(t, chunk)))
    };
    if here().next().is_none() {
        return Arc::clone(chunk);
    }
    let kept = chunk
        .iter()
        .filter(|o| !here().any(|h| h.own.contains(o)))
        .copied();
    let new = here().flat_map(|h| h.outer.iter().chain(h.inner).copied());
    kept.chain(new).collect()
}

/// `solids` of a building's own axes, in the region.
pub(super) fn placed(stand: &Stand, solids: &[Solid]) -> Vec<Obstacle> {
    let turned = |s: &Solid| Obstacle::OrientedBox {
        centre_m: stand.region(s.centre),
        half_m: s.half,
        yaw: stand.yaw as f32 + (-s.along.y).atan2(s.along.x),
    };
    solids.iter().map(turned).collect()
}

/// What the building at `stand` meets the air with: what is left of its `own` boxes outside of
/// its rooms, and its walls with their open windows.
pub(super) fn outer(stand: &Stand, own: &[Obstacle], inside: &Inside) -> Vec<Obstacle> {
    let mut out = Vec::new();
    for o in own {
        let Obstacle::OrientedBox {
            centre_m,
            mut half_m,
            yaw,
        } = *o
        else {
            out.push(*o);
            continue;
        };
        if (f64::from(yaw) - stand.yaw).sin().abs() > 0.5 {
            // The building's axes are a quarter turn from its boxes'.
            half_m = half_m.zyx();
        }
        let centre = stand.own(centre_m);
        let mut parts = vec![[centre - half_m, centre + half_m]];
        for h in inside.hollow.iter().chain(&inside.before) {
            parts = parts.into_iter().flat_map(|p| outside_of(p, h)).collect();
        }
        let solids: Vec<Solid> = parts
            .into_iter()
            .map(|[lo, hi]| Solid::between(lo, hi))
            .collect();
        out.extend(placed(stand, &solids));
    }
    out.extend(placed(stand, &inside.outer));
    out
}

/// How deep (m) the roof over the homes is.
const ROOF_M: f32 = 0.1;

/// What the mapped building at `stand` meets the air with: what is left of its `own` slabs
/// outside of the parts `taken` by its homes, each up to its own height (m) and with a roof over
/// it, and their walls.
pub(super) fn mapped_outer(
    stand: &Stand,
    own: &[Obstacle],
    taken: &[(Rect, f32)],
    walls: &[Solid],
) -> Vec<Obstacle> {
    let mut out = placed(stand, walls);
    for o in own {
        let Obstacle::Slab { top, bottom } = *o else {
            out.push(*o);
            continue;
        };
        let mut left = vec![top.map(|p| stand.own(p.as_dvec3())).to_vec()];
        for (part, up_to) in taken {
            let under = SlabBottom::Foundation(stand.foot.y as f32 + up_to - ROOF_M);
            let mut rest = Vec::new();
            for face in left {
                let (within, beside) = parted(&face, part);
                out.extend(slabs(stand, &within, under));
                rest.extend(beside);
            }
            left = rest;
        }
        out.extend(left.iter().flat_map(|p| slabs(stand, p, bottom)));
    }
    out
}

/// The parts of a face within `r` and outside of it, seen from above.
fn parted(face: &[Vec3], r: &Rect) -> (Vec<Vec3>, Vec<Vec<Vec3>>) {
    let mut rest = face.to_vec();
    let mut beside = Vec::new();
    for (axis, line, way) in [
        (Vec3::X, r.lo.x, -1.0),
        (Vec3::X, r.hi.x, 1.0),
        (Vec3::Z, r.lo.y, -1.0),
        (Vec3::Z, r.hi.y, 1.0),
    ] {
        let past = |p: Vec3| (p.dot(axis) - line) * way;
        let (mut over, mut under) = (Vec::new(), Vec::new());
        for (i, &p) in rest.iter().enumerate() {
            let q = rest[(i + 1) % rest.len()];
            let (a, b) = (past(p), past(q));
            if a >= 0.0 {
                over.push(p);
            }
            if a <= 0.0 {
                under.push(p);
            }
            if a * b < 0.0 {
                let m = p.lerp(q, a / (a - b));
                over.push(m);
                under.push(m);
            }
        }
        beside.push(over);
        rest = under;
    }
    (rest, beside)
}

/// The convex `face` of the building's own axes as slabs down to `bottom`.
fn slabs(stand: &Stand, face: &[Vec3], bottom: SlabBottom) -> Vec<Obstacle> {
    /// Nothing under this large (m²) is kept.
    const LEAST_M2: f32 = 2e-3;
    let fan = (2..face.len()).map(|i| [face[0], face[i - 1], face[i]]);
    fan.filter(|[a, b, c]| (*b - *a).cross(*c - *a).y / 2.0 > LEAST_M2)
        .map(|t| Obstacle::Slab {
            top: t.map(|p| stand.region(p).as_vec3()),
            bottom,
        })
        .collect()
}

//! Questions the landmark crates' tests ask of a model, and the world sites they build.

use crate::models::{Lod, Model};
use crate::prelude::*;
use timefly_core::deep_time::YearsBp;
use timefly_core::landmarks::params::Params;
use timefly_core::landmarks::{standing_at, table::shipped};

/// The shipped world site `id` as it stood in `year`, built by a crate's `build`.
pub fn world_site(
    id: &str,
    year: i32,
    lod: Lod,
    build: impl Fn(&str, Option<&str>, Option<[f32; 2]>, Lod) -> Option<Model>,
) -> Model {
    let e = shipped().entries.iter().find(|e| e.id == id).unwrap();
    let stage = standing_at(e, YearsBp::of_year(year)).unwrap();
    let Params::WorldSite(ws) = &stage.params else {
        panic!("{id} is not a world site");
    };
    build(&ws.site, ws.phase.as_deref(), None, lod).unwrap()
}

/// Whether a collider holds `(x, y, z)`, as if none were turned.
pub fn occupied(m: &Model, x: f32, y: f32, z: f32) -> bool {
    m.colliders
        .iter()
        .any(|b| (Vec3::new(x, y, z) - b.centre).abs().cmple(b.half).all())
}

/// Whether a collider holds `p` or its edge does, as if none were turned.
pub fn hits(m: &Model, p: Vec3) -> bool {
    m.colliders
        .iter()
        .any(|c| ((p - c.centre).abs() - c.half).max_element() <= 0.0)
}

/// Whether a collider, turned as it is, holds `p`.
pub fn blocked(m: &Model, p: Vec3) -> bool {
    m.colliders.iter().any(|c| {
        let d = p - c.centre;
        let flat = Vec2::from_angle(c.yaw).rotate(d.xz());
        flat.x.abs() <= c.half.x && d.y.abs() <= c.half.y && flat.y.abs() <= c.half.z
    })
}

/// The first place on the way from `a` to `b` where a collider stops the fly.
pub fn stopped(m: &Model, a: Vec3, b: Vec3) -> Option<Vec3> {
    let n = (3. * (b - a).length()).ceil() as usize;
    (0..=n)
        .map(|i| a.lerp(b, i as f32 / n as f32))
        .find(|p| blocked(m, *p))
}

/// The height of the highest vertex.
pub fn top(m: &Model) -> f32 {
    m.triangles()
        .flatten()
        .map(|p| p.y)
        .fold(f32::MIN, f32::max)
}

//! London's two Tates: the national collection of British art on Millbank, open since 1897, and
//! the modern one in the power station on Bankside, since 2000. The fly may go into both. Their
//! pictures are the Guggenheim's parodies and more, each gallery with those of its own kind.
mod britain;
mod modern;

use super::galleries::*;
use super::*;
use crate::interiors::{deco_box, solid_box, wall};
use crate::world::facade::{Head, Opening, Wall, bays};

const GILT: Colour = [186, 146, 74];
const EBONY: Colour = [40, 37, 35];
const BENCH: Colour = [92, 66, 44];

/// One of the two.
pub(super) fn build(s: &mut Site, name: &str) {
    match name {
        "tate-britain" => britain::draw(s),
        _ => modern::draw(s),
    }
}

/// A picture that hangs in a Tate: what [`Canvas`] says, and the year of the original.
type Work = (&'static str, f32, i32);

/// A lamp of a warm `strength` at `at` in `room`.
fn lamp(s: &mut Site, strength: f32, at: Vec3, reach: f32, room: [Vec3; 2]) {
    let warm = Vec3::new(1., 0.9, 0.74) * strength;
    s.m.light_in(warm, at, reach, room);
}

/// Pale daylight from a skylight at `at`.
fn daylight(s: &mut Site, strength: f32, at: Vec3, reach: f32, room: [Vec3; 2]) {
    let day = Vec3::new(0.92, 0.96, 1.) * strength;
    s.m.light_in(day, at, reach, room);
}

/// Hangs `works` in a row on `side` between `from` and `to` along it, evenly, their middles at
/// `y`. None is over `most` tall, nor wider than its share of the wall.
fn row(
    s: &mut Site,
    frame: Colour,
    side: Wall,
    [from, to]: [f32; 2],
    y: f32,
    most: f32,
    works: &[Work],
) {
    let share = (to - from) / works.len().max(1) as f32;
    for (k, &(name, shape, _)) in works.iter().enumerate() {
        let high = most.min((share - 0.9) / (shape * 0.92 + 0.12));
        let u = from + share * (k as f32 + 0.5);
        framed(s, frame, side, (name, shape), [u, y], high);
    }
}

/// A long seat with nothing to lean on, `long` along `x` and `wide` along `z`.
fn bench(s: &mut Site, [x, z]: [f32; 2], y: f32, [long, wide]: [f32; 2]) {
    let half = v(long / 2., 0., wide / 2.);
    let at = v(x, y, z);
    solid_box(
        &mut s.m,
        BENCH,
        at - half + Vec3::Y * 0.34,
        at + half + Vec3::Y * 0.46,
    );
    let foot = half * 0.7;
    deco_box(&mut s.m, EBONY, at - foot, at + foot + Vec3::Y * 0.34);
}

/// A moulding round the walls of the block at `at`, from `y[0]` to `y[1]`, which stands `proud` of
/// them. Unlike [`Site::course`] it leaves the inside free, for a block with rooms in it.
fn moulding(s: &mut Site, c: Colour, [x, z, w, d]: [f32; 4], y: [f32; 2], proud: f32) {
    const DEEP: f32 = 0.2;
    let (a, b) = (w / 2. + proud, d / 2. + proud);
    let thick = proud + DEEP;
    for side in [-1., 1.] {
        let (dx, dz) = (side * (a - thick / 2.), side * (b - thick / 2.));
        for [cx, cz, w, d] in [
            [x, z + dz, 2. * a, thick],
            [x + dx, z, thick, 2. * (b - thick)],
        ] {
            let half = v(w / 2., 0., d / 2.);
            let at = v(cx, 0., cz);
            deco_box(
                &mut s.m,
                c,
                at - half + Vec3::Y * y[0],
                at + half + Vec3::Y * y[1],
            );
        }
    }
}

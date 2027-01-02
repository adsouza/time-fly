//! The rooms themselves as patches: their floors, walls and ceilings with the gaps in them, the
//! frames and reveals of windows and doors, curtains, stairs, and what shows outside of a window
//! that stands open.

use bevy_math::{Vec2, Vec3};
use timefly_core::deep_time::YearCe;

use crate::facade::Rect;
use crate::layout::Role;
use crate::patch::{Patch, Stand, Surface as S, Tint, block, flat, mix, shade, tint};
use crate::plan::{Gap, Home, Opening, Room, Run, Stair};
use crate::shell::Slope;
use crate::stock::{Plumbing, plumbing};
use crate::style::{Style, Tradition as T, modern};

/// The finest the walls and floors are cut (m), for the light to fall off across them.
const GRAIN_M: f32 = 0.55;

/// The part of the convex `shape` where `side(p) >= 0`.
fn clip(shape: &[Vec2], side: impl Fn(Vec2) -> f32) -> Vec<Vec2> {
    let mut out = Vec::with_capacity(shape.len() + 1);
    for (k, &p) in shape.iter().enumerate() {
        let q = shape[(k + 1) % shape.len()];
        let (a, b) = (side(p), side(q));
        if a >= 0.0 {
            out.push(p);
        }
        if a * b < 0.0 {
            out.push(p.lerp(q, a / (a - b)));
        }
    }
    out
}

/// `lo` to `hi` cut at every one of `at` within and into steps no longer than
/// [`GRAIN_M`].
fn steps(lo: f32, hi: f32, at: impl IntoIterator<Item = f32>) -> Vec<f32> {
    cut_up(lo, hi, at, GRAIN_M)
}

fn cut_up(lo: f32, hi: f32, at: impl IntoIterator<Item = f32>, grain: f32) -> Vec<f32> {
    let mut marks: Vec<f32> = at
        .into_iter()
        .filter(|x| *x > lo + 1e-3 && *x < hi - 1e-3)
        .collect();
    marks.extend([lo, hi]);
    marks.sort_by(f32::total_cmp);
    marks.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
    let mut out = vec![lo];
    for pair in marks.windows(2) {
        let n = ((pair[1] - pair[0]) / grain).ceil().max(1.0);
        out.extend((1..=n as u32).map(|k| pair[0] + (pair[1] - pair[0]) * k as f32 / n));
    }
    out
}

/// What faces a room's walls, floor and ceiling.
struct Finish {
    wall: (S, Tint),
    dado: Option<((S, Tint), f32)>,
    skirting: Option<Tint>,
    floor: (S, Tint),
    ceiling: (S, Tint),
}

fn finish(style: &Style, room: &Room, seed: u32) -> Finish {
    let new = modern(style.tradition);
    let mut f = Finish {
        wall: style.wall,
        dado: style.dado.map(|d| (d, 0.95)),
        skirting: (new && style.trim != style.wall.1).then_some(style.trim),
        floor: style.floor,
        ceiling: style.ceiling,
    };
    if new {
        // Each room of a new house is papered or painted a little apart from the next.
        let hue = style.cloth[(seed % 3) as usize];
        f.wall.1 = mix(f.wall.1, hue, 0.05 + 0.05 * (seed >> 3 & 3) as f32);
    }
    let piped = matches!(plumbing(style, seed), Plumbing::Seat | Plumbing::Squat);
    let hard = room.role == Role::Bath
        || (room.role == Role::Kitchen && style.year >= YearCe(1910.0) && new);
    if hard && (piped || new) {
        let tiling = &style.tiling;
        f.floor = tiling.floor;
        f.wall = (S::Plaster, mix(f.wall.1, [0.8, 0.8, 0.78], 0.5));
        if room.role == Role::Bath {
            f.dado = Some((tiling.wall, tiling.high));
        }
    } else if room.role == Role::Bath {
        f.floor = (S::Tiles, tint(0x9c8f7a));
    } else if room.role == Role::Kitchen && room.storey == 0 && f.floor.0 == S::Matting {
        // Nobody cooks over matting: the kitchen's floor is the bare ground.
        f.floor = (S::Earth, tint(0x7d6a50));
    }
    f
}

/// Everything that a room's shell shows, in the building's axes.
pub fn room(home: &Home, index: usize, style: &Style, out: &mut Vec<Patch>) {
    let r = &home.rooms[index];
    let face = finish(style, r, home.seed.rotate_left(index as u32 * 5));
    let below = home
        .stairs
        .iter()
        .find(|s| s.storey + 1 == r.storey && r.bounds().meets(&s.rect));
    let above = home
        .stairs
        .iter()
        .find(|s| s.storey == r.storey && r.bounds().meets(&s.rect));
    ground(r, &face, below, out);
    ceiling(r, &face, above, out);
    for run in &r.walls {
        wall(r, run, &face, out);
        for o in &run.openings {
            opening(r, run, o, style, &face, out);
        }
    }
    let flat_top = r.roof.is_empty();
    if let Some(beam) = style
        .beams
        .filter(|_| flat_top && r.square() && r.role != Role::Bath)
    {
        beams(r, beam, above, out);
    }
    if let Some(stair) = above {
        flight(stair, style, out);
    }
}

/// What a shop's room is finished in: its walls, their tiled or panelled part and how high it is,
/// the skirting, the floor and the ceiling.
pub(crate) struct ShopFinish {
    pub wall: (S, Tint),
    pub dado: Option<((S, Tint), f32)>,
    pub skirting: Tint,
    pub floor: (S, Tint),
    pub ceiling: (S, Tint),
}

/// The floor, the ceiling and the walls of a shop's room, its openings left bare.
pub(crate) fn shop(r: &Room, finish: ShopFinish, out: &mut Vec<Patch>) {
    let face = Finish {
        wall: finish.wall,
        dado: finish.dado,
        skirting: Some(finish.skirting),
        floor: finish.floor,
        ceiling: finish.ceiling,
    };
    ground(r, &face, None, out);
    ceiling(r, &face, None, out);
    for run in &r.walls {
        wall(r, run, &face, out);
    }
}

/// The cells of the floor's plan within the room's walls and out of `hole`, no wider than
/// `grain`.
fn cells(r: &Room, hole: Option<Rect>, grain: f32, mut each: impl FnMut(&[Vec2])) {
    let (b, outline) = (r.bounds(), r.outline());
    let edges = |k: usize| hole.into_iter().flat_map(move |h| [h.lo[k], h.hi[k]]);
    let (xs, zs) = (
        cut_up(b.lo.x, b.hi.x, edges(0), grain),
        cut_up(b.lo.y, b.hi.y, edges(1), grain),
    );
    for x in xs.windows(2) {
        for z in zs.windows(2) {
            let cell = Rect::new([x[0], z[0]], [x[1], z[1]]);
            if hole.is_some_and(|h| h.holds(cell.mid())) {
                continue;
            }
            let mut shape = vec![
                cell.lo,
                Vec2::new(cell.hi.x, cell.lo.y),
                cell.hi,
                Vec2::new(cell.lo.x, cell.hi.y),
            ];
            if !r.square() {
                for k in 0..outline.len() {
                    let (a, b) = (outline[k], outline[(k + 1) % outline.len()]);
                    shape = clip(&shape, |p| (p - a).dot((b - a).perp()));
                }
            }
            if shape.len() > 2 {
                each(&shape);
            }
        }
    }
}

/// Fans the convex `shape` into patches at the heights `y` gives, facing up or down.
fn fan(shape: &[Vec2], y: impl Fn(Vec2) -> f32, up: bool, (s, c): (S, Tint), out: &mut Vec<Patch>) {
    let at = |p: Vec2| Vec3::new(p.x, y(p), p.y);
    let mut k = 1;
    while k + 1 < shape.len() {
        let last = shape[(k + 2).min(shape.len() - 1)];
        // The plan runs with the clock seen from above.
        let mut quad = [shape[0], shape[k], shape[k + 1], last].map(at);
        if up {
            quad.swap(1, 3);
            if last == shape[k + 1] {
                quad = [shape[0], shape[k + 1], shape[k], shape[k]].map(at);
            }
        }
        let mut patch = flat(s, c, quad, Vec2::ZERO);
        patch.uv = quad.map(|p| Vec2::new(p.x, p.z) / s.repeat_m());
        out.push(patch);
        k += 2;
    }
}

fn ground(r: &Room, face: &Finish, below: Option<&Stair>, out: &mut Vec<Patch>) {
    cells(r, below.map(|s| s.rect), GRAIN_M, |shape| {
        fan(shape, |_| r.y[0], true, face.floor, out)
    });
    // The edges of the stairwell.
    if let Some(s) = below {
        well(s, r.y[0], -0.2, face.floor.1, out);
    }
}

/// The four sides of a stair's opening, from `y` by `down`, facing into it.
fn well(s: &Stair, y: f32, down: f32, c: Tint, out: &mut Vec<Patch>) {
    let r = s.rect;
    let corners = [
        r.lo,
        Vec2::new(r.hi.x, r.lo.y),
        r.hi,
        Vec2::new(r.lo.x, r.hi.y),
    ];
    let (lo, hi) = (y.min(y + down), y.max(y + down));
    for k in 0..4 {
        let (a, b) = (corners[k], corners[(k + 1) % 4]);
        let at = |p: Vec2, y: f32| Vec3::new(p.x, y, p.y);
        out.push(flat(
            S::Plaster,
            shade(c, 0.8),
            [at(a, lo), at(b, lo), at(b, hi), at(a, hi)],
            Vec2::ZERO,
        ));
    }
}

fn ceiling(r: &Room, face: &Finish, above: Option<&Stair>, out: &mut Vec<Patch>) {
    let level = [Slope {
        top: r.y[1],
        fall: Vec2::ZERO,
    }];
    let slopes: &[Slope] = if r.roof.is_empty() { &level } else { &r.roof };
    // A tent's door and vent are gaps in its slope.
    let over = |w: &Run| r.over((w.a + w.b) / 2.0);
    let gaps: Vec<(&Run, Rect)> = r
        .walls
        .iter()
        .flat_map(|w| w.openings.iter().map(move |o| (w, o.rect)))
        .filter(|(w, o)| o.hi.y > over(w))
        .collect();
    let gone = |p: Vec2, y: f32| {
        gaps.iter().any(|(w, o)| {
            let d = p - w.a;
            o.holds(Vec2::new(d.dot(w.dir()), y)) && d.dot(w.inward()) < 1.6
        })
    };
    let grain = if gaps.is_empty() { GRAIN_M } else { 0.14 };
    cells(r, above.map(|s| s.rect), grain, |shape| {
        for (i, slope) in slopes.iter().enumerate() {
            let mut own = shape.to_vec();
            for (j, other) in slopes.iter().enumerate().filter(|(j, _)| *j != i) {
                // Where two lie together the first has it.
                let tie = if j < i { -1e-5 } else { 0.0 };
                own = clip(&own, |p| other.at(p) - slope.at(p) + tie);
            }
            let mid = own.iter().sum::<Vec2>() / own.len().max(1) as f32;
            if own.len() > 2 && !gone(mid, slope.at(mid)) {
                fan(&own, |p| slope.at(p), false, face.ceiling, out);
            }
        }
    });
}

fn beams(r: &Room, c: Tint, above: Option<&Stair>, out: &mut Vec<Patch>) {
    let b = r.bounds();
    let size = b.size();
    let along_x = size.x < size.y;
    let long = size.max_element();
    let n = (long / 0.95).floor().max(1.0);
    for k in 0..n as u32 {
        let at = (k as f32 + 0.5) / n * long;
        let rect = if along_x {
            Rect::new([b.lo.x, b.lo.y + at - 0.06], [b.hi.x, b.lo.y + at + 0.06])
        } else {
            Rect::new([b.lo.x + at - 0.06, b.lo.y], [b.lo.x + at + 0.06, b.hi.y])
        };
        if above.is_none_or(|s| !s.rect.meets(&rect)) {
            let at = |p: Vec2, y: f32| Vec3::new(p.x, y, p.y);
            block(
                S::Wood,
                c,
                at(rect.lo, r.y[1] - 0.13),
                at(rect.hi, r.y[1]),
                out,
            );
        }
    }
}

fn wall(r: &Room, run: &Run, face: &Finish, out: &mut Vec<Patch>) {
    let (long, floor) = (run.length(), r.y[0]);
    let over = |u: f32| {
        let p = run.at(u, 0.0, 0.0);
        r.over(Vec2::new(p.x, p.z))
    };
    // Where the roof over the wall changes slope.
    let folds: Vec<f32> = r
        .roof
        .iter()
        .flat_map(|a| r.roof.iter().map(move |b| (a, b)))
        .filter_map(|(a, b)| {
            let (at0, at1) = (a.at(run.a) - b.at(run.a), a.at(run.b) - b.at(run.b));
            (at0 * at1 < 0.0).then(|| long * at0 / (at0 - at1))
        })
        .collect();
    let edges = |k: usize| {
        run.openings
            .iter()
            .flat_map(move |o| [o.rect.lo[k], o.rect.hi[k]])
    };
    let us = steps(0.0, long, edges(0).chain(folds.iter().copied()));
    let top = us.iter().map(|u| over(*u)).fold(floor, f32::max);
    let (skirt, rail) = (floor + 0.1, face.dado.map(|d| floor + d.1));
    let mut marks: Vec<f32> = edges(1).collect();
    marks.extend(face.skirting.map(|_| skirt));
    marks.extend(rail.into_iter().flat_map(|y| [y, y + 0.05]));
    let ys = steps(floor, top, marks);
    for u in us.windows(2) {
        let tops = [over(u[0]), over(u[1])];
        for y in ys.windows(2) {
            let mid = Vec2::new((u[0] + u[1]) / 2.0, (y[0] + y[1]) / 2.0);
            if run.openings.iter().any(|o| o.rect.holds(mid)) || y[0] >= tops[0].max(tops[1]) {
                continue;
            }
            let (s, c) = match (face.skirting, rail, face.dado) {
                (Some(trim), ..) if mid.y < skirt => (S::Plain, trim),
                (_, Some(rail), Some((dado, _))) if mid.y < rail => dado,
                (skirting, Some(rail), Some((dado, _))) if mid.y < rail + 0.05 => {
                    (S::Plain, skirting.unwrap_or(shade(dado.1, 0.7)))
                }
                _ => face.wall,
            };
            let corner = |k: usize, y: f32| run.at(u[k], y.min(tops[k]), 0.0);
            // Seen from the room the wall runs from left to right.
            let quad = [
                corner(0, y[0]),
                corner(1, y[0]),
                corner(1, y[1]),
                corner(0, y[1]),
            ];
            let mut patch = flat(s, c, quad, Vec2::ZERO);
            patch.normal = [run.inward().extend(0.0).xzy(); 4];
            // Whole tiles end at the rail.
            let top = rail.filter(|_| Some((s, c)) == face.dado.map(|d| d.0));
            patch.uv = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(a, b)| {
                let down = top.unwrap_or(0.0) - y[b].min(tops[a]);
                Vec2::new(u[a], down) / s.repeat_m()
            });
            out.push(patch);
        }
    }
}

use bevy_math::Vec3Swizzles;

/// A box on or in a wall: `u` along it, `y` up, `z` out from its inner face into the room.
fn on_wall(run: &Run, s: S, c: Tint, u: [f32; 2], y: [f32; 2], z: [f32; 2], out: &mut Vec<Patch>) {
    let mut own = Vec::new();
    block(
        s,
        c,
        Vec3::new(u[0], y[0], z[0]),
        Vec3::new(u[1], y[1], z[1]),
        &mut own,
    );
    let stand = Stand {
        at: Vec3::new(run.a.x, 0.0, run.a.y),
        front: run.inward(),
    };
    out.extend(own.into_iter().map(|p| Patch {
        at: p.at.map(|v| stand.place(v)),
        normal: p.normal.map(|v| stand.turn(v)),
        ..p
    }));
}

/// The reveal of a gap through the wall, its frame, and what fills it or hangs by it.
fn opening(r: &Room, run: &Run, o: &Opening, style: &Style, face: &Finish, out: &mut Vec<Patch>) {
    let (lo, hi) = (o.rect.lo, o.rect.hi);
    if run.thick < 0.1 && run.side.is_some() {
        // A tent's cover has no depth, and no frames.
        return;
    }
    let new = modern(style.tradition);
    let window = matches!(o.gap, Gap::Window { .. });
    let deep = run.thick + if o.gap == Gap::Passage { 0.002 } else { 0.0 };
    let lining = if new {
        (S::Plain, style.trim)
    } else {
        (S::Plaster, shade(face.wall.1, 0.95))
    };
    let at = |u: f32, y: f32, z: f32| run.at(u, y, z);
    for quad in [
        [
            at(lo.x, lo.y, 0.0),
            at(lo.x, lo.y, deep),
            at(lo.x, hi.y, deep),
            at(lo.x, hi.y, 0.0),
        ],
        [
            at(hi.x, lo.y, deep),
            at(hi.x, lo.y, 0.0),
            at(hi.x, hi.y, 0.0),
            at(hi.x, hi.y, deep),
        ],
        [
            at(hi.x, hi.y, deep),
            at(hi.x, hi.y, 0.0),
            at(lo.x, hi.y, 0.0),
            at(lo.x, hi.y, deep),
        ],
        [
            at(lo.x, lo.y, deep),
            at(lo.x, lo.y, 0.0),
            at(hi.x, lo.y, 0.0),
            at(hi.x, lo.y, deep),
        ],
    ] {
        out.push(facing(
            quad,
            at((lo.x + hi.x) / 2.0, (lo.y + hi.y) / 2.0, deep / 2.0),
            lining,
        ));
    }
    let (w, z) = (0.06, [0.0, 0.025]);
    for u in [[lo.x - w, lo.x], [hi.x, hi.x + w]] {
        on_wall(run, S::Plain, style.trim, u, [lo.y, hi.y + w], z, out);
    }
    on_wall(
        run,
        S::Plain,
        style.trim,
        [lo.x, hi.x],
        [hi.y, hi.y + w],
        z,
        out,
    );
    if window {
        on_wall(
            run,
            S::Plain,
            style.trim,
            [lo.x - 0.09, hi.x + 0.09],
            [lo.y - 0.05, lo.y],
            [0.0, 0.06],
            out,
        );
    }
    let mid = -run.thick * 0.6;
    match o.gap {
        Gap::Door { open: false } => {
            let c = if new {
                mix(style.trim, style.wood, 0.4)
            } else {
                style.wood
            };
            on_wall(
                run,
                S::Boards,
                c,
                [lo.x, hi.x],
                [lo.y, hi.y],
                [mid - 0.03, mid + 0.03],
                out,
            );
            on_wall(
                run,
                S::Plain,
                style.metal,
                [hi.x - 0.12, hi.x - 0.07],
                [lo.y + 0.95, lo.y + 1.0],
                [mid + 0.03, mid + 0.08],
                out,
            );
        }
        Gap::Window { open: false } => {
            bars(run, o, style, mid, out);
            if new && r.role == Role::Bath {
                on_wall(
                    run,
                    S::Frosted,
                    crate::patch::tint(0xd9e6e4),
                    [lo.x, hi.x],
                    [lo.y, hi.y],
                    [mid - 0.008, mid + 0.008],
                    out,
                );
            }
        }
        _ => {}
    }
    let hung = window && new && r.role != Role::Bath && r.role != Role::Kitchen;
    if hung {
        curtains(r, run, o, style, out);
    }
}

/// `quad` turned to face `towards`.
fn facing(quad: [Vec3; 4], towards: Vec3, (s, c): (S, Tint)) -> Patch {
    let patch = flat(s, c, quad, Vec2::ZERO);
    if patch.normal[0].dot(towards - quad[0]) >= 0.0 {
        return patch;
    }
    let [a, b, c2, d] = quad;
    flat(s, c, [d, c2, b, a], Vec2::ZERO)
}

/// The bars of a shut window: glazing bars in a new house, a lattice in an old one.
fn bars(run: &Run, o: &Opening, style: &Style, z: f32, out: &mut Vec<Patch>) {
    let (lo, hi) = (o.rect.lo, o.rect.hi);
    let size = o.rect.size();
    let new = modern(style.tradition);
    let (t, across, up) = match style.tradition {
        T::Contemporary => (0.035, (size.x / 0.9).ceil(), 1.0),
        _ if new => (0.025, (size.x / 0.42).ceil(), (size.y / 0.5).ceil()),
        _ => (0.03, (size.x / 0.14).ceil(), 2.0),
    };
    let c = if new { style.trim } else { style.wood };
    let z = [z - t / 2.0, z + t / 2.0];
    for k in 0..=across as u32 {
        let u = lo.x + t / 2.0 + (size.x - t) * k as f32 / across;
        on_wall(
            run,
            S::Plain,
            c,
            [u - t / 2.0, u + t / 2.0],
            [lo.y, hi.y],
            z,
            out,
        );
    }
    for k in 0..=up as u32 {
        let y = lo.y + t / 2.0 + (size.y - t) * k as f32 / up;
        on_wall(
            run,
            S::Plain,
            c,
            [lo.x, hi.x],
            [y - t / 2.0, y + t / 2.0],
            z,
            out,
        );
    }
}

fn curtains(r: &Room, run: &Run, o: &Opening, style: &Style, out: &mut Vec<Patch>) {
    let (lo, hi) = (o.rect.lo, o.rect.hi);
    let top = hi.y + 0.12;
    let foot = if lo.y - r.y[0] < 0.6 {
        r.y[0] + 0.03
    } else {
        lo.y - 0.12
    };
    let c = style.cloth[2];
    if lo.x < 0.32 || hi.x > run.length() - 0.32 || top > r.y[1] - 0.05 {
        return;
    }
    for (from, to) in [(lo.x - 0.26, lo.x + 0.04), (hi.x - 0.04, hi.x + 0.26)] {
        // In folds.
        for k in 0..4 {
            let u = from + (to - from) * k as f32 / 4.0;
            let z = if k % 2 == 0 {
                [0.04, 0.09]
            } else {
                [0.03, 0.07]
            };
            let c = shade(c, if k % 2 == 0 { 1.0 } else { 0.82 });
            on_wall(
                run,
                S::Cloth,
                c,
                [u, u + (to - from) / 4.0],
                [foot, top],
                z,
                out,
            );
        }
    }
    on_wall(
        run,
        S::Plain,
        style.metal,
        [lo.x - 0.32, hi.x + 0.32],
        [top, top + 0.025],
        [0.045, 0.07],
        out,
    );
}

/// How many steps a stair has, and one's height and depth (m).
fn steps_of(s: &Stair) -> (u32, f32, f32) {
    let rise = s.y[1] - s.y[0];
    let n = (rise / 0.21).round().max(1.0);
    (n as u32, rise / n, s.rect.size().dot(s.up.abs()) / n)
}

/// Each step's box, from its underside to its tread.
pub fn treads(s: &Stair) -> Vec<[Vec3; 2]> {
    let (n, h, d) = steps_of(s);
    let r = s.rect;
    let start = r.mid() - s.up * r.size() / 2.0;
    let half = s.up.perp().abs() * r.size() / 2.0;
    (0..n)
        .map(|k| {
            let (a, b) = (
                start + s.up * d * k as f32,
                start + s.up * d * (k + 1) as f32,
            );
            let (lo, hi) = (a.min(b) - half, a.max(b) + half);
            let y = s.y[0] + h * (k + 1) as f32;
            [
                Vec3::new(lo.x, (y - h - 0.06).max(s.y[0]), lo.y),
                Vec3::new(hi.x, y, hi.y),
            ]
        })
        .collect()
}

fn flight(s: &Stair, style: &Style, out: &mut Vec<Patch>) {
    let c = style.wood;
    if !s.ladder {
        for (k, [lo, hi]) in treads(s).into_iter().enumerate() {
            block(
                S::Wood,
                shade(c, if k % 2 == 0 { 1.0 } else { 0.94 }),
                lo,
                hi,
                out,
            );
        }
        return;
    }
    // A ladder leaning in its hole.
    let r = s.rect;
    let side = s.up.perp() * 0.24;
    let (foot, head) = (r.mid() - s.up * 0.32, r.mid() + s.up * 0.34);
    let top = s.y[1] + 0.5;
    let at = |t: f32| {
        let p = foot.lerp(head, t);
        Vec3::new(p.x, s.y[0] + (top - s.y[0]) * t, p.y)
    };
    let pieces = 12;
    for k in 0..pieces {
        let (a, b) = (
            at(k as f32 / pieces as f32),
            at((k + 1) as f32 / pieces as f32),
        );
        for way in [-1.0, 1.0] {
            let off = Vec3::new(side.x, 0.0, side.y) * way;
            let (lo, hi) = ((a + off).min(b + off), (a + off).max(b + off));
            block(
                S::Wood,
                c,
                lo - Vec3::new(0.025, 0.0, 0.025),
                hi + Vec3::new(0.025, 0.0, 0.025),
                out,
            );
        }
        let off = Vec3::new(side.x, 0.0, side.y);
        let (lo, hi) = ((b - off).min(b + off), (b - off).max(b + off));
        block(
            S::Wood,
            shade(c, 1.15),
            lo - Vec3::splat(0.018),
            hi + Vec3::splat(0.018),
            out,
        );
    }
}

/// What shows outside of the home's open windows: their frames, and the shutters or casements
/// folded back beside them.
pub fn outside(home: &Home, style: &Style) -> Vec<Patch> {
    let mut out = Vec::new();
    if home
        .rooms
        .iter()
        .flat_map(|r| &r.walls)
        .any(|w| w.side.is_some() && w.thick < 0.1)
    {
        return out;
    }
    let new = modern(style.tradition);
    let fresh = tint([0x3f6b57, 0x7a3b2c, 0x34567a, 0xe8e2d2, 0x5a4630][home.seed as usize % 5]);
    let leaf = if new {
        mix(style.trim, fresh, 0.5)
    } else {
        style.wood
    };
    for way in &home.ways {
        let n = way.side.normal();
        // Along the wall as seen from outside, to the right.
        let stand = Stand {
            at: n * way.out,
            front: Vec2::new(n.x, n.z),
        };
        let flip = if way.side.at(1.0, 0.0, 0.0).dot(stand.turn(Vec3::X)) > 0.0 {
            1.0
        } else {
            -1.0
        };
        let (a, b) = (way.rect.lo.x * flip, way.rect.hi.x * flip);
        let (x0, x1) = (a.min(b), a.max(b));
        let (y0, y1) = (way.rect.lo.y, way.rect.hi.y);
        let mut own = Vec::new();
        let w = 0.05;
        let mut bar =
            |c: Tint, lo: [f32; 3], hi: [f32; 3]| block(S::Wood, c, lo.into(), hi.into(), &mut own);
        for x in [x0 - w, x1] {
            bar(style.trim, [x, y0 - w, -0.12], [x + w, y1 + w, 0.03]);
        }
        for y in [y0 - w, y1] {
            bar(style.trim, [x0, y, -0.12], [x1, y + w, 0.035]);
        }
        let half = (x1 - x0) / 2.0;
        if !way.door && style.tradition != T::Contemporary {
            for x in [x0 - w - half, x1 + w] {
                bar(leaf, [x, y0, 0.01], [x + half, y1, 0.045]);
                for y in [y0 + 0.06, (y0 + y1) / 2.0 + 0.03] {
                    let h = (y1 - y0) / 2.0 - 0.09;
                    bar(
                        shade(leaf, 1.2),
                        [x + 0.05, y, 0.045],
                        [x + half - 0.05, y + h, 0.055],
                    );
                }
            }
        } else if !way.door {
            // Casements standing open, square to the wall (clamped so wide panes don't jut far out).
            let proj = half.min(0.32);
            if proj > 0.10 {
                for x in [x0 - 0.03, x1] {
                    for (z0, z1) in [(0.02, 0.06), (proj - 0.04, proj)] {
                        bar(style.trim, [x, y0, z0], [x + 0.03, y1, z1]);
                    }
                    for y in [y0, y1 - 0.04] {
                        bar(style.trim, [x, y, 0.06], [x + 0.03, y + 0.04, proj - 0.04]);
                    }
                }
            }
        }
        out.extend(own.into_iter().map(|p| Patch {
            at: p.at.map(|v| stand.place(v)),
            normal: p.normal.map(|v| stand.turn(v)),
            ..p
        }));
    }
    out
}

//! What the fly meets in and about a building with homes to enter: its walls with the holes of
//! its open windows, floors, ceilings, roofs, partitions and stairs. The furniture's boxes are
//! [`crate::furnish`]'s.

use bevy_math::{Vec2, Vec3};

use crate::cut::Side;
use crate::facade::Rect;
use crate::patch::Solid;
use crate::plan::{Home, House, Run, Way};
use crate::rooms::treads;
use crate::shell::{Plan, Shell, under};

/// How deep (m) the solid part of an outer wall is, from its outside.
const WALL_M: f32 = 0.2;
/// How deep a floor or a ceiling is (m).
const SLAB_M: f32 = 0.12;

/// The boxes of a wall over `span` from `foot` to the heights `top` gives, but for `holes`:
/// each a stretch along it and up.
fn upright(
    span: [f32; 2],
    foot: f32,
    top: impl Fn(f32) -> f32,
    sloped: bool,
    holes: &[Rect],
) -> Vec<Rect> {
    let mut marks = vec![span[0], span[1]];
    for h in holes {
        marks.extend([h.lo.x, h.hi.x].map(|x| x.clamp(span[0], span[1])));
    }
    if sloped {
        let n = ((span[1] - span[0]) / 0.5).ceil();
        marks.extend((1..n as u32).map(|k| span[0] + (span[1] - span[0]) * k as f32 / n));
    }
    marks.sort_by(f32::total_cmp);
    marks.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
    let mut out: Vec<Rect> = Vec::new();
    for pair in marks.windows(2) {
        let mid = (pair[0] + pair[1]) / 2.0;
        let high = if sloped {
            top(pair[0]).max(top(pair[1])).max(top(mid))
        } else {
            top(mid)
        };
        let mut cuts: Vec<&Rect> = holes
            .iter()
            .filter(|h| h.lo.x < mid && mid < h.hi.x)
            .collect();
        cuts.sort_by(|a, b| a.lo.y.total_cmp(&b.lo.y));
        let mut y = foot;
        for (lo, hi) in cuts.iter().map(|h| (h.lo.y, h.hi.y)).chain([(high, high)]) {
            if lo > y + 1e-3 {
                let piece = Rect::new([pair[0], y], [pair[1], lo]);
                let before = out.iter_mut().find(|r| {
                    (r.hi.x - piece.lo.x).abs() < 1e-3
                        && (r.lo.y - piece.lo.y).abs() < 1e-3
                        && (r.hi.y - piece.hi.y).abs() < 1e-3
                });
                match before {
                    Some(r) => r.hi.x = piece.hi.x,
                    None => out.push(piece),
                }
            }
            y = y.max(hi);
        }
    }
    out
}

/// `plan` less `hole`, as up to four rectangles.
fn less(plan: Rect, hole: Option<Rect>) -> Vec<Rect> {
    let Some(h) = hole
        .map(|h| h.within(&plan))
        .filter(|h| h.size().min_element() > 0.0)
    else {
        return vec![plan];
    };
    [
        Rect::new(plan.lo, [plan.hi.x, h.lo.y]),
        Rect::new([plan.lo.x, h.hi.y], plan.hi),
        Rect::new([plan.lo.x, h.lo.y], [h.lo.x, h.hi.y]),
        Rect::new([h.hi.x, h.lo.y], [plan.hi.x, h.hi.y]),
    ]
    .into_iter()
    .filter(|r| r.size().min_element() > 1e-3)
    .collect()
}

fn slab(r: Rect, y: [f32; 2]) -> Solid {
    Solid::between(
        Vec3::new(r.lo.x, y[0], r.lo.y),
        Vec3::new(r.hi.x, y[1], r.hi.y),
    )
}

/// An outer wall: its side, how far out it stands, the stretch it covers and its heights.
struct Outer {
    side: Side,
    out: f32,
    span: [f32; 2],
    y: [f32; 2],
}

fn outer_walls(shell: &Shell, second: f32) -> Vec<Outer> {
    let mut walls = Vec::new();
    let mut round = |r: &Rect, inner: bool, y: [f32; 2]| {
        for (side, out, span) in [
            (Side::Back, -r.lo.y, [r.lo.x, r.hi.x]),
            (Side::Front, r.hi.y, [r.lo.x, r.hi.x]),
            (Side::Left, -r.lo.x, [r.lo.y, r.hi.y]),
            (Side::Right, r.hi.x, [r.lo.y, r.hi.y]),
        ] {
            let (side, out) = if inner {
                let other = Side::ALL.into_iter().find(|s| s.normal() == -side.normal());
                (other.unwrap_or(side), -out)
            } else {
                (side, out)
            };
            walls.push(Outer { side, out, span, y });
        }
    };
    let whole = [shell.floor.min(0.0) - 0.4, shell.eaves];
    match &shell.plan {
        Plan::Block(floor) => match &shell.ground {
            Some(ground) if second < shell.eaves => {
                round(ground, false, [whole[0], second]);
                round(floor, false, [second, whole[1]]);
            }
            Some(ground) => round(ground, false, whole),
            None => round(floor, false, whole),
        },
        Plan::Court(outer, court) => {
            round(outer, false, whole);
            round(court, true, whole);
        }
        Plan::Round(_) => {}
    }
    walls
}

/// The rectangles a building's walls enclose, with the heights between which it is hollow: what
/// its own boxes no longer fill.
pub fn hollow(house: &House) -> Vec<(Rect, [f32; 2])> {
    let mut out = rooms(house);
    let balconies = house.shell.balconies.iter();
    out.extend(balconies.flat_map(|b| &b.recesses).map(|[lo, hi]| {
        let plan = Rect::new([lo.x, lo.z], [hi.x, hi.z]);
        (plan, [lo.y, hi.y])
    }));
    out
}

/// The air before an open window or door. A building's own boxes stand in for eaves that slope and
/// walls that lean, and would stop a fly there that sees its way in.
pub fn before(way: &Way) -> (Rect, [f32; 2]) {
    /// How far (m) out it reaches, and how much larger than the window it is.
    const OUT_M: f32 = 0.9;
    const ROUND_M: f32 = 0.12;
    let r = way.rect.grown(ROUND_M);
    let a = way.side.at(r.lo.x, 0.0, way.out - 0.05);
    let b = way.side.at(r.hi.x, 0.0, way.out + OUT_M);
    let (lo, hi) = (a.min(b), a.max(b));
    (Rect::new([lo.x, lo.z], [hi.x, hi.z]), [r.lo.y, r.hi.y])
}

/// The part of it that its rooms are in.
fn rooms(house: &House) -> Vec<(Rect, [f32; 2])> {
    let shell = &house.shell;
    let top = if shell.open {
        f32::INFINITY
    } else {
        (shell.eaves - SLAB_M).max(shell.floor)
    };
    let second = second_floor(house);
    match &shell.plan {
        Plan::Block(floor) => match shell.ground {
            Some(ground) if second < top => {
                vec![(ground, [0.0, second]), (*floor, [second, top])]
            }
            Some(ground) => vec![(ground, [0.0, top])],
            None => vec![(*floor, [shell.floor.min(0.0), top])],
        },
        Plan::Court(o, i) => vec![
            (Rect::new(o.lo, [o.hi.x, i.lo.y]), [0.0, top]),
            (Rect::new([o.lo.x, i.hi.y], o.hi), [0.0, top]),
            (Rect::new([o.lo.x, i.lo.y], [i.lo.x, i.hi.y]), [0.0, top]),
            (Rect::new([i.hi.x, i.lo.y], [o.hi.x, i.hi.y]), [0.0, top]),
        ],
        Plan::Round(half) => vec![(Rect::new(-*half * 1.3, *half * 1.3), [0.0, f32::INFINITY])],
    }
}

fn second_floor(house: &House) -> f32 {
    let floors = house
        .homes
        .iter()
        .flat_map(|h| &h.rooms)
        .filter(|r| r.storey > 0);
    floors
        .map(|r| r.y[0] - SLAB_M)
        .fold(f32::INFINITY, f32::min)
}

/// The box `b` less the hollow `h`: what stays of it, in the building's axes.
pub fn outside_of(b: [Vec3; 2], h: &(Rect, [f32; 2])) -> Vec<[Vec3; 2]> {
    let ([lo, hi], (r, y)) = (b, h);
    let plan = Rect::new([lo.x, lo.z], [hi.x, hi.z]);
    let (y0, y1) = (y[0].max(lo.y), y[1].min(hi.y));
    if !plan.meets(r) || y0 >= y1 {
        return vec![b];
    }
    let mut out = Vec::new();
    let mut add = |r: Rect, a: f32, b: f32| {
        if b - a > 0.02 && r.size().min_element() > 0.02 {
            out.push([Vec3::new(r.lo.x, a, r.lo.y), Vec3::new(r.hi.x, b, r.hi.y)]);
        }
    };
    add(plan, lo.y, y0);
    add(plan, y1, hi.y);
    for side in less(plan, Some(*r)) {
        add(side, y0, y1);
    }
    out
}

/// What the building meets the air with: its walls with their open windows, and its roof where
/// people live right under it. Whatever else it has outside of [`hollow`] stays its own.
pub fn outer(house: &House) -> Vec<Solid> {
    let shell = &house.shell;
    let mut out = Vec::new();
    let peak = |p: Vec2| under(&shell.roof, f32::INFINITY, p) + 0.12;
    for w in outer_walls(shell, second_floor(house)) {
        let holes: Vec<Rect> = house
            .homes
            .iter()
            .flat_map(|h| &h.ways)
            .filter(|way| way.side == w.side && (way.out - w.out).abs() < 0.02)
            .map(|way| way.rect)
            .collect();
        let top = |across: f32| {
            if shell.open {
                let p = w.side.at(across, 0.0, w.out - WALL_M / 2.0);
                peak(Vec2::new(p.x, p.z))
            } else {
                w.y[1]
            }
        };
        for r in upright(w.span, w.y[0], top, shell.open, &holes) {
            let a = w.side.at(r.lo.x, r.lo.y, w.out - WALL_M);
            let b = w.side.at(r.hi.x, r.hi.y, w.out);
            out.push(Solid::between(a.min(b), a.max(b)));
        }
    }
    let balconies = shell.balconies.iter().flat_map(|b| &b.solid);
    out.extend(balconies.map(|&[lo, hi]| Solid::between(lo, hi)));
    if let Plan::Round(_) = shell.plan {
        for home in &house.homes {
            for run in home.rooms.iter().flat_map(|r| &r.walls) {
                let over = shell.eaves + 0.12;
                out.extend(run_solids(run, shell.floor.min(0.0) - 0.4, |_| over, false));
            }
        }
    }
    if shell.open {
        // A tent's door is a gap in its roof.
        let ways: Vec<Solid> = house
            .homes
            .iter()
            .flat_map(|h| &h.ways)
            .filter(|w| w.rect.hi.y > shell.eaves)
            .map(|w| {
                let (a, b) = (
                    w.side.at(w.rect.lo.x, w.rect.lo.y, 0.4),
                    w.side.at(w.rect.hi.x, w.rect.hi.y, w.out + 0.5),
                );
                Solid::between(a.min(b), a.max(b))
            })
            .collect();
        let meets = |s: &Solid, w: &Solid| {
            ((s.centre - w.centre).abs() - s.half - w.half)
                .cmplt(Vec3::splat(-1e-3))
                .all()
        };
        for s in roof(shell) {
            let mut parts = vec![[s.centre - s.half, s.centre + s.half]];
            for w in ways.iter().filter(|w| meets(&s, w)) {
                let (lo, hi) = (w.centre - w.half, w.centre + w.half);
                let hole = (Rect::new([lo.x, lo.z], [hi.x, hi.z]), [lo.y, hi.y]);
                parts = parts
                    .into_iter()
                    .flat_map(|p| outside_of(p, &hole))
                    .collect();
            }
            out.extend(parts.into_iter().map(|[lo, hi]| Solid::between(lo, hi)));
        }
    } else {
        let y = [shell.eaves - SLAB_M, shell.eaves];
        match &shell.plan {
            Plan::Block(r) => out.push(slab(*r, y)),
            Plan::Court(o, i) => out.extend(less(*o, Some(*i)).into_iter().map(|r| slab(r, y))),
            Plan::Round(_) => {}
        }
    }
    out
}

/// The roof over a home open to it, in steps.
fn roof(shell: &Shell) -> Vec<Solid> {
    let r = match &shell.plan {
        Plan::Block(r) | Plan::Court(r, _) => r.grown(0.1),
        Plan::Round(half) => Rect::new(-*half, *half),
    };
    let n = [0, 1].map(|k| {
        let falls = shell.roof.iter().any(|s| s.fall[k].abs() > 1e-3);
        if falls {
            (r.size()[k] / 0.45).ceil().min(16.0) as u32
        } else {
            1
        }
    });
    let cell = r.size() / Vec2::new(n[0] as f32, n[1] as f32);
    let mut out = Vec::new();
    for i in 0..n[0] {
        for j in 0..n[1] {
            let lo = r.lo + cell * Vec2::new(i as f32, j as f32);
            let c = Rect::new(lo, lo + cell);
            let at = [
                c.lo,
                c.hi,
                c.mid(),
                Vec2::new(c.lo.x, c.hi.y),
                Vec2::new(c.hi.x, c.lo.y),
            ]
            .map(|p| under(&shell.roof, f32::INFINITY, p));
            let low = at.into_iter().fold(f32::INFINITY, f32::min);
            let high = at.into_iter().fold(f32::NEG_INFINITY, f32::max);
            if high > shell.eaves.max(0.0) - 0.3 {
                // Between the middle of the slope there and its top, so that the steps stand
                // out of the slope as far as they fall short of it.
                out.push(slab(c, [(low + high) / 2.0 + 0.02, high + 0.2]));
            }
        }
    }
    out
}

/// The boxes of one wall of a room, from its face through its own share of it.
fn run_solids(run: &Run, foot: f32, top: impl Fn(f32) -> f32, sloped: bool) -> Vec<Solid> {
    let holes: Vec<Rect> = run
        .openings
        .iter()
        .filter(|o| o.gap.open())
        .map(|o| o.rect)
        .collect();
    upright([0.0, run.length()], foot, top, sloped, &holes)
        .into_iter()
        .map(|r| {
            let mid = r.mid();
            Solid {
                centre: run.at(mid.x, mid.y, run.thick / 2.0),
                half: Vec3::new(r.size().x / 2.0, r.size().y / 2.0, run.thick / 2.0),
                along: run.dir(),
            }
        })
        .collect()
}

/// What stands inside a home: the walls between its rooms, its floors, ceilings and stairs.
pub fn inner(home: &Home, shell: &Shell) -> Vec<Solid> {
    let mut out = Vec::new();
    let round = matches!(shell.plan, Plan::Round(_));
    for room in &home.rooms {
        let hole = |storey: usize| {
            home.stairs
                .iter()
                .find(|s| s.storey == storey)
                .map(|s| s.rect)
        };
        let plan = room.bounds().grown(0.06);
        let below = room.storey.checked_sub(1).and_then(hole);
        for r in less(plan, below) {
            out.push(slab(r, [room.y[0] - SLAB_M, room.y[0]]));
        }
        if room.y[1].is_finite() {
            for r in less(plan, hole(room.storey)) {
                out.push(slab(r, [room.y[1], room.y[1] + SLAB_M]));
            }
        }
        for run in room.walls.iter().filter(|w| !round && w.side.is_none()) {
            let sloped = !room.roof.is_empty();
            let top = |u: f32| {
                let p = run.at(u, 0.0, 0.0);
                room.over(Vec2::new(p.x, p.z)) + 0.1
            };
            out.extend(run_solids(run, room.y[0], top, sloped));
        }
    }
    for s in home.stairs.iter().filter(|s| !s.ladder) {
        // Two steps to a box.
        for pair in treads(s).chunks(2) {
            let [lo, hi] = pair[0];
            let [lo2, hi2] = *pair.last().unwrap_or(&pair[0]);
            out.push(Solid::between(lo.min(lo2), hi.max(hi2)));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_roofed_building_keeps_its_roof_slab_solid() {
        let floor = Rect::new([-5.0, -4.0], [5.0, 4.0]);
        let house = House {
            homes: Vec::new(),
            holes: Vec::new(),
            shell: Shell {
                plan: Plan::Block(floor),
                ground: None,
                floor: 0.0,
                eaves: 10.0,
                roof: Vec::new(),
                open: false,
                blind: Vec::new(),
                balconies: None,
            },
        };
        let roof_point = Vec3::new(0.0, house.shell.eaves - SLAB_M * 0.5, 0.0);
        assert!(
            outer(&house).iter().any(|s| {
                let d = (roof_point - s.centre).abs();
                d.x <= s.half.x && d.y <= s.half.y && d.z <= s.half.z
            }),
            "flat roof slab must be solid in outer()"
        );
        assert!(
            hollow(&house)
                .iter()
                .all(|(_, y)| roof_point.y > y[1] + 1e-4),
            "flat roof slab must not be hollowed out"
        );
    }
}

//! The lower chapel and its porch: walls with two faces, the vault of nine bays, the stairs
//! down, and the furnishings that are not bone.
use super::*;
use crate::ornament::Panel;

/// The ovals (pointed windows before Santini) that light the outer bays: their half extents and
/// their middle's height.
const OVAL: Vec2 = Vec2::new(0.62, 0.72);
const OVAL_Y: f32 = 4.55;
/// The window over the altar: half its width, its sill, its springing and its head.
const EAST: [f32; 4] = [0.75, 3.5, 5.1, 5.9];
/// The plaster's thickness on the lower chapel's walls, and on the porch's.
const SKIN: f32 = 0.3;
const THIN: f32 = 0.2;
/// The walls beside the stairs: their inner and outer faces and their east end.
const FLANK: [f32; 3] = [2.8, 3.9, -7.3];
/// The niches in them: their middle along the wall, half their width, their foot, their
/// springing and their head, and their depth.
pub(super) const NICHE: [f32; 6] = [-8.8, 0.55, 2.3, 3.9, 4.35, 0.45];

/// A half ellipse's rise from 0 at the ends (`t` of -1 and 1) to 1 in the middle.
fn arc(t: f32) -> f32 {
    (1. - t * t).max(0.).sqrt()
}

/// The vault's height `u` and `v` of the way across a bay: two barrels that cross.
fn groined([u, v]: [f32; 2]) -> f32 {
    SPRING + (CROWN - SPRING) * arc(u).max(arc(v))
}

/// The place `t` of the way (-1 to 1) across a bay or an arch.
fn across([a, b]: [f32; 2], t: f32) -> f32 {
    0.5 * (a + b) + 0.5 * (b - a) * t
}

/// A ceiling seen from below, over a grid of `n` by `n` cells: `at` gives its points, from -1 to
/// 1 each way. The cells split along the diagonals, where two barrels meet.
fn ceiling(m: &mut Model, n: usize, at: &dyn Fn(f32, f32) -> Vec3) {
    let place = |i: usize| (0.5 * PI * (2. * i as f32 / n as f32 - 1.)).sin();
    let points: Vec<Vec3> = (0..=n)
        .flat_map(|k| (0..=n).map(move |i| (i, k)))
        .map(|(i, k)| at(place(i), place(k)))
        .collect();
    let mut triangles = Vec::new();
    for k in 0..n {
        for i in 0..n {
            let a = k * (n + 1) + i;
            let (b, c, d) = (a + 1, a + n + 2, a + n + 1);
            if (2 * i < n) == (2 * k < n) {
                triangles.extend([[a, b, c], [a, c, d]]);
            } else {
                triangles.extend([[a, b, d], [b, c, d]]);
            }
        }
    }
    m.smooth_part(PLASTER).add(&points, &triangles);
}

/// The boxes over a ceiling, `n` by `n`, up to `lid`.
fn overhead(m: &mut Model, n: usize, lid: f32, at: &dyn Fn(f32, f32) -> Vec3) {
    let t = |i: usize| 2. * i as f32 / n as f32 - 1.;
    for i in 0..n {
        for k in 0..n {
            let (lo, hi) = (at(t(i), t(k)), at(t(i + 1), t(k + 1)));
            let y = at(0.5 * (t(i) + t(i + 1)), 0.5 * (t(k) + t(k + 1))).y;
            m.collide(
                (0.5 * (lo + hi)).with_y(0.5 * (y + lid)),
                (hi - lo).with_y(lid - y),
            );
        }
    }
}

/// The walls, the terrace over them, the vault, its piers, the floor and the stairs.
pub(super) fn shell(s: &mut Site, stage: Stage) {
    s.block(FLAG, [0., 0., 2. * IN, 2. * IN], -kit::FOOTING_M, FLOOR);
    s.block(RUBBLE, [0., 0., 2. * OUT, 2. * OUT], LID, TERRACE);
    let edge = OUT + 0.12;
    for k in [-1., 1.] {
        for rail in [
            [0., k * (edge - 0.25), 2. * edge, 0.5],
            [k * (edge - 0.25), 0., 0.5, 2. * edge],
        ] {
            s.block(ASHLAR, rail, TERRACE - 0.1, TERRACE + 0.3);
        }
        for j in [-1., 1.] {
            // The corners lean out to hold the walls up.
            let at = [k * (OUT - 0.5), j * (OUT - 0.5), 3.2, 3.2];
            corner(s, at);
        }
    }
    let rounds = stage >= Stage::Santini;
    for side in [-1., 1.] {
        wall(s, true, side, &[-7.1, 0., 7.1], None, rounds);
    }
    let [half, sill, spring, head] = EAST;
    wall(
        s,
        false,
        1.,
        &[-7.1, 7.1],
        Some([half, sill, spring, head]),
        rounds,
    );
    let [half, spring, head] = ARCH;
    wall(s, false, -1., &[], Some([half, -1., spring, head]), rounds);
    vault(s);
    stairs(s);
}

/// A battered buttress at a corner of the lower chapel, clear of the inside.
fn corner(s: &mut Site, [x, z, l, w]: [f32; 4]) {
    let out = Vec2::new(x.signum(), z.signum());
    let foot = Vec2::new(x, z) + 0.2 * out;
    // Both ends keep their inner edges inside the walls.
    s.loft(
        RUBBLE,
        point(foot - 0.1 * out, YARD - 1.),
        point(Vec2::new(x, z) - 0.25 * out, TERRACE - 0.6),
        Vec2::new(l, w) - 1.4,
    );
}

/// One wall of the lower chapel, along `x` when `on_x`, on the `side` of the hall: the small
/// windows at these places, and the arch `[half, foot, spring, head]` in its middle.
fn wall(
    s: &mut Site,
    on_x: bool,
    side: f32,
    windows: &[f32],
    arch: Option<[f32; 4]>,
    rounds: bool,
) {
    let span = |a: f32, b: f32| [(side * a).min(side * b), (side * a).max(side * b)];
    let mut holes: Vec<Hole> = windows
        .iter()
        .map(|&u| [u - OVAL.x, u + OVAL.x, OVAL_Y - OVAL.y, OVAL_Y + OVAL.y])
        .collect();
    holes.extend(arch.map(|[half, foot, _, head]| [-half, half, foot, head]));
    let y = [-kit::FOOTING_M, LID];
    let long = if on_x { OUT } else { IN + SKIN };
    let outer = [[-long, long], span(IN + SKIN, OUT), y];
    pierced(&mut s.m, RUBBLE, on_x, outer, &holes);
    let short = IN + SKIN;
    let inner = [[-short, short], span(IN, IN + SKIN), y];
    pierced(&mut s.m, PLASTER, on_x, inner, &holes);

    let n = s.steps(5, 3, 2);
    let place = |u: f32, y: f32, w: f32| {
        if on_x {
            v(u, y, side * w)
        } else {
            v(side * w, y, u)
        }
    };
    let through = [(IN, PLASTER), (OUT, RUBBLE)];
    let glaze = |s: &mut Site, u: f32, half: f32, y: [f32; 2]| {
        let (a, b) = (
            place(u - half, y[0], IN + 0.7),
            place(u + half, y[1], IN + 0.8),
        );
        let (lo, hi) = (a.min(b), a.max(b));
        crate::parts::block(s.m.glass_part(PANE), lo, hi);
        s.m.collide(0.5 * (lo + hi), hi - lo);
    };
    for &u in windows {
        let at = |p: Vec2, w: f32| place(u + p.x, OVAL_Y + p.y, w);
        rounded(&mut s.m, &at, OVAL, rounds, through, n);
        glaze(s, u, OVAL.x, [OVAL_Y - OVAL.y, OVAL_Y + OVAL.y]);
    }
    if let Some([half, foot, spring, head]) = arch {
        let at = |p: Vec2, w: f32| place(p.x, spring + p.y, w);
        let west = side < 0.;
        // The west arch's outer face is the porch's plaster.
        let through = if west {
            [(IN, PLASTER), (OUT + THIN, PLASTER)]
        } else {
            through
        };
        rounded(
            &mut s.m,
            &at,
            Vec2::new(half, head - spring),
            false,
            through,
            2 * n,
        );
        if !west {
            glaze(s, 0., half, [foot, head]);
        }
    }
}

/// Nine groined bays, the arches between them and the piers they stand on.
fn vault(s: &mut Site) {
    let n = s.steps(10, 6, 2);
    for x in BAYS {
        for z in BAYS {
            let at = |u: f32, w: f32| v(across(x, u), groined([u, w]), across(z, w));
            ceiling(&mut s.m, n, &at);
            overhead(&mut s.m, 6, LID, &at);
        }
    }
    for line in [-PIER, PIER] {
        for span in BAYS {
            for on_x in [true, false] {
                arch(s, on_x, line, span, n);
            }
        }
        for other in [-PIER, PIER] {
            let c = [line, other, BAND, BAND];
            s.block(PLASTER, c, FLOOR, LID);
            let wide = |w: f32| [line, other, BAND + w, BAND + w];
            s.block(STUCCO, wide(0.2), FLOOR, FLOOR + 0.35);
            s.block(STUCCO, wide(0.12), SPRING - 0.3, SPRING - 0.18);
            s.block(STUCCO, wide(0.24), SPRING - 0.18, SPRING);
        }
        for wall in [-1., 1.] {
            // Half piers where the arches come down on the walls.
            let at = wall * (IN - 0.12);
            s.block(PLASTER, [line, at, BAND, 0.24], FLOOR, SPRING);
            s.block(PLASTER, [at, line, 0.24, BAND], FLOOR, SPRING);
        }
    }
}

/// An arch between two bays: over the `span` along `x` when `on_x`, on the line `line`.
fn arch(s: &mut Site, on_x: bool, line: f32, span: [f32; 2], n: usize) {
    let place = |t: f32, y: f32, w: f32| {
        let u = across(span, t);
        if on_x { v(u, y, w) } else { v(w, y, u) }
    };
    let rise = CROWN - SPRING;
    let foot = |t: f32| SPRING + (rise - DROP) * arc(t);
    let edges = [line - 0.5 * BAND, line + 0.5 * BAND];
    let t = |i: usize| (0.5 * PI * (2. * i as f32 / n as f32 - 1.)).sin();
    let part = s.m.part(PLASTER);
    for i in 0..n {
        let [a, b] = [t(i), t(i + 1)];
        let soffit = [
            place(a, foot(a), edges[0]),
            place(b, foot(b), edges[0]),
            place(b, foot(b), edges[1]),
            place(a, foot(a), edges[1]),
        ];
        let toward = place(0., SPRING, line) - 0.25 * soffit.iter().sum::<Vec3>();
        face(part, &soffit, toward);
        for (w, away) in [(edges[0], -1.), (edges[1], 1.)] {
            let top = |t: f32| place(t, SPRING + rise * arc(t), w);
            let web = [place(a, foot(a), w), place(b, foot(b), w), top(b), top(a)];
            let out = place(0., 0., line + away) - place(0., 0., line);
            face(part, &web, out);
        }
    }
    for i in 0..8 {
        let mid = (i as f32 + 0.5) / 4. - 1.;
        let c = place(mid, 0.5 * (foot(mid) + LID), line);
        let size = (place(1., 0., BAND) - place(-1., 0., 0.)).abs();
        let along = if on_x { size.x } else { size.z } / 8.;
        let plan = if on_x {
            v(along, 0., BAND)
        } else {
            v(BAND, 0., along)
        };
        s.m.collide(c, plan.with_y(LID - foot(mid)));
    }
}

/// How high the stairs' tread is at `x`.
pub(super) fn tread(x: f32) -> f32 {
    let [head, foot] = STAIRS;
    let t = ((x - head) / (foot - head)).clamp(0., 1.);
    PORCH + (FLOOR - PORCH) * t
}

/// The stairs down from the porch, between walls with a niche in each.
fn stairs(s: &mut Site) {
    let n = s.steps(STEPS, STEPS / 2, 4);
    let [head, foot] = STAIRS;
    let run = (foot - head) / n as f32;
    for i in 0..n {
        let x = head + run * i as f32;
        let top = PORCH + (FLOOR - PORCH) * (i + 1) as f32 / (n + 1) as f32;
        let half = if x + 0.5 * run < -IN {
            ARCH[0]
        } else {
            FLANK[0]
        };
        s.block(FLAG, [x + 0.5 * run, 0., run, 2. * half], -0.5, top);
    }
    let [near, far, end] = FLANK;
    let [mid, half, sill, spring, top, deep] = NICHE;
    for k in [-1., 1.] {
        let depth = |a: f32, b: f32| [(k * a).min(k * b), (k * a).max(k * b)];
        let along = [-IN, end];
        let back = [along, depth(near + deep, far), [FLOOR, LID]];
        pierced(&mut s.m, PLASTER, true, back, &[]);
        let front = [along, depth(near, near + deep), [FLOOR, LID]];
        pierced(
            &mut s.m,
            PLASTER,
            true,
            front,
            &[[mid - half, mid + half, sill, top]],
        );
        let at = |p: Vec2, w: f32| v(mid + p.x, spring + p.y, k * w);
        let through = [(near, PLASTER), (near + deep, PLASTER)];
        rounded(
            &mut s.m,
            &at,
            Vec2::new(half, top - spring),
            false,
            through,
            4,
        );
    }
}

/// The porch over the head of the stairs: its walls, floor and ceiling.
pub(super) fn porch(s: &mut Site, stage: Stage) {
    let outer = if stage >= Stage::Santini {
        LIMEWASH
    } else {
        ASHLAR
    };
    let y = [YARD - 1., 7.8];
    let deep = PORCH_WALL - THIN;
    let [half, head] = DOOR;
    let west: [Hole; 2] = [[-half, half, PORCH, head], [-0.55, 0.55, 6.15, 7.2]];
    let inner_z = PORCH_Z - PORCH_WALL;
    let faces = [
        (outer, PORCH_Z, [PORCH_X, PORCH_X + deep]),
        (
            PLASTER,
            inner_z + THIN,
            [PORCH_X + deep, PORCH_X + PORCH_WALL],
        ),
    ];
    for (colour, z, depth) in faces {
        pierced(&mut s.m, colour, false, [[-z, z], depth, y], &west);
    }
    let window: Hole = [-17.4, -16.2, 4.7, 6.7];
    for k in [-1., 1.] {
        let depth = |a: f32, b: f32| [(k * a).min(k * b), (k * a).max(k * b)];
        let long = [PORCH_X + deep, -OUT];
        let skins = [
            (outer, depth(inner_z + THIN, PORCH_Z)),
            (PLASTER, depth(inner_z, inner_z + THIN)),
        ];
        for (colour, across) in skins {
            pierced(&mut s.m, colour, true, [long, across, y], &[window]);
        }
        let at = |p: Vec2, w: f32| v(-16.8 + p.x, 6.1 + p.y, k * w);
        let through = [(inner_z, PLASTER), (PORCH_Z, outer)];
        rounded(&mut s.m, &at, Vec2::splat(0.6), false, through, 4);
        let z = k * (PORCH_Z - 0.3);
        glass(s, v(-17.4, 4.7, z - 0.03), v(-16.2, 6.7, z + 0.03));
    }
    let at = |p: Vec2, w: f32| v(PORCH_X + w, 6.65 + p.y, p.x);
    let through = [(PORCH_WALL, PLASTER), (0., outer)];
    rounded(&mut s.m, &at, Vec2::splat(0.55), false, through, 4);
    let x = PORCH_X + 0.3;
    glass(s, v(x - 0.03, 6.15, -0.55), v(x + 0.03, 7.2, 0.55));
    // The lower chapel's west wall, plastered within the porch round the arch.
    let [half, _, head] = ARCH;
    let end = [[-inner_z, inner_z], [-OUT - THIN, -OUT], y];
    pierced(&mut s.m, PLASTER, false, end, &[[-half, half, y[0], head]]);
    let plan = [PORCH_X, -OUT];
    let long = plan[1] - plan[0] - PORCH_WALL;
    let mid = 0.5 * (plan[0] + PORCH_WALL + plan[1]);
    s.block(FLAG, [mid, 0., long, 2. * inner_z], YARD - 1., PORCH);
    // The threshold under the doors.
    s.block(
        FLAG,
        [PORCH_X + 0.25, 0., 0.5, 2. * DOOR[0]],
        YARD - 1.,
        PORCH,
    );
    let cove = |u: f32, w: f32| {
        let y = PORCH_TOP - 0.8 * (1. - (1. - w.powi(4)).max(0.).sqrt());
        v(mid + 0.5 * long * u, y, inner_z * w)
    };
    let n = s.steps(12, 6, 2);
    ceiling(&mut s.m, n, &cove);
    overhead(&mut s.m, 6, 7.8, &cove);
}

fn glass(s: &mut Site, lo: Vec3, hi: Vec3) {
    crate::parts::block(s.m.glass_part(PANE), lo, hi);
    s.m.collide(0.5 * (lo + hi), hi - lo);
}

/// What the chapel holds besides bones: the pavement, the stucco, the altar and the grilles.
pub(super) fn fittings(s: &mut Site, stage: Stage) {
    pavement(s);
    if stage >= Stage::Santini {
        ribs(s);
        altar(s);
    }
    if stage == Stage::Rint {
        for x in [-1., 1.] {
            for z in [-1., 1.] {
                let from = if x < 0. { -FLANK[2] } else { IN };
                grille(s, true, z * PIER, [x * 3.9, x * from]);
                grille(s, false, x * PIER, [z * 3.9, z * IN]);
            }
        }
    }
}

/// Red and grey hexagonal tiles among the flagstones, down the middle bays each way.
fn pavement(s: &mut Site) {
    let r = 0.36f32;
    let (dx, dz) = (1.5 * r, 3f32.sqrt() * r);
    let mut tiles = crate::ornament::Facets::default();
    let reach = IN - 0.45;
    for i in -19i32..=19 {
        for k in -17i32..=17 {
            let odd = i.rem_euclid(2);
            let c = Vec2::new(i as f32 * dx, (k as f32 + 0.5 * odd as f32) * dz);
            let colour = match (k + (i - odd) / 2 * 2 + odd * 2).rem_euclid(3) {
                0 => RED_TILE,
                1 => GREY_TILE,
                _ => continue,
            };
            let a = c.abs();
            let aisle = a.min_element() < 2.5 && a.max_element() < reach;
            let stairs = c.x < STAIRS[1] + r;
            let altar = c.x > 8.;
            if aisle && !stairs && !altar {
                let ring = (0..6).map(|j| point(c + radial(j, 6) * 0.97 * r, FLOOR + 0.02));
                tiles.push(colour, ring.collect(), Vec3::Y);
            }
        }
    }
    tiles.draw(&mut s.m);
}

/// Santini's stucco: a rib along each groin, and a star where they cross.
fn ribs(s: &mut Site) {
    // On the vault's own facets up close, so that neither cuts the other.
    let n = 10;
    let t = |i: usize| (0.5 * PI * (2. * i as f32 / n as f32 - 1.)).sin();
    for x in BAYS {
        for z in BAYS {
            let part = s.m.part(STUCCO);
            for k in [-1., 1.] {
                let along = Vec2::new(x[1] - x[0], k * (z[1] - z[0])).normalize();
                let side = along.perp() * 0.09;
                let at = |t: f32, side: Vec2| {
                    let c = Vec2::new(across(x, t), across(z, k * t)) + side;
                    point(c, groined([t, t]) - 0.05)
                };
                for i in 0..n {
                    let [a, b] = [t(i), t(i + 1)];
                    let quad = [at(a, side), at(b, side), at(b, -side), at(a, -side)];
                    face(part, &quad, Vec3::NEG_Y);
                }
            }
            let boss = v(across(x, 0.), CROWN - 0.06, across(z, 0.));
            Panel::ceiling(boss, Vec3::X).star(&mut s.m, STUCCO, 0.01, Vec2::ZERO, [0.26, 0.45], 8);
        }
    }
}

/// The altar before the east window: its table, its columns and the crucifix.
fn altar(s: &mut Site) {
    s.block(STUCCO, [9.1, 0., 2.4, 4.4], FLOOR, FLOOR + 0.16);
    s.block(MARBLE, [9.5, 0., 1.0, 2.6], FLOOR, FLOOR + 1.);
    s.block(STUCCO, [9.45, 0., 1.2, 2.8], FLOOR + 1., FLOOR + 1.1);
    for k in [-1., 1.] {
        let p = Vec2::new(9.85, k * 1.15);
        s.block(MARBLE, [p.x, p.y, 0.5, 0.5], FLOOR + 1.1, FLOOR + 1.7);
        kit::column(&mut s.m, MARBLE, p, 0.14, [FLOOR + 1.7, 5.], 8);
        s.block(STUCCO, [p.x, p.y, 0.6, 0.6], 5., 5.25);
        s.roundel(GILT, [p.x, p.y], &[(0.1, 5.25), (0.16, 5.4), (0., 5.65)]);
    }
    let x = 9.6;
    s.block(RED_TILE, [x, 0., 0.5, 0.8], FLOOR + 1.1, FLOOR + 1.6);
    s.block(OAK, [x, 0., 0.12, 0.16], FLOOR + 1.6, 5.3);
    s.block(OAK, [x, 0., 0.12, 1.5], 4.55, 4.7);
    // The figure on the cross.
    let part = s.m.part(STUCCO);
    let at = |y: f32, z: f32| v(x - 0.12, y, z);
    for k in [-1., 1.] {
        wire(part, at(4.35, 0.12 * k), at(4.62, 0.62 * k), 0.045);
        wire(part, at(3.65, 0.07 * k), at(2.75, 0.02 * k), 0.065);
    }
    let p = Vec2::new(x - 0.12, 0.);
    let body = [
        (0.09, 3.6),
        (0.13, 3.72),
        (0.1, 3.95),
        (0.15, 4.3),
        (0.05, 4.45),
    ];
    crate::parts::lathe(part, p, &body, 6, 0.);
    let head = [(0., 4.45), (0.09, 4.55), (0.08, 4.66), (0., 4.72)];
    crate::parts::lathe(part, p, &head, 6, 0.);
}

/// The timber and iron screen before a pyramid, along `x` when `on_x`, on the line `line`.
fn grille(s: &mut Site, on_x: bool, line: f32, [a, b]: [f32; 2]) {
    let (lo, hi) = (a.min(b), a.max(b));
    let top = FLOOR + 3.;
    let place = |u: f32, y: f32| if on_x { v(u, y, line) } else { v(line, y, u) };
    let bays = ((hi - lo) / 2.1).round();
    let mut frame = |from: Vec3, to: Vec3| {
        let pad = Vec3::splat(0.07);
        crate::parts::block(s.m.part(OAK), from.min(to) - pad, from.max(to) + pad);
    };
    for i in 0..=bays as usize {
        let u = lo + 0.07 + (hi - lo - 0.14) * i as f32 / bays;
        frame(place(u, FLOOR + 0.07), place(u, top));
    }
    for y in [FLOOR + 0.1, FLOOR + 1.5, top] {
        frame(place(lo + 0.07, y), place(hi - 0.07, y));
    }
    let part = s.m.part(IRON);
    let cell = 0.3;
    for i in 1..((hi - lo) / cell) as usize {
        let u = lo + cell * i as f32;
        wire(part, place(u, FLOOR), place(u, top), 0.012);
    }
    for i in 1..10 {
        let y = FLOOR + cell * i as f32;
        wire(part, place(lo, y), place(hi, y), 0.012);
    }
    let (p, q) = (place(lo, FLOOR), place(hi, top));
    s.m.collide(0.5 * (p + q), (q - p).max(Vec3::splat(0.14)));
}

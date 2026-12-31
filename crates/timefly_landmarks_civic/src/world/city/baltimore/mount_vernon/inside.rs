//! The church within: cream walls scored like stone, galleries of dark wood along both aisles and
//! across the front under the rose, and the pulpit before three great arches at the north end.
use super::*;

pub(super) const FLAME: Colour = [255, 226, 160];
const SCORE: Colour = [204, 193, 168];
const MOULD: Colour = [240, 234, 218];
const WALNUT: Colour = [74, 44, 30];
const GALLERY: Colour = [50, 35, 28];
const CUSHION: Colour = [132, 34, 40];
const CARPET: Colour = [178, 148, 104];
const BOARDS: Colour = [136, 108, 80];
const PIPES: Colour = [196, 156, 84];
const MAUVE: Colour = [116, 84, 92];
const RECESS: Colour = [166, 160, 154];
const CURTAIN: Colour = [210, 172, 92];
const BRASS: Colour = [150, 116, 62];
/// The cross's blue glass, and its red heart.
const CROSS: [Colour; 2] = [[60, 120, 232], [214, 70, 60]];

/// The galleries: the underside, the floor and the rail; where the side ones' fronts stand off
/// the columns, and the front of the one under the rose.
const DECK: [f32; 3] = [5., 5.4, 6.5];
const RAIL: f32 = timber::ROW + 0.35;
const LOFT: f32 = 16.6;
/// The wall between the entrance hall and the nave, under the loft.
const SCREEN: [f32; 2] = [19., 19.35];
/// The room's sides next to the tower and the turret.
const CHEEKS: [f32; 2] = [-3.95, 6.55];
/// The doorways through that wall, and their springing.
const WAYS: [f32; 2] = [0.85, 3.2];
/// The pulpit wall's arches: from the axis, half the width, the springing; and their common foot.
const GREAT: [f32; 2] = [2.2, 10.2];
const SMALL: [f32; 3] = [3.75, 0.95, 10.1];
const LEDGE: f32 = 6.6;

pub(super) fn draw(s: &mut Site, cross: bool) {
    room(s);
    galleries(s);
    pulpit_wall(s, cross);
    platform(s);
    pews(s);
    windows(s);
    organ(s);
    timber::draw(s);
    lanterns(s);
}

/// The floor and the plaster on the walls, scored like blocks of stone.
fn room(s: &mut Site) {
    let full = s.full();
    let m = &mut s.m;
    let floor = |m: &mut Model, x: [f32; 2], z: [f32; 2]| {
        solid_box(m, BOARDS, v(x[0], 0., z[0]), v(x[1], FLOOR, z[1]));
    };
    floor(m, [WEST[1], EAST[1]], [CROSSING, 17.4]);
    floor(m, [CHEEKS[0] - 0.3, EAST[1]], [17.4, FRONT[0]]);
    let plaster = |m: &mut Model, p: Panel, lo: Vec2, hi: Vec2| {
        p.fill(m, CREAM, 0.015, lo, hi);
        if full {
            let mut y = lo.y + 0.8;
            while y < hi.y - 0.2 {
                p.fill(m, SCORE, 0.02, v2(lo.x, y), v2(hi.x, y + 0.03));
                y += 0.8;
            }
        }
    };
    for k in 0..2 {
        let side = sides::way(k);
        let inner = [WEST, EAST][k][1];
        let p = Panel::wall(v(inner, 0., 0.), Vec3::X * -side);
        let ends = [CROSSING, sides::ENDS[k]].map(|z| (v(0., 0., z)).dot(p.right));
        let (lo, hi) = (ends[0].min(ends[1]), ends[0].max(ends[1]));
        plaster(m, p, v2(lo, FLOOR), v2(hi, AISLE_EAVES[k] - 0.25));
    }
    // The aisles' south ends, and the sides of the room between the towers.
    under_roof(s, 0, [WEST[1], CHEEKS[0]], [17.1, 17.55], FLOOR);
    under_roof(s, 1, [CHEEKS[1], EAST[1]], [SCREEN[0], 20.05], FLOOR);
    // Behind the corner turret.
    under_roof(s, 0, [WEST[1], -8.2], [PULPIT[0], -6.5], FLOOR);
    for (x, z) in [
        ([AXIS - NAVE + 0.1, CHEEKS[0]], 17.1),
        ([CHEEKS[1], AXIS + NAVE - 0.1], SCREEN[0]),
    ] {
        let line = [
            v2(x[0], FLOOR),
            v2(x[1], FLOOR),
            v2(x[1], over(x[1])),
            v2(x[0], over(x[0])),
        ];
        extrude(s, CREAM, Along::Z, [z, FRONT[0]], &line);
    }
    let m = &mut s.m;
    let front = Panel::wall(v(AXIS, 0., FRONT[0]), Vec3::NEG_Z);
    let doors = DOORWAYS.map(|u| [u - DOOR[0], u + DOOR[0]]);
    let mut at = -NAVE;
    for [a, b] in doors {
        plaster(m, front, v2(at, FLOOR), v2(a, DOOR[1]));
        at = b;
    }
    plaster(m, front, v2(at, FLOOR), v2(NAVE, DOOR[1]));
    plaster(m, front, v2(-NAVE, DOOR[1]), v2(NAVE, EAVES - 0.4));
    gable(m, &front);
    // The wall under the loft, with the doorways to the nave.
    let ways = DOORWAYS.map(|u| [AXIS + u - WAYS[0], AXIS + u + WAYS[0], WAYS[1]]);
    let arches = Arches {
        wall: CREAM,
        under: MOULD,
        point: 0.8,
        segs: 6,
    };
    arches.wall(m, true, CHEEKS, SCREEN, [FLOOR, DECK[0]], &ways);
    let carpet = Panel::floor(v(AXIS, FLOOR, 0.), Vec3::Z);
    for u in [-4.55, 4.55] {
        carpet.fill(
            m,
            CARPET,
            0.015,
            v2(u - 0.6, PULPIT[0]),
            v2(u + 0.6, SCREEN[0]),
        );
    }
    carpet.fill(m, CARPET, 0.012, v2(-7.5, PULPIT[0]), v2(7.5, -3.));
}

/// How high a wall under the nave's roof goes at `x`: into the ceiling, not through the slates.
fn over(x: f32) -> f32 {
    RIDGE - 0.4 - (RIDGE - EAVES) / NAVE * (x - AXIS).abs()
}

/// A wall across aisle `k` between `x`, from `foot` up to the slope of its roof.
fn under_roof(s: &mut Site, k: usize, x: [f32; 2], z: [f32; 2], foot: f32) {
    let outer = [WEST, EAST][k][1];
    let nave = AXIS + sides::way(k) * NAVE;
    let top = |x: f32| {
        let t = ((x - outer) / (nave - outer)).clamp(0., 1.);
        AISLE_EAVES[k] - 0.2 + (LEAN - AISLE_EAVES[k]) * t
    };
    let mut line = vec![
        v2(x[0], foot),
        v2(x[1], foot),
        v2(x[1], top(x[1])),
        v2(x[0], top(x[0])),
    ];
    // It stops rising at the nave.
    if (nave - x[0]) * (nave - x[1]) < 0. {
        line.insert(3, v2(nave, top(nave)));
    }
    extrude(s, CREAM, Along::Z, z, &line);
}

/// The plaster of a gable's three-cornered head.
fn gable(m: &mut Model, wall: &Panel) {
    let foot = EAVES - 0.6;
    let steep = (RIDGE - EAVES) / NAVE;
    let half = NAVE - 0.1;
    let y = |u: f32| RIDGE - 0.55 - steep * u;
    let line = [
        v2(-half, foot),
        v2(half, foot),
        v2(half, y(half).max(foot)),
        v2(0., y(0.)),
        v2(-half, y(half).max(foot)),
    ];
    wall.paint(m, CREAM, 0.015, &line);
}

/// The galleries on brackets, their fronts carved with small arches, and the steps of their seats.
fn galleries(s: &mut Site) {
    let full = s.full();
    let m = &mut s.m;
    for k in 0..2 {
        let side = sides::way(k);
        let front = AXIS + side * RAIL;
        let inner = [WEST, EAST][k][1];
        let ends = [[-6.5, 17.1], [PULPIT[0], SCREEN[0]]][k];
        let across = |a: f32, b: f32| [a.min(b), a.max(b)];
        let x = across(front, inner);
        solid_box(
            m,
            GALLERY,
            v(x[0], DECK[0], ends[0]),
            v(x[1], DECK[1], ends[1]),
        );
        let x = across(front, front + side * 0.14);
        solid_box(
            m,
            GALLERY,
            v(x[0], DECK[0] - 0.3, ends[0]),
            v(x[1], DECK[2], ends[1]),
        );
        let x = across(front - side * 0.1, front + side * 0.25);
        deco_box(
            m,
            WALNUT,
            v(x[0], DECK[2], ends[0]),
            v(x[1], DECK[2] + 0.1, ends[1]),
        );
        let panel = Panel::wall(v(front, 0., 0.), Vec3::X * -side);
        let run = ends.map(|z| (v(0., 0., z)).dot(panel.right));
        parapet(m, &panel, [run[0].min(run[1]), run[0].max(run[1])], full);
        // Three rows of seats, each a step over the one before it.
        let rows = if k == 0 { 3 } else { 2 };
        for i in 0..rows {
            let near = front + side * (0.9 + 1.05 * i as f32);
            let y = DECK[1] + 0.3 * i as f32;
            if i > 0 {
                let x = across(near - side * 0.35, inner);
                deco_box(
                    m,
                    BOARDS,
                    v(x[0], y - 0.3, ends[0] + 0.05),
                    v(x[1], y, ends[1]),
                );
            }
            for w in WINDOWS {
                if w - 1.7 > ends[0] {
                    let x = across(near, near + side * 0.42);
                    bench(m, x, [w - 1.7, w + 1.7], y, Some(side));
                }
            }
        }
    }
    // The loft across the front, under the rose.
    let x = CHEEKS;
    solid_box(
        m,
        GALLERY,
        v(x[0], DECK[0], LOFT),
        v(x[1], DECK[1], FRONT[0]),
    );
    solid_box(
        m,
        GALLERY,
        v(AXIS - RAIL, DECK[0], LOFT),
        v(x[0], DECK[1], 17.1),
    );
    solid_box(
        m,
        GALLERY,
        v(x[1], DECK[0], LOFT),
        v(AXIS + RAIL, DECK[1], SCREEN[0]),
    );
    let [lo, hi] = [AXIS - RAIL, AXIS + RAIL];
    solid_box(
        m,
        GALLERY,
        v(lo, DECK[0] - 0.3, LOFT),
        v(hi, DECK[2] + 0.2, LOFT + 0.14),
    );
    deco_box(
        m,
        WALNUT,
        v(lo, DECK[2] + 0.2, LOFT - 0.1),
        v(hi, DECK[2] + 0.3, LOFT + 0.25),
    );
    let panel = Panel::wall(v(AXIS, 0., LOFT), Vec3::NEG_Z);
    parapet(m, &panel, [-RAIL, RAIL], full);
}

/// The small arches along a gallery's front.
fn parapet(m: &mut Model, panel: &Panel, [a, b]: [f32; 2], full: bool) {
    panel.fill(
        m,
        WALNUT,
        0.03,
        v2(a, DECK[0] - 0.05),
        v2(b, DECK[0] + 0.12),
    );
    if !full {
        return;
    }
    let n = ((b - a) / 0.62) as usize;
    for i in 0..n {
        let u = a + (b - a) * (i as f32 + 0.5) / n as f32;
        let foot = v2(u, DECK[0] + 0.3);
        let arch = crate::stained::pointed(foot, [0.42, 0.95], 2);
        panel.paint(m, WALNUT, 0.03, &arch);
    }
}

/// A pew along one axis: its seat, a red cushion and its back. `across` is its depth, with its
/// back on the side `lean`; without one it faces the pulpit, along `z`.
fn bench(m: &mut Model, across: [f32; 2], along: [f32; 2], y: f32, lean: Option<f32>) {
    let put = |m: &mut Model, c: Colour, d: [f32; 2], h: [f32; 2]| {
        let (lo, hi) = if lean.is_some() {
            (v(d[0], y + h[0], along[0]), v(d[1], y + h[1], along[1]))
        } else {
            (v(along[0], y + h[0], d[0]), v(along[1], y + h[1], d[1]))
        };
        deco_box(m, c, lo, hi);
        (lo, hi)
    };
    let back = if lean.unwrap_or(1.) > 0. {
        [across[1] - 0.06, across[1]]
    } else {
        [across[0], across[0] + 0.06]
    };
    put(m, WALNUT, across, [0.3, 0.42]);
    put(
        m,
        CUSHION,
        [across[0] + 0.05, across[1] - 0.05],
        [0.42, 0.47],
    );
    put(m, WALNUT, back, [0.05, 0.95]);
    let (lo, hi) = (across[0], across[1]);
    let (a, b) = if lean.is_some() {
        (v(lo, y, along[0]), v(hi, y + 0.9, along[1]))
    } else {
        (v(along[0], y, lo), v(along[1], y + 0.9, hi))
    };
    m.collide(0.5 * (a + b), b - a);
}

/// Pews on the floor: a wide block down the middle and one under each gallery.
fn pews(s: &mut Site) {
    let rows = 20;
    for i in 0..rows {
        let z = -2.2 + 0.95 * i as f32;
        let deep = [z, z + 0.45];
        let blocks = [
            [AXIS - 3.85, AXIS - 0.04],
            [AXIS + 0.04, AXIS + 3.85],
            [WEST[1] + 0.1, AXIS - RAIL + 0.3],
            [AXIS + RAIL - 0.3, EAST[1] - 0.1],
        ];
        for (k, run) in blocks.into_iter().enumerate() {
            if z > [18., 18., 16.2, 18.][k] {
                continue;
            }
            bench(&mut s.m, deep, run, FLOOR, None);
            if s.full() {
                for x in run {
                    let [lo, hi] = [
                        v(x - 0.05, FLOOR, z - 0.05),
                        v(x + 0.05, FLOOR + 0.8, z + 0.47),
                    ];
                    deco_box(&mut s.m, WALNUT, lo, hi);
                }
            }
        }
    }
}

/// The north wall: a great arch over the pulpit with a stained-glass cross in it, one with organ
/// pipes to each side, and a door under each of those.
fn pulpit_wall(s: &mut Site, cross: bool) {
    let segs = s.steps(12, 8, 4);
    let full = s.full();
    let m = &mut s.m;
    let z = [PULPIT[1], PULPIT[0]];
    let ends = [WEST[1], EAST[1]];
    let arches = Arches {
        wall: CREAM,
        under: MOULD,
        point: 1.,
        segs,
    };
    solid_box(m, CREAM, v(ends[0], FLOOR, z[0]), v(ends[1], LEDGE, z[1]));
    let [apart, half, spring] = SMALL;
    let nave = [AXIS - NAVE, AXIS + NAVE];
    let open = [
        [AXIS - apart - half, AXIS - apart + half, spring],
        [AXIS - GREAT[0], AXIS + GREAT[0], GREAT[1]],
        [AXIS + apart - half, AXIS + apart + half, spring],
    ];
    arches.wall(m, true, nave, z, [LEDGE, EAVES - 0.4], &open);
    under_roof(s, 0, [ends[0], nave[0]], z, LEDGE);
    under_roof(s, 1, [nave[1], ends[1]], z, LEDGE);
    let m = &mut s.m;
    let front = Panel::wall(v(AXIS, 0., PULPIT[0]), Vec3::Z);
    gable(m, &front);
    let back = v(0., 0., CROSSING + 0.4);
    solid_box(
        m,
        RECESS,
        v(nave[0], LEDGE - 0.2, CROSSING),
        v(nave[1], EAVES, back.z),
    );
    let lid = [v(nave[0], 14.1, CROSSING), v(nave[1], 14.45, PULPIT[1])];
    solid_box(m, RECESS, lid[0], lid[1]);
    let wall = Wall::new([AXIS, PULPIT[0]], [0., 1.], s.lod);
    let great = Voussoirs {
        u: 0.,
        half: GREAT[0],
        spring: GREAT[1],
        point: 1.,
        wide: 0.42,
    };
    great.draw(s, &wall, [MOULD, MOULD], LEDGE, 0.2);
    for side in [-1.0f32, 1.] {
        let u = side * apart;
        let small = Voussoirs {
            u,
            half,
            spring,
            point: 1.,
            wide: 0.3,
        };
        small.draw(s, &wall, [MOULD, MOULD], LEDGE, 0.14);
        pipes(
            s,
            [AXIS + u, PULPIT[0] - 0.55],
            [LEDGE + 0.2, 11.5],
            7,
            0.24,
            Vec3::Z,
        );
        // The door under it.
        let door = Opening::new(u, 1.05, FLOOR, 4.6, Head::Pointed);
        wall.pane(s.m.part(GALLERY), door, 0.03);
        let frame = Voussoirs {
            u,
            half: 0.52,
            spring: 4.6 - 0.92,
            point: 1.,
            wide: 0.22,
        };
        frame.draw(s, &wall, [MOULD, MOULD], FLOOR, 0.12);
        // And one at each aisle's end, on the floor and in the gallery.
        for y in [FLOOR, DECK[1]] {
            let far = Opening::new(
                [-8.1, 7.6][(side > 0.) as usize],
                1.1,
                y,
                y + 2.7,
                Head::Pointed,
            );
            wall.pane(s.m.part(GALLERY), far, 0.03);
        }
    }
    // The ledge, and the row of gilt niches under it.
    wall.rib(s.m.part(MOULD), [-NAVE, NAVE], [LEDGE - 0.25, LEDGE], 0.3);
    wall.rib(
        s.m.part(MOULD),
        [-GREAT[0] - 0.4, GREAT[0] + 0.4],
        [6., LEDGE - 0.2],
        0.5,
    );
    for i in 0..7 {
        let u = 0.62 * (i as f32 - 3.);
        let niche = crate::stained::pointed(v2(u, 3.7), [0.5, 2.1], if full { 4 } else { 2 });
        front.paint(&mut s.m, CURTAIN, 0.04, &niche);
    }
    let deep = Panel::wall(v(AXIS, 0., back.z), Vec3::Z);
    let field = crate::stained::pointed(v2(0., 7.8), [2.7, 5.2], if full { 6 } else { 3 });
    deep.paint(
        &mut s.m,
        MOULD,
        0.02,
        &crate::stained::pointed(v2(0., 7.7), [3., 5.5], 6),
    );
    deep.paint(&mut s.m, MAUVE, 0.04, &field);
    if cross {
        glass_cross(s, &deep);
    }
}

/// The cross of blue glass over the pulpit, lit from behind.
fn glass_cross(s: &mut Site, wall: &Panel) {
    let mut lay = |c: Colour, lift: f32, lo: Vec2, hi: Vec2| {
        let ring = [lo, v2(hi.x, lo.y), hi, v2(lo.x, hi.y)].map(|p| wall.point(p) + Vec3::Z * lift);
        face(
            s.m.finished_part(Finish::Stained(Side::Inside), c),
            &ring,
            Vec3::Z,
        );
    };
    let [blue, red] = CROSS;
    lay(blue, 0.08, v2(-0.14, 8.6), v2(0.14, 11.6));
    lay(blue, 0.09, v2(-0.85, 10.4), v2(0.85, 10.68));
    lay(red, 0.1, v2(-0.2, 10.34), v2(0.2, 10.74));
}

/// The platform: a half round step with a rail, the pulpit in the middle and seats behind it.
fn platform(s: &mut Site) {
    let n = s.steps(16, 10, 4);
    let z = PULPIT[0];
    let half = |a: f32, b: f32| -> Vec<Vec2> {
        (0..=n)
            .map(|i| Vec2::from_angle(PI * i as f32 / n as f32))
            .map(|p| v2(AXIS + p.x * a, z + p.y * b))
            .collect()
    };
    let full = s.full();
    let m = &mut s.m;
    prism(m.part(CARPET), &half(4.3, 4.2), FLOOR, FLOOR + 0.18, false);
    m.collide(v(AXIS, FLOOR + 0.09, z + 1.8), v(7., 0.18, 3.6));
    prism(m.part(WALNUT), &half(2.5, 2.6), FLOOR, FLOOR + 0.95, false);
    m.collide(v(AXIS, FLOOR + 0.45, z + 1.1), v(4.2, 0.95, 2.2));
    // The rail before it, on turned posts.
    let rail = half(3.75, 3.65);
    for w in rail.windows(2) {
        s.rod(
            WALNUT,
            point(w[0], FLOOR + 0.95),
            point(w[1], FLOOR + 0.95),
            0.08,
        );
        if full {
            for t in [0., 0.5] {
                let p = w[0].lerp(w[1], t);
                let post = [(0.07, 0.18), (0.04, 0.4), (0.06, 0.6), (0.04, 0.9)];
                lathe_sides(
                    s.m.part(WALNUT),
                    p,
                    &post.map(|(r, y)| (r, FLOOR + y)),
                    5,
                    0.,
                );
            }
        }
    }
    let m = &mut s.m;
    let top = FLOOR + 0.95;
    solid_box(
        m,
        WALNUT,
        v(AXIS - 0.75, top, z + 1.6),
        v(AXIS + 0.75, top + 1.15, z + 2.25),
    );
    deco_box(
        m,
        CUSHION,
        v(AXIS - 0.5, top + 1.15, z + 1.65),
        v(AXIS + 0.5, top + 1.22, z + 2.1),
    );
    for x in [-1.5, 0., 1.5] {
        let c = AXIS + x;
        deco_box(
            m,
            CUSHION,
            v(c - 0.4, top + 0.4, z + 0.2),
            v(c + 0.4, top + 0.52, z + 0.8),
        );
        deco_box(
            m,
            WALNUT,
            v(c - 0.45, top, z + 0.1),
            v(c + 0.45, top + 1.6, z + 0.2),
        );
        deco_box(
            m,
            WALNUT,
            v(c - 0.42, top, z + 0.2),
            v(c + 0.42, top + 0.4, z + 0.8),
        );
    }
    for side in [-1.0f32, 1.] {
        for i in 0..4 {
            let x = [AXIS + side * 2.3, AXIS + side * (3.3 - 0.25 * i as f32)];
            let [a, b] = [x[0].min(x[1]), x[0].max(x[1])];
            let y = FLOOR + 0.24 * i as f32;
            deco_box(m, CARPET, v(a, y, z + 0.1), v(b, y + 0.24, z + 1.));
        }
    }
}

/// A row of `n` gilt pipes, tallest in the middle, their backs along `x`.
fn pipes(s: &mut Site, [x, z]: [f32; 2], [lo, hi]: [f32; 2], n: usize, wide: f32, _out: Vec3) {
    let sides = s.steps(8, 5, 4);
    for i in 0..n {
        let t = i as f32 - 0.5 * (n - 1) as f32;
        let top = hi - 0.35 * t.abs() * wide / 0.24;
        let r = 0.42 * wide;
        let c = v2(x + wide * t, z);
        let line = [(0.4 * r, lo), (r, lo + 0.5), (r, top), (0.6 * r, top)];
        lathe_sides(s.m.part(PIPES), c, &line, sides, 0.);
    }
}

/// The organ in the loft: towers of pipes that leave the rose clear between them.
fn organ(s: &mut Site) {
    let z = FRONT[0] - 0.75;
    let [lo, hi] = [
        v(CHEEKS[0] + 0.2, DECK[1], z - 0.5),
        v(CHEEKS[1] - 0.2, DECK[1] + 1.9, FRONT[0]),
    ];
    solid_box(&mut s.m, GALLERY, lo, hi);
    let foot = DECK[1] + 1.9;
    for (u, n, top) in [
        (-4.1, 7, 13.2),
        (-2.35, 5, 11.4),
        (0., 11, 10.),
        (2.35, 5, 11.4),
        (4.1, 7, 13.2),
    ] {
        pipes(s, [AXIS + u * 0.95, z], [foot, top], n, 0.22, Vec3::NEG_Z);
    }
    for u in [-5., -3.15, -1.55, 1.55, 3.15, 5.] {
        let x = AXIS + u * 0.98;
        let top = if u.abs() > 3. { 13. } else { 11. };
        let [lo, hi] = [v(x - 0.1, foot, z - 0.15), v(x + 0.1, top, z + 0.15)];
        deco_box(&mut s.m, GALLERY, lo, hi);
        let tip = [(0.16, top), (0.12, top + 0.3), (0., top + 1.2)];
        lathe_sides(s.m.part(GALLERY), v2(x, z), &tip, 4, PI / 4.);
    }
    let box_of = [v(CHEEKS[0], foot, z), v(CHEEKS[1], 10., FRONT[0])];
    s.m.collide(0.5 * (box_of[0] + box_of[1]), box_of[1] - box_of[0]);
    // The console and its bench.
    let c = v(AXIS, DECK[1], 18.6);
    solid_box(
        &mut s.m,
        WALNUT,
        c - v(0.9, 0., 0.35),
        c + v(0.9, 1.2, 0.35),
    );
    deco_box(&mut s.m, WALNUT, c - v(0.6, 0., 1.), c + v(0.6, 0.5, -0.65));
}

/// The glass, aglow with the day.
fn windows(s: &mut Site) {
    let mut glass = Stained::new(Side::Inside, s.lod, MOULD, FLOWERS);
    let [sill, wide, high] = WINDOW;
    for k in 0..2 {
        let side = sides::way(k);
        let inner = [WEST, EAST][k][1];
        for z in WINDOWS {
            let at = Panel::wall(v(inner - side * 0.03, sill, z), Vec3::X * -side);
            glass.window(&at, [wide, high], 2);
        }
    }
    let [y, r] = ROSE;
    let middle = Panel::wall(v(AXIS, y, FRONT[0] - 0.03), Vec3::NEG_Z);
    glass.of(ROSES).rose(&middle, r, 12, 0.);
    glass.draw(&mut s.m);
}

/// Lanterns on chains beside the columns, small lights on the walls, and what lights the rooms.
fn lanterns(s: &mut Site) {
    let n = s.steps(6, 5, 4);
    for k in 0..2 {
        let side = sides::way(k);
        let inner = [WEST, EAST][k][1];
        for z in COLUMNS {
            let c = v2(AXIS + side * (timber::ROW - 0.75), z + 0.6);
            let y = 8.;
            s.rod(IRON, point(c, y + 0.7), point(c, 15.6), 0.025);
            let glow = [(0.2, y - 0.3), (0.24, y + 0.3)];
            lathe_sides(s.m.part(FLAME), c, &glow, n, 0.);
            let cap = [
                (0.28, y + 0.3),
                (0.28, y + 0.38),
                (0.06, y + 0.7),
                (0., y + 0.75),
            ];
            lathe_sides(s.m.part(BRASS), c, &cap, n, 0.);
            let foot = [
                (0., y - 0.5),
                (0.24, y - 0.36),
                (0.24, y - 0.3),
                (0., y - 0.29),
            ];
            lathe_sides(s.m.part(BRASS), c, &foot, n, 0.);
            for y in [3.7, 8.2] {
                let at = v(inner - side * 0.14, y, z + 0.7);
                deco_box(
                    &mut s.m,
                    FLAME,
                    at - v(0.07, 0.14, 0.07),
                    at + v(0.07, 0.14, 0.07),
                );
            }
        }
    }
    let m = &mut s.m;
    let hall = [
        v(WEST[1] - 0.15, FLOOR - 0.1, CROSSING - 0.05),
        v(EAST[1] + 0.15, RIDGE - 0.2, FRONT[0] + 0.1),
    ];
    for z in [-4., 5., 14.] {
        m.light(v(AXIS, 9.5, z), 7., hall);
    }
    let porch = [
        v(CHEEKS[0] - 0.05, FLOOR - 0.1, SCREEN[1] - 0.05),
        v(CHEEKS[1] + 0.05, DECK[0] + 0.05, FRONT[0] + 0.1),
    ];
    m.light(v(AXIS, 4.2, 21.1), 4., porch);
}

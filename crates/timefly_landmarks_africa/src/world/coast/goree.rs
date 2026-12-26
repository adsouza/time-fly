//! Gorée, a small island off Dakar with a town of pink and yellow houses, a round fort at one end and
//! a rock at the other; and the House of Slaves, built about 1776: low cells round a court, two
//! curved flights of steps up to the merchants' rooms, and between them a passage that ends at the sea.
//!
//! `+x` is east, `+z` south. The island is part of the model, on the sea's own level. In the house's
//! own frame `+x` looks north-east over the water: a fly can go through the gate, across the court and
//! out by the door on the sea.
use super::goree_plan::{HOUSES, SHORE};
use super::*;

const ROSE: Colour = [196, 116, 98];
const DEEP: Colour = [160, 84, 72];
const GREEN: Colour = [72, 98, 84];
const ROCK: Colour = [70, 64, 62];

/// The house's corners in `x`: the street, the court's two sides, the upper wall, and the sea.
const X: [f32; 5] = [-12.4, -8.9, -1.2, 1.8, 12.4];
const HALF: f32 = 9.2;
const COURT: f32 = 5.5;
const LOWER: f32 = 3.7;
const UPPER: f32 = 7.6;

fn slab(s: &mut Site, c: Colour, [x0, x1]: [f32; 2], [z0, z1]: [f32; 2], [lo, hi]: [f32; 2]) {
    s.block(
        c,
        [0.5 * (x0 + x1), 0.5 * (z0 + z1), x1 - x0, z1 - z0],
        lo,
        hi,
    );
}

/// Where the House of Slaves stands, and its turn in degrees.
const HOUSE: ([f32; 2], f32) = ([141., -50.], -46.);
const GRASS: Colour = [142, 140, 92];
const STREET: Colour = [206, 176, 132];
const BASALT: Colour = [98, 88, 80];
/// The middle of the round fort at the island's north end.
const FORT: Vec2 = Vec2::new(-106., -393.);

pub(super) fn island(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    let shore = metres(&SHORE);
    s.with_finish(Finish::Plaster, |s| {
        land(s, &shore);
        town(s, &shore, stage);
        if stage != "fort" {
            let base = ground(&shore, HOUSE.0.into());
            raised(s, base, |s| {
                s.placed(HOUSE.0.into(), HOUSE.1.to_radians(), house);
            });
        }
        castel(s, &shore, stage);
        for i in 0..s.steps(46, 30, 16) {
            let p = Vec2::new(
                -190. + 380. * spread(i * 7),
                -260. + 560. * spread(i * 11 + 2),
            );
            if inside(&shore, p) > 16. && clear(p) {
                let lo = ground(&shore, p);
                if i % 3 == 0 {
                    baobab(s, point(p, lo), 9. + 4. * spread(i), 0.9, true);
                } else {
                    s.tree(p, lo, 5. + 4. * spread(i));
                }
            }
        }
    });
    if stage == "now" {
        s.with_finish(Finish::Stone, round_fort);
    }
}

/// How high the ground stands over the sea at `p`: a flat town, and the Castel, a rock of basalt.
fn ground(shore: &[Vec2], p: Vec2) -> f32 {
    let deep = inside(shore, p);
    let flat = (0.55 * deep).clamp(-3., 4.);
    let rock = ((p - Vec2::new(92., 290.)) / Vec2::new(92., 124.)).length();
    let rise = 26. * ((1.12 - rock) / 0.42).clamp(0., 1.);
    if deep > 0. {
        flat.max(rise.min(1.1 * deep))
    } else {
        flat
    }
}

fn land(s: &mut Site, shore: &[Vec2]) {
    let half = Vec2::new(222., 456.);
    let cell = [9., 13., 24.][s.steps(0, 1, 2)];
    let n = (2. * half / cell).ceil();
    let step = 2. * half / n;
    let heights: Vec<_> = (0..=n.y as usize)
        .flat_map(|k| (0..=n.x as usize).map(move |i| Vec2::new(i as f32, k as f32) * step - half))
        .map(|p| point(p, ground(shore, p)))
        .collect();
    let row = n.x as usize + 1;
    for k in 0..n.y as usize {
        for i in 0..n.x as usize {
            let at = k * row + i;
            let quad = [
                heights[at],
                heights[at + 1],
                heights[at + row + 1],
                heights[at + row],
            ];
            if quad.iter().all(|p| p.y <= -1.) {
                continue;
            }
            let up = (quad[2] - quad[0])
                .cross(quad[1] - quad[3])
                .normalize_or_zero();
            let mean = quad.iter().map(|p| p.y).sum::<f32>() / 4.;
            let c = if up.y.abs() < 0.8 {
                BASALT
            } else if mean > 7. {
                GRASS
            } else {
                STREET
            };
            let part = s.m.part(c);
            face(part, &quad[..3], Vec3::Y);
            face(part, &[quad[0], quad[2], quad[3]], Vec3::Y);
        }
    }
    s.heap(half, 14., |p| ground(shore, p));
}

/// Whether `p` lies off every house.
fn clear(p: Vec2) -> bool {
    HOUSES.iter().all(|h| {
        let at = Vec2::new(f32::from(h[0]), f32::from(h[1]));
        p.distance(at) > 3. + 0.05 * f32::from(h[2].max(h[3]))
    }) && p.distance(HOUSE.0.into()) > 24.
        && p.distance(FORT) > 40.
}

/// What `f` lays, lifted by `base`.
fn raised(s: &mut Site, base: f32, f: impl FnOnce(&mut Site)) {
    let before = std::mem::take(&mut s.m);
    f(s);
    let mut laid = std::mem::replace(&mut s.m, before);
    laid.raise(base);
    s.m.extend(laid);
}

/// The houses of the town, by their outlines: straw at first, then plaster in warm colours under tiles.
fn town(s: &mut Site, shore: &[Vec2], stage: &str) {
    let paints = [
        ROSE,
        [214, 158, 88],
        [226, 190, 124],
        [186, 96, 76],
        [222, 206, 172],
        [204, 132, 100],
    ];
    for (i, row) in HOUSES.iter().enumerate() {
        let [x, z] = [f32::from(row[0]), f32::from(row[1])];
        let (l, w) = (0.1 * f32::from(row[2]), 0.1 * f32::from(row[3]));
        let lo = ground(shore, Vec2::new(x, z));
        if stage == "fort" {
            if i % 4 == 0 && z < 150. {
                hut(s, [paints[4], STRAW], Vec2::new(x, z), lo, [2.4, 2.1, 2.6]);
            }
            continue;
        }
        if stage == "trade" && (i % 3 == 0 || z > 150.) {
            continue;
        }
        let small = l.min(w) < 5.5;
        let h = if small || l * w > 700. || spread(i * 7) < 0.3 {
            3.6
        } else {
            7.
        };
        s.placed(Vec2::new(x, z), f32::from(row[4]).to_radians(), |s| {
            s.block(paints[(i * 5) % 6], [0., 0., l, w], lo - 1.2, lo + h);
            if small || !s.near() {
                s.block(ROOFTILE, [0., 0., l + 0.3, w + 0.3], lo + h, lo + h + 0.3);
            } else {
                hip(
                    s,
                    ROOFTILE,
                    [0., 0., l - 0.6, w - 0.6],
                    lo + h,
                    0.2 * l.min(w),
                );
            }
            if s.near() {
                shutters(s, [l, w], lo, h, i);
            }
        });
    }
}

/// Rows of shutters on the two long sides of a house.
fn shutters(s: &mut Site, [l, w]: [f32; 2], lo: f32, h: f32, seed: usize) {
    let paint = [GREEN, [86, 112, 140], [120, 70, 52]][seed % 3];
    let gap = if s.full() { 3.2 } else { 5. };
    let n = ((l / gap) as usize).clamp(1, 8);
    for side in [-1., 1.] {
        for k in 0..n {
            let x = l * ((k as f32 + 0.5) / n as f32 - 0.5);
            let at = |y: f32| Vec3::new(x, y, side * 0.5 * w);
            pane(s, paint, at(lo + 0.5), Vec2::new(0., side), [1., 2.]);
            if h > 5. {
                pane(s, paint, at(lo + 4.2), Vec2::new(0., side), [1., 1.9]);
            }
        }
    }
}

/// The old fort's walls on the rock, and since 1999 a white memorial like a sail.
fn castel(s: &mut Site, shore: &[Vec2], stage: &str) {
    let mid = Vec2::new(98., 300.);
    let n = 9;
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|i| mid + radial(i, n) * Vec2::new(44., 56.));
        let lo = ground(shore, a).min(ground(shore, b));
        let high = if stage == "fort" {
            5.
        } else {
            1.2 + 2.6 * spread(i * 3)
        };
        mudwall(s, BASALT, [a, b], 1.6, [lo - 1., lo + high]);
    }
    if stage != "now" {
        return;
    }
    let foot = Vec2::new(77., 276.);
    let lo = ground(shore, foot);
    let sail = [
        Vec2::new(-5., 0.),
        Vec2::new(5., 0.),
        Vec2::new(3.4, 9.),
        Vec2::new(-1., 17.),
        Vec2::new(-4.2, 9.),
    ];
    s.pierced(WHITEWASH, point(foot, lo), Vec2::from_angle(0.5), &sail, 1.);
    s.m.collide(point(foot, lo + 8.), Vec3::new(8., 16., 5.));
}

/// The Fort d'Estrées: a ring of rooms two floors high round an open yard, finished in 1856.
fn round_fort(s: &mut Site) {
    let n = s.steps(36, 24, 14);
    let [out, inner, lo, hi] = [26., 12.5, 2., 11.5];
    let part = |s: &mut Site, i: usize| {
        let ring = |r: f32, i: usize| FORT + radial(i, n) * r;
        let bit = [
            ring(out, i),
            ring(out, i + 1),
            ring(inner, i + 1),
            ring(inner, i),
        ];
        s.polygon([176, 146, 112], &bit, lo, hi);
        let mid = 0.5 * (bit[0] + bit[1]);
        let way = (mid - FORT).normalize_or_zero();
        s.placed(mid - way * 0.6, facing(way), |s| {
            s.block(
                WHITEWASH,
                [0., 0., 0.8 * TAU * out / n as f32, 1.],
                hi,
                hi + 1.2,
            )
        });
        if s.near() && i.is_multiple_of(2) {
            for y in [4.2, 8.] {
                s.panel(SHADE, mid, way, [1.3, 1.9], y);
            }
        }
    };
    for i in 0..n {
        part(s, i);
    }
}

fn house(s: &mut Site) {
    s.with_finish(Finish::Plaster, |s| {
        for side in [-1., 1.] {
            let across = |a: f32, b: f32| if side > 0. { [a, b] } else { [-b, -a] };
            slab(s, ROSE, [X[0], X[1]], across(1.3, HALF), [0., LOWER]);
            slab(s, ROSE, [X[1], X[2]], across(COURT, HALF), [0., LOWER]);
            slab(s, ROSE, [X[2], X[4]], across(0.8, HALF), [0., LOWER]);
            slab(
                s,
                WHITEWASH,
                [X[0] - 0.12, X[2]],
                across(HALF - 0.1, HALF + 0.12),
                [LOWER, LOWER + 0.35],
            );
            flight(s, side);
        }
        // Over the gate and over the passage.
        slab(s, ROSE, [X[0], X[1]], [-1.3, 1.3], [2.9, LOWER]);
        slab(
            s,
            WHITEWASH,
            [X[0] - 0.12, X[0] + 0.3],
            [-HALF, HALF],
            [LOWER, LOWER + 0.35],
        );
        slab(s, ROSE, [X[2], X[4]], [-0.8, 0.8], [2.5, LOWER]);
        // Lean roofs over the cells.
        slab(
            s,
            ROOFTILE,
            [X[0] + 0.3, X[1] + 0.3],
            [-HALF, HALF],
            [LOWER, LOWER + 0.2],
        );
        for side in [-1., 1.] {
            let z = side * 0.5 * (COURT + HALF);
            s.block(
                ROOFTILE,
                [0.5 * (X[1] + X[2]), z, X[2] - X[1], HALF - COURT + 0.4],
                LOWER,
                LOWER + 0.2,
            );
        }
        upstairs(s);
        openings(s);
    });
    s.with_finish(Finish::Stone, |s| {
        // Black rocks between the wall and the waves.
        for i in 0..s.steps(16, 12, 7) {
            let p = Vec2::new(14. + 4.5 * spread(i * 3), -11. + 22. * spread(i * 7 + 1));
            if p.y.abs() < 1.4 {
                continue;
            }
            let r = 0.8 + 0.9 * spread(i * 5);
            s.post(
                ROCK,
                p,
                &[(r, 0.), (0.8 * r, 0.5 * r), (0., 0.8 * r)],
                s.steps(7, 6, 5),
            );
        }
    });
}

/// One of the two flights: out from the passage's door, round, and up to the landing over it.
fn flight(s: &mut Site, side: f32) {
    let n = s.steps(13, 9, 6);
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let x = -6.4 + 4.2 * t;
        let z = side * (1.75 + 1.9 * (PI * t).sin() - 0.1 * t);
        let top = LOWER * (i as f32 + 1.) / n as f32;
        if top < 0.6 {
            continue;
        }
        s.block(ROSE, [x, z, 4.2 / n as f32 + 0.12, 1.5], 0., top);
        if s.near() {
            let rail = [x, z + side * 0.72, 4.2 / n as f32 + 0.12, 0.2];
            s.block(DEEP, rail, top, top + 0.75);
        }
    }
    if side > 0. {
        s.block(ROSE, [-1.75, 0., 1.3, 4.9], LOWER - 0.35, LOWER);
    }
}

/// The merchants' floor: a gallery of columns over the court, and rooms with tall windows behind.
fn upstairs(s: &mut Site) {
    slab(s, ROSE, [X[3], X[4]], [-HALF, HALF], [LOWER, UPPER]);
    slab(
        s,
        WHITEWASH,
        [X[2], X[4] + 0.1],
        [-HALF - 0.1, HALF + 0.1],
        [LOWER, LOWER + 0.22],
    );
    slab(
        s,
        WHITEWASH,
        [X[2], X[4]],
        [-HALF, HALF],
        [UPPER - 0.5, UPPER],
    );
    for i in 0..8 {
        let z = 2.5 * (i as f32 - 3.5);
        let p = Vec2::new(X[2] + 0.35, z);
        s.post(
            WHITEWASH,
            p,
            &[(0.26, LOWER), (0.21, UPPER - 0.5)],
            s.steps(10, 6, 4),
        );
        if i < 7 && i != 3 {
            s.block(
                WHITEWASH,
                [p.x, z + 1.25, 0.16, 2.2],
                LOWER + 0.2,
                LOWER + 1.,
            );
        }
    }
    let l = X[4] - X[2];
    hip(
        s,
        ROOFTILE,
        [0.5 * (X[2] + X[4]), 0., l, 2. * HALF],
        UPPER,
        2.2,
    );
}

fn openings(s: &mut Site) {
    for i in 0..6 {
        let z = 3. * (i as f32 - 2.5);
        // Tall shutters over the sea and the gallery, slits for the cells below.
        s.panel(GREEN, Vec2::new(X[4], z), Vec2::X, [1.1, 2.3], LOWER + 0.6);
        s.panel(
            GREEN,
            Vec2::new(X[3], z),
            Vec2::NEG_X,
            [1.2, 2.5],
            LOWER + 0.3,
        );
        if s.near() {
            pane(s, SHADE, Vec3::new(X[4], 1.9, z), Vec2::X, [0.25, 0.7]);
        }
        if i != 2 && i != 3 {
            s.panel(GREEN, Vec2::new(X[0], z), Vec2::NEG_X, [1., 1.7], 1.2);
        }
    }
    for side in [-1., 1.] {
        for x in [-7.4, -5., -2.6] {
            s.panel(
                SHADE,
                Vec2::new(x, side * COURT),
                Vec2::new(0., -side),
                [0.9, 1.9],
                0.1,
            );
        }
        for x in [3.6, 6.6, 9.6] {
            let z = side * HALF;
            s.panel(
                GREEN,
                Vec2::new(x, z),
                Vec2::new(0., side),
                [1.1, 2.2],
                LOWER + 0.6,
            );
        }
    }
}

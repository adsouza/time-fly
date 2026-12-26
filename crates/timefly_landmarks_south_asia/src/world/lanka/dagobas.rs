//! Two of the great dagobas of Anuradhapura: Ruwanwelisaya, white again, and Jetavanaramaya, once
//! the third tallest building on earth. `+x` runs along the court's side, a little north of east.
use super::*;

const DOME: Vec2 = Vec2::new(1., 8.);
const PAVING: Colour = [196, 184, 164];

/// How a dagoba stands at one date.
#[derive(Clone, Copy, PartialEq)]
enum Crown {
    /// Its spire and pinnacle whole.
    Whole,
    /// The spire broken off.
    Broken,
}

/// Radius of the dome, height of its shoulder and height over all.
#[derive(Clone, Copy)]
struct Size {
    r: f32,
    crown: f32,
    top: f32,
}

/// The dome's profile from `lo` up to its shoulder.
fn dome(lo: f32, size: Size) -> Vec<(f32, f32)> {
    let Size { r, crown, .. } = size;
    let tier = 0.045 * r;
    let mut line = Vec::new();
    for i in 0..3 {
        let out = r * (1.11 - 0.035 * i as f32);
        line.push((out, lo + tier * i as f32));
        line.push((out, lo + tier * (i as f32 + 1.)));
    }
    let foot = lo + 3. * tier;
    for i in 0..=9 {
        let t = i as f32 / 9. * 0.93;
        line.push((
            r * (1. - t.powf(2.3)).powf(0.5),
            foot + (crown - foot) * t / 0.93,
        ));
    }
    line.push((0., crown + 0.2));
    line
}

/// A dagoba on the platform `lo` metres up, with its dome in one round heap of colliders.
fn dagoba(s: &mut Site, c: [Colour; 2], lo: f32, size: Size, crown: Crown) {
    let line = dome(lo, size);
    let n = s.m.colliders.len();
    s.roundel(c[0], [0., 0.], &line);
    s.m.colliders.truncate(n);
    let cell = 0.12 * size.r;
    s.heap(Vec2::splat(1.12 * size.r), cell, |p| {
        let out = p.length();
        line.windows(2)
            .rev()
            .find(|w| w[0].0 >= out)
            .map_or(0., |w| {
                let t = (w[0].0 - out) / (w[0].0 - w[1].0).max(0.01);
                w[0].1 + (w[1].1 - w[0].1) * t.clamp(0., 1.)
            })
    });
    let r = size.r;
    let base = size.crown - 0.04 * r;
    // The square house of the gods, then the spire that parasols grew into.
    let house = 0.42 * r;
    let deck = size.crown + 0.19 * r;
    s.block(c[0], [0., 0., house, house], base, deck);
    s.block(
        c[1],
        [0., 0., 1.12 * house, 1.12 * house],
        deck,
        deck + 0.03 * r,
    );
    if s.near() {
        for way in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
            let at = point(way * 0.5 * house, size.crown + 0.1 * r);
            let disc: Vec<_> = (0..10)
                .map(|i| Vec2::from_angle(TAU * i as f32 / 10.) * 0.05 * r)
                .collect();
            s.relief(c[1], at, way, &disc, 0.3);
        }
    }
    let foot = deck + 0.03 * r;
    match crown {
        Crown::Whole => {
            let n = s.steps(20, 12, 8);
            let tip = size.top - 0.07 * size.top;
            let mut cone = Vec::new();
            let rings = s.steps(12, 6, 1);
            for i in 0..rings {
                let [a, b] = [0., 1.].map(|k| (i as f32 + k) / rings as f32);
                let wide = |t: f32| 0.15 * r * (1. - 0.88 * t);
                cone.push((wide(a), foot + (tip - foot) * a));
                cone.push((wide(b) + 0.004 * r, foot + (tip - foot) * b));
            }
            s.post(c[0], Vec2::ZERO, &cone, n);
            let pin = [
                (0.02 * r, tip),
                (0.03 * r, tip + 0.3 * (size.top - tip)),
                (0.012 * r, tip + 0.6 * (size.top - tip)),
                (0., size.top),
            ];
            s.post(GOLD, Vec2::ZERO, &pin, s.steps(10, 6, 4));
        }
        Crown::Broken => {
            let cone = [
                (0.15 * r, foot),
                (0.13 * r, size.top - 0.05 * r),
                (0.07 * r, size.top),
            ];
            s.post(c[0], Vec2::ZERO, &cone, s.steps(14, 9, 6));
        }
    }
}

/// A dagoba left to the jungle: a hill of bricks with trees all over it.
fn lost(s: &mut Site, r: f32, top: f32, seed: usize) {
    let line = [
        (1.16 * r, 0.),
        (1.08 * r, 0.1 * top),
        (0.95 * r, 0.32 * top),
        (0.74 * r, 0.62 * top),
        (0.42 * r, 0.86 * top),
        (0.17 * r, 0.92 * top),
        (0.12 * r, top),
        (0., top),
    ];
    s.mound(TURF, &line, 0.13 * r);
    let n = s.steps(150, 80, 34);
    for i in 0..n {
        // Trees set round the hill in a sunflower's spiral.
        let out = ((i as f32 + 0.5) / n as f32).sqrt() * 1.05 * r;
        let p = Vec2::from_angle(2.4 * (i + seed) as f32) * out;
        let lo = anatolia::on(&line, out);
        if out > 0.18 * r {
            s.tree(p, lo - 0.6, 5. + 4. * spread(i + seed));
        }
    }
    // Bare brick shows where the plaster and earth have slid away.
    for i in 0..s.steps(16, 10, 5) {
        let a = 2.4 * i as f32 + 0.7;
        let out = r * (0.5 + 0.5 * spread(3 * i));
        let p = Vec2::from_angle(a) * out;
        let lo = anatolia::on(&line, out);
        s.block(BRICK, [p.x, p.y, 5., 5.], lo - 3., lo + 0.7);
    }
}

/// The carved altar that looks out on each side of the dome.
fn altar(s: &mut Site, c: Colour, way: Vec2, r: f32, [lo, h]: [f32; 2]) {
    s.placed(way * 1.12 * r, way.to_angle(), |s| {
        s.block(c, [0., 0., 0.1 * r, 0.3 * r], lo, lo + 0.62 * h);
        s.taper(
            c,
            [0., 0., 0.1 * r, 0.24 * r],
            lo + 0.62 * h,
            lo + h,
            [0.05 * r, 0.1 * r],
        );
        if s.near() {
            for y in [0.18, 0.36, 0.54] {
                let at = [0., 0., 0.13 * r, 0.32 * r];
                s.block(c, at, lo + y * h, lo + (y + 0.05) * h);
            }
        }
        for side in [-1., 1.] {
            let q = [0.02 * r, side * 0.18 * r, 0.05 * r, 0.03 * r];
            s.block(GNEISS, q, lo, lo + 0.8 * h);
        }
    });
}

pub(super) fn ruwanweli(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(SAND, [0., 0., 200., 200.], 0., 0.62);
    if phase == "jungle" {
        s.placed(DOME, 0., |s| lost(s, 42., 47., 0));
        s.forest([0., 0., 190., 190.], s.steps(110, 70, 34), [7., 13.], |p| {
            (p.distance(DOME) > 52.).then_some(0.4)
        });
        return;
    }
    // The outer wall of the court, with a gate on each side.
    let gates = [[6., 2.4]; 4];
    s.room(LIME, [0., 0., 196., 196.], 1.2, [0., 2.4], gates);
    // The platform that a rank of elephants seems to carry.
    let at = [DOME.x, DOME.y - 1., 146., 146.];
    s.block(PAVING, at, 0.6, 2.9);
    elephants(s, at);
    for way in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
        let head = Vec2::new(at[0], at[1]) + way * 72.8;
        s.climb(
            PAVING,
            point(head + way * 6., 0.62),
            point(head, 2.9),
            7.,
            0.6,
        );
    }
    let new = phase == "now";
    let size = if new {
        Size {
            r: 41.,
            crown: 55.,
            top: 103.,
        }
    } else {
        Size {
            r: 41.,
            crown: 50.,
            top: 82.,
        }
    };
    let hurt = phase == "hurt";
    let c = if hurt { [PATCHED, BRICK] } else { [LIME, LIME] };
    s.placed(DOME, 0., |s| {
        let crown = if hurt { Crown::Broken } else { Crown::Whole };
        let size = if hurt {
            Size { top: 64., ..size }
        } else {
            size
        };
        dagoba(s, c, 2.9, size, crown);
        for way in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
            altar(s, c[0], way, 41., [2.9, 11.]);
        }
        for (x, z) in [(-58., -65.), (51., -72.), (55., 53.), (-53., 57.)] {
            // A little dagoba in each corner.
            let n = s.steps(16, 10, 6);
            let p = Vec2::new(x, z);
            let line = [
                (5.6, 2.9),
                (5.6, 4.4),
                (4.8, 4.4),
                (4.5, 7.4),
                (2.8, 9.4),
                (1., 9.9),
                (0.9, 11.),
                (0.1, 14.),
            ];
            s.post(c[0], p, &line, n);
        }
        if new {
            image_house(s, Vec2::new(53., 21.));
        }
    });
    for i in 0..s.steps(30, 22, 14) {
        let a = TAU * i as f32 / 30.;
        let p = Vec2::from_angle(a) * 88.;
        let p = p * (88. / p.abs().max_element());
        if p.abs().min_element() > 8. {
            palm(s, p, 0.6, 8. + 4. * spread(i));
        }
    }
}

/// Plaster that is falling off its brick.
const PATCHED: Colour = [206, 182, 158];

/// The elephants whose heads stand out all round the platform's wall.
fn elephants(s: &mut Site, [x, z, l, w]: [f32; 4]) {
    let each = s.steps(84, 42, 12);
    for (k, way) in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y]
        .into_iter()
        .enumerate()
    {
        let half = if k % 2 == 0 { l } else { w } * 0.5;
        s.placed(Vec2::new(x, z) + way * half, way.to_angle(), |s| {
            let gap = 144. / each as f32;
            for i in 0..each {
                let u = gap * (i as f32 + 0.5) - 72.;
                if u.abs() < 4.4 {
                    continue;
                }
                let wide = if s.0.lod == Lod::Full { 1. } else { 0.62 * gap };
                let part = s.0.m.part(LIME);
                part.cuboid(
                    Vec3::new(0.35, 1.75, u),
                    Vec3::new(0.7, 1.5, wide),
                    Quat::IDENTITY,
                );
                if s.full() {
                    let part = s.m.part(LIME);
                    part.cuboid(
                        Vec3::new(0.78, 1.2, u),
                        Vec3::new(0.3, 1.3, 0.26),
                        Quat::IDENTITY,
                    );
                    part.cuboid(
                        Vec3::new(0.3, 1.9, u),
                        Vec3::new(0.3, 0.8, 1.5),
                        Quat::IDENTITY,
                    );
                }
            }
        });
    }
}

fn image_house(s: &mut Site, p: Vec2) {
    let at = [p.x, p.y, 12., 20.];
    let door = [[2.4, 3.2], [0., 0.], [0., 0.], [0., 0.]];
    s.room(LIME, at, 0.7, [2.9, 7.6], door);
    s.hip_roof(TILE, [p.x, p.y, 14.6, 22.6], 7.5, 4.4);
    for z in [-6., -3., 0., 3., 6.] {
        s.standing(SAND, p + Vec2::new(4., z), Vec2::NEG_X, 2.9, 3.4);
    }
}

pub(super) fn jetavana(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(SAND, [0., 0., 200., 200.], 0., 0.62);
    let old = !matches!(phase, "new" | "again");
    if phase == "jungle" {
        lost(s, 49., 68., 5);
        s.forest([0., 0., 194., 194.], s.steps(110, 70, 34), [7., 13.], |p| {
            (p.length() > 60.).then_some(0.4)
        });
        return;
    }
    // The paved court, 176 m along each side.
    let edge = if old { PAVING } else { LIME };
    s.block(PAVING, [0., 0., 176., 176.], 0.6, 2.1);
    if !old {
        s.room(edge, [0., 0., 178., 178.], 0.9, [0., 3.2], [[9., 3.]; 4]);
    }
    for way in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
        let head = way * 87.8;
        s.climb(
            PAVING,
            point(head + way * 6., 0.62),
            point(head, 2.1),
            9.,
            0.6,
        );
        for side in [-1., 1.] {
            let q = way * 90. + way.perp() * side * 6.;
            s.block(GNEISS, [q.x, q.y, 1.6, 1.6], 0.6, 3.4);
        }
    }
    let (c, size, crown) = match phase {
        "new" => (
            [LIME, LIME],
            Size {
                r: 50.,
                crown: 68.,
                top: 122.,
            },
            Crown::Whole,
        ),
        "again" => (
            [LIME, LIME],
            Size {
                r: 48.,
                crown: 48.,
                top: 71.,
            },
            Crown::Broken,
        ),
        _ => (
            [BRICK, OLD],
            Size {
                r: 48.,
                crown: 48.,
                top: 71.,
            },
            Crown::Broken,
        ),
    };
    dagoba(s, c, 2.1, size, crown);
    for way in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
        altar(s, c[0], way, size.r, [2.1, 13.]);
    }
    // The doorposts of the image house, one stone each and 8 m high.
    let p = Vec2::new(-68., -4.);
    for side in [-1., 1.] {
        s.block(GNEISS, [p.x, p.y + 2.2 * side, 1., 0.8], 2.1, 10.1);
    }
    if old {
        s.room(
            OLD,
            [p.x + 0., p.y, 12., 13.],
            1.,
            [2.1, 3.7],
            [[4., 1.6]; 4],
        );
    } else {
        s.room(LIME, [p.x, p.y, 13., 15.], 1.4, [2.1, 11.6], [[3.6, 8.]; 4]);
        s.hip_roof(TILE, [p.x, p.y, 15., 17.], 11.5, 5.);
    }
    if phase == "cleared" {
        // Trees still root in the dome.
        for i in 0..s.steps(26, 18, 10) {
            let a = 2.4 * i as f32;
            let out = 46.5 - 12. * spread(i);
            let t = (out / 48.).powi(2);
            let y = 8.6 + 39.4 * (1. - t).powf(1. / 2.3);
            s.tree(Vec2::from_angle(a) * out, y - 1.2, 3. + 2. * spread(i + 4));
        }
    }
}

/// Brick with the weather of centuries on it.
const OLD: Colour = [134, 84, 64];

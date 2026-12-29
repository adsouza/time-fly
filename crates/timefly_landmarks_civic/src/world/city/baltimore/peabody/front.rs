//! The marble fronts: two storeys of round-headed and pedimented windows between quoins, under a
//! bracketed cornice and a balustrade, and the library's porch.
//!
//! Each front is drawn about its own middle, its wall at `z = 0`, looking out along `+z`.
use super::super::letters::Lettering;
use super::*;

/// The band between the storeys, the cornice, and the balustrade's rail.
const BELT: f32 = 8.3;
const CORNICE: f32 = 15.7;
const RAIL: f32 = 18.1;
/// The porch: how far it stands out, half its width, and the head of its columns.
const DEEP: f32 = 2.6;
const PORCH: f32 = 3.4;
const LINTEL: f32 = 6.3;

/// How wide a pavilion is, and how far it stands forward of the front.
const PAVILION: f32 = 8.;
const FORWARD: f32 = 0.5;

/// One bay of a front.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Bay {
    /// A window under a curved hood, and one under a pediment over it.
    Plain,
    /// A tall round-headed window, and a plain one over it.
    Tall,
    /// A doorway up its own steps, under a Venetian window.
    Door,
    /// Three lights below and a Venetian window over them.
    Triple,
    /// A Venetian window over the porch.
    Porch,
}

/// The fronts' bands, windows and balustrade along `x`, over walls that already stand.
pub(super) fn draw(s: &mut Site, ends: [f32; 2], bays: &[(f32, Bay)]) {
    bands(s, ends);
    for &(x, bay) in bays {
        if matches!(bay, Bay::Door | Bay::Triple) {
            s.set_down([x, FORWARD], 0., |s| {
                let half = PAVILION / 2.;
                s.block(STONE, [0., -FORWARD / 2., PAVILION, FORWARD], 0., EAVES);
                s.block(STONE, [0., 0., PAVILION - 1., 0.5], EAVES, RAIL + 0.35);
                bands(s, [-half, half]);
                windows(s, 0., bay);
            });
        } else {
            windows(s, x, bay);
        }
    }
}

/// The plinth, the belt, the cornice on its brackets and the balustrade, along `x`.
fn bands(s: &mut Site, [x0, x1]: [f32; 2]) {
    let (x, long) = ((x0 + x1) / 2., x1 - x0);
    for (out, lo, hi) in [
        (0.25, 0., FLOOR),
        (0.3, BELT, BELT + 0.4),
        (0.5, BELT + 0.4, BELT + 0.65),
        (0.2, 9.7, 9.95),
        (0.25, CORNICE - 0.2, CORNICE + 0.5),
        (1., CORNICE + 0.8, EAVES),
        (0.35, RAIL - 0.2, RAIL),
    ] {
        s.block(STONE, [x, out / 2. - 0.05, long, out + 0.1], lo, hi);
    }
    if !s.near() {
        return;
    }
    let n = s.steps((long / 0.6) as usize, (long / 1.5) as usize, 0);
    for i in 0..n {
        let u = x0 + long * (i as f32 + 0.5) / n as f32;
        let (lo, hi) = (v(u - 0.1, EAVES, 0.05), v(u + 0.1, RAIL - 0.2, 0.25));
        deco_box(&mut s.m, STONE, lo, hi);
    }
    let brackets = s.steps((long / 0.9) as usize, 0, 0);
    for i in 0..brackets {
        let u = x0 + long * (i as f32 + 0.5) / brackets as f32;
        let (lo, hi) = (
            v(u - 0.14, CORNICE + 0.3, 0.),
            v(u + 0.14, CORNICE + 0.8, 0.8),
        );
        deco_box(&mut s.m, SHADE, lo, hi);
    }
}

fn windows(s: &mut Site, x: f32, bay: Bay) {
    if !s.near() {
        return;
    }
    if !matches!(bay, Bay::Plain | Bay::Tall) {
        quoins(s, x - 3.45);
        quoins(s, x + 3.45);
    }
    lower(s, x, bay);
    upper(s, x, bay);
}

/// Blocks of stone, long and short by turns, up the edge of a bay.
fn quoins(s: &mut Site, x: f32) {
    let n = s.steps(8, 4, 0);
    for [lo, hi] in [[FLOOR, BELT], [9.95, CORNICE - 0.2]] {
        let step = (hi - lo) / n as f32;
        for i in 0..n {
            let y = lo + step * i as f32;
            let half = if i % 2 == 0 { 0.55 } else { 0.42 };
            let top = y + step - 0.08;
            deco_box(&mut s.m, STONE, v(x - half, y, 0.), v(x + half, top, 0.14));
        }
    }
}

/// A round-headed light on `p`: its middle, foot, half width and springing, its frame and glass.
pub(super) fn arched(
    m: &mut Model,
    p: &Panel,
    [x, foot, half, spring]: [f32; 4],
    [frame, pane]: [Colour; 2],
) {
    let ring = |half: f32, foot: f32| {
        let mut ring = vec![v2(x - half, foot), v2(x + half, foot)];
        ring.extend((0..=8).map(|i| v2(x, spring) + half * Vec2::from_angle(PI * i as f32 / 8.)));
        ring
    };
    p.paint(m, frame, 0.04, &ring(half + 0.25, foot - 0.15));
    let out = p.right.cross(p.up);
    let glass = ring(half, foot)
        .into_iter()
        .map(|q| p.point(q) + out * 0.06);
    let glass: Vec<Vec3> = glass.collect();
    face(m.glass_part(pane), &glass, out);
    // The sashes' bars.
    for (lo, hi) in [
        (v2(x - 0.03, foot), v2(x + 0.03, spring + half)),
        (v2(x - half, spring - 0.04), v2(x + half, spring + 0.04)),
        (
            v2(x - half, (foot + spring) / 2. - 0.04),
            v2(x + half, (foot + spring) / 2. + 0.04),
        ),
    ] {
        p.fill(m, FRAME, 0.08, lo, hi);
    }
}

/// A square-headed light: its middle, foot, half width and head.
fn square(m: &mut Model, p: &Panel, [x, foot, half, head]: [f32; 4]) {
    let ring = |g: f32| {
        [
            v2(x - half - g, foot - g),
            v2(x + half + g, foot - g),
            v2(x + half + g, head + g),
            v2(x - half - g, head + g),
        ]
    };
    p.paint(m, SHADE, 0.04, &ring(0.22));
    let glass = ring(0.).map(|q| p.point(q) + Vec3::Z * 0.06);
    face(m.glass_part(GLAZING), &glass, Vec3::Z);
    let mid = (foot + head) / 2.;
    p.fill(m, FRAME, 0.08, v2(x - 0.03, foot), v2(x + 0.03, head));
    p.fill(
        m,
        FRAME,
        0.08,
        v2(x - half, mid - 0.04),
        v2(x + half, mid + 0.04),
    );
}

/// `outline` cut in stone, standing `out` metres off the wall.
fn boss(m: &mut Model, outline: &[Vec2], out: f32) {
    let p = Panel::wall(Vec3::ZERO, Vec3::Z);
    p.paint(m, STONE, out, outline);
    let mid = outline.iter().sum::<Vec2>() / outline.len() as f32;
    for i in 0..outline.len() {
        let [a, b] = [outline[i], outline[(i + 1) % outline.len()]];
        let side = [a.extend(0.), b.extend(0.), b.extend(out), a.extend(out)];
        let away = (b - a).perp();
        let away = if away.dot(a - mid) < 0. { -away } else { away };
        face(m.part(STONE), &side, away.extend(0.));
    }
}

/// A hood on two brackets over a light `half` wide: curved, or a pediment.
fn hood(m: &mut Model, x: f32, y: f32, half: f32, curved: bool) {
    let w = half + 0.65;
    let mut ring = vec![v2(x - w, y), v2(x + w, y), v2(x + w, y + 0.22)];
    if curved {
        ring.extend((1..8).map(|i| {
            let t = 1. - i as f32 / 4.;
            v2(x + w * t, y + 0.22 + 0.55 * (1. - t * t))
        }));
    } else {
        ring.push(v2(x, y + 0.85));
    }
    ring.push(v2(x - w, y + 0.22));
    boss(m, &ring, 0.5);
    for s in [-1., 1.] {
        let u = x + s * (half + 0.38);
        deco_box(m, STONE, v(u - 0.13, y - 0.95, 0.), v(u + 0.13, y, 0.36));
    }
}

fn lower(s: &mut Site, x: f32, bay: Bay) {
    let p = Panel::wall(Vec3::ZERO, Vec3::Z);
    let m = &mut s.0.m;
    match bay {
        Bay::Plain => {
            arched(m, &p, [x, 2.6, 0.75, 5.4], [SHADE, GLAZING]);
            hood(m, x, 6.7, 0.75, true);
        }
        Bay::Tall => arched(m, &p, [x, 1.9, 0.95, 6.2], [SHADE, GLAZING]),
        Bay::Triple => {
            for (u, half) in [(-1.9, 0.45), (0., 0.85), (1.9, 0.45)] {
                arched(m, &p, [x + u, 2.6, half, 5.4], [SHADE, GLAZING]);
            }
            hood(m, x, 6.9, 2.6, true);
        }
        Bay::Door => {
            arched(m, &p, [x, FLOOR + 3.4, 1.25, 5.2], [SHADE, GLAZING]);
            p.fill(m, OAK, 0.09, v2(x - 1.25, FLOOR), v2(x + 1.25, FLOOR + 3.3));
            for u in [-2.2, 2.2] {
                let (lo, hi) = (v(x + u - 0.35, FLOOR, 0.), v(x + u + 0.35, 7.2, 0.3));
                solid_box(m, STONE, lo, hi);
            }
            solid_box(m, STONE, v(x - 2.9, 7.2, 0.), v(x + 2.9, 7.7, 0.55));
            steps(s, [x, 0., 3.6], 2.9);
            for u in [-2.2, 2.2] {
                s.block(STONE, [x + u, 1.5, 0.7, 2.8], 0., FLOOR + 0.2);
            }
        }
        Bay::Porch => {}
    }
}

fn upper(s: &mut Site, x: f32, bay: Bay) {
    let p = Panel::wall(Vec3::ZERO, Vec3::Z);
    let m = &mut s.0.m;
    match bay {
        Bay::Plain => {
            square(m, &p, [x, 10.2, 0.75, 13.]);
            hood(m, x, 13.7, 0.75, false);
        }
        Bay::Tall => {
            square(m, &p, [x, 10.2, 0.7, 13.]);
            deco_box(m, STONE, v(x - 1.1, 13.4, 0.), v(x + 1.1, 13.7, 0.3));
        }
        _ => {
            arched(m, &p, [x, 10.2, 0.75, 12.6], [SHADE, GLAZING]);
            for u in [-1.75, 1.75] {
                square(m, &p, [x + u, 10.2, 0.32, 12.9]);
                deco_box(
                    m,
                    STONE,
                    v(x + u - 0.75, 13.3, 0.),
                    v(x + u + 0.75, 13.6, 0.45),
                );
            }
            hood(m, x, 13.75, 0.75, true);
        }
    }
}

/// Marble steps up to the main floor, `deep` metres out from `z` and `w` wide about `x`.
fn steps(s: &mut Site, [x, z, w]: [f32; 3], deep: f32) {
    const RISERS: usize = 5;
    let tread = deep / RISERS as f32;
    for i in 0..RISERS {
        let at = z + deep - tread * (i as f32 + 0.5);
        let top = FLOOR * (i + 1) as f32 / RISERS as f32;
        s.block(MARBLE, [x, at, w, tread], 0., top);
    }
}

/// Coupled fluted columns up five steps, the institute's name over them, and a balcony on top.
pub(super) fn porch(s: &mut Site) {
    s.block(STONE, [0., DEEP / 2., 2. * PORCH, DEEP], 0., FLOOR);
    steps(s, [0., DEEP, 4.], 1.8);
    for side in [-1., 1.] {
        s.block(STONE, [side * 2.7, DEEP + 0.9, 1.4, 1.8], 0., FLOOR);
        for x in [2., 2.95] {
            let at = [side * x, DEEP - 0.5];
            s.block(STONE, [at[0], at[1], 0.8, 0.8], FLOOR, FLOOR + 0.35);
            let shaft = [(0.33, FLOOR + 0.35), (0.27, LINTEL - 0.3), (0.42, LINTEL)];
            s.roundel(STONE, at, &shaft);
            if s.near() {
                let foot = v(at[0] - 0.35, FLOOR, 0.);
                deco_box(&mut s.m, SHADE, foot, v(at[0] + 0.35, LINTEL, 0.15));
            }
        }
    }
    let lid = |s: &mut Site, g: f32, lo: f32, hi: f32| {
        let deep = DEEP + g;
        s.block(STONE, [0., deep / 2., 2. * (PORCH + g), deep], lo, hi);
    };
    lid(s, 0., LINTEL, 7.5);
    lid(s, 0.35, 7.5, 7.9);
    if !s.near() {
        return;
    }
    // The fanlight over the doors, with its keystone.
    let p = Panel::wall(Vec3::ZERO, Vec3::Z);
    arched(&mut s.0.m, &p, [0., 4.6, 1.3, 4.7], [SHADE, GLAZING]);
    for (a, b) in [
        (v2(-1.55, FLOOR), v2(-1.3, 4.5)),
        (v2(1.3, FLOOR), v2(1.55, 4.5)),
    ] {
        p.fill(&mut s.0.m, SHADE, 0.05, a, b);
    }
    let z = DEEP + 0.2;
    s.block(STONE, [0., z, 2. * PORCH + 0.4, 0.22], 8.75, 8.95);
    let n = s.steps(16, 8, 0);
    for i in 0..n {
        let x = 2. * PORCH * ((i as f32 + 0.5) / n as f32 - 0.5);
        let (lo, hi) = (v(x - 0.08, 7.9, z - 0.08), v(x + 0.08, 8.75, z + 0.08));
        deco_box(&mut s.m, STONE, lo, hi);
    }
    if s.full() {
        let name = Lettering {
            colour: FRAME,
            size: [0.24, 0.45],
            pitch: 0.37,
            stroke: 0.025,
        };
        name.spell(s, "PEABODY INSTITUTE", [0., 6.7, DEEP + 0.03], false);
    }
}

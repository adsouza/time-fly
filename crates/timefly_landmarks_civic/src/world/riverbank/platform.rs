//! The platform going up in the river in the 1970s, as a photograph of about 1973 shows it: the heads
//! of the caissons in rows, decks laid over some, open basins between sheet walls, stacks of
//! yellow forms, and a forest of crawler cranes.
use super::*;

const SLAB: Colour = [158, 146, 130];
const PILE: Colour = [96, 74, 62];
const FORM: Colour = [214, 190, 118];
const CAB: Colour = [218, 98, 44];
const BOOM: Colour = [58, 48, 46];
const DECK_M: f32 = 3.4;
/// The decks laid so far, `[x0, x1, z0, z1]`.
const DECKS: [[f32; 4]; 6] = [
    [-40., 105., -40., 84.],
    [105., 190., 5., 104.],
    [-120., -40., 20., 80.],
    [-306., -120., 58., 76.],
    [-300., -290., -100., 58.],
    [30., 100., -66., -40.],
];

pub(super) fn draw(s: &mut Site) {
    for [x0, x1, z0, z1] in DECKS {
        let at = [0.5 * (x0 + x1), 0.5 * (z0 + z1), x1 - x0, z1 - z0];
        s.block(SLAB, at, DECK_M - 1.3, DECK_M);
        if s.near() {
            kerb(s, [x0, x1, z0, z1]);
        }
    }
    piles(s);
    girders(s);
    forms(s);
    for (i, &(at, way, lean)) in CRANES.iter().enumerate() {
        crane(s, at, way, lean, i);
    }
    barges(s);
}

/// The timber edge of a deck.
fn kerb(s: &mut Site, [x0, x1, z0, z1]: [f32; 4]) {
    let ring = [[x0, z0], [x1, z0], [x1, z1], [x0, z1]].map(Vec2::from);
    for k in 0..4 {
        let line = [ring[k], ring[(k + 1) % 4]];
        s.strip(TIMBERS, line, [DECK_M, DECK_M + 0.5], 0.4);
    }
}

fn decked(p: Vec2) -> bool {
    DECKS
        .iter()
        .any(|&[x0, x1, z0, z1]| (x0..=x1).contains(&p.x) && (z0..=z1).contains(&p.y))
}

/// The caissons' heads, over the water where no deck lies yet and under the decks' edges.
fn piles(s: &mut Site) {
    let step = [9., 12., 24.][s.steps(0, 1, 2)];
    let rings: Vec<Vec<Vec2>> = vec![SOUTH.map(Vec2::from).into(), NORTH.map(Vec2::from).into()];
    let sides = s.steps(6, 5, 4);
    let [nx, nz] = [600. / step, 220. / step].map(|n: f32| n as usize);
    for i in 0..nx {
        for j in 0..nz {
            let p = Vec2::new(-305. + step * i as f32, -101. + step * j as f32);
            // The basin at the south end, and what was still to be driven at the north.
            let open = (-286.0..-190.).contains(&p.x) && (-60.0..50.).contains(&p.y);
            let later = p.x > 205. && (i + j) % 3 != 0;
            if open || later || decked(p) || !rings.iter().any(|r| within(r, p)) {
                continue;
            }
            let top = 1.6 + 1.6 * chance(3 * i + 7 * j);
            s.post(PILE, p, &[(0.55, BED_M), (0.55, top)], sides);
        }
    }
    for i in 0..s.steps(14, 7, 0) {
        let p = Vec2::new(-36. + 10. * i as f32, -39.);
        s.post(PILE, p, &[(0.55, BED_M), (0.55, DECK_M - 1.3)], sides);
    }
}

/// Steel laid over the caissons, ready for the next deck, and the basin's sheet walls.
fn girders(s: &mut Site) {
    for i in 0..s.steps(9, 9, 3) {
        let x = -116. + 9. * i as f32;
        s.beam(RUST, Vec3::new(x, 3.1, -60.), Vec3::new(x, 3.1, 20.), 0.35);
    }
    for z in [-56., -28., 0.] {
        s.beam(
            RUST,
            Vec3::new(-120., 3.6, z),
            Vec3::new(-40., 3.6, z),
            0.35,
        );
    }
    let basin = [[-288., -62.], [-188., -62.], [-188., 52.], [-288., 52.]].map(Vec2::from);
    for k in 0..4 {
        let line = [basin[k], basin[(k + 1) % 4]];
        s.strip(SLAB, line, [BED_M, 2.8], 1.6);
    }
}

/// Stacks of the forms the concrete is poured in, by the shore.
fn forms(s: &mut Site) {
    let n = s.steps(26, 13, 6);
    for i in 0..n {
        let x = -272. + 6.4 * (26 / n) as f32 * i as f32;
        let layers = 1 + i % 3;
        for k in 0..layers {
            let y = DECK_M + 2.2 * k as f32;
            let z = 64. + 5. * (i % 2) as f32;
            s.block(FORM, [x, z, 5., 3.6], y, y + 0.5);
            for side in [-1.7, 1.7] {
                s.block(FORM, [x, z + side, 5., 0.3], y + 0.5, y + 2.);
            }
        }
    }
    for i in 0..s.steps(12, 6, 0) {
        let [x, z] = [-20. + 17. * i as f32, 20. + 23. * chance(i)];
        s.block(
            [176, 126, 84],
            [x.min(180.), z, 6., 2.4],
            DECK_M,
            DECK_M + 1.6,
        );
    }
}

/// Where each crane stands, which way it faces (turns), and how far its boom leans out (m).
const CRANES: [([f32; 2], f32, f32); 11] = [
    ([-296., -70.], 0.05, 14.),
    ([-250., 67.], -0.3, 18.),
    ([-150., 67.], -0.18, 15.),
    ([-90., 40.], 0.55, 16.),
    ([-20., 60.], -0.4, 20.),
    ([-22., -20.], -0.3, 14.),
    ([30., 20.], 0.1, 18.),
    ([62., -52.], -0.2, 15.),
    ([85., 62.], 0.35, 16.),
    ([140., 40.], -0.1, 22.),
    ([172., 88.], 0.7, 14.),
];

/// A crawler crane: tracks, an orange house, and a latticed boom with its cables.
fn crane(s: &mut Site, at: [f32; 2], way: f32, lean: f32, i: usize) {
    let high = 32. + 8.4 * chance(i * 3);
    s.placed(at.into(), TAU * way, |s| {
        for z in [-1.9, 1.9] {
            s.block(BOOM, [0., z, 6.4, 1.1], DECK_M, DECK_M + 1.2);
        }
        let paint = if i % 3 == 2 { [66, 62, 62] } else { CAB };
        s.block(paint, [-1.6, 0., 6., 3.4], DECK_M + 1.2, DECK_M + 4.2);
        s.block(paint, [2.2, -1.1, 1.8, 1.2], DECK_M + 1.2, DECK_M + 3.8);
        let foot = Vec3::new(1.8, DECK_M + 1.6, 0.);
        let tip = Vec3::new(1.8 + lean, DECK_M + high, 0.);
        if s.near() {
            lattice(s, foot, tip);
        } else {
            s.beam(BOOM, foot, tip, 0.45);
        }
        let frame = Vec3::new(-3.6, DECK_M + 8., 0.);
        s.rod(BOOM, Vec3::new(-2., DECK_M + 4., 0.), frame, 0.12);
        s.rod(BOOM, frame, tip, 0.05);
        s.rod(BOOM, tip, Vec3::new(tip.x, DECK_M + 9., 0.), 0.05);
        s.block(BOOM, [tip.x, 0., 0.8, 0.8], DECK_M + 8., DECK_M + 9.);
    });
}

/// Four chords laced together, from `foot` to `tip`.
fn lattice(s: &mut Site, foot: Vec3, tip: Vec3) {
    let along = (tip - foot).normalize();
    let up = along.cross(Vec3::Z);
    let wide = |t: f32| 0.75 * (4. * t.min(1. - t)).clamp(0.2, 1.);
    let at = |t: f32, a: f32, b: f32| foot.lerp(tip, t) + wide(t) * (up * a + Vec3::Z * b);
    let n = s.steps(10, 5, 3);
    for i in 0..n {
        let [t, u] = [i, i + 1].map(|k| k as f32 / n as f32);
        for [a, b] in [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]] {
            s.rod(BOOM, at(t, a, b), at(u, a, b), 0.09);
        }
        for b in [-1., 1.] {
            s.rod(BOOM, at(t, -1., b), at(u, 1., b), 0.06);
        }
        s.rod(BOOM, at(t, 1., -1.), at(u, 1., 1.), 0.06);
        let mid = 0.5 * (at(t, 0., 0.) + at(u, 0., 0.));
        let size = (at(u, 0., 0.) - at(t, 0., 0.)).abs() + Vec3::splat(1.2);
        s.m.collide(mid, size);
    }
}

/// Two barges with piles and gravel, moored off the works.
fn barges(s: &mut Site) {
    for (x, load) in [(-60., PILE), (130., [170, 160, 142])] {
        s.block([92, 66, 58], [x, -120., 44., 12.], -1.4, 1.8);
        s.taper(load, [x, -120., 34., 8.], 1.8, 4., [24., 3.]);
    }
}

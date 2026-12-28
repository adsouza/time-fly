//! Luxor (1993): a pyramid of bronze-black glass behind a Sphinx larger than Giza's, with two
//! stepped towers of 1998 (<https://en.wikipedia.org/wiki/Luxor_Las_Vegas>).
use super::*;

/// Bronze-black glass, matt here: as a mirror of the sky it was navy blue.
const OBSIDIAN: Colour = [50, 45, 42];
const SEAM: Colour = [86, 76, 62];
const LIMESTONE: Colour = [206, 178, 128];
const BLUE_BAND: Colour = [44, 92, 150];
const HALF: f32 = 92.;
const APEX: f32 = 107.;
/// The pyramid's middle.
const AT: [f32; 2] = [-57., 47.];

fn pyramid(s: &mut Site) {
    let [x, z] = AT;
    s.taper(OBSIDIAN, [x, z, 2. * HALF, 2. * HALF], 0., APEX, [0.4, 0.4]);
    let apex = Vec3::new(x, APEX, z);
    for i in 0..4 {
        let corner = |k: usize| {
            let d = Vec2::from_angle(PI * (0.25 + 0.5 * k as f32)) * HALF * 2_f32.sqrt();
            Vec3::new(x + d.x, 0., z + d.y)
        };
        let [a, b] = [corner(i), corner(i + 1)];
        // The lights run up the four edges.
        s.rod(WHITE, a, apex, 0.7);
        if !s.near() {
            continue;
        }
        let rows = s.steps(14, 7, 0);
        for k in 1..rows {
            let t = k as f32 / rows as f32;
            s.rod(SEAM, a.lerp(apex, t), b.lerp(apex, t), 0.22);
            let foot = a.lerp(b, t);
            // Mullions lean with the edges.
            let [near, far] = [(1. - t).min(1.), t];
            s.rod(SEAM, foot, a.lerp(apex, far), 0.18);
            s.rod(SEAM, foot, b.lerp(apex, near), 0.18);
        }
    }
}

/// The Sphinx, looking east over the boulevard.
fn sphinx(s: &mut Site) {
    let z = AT[1];
    s.block(LIMESTONE, [58., z, 50., 17.], 0., 14.);
    s.taper(LIMESTONE, [58., z, 50., 17.], 14., 18., [44., 9.]);
    for side in [-1., 1.] {
        s.block(LIMESTONE, [92., z + side * 6., 30., 4.6], 0., 5.);
        s.block(LIMESTONE, [44., z + side * 9.6, 20., 5.], 0., 9.);
    }
    s.block(LIMESTONE, [79., z, 9., 13.], 0., 22.);
    // The head in its striped cloth.
    s.taper(GOLD, [77., z, 11., 17.], 17., 33., [7., 9.]);
    s.block(LIMESTONE, [81.4, z, 6., 7.4], 21., 32.);
    if s.near() {
        for i in 0..6 {
            let y = 18.6 + 2.2 * i as f32;
            let w = 17. - 8. * (y - 17.) / 16.;
            s.block(
                BLUE_BAND,
                [76.2, z, 10.4 - 0.2 * i as f32, w + 0.5],
                y,
                y + 0.9,
            );
        }
        for side in [-1., 1.] {
            s.block(DARK, [84.4, z + side * 1.9, 0.4, 1.5], 28., 28.9);
        }
        s.block(DARK, [84.4, z, 0.4, 2.6], 24.2, 24.7);
        s.block(LIMESTONE, [84.8, z, 1., 1.2], 25.4, 28.2);
        s.block(BLUE_BAND, [83.6, z, 1.2, 1.4], 17.6, 21.4);
    }
}

/// A stepped tower, tallest in the middle of its east front.
fn ziggurat(s: &mut Site, x: f32) {
    s.masonry(LIMESTONE, [x, -96., 20., 94.], 0., 80.);
    for (i, top) in [70., 60., 50., 40.].into_iter().enumerate() {
        for side in [-1., 1.] {
            let u = side * (14.6 + 9. * i as f32);
            s.masonry(LIMESTONE, [x + u, -100., 9., 20.], 0., top);
        }
    }
    if s.near() {
        for y in [40., 60., 78.6] {
            s.block(BLUE_BAND, [x, -96., 20.6, 94.6], y, y + 1.);
        }
    }
}

pub(super) fn build(s: &mut Site) {
    pyramid(s);
    sphinx(s);
    ziggurat(s, 11.);
    ziggurat(s, -127.);
    // The obelisk by the boulevard.
    let at = [166., AT[1], 7., 7.];
    s.block(LIMESTONE, [at[0], at[1], 12., 12.], 0., 3.);
    s.taper(LIMESTONE, at, 3., 39., [4.2, 4.2]);
    s.taper(GOLD, [at[0], at[1], 4.2, 4.2], 39., 43., [0.2, 0.2]);
}

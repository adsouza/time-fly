//! Edmonton: the company fort of 1830 under the hill, the domed Legislature that took its place, the
//! four glass pyramids over the river and the mall on the prairie's edge.
use super::*;

mod fort;
mod mall;

pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "fort" => fort::build(s),
        "legislature" => legislature(s),
        "muttart-conservatory" => pyramids(s),
        "west-edmonton-mall" => mall::build(s),
        _ => return None,
    }
    Some(())
}

/// The T of sandstone on its granite foot, the wings along the front and the assembly's range
/// behind it. `+z` is north, to the portico. The outline is OpenStreetMap's; the dome's 57 m is
/// the building's published height, the walls' an estimate.
fn legislature(s: &mut Site) {
    let granite = STONE;
    // The two wings, a storey lower between their end pavilions and the centre.
    for side in [-1., 1.] {
        s.masonry(SAND, [side * 24., 15.5, 26., 24.], 3., 20.);
        s.masonry(SAND, [side * 42.5, 15.5, 15., 28.], 3., 22.5);
        s.block(granite, [side * 30.5, 15.5, 41., 29.], 0., 3.);
        s.portico(SAND, [side * 42.5, 31., 11., 3.], 3., 21.);
    }
    s.block(granite, [0., -3.5, 28., 70.], 0., 3.);
    s.masonry(SAND, [0., 15.5, 26., 30.], 3., 23.);
    // The assembly chamber's range, to the south.
    s.masonry(SAND, [0., -17., 24., 38.], 3., 21.);
    s.masonry(SAND, [0., -33., 28., 9.], 3., 22.5);
    s.pitched(TILE, [0., -16., 14., 26.], 25.);
    // The entrance, up its stairs between six great columns.
    s.portico(SAND, [0., 33.5, 23., 9.], 0., 23.);
    // The drum stands on a square base, its colonnade under the terracotta dome and lantern.
    s.block(SAND, [0., 13., 22., 22.], 23., 28.);
    s.rotunda(SAND, [0., 13., 20., 20.], 28., 50.);
    if s.near() {
        let n = s.steps(16, 12, 8);
        for i in 0..n {
            let p = radial(i, n) * 10.2 + Vec2::new(0., 13.);
            s.block(PALE, [p.x, p.y, 0.8, 0.8], 28.4, 37.);
        }
    }
    s.oval(PALE, [0., 13., 4., 4.], 49.5, 53.5);
    s.vault(SAND, [0., 13., 4.2, 4.2], 53.5, 55.2);
    s.needle(METAL, [0., 13., 0.5, 0.5], 55., 57.);
}

/// Two pyramids of 660 m² and two of 410 m² round a sunken concrete court, with a small one to
/// light it. `+x` is north-east. The areas are published; the heights are estimates.
fn pyramids(s: &mut Site) {
    s.block(PALE, [-3., -2., 26., 78.], 0., 3.2);
    s.block(PALE, [14., 2., 50., 24.], 0., 3.2);
    s.block(PALE, [-7., -63., 14., 18.], 0., 3.);
    s.block(PALE, [-25., 58., 18., 22.], 0., 3.);
    for (x, z, side, top) in [
        (-24., -45., 25.7, 24.),
        (22., 34., 25.7, 24.),
        (14., -32., 20.2, 18.5),
        (-24., 30., 20.2, 18.5),
        (1., 3., 6.5, 8.5),
    ] {
        pyramid(s, [x, z], side, top);
    }
}

/// One pyramid of glass on a low concrete wall, its ribs and glazing bars outside.
fn pyramid(s: &mut Site, [x, z]: [f32; 2], side: f32, top: f32) {
    let foot = if side < 10. { 3.2 } else { 1.6 };
    s.block(PALE, [x, z, side + 0.8, side + 0.8], 0., foot);
    s.with_finish(Finish::Glass, |s| {
        s.taper(GLAZING, [x, z, side, side], foot, top, [0.2, 0.2]);
    });
    let apex = Vec3::new(x, top, z);
    let half = side * 0.5 + 0.05;
    let corner = |i: usize| {
        let [u, v] = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]][i % 4];
        Vec3::new(x + u * half, foot, z + v * half)
    };
    let bars = s.steps(6, 3, 0);
    for i in 0..4 {
        let (a, b) = (corner(i), corner(i + 1));
        s.beam(WHITE, a, apex, 0.22);
        for k in 1..=bars {
            let t = k as f32 / (bars + 1) as f32;
            s.rod(WHITE, a.lerp(apex, t), b.lerp(apex, t), 0.07);
            s.rod(WHITE, a.lerp(b, t), apex, 0.05);
        }
    }
}

//! Two town gates of Morocco: Bab Mansour, which a sultan built to be looked at, in Meknes, and
//! Tétouan's Bab el-Okla, with the white houses behind it.
//!
//! `+z` is outside.
use super::*;

const MARBLE: Colour = [214, 208, 196];
const OLIVE: Colour = [122, 134, 96];
const HONEY: Colour = [206, 164, 112];

/// A row of teeth with pointed heads along the top of a wall that runs along `x`.
fn teeth_row(s: &mut Site, c: Colour, [x, z, l]: [f32; 3], y: f32) {
    if !s.near() {
        s.block(c, [x, z, l, 0.5], y, y + 0.7);
        return;
    }
    let n = (l / 1.7) as usize;
    for i in 0..n {
        let u = x + l * ((i as f32 + 0.5) / n as f32 - 0.5);
        s.block(c, [u, z, 0.95, 0.6], y, y + 0.8);
        s.taper(c, [u, z, 0.95, 0.6], y + 0.8, y + 1.4, [0.1, 0.4]);
    }
}

/// Bab Mansour.
pub(super) fn meknes(s: &mut Site) {
    let now = s.phase == Some("now");
    let wall = if now { [190, 150, 106] } else { HONEY };
    let tile = if now { OLIVE } else { GLAZE };
    s.block(FLAGS, [0., 4., 66., 40.], 0., LOW);
    // The kasbah's wall, and the crooked passage behind the gate.
    for side in [-1., 1.] {
        let ends = [Vec2::new(side * 15., -4.), Vec2::new(side * 32., -4.)];
        rampart(s, OCHRE, ends, [0., 9.5], 2.6, 0.);
        teeth_row(s, OCHRE, [side * 23.5, -3.4, 17.], 9.5);
    }
    s.block(OCHRE, [0., -9., 26., 12.], 0., 10.5);
    // The middle, with one great arch.
    s.bay(
        wall,
        Vec2::new(0., 1.2),
        0.,
        [8., 10.4, 15.4],
        [6., 8.],
        false,
    );
    s.block(TIMBER, [0., -1.6, 8.2, 0.7], 0., 10.);
    s.block(wall, [0., -2.6, 14., 1.6], 0., 15.4);
    let front = 5.2;
    if s.near() {
        for (grow, c, d) in [(1.9, tile, 0.05), (0.9, GYPSUM, 0.09)] {
            frame(s, c, front + d, 8. + grow, 10.4 + 0.5 * grow, 8.);
        }
    }
    sebka(s, tile, Vec3::new(0., 11.6, front), Vec2::Y, [13., 2.4], 13);
    s.block(MARBLE, [0., front, 13.6, 0.3], 14.2, 15.);
    teeth_row(s, wall, [0., 4.6, 14.], 15.4);
    for side in [-1., 1.] {
        bastion(s, [wall, tile], side);
    }
    if now {
        s.block([120, 84, 56], [0., -1.1, 7.8, 0.3], LOW, 9.4);
    }
}

/// A flat band round an arch `wide` and `high`, between it and one a little smaller.
fn frame(s: &mut Site, c: Colour, z: f32, wide: f32, high: f32, inner: f32) {
    let n = s.steps(8, 5, 3);
    let (a, b) = (arch(wide, high, false, n), arch(inner, 10.4, false, n));
    let lay = |p: Vec2| Vec3::new(p.x, p.y, z);
    for i in 0..a.len() - 1 {
        let quad = [lay(a[i]), lay(a[i + 1]), lay(b[i + 1]), lay(b[i])];
        face(s.m.part(c), &quad, Vec3::Z);
    }
}

/// A square tower beside the arch, held up on four short columns with a porch between them, and a
/// tall marble column out in front.
fn bastion(s: &mut Site, [wall, tile]: [Colour; 2], side: f32) {
    let x = side * 11.2;
    s.placed(Vec2::new(x, 5.), 0., |s| {
        for (px, pz) in [(-3.4, 3.4), (3.4, 3.4), (-3.4, -3.4), (3.4, -3.4)] {
            s.post(
                MARBLE,
                Vec2::new(px, pz),
                &[(0.75, 0.), (0.7, 3.6), (1., 4.4)],
                s.steps(10, 7, 5),
            );
        }
        for z in [-3.4, 3.4] {
            s.bay(
                wall,
                Vec2::new(0., z),
                4.2,
                [5.2, 6.4, 7.4],
                [2.8, 1.4],
                false,
            );
        }
        for k in [-1., 1.] {
            s.block(wall, [k * 3.4, 0., 1.4, 6.8], 6., 7.4);
        }
        s.block(wall, [0., 0., 8.2, 8.2], 7.4, 14.4);
        for out in [Vec2::Y, Vec2::X * side] {
            let q = point(out * 4.1, 8.2);
            sebka(s, tile, q, out, [6.6, 4.6], 6);
            s.block(
                tile,
                [
                    out.x * 4.1,
                    out.y * 4.1,
                    0.3 + 7.8 * out.y.abs(),
                    0.3 + 7.8 * out.x.abs(),
                ],
                13.,
                13.7,
            );
        }
        teeth_row(s, wall, [0., 3.6, 8.2], 14.4);
    });
    // The marble columns came from Volubilis.
    let q = Vec2::new(side * 16.4, 7.6);
    s.post(
        MARBLE,
        q,
        &[(0.7, 0.), (0.5, 0.5), (0.46, 7.), (0.8, 7.8)],
        s.steps(10, 7, 5),
    );
    s.block(wall, [q.x - side * 0.3, 5.4, 2.2, 5.4], 7.8, 12.6);
    s.block(wall, [q.x - side * 0.3, 2.4, 2.2, 1.6], 0., 7.8);
}

/// Bab el-Okla.
pub(super) fn tetouan(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    let old = stage == "wall";
    let wall = if old { OCHRE } else { LIMEWASH };
    s.block(FLAGS, [0., 14., 70., 24.], 0., LOW);
    for side in [-1., 1.] {
        let ends = [Vec2::new(side * 6., 3.), Vec2::new(side * 34., 3.)];
        rampart(s, wall, ends, [0., 7.6], 1.6, 0.);
        teeth_row(s, wall, [side * 20., 3.4, 28.], 7.6);
    }
    // The gate, and the arch before it.
    let top = if old { 8.6 } else { 11. };
    s.bay(wall, Vec2::new(0., 3.), 0., [4., 5.8, top], [8., 6.], false);
    s.panel(NIGHT, Vec2::new(0., 0.9), Vec2::Y, [4., 5.6], 0.);
    s.block(wall, [0., -0.2, 12., 1.8], 0., top);
    teeth_row(s, wall, [0., 5.6, 12.], top);
    if !old {
        frame_small(s, 6.08);
        // The gun platform beside it, eight-sided.
        let ring: Vec<_> = (0..8)
            .map(|i| Vec2::new(23., 9.) + radial(i, 8).rotate(Vec2::from_angle(0.39)) * 9.)
            .collect();
        s.polygon(wall, &ring, 0., 8.4);
        for i in 0..8 {
            let (a, b) = (ring[i], ring[(i + 1) % 8]);
            for t in [0.2, 0.8] {
                let q = a.lerp(b, t);
                s.placed(q, (b - a).to_angle(), |s| {
                    s.block(wall, [0., 0., 2.4, 0.9], 8.4, 9.7)
                });
            }
        }
        for i in 0..3 {
            let way = Vec2::from_angle(0.5 + 0.55 * i as f32);
            let q = Vec2::new(23., 9.) + way * 7.4;
            s.beam(
                [52, 54, 56],
                point(q, 9.2),
                point(q + way * 2.2, 9.35),
                0.22,
            );
        }
    }
    let doors = if old { TIMBER } else { GLAZE };
    let mut seed = 0;
    for row in 0..3 {
        let mut x = -33.;
        while x < 31. {
            seed += 1;
            let l = 6. + 4. * spread(seed * 3);
            let z = -5.4 - 8.2 * row as f32;
            let h = if old { 4. } else { 5.6 } + 1.5 * row as f32 + 2.4 * spread(seed * 5);
            let clash = row == 1 && (x + 0.5 * l + 17.).abs() < 0.5 * l + 3.4;
            if !clash {
                let c = if old { GYPSUM } else { LIMEWASH };
                townhouse(s, [c, doors], [x + 0.5 * l, z, l - 0.1, 7.], [LOW, h], seed);
            }
            x += l;
        }
    }
    let tower = Minaret {
        at: Vec2::new(-17., -13.6),
        wide: 4.6,
        lo: 0.,
        hi: if old { 14. } else { 21. },
        wall: LIMEWASH,
        net: if old { GYPSUM } else { GLAZE },
        band: if old { HONEY } else { [178, 98, 62] },
    };
    tower.build(s);
    s.cupola(LIMEWASH, tower.at, tower.crown(), 1.1, 1.3);
}

/// The tiles round the gate's arch.
fn frame_small(s: &mut Site, z: f32) {
    for (x, l, lo, hi) in [
        (-3., 0.7, LOW, 7.2),
        (3., 0.7, LOW, 7.2),
        (0., 6.7, 7.2, 7.9),
    ] {
        s.block(GLAZE, [x, z, l, 0.14], lo, hi);
    }
    s.block(GLAZE, [0., z, 8.6, 0.24], 9.6, 10.);
}

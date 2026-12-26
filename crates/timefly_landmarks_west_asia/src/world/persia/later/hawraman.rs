//! Uramanat Takht in the Kurdish mountains: a village so steep that every family's yard is the
//! roof of the family below. The walls are stones laid without mortar.
//!
//! The mountain is behind, at `-z`; the river is far below in front.
use super::*;

const TIERS: usize = 11;
const RISE: f32 = 4.3;
const DEEP: f32 = 5.5;
const FRONT: f32 = 29.;
const DRY: [Colour; 3] = [[150, 136, 116], [168, 152, 128], [136, 124, 108]];
const ROOF: Colour = [178, 156, 124];
const PAINTED: [Colour; 3] = [[86, 132, 164], [214, 208, 192], [110, 78, 54]];

pub(super) fn village(s: &mut Site) {
    let tall = s.phase == Some("now");
    s.block(SCRUB, [0., 31., 108., 5.], 0., LOW);
    s.with_finish(Finish::Stone, |s| {
        for i in 0..TIERS {
            tier(s, i, tall);
        }
        lanes(s);
    });
    for i in 0..s.steps(20, 14, 7) {
        let x = -51. + 5.3 * i as f32;
        s.tree(
            Vec2::new(x, 31. + 1.2 * spread(i)),
            LOW,
            5. + 3. * spread(i * 3),
        );
    }
}

/// How far a row reaches to each side, and where it stands.
fn row(i: usize) -> ([f32; 2], f32, f32) {
    let t = i as f32;
    let ends = [
        -54. + 1.5 * t + 5. * spread(i * 3),
        54. - 2.3 * t - 5. * spread(i * 5),
    ];
    (ends, FRONT - DEEP * (t + 0.5), RISE * t)
}

fn tier(s: &mut Site, i: usize, tall: bool) {
    let ([x0, x1], z, foot) = row(i);
    // What it stands on: the hill, held up by the backs of the rooms in front.
    let mid = 0.5 * (x0 + x1);
    if foot > 0. {
        s.block(RUBBLE, [mid, z, x1 - x0, DEEP], 0., foot);
    }
    if !s.near() {
        s.block(DRY[i % 3], [mid, z, x1 - x0, DEEP], foot, foot + RISE);
        return;
    }
    let mut x = x0;
    let mut k = 0;
    while x < x1 - 5. {
        let seed = i * 37 + k * 5;
        let long = (6.5 + 6. * spread(seed)).min(x1 - x);
        // Now and then a gap, for a lane or a walnut tree.
        let gap = spread(seed + 1) > 0.86 && i > 0;
        if gap {
            s.block(ROOF, [x + 0.5 * long, z, long, DEEP], foot, foot + 0.3);
            s.tree(Vec2::new(x + 0.5 * long, z), foot + 0.3, 5.);
        } else {
            home(s, [x + 0.5 * long, z, long - 0.1, DEEP], foot, seed, tall);
        }
        x += long;
        k += 1;
    }
}

/// One home: walls of loose stone, a flat roof of earth on poplar poles, and painted windows.
fn home(s: &mut Site, [x, z, l, w]: [f32; 4], foot: f32, seed: usize, tall: bool) {
    let lift = 0.5 * (spread(seed * 3) - 0.6);
    let top = foot + RISE + lift;
    s.block(DRY[seed % 3], [x, z, l, w], foot, top - 0.3);
    s.block(ROOF, [x, z + 0.15, l, w + 0.3], top - 0.3, top);
    let front = z + 0.5 * w;
    let upper = tall && spread(seed * 11) > 0.72;
    if upper {
        s.block(
            DRY[(seed + 1) % 3],
            [x, z - 0.8, 0.8 * l, w - 1.6],
            top,
            top + 2.8,
        );
        s.block(
            ROOF,
            [x, z - 0.8, 0.8 * l + 0.4, w - 1.2],
            top + 2.8,
            top + 3.1,
        );
        let at = Vec2::new(x, z - 0.8 + 0.5 * (w - 1.6));
        for u in [-0.2, 0.2] {
            s.panel(NIGHT, at + Vec2::X * u * l, Vec2::Y, [0.9, 1.5], top + 0.8);
        }
    }
    let n = (l / 3.) as usize;
    let paint = PAINTED[if tall { seed % 3 } else { 2 }];
    for j in 0..n {
        let u = x + l * ((j as f32 + 0.5) / n as f32 - 0.5);
        let door = j == seed % n;
        let size = if door {
            [1., 0.1, 2.1]
        } else {
            [1.1, 1.1, 2.5]
        };
        let quad = |grow: f32, out: f32| {
            let h = 0.5 * size[0] + grow;
            let at = |u: f32, y: f32| Vec3::new(u, foot + y, front + out);
            [
                at(u - h, size[1] - grow),
                at(u + h, size[1] - grow),
                at(u + h, size[2] + grow),
                at(u - h, size[2] + grow),
            ]
        };
        if s.full() {
            face(s.m.part(paint), &quad(0.14, 0.04), Vec3::Z);
        }
        let c = if door { TIMBER } else { NIGHT };
        face(s.m.part(c), &quad(0., 0.08), Vec3::Z);
    }
    if s.full() {
        // The ends of the poles under the roof.
        for j in 0..(l / 1.3) as usize {
            let u = x - 0.5 * l + 0.6 + 1.3 * j as f32;
            s.block(TIMBER, [u, front + 0.3, 0.14, 0.5], top - 0.46, top - 0.3);
        }
    }
}

/// Steps that zigzag up between the rows.
fn lanes(s: &mut Site) {
    if !s.near() {
        return;
    }
    for i in 1..TIERS - 1 {
        let (_, z, foot) = row(i);
        let x = if i % 2 == 0 { -8. } else { 14. } + 6. * spread(i * 7);
        let n = s.steps(8, 5, 3);
        for k in 0..n {
            let t = (k as f32 + 1.) / n as f32;
            let at = [x + 5. * t, z + 0.5 * DEEP + 0.7, 5. / n as f32, 1.4];
            s.block(FLAGS, at, foot - 0.2, foot + RISE * t);
        }
    }
}

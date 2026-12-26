//! Bisotun: Darius on a cliff above the road to Babylon, with the rebels he beat roped before him
//! and the story cut round them in three languages.
use super::*;
use crate::sculpt::{melt, surface};

const CLIFF: Colour = [168, 148, 122];
const SCAR: Colour = [142, 124, 104];
const HOLLOW: Colour = [112, 98, 84];
const SMOOTH: Colour = [196, 178, 150];
const CARVED: Colour = [214, 198, 170];
const LINES: Colour = [160, 142, 116];

const HALF: Vec2 = Vec2::new(105., 62.);
const HIGH: f32 = 126.;
/// The polished panel: its foot, its height and width, and where its face stands.
const FOOT: f32 = 94.;
const PANEL: [f32; 2] = [25., 15.];
const FACE: f32 = 12.;

/// The distance to the crag at `p`, below 0 inside. It faces `+z`.
fn crag(p: Vec3) -> f32 {
    // A steep front leaning back a little, and a back that falls away in spurs.
    let ragged = 1.8 * (p.x * 0.13 + 0.5 * (p.y * 0.07).sin()).sin()
        + 1.1 * (p.x * 0.31 + p.y * 0.11).sin()
        + 0.7 * (p.y * 0.42 + 0.9 * (p.x * 0.09).sin()).sin();
    let foot = 26. * (1. - p.y / 34.).max(0.).powi(2);
    let front = p.z - (FACE + 5. + foot + ragged) + 0.06 * (p.y - FOOT);
    let ridge = HIGH
        - 0.012 * (p.x - 6.) * (p.x - 6.)
        - 7. * ((p.x * 0.09).sin() * (p.x * 0.041 + 1.).cos()).abs()
        - 0.4 * (6. - p.z).max(0.) * (1. + 0.25 * (p.x * 0.12).sin());
    let top = (p.y - ridge) * 0.62;
    let mut d = -melt(-front, -top, 5.);
    // Scree at the foot.
    d = melt(d, p.y - 5. + 0.22 * (p.z - 30.).max(0.), 8.);
    let round = (p.xz() / (HALF - 3.)).length() - 1.;
    -melt(-d, -round * 50., 4.)
}

/// The crag, with the ledge and the panel cut into it.
fn cut(p: Vec3) -> f32 {
    let inside = Vec3::new(
        p.x.abs() - 0.5 * PANEL[0] - 1.,
        (p.y - FOOT - 0.5 * PANEL[1]).abs() - 0.5 * PANEL[1] - 1.4,
        FACE - p.z,
    );
    crag(p).max(-inside.max_element())
}

pub(super) fn cliff(s: &mut Site) {
    let cell = match s.lod {
        Lod::Full => 3.4,
        Lod::Mid => 5.,
        Lod::Far => 9.,
    };
    let (lo, hi) = (
        Vec3::new(-HALF.x, -2., -HALF.y),
        Vec3::new(HALF.x, HIGH + 4., HALF.y),
    );
    let skin = surface(cut, lo, hi, cell);
    for (tone, c) in skin
        .by_openness(cut, 7.)
        .into_iter()
        .zip([HOLLOW, SCAR, CLIFF])
    {
        let part = s.m.smooth_part(c);
        for t in tone {
            part.add(&t, &[[0, 1, 2]]);
        }
    }
    s.heap(HALF - 2., 6., |p| {
        let mut y = HIGH;
        while y > 0.3 && cut(point(p, y)) > 0. {
            y -= 1.5;
        }
        y
    });
    s.with_finish(Finish::Stone, carving);
}

/// A standing figure `h` high seen from the side, facing `way` along `x`.
fn person(h: f32, way: f32, bow: bool) -> Vec<Vec2> {
    let mut line = vec![
        (-0.13, 0.),
        (0.17, 0.),
        (0.15, 0.06),
        (0.12, 0.3),
        (0.13, 0.52),
        (0.12, 0.62),
    ];
    if bow {
        line.extend([(0.36, 0.72), (0.34, 0.79)]);
    }
    line.extend([
        (0.12, 0.8),
        (0.05, 0.83),
        (0.1, 0.85),
        (0.08, 1.),
        (-0.06, 1.),
        (-0.09, 0.86),
        (-0.05, 0.82),
        (-0.14, 0.78),
        (-0.13, 0.5),
    ]);
    line.into_iter()
        .map(|(x, y)| Vec2::new(x * way, y) * h)
        .collect()
}

fn carving(s: &mut Site) {
    let [w, h] = PANEL;
    let face = FACE + 0.35;
    s.block(SMOOTH, [0., FACE - 1., w, 2.7], FOOT, FOOT + h);
    s.block(SCAR, [0., FACE + 1., w + 1.5, 4.], FOOT - 1.4, FOOT);
    // Columns of writing below and beside the figures: Old Persian, Elamite and Babylonian.
    let mut write = |x: f32, wide: f32, lo: f32, hi: f32| {
        let n = if s.near() {
            ((hi - lo) / s.steps(28, 90, 1) as f32 * 100.) as usize
        } else {
            1
        };
        for i in 0..n {
            let y = lo + (hi - lo) * (i as f32 + 0.3) / n as f32;
            let thick = 0.5 * (hi - lo) / n as f32;
            s.block(LINES, [x, face + 0.02, wide, 0.08], y, y + thick);
        }
    };
    for k in 0..5 {
        write(-7.6 + 3.6 * k as f32, 3.2, FOOT + 1., FOOT + 6.4);
    }
    write(-11., 2.6, FOOT + 6.8, FOOT + 13.);
    write(10.6, 3., FOOT + 6.8, FOOT + 13.);
    // The scene, 5.5 m wide by 3 m: the king is life size and everyone else is less.
    let y = FOOT + 8.2;
    s.block(CARVED, [0.6, face + 0.03, 11.4, 0.1], y - 0.25, y - 0.05);
    let mut stand = |x: f32, h: f32, way: f32, bow: bool| {
        let line = person(h, way, bow);
        s.relief(CARVED, Vec3::new(x, y, face), Vec2::Y, &line, 0.16);
    };
    // Two men with a spear and a bow behind the king, who faces the nine bound rebels.
    stand(-4.6, 2.9, 1., false);
    stand(-3.4, 2.9, 1., true);
    stand(-1.9, 3.5, 1., true);
    for i in 0..9 {
        let tall = if i == 8 { 2.5 } else { 2.2 };
        stand(0.1 + 0.72 * i as f32, tall, -1., false);
    }
    // The false king under his foot, and the winged ring over the prisoners.
    s.block(CARVED, [-1.2, face + 0.08, 2., 0.16], y, y + 0.4);
    let wing = [
        (-1.9, 0.5),
        (-1.7, 0.16),
        (-0.4, 0.),
        (0.4, 0.),
        (1.7, 0.16),
        (1.9, 0.5),
        (0.4, 0.62),
        (0.22, 1.3),
        (-0.22, 1.3),
        (-0.4, 0.62),
    ]
    .map(Vec2::from);
    s.relief(CARVED, Vec3::new(1.4, y + 2.8, face), Vec2::Y, &wing, 0.14);
    if s.phase == Some("worn") {
        // Water has streaked the writing.
        for (x, long) in [(-8.4, 5.6), (-1.9, 4.4), (5.2, 7.), (11.3, 9.)] {
            s.block(SCAR, [x, face + 0.05, 0.9, 0.1], FOOT + 0.6, FOOT + long);
        }
    }
}

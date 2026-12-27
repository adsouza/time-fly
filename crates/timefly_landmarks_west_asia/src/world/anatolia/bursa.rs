//! The Great Mosque of Bursa, a forest of twelve piers under twenty domes. Sultan Bayezid is said to
//! have promised twenty mosques if he won a battle, and then to have built one with twenty domes.
//!
//! `+z` is the north front, `+x` west.
use super::*;
use crate::world::masonry::arabia::pane;
use crate::world::masonry::maghreb::WAYS;
use crate::world::masonry::rumelia::{BEAM, LEAD, pencil};

const HONEY: Colour = [206, 184, 142];
const HONEY_DARK: Colour = [176, 154, 116];
const MARBLE: Colour = [226, 220, 206];
const L: f32 = 66.;
const W: f32 = 52.;
const TOP: f32 = 12.6;

pub(super) fn mosque(s: &mut Site) {
    let quake = s.phase == Some("quake");
    s.block(FLAGS, [0., 0., 78., 66.], 0., LOW);
    s.with_finish(Finish::Stone, |s| {
        s.block(HONEY, [0., 0., L, W], 0., TOP);
        s.block(HONEY_DARK, [0., 0., L + 0.5, W + 0.5], TOP - 0.5, TOP);
        walls(s);
        portal(s);
    });
    domes(s, quake);
    // One minaret grows out of the mosque's own corner. The other stands a step away from it.
    pencil(
        s,
        HONEY,
        Vec2::new(0.5 * L - 1., 0.5 * W - 1.),
        [2.1, 42.],
        !quake,
    );
    pencil(
        s,
        HONEY,
        Vec2::new(-0.5 * L - 3.2, 0.5 * W - 1.),
        [2., 40.],
        !quake,
    );
}

/// Tall blind arches, each with two rows of windows, a bay to every dome.
fn walls(s: &mut Site) {
    if !s.near() {
        return;
    }
    for (i, out) in WAYS.into_iter().enumerate() {
        let (long, deep, n) = if i % 2 == 0 { (W, L, 4) } else { (L, W, 5) };
        s.placed(out * 0.5 * deep, facing(out), |s| {
            for k in 0..n {
                if i == 1 && k == 2 {
                    continue;
                }
                let u = long * ((k as f32 + 0.5) / n as f32 - 0.5);
                s.panel(HONEY_DARK, Vec2::new(u, 0.), Vec2::Y, [10., 10.8], LOW);
                for x in [-2.2, 2.2] {
                    pane(s, NIGHT, Vec3::new(u + x, 1.8, 0.06), Vec2::Y, [1.7, 2.5]);
                    s.panel(NIGHT, Vec2::new(u + x, 0.06), Vec2::Y, [1.4, 2.2], 6.);
                }
            }
        });
    }
}

/// The marble porch in the north, taller than the wall.
fn portal(s: &mut Site) {
    let z = 0.5 * W + 0.8;
    s.bay(MARBLE, Vec2::new(0., z), 0., [5., 9.4, 15.], [5., 3.], true);
    s.panel(BEAM, Vec2::new(0., 0.5 * W), Vec2::Y, [3.2, 5.4], LOW);
    s.block(HONEY_DARK, [0., z, 10.4, 3.3], 15., 15.6);
    for side in [-1., 1.] {
        let x = side * (0.5 * L);
        s.block(MARBLE, [x + side * 0.5, 0., 1.6, 7.], 0., 11.4);
        s.panel(
            BEAM,
            Vec2::new(x + side * 1.3, 0.),
            Vec2::X * side,
            [3., 5.4],
            LOW,
        );
    }
}

/// Twenty domes, five in a row. The middle row stands higher, and the one over the fountain is glass.
fn domes(s: &mut Site, quake: bool) {
    let step = Vec2::new(L / 5., W / 4.);
    for i in 0..5 {
        for k in 0..4 {
            let p = Vec2::new(i as f32 - 2., k as f32 - 1.5) * step;
            let base = TOP + if i == 2 { 1.8 } else { 0. };
            if quake && !(k == 0 && (i == 2 || i == 1)) {
                // Only the domes by the niche held.
                let part = [p.x, p.y, 9.6, 9.6];
                s.block(NIGHT, part, TOP - 0.2, TOP + 0.08);
                s.block(
                    RUBBLE,
                    [p.x + 3., p.y - 2.6, 3.4, 2.],
                    TOP,
                    TOP + 0.5 + spread(i * 5 + k),
                );
                continue;
            }
            let fountain = i == 2 && k == 2;
            let roof = if fountain { [168, 200, 208] } else { LEAD };
            let n = s.steps(16, 10, 6);
            s.post(
                HONEY,
                p,
                &[(5.7, TOP - 0.1), (5.7, base + 2.4)],
                s.steps(8, 8, 6),
            );
            let y = base + 2.4;
            s.post(
                roof,
                p,
                &[
                    (5.9, y - 0.1),
                    (5.2, y + 2.),
                    (3.4, y + 3.7),
                    (1.4, y + 4.6),
                    (0., y + 4.8),
                ],
                n,
            );
            for j in 0..s.steps(8, 0, 0) {
                let way = radial(j, 8);
                pane(s, NIGHT, point(p + way * 5.5, base + 0.6), way, [0.9, 1.3]);
            }
            if s.full() {
                s.beam([206, 172, 84], point(p, y + 4.7), point(p, y + 5.8), 0.08);
            }
        }
    }
}

//! Mireuksa, a king's temple with three pagodas where others had one: the west one, of stone cut
//! like wood, stood half broken for centuries. `+x` runs from the west pagoda to the east one, and
//! `+z` is the way in, from the south.
use super::*;

const PALE: Colour = [204, 196, 178];
const OLD: Colour = [168, 162, 146];
const CONCRETE: Colour = [146, 146, 142];
/// From the middle pagoda to the stone ones.
const APART: f32 = 57.;

pub(super) fn temple(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(TURFED, [0., 0., 164., 124.], 0., LOW);
    let new = phase == "temple";
    let (west, east) = (Vec2::new(-APART, 16.), Vec2::new(APART, 16.));
    for (p, l) in [(west, 1.), (Vec2::new(0., 16.), 1.7), (east, 1.)] {
        s.block(SAND, [p.x, p.y - 12., 38. + 4. * l, 76.], 0., LOW + 0.1);
        // The golden hall behind each pagoda.
        s.block(GRANITE, [p.x, -28., 18. * l, 14. * l], 0., LOW + 1.2);
        if new {
            s.hall(
                PAINTED,
                [p.x, -28., 13. * l, 9. * l],
                LOW + 1.2,
                5,
                [4.4 + l, 4. + l],
            );
        } else {
            for a in 0..5 {
                for b in 0..3 {
                    let u = Vec2::new(3. * a as f32 - 6., 3. * b as f32 - 3.) * l;
                    s.block(OLD, [p.x + u.x, u.y - 28., 0.9, 0.9], LOW + 1.1, LOW + 1.6);
                }
            }
        }
        s.block(GRANITE, [p.x, p.y, 12.6 * l, 12.6 * l], 0., LOW + 0.7);
    }
    if new {
        stone_pagoda(s, west, 9, PALE);
        stone_pagoda(s, east, 9, PALE);
        timber_pagoda(s, Vec2::new(0., 16.));
        for x in [-1.5 * APART, -0.5 * APART, 0.5 * APART, 1.5 * APART] {
            let x = x.clamp(-78., 78.);
            s.placed(Vec2::new(x, 4.), 0.5 * PI, |s| {
                s.gallery(PAINTED, [0., 0., 82., 6.], LOW + 0.2, 3.6);
            });
        }
        s.gallery(PAINTED, [0., 48., 160., 6.], LOW + 0.2, 3.6);
    } else {
        broken_pagoda(s, west, phase);
        if phase == "now" {
            stone_pagoda(s, east, 9, PALE);
        } else {
            for i in 0..9 {
                let p = east + Vec2::new(spread(i * 5) - 0.5, spread(i * 7 + 1) - 0.5) * 12.;
                s.block(OLD, [p.x, p.y, 1.6, 1.1], LOW, LOW + 0.9 + 0.7 * spread(i));
            }
        }
        // Two stone posts that held the temple's banners.
        for x in [-46., 46.] {
            for u in [-0.6, 0.6] {
                s.block(OLD, [x + u, 54., 0.6, 0.9], 0., LOW + 4.);
            }
        }
    }
}

/// How big storey `i` is, and how high.
fn storey(i: usize) -> [f32; 2] {
    [
        8.8 - 0.62 * i as f32,
        if i == 0 { 3.8 } else { 2.35 - 0.05 * i as f32 },
    ]
}

/// One storey of stone slabs put together like a wooden house: posts, walls, brackets, and a wide
/// thin roof whose corners just lift.
fn stone_storey(s: &mut Site, p: Vec2, i: usize, y: f32, c: Colour) -> f32 {
    let [w, h] = storey(i);
    let wall = 0.62 * h;
    s.block(c, [p.x, p.y, w - 0.5, w - 0.5], y - 0.1, y + wall);
    for side in 0..4 {
        let way = radial(side, 4);
        for u in [-1.5, -0.5, 0.5, 1.5] {
            let q = p + way * (0.5 * w - 0.2) + way.perp() * u * w * 0.31;
            s.block(c, [q.x, q.y, 0.5, 0.5], y - 0.1, y + wall);
        }
        if i == 0 {
            let door = [[-0.65, 0.], [0.65, 0.], [0.65, 2.], [-0.65, 2.]].map(Vec2::from);
            s.relief(
                SHADE,
                point(p + way * (0.5 * w - 0.25), y),
                way,
                &door,
                0.06,
            );
        }
    }
    let y = y + wall;
    s.taper(
        c,
        [p.x, p.y, w, w],
        y - 0.05,
        y + 0.16 * h,
        [w + 0.9, w + 0.9],
    );
    let y = y + 0.15 * h;
    s.block(c, [p.x, p.y, w + 2.3, w + 2.3], y, y + 0.26);
    s.taper(
        c,
        [p.x, p.y, w + 2.3, w + 2.3],
        y + 0.25,
        y + 0.23 * h + 0.1,
        [w - 0.4, w - 0.4],
    );
    y + 0.23 * h
}

fn stone_pagoda(s: &mut Site, p: Vec2, floors: usize, c: Colour) {
    let mut y = LOW + 1.3;
    s.block(c, [p.x, p.y, 11., 11.], 0., y);
    for i in 0..floors {
        y = stone_storey(s, p, i, y, c);
    }
    s.block(c, [p.x, p.y, 1.6, 1.6], y - 0.1, y + 0.8);
    let line = [
        (0.5, y + 0.7),
        (0.9, y + 1.4),
        (0.3, y + 2.2),
        (0.6, y + 2.8),
        (0., y + 4.2),
    ];
    s.post([112, 120, 112], p, &line, s.steps(9, 7, 5));
}

/// Six storeys of the west pagoda, of which its south-west is gone.
fn broken_pagoda(s: &mut Site, p: Vec2, phase: &str) {
    let c = if phase == "now" { PALE } else { OLD };
    s.block(c, [p.x, p.y, 11., 11.], 0., LOW + 1.3);
    let mut y = LOW + 1.3;
    for i in 0..6 {
        let [w, h] = storey(i);
        if i < 2 {
            y = stone_storey(s, p, i, y, c);
            continue;
        }
        // Higher up, only the north-east side has kept its roofs.
        let shift = 0.12 * w;
        let q = p + Vec2::new(shift, -shift);
        let core = w * 0.72;
        s.block(c, [q.x, q.y, core, core], y - 0.1, y + 0.76 * h);
        s.block(
            c,
            [q.x + 0.5, q.y - 0.5, core + 1.6, core + 1.6],
            y + 0.76 * h,
            y + h,
        );
        y += h * 0.98;
    }
    if phase == "propped" {
        // In 1915 somebody poured concrete over the broken side.
        let lean = [
            [-4.6, 0.],
            [4.6, 0.],
            [3.4, 6.],
            [2., 11.4],
            [-2.8, 11.4],
            [-3.6, 6.],
        ];
        for (out, at) in [
            (Vec2::Y, p + Vec2::Y * 3.2),
            (Vec2::NEG_X, p - Vec2::X * 3.2),
        ] {
            s.relief(
                CONCRETE,
                point(at, LOW + 1.3),
                out,
                &lean.map(Vec2::from),
                1.7,
            );
        }
        s.m.collide(point(p + Vec2::Y * 4., LOW + 6.), Vec3::new(8., 10., 1.6));
        s.m.collide(point(p - Vec2::X * 4., LOW + 6.), Vec3::new(1.6, 10., 8.));
    } else if phase == "fallen" {
        for i in 0..10 {
            let q = p + Vec2::new(-5. - 5. * spread(i * 3), 1. + 7. * spread(i * 5 + 1));
            s.block(OLD, [q.x, q.y, 1.8, 1.2], LOW, LOW + 0.8 + 0.9 * spread(i));
        }
    }
}

/// The wooden pagoda in the middle, of nine storeys, of which only the base was found.
fn timber_pagoda(s: &mut Site, p: Vec2) {
    s.block(GRANITE, [p.x, p.y, 21., 21.], 0., LOW + 1.6);
    let mut y = LOW + 1.6;
    for i in 0..9 {
        let w = 15.4 - 1.15 * i as f32;
        let h = 4.6 - 0.12 * i as f32;
        s.block(
            PAINTED.wall,
            [p.x, p.y, w - 1., w - 1.],
            y - 0.2,
            y + 0.66 * h,
        );
        for side in 0..4 {
            let way = radial(side, 4);
            for u in [-1.5, -0.5, 0.5, 1.5] {
                let q = p + way * 0.5 * (w - 0.6) + way.perp() * u * w * 0.3;
                s.block(PAINTED.post, [q.x, q.y, 0.5, 0.5], y - 0.1, y + 0.66 * h);
            }
        }
        s.block(
            PAINTED.post,
            [p.x, p.y, w + 1., w + 1.],
            y + 0.6 * h,
            y + 0.72 * h,
        );
        let half = Vec2::splat(0.5 * w + 2.);
        let rise = if i == 8 { 3.4 } else { 0.44 * h };
        s.swept_roof(TILE, p, half, 0.4, [y + 0.72 * h, rise]);
        y += h;
    }
    let line = [
        (0.5, y + 1.4),
        (0.9, y + 3.),
        (0.4, y + 5.),
        (0.7, y + 6.),
        (0., y + 8.),
    ];
    s.post([206, 164, 72], p, &line, s.steps(9, 7, 5));
}

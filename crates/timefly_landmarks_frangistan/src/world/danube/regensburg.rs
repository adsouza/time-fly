//! The Stone Bridge of Regensburg, the only one over the Danube here for eight hundred years. `+x` runs
//! across to the north bank, `+z` looks down the river. The model's zero is the water.
use super::*;

const STONE: Colour = [190, 180, 156];
const WET: Colour = [146, 138, 120];
const HALF: f32 = 154.;
const WIDE: f32 = 3.9;
const ARCHES: usize = 15;

fn deck(x: f32) -> f32 {
    6.2 + 3.6 * (1. - ((x + 8.) / (HALF + 8.)).powi(2)).max(0.)
}

pub(super) fn bridge(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    // The arch that was blown up in 1633, and the two piers of 1945.
    let gap = |i: usize| match phase {
        "drawbridge" => i == 2,
        "blown" => matches!(i, 0..=2 | 10 | 11),
        _ => false,
    };
    let step = 2. * HALF / ARCHES as f32;
    s.with_finish(Finish::Stone, |s| {
        for i in 0..ARCHES {
            let x = -HALF + step * (i as f32 + 0.5);
            let wide = [11., 12.4, 13.6, 14.4, 14.8, 14.2, 13.8, 13.][i % 8];
            if gap(i) {
                planks(s, x, step);
            } else {
                span(s, x, wide, step);
            }
            if i + 1 < ARCHES {
                let broken = gap(i) && gap(i + 1);
                pier(s, -HALF + step * (i + 1) as f32, broken);
            }
        }
        if phase != "new" {
            south_gate(s, phase);
        }
        if matches!(phase, "towers" | "drawbridge") {
            old_tower(s, 6., [19., 28.], STONE);
            old_tower(s, HALF + 5., [21., 30.], [112, 106, 98]);
        }
    });
    if matches!(phase, "plain" | "blown" | "now") {
        little_man(s);
    }
}

fn span(s: &mut Site, x: f32, wide: f32, step: f32) {
    let top = deck(x);
    s.bay(
        STONE,
        Vec2::new(x, 0.),
        s.foot(-1.),
        [wide, top - 1.5, top],
        [step - wide, 2. * WIDE],
        false,
    );
    s.block(
        COBBLES,
        [x, 0., step + 0.02, 2. * WIDE - 0.6],
        top - 0.1,
        top + 0.08,
    );
    for side in [-1., 1.] {
        s.block(
            STONE,
            [x, side * WIDE, step + 0.02, 0.5],
            top - 0.3,
            top + 1.1,
        );
    }
}

/// A pier on its long island of stone, sharp at both ends to break the ice.
fn pier(s: &mut Site, x: f32, broken: bool) {
    let boat = |half: f32, long: f32| {
        [
            Vec2::new(x - half, -long + 7.),
            Vec2::new(x - half, long - 7.),
            Vec2::new(x, long),
            Vec2::new(x + half, long - 7.),
            Vec2::new(x + half, -long + 7.),
            Vec2::new(x, -long),
        ]
    };
    s.polygon(WET, &boat(4.6, 18.), s.foot(-1.), 1.2);
    let top = if broken { 2.6 } else { deck(x) - 3.2 };
    s.polygon(STONE, &boat(3., 11.5), 1.2, top);
    if broken {
        let area = [x, 0., 8., 16.];
        s.strewn(STONE, area, 1., s.steps(14, 9, 4), 1.4);
        return;
    }
    for side in [-1., 1.] {
        s.taper(STONE, [x, side * 5.8, 5.4, 4.], top, top + 2.2, [5.4, 0.2]);
    }
}

fn planks(s: &mut Site, x: f32, step: f32) {
    let top = deck(x);
    s.with_finish(Finish::Timber, |s| {
        s.block(
            OAK,
            [x, 0., step + 1.6, 2. * WIDE - 1.],
            top - 0.5,
            top + 0.1,
        );
        for side in [-1., 1.] {
            let z = side * (WIDE - 0.7);
            s.block(OAK, [x, z, step + 1.6, 0.16], top + 1., top + 1.2);
            for u in [-0.42, -0.14, 0.14, 0.42] {
                s.block(OAK, [x + u * step, z, 0.24, 0.24], s.foot(-1.), top + 1.1);
            }
            for d in [-1., 1.] {
                let [a, b] = [
                    Vec3::new(x + d * 0.42 * step, 1., z),
                    Vec3::new(x + d * 0.14 * step, top - 0.4, z),
                ];
                s.beam(OAK, a, b, 0.14);
            }
        }
    });
}

/// The bridge tower, with the town's clock on it and a road under it.
fn south_gate(s: &mut Site, phase: &str) {
    let x = -HALF - 5.;
    let y = deck(-HALF);
    let clock = phase != "towers";
    let wall = if clock { [226, 206, 160] } else { STONE };
    for side in [-1., 1.] {
        s.block(wall, [x, side * 4.3, 10., 2.6], s.foot(-1.), y + 6.);
    }
    s.block(COBBLES, [x, 0., 10., 6.2], s.foot(-1.), y);
    s.block(wall, [x, 0., 10., 11.2], y + 5.4, y + 20.);
    s.block(STONE, [x, 0., 10.6, 11.8], y + 19.4, y + 20.);
    s.taper(TILES, [x, 0., 10.8, 12.], y + 20., y + 30., [0.4, 4.4]);
    for side in [-1., 1.] {
        let out = Vec2::new(side, 0.);
        let at = |v: f32, z: f32| Vec3::new(x + side * 5.02, y + v, z);
        s.light(STONE, at(0., 0.), out, [6., 5.6], false);
        s.light(
            DARK,
            at(0., 0.) + Vec3::X * side * 0.05,
            out,
            [5., 5.],
            false,
        );
        for z in [-3., 3.] {
            for v in [8., 12.] {
                s.square_pane(PANE, at(v, z), out, [1.2, 1.9]);
            }
        }
        if clock {
            s.medal([236, 230, 214], at(16.4, 0.), out, 2.2);
            s.medal([52, 58, 78], at(16.4, 0.) + Vec3::X * side * 0.05, out, 1.8);
            for (a, r) in [(Vec2::new(0.5, 0.85), 1.5), (Vec2::new(-0.8, 0.3), 1.)] {
                let m = at(16.4, 0.) + Vec3::X * side * 0.12;
                s.beam(GOLD, m, m + Vec3::new(0., a.y * r, a.x * r), 0.09);
            }
        }
    }
}

fn old_tower(s: &mut Site, x: f32, [top, tip]: [f32; 2], c: Colour) {
    let y = deck(x.min(HALF));
    for side in [-1., 1.] {
        s.block(c, [x, side * 4.3, 8., 2.4], s.foot(-1.), y + 5.);
    }
    if x > HALF {
        s.block(COBBLES, [x, 0., 8., 6.4], s.foot(-1.), y);
    }
    s.block(c, [x, 0., 8., 11.], y + 4.6, y + top - 6.);
    s.merlons(
        c,
        [Vec2::new(x - 4., 5.2), Vec2::new(x + 4., 5.2)],
        y + top - 6.,
        1.2,
        [1.2, 1.2, 0.6],
    );
    s.taper(
        TILES,
        [x, 0., 8.4, 11.4],
        y + top - 6.,
        y + tip - 6.,
        [0.4, 3.],
    );
    for side in [-1., 1.] {
        for v in [7., 11.] {
            let at = Vec3::new(x, y + v, side * 5.52);
            s.square_pane(DARK, at, Vec2::new(0., side), [0.7, 1.5]);
        }
    }
}

/// The Bruckmandl, who sits on a little roof in the middle and shades his eyes from the sun.
fn little_man(s: &mut Site) {
    let p = Vec2::new(-8., -WIDE + 0.2);
    let y = deck(p.x);
    let c = [214, 204, 180];
    s.block(STONE, [p.x, p.y, 1.1, 1.1], y, y + 2.6);
    s.gable(STONE, [p.x, p.y, 1.8, 1.4], y + 2.6, 0.9);
    let hip = point(p, y + 3.6);
    let neck = hip + Vec3::new(-0.1, 0.75, 0.);
    s.beam(c, hip, neck, 0.2);
    s.beam(c, hip, hip + Vec3::new(-0.7, -0.1, 0.18), 0.11);
    s.beam(c, hip, hip + Vec3::new(-0.7, -0.1, -0.18), 0.11);
    let head = neck + Vec3::Y * 0.26;
    s.post(
        c,
        p + Vec2::new(-0.1, 0.),
        &[(0.05, head.y - 0.2), (0.2, head.y), (0.05, head.y + 0.2)],
        8,
    );
    let elbow = neck + Vec3::new(-0.35, 0.1, 0.35);
    s.beam(c, neck, elbow, 0.08);
    s.beam(c, elbow, head + Vec3::new(-0.24, 0.1, 0.05), 0.08);
}

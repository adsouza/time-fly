//! Anjar, a caliph's new town of about 715: a walled rectangle cut in four by two streets of
//! columns. `+x` is near east, `+z` near south.
use super::*;

const W: f32 = 310.;
const L: f32 = 370.;
const ROSE: Colour = [212, 184, 150];
const ROSE_WORN: Colour = [186, 160, 130];
const STREET: f32 = 10.;

pub(super) fn city(s: &mut Site) {
    let whole = s.phase == Some("city");
    s.with_finish(Finish::Stone, |s| {
        walls(s, whole);
        if s.phase == Some("buried") {
            let n = s.steps(150, 60, 20);
            s.strewn(ROSE_WORN, [0., 0., 280., 340.], 0., n, 2.2);
            return;
        }
        s.block(EARTH, [0., 0., STREET, L - 8.], 0., 0.62);
        s.block(EARTH, [0., 0., W - 8., STREET], 0., 0.62);
        streets(s, whole);
        tetrapylon(s, whole);
        palace(s, whole);
        // The mosque, the smaller palace and a bath.
        let none = [0., 0.];
        let parts = [
            [42., 24., 45., 32.],
            [46., -48., 46., 47.],
            [40., -152., 30., 34.],
        ];
        for (i, at) in parts.into_iter().enumerate() {
            if whole {
                s.room(
                    ROSE,
                    at,
                    1.6,
                    [0., 6.4],
                    [[3., 4.], [3., 4.], none, [3., 4.]],
                );
                let [x, z, l, w] = at;
                let half = 0.24 * w;
                s.block(CLAY_TILE, [x, z + 0.5 * (w - half), l, half], 6.4, 7.);
                s.block(CLAY_TILE, [x, z - 0.5 * (w - half), l, half], 6.4, 7.);
                if i == 2 {
                    s.dome_on(ROSE, [x, z], 6.4, 5., 4.);
                }
            } else {
                foundations(s, at, 1.7);
            }
        }
        quarters(s, whole);
    });
    if s.phase == Some("dug") {
        // Cypresses and pines the diggers planted in the eastern half.
        for i in 0..s.steps(70, 40, 16) {
            let north = i % 3 > 0;
            let p = Vec2::new(
                96. + 90. * (spread(i * 5) - 0.5),
                if north { -110. } else { 118. } + 110. * (spread(i * 7 + 1) - 0.5),
            );
            let h = 8. + 5. * spread(i + 3);
            let line = [(0.5, 0.8), (1.5, 0.3 * h), (1.1, 0.7 * h), (0., h)];
            s.post(LEAF, p, &line, s.steps(7, 5, 4));
        }
    }
}

/// Walls 7 m high and 2 m thick, forty round towers and four gates.
fn walls(s: &mut Site, whole: bool) {
    let [x, z] = [0.5 * W - 3.5, 0.5 * L - 3.5];
    let up = if s.phase == Some("buried") { 1.5 } else { 3.2 };
    let run = |s: &mut Site, at: [f32; 4]| {
        if whole {
            s.block(ROSE, at, 0., 7.);
        } else {
            s.broken(ROSE_WORN, at, 0., up);
        }
    };
    for side in [-1., 1.] {
        for part in [-1., 1.] {
            run(s, [part * 0.5 * (x + 4.), side * z, x - 4., 2.2]);
            run(s, [side * x, part * 0.5 * (z + 4.), 2.2, z - 4.]);
        }
    }
    if whole {
        s.teeth(ROSE, [0., 0., 2. * x + 2., 2. * z + 2.], 7., 3.4);
    }
    let tower = |s: &mut Site, p: Vec2, r: f32| {
        let h = if whole {
            9.
        } else {
            up * (0.8 + 0.8 * spread(p.x.abs() as usize))
        };
        let n = s.steps(12, 8, 5);
        let c = if whole { ROSE } else { ROSE_WORN };
        s.post(c, p, &[(r, 0.), (r, h.max(0.8))], n);
    };
    for side in [-1., 1.] {
        for part in [-1., 1.] {
            tower(s, Vec2::new(side * x, part * z), 3.3);
        }
        for i in 0..10 {
            // Those beside the middle guard a gate.
            let t = [-4., -3., -2., -1.15, -0.28, 0.28, 1.15, 2., 3., 4.][i] / 4.8;
            if (1..9).contains(&i) {
                tower(s, Vec2::new(t * x, side * z), 2.4);
            }
            tower(s, Vec2::new(side * x, t * z), 2.4);
        }
        if whole {
            s.block(ROSE, [0., side * z, 8.4, 2.4], 5., 9.);
            s.block(ROSE, [side * x, 0., 2.4, 8.4], 5., 9.);
        }
    }
}

/// Columns down both sides of both streets, with shops behind them.
fn streets(s: &mut Site, whole: bool) {
    let line = |s: &mut Site, along: Vec2, half: f32| {
        let across = along.perp();
        let gap = 4.8;
        let n = (half / gap) as usize;
        for end in [-1., 1.] {
            for side in [-1., 1.] {
                for i in 3..n {
                    let p = along * end * gap * i as f32 + across * side * (0.5 * STREET + 0.8);
                    let v = spread(i * 7 + (half as usize) + if side > 0. { 40 } else { 0 });
                    if whole {
                        let r = if i % 4 == 0 { 0.55 } else { 0.32 };
                        s.post(ROSE, p, &[(r, 0.), (0.9 * r, 4.6)], s.steps(8, 6, 4));
                    } else if v < 0.12 && s.phase == Some("dug") {
                        s.order_column(WORN, Order::Corinthian, p, 0., [0.3, 4.6], 1.);
                    } else if v < 0.4 {
                        s.post(WORN, p, &[(0.34, 0.), (0.32, 0.9 + v)], s.steps(8, 5, 4));
                    }
                }
                let mid = 0.5 * (half + 13.);
                let long = half - 13.;
                let place = |out: f32, wide: f32| {
                    let p = along * end * mid + across * side * out;
                    let size = along.abs() * long + across.abs() * wide;
                    [p.x, p.y, size.x, size.y]
                };
                if whole {
                    s.block(ROSE, place(0.5 * STREET + 0.8, 0.9), 4.6, 6.6);
                    s.block(ROSE_WORN, place(0.5 * STREET + 8., 6.), 0., 5.);
                    s.block(CLAY_TILE, place(0.5 * STREET + 5.9, 11.), 6.6, 7.);
                    let k = s.steps((long / 5.4) as usize, (long / 5.4) as usize, 0);
                    for i in 0..k {
                        let u = 13. + long * (i as f32 + 0.5) / k as f32;
                        let p = along * end * u + across * side * (0.5 * STREET + 4.96);
                        let size = along.abs() * 2.6 + across.abs() * 0.1;
                        s.block(DARK, [p.x, p.y, size.x, size.y], 0.5, 3.4);
                    }
                } else {
                    // Low cross walls mark out the shops.
                    s.broken(ROSE_WORN, place(0.5 * STREET + 11., 0.9), 0., 1.5);
                    let k = s.steps((long / 5.4) as usize, (long / 10.8) as usize, 0);
                    for i in 0..k {
                        let u = 13. + long * (i as f32 + 0.5) / k as f32;
                        let p = along * end * u + across * side * (0.5 * STREET + 8.2);
                        let size = along.abs() * 0.7 + across.abs() * 5.;
                        let h = 0.75 + 0.9 * spread(i * 3 + 1);
                        s.block(ROSE_WORN, [p.x, p.y, size.x, size.y], 0., h);
                    }
                }
            }
        }
    };
    line(s, Vec2::X, 0.5 * W - 5.);
    line(s, Vec2::Y, 0.5 * L - 5.);
}

/// Four clusters of four columns where the streets cross; one was put up again.
fn tetrapylon(s: &mut Site, whole: bool) {
    for (i, (x, z)) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
        .into_iter()
        .enumerate()
    {
        let p = Vec2::new(x, z) * 7.4;
        s.block(ROSE, [p.x, p.y, 4.4, 4.4], 0., 1.5);
        let up = whole || i == 0;
        for (dx, dz) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            let q = p + Vec2::new(dx, dz) * 1.4;
            let share = if up { 1. } else { 0.2 };
            s.order_column(MARBLE, Order::Corinthian, q, 1.5, [0.4, 6.8], share);
        }
        if up {
            s.block(ROSE, [p.x, p.y, 4.2, 4.2], 8.3, 9.6);
        }
    }
    if whole {
        for side in [-1., 1.] {
            s.block(ROSE, [0., side * 7.4, 19., 1.6], 9.6, 11.);
            s.block(ROSE, [side * 7.4, 0., 1.6, 13.2], 9.6, 11.);
        }
    }
}

/// The great palace, 59 by 70 m: a yard inside rows of columns and two tiers of arches.
fn palace(s: &mut Site, whole: bool) {
    let [x, z, l, w] = [48., 86., 59., 70.];
    let none = [0., 0.];
    if whole {
        s.room(
            ROSE,
            [x, z, l, w],
            1.8,
            [0., 10.],
            [[3.4, 5.], none, [3.4, 5.], none],
        );
        for side in [-1., 1.] {
            s.block(CLAY_TILE, [x, z + side * 25., l, 20.], 10., 10.7);
            s.block(CLAY_TILE, [x + side * 24., z, 11., 30.], 10., 10.7);
        }
    } else {
        foundations(s, [x, z, l, w], 2.2);
    }
    // Arcades on the north and south of the yard; the southern one stands again.
    for side in [-1., 1.] {
        if !(whole || side > 0. && s.phase == Some("dug")) {
            continue;
        }
        for i in 0..7 {
            let p = Vec2::new(x + 4.4 * (i as f32 - 3.), z + side * 15.);
            for (lo, crown, top) in [(4., 6.6, 7.6), (9., 10.6, 11.4)] {
                if lo > 5. && !whole && !(1..6).contains(&i) {
                    continue;
                }
                s.bay(ROSE, p, lo, [3.3, crown, top], [1.1, 1.], false);
                for end in [-1., 1.] {
                    let q = p + Vec2::X * end * 2.2;
                    if end > 0. || i == 0 {
                        let foot = if lo < 5. { 0. } else { 7.6 };
                        let r = if lo < 5. { 0.34 } else { 0.22 };
                        s.order_column(MARBLE, Order::Corinthian, q, foot, [r, lo - foot], 1.);
                    }
                }
            }
        }
    }
}

/// The lines of rooms over `[x, z, l, w]`, a metre or two high.
fn foundations(s: &mut Site, [x, z, l, w]: [f32; 4], h: f32) {
    for side in [-1., 1.] {
        s.broken(ROSE_WORN, [x + side * 0.5 * (l - 1.6), z, 1.6, w], 0., h);
        s.broken(ROSE_WORN, [x, z + side * 0.5 * (w - 1.6), l, 1.6], 0., h);
        s.broken(
            ROSE_WORN,
            [x + side * 0.27 * l, z, 1., 0.8 * w],
            0.,
            0.8 * h,
        );
        s.broken(
            ROSE_WORN,
            [x, z + side * 0.27 * w, 0.8 * l, 1.],
            0.,
            0.8 * h,
        );
    }
}

/// Blocks of houses in the western half, marked out in low walls.
fn quarters(s: &mut Site, whole: bool) {
    for i in 0..4 {
        for k in 0..6 {
            let x = -38. - 28. * i as f32;
            let z = [-158., -104., -50., 50., 104., 158.][k];
            let at = [x, z, 22., 36.];
            if x - 11. < -149. || z.abs() + 18. > 177. {
                continue;
            }
            if whole {
                let h = 4.4 + 1.6 * spread(i * 6 + k);
                s.room(
                    ROSE_WORN,
                    at,
                    5.6,
                    [0., h],
                    [[0., 0.], [2., 3.], [0., 0.], [0., 0.]],
                );
                s.block(ROOF, [x, z - 15.4, 21., 4.6], h, h + 0.14);
                s.block(ROOF, [x, z + 15.4, 21., 4.6], h, h + 0.14);
            } else {
                let h = 0.72 + 0.3 * spread(i * 6 + k);
                for side in [-1., 1.] {
                    s.block(ROSE_WORN, [x + side * 10.6, z, 0.8, 36.], 0., h);
                    s.block(ROSE_WORN, [x, z + side * 17.6, 22., 0.8], 0., h);
                }
                if s.near() {
                    s.block(ROSE_WORN, [x, z, 22., 0.7], 0., h);
                    s.block(ROSE_WORN, [x + 2., z - 9., 0.7, 18.], 0., h);
                }
            }
        }
    }
}

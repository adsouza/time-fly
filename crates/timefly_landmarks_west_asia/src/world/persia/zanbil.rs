//! Chogha Zanbil: the best kept of all the stepped temple towers, built about 1250 BC for the god
//! of Susa.
use super::*;

/// The storeys: each one's width, foot and top.
const STOREYS: [(f32, f32, f32); 5] = [
    (105.2, 0., 8.),
    (89., 8., 20.),
    (67., 20., 31.),
    (45., 31., 41.),
    (26., 41., 46.),
];
const TIP: f32 = 53.;
const YARD: f32 = 176.;
const GOLDEN: Colour = [196, 142, 92];
const CORE: Colour = [178, 138, 96];
const GLAZED: Colour = [70, 122, 134];

pub(super) fn ziggurat(s: &mut Site) {
    match s.phase {
        Some("tower") => {
            yard(s, 1.);
            tower(s);
        }
        Some("mound") => mound(s),
        Some("dug") => {
            yard(s, 0.);
            dug(s);
        }
        _ => {
            yard(s, 0.45);
            sacked(s);
        }
    }
}

/// The paved yard with its wall, altars and offering tables; `share` of the wall still stands.
fn yard(s: &mut Site, share: f32) {
    s.block(EARTH, [0., 0., YARD, YARD], 0., 0.6);
    s.with_finish(Finish::Brick, |s| {
        s.block(CORE, [0., 0., 122., 122.], 0., 0.75);
        for side in [-1., 1.] {
            for half in [-1., 1.] {
                let (u, long) = (half * 46., 80.);
                let off = side * (0.5 * YARD - 1.5);
                for at in [[u, off, long, 3.], [off, u, 3., long]] {
                    if share >= 1. {
                        s.block(CORE, at, 0.6, 5.6);
                    } else {
                        s.broken(CORE, at, 0.6, 0.7 + 3. * share);
                    }
                }
            }
            // Round brick altars before three of the stairs, and rows of small stepped tables.
            s.turn(GOLDEN, [side * 62., 9.], &[(2.4, 0.6), (2.4, 2.8)]);
            for k in 0..7 {
                let z = -65.;
                let x = side * (6. + 2.6 * k as f32);
                s.taper(GOLDEN, [x, z, 1.5, 1.5], 0.6, 1.8, [0.9, 0.9]);
            }
        }
        // A small temple against the north-western side.
        let h = if share >= 1. { 5. } else { 1.6 };
        for x in [-30., -14., 14., 30.] {
            s.room(
                GOLDEN,
                [x, -72., 13., 11.],
                1.6,
                [0.6, h],
                [[0., 0.], [0., 0.], [0., 0.], [2., 0.8 * h - 0.6]],
            );
        }
    });
}

/// An arched gate in the middle of the side facing `way`, with a stair rising behind it.
fn gate(s: &mut Site, way: Vec2, half: f32, h: f32) {
    let at = point(way * half, 0.75);
    s.relief(GOLDEN, at, way, &arch(9., h, false, s.steps(8, 5, 3)), 1.3);
    s.relief(
        CORE,
        at,
        way,
        &arch(6., h - 1.4, false, s.steps(8, 5, 3)),
        1.4,
    );
    s.relief(
        DARK,
        at,
        way,
        &arch(3.6, h - 2.6, false, s.steps(8, 5, 3)),
        1.5,
    );
}

/// The buttresses that break up a storey's face, and a glazed band under its edge.
fn dress(s: &mut Site, wide: f32, lo: f32, hi: f32) {
    let n = s.steps((wide / 4.) as usize, (wide / 10.) as usize, 0);
    for i in 0..n {
        let u = wide * ((i as f32 + 0.5) / n as f32 - 0.5);
        if u.abs() < 5.5 {
            continue;
        }
        for side in [-1., 1.] {
            let k = 0.4 * wide / n as f32;
            s.block(CORE, [u, side * 0.5 * wide, k, 0.9], lo, hi - 1.2);
            s.block(CORE, [side * 0.5 * wide, u, 0.9, k], lo, hi - 1.2);
        }
    }
    s.block(GLAZED, [0., 0., wide + 0.3, wide + 0.3], hi - 1.1, hi - 0.6);
}

fn tower(s: &mut Site) {
    s.with_finish(Finish::Brick, |s| {
        for (i, (wide, lo, hi)) in STOREYS.into_iter().enumerate() {
            s.block(GOLDEN, [0., 0., wide, wide], lo, hi);
            dress(s, wide, lo, hi);
            // The stairs ran up inside the masonry, and came out on each terrace.
            if i < 4 {
                for (x, z) in [(1., 0.), (0., 1.), (-1., 0.), (0., -1.)] {
                    let way = Vec2::new(x, z);
                    let half = 0.5 * wide;
                    if i == 0 {
                        gate(s, way, half, 6.6);
                    } else {
                        let line = arch(3., 5., false, s.steps(6, 4, 2));
                        s.relief(DARK, point(way * half, lo), way, &line, 0.35);
                    }
                }
            }
        }
        // The temple on top, faced with blue and green glaze.
        s.block(GLAZED, [0., 0., 17., 17.], 46., TIP - 1.);
        s.teeth(GLAZED, [0., 0., 17., 17.], TIP - 1., 2.6);
        for x in [-1., 1.] {
            s.relief(
                DARK,
                Vec3::new(x * 8.5, 46., 0.),
                Vec2::X * x,
                &arch(2.6, 4.2, false, 4),
                0.2,
            );
        }
    });
}

/// Broken to half its height, the bricks of the upper storeys lying over the lower ones.
fn sacked(s: &mut Site) {
    s.with_finish(Finish::Brick, |s| {
        s.block(GOLDEN, [0., 0., 105.2, 105.2], 0., 8.);
        dress(s, 105.2, 0., 8.);
        for (x, z) in [(1., 0.), (0., 1.), (-1., 0.), (0., -1.)] {
            gate(s, Vec2::new(x, z), 52.6, 6.6);
        }
        s.taper(CORE, [0., 0., 94., 94.], 8., 20., [78., 78.]);
        s.taper(CORE, [0., 0., 72., 70.], 20., 33., [40., 34.]);
        for i in 0..s.steps(40, 20, 8) {
            let p = radial(i, 40) * (28. + 14. * spread(i));
            let k = 3. + 5. * spread(i + 60);
            s.taper(
                CORE,
                [p.x, p.y, k, k],
                18.,
                21. + 4. * spread(i + 9),
                [0.7 * k, 0.75 * k],
            );
        }
    });
}

const HUMP: [(f32, f32); 7] = [
    (80., 0.6),
    (66., 4.),
    (52., 10.),
    (38., 17.),
    (24., 22.),
    (10., 24.6),
    (0., 25.),
];

/// A hill shaped like an upturned basket, which is what the name means.
fn mound(s: &mut Site) {
    s.mound(EARTH, &HUMP, 5.);
}

/// Dug clear: the lowest storey with its gates and stairs, the second worn back, a core of raw
/// brick above.
fn dug(s: &mut Site) {
    s.with_finish(Finish::Brick, |s| {
        s.block(GOLDEN, [0., 0., 105.2, 105.2], 0., 7.);
        let n = s.steps(26, 12, 5);
        for side in [-1., 1.] {
            // The edge has crumbled unevenly.
            for i in 0..n {
                let u = 105.2 * ((i as f32 + 0.5) / n as f32 - 0.5);
                let h = 7. + 1.4 * spread(i + if side > 0. { 40 } else { 0 });
                let k = 105.2 / n as f32;
                s.block(GOLDEN, [u, side * 51.2, k, 2.8], 7., h);
                s.block(GOLDEN, [side * 51.2, u * 0.94, 2.8, k], 7., h);
            }
        }
        dress(s, 105.2, 0., 6.9);
        for (x, z) in [(1., 0.), (0., 1.), (-1., 0.), (0., -1.)] {
            let way = Vec2::new(x, z);
            gate(s, way, 52.6, 6.6);
            // Flights cut back into the storeys, up the middle of each side.
            let (a, b) = (point(way * 49., 7.), point(way * 36., 13.));
            s.climb(CORE, a, b, 5., 6.8);
        }
        s.block(GOLDEN, [0., 0., 84., 84.], 7., 11.6);
        s.taper(CORE, [0., 0., 78., 78.], 11.6, 16., [68., 68.]);
        // The heart of raw brick, gullied by rain.
        for i in 0..s.steps(5, 4, 3) {
            let k = i as f32 / s.steps(5, 4, 3) as f32;
            let wide = 60. * (1. - 0.62 * k);
            let lo = 16. + 8.75 * k;
            let hi = 16. + 8.75 * (k + 1. / s.steps(5, 4, 3) as f32);
            s.taper(
                CORE,
                [2. * k, -3. * k, wide, wide - 4.],
                lo,
                hi,
                [wide - 7., wide - 12.],
            );
        }
        for i in 0..s.steps(44, 20, 0) {
            let a = TAU * i as f32 / s.steps(44, 20, 1) as f32;
            let square = 1. / a.cos().abs().max(a.sin().abs());
            let p = Vec2::from_angle(a) * square * (31. + 3. * spread(i));
            let k = 2.5 + 3. * spread(i + 70);
            s.taper(
                CORE,
                [p.x, p.y, k, k],
                15.,
                16.6 + 1.6 * spread(i + 9),
                [0.7 * k, 0.7 * k],
            );
        }
    });
}

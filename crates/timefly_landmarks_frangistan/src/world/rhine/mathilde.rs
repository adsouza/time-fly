//! The Mathildenhöhe at Darmstadt: a hill that a grand duke gave to artists in 1899 to build a new way
//! of living on. Its tower lifts five round fingers over the town. `+x` is east and `+z` south.
use super::*;

const CLINKER: Colour = [128, 66, 54];
const PALE: Colour = [226, 220, 204];
const TEAL: Colour = [88, 138, 132];

pub(super) fn hill(s: &mut Site) {
    s.block(GRAVEL, [-24., 12., 96., 18.], 0., 0.62);
    chapel(s);
    grove(s);
    if s.phase == Some("chapel") {
        return;
    }
    s.placed(Vec2::new(13.5, 6.), 0., halls);
    tower(s);
    if s.phase == Some("now") {
        basin(s);
    }
    // The street in front of the workshop runs due east, and the halls don't.
    let south = Vec2::new(-0.208, 0.978);
    s.placed(Vec2::new(38., 27.), facing(south), ernst_ludwig);
}

/// The wedding tower: dark brick, windows that turn its corners, and a roof like a raised hand.
fn tower(s: &mut Site) {
    let p = Vec2::new(-9., -58.);
    let [hx, hz] = [3.6, 6.];
    s.block(CLINKER, [p.x, p.y, 2. * hx, 2. * hz], 0., 38.);
    // Five fingers, the middle one highest, each with a round top and a band of glazed tile.
    for i in 0..5 {
        let u = i as f32 - 2.;
        let z = p.y + 2.4 * u;
        let top = 45.4 - 1.9 * u.abs();
        s.block(CLINKER, [p.x, z, 2. * hx, 2.3], 38., top);
        let n = s.steps(8, 5, 3);
        for k in 0..n {
            let at = |k: usize| k as f32 / n as f32;
            let half = 1.15 * (1. - at(k).powi(2)).sqrt();
            s.block(
                CLINKER,
                [p.x, z, 2. * hx, 2. * half],
                top + 2.2 * at(k),
                top + 2.2 * at(k + 1),
            );
        }
        for side in [-1., 1.] {
            let out = Vec2::new(side, 0.);
            let at = Vec3::new(p.x + side * hx, 38.4, z);
            s.light(TEAL, at + Vec3::Y * 5., out, [1.7, top - 41.6], false);
            s.square_pane(PALE, at, out, [2., 0.3]);
        }
    }
    let west = p.x - hx;
    // Bands of small windows that run round the corner.
    for y in [15., 28.] {
        for k in 0..4 {
            let at = Vec3::new(west, y + 0.9 * k as f32, p.y + hz - 1.7);
            s.square_pane(PANE, at, Vec2::NEG_X, [3., 0.7]);
            let at = Vec3::new(west + 1.5, y + 0.9 * k as f32, p.y + hz);
            s.square_pane(PANE, at, Vec2::Y, [2.8, 0.7]);
        }
    }
    // The sundial on the south side, and the clock on the north.
    s.square_pane(TEAL, Vec3::new(p.x, 31., p.y + hz), Vec2::Y, [5., 5.4]);
    s.medal(GOLD, Vec3::new(p.x, 34., p.y + hz + 0.08), Vec2::Y, 0.9);
    s.square_pane(TEAL, Vec3::new(p.x, 31., p.y - hz), Vec2::NEG_Y, [5.6, 5.6]);
    s.medal(
        GOLD,
        Vec3::new(p.x, 33.8, p.y - hz - 0.08),
        Vec2::NEG_Y,
        2.2,
    );
    for y in [6., 11., 21.] {
        s.square_pane(PANE, Vec3::new(west, y, p.y - 2.), Vec2::NEG_X, [1.3, 1.8]);
    }
    // The carved doorway, with a mosaic behind it.
    s.block(PALE, [west - 0.4, p.y, 1., 4.6], 0., 6.);
    s.light(
        DARK,
        Vec3::new(west - 0.9, LOW, p.y),
        Vec2::NEG_X,
        [2.4, 4.],
        false,
    );
}

/// The exhibition halls, set over the walls of the town's old water tank, with steps and a pergola.
fn halls(s: &mut Site) {
    let walls = Walls {
        wall: PALE,
        trim: [206, 198, 178],
        roof: TILES,
        pane: PANE,
    };
    s.block([184, 172, 148], [2., -34., 40., 80.], 0., 5.);
    let hall = Range {
        walls,
        plan: [4., -40., 24., 52.],
        foot: 5.,
        eaves: 14.,
        ridge: 20.,
        top: Top::Hip,
        rows: &[[2.4, 4.]],
        wide: 1.8,
        bay: 5.6,
        arched: false,
        dormers: false,
        chimneys: 0,
    };
    hall.build(s);
    Range {
        plan: [2., -7., 34., 14.],
        eaves: 16.,
        ridge: 24.,
        ..hall
    }
    .build(s);
    s.block([176, 196, 204], [4., -42., 7., 34.], 19., 21.4);
    // A walk of posts and beams along the edge of the tank.
    for i in 0..s.steps(16, 10, 5) {
        let step = 78. / s.steps(16, 10, 5) as f32;
        let z = -72. + step * (i as f32 + 0.5);
        for x in [-17., -13.6] {
            s.block(PALE, [x, z, 0.6, 0.6], 5., 8.);
        }
        s.block(PALE, [-15.3, z, 4.8, 0.4], 8., 8.4);
    }
    s.stairs([2., 9., 12., 6.], 0.62, 5.);
}

/// The Russian chapel of 1899, built for the last tsar on earth brought from Russia.
fn chapel(s: &mut Site) {
    let p = Vec2::new(-47., 10.);
    let brick = [214, 178, 134];
    let red = [170, 82, 62];
    s.block(red, [p.x, p.y, 14., 11.], 0., 1.6);
    s.block(brick, [p.x, p.y, 13., 10.], 1.6, 9.);
    for side in [-1., 1.] {
        for k in 0..3 {
            let at = Vec3::new(p.x + 4. * (k as f32 - 1.), 3., p.y + side * 5.);
            let out = Vec2::new(0., side);
            s.light(TEAL, at - Vec3::Y * 0.3, out, [2.4, 4.4], false);
            s.light(PANE, at + point(out * 0.06, 0.), out, [1.3, 3.4], false);
            let top = at + Vec3::Y * 5.8;
            s.light(red, top, out, [3.8, 2.8], true);
            s.medal(GOLD, top + point(out * 0.1, 1.1), out, 0.7);
        }
    }
    s.taper(SLATE, [p.x, p.y, 13., 10.], 9., 13., [6.6, 5.]);
    s.post(brick, p, &[(2.5, 11.), (2.5, 16.4)], 8);
    onion(s, p, [2.8, 16.4, 7.4]);
    for d in [-4.6, 4.6] {
        let q = p + Vec2::new(d, 0.);
        s.post(brick, q, &[(1., 11.), (1., 13.6)], 8);
        onion(s, q, [1.3, 13.6, 3.8]);
    }
    s.post(
        brick,
        p + Vec2::new(7., 0.),
        &[(3.2, 0.), (3.2, 6.)],
        s.steps(12, 8, 6),
    );
    s.steep(
        GOLD,
        p + Vec2::new(7., 0.),
        [3.5, 6., 9.],
        s.steps(12, 8, 6),
    );
    s.block(red, [p.x - 8., p.y, 3.4, 4.4], 0., 5.4);
    s.taper(GOLD, [p.x - 8., p.y, 3.8, 4.8], 5.4, 8., [3.8, 0.2]);
    s.light(
        DARK,
        Vec3::new(p.x - 9.7, LOW, p.y),
        Vec2::NEG_X,
        [2., 3.6],
        false,
    );
}

fn onion(s: &mut Site, p: Vec2, [r, lo, h]: [f32; 3]) {
    let line = [
        (0.7, 0.),
        (1., 0.16),
        (1., 0.32),
        (0.66, 0.56),
        (0.24, 0.74),
        (0.06, 1.),
    ];
    let line = line.map(|(a, t)| (a * r, lo + t * h));
    s.post(GOLD, p, &line, s.steps(14, 10, 6));
    cross(s, p, lo + h, 1.5);
}

/// Plane trees in rows, clipped flat, with Hoetger's stone figures under them.
fn grove(s: &mut Site) {
    let [nx, nz] = [s.steps(4, 4, 2), s.steps(6, 5, 3)];
    for i in 0..nx {
        for k in 0..nz {
            let x = -37. + 23. * i as f32 / (nx - 1) as f32;
            let z = -46. + 28. * k as f32 / (nz - 1) as f32;
            s.post(OAK, Vec2::new(x, z), &[(0.28, 0.6), (0.2, 3.6)], 6);
            let wide = 25. / nx as f32;
            s.block(
                [98, 128, 70],
                [x, z, 0.94 * wide, 0.8 * 32. / nz as f32],
                3.6,
                5.8,
            );
        }
    }
    if s.phase != Some("now") {
        return;
    }
    for z in [-48., -14.] {
        let p = Vec2::new(-25., z);
        s.block(PALE, [p.x, p.y, 1.6, 1.6], 0., 2.);
        s.post(
            PALE,
            p,
            &[(0.7, 2.), (0.5, 3.), (0.3, 3.4), (0.36, 4.), (0., 4.3)],
            8,
        );
    }
}

/// The lily pool before the chapel, lined with tiles.
fn basin(s: &mut Site) {
    s.block(PALE, [-76., 12., 28., 10.], 0., 0.9);
    s.block([84, 146, 160], [-76., 12., 26.8, 8.8], 0.9, 0.96);
}

/// The artists' workshop: a long white wall, and in the middle of it a round gilt doorway between two
/// giants.
fn ernst_ludwig(s: &mut Site) {
    let c = Vec2::ZERO;
    let white = [238, 234, 222];
    s.block(white, [c.x, c.y, 52., 12.], 0., 9.);
    s.taper(SLATE, [c.x, c.y + 1., 53., 11.], 9., 12.4, [52., 0.4]);
    let front = c.y + 6.;
    for i in 0..10 {
        let x = c.x + 4.8 * (i as f32 - 4.5);
        if (x - c.x).abs() > 5. {
            s.square_pane(PANE, Vec3::new(x, 1.6, front), Vec2::Y, [2.2, 2.]);
            s.square_pane(PANE, Vec3::new(x, 5.6, front), Vec2::Y, [2.2, 1.1]);
        }
    }
    s.light(
        GOLD,
        Vec3::new(c.x, 0.64, front),
        Vec2::Y,
        [8.4, 7.2],
        false,
    );
    s.light(
        tone(GOLD, -46),
        Vec3::new(c.x, 0.64, front + 0.06),
        Vec2::Y,
        [6.6, 6.],
        false,
    );
    s.square_pane(OAK, Vec3::new(c.x, 0.64, front + 0.14), Vec2::Y, [2.4, 3.2]);
    for side in [-1., 1.] {
        let p = Vec2::new(c.x + side * 5.6, front + 1.3);
        s.block(white, [p.x, p.y, 1.9, 1.9], 0., 1.2);
        s.post(
            white,
            p,
            &[
                (0.8, 1.2),
                (0.62, 3.6),
                (0.95, 5.4),
                (0.42, 6.),
                (0.46, 6.8),
                (0., 7.2),
            ],
            s.steps(10, 8, 5),
        );
    }
    s.stairs([c.x, front + 1.4, 8., 2.8], 0., 0.64);
}

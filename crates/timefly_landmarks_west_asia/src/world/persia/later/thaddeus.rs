//! The Black Church of Saint Thaddeus in the hills under Ararat: where Armenians say the apostle
//! lies. What was left of it after the earthquake of 1319 is the dark east end; the big white
//! church stuck on before it in 1811 was never quite finished.
//!
//! `+x` runs east, to the altar, and `+z` south.
use super::*;

const GROUND: f32 = LOW + 0.2;
const DARK_STONE: Colour = [96, 88, 82];
const WHITE_STONE: Colour = [216, 208, 188];
const WALLS: Colour = [168, 152, 126];

pub(super) fn monastery(s: &mut Site) {
    s.block(SCRUB, [0., 0., 116., 72.], 0., LOW);
    s.with_finish(Finish::Stone, |s| {
        if s.phase == Some("black") {
            black(s, 8.);
            s.broken(DARK_STONE, [-6., 9., 12., 1.2], LOW, 1.8);
            s.broken(DARK_STONE, [-6., -9., 14., 1.2], LOW, 1.4);
            cells(s);
        } else {
            black(s, 24.);
            white(s);
            ring(s);
        }
    });
}

/// The old church: rows of dark and light stone, a drum with eight sides and a cone.
fn black(s: &mut Site, x: f32) {
    let (l, w) = (14., 13.);
    for i in 0..s.steps(9, 5, 1) {
        let n = s.steps(9, 5, 1) as f32;
        let (lo, hi) = (8.4 * i as f32 / n, 8.4 * (i as f32 + 1.) / n);
        let c = if i % 3 == 1 { WHITE_STONE } else { DARK_STONE };
        s.block(c, [x, 0., l, w], lo, hi);
        if lo < 7. {
            s.block(c, [x + 0.5 * l + 0.9, 0., 1.8, 7.], lo, hi.min(7.4));
        }
    }
    s.gable(DARK_STONE, [x, 0., l + 0.6, 7.], 8.4, 2.8);
    s.placed(Vec2::new(x, 0.), 0.5 * PI, |s| {
        s.gable(DARK_STONE, [0., 0., w + 0.6, 7.], 8.4, 2.8)
    });
    drum(s, Vec2::new(x, 0.), DARK_STONE, [4.25, 10., 16.4, 24.]);
    s.panel(NIGHT, Vec2::new(x + 1., 0.5 * w), Vec2::Y, [1., 3.], 4.);
    s.panel(
        NIGHT,
        Vec2::new(x - 3., 0.5 * w),
        Vec2::Y,
        [1.8, 3.6],
        GROUND,
    );
}

fn drum(s: &mut Site, p: Vec2, c: Colour, [r, lo, hi, tip]: [f32; 4]) {
    let n = s.steps(16, 12, 8);
    s.post(c, p, &[(r, lo), (r, hi)], n);
    let hat = [(r + 0.5, hi - 0.1), (r + 0.4, hi + 0.5), (0., tip)];
    s.post(if c == WHITE_STONE { WALLS } else { c }, p, &hat, n);
    let k = s.steps(12, 6, 0);
    for i in 0..k {
        let out = radial(2 * i + 1, 2 * k);
        let high = 0.62 * (hi - lo);
        s.panel(NIGHT, p + out * r, out, [0.7, high], lo + 0.24 * (hi - lo));
    }
}

/// The new church: white stone carved all over with blind arches and beasts, and a porch meant to
/// carry a bell tower.
fn white(s: &mut Site) {
    let [x, l, w] = [5., 24., 15.4];
    s.block(WHITE_STONE, [x, 0., l, w], 0., 11.4);
    for side in [-1., 1.] {
        // Low arms to the north and the south.
        s.block(WHITE_STONE, [x + 2., side * 9.6, 9., 4.], 0., 10.);
    }
    s.gable(WALLS, [x, 0., l + 0.6, 8.6], 11.4, 3.4);
    s.placed(Vec2::new(x + 2., 0.), 0.5 * PI, |s| {
        s.gable(WALLS, [0., 0., 23.8, 8.6], 11., 3.4)
    });
    drum(s, Vec2::new(x + 2., 0.), WHITE_STONE, [5., 13., 20.6, 28.4]);
    for (out, u, n) in [(Vec2::Y, 0.5 * w, 9), (Vec2::NEG_Y, -0.5 * w, 9)] {
        let ends = [Vec2::new(x - 0.48 * l, u), Vec2::new(x + 0.48 * l, u)];
        s.blind(WALLS, ends, out, n, [2.2, 2., 7.6]);
        if s.near() {
            s.block(WALLS, [x, u, l, 0.4], 9.9, 10.5);
            s.block(WALLS, [x, u, l, 0.4], 1.6, 2.1);
        }
    }
    // The porch before the west door, open on three sides.
    let px = x - 0.5 * l - 4.;
    for i in [-1., 1.] {
        for k in [-1., 1.] {
            s.block(WHITE_STONE, [px + i * 3., k * 4.4, 1.8, 1.8], 0., 9.);
        }
        let out = Vec2::new(0., i);
        s.placed(Vec2::new(px, i * 4.4), facing(out), |s| {
            s.bay(
                WHITE_STONE,
                Vec2::ZERO,
                GROUND,
                [4.4, 7.6, 9.4],
                [1.4, 1.5],
                true,
            );
        });
    }
    s.placed(Vec2::new(px - 3.2, 0.), facing(Vec2::NEG_X), |s| {
        s.bay(
            WHITE_STONE,
            Vec2::ZERO,
            GROUND,
            [6., 7.6, 9.4],
            [2., 1.4],
            true,
        );
    });
    s.block(WHITE_STONE, [px, 0., 8.4, 10.8], 9.4, 11.);
    s.panel(
        NIGHT,
        Vec2::new(x - 0.5 * l, 0.),
        Vec2::NEG_X,
        [2.4, 4.6],
        GROUND,
    );
}

/// Low rooms round what was left, for the monks who built it up again.
fn cells(s: &mut Site) {
    for [x, z, l, w] in [
        [-22., -14., 22., 5.],
        [-34., 2., 5., 27.],
        [10., 22., 34., 5.],
    ] {
        s.block(WALLS, [x, z, l, w], 0., 3.4);
        s.block(MUD, [x, z, l + 0.4, w + 0.4], 3.4, 3.8);
    }
}

/// The walled court with towers at its corners, cells along the inside, and a smaller yard before
/// it.
fn ring(s: &mut Site) {
    let (x0, x1, z0, z1) = (-12.5, 46., -24.5, 25.5);
    let mid = [0.5 * (x0 + x1), 0.5 * (z0 + z1)];
    let high = 7.4;
    let doors = [[3., 4.4], [0., 0.], [0., 0.], [0., 0.]];
    s.room(
        WALLS,
        [mid[0], mid[1], x1 - x0, z1 - z0],
        1.6,
        [0., high],
        doors,
    );
    s.teeth(WALLS, [mid[0], mid[1], x1 - x0, z1 - z0], high, 2.4);
    let n = s.steps(12, 8, 6);
    for (x, z) in [
        (x0, z0),
        (x0, z1),
        (x1, z0),
        (x1, z1),
        (mid[0], z1),
        (mid[0], z0),
        (x1, mid[1]),
    ] {
        let tower = [(3.4, 0.), (3., 9.6)];
        s.post(WALLS, Vec2::new(x, z), &tower, n);
        s.post(DARK_STONE, Vec2::new(x, z), &[(3.1, 9.6), (3.1, 10.2)], n);
    }
    // Cells, a mill and a kitchen under flat mud roofs.
    let row = |s: &mut Site, at: [f32; 4], out: Vec2, n: usize| {
        s.block(WALLS, at, 0., 4.2);
        s.block(MUD, at, 4.2, 4.6);
        let c = Vec2::new(at[0], at[1]);
        let half = 0.5 * Vec2::new(at[2], at[3]);
        let (e, along) = (c + out * half, out.perp() * half * 0.94);
        s.blind(NIGHT, [e - along, e + along], out, n, [GROUND, 1.7, 2.9]);
    };
    row(s, [mid[0], z0 + 3.4, x1 - x0 - 8., 5.], Vec2::Y, 12);
    row(s, [mid[0], z1 - 3.4, x1 - x0 - 8., 5.], Vec2::NEG_Y, 12);
    row(s, [x1 - 3.4, mid[1], 5., 38.], Vec2::NEG_X, 8);
    let yard = [-33.5, 0.5, 40., 38.];
    s.room(
        WALLS,
        yard,
        1.2,
        [0., 4.4],
        [[3., 3.2], [3., 4.2], [0., 0.], [0., 0.]],
    );
    row(s, [-34., -15.4, 34., 4.6], Vec2::Y, 9);
    for i in 0..4 {
        s.tree(
            Vec2::new(-46. + 9. * i as f32, 12.),
            LOW,
            6. + 2. * spread(i * 3),
        );
    }
}

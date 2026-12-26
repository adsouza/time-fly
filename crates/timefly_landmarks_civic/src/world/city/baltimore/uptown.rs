//! City Hall under its iron dome, and two of the first great buildings of the republic up the
//! hill: the Washington Monument and Latrobe's cathedral.
use super::*;

const IRON_WHITE: Colour = [232, 228, 214];
const GNEISS: Colour = [158, 156, 150];
const LEAD: Colour = [122, 132, 132];
const PATINA: Colour = [104, 144, 128];

/// City Hall (1875): white marble in the French taste, slate mansards, and a cast-iron dome to
/// 227 feet. `+x` runs north and the front faces east.
pub(super) fn city_hall(s: &mut Site) {
    const WALLS: f32 = 19.5;
    const ATTIC: f32 = 25.5;
    // Pavilions at the corners, the wings between them, and the middle block across.
    let mut mansard = |[x, z, l, w]: [f32; 4], walls: f32, attic: f32| {
        s.masonry(MARBLE, [x, z, l, w], 0., walls);
        let cap = [l - 3.6, w - 3.6];
        s.taper(SLATE, [x, z, l, w], walls, attic, cap);
        s.block(
            MARBLE,
            [x, z, cap[0] + 0.3, cap[1] + 0.3],
            attic,
            attic + 0.4,
        );
    };
    for x in [-30.4, 30.4] {
        mansard([x, 0., 13.4, 34.], WALLS, ATTIC);
        for z in [-15.6, 15.6] {
            mansard([x, z, 15., 14.8], WALLS + 0.8, ATTIC + 1.6);
        }
    }
    for z in [-9., 8.] {
        mansard([0., z, 47.4, 12.], WALLS - 0.4, ATTIC - 1.);
    }
    mansard([0., -0.6, 18., 42.4], WALLS + 0.4, ATTIC + 0.8);
    // The porch on Holliday Street, two orders of columns over the steps.
    s.stairs([0., 22.4, 13., 2.2], 0., 1.8);
    for (lo, hi) in [(1.8, 8.6), (9.6, 16.4)] {
        s.colonnade(MARBLE, [0., 21.4, 14.], lo, hi, 5, 0.8);
        s.block(MARBLE, [0., 21.2, 16., 2.4], hi, hi + 1.);
    }
    s.taper(MARBLE, [0., 21., 16., 2.4], 17.4, 21., [0.4, 2.4]);
    dome(s, [0., -3.4]);
}

fn dome(s: &mut Site, p: [f32; 2]) {
    s.turn(
        IRON_WHITE,
        p,
        &[(10.8, 20.), (10.8, 30.), (11.2, 30.), (11.2, 31.)],
    );
    s.turn(IRON_WHITE, p, &[(7.8, 31.), (7.8, 42.)]);
    s.turn(
        IRON_WHITE,
        p,
        &[(9.6, 42.), (9.6, 43.2), (8.6, 43.2), (8.6, 46.)],
    );
    s.turn(
        IRON_WHITE,
        p,
        &[(8.4, 46.), (8.1, 49.), (7., 52.), (5.2, 54.5), (3.4, 56.)],
    );
    s.turn(
        IRON_WHITE,
        p,
        &[(3.4, 56.), (3.4, 56.8), (2., 56.8), (2., 62.4)],
    );
    s.turn(
        IRON_WHITE,
        p,
        &[(2.8, 62.4), (2.8, 63.), (1.9, 64.8), (0.5, 66.2)],
    );
    s.turn(GOLD, p, &[(0.4, 66.), (0.7, 66.9), (0.1, 67.6), (0., 69.2)]);
    if !s.near() {
        return;
    }
    let centre = Vec2::from(p);
    // Columns round the drum, tall windows between them, and ribs with round lights above.
    let n = 16;
    for i in 0..n {
        let q = centre + radial(2 * i, 2 * n) * 9.;
        s.roundel(IRON_WHITE, q.into(), &[(0.42, 31.), (0.36, 42.)]);
        let out = radial(2 * i + 1, 2 * n);
        let side = out.perp();
        let mut pane = |r: f32, half: f32, lo: f32, hi: f32| {
            let q = centre + out * r;
            let ring = [
                point(q - side * half, lo),
                point(q + side * half, lo),
                point(q + side * half, hi - half),
                point(q, hi),
                point(q - side * half, hi - half),
            ];
            face(s.m.part(DARK), &ring, point(out, 0.));
        };
        pane(7.86, 0.85, 33., 40.6);
        pane(8.66, 0.5, 43.9, 45.4);
        if i % 2 == 0 {
            pane(2.06, 0.34, 57.8, 61.6);
        }
        let rib = |r: f32, y: f32| point(centre + radial(2 * i, 2 * n) * (r + 0.1), y);
        for w in [(8.4, 46.), (8.1, 49.), (7., 52.), (5.2, 54.5), (3.4, 56.)].windows(2) {
            s.rod(GOLD, rib(w[0].0, w[0].1), rib(w[1].0, w[1].1), 0.13);
        }
    }
}

/// The Washington Monument (1829), the first to him that a city raised: a plain marble column on
/// a square hall, 178 feet 8 inches to the top of his head.
pub(super) fn washington_monument(s: &mut Site) {
    const HALL: f32 = 7.6;
    const CAPITAL: f32 = 45.4;
    const TOP: f32 = 54.5;
    s.turn(MARBLE, [0., 0.], &[(14.6, 0.), (14.6, 0.6)]);
    s.block(MARBLE, [0., 0., 17., 17.], 0.6, 1.3);
    s.block(MARBLE, [0., 0., 15.2, 15.2], 1.3, HALL - 1.2);
    s.block(MARBLE, [0., 0., 16.2, 16.2], HALL - 1.2, HALL);
    s.block(MARBLE, [0., 0., 8.4, 8.4], HALL, HALL + 1.6);
    s.turn(
        MARBLE,
        [0., 0.],
        &[
            (3.7, HALL + 1.6),
            (3.7, HALL + 2.2),
            (3.1, HALL + 2.6),
            (2.95, 24.),
            (2.3, CAPITAL),
        ],
    );
    s.turn(
        MARBLE,
        [0., 0.],
        &[(2.6, CAPITAL), (2.6, CAPITAL + 0.4), (3.2, CAPITAL + 1.2)],
    );
    s.block(MARBLE, [0., 0., 6.6, 6.6], CAPITAL + 1.2, CAPITAL + 2.);
    s.turn(
        MARBLE,
        [0., 0.],
        &[(1.9, CAPITAL + 2.), (1.8, 48.8), (1.3, 49.6)],
    );
    s.statue(MARBLE, [0., 0., 2., 2.], 48.6, TOP);
    if !s.near() {
        return;
    }
    // A door or a window in the middle of each face, and the rail round the gallery.
    for quarter in 0..4 {
        s.set_down([0., 0.], quarter as f32 * PI / 2., |s| {
            s.block(DARK, [0., 7.62, 1.8, 0.1], 1.3, 4.6);
            s.block(MARBLE, [0., 7.7, 3., 0.4], 4.7, 5.2);
            s.stairs([0., 9.2, 5.4, 2.2], 0.6, 1.3);
            for x in [-3.2, 0., 3.2] {
                s.rod(DARK, Vec3::new(x, 47.4, 3.2), Vec3::new(x, 48.4, 3.2), 0.05);
            }
            s.rod(
                DARK,
                Vec3::new(-3.2, 48.4, 3.2),
                Vec3::new(3.2, 48.4, 3.2),
                0.05,
            );
        });
    }
    // Mills's cast-iron fence stands round it.
    let n = s.steps(36, 18, 0);
    for i in 0..n {
        let [p, q] = [i, i + 1].map(|k| radial(k, n) * 13.);
        s.rod(DARK, point(p, 0.6), point(p, 2.2), 0.08);
        for y in [1., 2.] {
            s.rod(DARK, point(p, y), point(q, y), 0.045);
        }
    }
}

/// The Basilica of the Assumption (opened 1821): grey stone, a shallow dome, and later the two
/// towers with onion tops and a porch of Ionic columns. The front (`+z`) faces west.
pub(super) fn basilica(s: &mut Site) -> Option<()> {
    let (towers, porch) = match s.phase? {
        "opened" => (false, false),
        "towers" => (true, false),
        "porch" => (true, true),
        _ => return None,
    };
    const WALLS: f32 = 13.6;
    let mut body = |plan: [f32; 4], top: f32| {
        let [x, z, l, w] = plan;
        s.block(GNEISS, plan, 0., top - 1.2);
        s.block(GNEISS, [x, z, l + 0.8, w + 0.8], top - 1.2, top - 0.5);
        s.taper(
            LEAD,
            [x, z, l + 0.6, w + 0.6],
            top - 0.5,
            top + 1.2,
            [l * 0.5, w * 0.8],
        );
    };
    // The nave, the crossing with its short arms, the choir and the round east end.
    body([0., 22.4, 23.6, 24.], WALLS);
    body([0., 0.6, 35.6, 20.], WALLS + 0.2);
    body([0., -23., 21.6, 28.], WALLS - 0.4);
    s.turn(
        GNEISS,
        [0., -34.6],
        &[(8.4, 0.), (8.4, WALLS - 1.), (0.4, WALLS + 1.4)],
    );
    // The octagon under the dome, the dome with its hidden skylights, and the cross.
    castles::round(
        &mut s.m,
        GNEISS,
        Vec2::ZERO,
        &[(12.4, WALLS - 1.), (12.4, WALLS + 2.6)],
        8,
    );
    s.turn(LEAD, [0., 0.], &[(11.4, WALLS + 2.6), (11.4, WALLS + 3.6)]);
    s.dome_on(LEAD, [0., 0.], WALLS + 3.6, 10.8, 8.2);
    s.turn(LEAD, [0., 0.], &[(1.3, 25.), (1.3, 26.6), (0., 27.8)]);
    s.beam(GOLD, Vec3::Y * 27.4, Vec3::Y * 30.6, 0.13);
    s.beam(
        GOLD,
        Vec3::new(-0.9, 29.6, 0.),
        Vec3::new(0.9, 29.6, 0.),
        0.12,
    );
    if s.near() {
        for i in 0..24 {
            let out = radial(i, 24);
            let [a, b] = [(10.5, 18.8), (7.9, 22.6)].map(|(r, y)| point(out * (r + 0.1), y));
            s.rod(DARK, a, b, 0.2);
        }
        for side in [-1., 1.] {
            for z in [14., 20., 26., 32., -14., -21., -28.] {
                let half = if z > 0. { 11.8 } else { 10.8 };
                let x = side * (half + 0.06);
                let ring = [(-1., 5.), (1., 5.), (1., 9.6), (0., 10.8), (-1., 9.6)]
                    .map(|(u, y)| Vec3::new(x, y, z + u));
                face(s.m.part(DARK), &ring, Vec3::X * side);
            }
        }
    }
    if towers {
        for x in [-8.6, 8.6] {
            onion_tower(s, [x, 28.6]);
        }
    }
    if porch {
        s.portico(GNEISS, [0., 39., 20.4, 8.6], 0., 15.6);
    } else {
        s.stairs([0., 36., 14., 3.2], 0., 1.6);
        s.block(DARK, [0., 34.44, 3., 0.12], 1.6, 6.4);
    }
    Some(())
}

/// A round stone belfry under a dome like an onion, with a gilt cross.
fn onion_tower(s: &mut Site, p: [f32; 2]) {
    s.turn(
        GNEISS,
        p,
        &[(3.1, 11.), (3.1, 24.), (3.5, 24.), (3.5, 24.7)],
    );
    s.turn(
        PATINA,
        p,
        &[
            (2.9, 24.7),
            (3.3, 26.),
            (3.2, 27.4),
            (2.2, 29.2),
            (0.8, 30.8),
            (0.3, 32.),
        ],
    );
    let [x, z] = p;
    s.beam(GOLD, Vec3::new(x, 31.8, z), Vec3::new(x, 34.6, z), 0.11);
    if s.near() {
        s.rod(
            GOLD,
            Vec3::new(x - 0.7, 33.8, z),
            Vec3::new(x + 0.7, 33.8, z),
            0.1,
        );
        for i in 0..8 {
            let out = radial(i, 8);
            let side = out.perp() * 0.55;
            let q = Vec2::from(p) + out * 3.12;
            let ring = [
                point(q - side, 17.),
                point(q + side, 17.),
                point(q + side, 21.6),
                point(q, 22.4),
                point(q - side, 21.6),
            ];
            face(s.m.part(DARK), &ring, point(out, 0.));
        }
    }
}

//! The Holy Trinity at Meteora: a small church of 1476 and the monks' rooms on the flat head of a pillar
//! of rock, which people reached in a net. `+x` runs along the rock, and `+z` is the side with the net.
use super::*;

const TOP: f32 = 112.;
const PILLAR: [Colour; 3] = [[134, 126, 116], [118, 112, 104], [152, 142, 128]];

pub(super) fn rock(s: &mut Site) {
    let now = s.phase.unwrap_or("now") == "now";
    s.block(SCRUB, [0., 0., 128., 108.], 0., 0.62);
    let ring = |l: f32, w: f32, bump: f32| -> Vec<Vec2> {
        (0..20)
            .map(|i| {
                let a = std::f32::consts::TAU * i as f32 / 20.;
                let k = 1. + bump * (3. * a + 0.7).sin() + 0.6 * bump * (5. * a).cos();
                Vec2::new(l * a.cos(), w * a.sin()) * k
            })
            .collect()
    };
    let rings = [
        (ring(52., 43., 0.07), 0.),
        (ring(42., 33., 0.08), 22.),
        (ring(37., 27., 0.07), 52.),
        (ring(38., 27., 0.05), 84.),
        (ring(34., 23., 0.04), 106.),
        (ring(31., 20., 0.03), TOP),
    ];
    let [a, b, c] = PILLAR;
    s.crag(&[a, b, c, a, b, c], &rings, 11., 0.025);
    s.polygon(GRASS, &ring(30., 19., 0.03), TOP - 0.5, TOP + 0.05);
    church(s);
    cells(s, now);
    net(s);
    if now {
        steps(s);
    }
    for (x, z, h) in [(22., -6., 9.), (-22., 7., 8.), (17., -10., 7.)] {
        s.cypress(Vec2::new(x, z), TOP, h);
    }
    for i in 0..12 {
        let a = std::f32::consts::TAU * i as f32 / 12.;
        let p = Vec2::new(58. * a.cos(), 49. * a.sin());
        tree(s, p, 6. + (i % 4) as f32, i);
    }
}

fn church(s: &mut Site) {
    let y = TOP;
    s.placed(Vec2::new(6., -5.), 0., |s| {
        s.with_finish(Finish::Stone, |s| {
            banded(s, [0., 0., 12., 7.], [y, y + 5.], 0.8);
            banded_apse(s, Vec2::new(6., 0.), 1.8, [y, y + 4.4], 0.8);
            // The wide porch of 1689.
            banded(s, [-9., 0., 6., 8.4], [y, y + 4.6], 0.8);
        });
        s.taper(TILES, [0., 0., 12.8, 7.8], y + 4.9, y + 6.3, [9., 2.]);
        s.steep(TILES, Vec2::new(6., 0.), [2.2, y + 4.3, y + 5.5], 10);
        s.taper(TILES, [-9., 0., 6.8, 9.2], y + 4.5, y + 5.9, [3., 5.]);
        byzantine_dome(
            s,
            [BRICKS, TILES],
            Vec2::new(1., 0.),
            1.6,
            [y + 5.4, y + 8.2],
        );
        byzantine_dome(
            s,
            [BRICKS, TILES],
            Vec2::new(-9., 0.),
            1.2,
            [y + 5., y + 6.9],
        );
        for side in [-1., 1.] {
            for u in [-3.6, 0., 3.] {
                let at = Vec3::new(u, y + 1.6, side * 3.56);
                s.light(PANE, at, Vec2::new(0., side), [0.7, 1.7], false);
            }
        }
    });
}

/// The rooms along the edge, with balconies over nothing at all.
fn cells(s: &mut Site, now: bool) {
    let y = TOP;
    let wing = |s: &mut Site, [x, z, l, w]: [f32; 4], high: f32, v: Vec2, wall: Colour| {
        // The outer walls start on ledges below the edge.
        s.block(wall, [x, z, l, w], y - 5., y + high);
        s.taper(
            TILES,
            [x, z, l + 1.2, w + 1.2],
            y + high - 0.1,
            y + high + 1.9,
            [(l - w).max(0.3), (w - l).max(0.3)],
        );
        let [long, half] = if v.x == 0. {
            [l, 0.5 * w]
        } else {
            [w, 0.5 * l]
        };
        let mid = Vec2::new(x, z) + v * (half + 0.05);
        let n = (long / 2.6) as usize;
        let side = v.perp() * (0.5 * long - 0.8);
        let rows: &[[f32; 2]] = if high > 6. {
            &[[y + 1.2, 1.3], [y + 4.3, 1.3]]
        } else {
            &[[y + 1.2, 1.3]]
        };
        panes(s, [mid - side, mid + side], v, rows, n, 0.9);
        if high > 6. {
            let part = v.perp() * 0.3 * long;
            balcony(s, [mid - part, mid + part], v, y + 3.5);
        }
    };
    wing(s, [-2., 12.6, 26., 6.4], 7., Vec2::Y, STONE);
    wing(s, [18., 7.6, 12., 6.], 4.4, Vec2::Y, STONE);
    if now {
        wing(s, [-21., -2., 7., 14.], 6.6, Vec2::NEG_X, LIME);
        wing(s, [-6., -14., 16., 5.4], 4.4, Vec2::NEG_Y, LIME);
    }
}

/// The tower with the winch, and the net on its rope half way up.
fn net(s: &mut Site) {
    let p = Vec2::new(12., 17.4);
    s.with_finish(Finish::Timber, |s| {
        s.block(WOOD, [p.x, p.y + 1.2, 4., 5.], TOP + 0.2, TOP + 0.6);
        for x in [-1.8, 1.8] {
            for z in [-1., 3.4] {
                s.block(WOOD, [p.x + x, p.y + z, 0.24, 0.24], TOP - 1., TOP + 4.);
            }
        }
    });
    s.taper(
        TILES,
        [p.x, p.y + 1.2, 5.2, 6.2],
        TOP + 3.9,
        TOP + 5.6,
        [0.3, 1.4],
    );
    let out = Vec3::new(p.x, 0., 34.);
    s.beam(
        WOOD,
        Vec3::new(p.x, TOP + 3., p.y + 1.),
        out + Vec3::Y * (TOP + 3.),
        0.2,
    );
    s.beam(ROPE, out + Vec3::Y * (TOP + 3.), out + Vec3::Y * 64., 0.05);
    let ways = 8;
    for i in 0..ways {
        let a = std::f32::consts::TAU * i as f32 / ways as f32;
        let v = point(Vec2::from_angle(a), 0.);
        let line = [(0., 64.), (0.75, 62.6), (0.85, 61.6), (0., 60.8)];
        for w in line.windows(2) {
            let [p, q] = [w[0], w[1]].map(|(r, y)| out + v * r + Vec3::Y * y);
            s.beam(ROPE, p, q, 0.04);
        }
    }
    s.figure([62, 56, 54], Vec2::new(out.x, out.z), 61., 1.4);
}

const ROPE: Colour = [170, 146, 104];

/// The steps of 1925, cut up the side in a long zigzag.
fn steps(s: &mut Site) {
    let line = [
        (-30., 40., 0.7),
        (-38., 27., 14.),
        (-14., 33., 30.),
        (-36., 23., 48.),
        (-14., 28., 66.),
        (-35., 19., 86.),
        (-19., 19., TOP),
    ];
    for w in line.windows(2) {
        let [a, b] = [w[0], w[1]].map(|(x, z, y)| Vec3::new(x, y, z));
        s.climb([176, 166, 148], a, b, 2., a.y - 3.);
    }
}

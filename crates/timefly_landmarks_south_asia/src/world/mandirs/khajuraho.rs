//! The western temples of Khajuraho, each on its own high platform. `+x` runs east.
use super::*;

const PLAN: Plan = Plan {
    mid: Vec2::new(111., 30.),
    yaw: 90.,
};

/// A temple on the survey: the middle of its platform, how far it is turned (degrees south of
/// east), the platform's length and width, and the temple's length, tower's width and height.
struct Temple {
    at: [f32; 2],
    turn: f32,
    base: [f32; 3],
    size: [f32; 3],
    /// Small shrines at the platform's corners.
    corners: bool,
    built: usize,
}

const TEMPLES: [Temple; 7] = [
    // Kandariya Mahadeva, Jagadambi and the little Mahadeva shrine between them.
    Temple {
        at: [-37., 4.4],
        turn: 11.,
        base: [43.6, 27.4, 3.6],
        size: [32., 15., 31.],
        corners: false,
        built: 2,
    },
    Temple {
        at: [-28.5, 44.3],
        turn: 12.,
        base: [35.4, 25.6, 3.],
        size: [23.4, 10., 19.],
        corners: false,
        built: 2,
    },
    // Chitragupta.
    Temple {
        at: [10.4, 154.8],
        turn: 9.1,
        base: [38.8, 25.6, 2.6],
        size: [23., 10., 18.],
        corners: false,
        built: 2,
    },
    // Lakshmana.
    Temple {
        at: [171.6, -86.],
        turn: 4.4,
        base: [37.6, 23., 3.],
        size: [27., 11.5, 25.],
        corners: true,
        built: 0,
    },
    // Vishvanatha.
    Temple {
        at: [239., 44.8],
        turn: 8.4,
        base: [46., 26.3, 3.],
        size: [27.5, 12., 25.],
        corners: true,
        built: 1,
    },
    // Parvati.
    Temple {
        at: [198.8, 26.4],
        turn: 2.6,
        base: [22., 16.2, 1.6],
        size: [12., 6.4, 11.],
        corners: false,
        built: 1,
    },
    // Matangeshvara is still prayed in and stands outside this park. Varaha's shrine is below.
    Temple {
        at: [226., -91.],
        turn: 4.,
        base: [13., 10.6, 1.2],
        size: [8., 4.4, 7.6],
        corners: false,
        built: 0,
    },
];

pub(super) fn park(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let stage = match phase {
        "first" => 0,
        "vishva" => 1,
        _ => 2,
    };
    let lost = phase == "lost";
    for t in &TEMPLES {
        if t.built > stage {
            continue;
        }
        let p = PLAN.at(t.at[0], t.at[1]);
        s.placed(p, t.turn.to_radians(), |s| temple(s, t, lost));
    }
    if stage > 0 {
        let p = PLAN.at(274., 39.5);
        s.placed(p, 0.17, bull_house);
    }
    if stage > 1 {
        let p = PLAN.at(-29.7, 24.2);
        s.placed(p, 0.2, |s| {
            s.block(SANDSTONE, [0., 0., 15., 14.8], 0., 3.2);
            s.pillared(SANDSTONE, [2., 0., 6., 5.], [3.2, 7.], [2, 2]);
            s.block(SANDSTONE, [-3.4, 0., 4.8, 5.6], 3.2, 7.4);
        });
    }
    if phase == "now" {
        // A ruler of Chhatarpur added a temple with a dome in the 1800s.
        let p = PLAN.at(233.7, -11.2);
        s.placed(p, 0.21, |s| {
            s.block(STUCCO, [0., 0., 32., 23.6], 0., 2.2);
            s.block(STUCCO, [0., 0., 17., 13.], 2.2, 8.);
            s.dome_on(STUCCO, [1.4, 0.], 8., 5., 5.);
            for side in [-1., 1.] {
                s.dome_on(STUCCO, [-6., side * 4.6], 8., 1.9, 2.4);
                s.dome_on(STUCCO, [6.6, side * 4.6], 8., 1.6, 2.2);
            }
        });
    }
    let n = if lost {
        s.steps(120, 84, 44)
    } else {
        s.steps(34, 24, 12)
    };
    s.forest([0., 0., 330., 270.], n, [6., 13.], |p| {
        let clear = TEMPLES.iter().all(|t| {
            let near = 0.62 * t.base[0] + 3.;
            p.distance(PLAN.at(t.at[0], t.at[1])) > near
        });
        let rest = [[274., 39.5], [233.7, -11.2], [-29.7, 24.2]];
        (clear && rest.iter().all(|r| p.distance(PLAN.at(r[0], r[1])) > 22.)).then_some(0.)
    });
}

/// A temple that looks along `+x`: its porch, halls under stepped roofs and the great tower grow
/// taller from front to back.
fn temple(s: &mut Site, t: &Temple, lost: bool) {
    let c = SANDSTONE;
    let [l, w, floor] = t.base;
    let [long, wide, top] = t.size;
    s.block(c, [0., 0., l, w], 0., floor);
    if s.near() {
        s.block(c, [0., 0., l + 0.7, w + 0.7], 0., 0.62);
        s.block(c, [0., 0., l + 0.5, w + 0.5], floor - 0.6, floor);
    }
    let foot = Vec3::new(0.5 * l + 0.9 * floor, 0., 0.);
    let head = Vec3::new(0.5 * l, floor, 0.);
    s.climb(c, foot, head, 0.24 * w, 0.);
    let sill = floor + 0.1 * top;
    let wall = floor + 0.36 * top;
    let tower = Vec2::new(-0.5 * long + 0.56 * wide, 0.);
    // A tall foot of mouldings under everything.
    s.taper(
        c,
        [0., 0., long, 0.62 * wide],
        floor,
        sill,
        [long - 1., 0.56 * wide],
    );
    s.taper(
        c,
        [tower.x, 0., 1.12 * wide, 1.12 * wide],
        floor,
        sill,
        [wide, wide],
    );
    s.block(c, [tower.x, 0., wide, wide], sill, wall);
    s.block(
        c,
        [tower.x, 0., 1.2 * wide, 0.44 * wide],
        sill,
        wall - 0.04 * top,
    );
    s.block(
        c,
        [tower.x, 0., 0.44 * wide, 1.2 * wide],
        sill,
        wall - 0.04 * top,
    );
    if s.near() {
        // Two or three bands of carved figures go round the walls.
        for y in [0.35, 0.68] {
            let y = sill + y * (wall - sill);
            s.block(c, [tower.x, 0., wide + 0.5, wide + 0.5], y, y + 0.35);
        }
        figures(s, c, tower, wide, [sill, wall]);
    }
    s.spire_of_spires(c, tower, wall, [wide, floor + top - wall]);
    halls(
        s,
        c,
        [tower.x + 0.5 * wide, 0.5 * long],
        wide,
        [sill, wall, top],
    );
    if t.corners {
        for (i, (x, z)) in [(1., 1.), (1., -1.), (-1., 1.), (-1., -1.)]
            .into_iter()
            .enumerate()
        {
            // Two of Vishvanatha's four are lost.
            if t.built == 1 && (i == 1 || i == 2) {
                continue;
            }
            let p = Vec2::new(x * (0.5 * l - 2.6), z * (0.5 * w - 2.6));
            s.block(c, [p.x, p.y, 4., 4.], floor, floor + 3.);
            s.curved_spire(c, p, floor + 3., [3.6, 5.4]);
        }
    }
    if lost {
        for i in 0..3 {
            let p = Vec2::new(0.3 * long - 3. * i as f32, 0.2 * wide * (i as f32 - 1.));
            s.taper(LEAF, [p.x, p.y, 2.6, 2.6], wall, wall + 2.4, [0.8, 0.8]);
        }
    }
}

/// Standing figures all along the two carved bands.
fn figures(s: &mut Site, c: Colour, p: Vec2, wide: f32, [lo, hi]: [f32; 2]) {
    if !s.full() || wide < 9. {
        return;
    }
    let h = 0.3 * (hi - lo);
    for y in [
        lo + 0.04 * (hi - lo),
        lo + 0.38 * (hi - lo),
        lo + 0.7 * (hi - lo),
    ] {
        for k in 0..4 {
            let out = radial(k, 4);
            for i in [-3., -2., 2., 3.] {
                let q = p + out * (0.5 * wide + 0.12) + out.perp() * i * 0.14 * wide;
                s.block(c, [q.x, q.y, 0.5, 0.5], y, y + 0.9 * h);
            }
        }
    }
}

/// The porch and two halls in front of the tower, from `x0` to `x1`.
fn halls(s: &mut Site, c: Colour, [x0, x1]: [f32; 2], wide: f32, [sill, wall, top]: [f32; 3]) {
    let long = x1 - x0;
    let parts = [[0.46, 0.95, 0.6], [0.3, 0.6, 0.42], [0.24, 0.42, 0.28]];
    let mut x = x0;
    for (i, [share, across, rise]) in parts.into_iter().enumerate() {
        let l = share * long;
        let w = across * wide;
        let at = [x + 0.5 * l, 0., l, w];
        let eaves = wall - 0.05 * top * i as f32;
        if i == 0 {
            s.block(c, at, sill, eaves);
            // Shaded balconies look out on either side.
            for side in [-1., 1.] {
                let z = side * 0.52 * w;
                s.block(
                    c,
                    [at[0], z, 0.7 * l, 0.24 * w],
                    sill - 0.6,
                    sill + 0.24 * (wall - sill),
                );
                s.block(SHADE, [at[0], z, 0.6 * l, 0.14 * w], sill, eaves - 0.6);
                s.block(c, [at[0], z, 0.8 * l, 0.26 * w], eaves - 0.6, eaves);
            }
        } else {
            for side in [-1., 1.] {
                let low = sill + 0.3 * (eaves - sill);
                s.block(c, [at[0], side * 0.42 * w, l, 0.16 * w], sill - 0.1, low);
                for u in [-0.36, 0.36] {
                    let p = Vec2::new(at[0] + u * l, side * 0.4 * w);
                    s.stone_pillar(c, p, [low, eaves], 0.09 * w);
                }
            }
            s.block(c, [at[0], 0., l + 0.3, w + 0.8], eaves - 0.4, eaves);
        }
        let n = s.steps(5, 4, 2);
        let hi = eaves + 0.56 * rise * top;
        for k in 0..n {
            let [a, b] = [k, k + 1].map(|j| j as f32 / n as f32);
            let shrink = |t: f32| 1. - 0.8 * t;
            let y = eaves + (hi - eaves) * a;
            let base = [at[0], 0., (l + 0.4) * shrink(a), (w + 0.4) * shrink(a)];
            let cap = [l * shrink(b), w * shrink(b)];
            s.taper(c, base, y, eaves + (hi - eaves) * b, cap);
        }
        s.wheel_and_pot(c, Vec2::new(at[0], 0.), hi, 0.07 * wide);
        x += l;
    }
    let foot = Vec3::new(x1 + 2.6, sill - 0.1 * top, 0.);
    s.climb(
        c,
        foot,
        Vec3::new(x1, sill, 0.),
        0.3 * wide,
        sill - 0.1 * top,
    );
}

fn bull_house(s: &mut Site) {
    let c = SANDSTONE;
    s.block(c, [0., 0., 17., 17.], 0., 2.4);
    s.pillared(c, [0., 0., 9.6, 9.6], [3.2, 7.4], [4, 4]);
    s.taper(c, [0., 0., 10., 10.], 7.4, 11.4, [1.6, 1.6]);
    s.wheel_and_pot(c, Vec2::ZERO, 11.4, 0.7);
    s.bull(c, Vec2::ZERO, Vec2::NEG_X, 3.2, 2.2);
}

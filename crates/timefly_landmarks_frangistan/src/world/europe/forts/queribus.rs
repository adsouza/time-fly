//! Quéribus: three small walled yards one above the other on a finger of rock, 728 m up, and at the top a
//! keep whose vaults all spring from one round pillar. `+x` is east, the low end; the fly can go in.
use super::*;

const ROCK: Colour = [196, 188, 166];
const SHADE: Colour = [160, 152, 130];
const STONE: Colour = [206, 192, 158];
const WORN: Colour = [184, 170, 138];
const SCRUB: Colour = [116, 128, 80];
/// The top of the crag under each yard, from the low one to the keep's.
const YARDS: [f32; 3] = [13., 18., 23.];
/// The keep's middle, its half length and width, and how thick its walls are.
const KEEP: Vec2 = Vec2::new(-21., 0.);
const HALF: Vec2 = Vec2::new(8.6, 8.);
const THICK: f32 = 2.;
const HALL: f32 = 9.5;

pub(super) fn castle(s: &mut Site) {
    let ruined = s.phase == Some("ruin");
    crag(s);
    s.with_finish(Finish::Stone, |s| {
        yard(
            s,
            [19., 1., 24., 15.],
            YARDS[0],
            if ruined { 3.2 } else { 5.6 },
            ruined,
        );
        yard(
            s,
            [0., 0., 18., 16.],
            YARDS[1],
            if ruined { 3.4 } else { 6.2 },
            ruined,
        );
        keep(s, ruined);
        rooms(s, ruined);
        stairs(s);
    });
}

/// The finger of rock: slabs that stand on end, each narrower than the one below.
fn crag(s: &mut Site) {
    let ring = |grow: f32, seed: f32| -> Vec<Vec2> {
        let n = 22;
        (0..n)
            .map(|k| {
                let v = radial(k, n);
                let wild = 1. + 0.1 * (k as f32 * 2.4 + seed).sin() + 0.05 * (k as f32 * 5.1).cos();
                Vec2::new(v.x * (35. + grow), v.y * (11.5 + grow)) * wild
            })
            .collect()
    };
    for (i, (grow, lo, hi)) in [
        (12., -14., 3.),
        (8.5, 2.8, 7.),
        (4.5, 6.8, 10.4),
        (1.4, 10.2, YARDS[0]),
    ]
    .into_iter()
    .enumerate()
    {
        let c = if i % 2 == 0 { SHADE } else { ROCK };
        s.polygon(c, &ring(grow, i as f32), lo, hi);
    }
    s.taper(
        ROCK,
        [-10., 0., 40., 21.],
        YARDS[0] - 0.4,
        YARDS[1],
        [37., 18.],
    );
    s.taper(
        ROCK,
        [-21., 0., 21., 20.],
        YARDS[1] - 0.4,
        YARDS[2],
        [18.6, 17.4],
    );
    // Blades of rock up the sides, and bushes on the ledges.
    for i in 0..s.steps(34, 20, 10) {
        let v = Vec2::from_angle(TAU * i as f32 / 34. * if s.full() { 1. } else { 1.7 });
        let far = 2. + 4. * ((i * 7 % 5) as f32) / 4.;
        let p = Vec2::new(v.x * (35. + far), v.y * (11. + far));
        let high = 5.4 + 7. * ((i * 5 % 7) as f32) / 6.;
        s.taper(
            if i % 3 == 0 { SHADE } else { ROCK },
            [p.x, p.y, 6.4, 3.6],
            -6.,
            high,
            [1.4, 0.8],
        );
        if s.near() && i % 3 == 1 {
            let q = p * 1.12;
            s.post(SCRUB, q, &[(1.5, 1.8), (1.8, 3.2), (0., 4.6)], 6);
        }
    }
}

/// A wall round a yard, with a gate in its east end.
fn yard(s: &mut Site, [x, z, l, w]: [f32; 4], foot: f32, high: f32, ruined: bool) {
    let top = foot + high;
    for side in [-1., 1.] {
        let n = 4;
        for k in 0..n {
            let u = x + l * ((k as f32 + 0.5) / n as f32 - 0.5);
            let gone = if ruined {
                [0., 1.4, 0.5, 2.2][(k + usize::from(side > 0.)) % 4]
            } else {
                0.
            };
            s.block(
                STONE,
                [u, z + side * 0.5 * w, l / n as f32, 1.3],
                foot - 3.,
                top - gone,
            );
        }
        s.block(
            STONE,
            [x + 0.5 * l, z + side * (0.25 * w + 0.7), 1.3, 0.5 * w - 1.4],
            foot - 3.,
            top,
        );
        if s.near() && !ruined {
            for k in 0..8 {
                let u = x + l * ((k as f32 + 0.5) / 8. - 0.5);
                s.block(
                    WORN,
                    [u, z + side * 0.5 * w, 1.2, 1.3],
                    top - 0.1,
                    top + 0.9,
                );
            }
            for k in 0..3 {
                let at = Vec3::new(
                    x + l * (k as f32 - 1.) * 0.3,
                    foot + 2.,
                    z + side * (0.5 * w + 0.65),
                );
                s.light(DARK, at, Vec2::new(0., side), [0.24, 1.5], false);
            }
        }
    }
    s.block(STONE, [x + 0.5 * l, z, 1.3, 2.9], foot + 2.9, top);
}

/// The keep: thick walls with many corners, one tall room, and one pillar like a palm in it.
fn keep(s: &mut Site, ruined: bool) {
    let y = YARDS[2];
    let top = y + if ruined { 12.4 } else { 15. };
    let (a, b) = (HALF.x, HALF.y);
    for side in [-1., 1.] {
        // Along x, with a tall window to the south.
        if side > 0. {
            for (x, l) in [(-0.5 * (a + 1.3), a - 1.3), (0.5 * (a + 1.3), a - 1.3)] {
                s.block(STONE, [KEEP.x + x, b - 1., l, THICK], y - 2., top);
            }
            s.block(STONE, [KEEP.x, b - 1., 2.6, THICK], y - 2., y + 3.);
            s.block(STONE, [KEEP.x, b - 1., 2.6, THICK], y + 7.4, top);
            s.block(WORN, [KEEP.x, b - 0.6, 0.3, 0.3], y + 3., y + 7.4);
            s.block(WORN, [KEEP.x, b - 0.6, 2.6, 0.3], y + 5.4, y + 5.7);
        } else {
            s.block(STONE, [KEEP.x, 1. - b, 2. * a, THICK], y - 2., top);
        }
        s.block(
            STONE,
            [KEEP.x + a - 1., side * (0.5 * b + 0.15), THICK, b - 1.9],
            y - 2.,
            top,
        );
    }
    s.block(STONE, [KEEP.x + a - 1., 0., THICK, 2.4], y + 3.2, top);
    s.block(
        STONE,
        [KEEP.x + 1. - a, 0., THICK, 2. * b - 4.],
        y - 2.,
        top,
    );
    // The blind side is a wedge that turns stones away.
    let nose = [
        Vec2::new(KEEP.x - a + 0.2, -b),
        Vec2::new(KEEP.x - a - 3.4, -2.),
        Vec2::new(KEEP.x - a - 3.4, 2.),
        Vec2::new(KEEP.x - a + 0.2, b),
    ];
    s.polygon(STONE, &nose, y - 5., top);
    s.block(
        WORN,
        [KEEP.x, 0., 2. * a - 4., 2. * b - 4.],
        y - 0.4,
        y + 0.1,
    );
    vaults(s, y);
    s.block(
        STONE,
        [KEEP.x, 0., 2. * a - 3.8, 2. * b - 3.8],
        y + HALL + 0.5,
        y + HALL + 1.3,
    );
    // A round stair in the corner goes on above the roof.
    let p = KEEP + Vec2::new(a - 1.6, -b + 1.2);
    s.post(
        STONE,
        p,
        &[(1.9, y - 2.), (1.9, top + if ruined { 0.6 } else { 2.6 })],
        s.steps(12, 8, 6),
    );
    if s.near() && !ruined {
        for k in 0..6 {
            for side in [-1., 1.] {
                s.block(
                    WORN,
                    [KEEP.x - a + 1.5 + 2.8 * k as f32, side * (b - 0.5), 1.4, 1.],
                    top - 0.1,
                    top + 1.,
                );
            }
        }
    }
    for (x, z, out) in [
        (-3., b, Vec2::Y),
        (4.6, b, Vec2::Y),
        (-4., -b, Vec2::NEG_Y),
        (3., -b, Vec2::NEG_Y),
    ] {
        s.light(
            DARK,
            Vec3::new(KEEP.x + x, y + 2., z),
            out,
            [0.3, 1.8],
            false,
        );
    }
}

/// Eight ribs spread from the pillar's head to the walls, and four webs of stone between them.
fn vaults(s: &mut Site, y: f32) {
    let p = KEEP;
    s.post(
        WORN,
        p,
        &[
            (1.3, y),
            (1.3, y + 0.6),
            (0.85, y + 0.8),
            (0.85, y + 4.6),
            (1.15, y + 5.1),
            (0.9, y + 5.3),
        ],
        s.steps(14, 10, 6),
    );
    if !s.near() {
        return;
    }
    let (a, b) = (HALF.x - THICK, HALF.y - THICK);
    let n = 5;
    let arc = |out: Vec2, t: f32| point(p + out * t, y + 5. + (HALL - 5.) * (t * PI * 0.5).sin());
    for sx in [-1., 1.] {
        for sz in [-1., 1.] {
            for i in 0..n {
                let [t, u] = [i, i + 1].map(|k| k as f32 / n as f32);
                let (ox, oz) = (Vec2::new(sx * a, 0.), Vec2::new(0., sz * b));
                let corner = ox + oz;
                for [one, two] in [[ox, corner], [corner, oz]] {
                    let quad = [arc(one, t), arc(one, u), arc(two, u), arc(two, t)];
                    face(s.m.part(STONE), &quad, Vec3::NEG_Y);
                }
                s.beam(WORN, arc(corner, t), arc(corner, u), 0.17);
            }
        }
    }
    for out in [Vec2::X * a, Vec2::NEG_X * a, Vec2::Y * b, Vec2::NEG_Y * b] {
        for i in 0..n {
            s.beam(
                WORN,
                arc(out, i as f32 / n as f32),
                arc(out, (i + 1) as f32 / n as f32),
                0.17,
            );
        }
    }
    s.m.light_in(
        Vec3::new(1.0, 0.86, 0.64) * 0.6,
        point(p + Vec2::new(3., 3.), y + 4.),
        11.,
        [
            point(p - Vec2::new(a, b), y),
            point(p + Vec2::new(a, b), y + HALL),
        ],
    );
}

/// The lord's rooms and the store, against the north wall of the yards.
fn rooms(s: &mut Site, ruined: bool) {
    for (plan, y, high) in [
        ([0., -4.6, 13., 5.6], YARDS[1], 5.),
        ([20., -3.4, 15., 5.], YARDS[0], 4.2),
    ] {
        let [x, z, l, w] = plan;
        s.block(WORN, plan, y - 1., y + if ruined { 1.4 } else { high });
        if !ruined {
            let roof = [172, 104, 74];
            s.taper(
                roof,
                [x, z, l + 0.4, w + 0.4],
                y + high,
                y + high + 1.7,
                [l + 0.4, 0.3],
            );
            for k in 0..3 {
                s.light(
                    DARK,
                    Vec3::new(x + 3.6 * (k as f32 - 1.), y + 1.4, z + 0.5 * w),
                    Vec2::Y,
                    [0.8, 1.3],
                    false,
                );
            }
        }
    }
}

/// Stairs from the path up to the keep's door.
fn stairs(s: &mut Site) {
    let n = s.steps(12, 8, 3);
    for (from, to, lo, hi) in [
        (42., 32., 8., YARDS[0]),
        (15., 7.6, YARDS[0], YARDS[1]),
        (-5., -10.4, YARDS[1], YARDS[2]),
    ] {
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32;
            let y = lo + (hi - lo) * (i + 1) as f32 / n as f32;
            s.block(
                WORN,
                [from + (to - from) * t, 0., (from - to) / n as f32, 2.2],
                lo - 2.,
                y,
            );
        }
    }
}

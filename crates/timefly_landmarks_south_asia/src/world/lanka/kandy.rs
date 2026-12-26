//! The Temple of the Tooth at Kandy: a two-storeyed timber shrine in a court of white walls, with
//! the king's octagon on its corner over the moat, and his open audience hall beside it. `+x` runs
//! east.
use super::*;

const PLAN: Plan = Plan {
    mid: Vec2::new(-5., 7.),
    yaw: 90.,
};
const FLOOR: f32 = 0.7;
const HALL: f32 = 3.4;
const RED: Colour = [148, 62, 48];

pub(super) fn temple(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(TURF, [0., 0., 86., 120.], 0., FLOOR);
    court(s, phase);
    shrine(s, phase == "now");
    if phase == "shrine" {
        let at = PLAN.span([-27., 36.], [-22., 27.]);
        let door = [[3., 2.6], [0., 0.], [0., 0.], [0., 0.]];
        s.room(LIME, at, 0.9, [FLOOR, FLOOR + 3.], door);
        for (i, (e, n)) in [
            (-38., -40.),
            (-36., 48.),
            (24., -42.),
            (26., 54.),
            (-4., 48.),
        ]
        .into_iter()
        .enumerate()
        {
            s.tree(PLAN.at(e, n), FLOOR - 0.2, 7. + 3. * spread(i));
        }
        return;
    }
    moat(s);
    octagon(s);
    audience_hall(s);
    if phase == "now" {
        let at = PLAN.span([14., 34.], [-50., -26.]);
        s.block(LIME, at, FLOOR, FLOOR + 6.4);
        s.hip_roof(TILE, [at[0], at[1], 21.6, 25.6], FLOOR + 6.3, 4.);
    }
    for (i, (e, n)) in [
        (-14., -40.),
        (2., -38.),
        (-22., 46.),
        (-14., 58.),
        (2., 50.),
        (32., 58.),
    ]
    .into_iter()
    .enumerate()
    {
        palm(s, PLAN.at(e, n), FLOOR, 9. + 3. * spread(i));
    }
}

/// The ranges of rooms round the court: white below, tiled above, with the gate in the west.
fn court(s: &mut Site, phase: &str) {
    if phase == "shrine" {
        return;
    }
    let [w, e, lo, hi] = [-26., 34., -19., 24.];
    let y = [FLOOR, FLOOR + HALL];
    s.block(
        GNEISS,
        PLAN.span([w, e], [lo, hi]),
        FLOOR - 0.1,
        FLOOR + 0.5,
    );
    let ranges = [
        ([w, e], [hi - 8., hi]),
        ([w, e], [lo, lo + 8.]),
        ([e - 9., e], [lo + 8., hi - 8.]),
    ];
    for (i, (a, b)) in ranges.into_iter().enumerate() {
        let at = PLAN.span(a, b);
        s.block(LIME, at, y[0], y[1] + HALL);
        let roof = [at[0], at[1], at[2] + 1.6, at[3] + 1.6];
        s.hip_roof(TILE, roof, y[1] + HALL - 0.1, 3.4);
        if i < 2 {
            // Red-railed galleries look into the court.
            let side = if i == 0 { 1. } else { -1. };
            let z = at[1] + side * (0.5 * at[3] + 0.06);
            for k in 0..s.steps(16, 10, 5) {
                let x = at[0] - 26. + 52. * k as f32 / (s.steps(16, 10, 5) - 1) as f32;
                let foot = Vec3::new(x, y[1] + 0.8, z - side * 0.06);
                let line = arch(1.5, 2., false, 3);
                s.relief(SHADE, foot, Vec2::Y * side, &line, 0.1);
            }
        }
    }
    // The west range, with the great door through its middle, up a stair over the moat.
    let mid = 2.5;
    for b in [[lo + 8., mid - 2.], [mid + 2., hi - 8.]] {
        s.block(LIME, PLAN.span([w, w + 9.], b), y[0], y[1] + HALL);
    }
    let over = PLAN.span([w, w + 9.], [mid - 2., mid + 2.]);
    s.block(LIME, over, FLOOR + 5., y[1] + HALL);
    s.block(GNEISS, over, FLOOR, FLOOR + 0.6);
    let at = PLAN.span([w - 0.6, w + 9.6], [lo + 7., hi - 7.]);
    s.hip_roof(TILE, at, y[1] + HALL - 0.1, 3.6);
    let door = PLAN.at(w - 3., mid);
    s.climb(
        GNEISS,
        point(door - Vec2::X * 2., FLOOR + 0.05),
        point(door + Vec2::X * 3., FLOOR + 0.6),
        5.,
        FLOOR,
    );
    for side in [-1., 1.] {
        s.elephant(
            GNEISS,
            door + Vec2::new(1.4, side * 4.),
            Vec2::NEG_X,
            FLOOR,
            1.7,
        );
    }
}

/// The house of the tooth: stone below, painted timber above, under two broad roofs.
fn shrine(s: &mut Site, canopy: bool) {
    let [x, z, l, w] = PLAN.span([-4., 14.], [-4.5, 7.5]);
    let lo = FLOOR + 0.5;
    s.block(GNEISS, [x, z, l + 3., w + 3.], FLOOR - 0.1, lo + 0.5);
    let door = [[1.8, 2.5], [0., 0.], [0., 0.], [0., 0.]];
    let base = lo + 0.5;
    s.room(LIME, [x, z, l, w], 1., [base, base + 3.8], door);
    s.block(RED, [x, z, l + 2.6, w + 2.6], base + 3.8, base + 4.2);
    s.block(LIME, [x, z, l - 3., w - 3.], base + 4.2, base + 7.6);
    // Pillars carry the upper floor's gallery.
    for i in 0..7 {
        for side in [-1., 1.] {
            let u = x + (l + 1.8) * (i as f32 / 6. - 0.5);
            let v = z + side * 0.5 * (w + 1.8);
            for y in [[base, base + 3.8], [base + 4.2, base + 7.2]] {
                s.block(RED, [u, v, 0.34, 0.34], y[0], y[1]);
            }
        }
    }
    s.block(RED, [x, z, l + 2.4, w + 2.4], base + 7.2, base + 7.6);
    let eaves = base + 7.5;
    // The roof kicks out at its foot, as Kandyan roofs do.
    s.taper(
        TILE,
        [x, z, l + 5.4, w + 5.4],
        eaves,
        eaves + 1.2,
        [l + 1.4, w + 1.4],
    );
    s.hip_roof(TILE, [x, z, l + 1.4, w + 1.4], eaves + 1.2, 5.2);
    for side in [-1., 1.] {
        let u = x + side * 0.12 * l;
        s.post(
            GOLD,
            Vec2::new(u, z),
            &[(0.3, eaves + 6.2), (0.05, eaves + 7.8)],
            6,
        );
    }
    // In the lower room, tusks beside the door to the inner chamber.
    s.block(GOLD, [x + 3., z, 0.4, 3.], base, base + 2.8);
    for side in [-1., 1.] {
        let a = Vec3::new(x + 1.6, base, z + side * 2.4);
        s.rod(LIME, a, a + Vec3::new(-0.4, 2.4, -0.7 * side), 0.1);
    }
    if !canopy {
        return;
    }
    // The gilded roof of 1987 over it all.
    let top = eaves + 7.4;
    for (i, k) in [
        (-1., -1.),
        (-1., 1.),
        (1., -1.),
        (1., 1.),
        (0., -1.),
        (0., 1.),
    ] {
        let q = Vec2::new(x + i * 0.5 * (l + 6.6), z + k * 0.5 * (w + 6.6));
        s.beam(LIME, point(q, FLOOR), point(q, top + 0.2), 0.32);
    }
    s.taper(
        GOLD,
        [x, z, l + 10., w + 10.],
        top,
        top + 1.3,
        [l + 5., w + 5.],
    );
    s.hip_roof(GOLD, [x, z, l + 5., w + 5.], top + 1.3, 5.2);
    s.post(
        GOLD,
        Vec2::new(x, z),
        &[(0.4, top + 6.2), (0.06, top + 8.4)],
        8,
    );
}

/// The Pattirippuwa: eight sides, two storeys, a gallery and a tall pointed roof.
fn octagon(s: &mut Site) {
    let p = PLAN.at(-29.8, -13.);
    let ring = |r: f32| -> Vec<Vec2> {
        (0..8)
            .map(|i| Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.) * r)
            .collect()
    };
    s.placed(p, 0., |s| {
        s.polygon(GNEISS, &ring(7.6), -0.2, FLOOR + 0.6);
        s.polygon(LIME, &ring(7.), FLOOR + 0.6, FLOOR + 4.4);
        s.polygon(LIME, &ring(7.6), FLOOR + 4.4, FLOOR + 4.8);
        s.polygon(LIME, &ring(5.2), FLOOR + 4.8, FLOOR + 8.4);
        for q in ring(7.) {
            s.block(LIME, [q.x, q.y, 0.42, 0.42], FLOOR + 4.8, FLOOR + 8.2);
        }
        for i in 0..8 {
            let way = radial(i, 8);
            let gap = 7. * (TAU / 16.).cos();
            for (y, r) in [(FLOOR + 1.2, gap), (FLOOR + 5.2, 5.2 * (TAU / 16.).cos())] {
                let line = arch(1.4, 2.5, false, s.steps(5, 3, 2));
                s.relief(SHADE, point(way * r, y), way, &line, 0.1);
            }
        }
        let y = FLOOR + 8.2;
        let roof = [(8.7, y), (6.4, y + 1.1), (0.5, y + 6.4), (0., y + 6.6)];
        s.post(TILE, Vec2::ZERO, &roof, 8);
        s.post(GOLD, Vec2::ZERO, &[(0.3, y + 6.3), (0.05, y + 8.1)], 6);
    });
}

/// The moat between the temple and the great square, with the wave-topped wall along it.
fn moat(s: &mut Site) {
    let line = [
        [-47., 66.],
        [-44.5, 18.],
        [-43.5, 13.],
        [-43.5, -4.],
        [-47., -8.],
        [-46., -18.],
        [-42., -23.],
        [-42., -46.],
    ];
    s.block(
        WATER,
        PLAN.span([-47.5, -33.], [-46., 66.]),
        0.,
        FLOOR + 0.12,
    );
    let walls = |s: &mut Site, line: &[[f32; 2]]| {
        for w in line.windows(2) {
            let ends = [PLAN.at(w[0][0], w[0][1]), PLAN.at(w[1][0], w[1][1])];
            waves(s, ends);
        }
    };
    walls(s, &line[..2]);
    walls(s, &line[2..]);
    walls(s, &[[-33., 66.], [-33., 20.]]);
    walls(s, &[[-33., 11.], [-33., -5.]]);
    walls(s, &[[-33., -21.], [-32., -46.], [34., -51.]]);
    // The bridge to the gate.
    let at = PLAN.span([-45., -31.], [12.4, 18.4]);
    s.block(GNEISS, at, 0.2, FLOOR + 0.5);
    for (e, n) in [(-32., 11.4), (-32., 19.4)] {
        let p = PLAN.at(e, n);
        s.block(LIME, [p.x, p.y, 1.6, 1.6], FLOOR, FLOOR + 4.2);
        s.taper(
            LIME,
            [p.x, p.y, 2., 2.],
            FLOOR + 4.2,
            FLOOR + 5.4,
            [0.3, 0.3],
        );
    }
}

/// A low wall pierced for lamps, whose top rises and falls like waves.
fn waves(s: &mut Site, [a, b]: [Vec2; 2]) {
    s.strip(LIME, [a, b], [0., FLOOR + 1.3], 0.6);
    let long = a.distance(b);
    let gap = if s.near() { 2.4 } else { 6. };
    let n = (long / gap) as usize;
    let along = (b - a) / long;
    s.placed(a, along.to_angle(), |s| {
        for i in 0..n {
            let x = long * (i as f32 + 0.5) / n as f32;
            let part = s.m.part(LIME);
            let r = 0.42 * gap;
            let y = FLOOR + 1.3;
            for (l, h) in [(r, 0.34), (0.6 * r, 0.62)] {
                part.cuboid(
                    Vec3::new(x, y + 0.5 * h - 0.02, 0.),
                    Vec3::new(2. * l, h, 0.5),
                    Quat::IDENTITY,
                );
            }
            if s.full() {
                for (y, side) in [(FLOOR + 0.7, 1.), (FLOOR + 0.7, -1.)] {
                    let hole = [Vec2::new(-0.3, 0.), Vec2::new(0.3, 0.), Vec2::new(0., 0.5)];
                    s.relief(
                        SHADE,
                        Vec3::new(x, y, 0.3 * side),
                        Vec2::Y * side,
                        &hole,
                        0.04,
                    );
                }
            }
        }
    });
}

/// Magul Maduwa: a roof on two ranks of carved pillars, open on every side.
fn audience_hall(s: &mut Site) {
    let [x, z, l, w] = PLAN.span([13., 24.], [27., 64.]);
    let lo = FLOOR + 0.7;
    s.block(GNEISS, [x, z, l + 1., w], FLOOR - 0.1, lo);
    for i in 0..12 {
        for u in [-0.42, -0.2, 0.2, 0.42] {
            let q = [
                x + u * l,
                z + w * ((i as f32 + 0.5) / 12. - 0.5),
                0.42,
                0.42,
            ];
            s.block(RED, q, lo, lo + 4.2);
            if s.near() {
                s.block(RED, [q[0], q[1], 0.7, 0.7], lo + 1.6, lo + 1.9);
                s.block(RED, [q[0], q[1], 1.3, 0.5], lo + 3.8, lo + 4.2);
            }
        }
    }
    s.block(RED, [x, z, l, w], lo + 4.2, lo + 4.5);
    s.taper(
        TILE,
        [x, z, l + 2.4, w + 1.6],
        lo + 4.4,
        lo + 5.4,
        [l - 0.6, w - 1.6],
    );
    s.hip_roof(TILE, [x, z, l - 0.6, w - 1.6], lo + 5.4, 4.2);
}

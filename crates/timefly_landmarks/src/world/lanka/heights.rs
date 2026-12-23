//! Two places in the hills of Sri Lanka: the summit of Adam's Peak, with a footprint in its rock,
//! and one of the giant trees of Sinharaja. `+x` runs east.
use super::*;

const PEAK: Plan = Plan {
    mid: Vec2::new(2., -26.),
    yaw: 90.,
};
const ROCK: Colour = [122, 114, 104];
const PLASTER: Colour = [226, 218, 200];
const PAVING: Colour = [172, 164, 150];
const BLUE: Colour = [86, 130, 158];
/// The summit's flat top over the shoulder where the pilgrims' houses stand.
const TOP: f32 = 7.;

pub(super) fn peak(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let p = PEAK;
    s.block(
        if phase == "now" { PAVING } else { ROCK },
        p.span([-22., 26.], [-60., 8.]),
        0.,
        0.66,
    );
    // The rock that carries the shrine.
    let crag: Vec<_> = [[-9., -9.], [0., 6.], [14., -16.], [2., -27.]]
        .map(|q: [f32; 2]| p.at(q[0], q[1]))
        .into();
    let mid = p.at(1.8, -11.5);
    let wide: Vec<_> = crag.iter().map(|&q| mid + (q - mid) * 1.25).collect();
    for i in 0..4 {
        let k = 1.25 - 0.06 * i as f32;
        let line: Vec<_> = crag.iter().map(|&q| mid + (q - mid) * k).collect();
        let y = TOP / 4. * i as f32;
        s.polygon(ROCK, &line, y, y + TOP / 4.);
    }
    let print = p.at(0., -9.);
    // The footprint itself, 1.8 m long, in the highest rock.
    s.block(ROCK, [print.x, print.y, 3.6, 2.6], TOP, TOP + 0.9);
    let foot = [
        Vec2::new(-0.9, -0.3),
        Vec2::new(0.9, -0.42),
        Vec2::new(0.95, 0.4),
        Vec2::new(-0.9, 0.3),
    ];
    s.placed(print, 0.3, |s| {
        s.polygon(SHADE, &foot, TOP + 0.9, TOP + 0.92)
    });
    // The last flight up from the south.
    let head = p.at(1.6, -27.4);
    s.climb(
        ROCK,
        point(head + Vec2::Y * 11., 0.66),
        point(head, TOP),
        3.,
        0.6,
    );
    if phase == "old" {
        old_top(s, &crag, mid, print);
    } else {
        new_top(s, &wide, mid, print);
    }
}

/// A wall to keep pilgrims from the edge, a small roof held down with chains, and a bell.
fn old_top(s: &mut Site, crag: &[Vec2], mid: Vec2, print: Vec2) {
    for i in 0..4 {
        let [a, b] = [crag[i], crag[(i + 1) % 4]].map(|q| mid + (q - mid) * 1.04);
        let b = if i == 2 { a.lerp(b, 0.72) } else { b };
        s.strip(ROCK, [a, b], [TOP - 0.2, TOP + 1.4], 0.6);
    }
    for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
        let q = print + Vec2::new(2.2 * x, 1.8 * z);
        s.block(TIMBER, [q.x, q.y, 0.24, 0.24], TOP, TOP + 2.9);
        // Chains to the rock, against the wind.
        let away = print + Vec2::new(4.4 * x, 3.4 * z);
        s.beam(IRON, point(q, TOP + 2.8), point(away, TOP + 0.1), 0.06);
    }
    s.hip_roof(TILE, [print.x, print.y, 6.2, 5.2], TOP + 2.8, 1.9);
    bell(s, mid + Vec2::new(5., 1.));
    for i in 0..s.steps(9, 7, 5) {
        // Red rhododendrons lean toward the shrine, as people say.
        let q = PEAK.at(-16. + 4.6 * i as f32, -52. + 6. * spread(i));
        s.tree(q, 0.4, 3. + 1.4 * spread(i));
        s.post(BLOOM, q + Vec2::X * 0.3, &[(0.5, 3.), (0., 4.)], 5);
    }
}

const IRON: Colour = [72, 70, 68];
const BLOOM: Colour = [186, 52, 58];

fn bell(s: &mut Site, p: Vec2) {
    for side in [-1., 1.] {
        s.block(TIMBER, [p.x + 0.8 * side, p.y, 0.22, 0.22], TOP, TOP + 2.6);
    }
    s.block(TIMBER, [p.x, p.y, 2.2, 0.26], TOP + 2.5, TOP + 2.75);
    let line = [(0.45, 1.6), (0.32, 2.), (0.24, 2.4), (0.1, 2.52)].map(|(r, y)| (r, TOP + y));
    s.post(GOLD, p, &line, s.steps(10, 7, 5));
}

/// The concrete platform of today, with the shrine, a rail and rest houses on the shoulder.
fn new_top(s: &mut Site, wide: &[Vec2], mid: Vec2, print: Vec2) {
    s.polygon(PLASTER, wide, TOP - 0.5, TOP + 0.02);
    for i in 0..4 {
        let (a, mut b) = (wide[i], wide[(i + 1) % 4]);
        if i == 2 {
            // A gap at the head of the stair.
            b = a.lerp(b, 0.72);
        }
        s.strip(BLUE, [a, b], [TOP - 0.4, TOP + 1.2], 0.35);
    }
    // The shrine over the footprint: a room with doors on two sides and a pointed roof.
    let at = [print.x, print.y, 6.4, 5.4];
    s.room(
        PLASTER,
        at,
        0.4,
        [TOP, TOP + 3.4],
        [[0., 0.], [1.5, 2.4], [0., 0.], [1.5, 2.4]],
    );
    s.taper(
        TILE,
        [print.x, print.y, 8.6, 7.6],
        TOP + 3.3,
        TOP + 4.2,
        [5.4, 4.6],
    );
    s.taper(
        TILE,
        [print.x, print.y, 5.4, 4.6],
        TOP + 4.2,
        TOP + 6.6,
        [0.3, 0.3],
    );
    s.post(GOLD, print, &[(0.2, TOP + 6.5), (0.04, TOP + 7.8)], 6);
    bell(s, mid + Vec2::new(6., 1.4));
    // Rest houses below, stepped down the shoulder.
    let p = PEAK;
    for (i, (e, n, l, w)) in [
        (-9., -36., 9., 8.),
        (18., -32., 9., 5.6),
        (-14., -48., 11., 7.),
        (14., -48., 11., 6.4),
        (2., -56., 10., 5.),
    ]
    .into_iter()
    .enumerate()
    {
        let q = p.at(e, n);
        let h = 3.2 + 2.6 * (i % 2) as f32;
        s.block(PLASTER, [q.x, q.y, l, w], 0.6, 0.6 + h);
        s.taper(
            TIN,
            [q.x, q.y, l + 1., w + 1.],
            0.5 + h,
            1.7 + h,
            [l + 0.6, 0.3],
        );
        if s.near() {
            for k in 0..3 {
                let at = Vec3::new(q.x + 0.3 * l * (k as f32 - 1.), 1.6, q.y + 0.5 * w);
                let line = [
                    Vec2::new(-0.5, 0.),
                    Vec2::new(0.5, 0.),
                    Vec2::new(0.5, 1.1),
                    Vec2::new(-0.5, 1.1),
                ];
                s.relief(BLUE, at, Vec2::Y, &line, 0.08);
            }
        }
    }
    // Lamps for those who climb by night.
    for k in 0..3 {
        let q = p.at(4.4, -29. - 6. * k as f32);
        s.beam(IRON, point(q, 0.6), point(q, 7.), 0.07);
        s.block(LIME, [q.x, q.y, 0.5, 0.3], 6.9, 7.1);
    }
}

const TIN: Colour = [140, 74, 62];

/// How far the giant tree's ground reaches.
const GROVE: f32 = 60.;
const BARK: Colour = [128, 112, 94];

pub(super) fn forest_giant(s: &mut Site) {
    let now = s.phase != Some("old");
    s.block(MOSS, [0., 0., GROVE, GROVE], 0., 0.66);
    giant(s, Vec2::ZERO, 45., 1.5);
    // Its neighbours, straight trunks with small crowns high up.
    for i in 0..s.steps(34, 26, 18) {
        let p = Vec2::from_angle(2.4 * i as f32) * (8. + 22. * ((i as f32 + 1.) / 35.).sqrt());
        if now && (p.y - 11.).abs() < 3. {
            continue;
        }
        let p = p.clamp(Vec2::splat(-26.), Vec2::splat(26.));
        giant(s, p, 21. + 11. * spread(i), 0.34 + 0.2 * spread(i + 9));
    }
    // Ferns and small palms in the half-dark.
    for i in 0..s.steps(60, 34, 10) {
        let p =
            Vec2::from_angle(2.4 * i as f32 + 1.) * (4. + 23. * ((i as f32 + 0.5) / 60.).sqrt());
        if now && (p.y - 11.).abs() < 2.6 {
            continue;
        }
        fern(s, p, 1. + 1.2 * spread(i));
    }
    birds(s);
    if now {
        // The old logging road, now a path for walkers, and the sign by the tree.
        s.block(PATH, [0., 11., GROVE, 2.6], 0.4, 0.8);
        for side in [-1., 1.] {
            s.block(TIMBER, [3. + 0.9 * side, 8.6, 0.16, 0.16], 0.5, 2.);
        }
        s.block(TIMBER, [3., 8.6, 2.2, 0.14], 1.3, 2.1);
        s.block(LIME, [3., 8.7, 1.9, 0.1], 1.4, 2.);
        s.block(TIMBER, [-14., 8.6, 4.4, 0.5], 0.5, 1.);
    }
}

const MOSS: Colour = [84, 100, 58];
const PATH: Colour = [150, 116, 82];
/// The dark tops of the forest's trees.
const CANOPY: Colour = [58, 96, 52];

/// A rain-forest tree: buttressed, bare for most of its height, crowned like a cauliflower.
fn giant(s: &mut Site, p: Vec2, h: f32, r: f32) {
    let n = s.steps(12, 8, 5);
    let trunk = [
        (1.25 * r, 0.3),
        (r, 0.05 * h),
        (0.86 * r, 0.4 * h),
        (0.62 * r, 0.8 * h),
    ];
    s.post(BARK, p, &trunk, n);
    let big = r > 1.;
    let fins = if big { 7 } else { s.steps(4, 0, 0) };
    for k in 0..fins {
        // Buttresses spread from the foot like walls.
        let way = radial(k, fins);
        let (out, up) = (4.2 * r, 0.16 * h);
        let part = s.m.part(BARK);
        let side = point(way.perp(), 0.) * 0.1 * r;
        let at = |d: f32, y: f32| point(p + way * d, y);
        let [a, b, c] = [at(0.7 * r, 0.3), at(out, 0.3), at(0.7 * r, up)];
        let m = at(1.7 * r, 0.32 * up);
        for (e, away) in [(side, side), (-side, -side)] {
            face(part, &[a + e, b + e, m + e], away);
            face(part, &[a + e, m + e, c + e], away);
        }
        for w in [b, m, c].windows(2) {
            let quad = [w[0] - side, w[0] + side, w[1] + side, w[1] - side];
            face(part, &quad, point(way, 0.6));
        }
        if big {
            let mid = p + way * 2.2 * r;
            s.m.collide(
                point(mid, 0.12 * up + 0.3),
                Vec3::new(1.6 * r, 0.24 * up, 1.6 * r),
            );
        }
    }
    let crowns = if big {
        s.steps(11, 8, 5)
    } else {
        s.steps(4, 3, 2)
    };
    let wide = if big { 10.5 } else { 0.17 * h };
    for k in 0..crowns {
        let out = wide * 0.72 * (k as f32 / crowns as f32).sqrt();
        let q = p + Vec2::from_angle(2.4 * k as f32) * out;
        let c = 0.5 * wide;
        // The first crown is the highest whatever the distance.
        let y = h - 1.2 * c - 0.24 * out;
        if big && s.near() {
            s.rod(BARK, point(p, 0.66 * h), point(q, y + 0.3 * c), 0.24);
        }
        let line = [
            (0.35 * c, y),
            (c, y + 0.5 * c),
            (0.72 * c, y + 1. * c),
            (0., y + 1.2 * c),
        ];
        s.post(CANOPY, q, &line, s.steps(9, 7, 5));
    }
}

fn fern(s: &mut Site, p: Vec2, h: f32) {
    let n = s.steps(7, 5, 3);
    let part = s.m.part(LEAF);
    for k in 0..n {
        let way = Vec2::from_angle(TAU * k as f32 / n as f32 + p.x);
        let a = point(p, 0.4);
        let b = point(p + way * 0.55 * h, 0.4 + h);
        let c = point(p + way * 1.2 * h, 0.4 + 0.7 * h);
        let side = point(way.perp(), 0.) * 0.16 * h;
        for up in [1., -1.] {
            face(part, &[a, b + side, b - side], Vec3::Y * up);
            face(part, &[b - side, b + side, c], Vec3::Y * up);
        }
    }
}

/// A flock of blue magpies on the giant's lower branches and in the air.
fn birds(s: &mut Site) {
    if !s.near() {
        return;
    }
    for i in 0..7 {
        let way = Vec2::from_angle(0.9 * i as f32 + 0.4);
        let p = point(way * (5. + 0.7 * i as f32), 5. + 1.6 * spread(i) * i as f32);
        let ahead = point(way.perp(), 0.);
        let across = point(way, 0.);
        let part = s.m.part(MAGPIE);
        let y = Vec3::Y * 0.09;
        for up in [1., -1.] {
            let e = y * up;
            face(
                part,
                &[p + ahead * 0.2, p + across * 0.42, p - ahead * 0.12],
                Vec3::Y * up,
            );
            face(
                part,
                &[p + ahead * 0.2, p - across * 0.42, p - ahead * 0.12],
                Vec3::Y * up,
            );
            let tail = [
                p - ahead * 0.1 + across * 0.05,
                p - ahead * 0.1 - across * 0.05,
                p - ahead * 0.62,
            ];
            face(part, &tail, Vec3::Y * up);
            face(
                part,
                &[
                    p + ahead * 0.2 + e,
                    p + across * 0.09,
                    p - ahead * 0.2,
                    p - across * 0.09,
                ],
                Vec3::Y * up,
            );
        }
        let head = p + ahead * 0.26;
        s.m.part(CHESTNUT)
            .cuboid(head, Vec3::splat(0.13), Quat::IDENTITY);
        s.m.part(BLOOM).cuboid(
            head + ahead * 0.09,
            Vec3::new(0.05, 0.04, 0.05),
            Quat::IDENTITY,
        );
    }
}

const MAGPIE: Colour = [44, 104, 184];
const CHESTNUT: Colour = [122, 58, 38];

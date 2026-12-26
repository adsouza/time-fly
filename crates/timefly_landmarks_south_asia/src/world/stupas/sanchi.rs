//! The hilltop of Sanchi: the Great Stupa inside its stone fence and four carved gateways, the
//! third stupa, two temples and a monks' court. `+x` runs east.
use super::*;

/// The survey's zero is the Great Stupa's middle.
const PLAN: Plan = Plan {
    mid: Vec2::new(20., 5.),
    yaw: 90.,
};
const STONE: Colour = [206, 184, 148];
const WORN_STONE: Colour = [184, 164, 134];
/// Terrace, dome and the dome's flat top: radius and height of each.
const TERRACE: [f32; 2] = [18.3, 4.3];
const TOP: f32 = 16.5;

pub(super) fn hilltop(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let great = PLAN.at(0., 0.);
    if phase == "first" {
        first(s, great);
        return;
    }
    let fresh = matches!(phase, "gates" | "temples");
    stupa(s, great, fresh, phase == "lost");
    third(s, fresh, phase);
    if phase != "gates" {
        temples(s, phase);
    }
}

/// Ashoka's stupa of brick, half as wide, inside a timber fence, and his pillar.
fn first(s: &mut Site, p: Vec2) {
    let n = s.steps(36, 20, 10);
    let line = [
        (9.4, 0.),
        (9.4, 1.4),
        (9., 4.),
        (7.4, 6.8),
        (4.6, 8.6),
        (2., 9.),
        (0., 9.),
    ];
    s.post(LIME, p, &line, n);
    s.block(STONE, [p.x, p.y, 2., 2.], 9., 10.);
    s.parasols(p, 10., 1.3, 1);
    let ways = [0., 0.5 * PI, PI, 1.5 * PI];
    s.round_rail(TIMBER, p, [13., 1.8], 0., (&ways, 0.22));
    pillar(s, PLAN.at(7., -26.), true);
}

/// A polished shaft with four lions back to back, or its stump.
fn pillar(s: &mut Site, p: Vec2, whole: bool) {
    let n = s.steps(16, 8, 5);
    if !whole {
        s.post(STONE, p, &[(0.6, 0.), (0.56, 2.6)], n);
        return;
    }
    s.post(STONE, p, &[(0.62, 0.), (0.45, 10.4)], n);
    s.post(STONE, p, &[(0.5, 10.4), (0.85, 11.), (0.9, 11.4)], n);
    s.block(STONE, [p.x, p.y, 1.5, 1.5], 11.4, 12.7);
    for i in 0..4 {
        let q = p + radial(i, 4) * 0.7;
        s.block(STONE, [q.x, q.y, 0.6, 0.6], 12.1, 13.2);
    }
}

fn stupa(s: &mut Site, p: Vec2, fresh: bool, lost: bool) {
    let c = if fresh { LIME } else { WORN_STONE };
    let fence = if fresh { STONE } else { WORN_STONE };
    let n = s.steps(48, 28, 12);
    let [r, y] = TERRACE;
    s.post(c, p, &[(r + 0.5, 0.), (r, y)], n);
    let mut line = vec![(16.6, y)];
    let m = s.steps(8, 5, 3);
    for i in 1..=m {
        // A dome of radius 16.6 cut flat where it is 12.2 above the terrace.
        let a = 0.96 * i as f32 / m as f32;
        line.push((16.6 * a.cos().powf(0.85), y + (TOP - y) * a.sin() / 0.819));
    }
    if lost {
        line.truncate(m);
        line.push((4., TOP - 1.6));
    }
    s.post(if lost { TURF } else { c }, p, &line, n);
    if !lost {
        crown(s, p, fence);
    }
    let ways = [0., 0.5 * PI, PI, 1.5 * PI];
    s.round_rail(fence, p, [21.6, 3.1], 0., (&ways, 0.17));
    if s.near() && !lost {
        s.round_rail(fence, p, [r - 0.4, 1.1], y, (&[0.5 * PI], 0.24));
    }
    stair(s, p, c);
    for (k, way) in ways.into_iter().enumerate() {
        // Two of them lay in the grass until 1882.
        if !(lost && (k == 1 || k == 2)) {
            s.placed(p + Vec2::from_angle(way) * 24.4, way, |s| gateway(s, fence));
        }
    }
    if lost {
        s.placed(p, 0., |s| {
            s.forest([0., 0., 24., 24.], 9, [3., 6.], |q| {
                (q.length() < 11.).then_some(TOP - 3.4)
            });
        });
    }
}

/// The square fence and three stone parasols on the flat top.
fn crown(s: &mut Site, p: Vec2, c: Colour) {
    for side in [-1., 1.] {
        for (x, z, l, w) in [(0., side * 3., 6.3, 0.3), (side * 3., 0., 0.3, 6.3)] {
            for y in [0.3, 0.9, 1.5] {
                s.block(c, [p.x + x, p.y + z, l, w], TOP + y, TOP + y + 0.36);
            }
            for i in 0..s.steps(6, 4, 2) {
                let u = 6. * (i as f32 / (s.steps(6, 4, 2) - 1) as f32 - 0.5);
                let q = if l > w { [x + u, z] } else { [x, z + u] };
                s.block(c, [p.x + q[0], p.y + q[1], 0.4, 0.4], TOP, TOP + 1.9);
            }
        }
    }
    s.block(c, [p.x, p.y, 1.8, 1.8], TOP, TOP + 1.4);
    s.parasols(p, TOP + 1.4, 1.6, 3);
}

/// The double stair on the south side, up to the terrace from east and west.
fn stair(s: &mut Site, p: Vec2, c: Colour) {
    let z = p.y + 19.6;
    s.block(c, [p.x, z, 4.4, 2.6], 0., TERRACE[1]);
    for side in [-1., 1.] {
        let from = Vec3::new(p.x + side * 11., 0., z);
        let to = Vec3::new(p.x + side * 2.2, TERRACE[1], z);
        s.climb(c, from, to, 2.4, 0.);
    }
}

/// Two square pillars under three carved beams with rolled ends, facing `+x`.
fn gateway(s: &mut Site, c: Colour) {
    for side in [-1., 1.] {
        let z = side * 1.9;
        s.block(c, [0., z, 0.9, 0.9], 0., 4.6);
        // Elephants shoulder the beams.
        s.taper(c, [0., z, 1., 1.], 4.6, 5.5, [1.7, 1.5]);
        // The fence turns out to meet it.
        s.block(c, [-1.4, side * 2.6, 2.2, 0.3], 0., 3.1);
        for y in [6.2, 7.6] {
            s.block(c, [0., z, 0.8, 0.8], y, y + 0.7);
        }
        if s.full() {
            let bracket = [Vec3::new(0., 3.4, z), Vec3::new(0., 5.4, z + side * 1.6)];
            s.rod(c, bracket[0], bracket[1], 0.16);
        }
        s.taper(c, [0., side * 1.9, 0.8, 0.8], 9.7, 10.9, [0.2, 0.9]);
    }
    for (i, half) in [4.6, 4.2, 3.8].into_iter().enumerate() {
        let y = 5.5 + 1.4 * i as f32;
        let n = s.steps(6, 4, 2);
        for k in 0..n {
            let u = 2. * half * ((k as f32 + 0.5) / n as f32 - 0.5);
            let sag = 0.22 * (1. - (u / half).powi(2));
            s.block(
                c,
                [0., u, 0.62, 2. * half / n as f32],
                y + sag,
                y + sag + 0.7,
            );
        }
        if s.near() {
            for side in [-1., 1.] {
                let z = side * half;
                let ends = [-0.36, 0.36].map(|x| Vec3::new(x, y + 0.35, z));
                s.beam(c, ends[0], ends[1], 0.42);
            }
        }
        for u in [-0.7, 0.7] {
            if s.full() && i < 2 {
                s.block(c, [0., u, 0.4, 0.3], y + 0.7, y + 1.42);
            }
        }
    }
    // The wheel over all.
    let wheel = [-0.15, 0.15].map(|x| Vec3::new(x, 10.1, 0.));
    s.beam(c, wheel[0], wheel[1], 0.75);
}

fn third(s: &mut Site, fresh: bool, phase: &str) {
    let p = PLAN.at(35.9, 65.4);
    let c = if fresh { LIME } else { WORN_STONE };
    let n = s.steps(28, 16, 8);
    if phase == "lost" {
        s.post(TURF, p, &[(7.6, 0.), (6.4, 2.), (3.4, 3.8), (0., 4.4)], n);
        return;
    }
    let line = [
        (7.6, 0.),
        (7.5, 1.8),
        (6.8, 1.8),
        (6.5, 4.),
        (5., 6.6),
        (2.6, 8.),
        (0., 8.2),
    ];
    s.post(c, p, &line, n);
    s.block(c, [p.x, p.y, 1.4, 1.4], 8., 9.2);
    s.parasols(p, 9.2, 1.1, 1);
    s.placed(p + Vec2::Y * 10., 0.5 * PI, |s| gateway_small(s, c));
}

fn gateway_small(s: &mut Site, c: Colour) {
    for side in [-1., 1.] {
        s.block(c, [0., side * 1.2, 0.5, 0.5], 0., 3.);
    }
    for i in 0..3 {
        let y = 3. + 0.75 * i as f32;
        let wide = 5. - 0.4 * i as f32;
        s.block(c, [0., 0., 0.4, wide], y, y + 0.42);
        if i < 2 {
            for side in [-1., 1.] {
                s.block(c, [0., side * 1.2, 0.4, 0.4], y + 0.42, y + 0.75);
            }
        }
    }
}

/// The small flat-roofed Temple 17, the round-ended Temple 18 and the monks' court to the east.
fn temples(s: &mut Site, phase: &str) {
    let whole = phase == "temples";
    let c = if whole { STONE } else { WORN_STONE };
    let [x, z] = PLAN.at(20., -34.).into();
    s.block(c, [x, z, 7., 9.], 0., 0.9);
    s.room(
        c,
        [x, z + 1.6, 5.2, 5.2],
        0.8,
        [0.9, 4.4],
        [[0., 0.], [0., 0.], [1.4, 2.5], [0., 0.]],
    );
    s.block(c, [x, z + 1.6, 5.8, 5.8], 4.4, 4.9);
    for u in [-2.2, -0.8, 0.8, 2.2] {
        s.block(c, [x + u, z - 3.3, 0.55, 0.55], 0.9, 3.7);
    }
    s.block(c, [x, z - 2.5, 5.6, 3.], 3.7, 4.2);
    pillar(s, PLAN.at(7., -26.), whole);
    apse(s, c, whole);
    court(s, c, phase);
}

fn apse(s: &mut Site, c: Colour, whole: bool) {
    let [x, z] = PLAN.at(0., -56.).into();
    s.block(c, [x, z, 13., 20.], 0., 1.);
    for i in 0..6 {
        for side in [-1., 1.] {
            // Nine of the twelve tall pillars were still up when the diggers came.
            if !whole && i > 3 && (side < 0. || i > 4) {
                continue;
            }
            let p = [x + side * 3.4, z - 7. + 2.4 * i as f32, 0.7, 0.7];
            s.block(c, p, 1., 6.2);
        }
    }
    for side in [-1., 1.] {
        s.block(c, [x + side * 3.4, z - 3.4, 0.7, 8.], 6.2, 6.8);
    }
    if whole {
        s.block(LIME, [x, z, 13., 18.], 6.8, 7.2);
        s.placed(Vec2::new(x, z), 0.5 * PI, |s| {
            s.gable(TILE, [0., 0., 18., 13.], 7.2, 3.6);
        });
        s.room(
            LIME,
            [x, z, 13., 18.],
            0.8,
            [1., 6.8],
            [[0., 0.], [0., 0.], [3., 4.], [0., 0.]],
        );
    }
}

fn court(s: &mut Site, c: Colour, phase: &str) {
    let [x, z] = PLAN.at(60., 32.).into();
    let at = [x, z, 34., 38.];
    if phase == "temples" {
        s.placed(Vec2::new(x, z), 0.5 * PI, |s| {
            s.yard_house(c, [0., 0., 38., 34.], 7., [0., 5.4]);
        });
        s.taper(c, [x + 12., z, 8., 8.], 5.4, 13., [4., 4.]);
    } else if phase == "lost" {
        s.broken(c, [x, z - 18., 34., 2.], 0., 1.8);
        s.broken(c, [x + 16., z, 2., 36.], 0., 1.8);
    } else {
        s.rooms_left(c, at, [1, 1], 1.2, [0., 1.8]);
        s.rooms_left(c, [x, z, 21., 25.], [1, 1], 0.9, [0., 1.4]);
        s.block(c, [x + 12., z, 8., 8.], 0., 4.6);
    }
}

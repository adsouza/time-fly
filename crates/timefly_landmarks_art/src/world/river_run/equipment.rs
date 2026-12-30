//! The playground's swings, climbers and seesaws, each where the plan has it.
use super::*;

const GREEN: Colour = [40, 104, 78];
const DECK: Colour = [92, 96, 98];
const TAN: Colour = [206, 178, 128];
const RED: Colour = [186, 60, 48];
const CUBE: Colour = [70, 116, 168];

/// The swings' beam and seats over the ground, and how many bays they stand in (m).
const BEAM_M: f32 = 2.4;
const SEAT_M: f32 = 0.5;
const BAYS: usize = 6;

pub(super) fn lay(s: &mut Site) {
    swings(s);
    climbers(s);
    cube(s, plan([887., 268.]));
    seesaws(s, plan([545., 264.]));
}

/// The row of swings: two bays of buckets for the little ones, then four of belts.
fn swings(s: &mut Site) {
    let [a, b] = [plan([622., 464.]), plan([808., 464.])];
    let at = |bays: f32| a.lerp(b, bays / BAYS as f32);
    let top = GROUND + BEAM_M;
    s.rod(GREEN, point(a, top), point(b, top), 0.055);
    s.m.collide(point((a + b) / 2., top), Vec3::new(b.x - a.x, 0.12, 0.12));
    for k in 0..=BAYS {
        for z in [-1.25, 1.25] {
            let foot = point(at(k as f32) + Vec2::Y * z, GROUND - 0.1);
            s.rod(GREEN, foot, point(at(k as f32), top), 0.045);
        }
    }
    for k in 0..2 * BAYS {
        let bay = (k / 2) as f32 + [0.28, 0.72][k % 2];
        s.m.swings.push(Swing {
            pivot: point(at(bay), top),
            yaw: 0.,
            drop_m: BEAM_M - SEAT_M,
            seat: if k < 4 { Seat::Bucket } else { Seat::Belt },
            wardrobe: Wardrobe::New,
            skins: Skins::EVERYONE,
            seed: 830 + k as u64,
        });
    }
    let around = [
        [606., 416.],
        [822., 418.],
        [832., 506.],
        [720., 519.],
        [596., 500.],
    ]
    .map(plan);
    // Its low fence, open for a gate by the drinking fountain.
    let gate = around[1].lerp(around[2], 0.2);
    let ring = [around[1], around[0], around[4], around[3], around[2], gate];
    fence(s, &ring, 0.9);
}

/// A deck on four posts, `up` metres high, with its rails, and a roof over it if asked for.
fn tower(s: &mut Site, at: Vec2, half: f32, up: f32, roof: Option<Colour>) {
    let deck = GROUND + up;
    let post = if roof.is_some() {
        deck + 2.1
    } else {
        deck + 0.95
    };
    let corners =
        [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].map(|(x, z)| at + Vec2::new(x, z) * half);
    for c in corners {
        s.rod(GREEN, point(c, GROUND - 0.1), point(c, post), 0.06);
    }
    s.block(DECK, [at.x, at.y, 2. * half, 2. * half], deck - 0.08, deck);
    for k in 0..4 {
        // Each second side is a panel, the others are open to climb in at.
        let [a, b] = [corners[k], corners[(k + 1) % 4]];
        s.rod(GREEN, point(a, deck + 0.9), point(b, deck + 0.9), 0.03);
        if k % 2 == 0 {
            let (mid, span) = ((a + b) / 2., (b - a).abs() + Vec2::splat(0.05));
            let size = Vec3::new(span.x - 0.1, 0.7, span.y);
            s.m.part(TAN)
                .cuboid(point(mid, deck + 0.45), size, Quat::IDENTITY);
        }
    }
    if let Some(c) = roof {
        let peak = point(at, post + 0.9);
        let eave = corners.map(|c| point(at + (c - at) * 1.25, post));
        for k in 0..4 {
            let (a, b) = (eave[k], eave[(k + 1) % 4]);
            s.m.part(c).add(&[a, b, peak], &[[0, 1, 2], [2, 1, 0]]);
        }
        let size = Vec3::new(2. * half, 0.8, 2. * half);
        s.m.collide(point(at, post + 0.4), size);
    }
}

/// A bridge of planks between two decks, or a sloping ladder of rungs up to one.
fn span(s: &mut Site, c: Colour, a: Vec3, b: Vec3, wide: f32) {
    let long = a.distance(b);
    let side = (b - a).xz().normalize_or(Vec2::X).perp() * wide / 2.;
    let side = point(side, 0.);
    let n = (long / 0.24).ceil() as usize;
    for k in 0..n {
        let at = a.lerp(b, (k as f32 + 0.5) / n as f32);
        s.rod(c, at - side, at + side, 0.045);
    }
    for way in [-1., 1.] {
        let (p, q) = (a + side * way, b + side * way);
        s.rod(GREEN, p, q, 0.035);
        s.rod(GREEN, p + Vec3::Y * 0.85, q + Vec3::Y * 0.85, 0.028);
    }
    let size = (b - a).abs() + side.abs() * 2. + Vec3::Y * 0.1;
    if (b.y - a.y).abs() < 0.4 {
        s.m.collide((a + b) / 2., size);
    }
}

/// A moulded slide from a deck's edge down to the ground.
fn slide(s: &mut Site, c: Colour, from: Vec3, way: Vec2, long: f32) {
    let side = point(way.perp() * 0.27, 0.);
    let n = s.steps(12, 8, 4);
    let on = |k: usize| {
        let t = k as f32 / n as f32;
        // Level at the top and again at the foot.
        let drop = t * t * (3. - 2. * t);
        let y = from.y + (GROUND + 0.22 - from.y) * drop;
        from.with_y(y) + point(way * long * t, 0.)
    };
    for k in 0..n {
        let (a, b) = (on(k), on(k + 1));
        let up = Vec3::Y * 0.2;
        for [p, q, r, u] in [
            [a - side, a + side, b + side, b - side],
            [a + side, a + side + up, b + side + up, b + side],
            [a - side + up, a - side, b - side, b - side + up],
        ] {
            s.m.part(c)
                .add(&[p, q, r, u], &[[0, 1, 2], [0, 2, 3], [2, 1, 0], [3, 2, 0]]);
        }
        let size = (b - a).abs() + side.abs() * 2. + Vec3::Y * 0.08;
        s.m.collide((a + b) / 2., size);
    }
}

fn climbers(s: &mut Site) {
    // The big ones': a roofed tower at each end and decks between them, joined by bridges.
    let big = [[801., 241.], [742., 236.], [700., 262.], [628., 252.]].map(plan);
    let decks = [1.9, 1.5, 1.5, 1.7];
    for (k, at) in big.into_iter().enumerate() {
        let roof = [Some(GREEN), None, None, Some(RED)][k];
        tower(s, at, [1.5, 1., 1., 1.2][k], decks[k], roof);
    }
    for k in 0..3 {
        let [a, b] = [big[k], big[k + 1]];
        let way = (b - a).normalize();
        let reach = |half: f32| half / way.abs().max_element();
        let (from, to) = (
            a + way * reach([1.5, 1., 1.][k]),
            b - way * reach([1., 1., 1.2][k]),
        );
        span(
            s,
            TAN,
            point(from, GROUND + decks[k]),
            point(to, GROUND + decks[k + 1]),
            0.8,
        );
    }
    let deck = |k: usize, off: Vec2| point(big[k] + off, GROUND + decks[k]);
    slide(s, RED, deck(0, Vec2::new(0.4, 1.5)), Vec2::Y, 3.4);
    slide(s, TAN, deck(3, Vec2::new(-1.2, 0.)), -Vec2::X, 3.2);
    slide(s, GREEN, deck(2, Vec2::new(0., 1.)), Vec2::Y, 2.8);
    let foot = |at: Vec2| point(at, GROUND);
    span(
        s,
        GREEN,
        foot(big[0] + Vec2::new(2.9, 0.)),
        deck(0, Vec2::X * 1.5),
        0.8,
    );
    span(
        s,
        GREEN,
        foot(big[1] - Vec2::Y * 2.1),
        deck(1, -Vec2::Y),
        0.8,
    );
    // The little ones'.
    let small = plan([566., 446.]);
    tower(s, small, 0.9, 1., Some(TAN));
    let deck = |off: Vec2| point(small + off, GROUND + 1.);
    slide(s, RED, deck(Vec2::new(0., -0.9)), -Vec2::Y, 1.9);
    span(
        s,
        GREEN,
        foot(small + Vec2::new(-1.8, 0.)),
        deck(-Vec2::X * 0.9),
        0.7,
    );
}

/// The climbing cube: a lattice of bars.
fn cube(s: &mut Site, at: Vec2) {
    let (cells, cell) = (3, 0.75);
    let line = |k: usize| (k as f32 - 0.5 * cells as f32) * cell;
    let high = cells as f32 * cell;
    for i in 0..=cells {
        for k in 0..=cells {
            let (u, v) = (line(i), line(k));
            let y = GROUND + k as f32 * cell;
            let half = 0.5 * high;
            s.rod(
                CUBE,
                point(at + Vec2::new(u, v), GROUND - 0.1),
                point(at + Vec2::new(u, v), GROUND + high),
                0.028,
            );
            for way in [Vec2::X, Vec2::Y] {
                let mid = at + way.perp() * u;
                s.rod(
                    CUBE,
                    point(mid - way * half, y),
                    point(mid + way * half, y),
                    0.028,
                );
            }
        }
    }
    s.m.collide(point(at, GROUND + high / 2.), Vec3::splat(high));
}

/// Three seesaws side by side.
fn seesaws(s: &mut Site, at: Vec2) {
    let way = Vec2::new(0.85, -0.5).normalize();
    for k in 0..3 {
        let mid = at + way.perp() * (k as f32 - 1.) * 0.9;
        let tilt = [0.16, -0.14, 0.15][k];
        let end = |side: f32| point(mid + way * 1.5 * side, GROUND + 0.55 + tilt * side * 1.6);
        s.rod(
            IRON,
            point(mid, GROUND - 0.1),
            point(mid, GROUND + 0.55),
            0.06,
        );
        s.rod([RED, GREEN, CUBE][k], end(-1.), end(1.), 0.05);
        for side in [-1., 1.] {
            let seat = end(side) + Vec3::Y * 0.05;
            s.m.part(TAN).cuboid(
                seat,
                Vec3::new(0.34, 0.04, 0.22),
                Quat::from_rotation_y(-way.to_angle()),
            );
            let grip = point(way * -0.3 * side, 0.02) + seat;
            s.rod(IRON, grip, grip + Vec3::Y * 0.26, 0.018);
        }
    }
}

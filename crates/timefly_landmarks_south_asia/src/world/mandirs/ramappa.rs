//! The Ramappa Temple: red sandstone and black basalt on a star-edged platform, under a tower of
//! bricks light enough to float. `+x` runs east.
use super::*;

const PLAN: Plan = Plan {
    mid: Vec2::new(7., 3.),
    yaw: 90.,
};
const RED: Colour = [178, 118, 90];
const PALE_BRICK: Colour = [206, 170, 140];
const DOLERITE: Colour = [66, 66, 68];

pub(super) fn compound(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let lost = phase == "lost";
    main_temple(s, PLAN.at(5.8, 16.), phase);
    // The bull faces the temple from a pavilion that has lost its roof.
    let p = PLAN.at(38.7, 15.5);
    if phase == "new" {
        s.pillared(RED, [p.x, p.y, 7.6, 7.6], [1.4, 5.4], [4, 4]);
    } else {
        s.block(RED, [p.x, p.y, 7.6, 7.6], 0., 1.4);
        for (x, z, h) in [(-1., -1., 4.), (-1., 1., 4.), (1., -1., 2.6), (1., 1., 1.5)] {
            let q = p + Vec2::new(x, z) * 3.;
            s.stone_pillar(RED, q, [1.4, 1.4 + h], 0.8);
        }
    }
    s.bull(DOLERITE, p, Vec2::NEG_X, 1.4, 1.7);
    // Kateshwara, to the north, and Kameshwara, to the south.
    let q = PLAN.at(-2.2, 45.);
    s.block(RED, [q.x, q.y, 16.6, 8.4], 0., 1.3);
    s.block(RED, [q.x - 4.6, q.y, 6., 6.], 1.3, 5.);
    s.pillared(RED, [q.x + 3.4, q.y, 8.6, 7.4], [1.3, 4.8], [4, 4]);
    let q = PLAN.at(6., -28.4);
    s.placed(q, 0.25 * PI, |s| {
        s.block(RED, [0., 0., 26., 27.], 0., 1.3);
        match phase {
            "new" => {
                s.pillared(RED, [2., 0., 17., 17.], [1.3, 5.4], [6, 6]);
                s.block(RED, [-9., 0., 6., 8.], 1.3, 6.);
            }
            _ => {
                for i in 0..s.steps(16, 12, 8) {
                    let p = Vec2::new(5. * (i % 4) as f32 - 7.5, 5. * (i / 4) as f32 - 7.5);
                    s.stone_pillar(RED, p, [1.3, 2.4 + 2.4 * spread(i * 7)], 0.8);
                }
            }
        }
    });
    boundary(s, phase);
    if lost {
        s.forest([0., 0., 86., 104.], s.steps(70, 46, 22), [6., 12.], |p| {
            let far = |e: f32, n: f32, r: f32| p.distance(PLAN.at(e, n)) > r;
            (far(5.8, 16., 21.) && far(6., -28., 19.) && far(38., 15., 6.) && far(-2., 45., 10.))
                .then_some(0.)
        });
    }
}

fn boundary(s: &mut Site, phase: &str) {
    if phase == "new" {
        for side in [-1., 1.] {
            s.block(RED, [0., side * 53., 88., 1.4], 0., 2.7);
            s.block(RED, [side * 43.4, 0., 1.4, 104.], 0., 2.7);
        }
        return;
    }
    let mean = if phase == "lost" { 1.6 } else { 2.4 };
    for side in [-1., 1.] {
        s.broken(RED, [0., side * 53., 88., 1.4], 0., mean);
        s.broken(RED, [side * 43.4, 0., 1.4, 104.], 0., mean);
    }
}

fn main_temple(s: &mut Site, p: Vec2, phase: &str) {
    let c = RED;
    // The platform keeps a walk 3 m wide round the walls.
    let lo = 2.;
    for (l, w) in [(38., 22.), (24., 34.), (31., 28.)] {
        s.block(c, [p.x, p.y, l, w], 0., lo);
        if s.near() {
            s.block(c, [p.x, p.y, l + 0.5, w + 0.5], 0.62, 0.95);
            s.block(c, [p.x, p.y, l + 0.5, w + 0.5], 1.6, 1.9);
        }
    }
    s.climb(
        c,
        Vec3::new(p.x + 22., 0., p.y),
        Vec3::new(p.x + 19., lo, p.y),
        5.,
        0.,
    );
    // The hall is open on three sides over a low seat of stone.
    let hall = [p.x + 4., p.y, 18., 18.];
    s.pillared(c, hall, [lo + 0.8, lo + 6.], [6, 6]);
    for (x, z, l, w) in [(12., 0., 6., 5.6), (0., 12., 5.6, 6.), (0., -12., 5.6, 6.)] {
        let at = [hall[0] + x, hall[1] + z, l, w];
        s.pillared(c, at, [lo + 0.8, lo + 5.4], [2, 2]);
    }
    if s.near() {
        // Four black pillars about the dancing floor, and slim leaping figures under the eaves.
        for (x, z) in [(1., 1.), (1., -1.), (-1., 1.), (-1., -1.)] {
            let q = Vec2::new(hall[0] + 2.4 * x, hall[1] + 2.4 * z);
            s.post(
                DOLERITE,
                q,
                &[(0.6, lo + 0.8), (0.4, lo + 3.), (0.7, lo + 4.6)],
                s.steps(12, 7, 5),
            );
        }
        for side in [-1., 1.] {
            for i in 0..6 {
                let x = hall[0] - 7.6 + 3.1 * i as f32;
                let foot = Vec3::new(x, lo + 4., hall[1] + side * 8.8);
                let head = foot + Vec3::new(0.2, 1.3, side * 0.9);
                s.rod(DOLERITE, foot, head, 0.14);
            }
        }
    }
    let q = Vec2::new(p.x - 9.6, p.y);
    s.block(c, [q.x, q.y, 9.6, 10.], lo, lo + 6.4);
    let hi = if phase == "lost" { 13.4 } else { 16.4 };
    s.storeyed_tower(PALE_BRICK, q, [8.8, 8.8], [lo + 6.4, hi], 4);
    if phase == "lost" {
        s.taper(LEAF, [q.x, q.y + 1.6, 3., 3.], 11., 13., [1., 1.]);
    }
}

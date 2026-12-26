//! Lumbini, where the Buddha is said to have been born: Ashoka's pillar, the shrine over the spot
//! and the pool beside it. `+x` runs east.
use super::*;

/// The survey's zero is the pillar's side of the garden; the shrine is 13 m east and 57 north.
const PLAN: Plan = Plan {
    mid: Vec2::new(12., 48.),
    yaw: 95.8,
};
const WHITE_WALL: Colour = [236, 234, 226];
const SHRINE: [f32; 2] = [13., 57.];
const PILLAR: [f32; 2] = [-6., 58.];
const TANK: [f32; 2] = [13., 26.];

pub(super) fn garden(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let [x, z] = PLAN.at(SHRINE[0], SHRINE[1]).into();
    let shrine = Vec2::new(x, z);
    match phase {
        "timber" => {
            // Post holes ring the roots of a vanished tree.
            s.great_fig(shrine, 0., 11.);
            let n = s.steps(8, 6, 3);
            for i in 0..4 * n {
                let side = radial(i / n, 4);
                let u = 14. * ((i % n) as f32 / n as f32 - 0.5);
                let q = shrine + side * 7. + side.perp() * u;
                s.block(TIMBER, [q.x, q.y, 0.3, 0.3], 0., 1.7);
            }
            for side in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
                let q = shrine + side * 7.;
                let size = side.abs() * 0.2 + side.perp().abs() * 14.;
                for y in [0.6, 1.3] {
                    s.block(TIMBER, [q.x, q.y, size.x, size.y], y, y + 0.2);
                }
            }
        }
        "pillar" => {
            pillar(s, 1.);
            s.block(BRICK, [x, z, 21., 26.], 0., 1.2);
            s.room(
                BRICK,
                [x, z, 13., 17.],
                1.2,
                [1.2, 4.6],
                [[0., 0.], [2., 3.], [0., 0.], [0., 0.]],
            );
            s.great_fig(shrine, 1.2, 11.);
            pool(s, false);
        }
        "lost" => {
            pillar(s, 0.5);
            let heap = [(13., 0.), (10., 2.2), (5., 3.6), (0., 4.)];
            s.post(TURF, shrine, &heap, s.steps(20, 12, 7));
            s.block(OLD_BRICK, [x + 2., z, 5., 5.], 3., 5.4);
            s.forest([0., 0., 78., 84.], 44, [5., 11.], |p| {
                (p.distance(shrine) > 15.).then_some(0.)
            });
        }
        "found" => {
            pillar(s, 0.62);
            rows(s);
            s.block(BRICK, [x, z, 22., 20.], 0., 2.4);
            let doors = [[0., 0.], [1.8, 2.6], [0., 0.], [0., 0.]];
            s.room(WHITE_WALL, [x, z, 11., 11.], 0.7, [2.4, 6.4], doors);
            s.block(WHITE_WALL, [x, z, 11.8, 11.8], 6.4, 7.);
            let foot = Vec3::new(x + 16., 0., z);
            s.climb(BRICK, foot, Vec3::new(x + 11., 2.4, z), 4., 0.);
            s.cupola(WHITE_WALL, shrine, 7., 1.6, 1.8);
            pool(s, true);
        }
        _ => {
            pillar(s, 0.62);
            rows(s);
            shelter(s, shrine);
            pool(s, true);
            s.great_fig(PLAN.at(8., 5.), 0., 15.);
        }
    }
}

/// Ashoka's pillar, `share` of its first height, in its iron fence once it is dug out.
fn pillar(s: &mut Site, share: f32) {
    let p = PLAN.at(PILLAR[0], PILLAR[1]);
    let n = s.steps(16, 9, 5);
    s.post(SAND, p, &[(0.42, 0.), (0.36, 9.4 * share)], n);
    if share >= 1. {
        // Pilgrims wrote of a stone horse on top.
        s.post(SAND, p, &[(0.36, 9.4), (0.7, 10.2)], n);
        s.block(SAND, [p.x, p.y, 1.9, 0.6], 10.7, 11.5);
        for u in [-0.7, 0.7] {
            s.block(SAND, [p.x + u, p.y, 0.3, 0.5], 10.2, 10.7);
        }
        s.taper(SAND, [p.x + 0.9, p.y, 0.5, 0.45], 11.3, 12.4, [0.8, 0.3]);
    } else if share > 0.55 {
        for side in [-1., 1.] {
            s.block(METAL, [p.x, p.y + side * 2., 4., 0.1], 0.6, 1.1);
            s.block(METAL, [p.x + side * 2., p.y, 0.1, 4.], 0.6, 1.1);
        }
    }
}

/// The feet of old monasteries and votive stupas about the shrine.
fn rows(s: &mut Site) {
    for i in 0..s.steps(16, 16, 8) {
        let p = PLAN.at(-19. + 5.2 * (i % 4) as f32, 78. + 4. * (i / 4) as f32);
        let r = 1.2 + 0.7 * spread(i * 3);
        s.post(OLD_BRICK, p, &[(r, 0.), (r, 0.9)], s.steps(12, 8, 5));
    }
    let at = PLAN.span([-26., -12.], [26., 42.]);
    s.rooms_left(OLD_BRICK, at, [2, 3], 0.9, [0., 1.3]);
    let at = PLAN.span([28., 48.], [76., 92.]);
    s.rooms_left(OLD_BRICK, at, [3, 2], 0.9, [0., 1.3]);
}

/// The plain white hall of 2003 over the dug-out walls, with a small square lantern.
fn shelter(s: &mut Site, p: Vec2) {
    let [x, z] = p.into();
    s.block(BRICK, [x, z, 27.4, 24.4], 0., 1.2);
    let doors = [[0., 0.], [3., 3.4], [0., 0.], [0., 0.]];
    s.room(WHITE_WALL, [x, z, 26., 23.], 0.8, [1.2, 7.2], doors);
    s.slab_round(WHITE_WALL, [x, z, 27., 24.], &[[x, z, 6., 6.]], 7.2, 7.8);
    s.rooms_left(OLD_BRICK, [x, z, 15., 13.], [2, 2], 0.8, [1.2, 1.4]);
    s.room(WHITE_WALL, [x, z, 7., 7.], 0.6, [7.8, 10.2], [[0., 0.]; 4]);
    s.taper(WHITE_WALL, [x, z, 8., 8.], 10.2, 11.8, [3., 3.]);
    s.cupola(WHITE_WALL, p, 11.8, 1.4, 1.6);
    s.post(GOLD, p, &[(0.5, 13.3), (0., 15.6)], 8);
    s.climb(
        BRICK,
        Vec3::new(x + 16.4, 0., z),
        Vec3::new(x + 13.6, 1.2, z),
        4.,
        0.,
    );
    if s.near() {
        for side in [-1., 1.] {
            let at = Vec3::new(x, 4.4, z + side * 11.52);
            s.lights(SHADE, at, Vec2::Y * side, [6., 3.8], [1.2, 1.8]);
        }
    }
}

/// The pool where Maya Devi is said to have bathed, with steps down all round once it is lined.
fn pool(s: &mut Site, lined: bool) {
    let [x, z] = PLAN.at(TANK[0], TANK[1]).into();
    let c = if lined { BRICK } else { TURF };
    let rims = if lined { 4 } else { 1 };
    for i in 0..rims {
        let half = 11.6 - 0.9 * i as f32;
        let y = 1.1 - 0.12 * i as f32;
        for side in [-1., 1.] {
            s.block(c, [x, z + side * half, 2. * half + 0.9, 0.9], 0., y);
            s.block(c, [x + side * half, z, 0.9, 2. * half - 0.9], 0., y);
        }
    }
    s.block(POOL, [x, z, 23., 23.], 0., 0.64);
}

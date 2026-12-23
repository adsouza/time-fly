//! The Prophet Elias's chapel on Mount Olympus, near 2,800 m: dry stone walls and a roof of slabs,
//! behind a wall against the wind. Local `+x` is east and `+z` south.
use super::super::super::parts::slab;
use super::*;

const ROCK: Colour = [152, 150, 144];
const SLATE: Colour = [122, 122, 120];

pub(super) fn chapel(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        s.block(ROCK, [0., 0., 10.4, 9.4], 0., 0.65);
        // Two walls keep the wind off the yard on the east and south.
        s.broken(ROCK, [4.5, 0.4, 0.8, 7.6], 0.6, 1.3);
        s.broken(ROCK, [0., 3.9, 8.6, 0.8], 0.6, 1.3);
        s.block(ROCK, [-1.2, -1.3, 6.4, 4.4], 0.6, 2.7);
        s.turn(ROCK, [2., -1.3], &[(1.15, 0.6), (1.15, 2.2), (0., 2.9)]);
        let gable = [
            Vec2::new(-3.5, 2.7),
            Vec2::new(0.9, 2.7),
            Vec2::new(-1.3, 3.9),
        ];
        slab(s.m.part(ROCK), -4.4, 2., &gable);
        // The roof's slabs lie in overlapping courses.
        let courses = s.steps(6, 3, 1);
        for side in [-1., 1.] {
            for i in 0..courses {
                let at = |t: f32| Vec2::new(-1.3 + side * 2.55 * (1. - t), 2.6 + 1.42 * t);
                let a = at(i as f32 / courses as f32);
                let b = at((i as f32 + 1.) / courses as f32);
                let lift = Vec2::Y * (0.12 + 0.1);
                slab(
                    s.m.part(SLATE),
                    -4.7,
                    2.3,
                    &[a, b, b + Vec2::Y * 0.12, a + lift],
                );
            }
        }
        s.m.collide(Vec3::new(-1.2, 3.2, -1.3), Vec3::new(6.8, 1.2, 2.8));
    });
    // The low door on the south, and a small window.
    s.block(TIMBER, [-1.6, 0.92, 0.95, 0.1], 0.65, 2.1);
    s.block(DARK, [-4.42, -1.3, 0.1, 0.4], 1.5, 2.);
    s.rod(
        TIMBER,
        Vec3::new(2.1, 3.9, -1.3),
        Vec3::new(2.1, 5., -1.3),
        0.05,
    );
    s.rod(
        TIMBER,
        Vec3::new(2.1, 4.6, -1.6),
        Vec3::new(2.1, 4.6, -1.),
        0.05,
    );
}

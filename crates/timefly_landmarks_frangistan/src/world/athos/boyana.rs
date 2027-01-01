//! Boyana Church near Sofia: three churches in a row that lean on each other, of about 1000, 1259 and
//! 1850, with the famous faces inside. `+x` is east.
use super::*;

pub(super) fn church(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(GRASS, [0., 0., 34., 26.], 0., 0.62);
    s.block(FLAGS, [-10.4, 0., 9., 3.], 0., LOW + 0.02);
    s.with_finish(Finish::Brick, |s| {
        // The first one: a square room with a drum on it.
        s.block(STONE, [4., 0., 6.6, 6.8], 0., 4.8);
        s.post(STONE, Vec2::new(7.2, 0.), &[(1.8, 0.), (1.8, 4.)], 10);
        s.steep(TILES, Vec2::new(7.2, 0.), [2.1, 3.9, 5.2], 10);
        s.taper(TILES, [4., 0., 7.3, 7.5], 4.7, 6.1, [3.2, 3.2]);
        byzantine_dome(s, [BRICKS, TILES], Vec2::new(4., 0.), 1.5, [5.4, 7.8]);
        if phase != "first" {
            kaloyan(s);
        }
    });
    if phase == "now" {
        // The villagers' own part, plain and white.
        s.block(LIME, [-6., 0., 4.6, 7.4], 0., 4.2);
        s.taper(TILES, [-6., 0., 5.4, 8.2], 4.1, 5.9, [2., 0.4]);
        s.light(
            OAK,
            Vec3::new(-8.36, LOW, 0.),
            Vec2::NEG_X,
            [1.2, 2.3],
            false,
        );
        for side in [-1., 1.] {
            let v = Vec2::new(0., side);
            s.light(PANE, Vec3::new(-6., 1.6, side * 3.76), v, [0.8, 1.4], false);
        }
    }
    s.light(PANE, Vec3::new(9.04, 1.8, 0.), Vec2::X, [0.5, 1.4], false);
    for (i, p) in [(-12., -9.), (12., -9.), (13., 8.), (-13., 9.), (0., -11.)]
        .iter()
        .enumerate()
    {
        tree(s, Vec2::from(*p), 9. + (i % 3) as f32, i);
    }
}

/// The part that Kaloyan paid for: a tomb downstairs and a chapel for the family upstairs.
fn kaloyan(s: &mut Site) {
    let x = -1.5;
    banded(s, [x, 0., 4.4, 6.6], [0., 7.4], 0.8);
    s.taper(TILES, [x, 0., 5.1, 7.3], 7.3, 8.7, [2.4, 2.4]);
    byzantine_dome(s, [BRICKS, TILES], Vec2::new(x, 0.), 1.25, [8., 9.9]);
    for side in [-1., 1.] {
        let v = Vec2::new(0., side);
        for u in [-1.1, 1.1] {
            let at = Vec3::new(x + u, 4.2, side * 3.38);
            s.light(BRICKS, at, v, [1.6, 2.6], false);
            s.light(STONE, at + point(v, 0.) * 0.05, v, [1.2, 2.3], false);
        }
        s.light(PANE, Vec3::new(x, 1.6, side * 3.38), v, [0.6, 1.3], false);
    }
    // Stairs up to the chapel's own door on the south side.
    s.climb(
        STONE,
        Vec3::new(x - 4.6, LOW, 4.2),
        Vec3::new(x, 4., 4.2),
        1.2,
        0.,
    );
}

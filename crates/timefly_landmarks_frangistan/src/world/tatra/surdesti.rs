//! The wooden church of Șurdești, whose tower goes up like a needle: two roofs, one over the other, a porch
//! with arches, and a spire of 54 m. `+x` is east.
use super::*;

pub(super) fn church(s: &mut Site) {
    let new = s.phase == Some("now");
    s.block(GRASS, [0., 0., 44., 32.], 0., LOW);
    s.with_finish(Finish::Planking, |s| {
        log_room(s, LOGS, [0.6, 0., 11.4, 6.4], 5.6);
        s.post(LOGS, Vec2::new(6.6, 0.), &[(2.9, 0.), (2.9, 5.6)], 7);
        // The lower eaves run right round; the steep roof stands on them.
        s.taper(SHINGLE, [0.8, 0., 15.4, 9.8], 3.6, 5.6, [11.8, 6.4]);
        s.taper(SHINGLE, [0.4, 0., 14.4, 8.4], 5.8, 15., [9.4, 0.2]);
        porch(s, new);
        tower(s);
    });
    for x in [-1., 2.] {
        for z in [-1., 1.] {
            let at = Vec3::new(x, 2., 3.24 * z);
            s.square_pane(PANE, at, Vec2::new(0., z), [0.6, 0.8]);
        }
    }
    let [x, z] = [19., 13.];
    fence(
        s,
        &[[-x, 2.], [-x, z], [x, z], [x, -z], [-x, -z], [-x, -2.]].map(Vec2::from),
    );
    if s.near() {
        for i in 0..14 {
            let p = Vec2::new(-12. + 2. * i as f32, 9.6 + 1.6 * (i % 2) as f32);
            cross(s, p, LOW, 1.3);
        }
    }
    for (i, (x, z)) in [(15., -9.), (-15., -9.), (16., 10.)]
        .into_iter()
        .enumerate()
    {
        tree(s, Vec2::new(x, z), 12. + 2. * i as f32, i % 2);
    }
}

/// Carved posts with small arches between them; the upper row was added in the 19th century.
fn porch(s: &mut Site, new: bool) {
    let x = -6.9;
    let floors: &[f32] = if new { &[0., 3.] } else { &[0.] };
    for &y in floors {
        for z in [-2.9, -1.45, 0., 1.45, 2.9] {
            s.block(OAK, [x, z, 0.26, 0.26], y + 0.1, y + 2.9);
        }
        s.block(LOGS, [x + 0.7, 0., 1.9, 6.4], y + 2.4, y + 3.);
        for z in [-2.2, -0.7, 0.7, 2.2] {
            s.light(
                DARK,
                Vec3::new(x - 0.26, y + 1.4, z),
                Vec2::NEG_X,
                [1., 1.],
                false,
            );
        }
    }
    s.light(OAK, Vec3::new(-5.2, LOW, 0.), Vec2::NEG_X, [1.2, 2.], false);
}

fn tower(s: &mut Site) {
    let p = Vec2::new(-2.8, 0.);
    s.block(SHINGLE, [p.x, p.y, 4.4, 4.4], 5., 25.);
    // The open walk hangs out over the shaft.
    s.block(LOGS, [p.x, p.y, 6., 6.], 24.6, 26.);
    s.block(DARK, [p.x, p.y, 4., 4.], 26., 28.4);
    for v in SIDES {
        for u in [-2.7, -1.35, 0., 1.35, 2.7] {
            let q = p + v * 2.75 + v.perp() * u;
            s.block(OAK, [q.x, q.y, 0.2, 0.2], 26., 28.4);
        }
    }
    s.taper(SHINGLE, [p.x, p.y, 6.8, 6.8], 28.4, 31., [3., 3.]);
    s.steep(SHINGLE, p, [1.9, 30.6, 52.4], 8);
    // Four small spires round the big one say that this village could judge its own thieves.
    for (x, z) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        let q = p + 2.3 * Vec2::new(x, z);
        s.post(
            SHINGLE,
            q,
            &[(0.6, 28.6), (0.5, 31.), (0.7, 31.1), (0.05, 36.)],
            6,
        );
    }
    s.post(GOLD, p, &[(0.1, 52.), (0.4, 52.4), (0.1, 52.8)], 6);
    cross(s, p, 52.6, 1.5);
}

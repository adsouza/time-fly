//! The minaret of Kutlug Timur in Kunya-Urgench: 60 m of brick that narrows all the way up from
//! 12 m across, with the floors of the mosque it called to lying round its foot.
use super::*;

const TIP: f32 = 60.;

pub(super) fn minaret(s: &mut Site) {
    let new = s.phase == Some("new");
    s.block(if new { FLAGS } else { LOESS }, [0., 0., 56., 56.], 0., LOW);
    s.with_finish(Finish::Brick, |s| {
        let n = s.steps(28, 16, 8);
        let p = Vec2::ZERO;
        s.post(FIRED, p, &[(6.3, 0.), (6., 1.4)], n);
        banded(s, [BUFF, FIRED], p, [(6., 1.4), (4.2, 26.)], 9, n);
        banded(s, [BUFF, FIRED], p, [(4.2, 26.), (1.5, TIP)], 11, n);
        // Three bands of writing.
        for (y, r) in [(9.6, 5.52), (24., 4.48), (54., 2.1)] {
            s.post(CREAM, p, &[(r, y), (r - 0.06, y + 1.)], n);
        }
        s.block(NIGHT, [0., 5.45, 1.3, 0.5], 7., 9.4);
        if new {
            // A platform of wood for the call to prayer, and a small roof.
            s.post(TIMBER, p, &[(1.4, 58.6), (2.7, TIP), (2.7, TIP + 0.4)], n);
            for i in 0..6 {
                s.post(TIMBER, radial(i, 6) * 2.1, &[(0.14, TIP), (0.14, 62.8)], 4);
            }
            s.post(TURQUOISE, p, &[(2.6, 62.8), (1.7, 63.8), (0., 65.)], n);
        } else {
            s.post(WORN, p, &[(1.5, TIP), (0.7, TIP + 0.4)], n);
        }
    });
    if new {
        mosque(s);
    } else {
        for i in 0..5 {
            for k in 0..5 {
                let q = Vec2::new(i as f32 - 2., k as f32 - 2.) * 11.4;
                if q.length() > 9. && spread(i * 7 + k * 3) > 0.2 {
                    s.block(WORN, [q.x, q.y, 1.5, 1.5], 0., 1. + 0.5 * spread(i + k * 5));
                }
            }
        }
        for (i, x) in [-26., 26.].into_iter().enumerate() {
            stub(s, LOESS, [x, 0., 2., 50.], [0.8, 1.8], i * 3);
        }
    }
}

/// A flat roof on wooden posts, open in the middle where the minaret goes through.
fn mosque(s: &mut Site) {
    s.with_finish(Finish::Plaster, |s| {
        let at = [0., 0., 54., 54.];
        s.room(
            ADOBE,
            at,
            1.2,
            [0., 6.2],
            [[0.; 2], [0.; 2], [0.; 2], [5., 5.]],
        );
        s.slab_round(PLASTER, [0., 0., 53., 53.], &[[0., 4., 24., 30.]], 5.4, 5.9);
    });
    let n = s.steps(8, 5, 0);
    for i in 0..5 {
        for k in 0..5 {
            let q = Vec2::new(i as f32 - 2., k as f32 - 2.) * 11.4;
            let open = q.x.abs() < 11.9 && (q.y - 4.).abs() < 14.;
            if n > 0 && !open {
                s.post(TIMBER, q, &[(0.34, LOW), (0.28, 5.4)], n);
            }
        }
    }
}

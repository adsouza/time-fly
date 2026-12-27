//! Sulaiman-Too, the sacred mountain in the middle of Osh, a landmark for everyone who crossed the
//! Fergana valley. On its first peak stands the small white house of prayer that young Babur built
//! in 1510 or so, before he went off and founded the Mughal empire.
//!
//! `+z` looks east over the town, `-z` at the higher peaks behind.
use super::*;

const TOP: f32 = 7.;
const CRAG: Colour = [158, 146, 130];
const CRACK: Colour = [122, 112, 100];

pub(super) fn rock_house(s: &mut Site) {
    crag(s);
    if s.phase == Some("fallen") {
        for (i, [x, z, l, w]) in [
            [-2.2, 0., 0.8, 6.4],
            [2.2, -0.6, 0.8, 5.],
            [0., -3.2, 5.2, 0.8],
        ]
        .into_iter()
        .enumerate()
        {
            s.taper(
                PLASTER,
                [x, z, l, w],
                TOP - 1.,
                TOP + 1. + 0.5 * i as f32,
                [0.6 * l, 0.8 * w],
            );
        }
        for i in 0..s.steps(14, 8, 4) {
            let p = Vec2::new(7. * (spread(i * 3) - 0.5), 8. * (spread(i * 7) - 0.5));
            let r = 0.4 + 0.4 * spread(i);
            s.post(WORN, p, &[(r, TOP - 0.4), (0.5 * r, TOP + 0.8 * r)], 5);
        }
        return;
    }
    house(s);
    let modern = s.phase == Some("now");
    // Steps up from the town.
    let (a, b) = (Vec3::new(0., 0.2, 17.4), Vec3::new(0., TOP, 6.4));
    s.climb(if modern { FLAGS } else { CRAG }, a, b, 2.6, 0.);
    if modern {
        for side in [-1., 1.] {
            for i in 0..5 {
                let t = i as f32 / 4.;
                let p = a.lerp(b, t) + Vec3::new(side * 1.4, 0., 0.);
                s.beam(METAL, p, p + Vec3::Y * 1.1, 0.04);
            }
            let up = Vec3::new(side * 1.4, 1.1, 0.);
            s.rod(METAL, a + up, b + up, 0.04);
        }
        // Rags tied on by people with a wish.
        for i in 0..s.steps(12, 6, 0) {
            let c = [[206, 60, 58], [240, 236, 224], [62, 110, 176]][i % 3];
            let x = 4.2 + 0.36 * i as f32;
            s.block(c, [x, 1.6, 0.18, 0.05], TOP + 0.7, TOP + 1.3);
        }
        s.beam(
            TIMBER,
            Vec3::new(4., TOP - 1., 1.6),
            Vec3::new(4., TOP + 1.5, 1.6),
            0.07,
        );
        s.beam(
            TIMBER,
            Vec3::new(8.4, TOP - 2.4, 1.6),
            Vec3::new(8.4, TOP + 1.5, 1.6),
            0.07,
        );
        s.rod(
            TIMBER,
            Vec3::new(4., TOP + 1.4, 1.6),
            Vec3::new(8.4, TOP + 1.4, 1.6),
            0.03,
        );
    }
}

/// The room, a porch before it and a little dome.
fn house(s: &mut Site) {
    s.with_finish(Finish::Whitewash, |s| {
        let white = [236, 230, 216];
        s.block(FLAGS, [0., 0.6, 8., 11.4], TOP - 1.4, TOP + 0.1);
        s.block(white, [0., -1.4, 5.4, 5.8], TOP, TOP + 3.5);
        s.block(white, [0., -1.4, 5.8, 6.2], TOP + 3.5, TOP + 3.8);
        s.cupola(white, Vec2::new(0., -1.4), TOP + 3.8, 2.3, 1.9);
        if s.near() {
            let p = Vec2::new(0., 3.2);
            s.bay(white, p, TOP, [2.2, TOP + 3.1, TOP + 4.4], [2.4, 2.6], true);
        } else {
            s.block(white, [0., 3.2, 4.6, 2.6], TOP, TOP + 4.4);
        }
        s.panel(TIMBER, Vec2::new(0., 1.5), Vec2::Y, [1.2, 2.3], TOP);
        for side in [-1., 1.] {
            s.panel(
                NIGHT,
                Vec2::new(side * 2.7, -1.4),
                Vec2::X * side,
                [0.8, 1.3],
                TOP + 1.2,
            );
        }
    });
}

/// The peak, a rib of bare broken rock.
fn crag(s: &mut Site) {
    s.taper(CRAG, [0., 0.4, 16., 19.], 0., TOP - 0.1, [9., 12.4]);
    let n = s.steps(34, 18, 9);
    for i in 0..n {
        let out = radial(i, n);
        let away = 0.55 + 0.45 * spread(i * 7);
        let p = out * Vec2::new(17., 13.5) * away;
        if p.x.abs() < 2.8 && p.y > 0. {
            continue;
        }
        let h = (TOP + 1.2) * (1.12 - 0.72 * away) * (0.7 + 0.5 * spread(i * 3));
        let r = 2.2 + 2. * spread(i * 11);
        let c = if i % 3 == 0 { CRACK } else { CRAG };
        let line = [(r, 0.), (0.8 * r, 0.55 * h), (0.3 * r, h)];
        s.post(c, p, &line, 5 + i % 3);
    }
}

//! The Hotel Negresco on the sea front of Nice, under its pink dome. The front looks along `+z`.
use super::*;

const WHITE: Walls = Walls {
    wall: [240, 234, 222],
    trim: [250, 246, 238],
    roof: [120, 132, 136],
    pane: [74, 88, 100],
};
const PINK: Colour = [226, 122, 132];
const GREEN: Colour = [104, 148, 128];

pub(super) fn hotel(s: &mut Site) {
    s.block([206, 198, 184], [0., 0., 76., 82.], 0., LOW);
    let front = Range {
        walls: WHITE,
        plan: [0., 24., 64., 18.],
        foot: 0.,
        eaves: 21.,
        ridge: 29.,
        top: Top::Mansard,
        rows: &[[1.2, 3.4], [5.8, 2.6], [9.6, 2.6], [13.4, 2.6], [17.2, 2.4]],
        wide: 1.5,
        bay: 3.6,
        arched: false,
        dormers: true,
        chimneys: 5,
    };
    front.build(s);
    Range {
        plan: [-23., -8., 18., 52.],
        ..front
    }
    .build(s);
    Range {
        plan: [23., -8., 18., 52.],
        ..front
    }
    .build(s);
    Range {
        plan: [0., -26., 34., 16.],
        ridge: 26.,
        ..front
    }
    .build(s);
    // The glass roof of the great round room behind the front.
    s.block(WHITE.wall, [0., -1., 28., 32.], 0., 8.);
    s.with_finish(Finish::Glass, |s| {
        s.dome_on([170, 198, 200], [0., -1.], 8., 11., 5.)
    });
    for x in [-24., 0., 24.] {
        bay(s, x, if x == 0. { 13. } else { 10. });
    }
    corner(s);
    if s.near() {
        // The awnings, the balconies and the flags.
        for i in 0..14 {
            let x = -29. + 58. * i as f32 / 13.;
            s.loft(
                [70, 104, 150],
                Vec3::new(x, 4.3, 34.4),
                Vec3::new(x, 5.2, 33.4),
                Vec2::new(3., 1.4),
            );
        }
        for y in [9.3, 13.1] {
            s.block([92, 96, 98], [0., 33.5, 60., 0.9], y, y + 0.9);
        }
        for i in 0..9 {
            let x = -28. + 7. * i as f32;
            s.beam(OAK, Vec3::new(x, 21., 33.), Vec3::new(x, 24.6, 35.4), 0.07);
            let c = [[52, 78, 150], [236, 236, 232], [196, 52, 50]][i % 3];
            s.m.flags.push(
                timefly_landmarks_kit::flags::Flag::new(
                    Vec3::new(x, 24.4, 35.4),
                    1.4,
                    1.2,
                    0.08,
                    timefly_landmarks_kit::flags::Pattern::Solid(c),
                )
                .with_way(Vec2::Y),
            );
        }
        for i in 0..9 {
            palm(s, Vec2::new(-34. + 8.5 * i as f32, 39.));
        }
    }
}

/// A part of the front that stands out under a round-headed gable.
fn bay(s: &mut Site, x: f32, wide: f32) {
    s.block(WHITE.trim, [x, 33.2, wide, 1.4], 0., 22.4);
    for (y, high) in [(1., 4.4), (6.4, 6.), (13.4, 6.)] {
        for u in [-0.28, 0.28] {
            s.light(
                WHITE.pane,
                Vec3::new(x + u * wide, y, 33.9),
                Vec2::Y,
                [0.3 * wide, high],
                false,
            );
        }
    }
    let line = arch(wide, 4.4, false, s.steps(8, 5, 3));
    s.pierced(WHITE.trim, Vec3::new(x, 22.4, 32.4), Vec2::X, &line, 1.6);
    s.m.collide(Vec3::new(x, 23.8, 32.4), Vec3::new(0.7 * wide, 2.8, 1.6));
}

/// The round corner with the pink dome.
fn corner(s: &mut Site) {
    let p = [-31., 31.];
    let n = s.steps(28, 16, 10);
    let at = Vec2::from(p);
    s.post(WHITE.wall, at, &[(6.6, 0.), (6.6, 22.)], n);
    s.post(
        WHITE.trim,
        at,
        &[
            (7.1, 21.4),
            (7.1, 22.6),
            (6.2, 22.6),
            (6.2, 25.4),
            (6.9, 25.4),
            (6.9, 26.2),
        ],
        n,
    );
    let k = s.steps(12, 8, 6);
    for i in 0..k {
        let out = radial(i, k);
        if out.x > 0.5 && out.y < 0.6 || out.y < -0.6 {
            continue;
        }
        for [y, high] in [[1.2, 3.6], [6., 2.8], [10., 2.8], [14., 2.8], [18., 2.6]] {
            s.light(
                WHITE.pane,
                point(at + out * 6.5, y),
                out,
                [1.5, high],
                false,
            );
        }
        s.medal(WHITE.pane, point(at + out * 6.15, 24.), out, 0.8);
    }
    let dome = [
        (6.8, 26.2),
        (7.2, 28.),
        (6.9, 30.4),
        (5.8, 33.2),
        (4., 35.4),
        (1.9, 36.8),
        (1.3, 37.),
    ];
    s.turn(PINK, p, &dome);
    for i in 0..if s.near() { 8 } else { 0 } {
        let out = radial(2 * i + 1, 16);
        for w in dome[..6].windows(2) {
            s.rod(
                GREEN,
                point(at + out * (w[0].0 + 0.05), w[0].1),
                point(at + out * (w[1].0 + 0.05), w[1].1),
                0.2,
            );
        }
    }
    s.post(
        GREEN,
        at,
        &[
            (1.5, 36.8),
            (1.2, 37.2),
            (1.2, 39.2),
            (1.6, 39.4),
            (0.9, 40.8),
            (0., 42.4),
        ],
        10,
    );
}

fn palm(s: &mut Site, p: Vec2) {
    s.post([140, 116, 88], p, &[(0.34, LOW), (0.24, 7.)], 6);
    for i in 0..s.steps(9, 6, 0) {
        let out = radial(i, s.steps(9, 6, 1));
        let (a, b) = (point(p, 7.), point(p + out * 2.2, 7.5));
        s.rod([84, 124, 66], a, b, 0.14);
        s.rod([84, 124, 66], b, point(p + out * 3.4, 6.2), 0.11);
    }
}

//! The church of Saint John at Kaneo, small and round-shouldered, on a rock over Lake Ohrid.
//!
//! `+x` is east, `+z` south, where the lake lies below.
use super::*;

const TUFA: Colour = [206, 188, 154];
const BRICK: Colour = [178, 104, 72];
const TURF: Colour = [126, 134, 82];

pub(super) fn church(s: &mut Site) {
    let old = s.phase == Some("new");
    s.block(TURF, [0., 0., 30., 24.], 0., LOW);
    s.block(FLAGS, [-1., 1., 19., 14.], 0., LOW + 0.12);
    let mid = Vec2::new(0.6, 0.);
    s.with_finish(Finish::Stone, |s| {
        s.block(TUFA, [-0.3, 0., 10.6, 7.6], 0., 4.5);
        // Two arms cross under the dome.
        s.block(TUFA, [-0.3, 0., 10.6, 3.6], 4.5, 6.4);
        s.block(TUFA, [mid.x, 0., 3.6, 7.6], 4.5, 6.4);
        apse(s, TUFA, CLAY, Vec2::new(5., 0.), [1.7, 5.]);
        for z in [-2.6, 2.6] {
            apse(s, TUFA, CLAY, Vec2::new(5., z), [0.9, 4.]);
        }
    });
    for z in [-2.7, 2.7] {
        s.taper(CLAY, [-0.3, z, 11.2, 2.8], 4.5, 5.5, [11.2, 1.6]);
    }
    saddle(s, CLAY, [-0.3, 0., 10.6, 3.6], 6.4, 1.3);
    s.placed(mid, 0.5 * PI, |s| {
        saddle(s, CLAY, [0., 0., 7.6, 3.6], 6.4, 1.3)
    });
    courses(s, [-0.3, 0., 10.6, 7.6]);
    dome(s, mid);
    if s.near() {
        for z in [-1., 1.] {
            pane(
                s,
                NIGHT,
                Vec3::new(mid.x, 5., 3.8 * z),
                Vec2::Y * z,
                [0.6, 1.1],
            );
            pane(
                s,
                NIGHT,
                Vec3::new(-3.2, 2.2, 3.8 * z),
                Vec2::Y * z,
                [0.4, 1.1],
            );
        }
        s.panel(
            BEAM,
            Vec2::new(-5.6, 0.),
            Vec2::NEG_X,
            [1.3, 2.3],
            LOW + 0.1,
        );
    }
    if !old {
        // A low wall along the drop, and a cross of iron.
        s.block(RUBBLE, [0., 11.4, 28., 0.5], 0., 1.5);
        s.block(RUBBLE, [14.4, 4., 0.5, 14.], 0., 1.5);
    }
    for i in 0..s.steps(4, 3, 2) {
        s.cypress(
            Vec2::new(-12.5 + 2.7 * i as f32, -9.6),
            LOW,
            7. + 2. * spread(i),
        );
    }
}

/// Lines of brick between the stones.
fn courses(s: &mut Site, [x, z, l, w]: [f32; 4]) {
    if !s.full() {
        return;
    }
    for i in 0..5 {
        let y = 1.2 + 0.72 * i as f32;
        s.block(BRICK, [x, z, l + 0.06, w + 0.06], y, y + 0.1);
    }
}

/// The dome: eight tall windows, and eaves that go up and down like the hem of an umbrella.
fn dome(s: &mut Site, p: Vec2) {
    let (r, lo, hi) = (1.75, 7., 11.);
    s.post(TUFA, p, &[(r, lo - 0.8), (r, hi)], 8);
    let tip = point(p, hi + 2.2);
    for i in 0..8 {
        let way = |t: f32| Vec2::from_angle((i as f32 + t) * TAU / 8.);
        let low = [
            point(p + way(0.) * 1.98, hi - 0.1),
            point(p + way(1.) * 1.98, hi - 0.1),
        ];
        let peak = point(p + way(0.5) * 1.9, hi + 0.8);
        let part = s.m.part(CLAY);
        face(part, &[low[0], peak, tip], Vec3::Y);
        face(part, &[peak, low[1], tip], Vec3::Y);
        face(
            s.m.part(BRICK),
            &[low[0], low[1], peak],
            point(way(0.5), 0.),
        );
        if s.near() {
            let out = way(0.5);
            pane(
                s,
                NIGHT,
                point(p + out * r * 0.93, lo + 0.9),
                out,
                [0.42, 2.1],
            );
            s.beam(
                BRICK,
                point(p + way(0.) * r, lo),
                point(p + way(0.) * r, hi),
                0.12,
            );
        }
    }
    s.m.collide(point(p, hi + 0.9), Vec3::new(2.6, 1.8, 2.6));
    cross(s, p, hi + 2.1, 0.9);
}

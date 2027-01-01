//! The flint mines at Krzemionki, dug from about 3900 to 1600 BCE. The flint has stripes, and axes made of it
//! went 660 km. More than 4,000 pits are left as dents in a wood. The mines' place here is roughly right.
use super::*;

const CHALK: Colour = [226, 220, 202];
const EARTH: Colour = [148, 126, 92];
const THATCH: Colour = [176, 150, 98];
const TURF: Colour = [104, 126, 70];
/// The pits: `[x, z, how wide the heap is]`.
const PITS: [[f32; 3]; 9] = [
    [-24., -16., 8.],
    [-6., -21., 7.],
    [14., -17., 8.4],
    [28., -4., 7.],
    [-27., 5., 7.4],
    [-9., 0., 8.6],
    [9., 3., 8.],
    [-16., 20., 7.6],
    [18., 20., 8.],
];

pub(super) fn mines(s: &mut Site) {
    let work = s.phase == Some("work");
    s.block(if work { EARTH } else { TURF }, [0., 0., 80., 66.], 0., LOW);
    for (i, [x, z, r]) in PITS.into_iter().enumerate() {
        pit(s, Vec2::new(x, z), r, work, i);
    }
    if work {
        camp(s);
    } else {
        wood(s);
    }
}

/// A ring of broken chalk round a dark hole. Later the ring sinks and grass grows over it.
fn pit(s: &mut Site, p: Vec2, r: f32, work: bool, i: usize) {
    let n = s.steps(14, 10, 8);
    let c = if work { CHALK } else { TURF };
    let high = LOW + if work { 1.7 } else { 0.8 };
    for k in 0..n {
        let at = |q: f32, k: usize| p + Vec2::from_angle(TAU * k as f32 / n as f32) * q;
        let ring = [(r, LOW), (0.72 * r, high), (0.42 * r, LOW + 0.05)];
        for w in ring.windows(2) {
            let [(a, ya), (b, yb)] = [w[0], w[1]];
            let quad = [
                point(at(a, k), ya),
                point(at(a, k + 1), ya),
                point(at(b, k + 1), yb),
                point(at(b, k), yb),
            ];
            face(s.m.part(c), &quad, Vec3::Y);
        }
    }
    s.post(
        if work { DARK } else { EARTH },
        p,
        &[(0.42 * r, LOW), (0.4 * r, LOW + 0.06)],
        n,
    );
    if !work {
        return;
    }
    if i.is_multiple_of(2) {
        // A ladder of notched logs, and a roof of branches against the rain.
        s.beam(
            OAK,
            point(p, LOW),
            point(p + Vec2::new(2.4, 1.2), LOW + 2.6),
            0.24,
        );
        for side in [-1., 1.] {
            let a = p + Vec2::new(0.4 * r * side, 0.);
            s.rod(OAK, point(a, LOW), point(a, LOW + 3.6), 0.12);
        }
        let quad = [
            point(p + Vec2::new(-0.5 * r, -0.44 * r), LOW + 2.6),
            point(p + Vec2::new(0.5 * r, -0.44 * r), LOW + 2.6),
            point(p + Vec2::new(0.5 * r, 0.3 * r), LOW + 3.9),
            point(p + Vec2::new(-0.5 * r, 0.3 * r), LOW + 3.9),
        ];
        face(s.m.part(THATCH), &quad, Vec3::Y);
        face(
            s.m.part(THATCH),
            &[quad[3], quad[2], quad[1], quad[0]],
            Vec3::NEG_Y,
        );
    }
}

fn camp(s: &mut Site) {
    for (x, z) in [(1., 14.), (3., 27.)] {
        let p = Vec2::new(x, z);
        s.steep(THATCH, p, [2.8, LOW, LOW + 4.2], 9);
        s.light(
            DARK,
            point(p + Vec2::NEG_X * 2.3, LOW),
            Vec2::NEG_X,
            [1.1, 1.7],
            true,
        );
    }
    // Lumps of flint by the pits, dark with light stripes.
    for i in 0..18_usize {
        let a = 2.4 * i as f32;
        let p = Vec2::new(1., 8.) + Vec2::from_angle(a) * (1. + 0.16 * i as f32);
        let c = if i.is_multiple_of(3) {
            [196, 190, 176]
        } else {
            [104, 100, 98]
        };
        s.boulder(c, p, LOW, 0.4);
    }
    for (x, z, yaw) in [
        (-2., 9., 0.4),
        (3.4, 6., 2.6),
        (-14., -9., 1.4),
        (20., 8., 3.),
        (4., 11., -1.),
    ] {
        s.seated(
            [168, 120, 84],
            Vec2::new(x, z),
            Vec2::from_angle(yaw),
            LOW,
            1.,
        );
    }
}

fn wood(s: &mut Site) {
    for i in 0..22 {
        let a = 2.4 * i as f32;
        let p = Vec2::new(36. * (0.24 * i as f32).fract() - 18., 0.) + Vec2::from_angle(a) * 19.;
        if PITS
            .iter()
            .all(|[x, z, r]| p.distance(Vec2::new(*x, *z)) > 0.6 * r)
        {
            tree(s, p, 11. + (i % 4) as f32, i % 2);
        }
    }
    // The way down for visitors.
    let p = Vec2::new(32., 24.);
    s.block(OAK, [p.x, p.y, 7., 5.], 0., 3.2);
    s.ridged(THATCH, [p.x, p.y, 8., 6.], 3.2, 2.2);
    s.square_pane(
        DARK,
        point(p + Vec2::NEG_X * 3.56, LOW),
        Vec2::NEG_X,
        [1.8, 2.3],
    );
}

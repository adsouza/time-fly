//! Itsukushima: a shrine on legs in the sea, so that nobody has to stand on the holy island. `+z`
//! looks out to sea, north-west, along the way to the great torii. The model's nought is the sea.
use super::*;

/// The decks' floor over the water at high tide.
const FLOOR: f32 = 1.7;
const STAGE: f32 = FLOOR + 0.25;

/// How far the sea stands over the sand that the model is laid on.
const SEA: f32 = 2.5;

pub(super) fn shrine(s: &mut Site) {
    let before = std::mem::take(&mut s.m);
    over_the_sea(s);
    let mut laid = std::mem::replace(&mut s.m, before);
    laid.raise(SEA);
    s.m.extend_placed(laid, Vec2::ZERO, 0.);
}

fn over_the_sea(s: &mut Site) {
    let old = s.phase == Some("taira");
    great_torii(s, old);
    halls(s);
    stage(s);
    guest_shrine(s);
    ways(s);
    let small = [
        ([26., -113.5, 7., 8.], 4.6, 4.2),
        ([45.5, -120., 6., 6.], 4., 3.6),
        ([-52., -111.5, 17., 9.], 4.4, 4.4),
        ([67., -65., 14., 10.], 4., 4.2),
    ];
    // The noh stage's green room came with the stage.
    for (at, tall, rise) in small.into_iter().take(if old { 3 } else { 4 }) {
        deck(s, [at[0], at[1], at[2] + 2., at[3] + 2.], FLOOR);
        s.shut_room(SHRINE, at, [FLOOR, FLOOR + tall], 3);
        s.irimoya(SHRINE, at, FLOOR + tall, [1.7, rise]);
    }
    // A plank way to the two small shrines behind.
    deck(s, [37., -111., 14., 2.6], FLOOR);
    if !old {
        noh_stage(s);
    }
}

/// A floor of boards at `y` on short legs that stand in the sea.
fn deck(s: &mut Site, [x, z, l, w]: [f32; 4], y: f32) {
    s.block([172, 146, 112], [x, z, l, w], y - 0.32, y);
    let apart = [3.6, 6., 12.][s.steps(0, 1, 2)];
    let n = [(l / apart).ceil(), (w / apart).ceil()];
    for i in 0..=n[0] as usize {
        for k in 0..=n[1] as usize {
            let u = (l - 0.8) * (i as f32 / n[0] - 0.5);
            let v = (w - 0.8) * (k as f32 / n[1] - 0.5);
            s.block(GRANITE, [x + u, z + v, 0.34, 0.34], -2.4, y - 0.3);
        }
    }
}

/// A red rail round a deck, but for its back.
fn railing(s: &mut Site, [x, z, l, w]: [f32; 4], y: f32) {
    if !s.near() {
        return;
    }
    for h in [0.45, 0.85] {
        s.block(VERMILION, [x, z + 0.5 * w, l, 0.12], y + h, y + h + 0.12);
        for v in [-1., 1.] {
            s.block(
                VERMILION,
                [x + v * 0.5 * l, z, 0.12, w],
                y + h,
                y + h + 0.12,
            );
        }
    }
}

/// The torii, which stands on the sand by its own weight. Six legs; the two big ones are whole
/// camphor trees.
fn great_torii(s: &mut Site, old: bool) {
    s.placed(Vec2::new(0., 125.), 0., |s| {
        let size = if old { 0.92 } else { 1. };
        s.torii([VERMILION, BARK], 11. * size, [-0.6, 15.6 * size]);
        for x in [-5.4, 5.4] {
            for z in [-4.3, 4.3] {
                let q = Vec2::new(x * size, z * size);
                s.post(VERMILION, q, &[(0.45, -0.6), (0.4, 7.4)], s.steps(9, 7, 5));
                s.block(BARK, [q.x, q.y, 1.4, 1.4], 7.3, 7.6);
            }
            for y in [2.6, 6.] {
                s.block(VERMILION, [x * size, 0., 0.36, 9.6 * size], y, y + 0.5);
            }
        }
        if !old && s.near() {
            // The tablet with the shrine's name.
            s.block([44, 52, 48], [0., 0.5, 1.7, 0.24], 10.6, 13.);
            s.block(GILT, [0., 0.66, 1.2, 0.06], 10.9, 12.7);
        }
    });
}

/// The main hall, the hall of worship in front of it, and the one to be made clean in.
fn halls(s: &mut Site) {
    deck(s, [0., -110., 34., 20.], FLOOR);
    let lo = FLOOR + 0.6;
    s.block(SHRINE.post, [0., -110., 25., 13.], FLOOR, lo);
    s.shut_room(SHRINE, [0., -110.5, 23.6, 11.], [lo, lo + 5.4], 8);
    s.nagare(SHRINE, [0., -110.5, 29.], [8.8, 9.4], [lo + 5.6, 6.2]);
    deck(s, [0., -90., 36., 21.], FLOOR);
    s.posts(
        SHRINE.post,
        [0., -90., 30., 14.],
        [FLOOR, FLOOR + 4.6],
        [10, 4],
        0.5,
    );
    s.irimoya(SHRINE, [0., -90., 30., 14.], FLOOR + 4.7, [2.8, 5.6]);
    deck(s, [1., -70.5, 16., 19.], FLOOR);
    s.posts(
        SHRINE.post,
        [1., -70.5, 12., 14.6],
        [FLOOR, FLOOR + 4.4],
        [4, 6],
        0.45,
    );
    s.irimoya(SHRINE, [1., -70.5, 12., 14.6], FLOOR + 4.5, [2.2, 4.8]);
}

/// The open deck with the dancers' stage on it, two houses for the musicians, and a tongue that
/// points at the torii.
fn stage(s: &mut Site) {
    deck(s, [0., -53., 46., 18.], FLOOR);
    railing(s, [0., -53., 46., 18.], FLOOR);
    deck(s, [0., -36., 27., 16.], FLOOR);
    deck(s, [0., -24.5, 5., 8.], FLOOR);
    railing(s, [0., -36., 27., 16.], FLOOR);
    s.block([52, 40, 38], [0., -56., 6.4, 5.4], FLOOR, STAGE);
    for v in [-1., 1.] {
        for h in [0.3, 0.75] {
            s.block(
                VERMILION,
                [v * 3.2, -56., 0.14, 5.4],
                STAGE + h,
                STAGE + h + 0.14,
            );
        }
        let house = [v * 17.5, -45.5, 9., 3.8];
        s.shut_room(SHRINE, house, [FLOOR, FLOOR + 2.8], 3);
        s.irimoya(SHRINE, house, FLOOR + 2.8, [1., 2.4]);
        let small = [v * 8.4, -40.5, 3., 3.];
        s.shut_room(SHRINE, small, [FLOOR, FLOOR + 2.4], 1);
        s.irimoya(SHRINE, small, FLOOR + 2.4, [1., 2.]);
        let lamp = [
            (0.3, FLOOR),
            (0.12, FLOOR + 0.4),
            (0.12, FLOOR + 1.3),
            (0.36, FLOOR + 1.5),
            (0.36, FLOOR + 2.),
            (0., FLOOR + 2.5),
        ];
        s.post(
            [92, 112, 98],
            Vec2::new(v * 3.6, -29.6),
            &lamp,
            s.steps(8, 6, 4),
        );
    }
}

/// The shrine of the guest gods, side on to the others.
fn guest_shrine(s: &mut Site) {
    s.placed(Vec2::new(-62., -66.), -0.5 * PI, |s| {
        // Its front (`+z` here) looks along the main axis, to the north-east.
        deck(s, [0., -12.5, 21., 14.], FLOOR);
        let lo = FLOOR + 0.5;
        s.shut_room(SHRINE, [0., -13., 15., 7.], [lo, lo + 4.], 5);
        s.nagare(SHRINE, [0., -13., 19.], [6., 6.4], [lo + 4.2, 4.6]);
        deck(s, [0., 5., 25., 13.], FLOOR);
        s.posts(
            SHRINE.post,
            [0., 5., 21., 8.6],
            [FLOOR, FLOOR + 4.],
            [7, 3],
            0.42,
        );
        s.irimoya(SHRINE, [0., 5., 21., 8.6], FLOOR + 4.1, [2., 4.2]);
        deck(s, [0., 15.5, 9., 8.], FLOOR);
        s.posts(
            SHRINE.post,
            [0., 15.5, 7., 6.],
            [FLOOR, FLOOR + 3.6],
            [2, 2],
            0.4,
        );
        s.irimoya(SHRINE, [0., 15.5, 7., 6.], FLOOR + 3.7, [1.4, 3.]);
    });
}

/// The covered ways that go round corners all the way in and all the way out, and two bridges.
fn ways(s: &mut Site) {
    let runs: &[&[[f32; 2]]] = &[
        &[[9., -75.], [68., -75.], [68., -104.]],
        &[[26., -77.], [26., -106.]],
        &[[70., -78.], [82., -78.]],
        &[[-7., -75.], [-49.5, -75.]],
        &[[-49.5, -78.], [-49.5, -103.]],
        &[[-23., -78.], [-23., -101.], [-46., -101.]],
    ];
    for run in runs {
        for w in run.windows(2) {
            let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
            let mid = 0.5 * (a + b);
            let size = (b - a).abs() + 4.2;
            deck(s, [mid.x, mid.y, size.x, size.y], FLOOR);
            s.covered_way(SHRINE, [a, b], 4., [FLOOR, 3.], false);
            if s.full() {
                // Bronze lanterns between the posts.
                let n = (a.distance(b) / 6.) as usize;
                for i in 0..n {
                    let q = a.lerp(b, (i as f32 + 0.5) / n as f32);
                    s.block(
                        [92, 112, 98],
                        [q.x, q.y, 0.34, 0.34],
                        FLOOR + 2.1,
                        FLOOR + 2.7,
                    );
                }
            }
        }
    }
    // The arched bridge, for the emperor's messengers, and the long flat one.
    let n = s.steps(12, 8, 5);
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|k| k as f32 / n as f32);
        let y = |t: f32| FLOOR + 3.4 * (PI * t).sin().max(0.);
        let (z0, z1) = (-105. - 24. * a, -105. - 24. * b);
        let hi = y(0.5 * (a + b));
        s.block(VERMILION, [68., 0.5 * (z0 + z1), 4., z0 - z1], hi - 0.5, hi);
        for v in [-1., 1.] {
            let foot = |z: f32, t: f32| Vec3::new(68. + v * 1.9, y(t) + 0.9, z);
            s.rod(VERMILION, foot(z0, a), foot(z1, b), 0.12);
        }
        if i % 2 == 1 {
            for v in [-1.6, 1.6] {
                s.block(VERMILION, [68. + v, z0, 0.4, 0.4], -2.4, y(a) - 0.3);
            }
        }
    }
    deck(s, [24., -129., 3.4, 17.], FLOOR);
}

/// The noh stage, the only one in the sea. It floats a little when the tide is very high.
fn noh_stage(s: &mut Site) {
    let at = [48.5, -57., 6.6, 6.6];
    let lo = FLOOR + 0.5;
    deck(s, [48.5, -57., 8., 8.], lo);
    let plain = Style {
        post: WOOD,
        gable: [150, 124, 92],
        ..SHRINE
    };
    s.posts(plain.post, at, [lo, lo + 3.8], [1, 1], 0.34);
    s.irimoya(plain, at, lo + 3.8, [1.7, 4.]);
    // The bridge that the ghosts come in by.
    deck(s, [55.5, -61., 7., 2.6], lo);
    s.covered_way(
        plain,
        [Vec2::new(52., -61.), Vec2::new(60., -61.)],
        2.4,
        [lo, 2.7],
        false,
    );
}

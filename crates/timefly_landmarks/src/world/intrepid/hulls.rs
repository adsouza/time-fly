//! Hulls lofted between stations, and the two warships moored with the Intrepid: the missile
//! submarine Growler and the destroyer Edson.
use super::super::*;

/// The paint of a hull below its waterline, and the black band along it.
pub(super) const ANTIFOULING: Colour = [112, 58, 50];
pub(super) const BOOT_TOP: Colour = [52, 55, 58];
/// The Navy's haze grey, and the darker grey of its decks.
pub(super) const HAZE: Colour = [140, 149, 154];
pub(super) const DECK: Colour = [104, 110, 113];

/// A cut across a hull: where along the ship, and the height and half-width of its side from the
/// keel to the deck.
pub(in crate::world) struct Station<const N: usize>(pub f32, pub [[f32; 2]; N]);

/// A hull through `stations`, from its stern to its bow (`+x`) about the line `z`, each band
/// between two of its lines in one of `paint`, under a deck of its own.
pub(in crate::world) fn hull<const N: usize>(
    s: &mut Site,
    z: f32,
    stations: &[Station<N>],
    paint: &[Colour],
    deck: Colour,
) {
    let at =
        |st: &Station<N>, k: usize, side: f32| Vec3::new(st.0, st.1[k][0], z + side * st.1[k][1]);
    for side in [-1., 1.] {
        for (k, colour) in paint.iter().enumerate() {
            let part = s.m.round_part(*colour);
            for w in stations.windows(2) {
                let [a, b] = [&w[0], &w[1]];
                let ring = [
                    at(a, k, side),
                    at(b, k, side),
                    at(b, k + 1, side),
                    at(a, k + 1, side),
                ];
                // The flare at the bow twists a band, so each half of it faces its own way.
                for half in [[0, 1, 2], [0, 2, 3]] {
                    face(part, &half.map(|i| ring[i]), Vec3::Z * side);
                }
            }
        }
    }
    for (k, colour, up) in [(0, paint[0], Vec3::NEG_Y), (N - 1, deck, Vec3::Y)] {
        let part = s.m.part(colour);
        for w in stations.windows(2) {
            let [a, b] = [&w[0], &w[1]];
            face(
                part,
                &[at(a, k, -1.), at(b, k, -1.), at(b, k, 1.), at(a, k, 1.)],
                up,
            );
        }
    }
    for (st, out) in [
        (&stations[0], Vec3::NEG_X),
        (&stations[stations.len() - 1], Vec3::X),
    ] {
        for (k, colour) in paint.iter().enumerate() {
            face(
                s.m.part(*colour),
                &[
                    at(st, k, -1.),
                    at(st, k, 1.),
                    at(st, k + 1, 1.),
                    at(st, k + 1, -1.),
                ],
                out,
            );
        }
    }
    for w in stations.windows(2) {
        for k in 0..N - 1 {
            let mean =
                |i: usize| (w[0].1[k][i] + w[1].1[k][i] + w[0].1[k + 1][i] + w[1].1[k + 1][i]) / 4.;
            let lo = (w[0].1[k][0] + w[1].1[k][0]) / 2.;
            let hi = (w[0].1[k + 1][0] + w[1].1[k + 1][0]) / 2.;
            s.m.collide(
                Vec3::new((w[0].0 + w[1].0) / 2., (lo + hi) / 2., z),
                Vec3::new(w[1].0 - w[0].0, hi - lo, 2. * mean(1)),
            );
        }
    }
}

/// USS Growler (1958), 96.8 m long, her bow toward `+x`: two missile hangars bulge out of the
/// foredeck, and a Regulus stands on the launcher between them and the sail.
pub(super) fn growler(s: &mut Site) {
    const BLACK: Colour = [58, 62, 65];
    let stations = [
        Station(-48.4, [[-1.6, 0.1], [-1., 0.4], [0.3, 0.4], [1., 0.2]]),
        Station(-40., [[-4.5, 0.6], [-1.2, 2.4], [0.3, 2.3], [1.6, 1.4]]),
        Station(-24., [[-5.2, 1.6], [-1.6, 4.1], [0.3, 3.9], [2.2, 2.2]]),
        Station(12., [[-5.4, 1.8], [-1.6, 4.15], [0.3, 4.], [2.6, 2.4]]),
        Station(20., [[-5.4, 1.8], [-1.4, 4.15], [0.6, 4.1], [3.4, 3.]]),
        Station(38., [[-5., 1.2], [-1.2, 3.4], [0.8, 3.8], [4.2, 3.1]]),
        Station(45., [[-3.6, 0.3], [-1., 1.4], [0.8, 1.7], [4., 1.3]]),
        Station(48.4, [[-1., 0.1], [-0.4, 0.2], [0.8, 0.3], [3.6, 0.3]]),
    ];
    hull(s, 0., &stations, &[BLACK, BLACK, BLACK], BLACK);
    // The hangars' rounded backs, with their doors facing aft down the launcher.
    for z in [-1.55, 1.55] {
        let part = s.m.round_part(BLACK);
        crate::geometry::taper(
            part,
            Vec3::new(20., 3.2, z),
            Vec3::new(40., 3.5, z * 0.7),
            1.75,
            1.1,
        );
        s.m.collide(Vec3::new(30., 3.8, z), Vec3::new(20., 2.4, 2.8));
    }
    // The sail, its planes, and the masts over it.
    let sail = [
        [-2., 0.],
        [0., -1.1],
        [7., -1.1],
        [9., 0.],
        [7., 1.1],
        [0., 1.1],
    ]
    .map(|[x, z]| Vec2::new(x, z));
    s.polygon(BLACK, &sail, 2.2, 8.8);
    if s.near() {
        s.block(DARK, [6.6, 0., 1., 1.2], 8.8, 9.7);
        for (x, top) in [(1.2, 12.2), (3., 13.6), (4.6, 11.4)] {
            s.beam(HAZE, Vec3::new(x, 8.8, 0.), Vec3::new(x, top, 0.), 0.14);
        }
        // The Regulus on its launcher: blue and red, with its wings folded.
        s.block(DARK, [14., 0., 5., 1.2], 2.6, 3.7);
        let part = s.m.round_part([44, 72, 128]);
        crate::geometry::taper(
            part,
            Vec3::new(9.8, 4.5, 0.),
            Vec3::new(18.8, 4.5, 0.),
            0.72,
            0.5,
        );
        s.m.collide(Vec3::new(14.3, 4.5, 0.), Vec3::new(9., 1.4, 1.4));
        let part = s.m.part([172, 52, 46]);
        for z in [-0.9, 0.9] {
            part.cuboid(
                Vec3::new(13., 5., z),
                Vec3::new(2.6, 1.5, 0.1),
                Quat::IDENTITY,
            );
        }
        part.cuboid(
            Vec3::new(10.4, 5.8, 0.),
            Vec3::new(1.4, 1.6, 0.1),
            Quat::IDENTITY,
        );
    }
}

/// USS Edson (1958), 127.5 m long, her bow toward `+x`: three single five-inch guns, two raked
/// funnels and two tripod masts.
pub(super) fn edson(s: &mut Site) {
    let paint = [ANTIFOULING, BOOT_TOP, HAZE];
    let stations = [
        Station(-63.7, [[-1., 1.5], [-0.3, 4.2], [0.5, 5.], [3.4, 5.6]]),
        Station(-50., [[-4., 1.8], [-0.4, 5.9], [0.5, 6.1], [3.4, 6.3]]),
        Station(-20., [[-4.6, 3.2], [-0.4, 6.8], [0.5, 6.85], [3.5, 6.85]]),
        Station(15., [[-4.6, 3.], [-0.4, 6.5], [0.5, 6.6], [4., 6.8]]),
        Station(40., [[-4.6, 1.2], [-0.4, 3.6], [0.5, 3.9], [5.4, 5.5]]),
        Station(56., [[-4.4, 0.3], [-0.4, 1.1], [0.5, 1.3], [6.6, 3.2]]),
        Station(61., [[-1., 0.1], [-0.4, 0.2], [0.5, 0.3], [7.1, 1.6]]),
        Station(63.7, [[3., 0.1], [3.6, 0.15], [4.2, 0.2], [7.4, 0.3]]),
    ];
    hull(s, 0., &stations, &paint, DECK);
    // Superstructure from aft to forward: `[x, z, l, w]`, foot and top.
    for (plan, lo, hi) in [
        ([-24., 0., 40., 9.6], 3.4, 6.2),
        ([-31., 0., 13., 7.], 6.2, 8.8),
        ([13., 0., 34., 10.4], 3.6, 6.6),
        ([20., 0., 18., 9.], 6.6, 9.4),
        ([21.5, 0., 12., 7.6], 9.4, 12.2),
    ] {
        s.block(HAZE, plan, lo, hi);
    }
    for x in [-14., 6.] {
        s.taper(HAZE, [x, 0., 7., 4.4], 6.2, 14.5, [5.2, 3.4]);
        s.block(BOOT_TOP, [x, 0., 5.3, 3.5], 14.5, 15.3);
    }
    if !s.near() {
        return;
    }
    s.block(GLASS, [27.6, 0., 0.3, 7.], 10.4, 11.5);
    s.roundel(HAZE, [23., 0.], &[(1.6, 12.2), (1.9, 13.6), (1.2, 14.8)]);
    // The guns: one on the foredeck, two stepped up the after deck.
    for (x, y, way) in [(39., 5.2, 1.), (-38., 6.2, -1.), (-51., 3.4, -1.)] {
        s.taper(HAZE, [x, 0., 5., 3.6], y, y + 2.7, [3.6, 2.6]);
        let muzzle = Vec3::new(x + way * 9., y + 2.3, 0.);
        s.beam(HAZE, Vec3::new(x + way * 1.8, y + 1.7, 0.), muzzle, 0.14);
    }
    for (x, foot, top) in [(12.5, 6.6, 31.), (-20., 6.2, 27.)] {
        let head = Vec3::new(x, top, 0.);
        s.beam(HAZE, Vec3::new(x, foot, 0.), head, 0.26);
        for z in [-3.2, 3.2] {
            let knee = Vec3::new(x, foot + (top - foot) * 0.7, 0.);
            s.beam(HAZE, Vec3::new(x - 4.4, foot, z), knee, 0.2);
        }
        let yard = foot + (top - foot) * 0.78;
        s.beam(
            HAZE,
            Vec3::new(x, yard, -4.2),
            Vec3::new(x, yard, 4.2),
            0.13,
        );
        s.block(METAL, [x + 0.6, 0., 0.4, 4.6], yard + 1.2, yard + 3.);
    }
}

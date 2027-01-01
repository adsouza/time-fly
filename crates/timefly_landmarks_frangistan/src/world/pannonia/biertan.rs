//! The fortified church of Biertan: a great hall of a church on a hill, with three rings of wall and seven
//! towers round it, because the king was far away and the Ottomans weren't. `+x` is east.
use super::*;

const RENDER: Colour = [228, 220, 200];
const ROUGH: Colour = [188, 172, 144];
/// How high the ring round the church lies above the outer one.
const HILL: f32 = 7.;

pub(super) fn church(s: &mut Site) {
    let all = s.phase.unwrap_or("now");
    let [outer, middle, inner] = rings();
    s.polygon(GRASS, &outer, 0., 0.62);
    s.polygon(GRASS, &middle, 0., 3.4);
    s.with_finish(Finish::Stone, |s| {
        s.polygon(ROUGH, &inner, 0., HILL - 0.1);
        ringed(s, ROUGH, &inner, [HILL - 0.2, HILL + 3.6], 1.1, false);
        ringed(s, ROUGH, &middle, [0., 7.6], 1.1, false);
        if all != "church" {
            ringed(s, ROUGH, &outer, [0., 5.4], 1.1, false);
        }
        for i in 0..inner.len() {
            // Arches lean from the middle ring against the inner one.
            let [a, b] = [inner[i], inner[(i + 1) % inner.len()]];
            let v = (b - a).normalize().perp() * -1.;
            for t in [0.3, 0.7] {
                let p = a.lerp(b, t);
                s.beam(ROUGH, point(p, HILL + 1.), point(p + v * 6., 3.), 0.6);
            }
        }
    });
    for ring in [&inner, &middle] {
        for i in 0..ring.len() {
            let [a, b] = [ring[i], ring[(i + 1) % ring.len()]];
            let y = if ring == &inner { HILL + 3.6 } else { 7.6 };
            s.strip(TILES, [a, b], [y, y + 0.35], 1.8);
        }
    }
    s.polygon(GRASS, &inner.map(|p| p * 0.97), HILL - 0.2, HILL);
    hall_church(s, all != "now");
    towers(s, all);
    stair(s);
    for (i, p) in [(-24., -44.), (34., 36.), (-44., 14.), (10., 44.)]
        .iter()
        .enumerate()
    {
        tree(s, Vec2::from(*p), 8. + (i % 3) as f32, i);
    }
}

fn rings() -> [[Vec2; 8]; 3] {
    let shape = |l: f32, w: f32| {
        [
            (-1., -0.5),
            (-0.55, -1.),
            (0.5, -1.),
            (1., -0.55),
            (1., 0.5),
            (0.55, 1.),
            (-0.6, 1.),
            (-1., 0.55),
        ]
        .map(|(x, z)| Vec2::new(l * x, w * z))
    };
    [shape(56., 53.), shape(42., 39.), shape(31., 26.)]
}

/// A nave as wide as it's high under one enormous roof, and a choir with a roof of its own.
fn hall_church(s: &mut Site, fighting: bool) {
    let y = HILL;
    let eaves = y + 13.;
    s.block(RENDER, [-8., 0., 28., 22.], y - 0.1, eaves);
    s.block(RENDER, [12., 0., 14., 11.], y - 0.1, eaves);
    let end = [
        Vec2::new(18.9, -5.5),
        Vec2::new(22.4, -2.4),
        Vec2::new(22.4, 2.4),
        Vec2::new(18.9, 5.5),
    ];
    s.polygon(RENDER, &end, y - 0.1, eaves);
    for side in [-1., 1.] {
        let v = Vec2::new(0., side);
        for u in bays(26., 5) {
            let at = Vec2::new(-8. + u, side * 11.05);
            s.light(PANE, point(at, y + 3.4), v, [1.9, 7.4], true);
            s.taper(
                ROUGH,
                [at.x + 2.6, side * 12., 1.2, 2.2],
                y,
                y + 9.,
                [1.2, 0.4],
            );
        }
        for u in bays(12., 3) {
            let at = Vec2::new(12. + u, side * 5.55);
            s.light(PANE, point(at, y + 3.4), v, [1.5, 7.], true);
            s.taper(
                ROUGH,
                [at.x + 2., side * 6.3, 1., 1.8],
                y,
                y + 9.,
                [1., 0.4],
            );
        }
    }
    s.light(
        PANE,
        Vec3::new(22.45, y + 3.4, 0.),
        Vec2::X,
        [1.6, 7.],
        true,
    );
    let west = Vec3::new(-22.06, y, 0.);
    s.light(ROUGH, west, Vec2::NEG_X, [3.6, 5.4], true);
    s.light(OAK, west - Vec3::X * 0.06, Vec2::NEG_X, [2.6, 4.2], true);
    s.taper(
        TILES,
        [-8., 0., 29.4, 23.6],
        eaves - 0.1,
        eaves + 14.,
        [22., 0.4],
    );
    s.taper(
        TILES,
        [14.6, 0., 17., 12.8],
        eaves - 0.1,
        eaves + 9.4,
        [11., 0.3],
    );
    if fighting {
        // A gallery for archers ran round the top of the choir until 1803.
        s.with_finish(Finish::Timber, |s| {
            s.block(TIMBER, [13., 0., 17.4, 13.6], eaves - 1.8, eaves + 1.4);
            s.taper(
                TILES,
                [13., 0., 18.6, 14.8],
                eaves + 1.3,
                eaves + 10.,
                [11., 0.3],
            );
        });
        for side in [-1., 1.] {
            let v = Vec2::new(0., side);
            for u in bays(16., 7) {
                let at = Vec3::new(13. + u, eaves - 0.6, side * 6.85);
                s.square_pane(DARK, at, v, [0.7, 0.8]);
            }
        }
    }
}

fn towers(s: &mut Site, phase: &str) {
    let wall = [RENDER, TILES];
    // The clock tower, the town hall's, the Catholics', the one with the tombs, and the bacon's.
    watch_tower(s, wall, [-3.5, -28., 8., 8.], [0., 19., 27.]);
    s.post(TIMBER, Vec2::new(-3.5, -28.), &[(0.9, 25.), (0.9, 28.)], 6);
    s.steep(TILES, Vec2::new(-3.5, -28.), [1.3, 28., 31.6], 6);
    for v in [Vec2::NEG_Y, Vec2::NEG_X] {
        let at = Vec2::new(-3.5, -28.) + v * 4.08;
        s.medal(LIME, point(at, 14.4), v, 1.1);
        s.medal(DARK, point(at + v * 0.06, 14.4), v, 0.9);
    }
    watch_tower(s, wall, [-31., -8., 8., 8.], [0., 15., 20.]);
    watch_tower(s, wall, [-5., 26., 8., 7.6], [0., 15.4, 22.]);
    watch_tower(s, wall, [24., -21., 7., 7.], [0., 15., 21.4]);
    watch_tower(s, wall, [27., 14., 7., 6.6], [0., 13.4, 19.4]);
    if phase != "church" {
        watch_tower(s, wall, [-44., 30., 6.6, 6.6], [0., 10., 15.]);
        s.light(
            OAK,
            Vec3::new(-47.4, LOW, 30.),
            Vec2::NEG_X,
            [2.6, 3.6],
            true,
        );
        watch_tower(s, wall, [-52., -16., 7., 7.], [0., 10.4, 14.6]);
    }
    // The wooden house for the bells.
    s.with_finish(Finish::Timber, |s| {
        s.block(SHINGLES, [9., -21., 5.6, 5.6], HILL, HILL + 7.);
        s.taper(
            SHINGLES,
            [9., -21., 7., 7.],
            HILL + 6.9,
            HILL + 12.,
            [0.3, 0.3],
        );
    });
}

/// The covered stair that climbs from the square to the church.
fn stair(s: &mut Site) {
    let [a, b] = [Vec2::new(-20., -51.), Vec2::new(-9., -27.)];
    let n = 10;
    s.with_finish(Finish::Timber, |s| {
        for i in 0..n {
            let [p, q] = [i, i + 1].map(|k| a.lerp(b, k as f32 / n as f32));
            let y = 0.7 + HILL * i as f32 / n as f32;
            s.strip(TIMBER, [p, q], [0., y + 2.8], 3.);
            s.strip(TILES, [p, q], [y + 2.8, y + 3.3], 3.8);
            s.strip(TILES, [p, q], [y + 3.3, y + 3.8], 2.);
        }
    });
    let v = (a - b).normalize();
    s.light(DARK, point(a + v * 0.05, LOW), v, [1.8, 2.4], false);
}

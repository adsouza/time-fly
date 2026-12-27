//! Masada, a table of rock above the Dead Sea with Herod's palaces on it, and the ramp up which a
//! Roman army came. `+x` runs north and `+z` east.
use super::*;

const CLIFF: Colour = [186, 150, 108];
const SCREE: Colour = [198, 168, 124];
const TOP: Colour = [208, 180, 136];
const WALL: Colour = [196, 162, 112];
/// The plateau stands about 90 m over the saddle on its west; the drop on the east is far deeper.
const H: f32 = 90.;

/// The mapped edge of the cliff.
const RIM: [[f32; 2]; 22] = [
    [330., 68.],
    [306., 56.],
    [262., 24.],
    [245., -37.],
    [200., -69.],
    [99., -109.],
    [80., -101.],
    [19., -104.],
    [-66., -142.],
    [-105., -125.],
    [-121., -136.],
    [-240., -101.],
    [-300., -103.],
    [-337., -104.],
    [-331., -85.],
    [-236., 12.],
    [-229., 34.],
    [-47., 147.],
    [80., 135.],
    [137., 86.],
    [258., 78.],
    [300., 76.],
];

pub(super) fn rock(s: &mut Site) {
    let rim = RIM.map(Vec2::from);
    let rings = [
        (wider(&rim, 88.), 0.),
        (wider(&rim, 30.), 44.),
        (wider(&rim, 22.), 60.),
        (wider(&rim, 11.), 66.),
        (rim.to_vec(), H),
    ];
    s.crag(&[SCREE, CLIFF, SCREE, CLIFF, TOP], &rings, 12., 0.03);
    ramp(s);
    let dug = s.phase == Some("dug");
    let left = if dug { 0.75 } else { 1. };
    s.with_finish(Finish::Stone, |s| {
        casemates(s, &rim, left);
        north_palace(s, dug);
        storehouses(s, left);
        // The western palace, the bathhouse and the lesser palaces.
        s.rooms_left(WALL, [30., -84., 70., 48.], [7, 5], 1.2, [H, 2.6 * left]);
        s.rooms_left(WALL, [6., -66., 30., 24.], [4, 3], 1., [H, 1.8 * left]);
        s.rooms_left(WALL, [230., 32., 17.5, 11.5], [2, 2], 1.4, [H, 4. * left]);
        s.rooms_left(WALL, [-20., 40., 34., 28.], [4, 3], 1., [H, 1.6 * left]);
        s.rooms_left(WALL, [90., 70., 30., 26.], [3, 3], 1., [H, 1.6 * left]);
        // The dovecote's round wall, and the southern fort.
        s.ring(WALL, Vec2::new(128., -78.), [3., 3.9], H, H + 2.4);
        s.rooms_left(WALL, [-296., -84., 22., 16.], [2, 1], 1.4, [H, 2.4 * left]);
        church(s, dug);
        let n = s.steps(150, 60, 20);
        s.strewn(WALL, [70., 0., 340., 150.], H, n, 1.2);
    });
    // Cisterns open in the cliff on the north-west.
    if s.near() {
        for i in 0..8 {
            // In a row along the ledge, each with its door in the cliff.
            let along = Vec2::new(200., -69.).lerp(Vec2::new(116., -102.), i as f32 / 7.);
            let way = along.normalize();
            let p = way * (reach(&rim, way) + 8.);
            s.block(DARK, [p.x, p.y, 3., 6.], 65., 69.);
        }
    }
    if dug {
        // The snake path's head on the east, and the shades visitors sit under.
        for (x, z) in [(150., 60.), (60., -40.), (-60., 60.)] {
            for (u, v) in [(-3., -2.), (3., -2.), (-3., 2.), (3., 2.)] {
                let p = Vec2::new(x + u, z + v);
                s.beam(TIMBER, point(p, H), point(p, H + 2.6), 0.1);
            }
            s.block(TIMBER, [x, z, 7., 5.], H + 2.6, H + 2.8);
        }
    }
}

/// Earth and timber heaped up by the besiegers to 13 m below the top.
fn ramp(s: &mut Site) {
    let (high, low) = (H - 13., 2.);
    let (from, to) = (-101., -296.);
    let n = s.steps(14, 7, 3);
    let edge = |i: usize| {
        let t = i as f32 / n as f32;
        let y = high + (low - high) * t.powf(0.86);
        // A ridge with sides as steep as earth will lie.
        (from + (to - from) * t, y, 6. - 2. * t, 1.15 * y + 6.)
    };
    for i in 0..n {
        let ((a, ya, ta, fa), (b, yb, tb, fb)) = (edge(i), edge(i + 1));
        for side in [-1., 1.] {
            let quad = [
                Vec3::new(90. + side * ta, ya, a),
                Vec3::new(90. + side * tb, yb, b),
                Vec3::new(90. + side * fb, 0., b),
                Vec3::new(90. + side * fa, 0., a),
            ];
            face(s.m.part(SCREE), &quad, Vec3::new(side, 0.8, 0.));
        }
        let crest = [
            Vec3::new(90. - ta, ya, a),
            Vec3::new(90. + ta, ya, a),
            Vec3::new(90. + tb, yb, b),
            Vec3::new(90. - tb, yb, b),
        ];
        face(s.m.part(TOP), &crest, Vec3::Y);
    }
    let (_, _, t, f) = edge(n);
    let end = [
        Vec3::new(90. - t, low, to),
        Vec3::new(90. + t, low, to),
        Vec3::new(90. + f, 0., to),
        Vec3::new(90. - f, 0., to),
    ];
    face(s.m.part(SCREE), &end, Vec3::NEG_Z);
    let mid = 0.5 * (from + to);
    s.placed(Vec2::new(90., mid), 0., |s| {
        s.heap(Vec2::new(90., 0.5 * (from - to)), 8., |p| {
            let t = ((p.y + mid - from) / (to - from)).clamp(0., 1.);
            let y = high + (low - high) * t.powf(0.86);
            (y - (p.x.abs() - 5.).max(0.) / 1.15).max(0.)
        });
    });
}

/// Two walls with rooms between them, right round the edge.
fn casemates(s: &mut Site, rim: &[Vec2], left: f32) {
    let outer = wider(rim, -5.);
    let inner = wider(rim, -9.6);
    let step = s.steps(7, 16, 40) as f32;
    let mut seed = 0;
    for (line, h) in [(&outer, 2.6), (&inner, 1.8)] {
        for (i, &a) in line.iter().enumerate() {
            let b = line[(i + 1) % line.len()];
            let n = ((b - a).length() / step).ceil().max(1.) as usize;
            for k in 0..n {
                seed += 1;
                let at = |k: usize| a.lerp(b, k as f32 / n as f32);
                let mid = at(k).lerp(at(k + 1), 0.5);
                // The breach at the head of the ramp.
                if (mid.x - 90.).abs() < 9. && mid.y < -80. {
                    continue;
                }
                let hi = H + h * left * (0.4 + spread(seed));
                segment(&mut s.m, WALL, at(k), at(k + 1), H, hi, 1.1);
            }
        }
    }
    let length: f32 = (0..outer.len())
        .map(|i| (outer[(i + 1) % outer.len()] - outer[i]).length())
        .sum();
    let (mut next, mut gone) = (0., 0.);
    for (i, &a) in outer.iter().enumerate() {
        let b = outer[(i + 1) % outer.len()];
        let long = (b - a).length();
        while next < gone + long {
            let p = a.lerp(b, (next - gone) / long);
            let hi = H + 4.4 * left * (0.5 + 0.6 * spread(next as usize));
            s.block(WALL, [p.x, p.y, 6., 6.], H, hi);
            next += length / 27.;
        }
        gone += long;
    }
}

/// Three terraces hung on the northern prow: a round hall and a square one under the rooms above.
fn north_palace(s: &mut Site, dug: bool) {
    let mid = Vec2::new(334., 70.);
    let low = Vec2::new(362., 75.);
    let (my, ly) = (H - 19., H - 33.);
    s.taper(CLIFF, [mid.x, mid.y, 46., 34.], 40., my, [22., 20.]);
    s.taper(CLIFF, [low.x + 2., low.y, 50., 40.], 24., ly, [22., 22.]);
    s.ring(PATCH, mid, [6.4, 7.65], my, my + 1.4);
    s.ring(PATCH, mid, [3., 4.2], my, my + 1.);
    s.rooms_left(
        PATCH,
        [low.x + 2., low.y, 17.6, 17.6],
        [1, 1],
        1.,
        [ly, 2.4],
    );
    let n = s.steps(8, 6, 4);
    let whole = if dug { 7 } else { 2 };
    for i in 0..12 {
        let (u, side) = (-7.5 + 3. * (i % 6) as f32, if i < 6 { -1. } else { 1. });
        let p = low + Vec2::new(2. + u, side * 6.4);
        let h = if i < whole { 4.6 } else { 1. + spread(i) };
        s.post(PLASTER, p, &[(0.42, ly), (0.36, ly + h)], n);
        if i < whole {
            s.block(PLASTER, [p.x, p.y, 1.1, 1.1], ly + h, ly + h + 0.5);
        }
    }
    // The upper terrace: living rooms, then a half-round porch over the drop.
    s.rooms_left(WALL, [282., 56., 22., 24.], [3, 3], 1.1, [H, 2.4]);
    for i in 0..s.steps(9, 7, 5) {
        let way = Vec2::from_angle(PI * (i as f32 / (s.steps(9, 7, 5) - 1) as f32 - 0.5));
        let p = Vec2::new(296., 62.) + way * 8.;
        s.block(WALL, [p.x, p.y, 2.2, 2.2], H, H + 0.9);
    }
    // The stair down, on the west side of the prow.
    for (a, b) in [
        (Vec3::new(304., H, 46.), Vec3::new(328., my, 54.)),
        (Vec3::new(340., my, 58.), Vec3::new(356., ly, 63.)),
    ] {
        s.climb(WALL, b, a, 2., b.y - 6.);
    }
}

/// Fifteen long storerooms side by side.
fn storehouses(s: &mut Site, left: f32) {
    for i in 0..=11 {
        s.broken(WALL, [188. + 5. * i as f32, 64., 1., 27.], H, 2.6 * left);
    }
    for z in [50.5, 77.5] {
        s.broken(WALL, [215., z, 56., 1.], H, 2.6 * left);
    }
    for i in 0..=4 {
        s.broken(WALL, [188. + 5. * i as f32, 90., 1., 20.], H, 2.4 * left);
    }
    s.broken(WALL, [198., 100., 21., 1.], H, 2.4 * left);
    // A watchtower over the stores.
    s.block(WALL, [173., 12., 9., 9.], H, H + 5.8);
}

/// The hermits' chapel of the fifth century, near the middle.
fn church(s: &mut Site, dug: bool) {
    let at = [83., -42., 9., 16.];
    let none = [0., 0.];
    match s.phase {
        Some("church") => {
            s.room(PATCH, at, 0.8, [H, H + 6.], [[1.4, 2.6], none, none, none]);
            s.post(PATCH, Vec2::new(83., -33.4), &[(2.4, H), (2.4, H + 4.6)], 8);
            s.cupola(CLAY_TILE, Vec2::new(83., -33.4), H + 4.6, 2.6, 1.4);
            // A gable over the length, which runs along z.
            s.placed(Vec2::new(83., -42.), 0.5 * PI, |s| {
                s.gable(CLAY_TILE, [0., 0., 16.8, 10.], H + 6., 2.4);
            });
            for (x, z) in [(112., -30.), (60., -20.), (20., 10.), (128., 20.)] {
                s.block(WALL, [x, z, 5., 4.], H, H + 2.8);
                s.block(ROOF, [x, z, 5.4, 4.4], H + 2.8, H + 3.1);
            }
        }
        _ if dug => {
            s.room(PATCH, at, 0.8, [H, H + 3.6], [[1.4, 2.6], none, none, none]);
            s.block(PATCH, [83., -49.6, 9., 0.8], H + 3.6, H + 6.);
        }
        Some("worn") => s.rooms_left(PATCH, at, [1, 1], 0.8, [H, 3.]),
        _ => (),
    }
    // One fixed height for every distance.
    s.block(WALL, [173., 12., 4., 4.], H + 5.8, H + 6.6);
}

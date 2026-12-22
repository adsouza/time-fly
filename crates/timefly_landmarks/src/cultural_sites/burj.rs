//! Burj Al Arab: a sail of two glazed wings, spread from a mast at the sea's edge and closed
//! toward the shore by the white fabric wall of an atrium 180 m high, on a made island of 1996.
//!
//! The hotel's plan and the helipad are OpenStreetMap's (ways 12700546 and 202638340). Its own
//! axes run `-x` from the mast to the fabric and `z` across the sail.
use super::*;

const STEELWORK: Colour = [236, 238, 234];
const FABRIC: Colour = [243, 241, 232];
const CLADDING: Colour = [222, 226, 224];
const SEA_GLASS: Colour = [70, 112, 142];
const PAVED: Colour = [214, 204, 182];
const WATER: Colour = [70, 158, 178];
const PALM: Colour = [92, 128, 66];
const HELIPAD: Colour = [96, 132, 112];

/// The sail's outline: at each height, half its breadth and how far along its axis the bows
/// stand. The mast is at [`MAST_X`].
const SAIL: [(f32, f32, f32); 9] = [
    (3.2, 38.9, -36.2),
    (34., 35.8, -41.6),
    (66., 33.6, -43.6),
    (100., 32., -41.8),
    (132., 30., -37.4),
    (164., 27.6, -29.8),
    (200., 23.4, -16.4),
    (238., 16.4, 6.4),
    (272., 7.4, 34.),
];
const MAST_X: f32 = 57.;
const TIP: f32 = 321.;
const ROOF: f32 = 206.;
const STOREY: f32 = 7.25;

/// The hotel's axes on the island: the mast at (-39.9 E, 53.9 N), the bows' feet set by the
/// facade's surveyed corners.
fn at(p: Vec3) -> Vec3 {
    let turn = Quat::from_rotation_y(142.35_f32.to_radians());
    Vec3::new(5.23, 0., -19.08) + turn * p
}

/// Half the sail's breadth and the bows' place at height `y`.
fn sail(y: f32) -> (f32, f32) {
    let k = SAIL.partition_point(|r| r.0 <= y).clamp(1, SAIL.len() - 1);
    let row = |i: usize| SAIL[i.min(SAIL.len() - 1)];
    let [p, a, b, q] = [row(k.saturating_sub(2)), row(k - 1), row(k), row(k + 1)];
    let t = (y - a.0) / (b.0 - a.0);
    let ease = |p: f32, a: f32, b: f32, q: f32| {
        0.5 * (2. * a
            + (b - p) * t
            + (2. * p - 5. * a + 4. * b - q) * t * t
            + (3. * a - p - 3. * b + q) * t * t * t)
    };
    (ease(p.1, a.1, b.1, q.1), ease(p.2, a.2, b.2, q.2))
}

/// A point on the wing on `side`, `t` of the way from the mast to the bow, `proud` metres out.
fn wing(side: f32, t: f32, y: f32, proud: f32) -> Vec3 {
    let (w, x) = sail(y);
    let [mast, bow] = [Vec2::new(MAST_X, side * 2.), Vec2::new(x, side * w)];
    let out = Vec2::new(w - 2., side * (MAST_X - x)).normalize();
    let p = mast.lerp(bow, t) + out * proud;
    at(Vec3::new(p.x, y, p.y))
}

pub(super) fn hotel(m: &mut Model, lod: Lod) {
    body(m);
    for side in [-1., 1.] {
        glazing(m, side, lod);
        exoskeleton(m, side, lod);
    }
    atrium_wall(m, lod);
    mast(m, lod);
    restaurant(m);
    helipad(m, lod);
}

/// What the fly can't pass: the sail in slabs.
fn body(m: &mut Model) {
    let mut y = SAIL[0].0;
    while y < 272. {
        let top = (y + 17.).min(272.);
        let (w, x) = sail(0.5 * (y + top));
        let ring = [
            Vec3::new(MAST_X, 0., 0.),
            Vec3::new(x, 0., -w),
            Vec3::new(x - 0.3 * w, 0., 0.),
            Vec3::new(x, 0., w),
        ]
        .map(|p| at(p).xz());
        super::super::landscapes::solid_spans(&ring, y, top, &mut m.colliders);
        y = top;
    }
}

/// A wing's wall: a band of blue glass and one of white panels to each two-storey floor, cut by
/// upright fins.
fn glazing(m: &mut Model, side: f32, lod: Lod) {
    let step = if lod == Lod::Far { 4. * STOREY } else { STOREY };
    let floors = ((ROOF - 9.) / step).floor() as usize;
    let mid = at(Vec3::new(10., 0., 0.));
    let mut strip = |c: Colour, [y0, y1]: [f32; 2], proud: f32| {
        let q = [(0., y0), (1., y0), (1., y1), (0., y1)].map(|(t, y)| wing(side, t, y, proud));
        let out = (q[0] + q[1]) * 0.5 - mid;
        face(m.part(c), &q, out * Vec3::new(1., 0., 1.));
    };
    strip(CLADDING, [3.2, 9.], 0.);
    for k in 0..floors {
        let y = 9. + step * k as f32;
        strip(SEA_GLASS, [y, y + 0.68 * step], 0.);
        strip(CLADDING, [y + 0.68 * step, y + step], 0.35);
    }
    // Above the last floor the walls run up to the mast as a white screen.
    let top = 9. + step * floors as f32;
    for k in 0..6 {
        let y = |k: usize| top + (272. - top) * k as f32 / 6.;
        strip(CLADDING, [y(k), y(k + 1)], 0.);
    }
    if lod != Lod::Full {
        return;
    }
    for i in 1..12 {
        let t = i as f32 / 12.;
        for k in 0..floors {
            let y = 9. + step * k as f32;
            let [a, b] = [y, y + step].map(|y| wing(side, t, y, 0.3));
            taper(m.part(CLADDING), a, b, 0.22, 0.22);
        }
    }
}

/// A bow, the great tube curving up the wing's edge to the mast, and the trusses that tie it
/// back across the wing.
fn exoskeleton(m: &mut Model, side: f32, lod: Lod) {
    let n = resolution(lod, [30, 16, 7]);
    let height = |k: usize| 3.2 + 268.8 * k as f32 / n as f32;
    let edge = |y: f32, out: f32| wing(side, 1.03, y, out);
    for k in 0..n {
        let [y0, y1] = [height(k), height(k + 1)];
        taper(m.part(STEELWORK), edge(y0, 1.6), edge(y1, 1.6), 1.5, 1.5);
        if lod == Lod::Full {
            taper(m.part(STEELWORK), edge(y0, 5.4), edge(y1, 5.4), 0.6, 0.6);
            for (a, b) in [(1.6, 5.4), (5.4, 1.6)] {
                taper(m.part(STEELWORK), edge(y0, a), edge(y1, b), 0.32, 0.32);
            }
        }
    }
    let tip = at(Vec3::new(MAST_X - 1., 292., 0.));
    taper(m.part(STEELWORK), edge(272., 1.6), tip, 1.5, 0.9);
    // Three chevrons of trussed tube over the glass.
    for [low, high] in [[14., 74.], [80., 140.], [146., 204.]] {
        for (from, to) in [((1., low), (0.03, high)), ((0.03, low), (1., high))] {
            let steps = if lod == Lod::Full { 7 } else { 2 };
            let along = |i: usize, out: f32| {
                let u = i as f32 / steps as f32;
                let (t, y) = (from.0 + (to.0 - from.0) * u, from.1 + (to.1 - from.1) * u);
                wing(side, t, y, out)
            };
            for i in 0..steps {
                let part = m.part(STEELWORK);
                taper(part, along(i, 1.8), along(i + 1, 1.8), 0.85, 0.85);
                if lod == Lod::Full {
                    taper(part, along(i, 4.2), along(i + 1, 4.2), 0.5, 0.5);
                    taper(part, along(i, 1.8), along(i + 1, 4.2), 0.26, 0.26);
                }
            }
        }
    }
}

/// The atrium's wall: twelve panels of Teflon-coated glass cloth, each bellied out between the
/// trusses that carry them.
fn atrium_wall(m: &mut Model, lod: Lod) {
    let [across, up] = [resolution(lod, [14, 8, 4]), resolution(lod, [4, 2, 1])];
    const PANELS: usize = 12;
    let (foot, head) = (6., 272.);
    let cloth = |u: f32, v: f32| {
        let y = foot + (head - foot) * v;
        let (w, x) = sail(y);
        let s = 2. * u - 1.;
        let belly = (PI * (v * PANELS as f32).fract()).sin();
        let bow = 1. - s * s;
        at(Vec3::new(x - 0.3 * w * bow - 1.1 * belly * bow, y, s * w))
    };
    let rows = PANELS * up;
    for i in 0..across {
        for j in 0..rows {
            let [u0, u1] = [i, i + 1].map(|i| i as f32 / across as f32);
            let [v0, v1] = [j, j + 1].map(|j| j as f32 / rows as f32);
            let q = [cloth(u0, v0), cloth(u1, v0), cloth(u1, v1), cloth(u0, v1)];
            let out = at(Vec3::NEG_X) - at(Vec3::ZERO);
            m.smooth_part(FABRIC).add(&q, &wound(&q, out));
        }
    }
    if lod == Lod::Far {
        return;
    }
    for k in 1..PANELS {
        let v = k as f32 / PANELS as f32;
        for i in 0..across {
            let [a, b] = [i, i + 1].map(|i| cloth(i as f32 / across as f32, v));
            taper(m.part(STEELWORK), a, b, 0.45, 0.45);
        }
    }
    // The entrance under the wall, and its fountain.
    let door = |z: f32, y: f32| at(Vec3::new(-46.5, y, z));
    let q = [
        door(-13., 3.3),
        door(13., 3.3),
        door(13., 9.),
        door(-13., 9.),
    ];
    face(m.part(SEA_GLASS), &q, at(Vec3::NEG_X) - at(Vec3::ZERO));
}

/// Two triangles over a quad, turned to face `out`.
fn wound(q: &[Vec3; 4], out: Vec3) -> [[usize; 3]; 2] {
    if (q[1] - q[0]).cross(q[2] - q[0]).dot(out) > 0. {
        [[0, 1, 2], [0, 2, 3]]
    } else {
        [[0, 2, 1], [0, 3, 2]]
    }
}

fn mast(m: &mut Model, lod: Lod) {
    let leg = |y: f32, dx: f32, dz: f32| at(Vec3::new(MAST_X + dx, y, dz));
    // A core between two legs, braced like a ladder, to the spire's foot.
    beam(m, CLADDING, leg(3., 0., 0.), leg(272., 0., 0.), 2.6, 2.2);
    for z in [-3.4, 3.4] {
        beam(
            m,
            STEELWORK,
            leg(3., 3., z),
            leg(286., 1., 0.3 * z),
            1.,
            0.7,
        );
    }
    let rungs = resolution(lod, [26, 10, 0]);
    for k in 0..rungs {
        let y = 8. + 272. * k as f32 / rungs as f32;
        let half = 3.4 - 2.4 * y / 286.;
        let [a, b] = [-half, half].map(|z| leg(y, 3. - 2. * y / 286., z));
        taper(m.part(STEELWORK), a, b, 0.35, 0.35);
    }
    beam(m, STEELWORK, leg(270., 0., 0.), leg(300., 0., 0.), 2., 1.4);
    beam(m, STEELWORK, leg(300., 0., 0.), leg(TIP, 0., 0.), 1.4, 0.3);
}

/// Al Muntaha, 200 m up: a glazed tube reaching 27 m to either side of the mast.
fn restaurant(m: &mut Model) {
    let turn = Quat::from_rotation_y(142.35_f32.to_radians());
    for (c, y, size) in [
        (CLADDING, 197.4, Vec3::new(11., 1.6, 58.)),
        (SEA_GLASS, 200.4, Vec3::new(10., 4.4, 57.)),
        (CLADDING, 203.4, Vec3::new(11.4, 1.6, 59.)),
    ] {
        m.part(c).cuboid(at(Vec3::new(61., y, 0.)), size, turn);
    }
    for side in [-1., 1.] {
        let [a, b] =
            [(61., 184., 3.), (61., 197., 24.)].map(|(x, y, z)| at(Vec3::new(x, y, side * z)));
        taper(m.part(STEELWORK), a, b, 0.9, 0.9);
        for k in 0..4 {
            let z = side * (4. + 7. * k as f32);
            m.collide(at(Vec3::new(61., 200.4, z)), Vec3::new(10., 7.6, 10.));
        }
    }
}

/// The helipad's dish, hung 212 m up in front of the sail on two struts.
fn helipad(m: &mut Model, lod: Lod) {
    let h = Vec2::new(35.4, 1.5);
    let n = resolution(lod, [36, 18, 10]);
    course(m, HELIPAD, h, &[(10.8, 210.), (12., 211.), (12., 212.)], n);
    let (w, x) = sail(196.);
    for side in [-1., 1.] {
        let foot = at(Vec3::new(x, 196., side * 0.7 * w));
        let out = at(Vec3::new(-36.5, 0., side * 7.));
        beam(m, STEELWORK, foot, Vec3::new(out.x, 210., out.z), 0.9, 0.7);
    }
    if lod == Lod::Far {
        return;
    }
    let ring = |r: f32, y: f32, k: usize| {
        let a = TAU * k as f32 / n as f32;
        Vec3::new(h.x + r * a.cos(), y, h.y + r * a.sin())
    };
    for k in 0..n {
        // The safety net round the deck, and the touchdown circle.
        let q = [
            ring(12., 211.6, k),
            ring(12., 211.6, k + 1),
            ring(13.4, 212.2, k + 1),
            ring(13.4, 212.2, k),
        ];
        face(m.part(STEELWORK), &q, Vec3::Y);
        let q = [
            ring(6.6, 212.06, k),
            ring(6.6, 212.06, k + 1),
            ring(7.2, 212.06, k + 1),
            ring(7.2, 212.06, k),
        ];
        face(m.part(STEELWORK), &q, Vec3::Y);
    }
    for (x, z, w, d) in [(-1.7, 0., 0.9, 6.), (1.7, 0., 0.9, 6.), (0., 0., 3., 0.9)] {
        m.part(STEELWORK).cuboid(
            Vec3::new(h.x + x, 212.04, h.y + z),
            Vec3::new(w, 0.06, d),
            Quat::IDENTITY,
        );
    }
}

/// The hotel's grounds: paving over the made rock, palms round the shore and, on the deck of
/// 2016, two pools.
pub(super) fn grounds(m: &mut Model, shore: &[Vec2], terrace: bool, lod: Lod) {
    if lod == Lod::Far {
        return;
    }
    let mid = shore.iter().sum::<Vec2>() / shore.len() as f32;
    let inner: Vec<_> = shore.iter().map(|&p| p + (mid - p) * 0.06).collect();
    prism(m.part(PAVED), &inner, 3.2, 3.5, false);
    if terrace {
        for (c, r) in [
            (Vec2::new(-112., -104.), Vec2::new(17., 9.)),
            (Vec2::new(-128., -76.), Vec2::new(12., 7.)),
        ] {
            let ring: Vec<_> = (0..24)
                .map(|k| c + Vec2::from_angle(TAU * k as f32 / 24.) * r)
                .collect();
            prism(m.part(WATER), &ring, 3.5, 3.62, false);
        }
    }
    for (i, w) in inner.windows(2).enumerate() {
        if lod == Lod::Mid && i % 2 == 1 {
            continue;
        }
        let p = w[0].lerp(w[1], 0.5) + (mid - w[0]) * 0.05;
        let foot = Vec3::new(p.x, 3.4, p.y);
        taper(
            m.part([142, 118, 88]),
            foot,
            foot + Vec3::Y * 8.,
            0.32,
            0.22,
        );
        for k in 0..7 {
            let a = TAU * k as f32 / 7. + i as f32;
            let d = Vec3::new(a.cos(), 0., a.sin());
            let [root, tip] = [foot + Vec3::Y * 8., foot + Vec3::Y * 7.2 + d * 3.4];
            let side = d.cross(Vec3::Y) * 0.55;
            let rib = root.lerp(tip, 0.45) + Vec3::Y * 0.9;
            for q in [[root, rib + side, tip], [root, tip, rib - side]] {
                face(m.part(PALM), &q, Vec3::Y);
                face(m.part(PALM), &q, Vec3::NEG_Y);
            }
        }
    }
}

fn resolution(lod: Lod, [full, mid, far]: [usize; 3]) -> usize {
    match lod {
        Lod::Full => full,
        Lod::Mid => mid,
        Lod::Far => far,
    }
}

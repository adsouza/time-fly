//! The Egyptian galleries between the Great Hall and the Temple of Dendur: the front of a tomb,
//! sphinxes, statues and painted coffins down both sides of one long hall.
use super::*;

const SAND: Colour = [170, 148, 114];
const RED_GRANITE: Colour = [140, 88, 72];
const DARK_STONE: Colour = [66, 66, 68];
const HALL: Hall = Hall {
    wing: [32., 137., 45., 53.5],
    hall: [32., 136., 47.5, 52.7],
    y: [LEVEL, 11.4],
    top: UPPER,
    ways: [&[[131.5, 135.5, 9.]], &[], &[], &[]],
    foot: LEVEL,
    stone: LIMESTONE,
    lining: PLASTER,
    paving: [128, 122, 112],
};

pub(super) fn draw(s: &mut Site) {
    HALL.build(&mut s.m);
    tomb(s);
    let y = LEVEL;
    for (k, x) in [58., 66.].into_iter().enumerate() {
        sphinx(s, v(x, y, 48.6), RED_GRANITE, k as f32 * PI);
    }
    for (x, z, yaw, c) in [
        (38., 48.1, PI / 2., RED_GRANITE),
        (46., 48.1, PI / 2., DARK_STONE),
        (51., 52.1, -PI / 2., DARK_STONE),
        (62., 52.1, -PI / 2., SAND),
        (78., 48.1, PI / 2., DARK_STONE),
        (86., 52.1, -PI / 2., RED_GRANITE),
        (94., 48.1, PI / 2., SAND),
        (118., 48.1, PI / 2., DARK_STONE),
    ] {
        plinth(s, TRIM, [x - 0.5, x + 0.5, z - 0.5, z + 0.5], y, 0.7);
        striding(s, c, v(x, y + 0.7, z), yaw, 2.);
    }
    for (k, x) in [72., 76., 80., 100., 104., 108.].into_iter().enumerate() {
        coffin(s, v(x, y, 52.), k);
    }
    for x in [102., 110.] {
        sekhmet(s, v(x, y, 48.4), PI / 2., 2.);
    }
    for (x, z) in [(124., 48.6), (124., 51.8)] {
        plinth(
            s,
            DARK_STONE,
            [x - 1.5, x + 1.5, z - 0.65, z + 0.65],
            y,
            1.5,
        );
        plinth(
            s,
            DARK_STONE,
            [x - 1.4, x + 1.4, z - 0.5, z + 0.5],
            y + 1.5,
            0.25,
        );
    }
    paintings(s);
    for k in 0..9 {
        let x = 38. + 11.5 * k as f32;
        lamp(
            s,
            0.54,
            v(x, 10.6, 50.1),
            9.5,
            HALL.room_and([1., 0., 3., 0.]),
        );
    }
}

/// The front of the tomb of Perneb, a courtier of about 2380 BC: a blank wall of limestone with
/// one narrow door in deep niches.
fn tomb(s: &mut Site) {
    let front = Wall::new([42., 51.9], [0., -1.], s.lod);
    front.bar(s.m.part(SAND), [-4., 4.], [LEVEL, 10.2], [-0.8, 0.]);
    front.bar(s.m.part(SAND), [-4.1, 4.1], [10., 10.3], [-0.8, 0.12]);
    front.rib(s.m.part([120, 100, 74]), [-0.95, 0.95], [LEVEL, 9.3], 0.02);
    for u in [-0.95, -0.75, 0.6, 0.8] {
        front.rib(s.m.part(SAND), [u, u + 0.12], [LEVEL, 9.3], 0.1);
    }
    front.rib(s.m.part(BLACK), [-0.42, 0.42], [LEVEL, 7.4], 0.06);
    if s.full() {
        for k in 1..9 {
            let y = LEVEL + 0.62 * k as f32;
            for side in [[-4., -1.05], [1.05, 4.]] {
                front.rib(s.m.part([140, 120, 90]), side, [y, y + 0.025], 0.012);
            }
        }
    }
    s.m.collide(v(42., 7.6, 52.3), v(8.2, 5.3, 1.));
}

/// A sphinx with a king's head, 3 m long, lying on its base.
fn sphinx(s: &mut Site, at: Vec3, c: Colour, yaw: f32) {
    plinth(
        s,
        TRIM,
        [at.x - 1.8, at.x + 1.8, at.z - 0.6, at.z + 0.6],
        at.y,
        0.6,
    );
    let st = Stand::new(at + Vec3::Y * 0.6, yaw, 1.);
    let n = s.steps(10, 6, 0);
    let b = s.m.part(c);
    let body = [
        (v(-1.45, 0.3, 0.), 0.2, 0.25),
        (v(-1.1, 0.42, 0.), 0.42, 0.42),
        (v(-0.2, 0.42, 0.), 0.34, 0.4),
        (v(0.55, 0.52, 0.), 0.4, 0.5),
        (v(0.8, 0.6, 0.), 0.25, 0.4),
    ];
    tube(b, &st, &body, n);
    for z in [-0.26, 0.26] {
        let paw = [v(0.4, 0.2, z), v(1.2, 0.12, z), v(1.6, 0.1, z)];
        limb(b, &st, &paw, &[0.18, 0.12, 0.12], n);
        let haunch = [v(-1.1, 0.3, 1.2 * z), v(-0.5, 0.12, 1.4 * z)];
        limb(b, &st, &haunch, &[0.28, 0.1], n);
    }
    headdress(b, &st, v(0.68, 0.98, 0.), 1.);
    s.m.collide(at + Vec3::Y * 1.1, v(3.4, 1.2, 1.1));
    s.m.collide(st.put(v(0.68, 1.3, 0.)), v(0.8, 0.8, 0.9));
}

/// A king's face in his striped cloth, from the shoulders at `p`, `k` times life size and a half.
fn headdress(b: &mut crate::geometry::Builder, st: &Stand, p: Vec3, k: f32) {
    let cloth = [
        (p + v(-0.04, -0.12, 0.) * k, 0.4 * k, 0.16 * k),
        (p + v(-0.06, 0.2, 0.) * k, 0.36 * k, 0.17 * k),
        (p + v(-0.02, 0.48, 0.) * k, 0.24 * k, 0.2 * k),
        (p + v(0., 0.58, 0.) * k, 0.1 * k, 0.1 * k),
    ];
    tube(b, st, &cloth, 10);
    let face = [
        (p + v(0.1, 0.1, 0.) * k, 0.07 * k, 0.06 * k),
        (p + v(0.12, 0.2, 0.) * k, 0.15 * k, 0.13 * k),
        (p + v(0.1, 0.42, 0.) * k, 0.17 * k, 0.13 * k),
        (p + v(0.06, 0.5, 0.) * k, 0.1 * k, 0.08 * k),
    ];
    tube(b, st, &face, 10);
    let beard = [p + v(0.2, 0.12, 0.) * k, p + v(0.2, -0.1, 0.) * k];
    limb(b, st, &beard, &[0.035 * k, 0.05 * k], 6);
}

/// A statue that strides with its fists at its sides, against a slab.
fn striding(s: &mut Site, c: Colour, at: Vec3, yaw: f32, high: f32) {
    let st = Stand::new(at, yaw, high);
    let n = s.steps(8, 5, 0);
    let b = s.m.part(c);
    for (z, x) in [(-0.055, 0.), (0.055, 0.16)] {
        let leg = [v(0., 0.5, z), v(0.5 * x, 0.27, z), v(x, 0., z)];
        limb(b, &st, &leg, &[0.06, 0.046, 0.04], n);
        let arm = [
            v(0., 0.79, 2.3 * z),
            v(0., 0.62, 2.5 * z),
            v(0.02, 0.46, 2.3 * z),
        ];
        limb(b, &st, &arm, &[0.036, 0.03, 0.03], n);
    }
    let body = [
        (v(0.05, 0.38, 0.), 0.1, 0.08),
        (v(0., 0.54, 0.), 0.075, 0.055),
        (v(0., 0.76, 0.), 0.125, 0.07),
        (v(0., 0.83, 0.), 0.06, 0.04),
    ];
    tube(b, &st, &body, n);
    headdress(b, &st, v(0., 0.835, 0.), 0.29);
    let slab = [
        (v(-0.09, 0., 0.), 0.09, 0.03),
        (v(-0.09, 0.8, 0.), 0.09, 0.03),
    ];
    tube(b, &st, &slab, 4);
    s.m.collide(at + Vec3::Y * high / 2., v(0.4, 1., 0.4) * high);
}

/// A seated king, or with a lion's head the goddess Sekhmet.
pub(super) fn pharaoh(s: &mut Site, at: Vec3, yaw: f32, high: f32) {
    seated(s, at, yaw, high, RED_GRANITE);
    let st = Stand::new(at, yaw, high);
    headdress(s.m.part(RED_GRANITE), &st, v(-0.05, 0.75, 0.), 0.4);
}

pub(super) fn sekhmet(s: &mut Site, at: Vec3, yaw: f32, high: f32) {
    seated(s, at, yaw, high, DARK_STONE);
    let st = Stand::new(at, yaw, high);
    let n = s.steps(9, 6, 0);
    let b = s.m.part(DARK_STONE);
    let mane = [
        (v(-0.05, 0.62, 0.), 0.17, 0.09),
        (v(-0.05, 0.78, 0.), 0.165, 0.11),
        (v(-0.04, 0.88, 0.), 0.1, 0.08),
    ];
    tube(b, &st, &mane, n);
    let muzzle = [
        (v(-0.02, 0.79, 0.), 0.1, 0.1),
        (v(0.065, 0.785, 0.), 0.085, 0.08),
        (v(0.105, 0.765, 0.), 0.06, 0.05),
    ];
    tube(b, &st, &muzzle, n);
    for z in [-0.075, 0.075] {
        limb(
            b,
            &st,
            &[v(-0.04, 0.84, z), v(-0.02, 0.885, z)],
            &[0.035, 0.03],
            5,
        );
    }
    let disc: Vec<Vec3> = (0..12)
        .map(|k| Vec2::from_angle(TAU * k as f32 / 12.) * 0.09)
        .map(|a| st.put(v(-0.04, 0.94 + a.y, a.x)))
        .collect();
    let out = st.put(Vec3::X) - st.put(Vec3::ZERO);
    face(b, &disc, out);
    face(b, &disc, -out);
}

/// The throne and the body to the shoulders.
fn seated(s: &mut Site, at: Vec3, yaw: f32, high: f32, c: Colour) {
    let st = Stand::new(at, yaw, high);
    let n = s.steps(8, 5, 0);
    let b = s.m.part(c);
    for (x0, x1, y1) in [(-0.2, 0.32, 0.05), (-0.2, 0.1, 0.36), (-0.2, -0.12, 0.6)] {
        let p = |x: f32, y: f32, z: f32| st.put(v(x, y, z));
        let corners = [(x0, -0.15), (x1, -0.15), (x1, 0.15), (x0, 0.15)];
        let up = |k: usize, y: f32| p(corners[k % 4].0, y, corners[k % 4].1);
        let hub = p((x0 + x1) / 2., y1 / 2., 0.);
        for k in 0..4 {
            let quad = [up(k, 0.), up(k + 1, 0.), up(k + 1, y1), up(k, y1)];
            face(b, &quad, (quad[0] + quad[2]) / 2. - hub);
        }
        face(b, &[up(0, y1), up(1, y1), up(2, y1), up(3, y1)], Vec3::Y);
    }
    for z in [-0.065, 0.065] {
        let leg = [
            v(-0.08, 0.4, z),
            v(0.16, 0.4, z),
            v(0.17, 0.2, z),
            v(0.17, 0.05, z),
        ];
        limb(b, &st, &leg, &[0.07, 0.06, 0.045, 0.04], n);
        let arm = [
            v(-0.05, 0.68, 2. * z),
            v(-0.05, 0.5, 2.3 * z),
            v(0.14, 0.45, z),
        ];
        limb(b, &st, &arm, &[0.042, 0.036, 0.03], n);
    }
    let body = [
        (v(-0.06, 0.36, 0.), 0.11, 0.08),
        (v(-0.06, 0.52, 0.), 0.09, 0.065),
        (v(-0.05, 0.67, 0.), 0.14, 0.075),
        (v(-0.05, 0.73, 0.), 0.06, 0.05),
    ];
    tube(b, &st, &body, n);
    s.m.collide(at + Vec3::Y * high / 2., v(0.55, 1., 0.55) * high);
}

/// A painted coffin in the shape of its owner, upright on a base.
fn coffin(s: &mut Site, at: Vec3, seed: usize) {
    const GROUND: [Colour; 3] = [[176, 140, 72], [158, 146, 116], [96, 58, 44]];
    plinth(
        s,
        BLACK,
        [at.x - 0.55, at.x + 0.55, at.z - 0.45, at.z + 0.45],
        at.y,
        0.45,
    );
    let st = Stand::new(at + Vec3::Y * 0.45, -PI / 2., 1.);
    let n = s.steps(12, 7, 0);
    let case = [
        (v(0., 0., 0.), 0.2, 0.18),
        (v(0., 0.12, 0.), 0.2, 0.2),
        (v(0., 0.9, 0.), 0.25, 0.2),
        (v(0., 1.4, 0.), 0.33, 0.22),
        (v(0., 1.52, 0.), 0.22, 0.2),
        (v(0., 1.85, 0.), 0.2, 0.19),
        (v(0., 2., 0.), 0.08, 0.08),
    ];
    tube(s.m.part(GROUND[seed % 3]), &st, &case, n);
    if s.full() {
        for (k, y) in [0.35, 0.6, 0.85, 1.05, 1.2, 1.32].into_iter().enumerate() {
            let c = [[52, 92, 104], [150, 62, 48], [60, 78, 60]][(k + seed) % 3];
            let wide = 0.215 + 0.11 * (y / 1.4);
            let band = [
                (v(0., y, 0.), wide + 0.012, 0.212),
                (v(0., y + 0.07, 0.), wide + 0.02, 0.216),
            ];
            tube(s.m.part(c), &st, &band, n);
        }
        let face_at = [
            (v(0.12, 1.55, 0.), 0.09, 0.08),
            (v(0.14, 1.7, 0.), 0.11, 0.09),
            (v(0.1, 1.84, 0.), 0.07, 0.07),
        ];
        tube(s.m.part([190, 148, 86]), &st, &face_at, 8);
    }
    s.m.collide(at + Vec3::Y * 1.4, v(0.8, 2., 0.6));
}

/// Copies of tomb paintings: rows of people and columns of signs on a pale ground.
fn paintings(s: &mut Site) {
    if !s.full() {
        return;
    }
    let north = Wall::new([84., 47.5], [0., 1.], s.lod);
    let south = Wall::new([84., 52.7], [0., -1.], s.lod);
    for (wall, us) in [
        (north, vec![-40., -31., -14., 2., 21., 30.]),
        (south, vec![-31., -16., 3., 31.]),
    ] {
        let out = point(wall.out, 0.);
        for u in us {
            let (lo, hi) = (LEVEL + 2.6, LEVEL + 5.2);
            wall.rib(
                s.m.part([184, 166, 128]),
                [u - 2.4, u + 2.4],
                [lo, hi],
                0.03,
            );
            for k in 0..9 {
                let x = u - 2.1 + 0.525 * k as f32;
                let c = [[150, 72, 50], [60, 92, 100], [86, 104, 66]][k % 3];
                for (row, y) in [lo + 0.15, lo + 1.35].into_iter().enumerate() {
                    if (k + row) % 4 == 3 {
                        for j in 0..5 {
                            let y = y + 0.2 * j as f32;
                            let half = 0.05 + 0.03 * ((j + k) % 3) as f32;
                            wall.rib(s.m.part(BLACK), [x - half, x + half], [y, y + 0.09], 0.04);
                        }
                        continue;
                    }
                    let p = |a: f32, b: f32| wall.point(x + a, y + b, 0.04);
                    let skin = [138, 82, 56];
                    face(
                        s.m.part(skin),
                        &[p(-0.05, 0.), p(0.1, 0.), p(0.05, 0.45), p(-0.05, 0.45)],
                        out,
                    );
                    face(
                        s.m.part(c),
                        &[p(-0.09, 0.25), p(0.12, 0.25), p(0.05, 0.5), p(-0.05, 0.5)],
                        out,
                    );
                    face(
                        s.m.part(skin),
                        &[p(-0.05, 0.5), p(0.05, 0.5), p(0.13, 0.76), p(-0.13, 0.76)],
                        out,
                    );
                    face(
                        s.m.part(BLACK),
                        &[p(-0.08, 0.78), p(0.05, 0.78), p(0.05, 1.), p(-0.08, 0.98)],
                        out,
                    );
                }
            }
        }
    }
}

//! The roof garden on top of the wing of 1987 for modern art, open to the sky over Central Park.
//! It has a new sculpture every summer; the one here is nobody's.
use super::*;
use crate::parts::{lathe_sides, wire};

/// The wing, and its lower part toward the park.
const HIGH: [f32; 4] = [-141., -89., -46.3, -16.5];
const LOW: [f32; 4] = [-141., -89., -80., -46.3];
const DECK: f32 = 21.5;
const LOW_ROOF: f32 = 17.;
/// The terrace, and its arm to the west.
const TERRACE: [f32; 4] = [-122.2, -89.7, -46., -27.6];
const ARM: [f32; 4] = [-137.2, -122.2, -36.2, -28.4];

const PAVING: Colour = [160, 154, 142];
const YEW: Colour = [58, 82, 48];
const TEAK: Colour = [130, 98, 66];
const POLISHED: Colour = [168, 174, 178];

pub(super) fn draw(s: &mut Site) {
    s.block(LIMESTONE, rect(HIGH), 0., DECK);
    s.block(LIMESTONE, rect(LOW), 0., LOW_ROOF);
    s.roofing(rect(LOW), LOW_ROOF);
    glass(s);
    // The rest of the roof stands a little higher, round the terrace.
    for at in [
        [-141., ARM[0], -46.3, -16.5],
        [ARM[0], -89., -27., -16.5],
        [ARM[0], ARM[1] - 0.6, -46.3, -36.8],
    ] {
        s.block(LIMESTONE, rect(at), DECK, DECK + 1.3);
        s.roofing(rect(at), DECK + 1.3);
    }
    sculpture(s);
    if !s.near() {
        return;
    }
    for [x0, x1, z0, z1] in [TERRACE, ARM] {
        deco_box(&mut s.m, PAVING, v(x0, DECK, z0), v(x1, DECK + 0.03, z1));
    }
    paving(s);
    parapet(s);
    pergola(s);
    lift(s);
    furniture(s);
}

/// The slope of glass over the lower galleries, and the windows on the park.
fn glass(s: &mut Site) {
    let [x0, x1, z0, _] = LOW;
    for (k, u) in bays(x1 - x0 - 6., 5).enumerate() {
        let x = (x0 + x1) / 2. + u;
        s.with_finish(Finish::Glass, |s| {
            let tint = [84 + 4 * (k % 2) as u8, 106, 118];
            s.taper(
                tint,
                [x, -63., 7., 26.],
                LOW_ROOF,
                LOW_ROOF + 2.4,
                [0.6, 24.],
            );
        });
    }
    let park = Wall::new([(x0 + x1) / 2., z0], [0., -1.], s.lod);
    s.window_rows(
        [PANE, TRIM],
        park,
        x1 - x0,
        &[(2., 14.6, Head::Flat)],
        [6.5, 5.],
    );
    let west = Wall::new([x0, -48.], [-1., 0.], s.lod);
    s.window_rows([PANE, TRIM], west, 60., &[(3., 14., Head::Flat)], [15., 3.]);
}

fn paving(s: &mut Site) {
    if !s.full() {
        return;
    }
    let y = DECK + 0.034;
    for [x0, x1, z0, z1] in [TERRACE, ARM] {
        let mut strip = |a: Vec2, b: Vec2| {
            let quad = [point(a, y), v(b.x, y, a.y), point(b, y), v(a.x, y, b.y)];
            face(s.m.part([140, 134, 122]), &quad, Vec3::Y);
        };
        for u in bays(x1 - x0, ((x1 - x0) / 1.2) as usize) {
            let x = (x0 + x1) / 2. + u;
            strip(v2(x - 0.02, z0), v2(x + 0.02, z1));
        }
        for u in bays(z1 - z0, ((z1 - z0) / 1.2) as usize) {
            let z = (z0 + z1) / 2. + u;
            strip(v2(x0, z - 0.02), v2(x1, z + 0.02));
        }
    }
}

/// The parapet with a clipped hedge behind it, low enough to see the park and the skyline over.
fn parapet(s: &mut Site) {
    let [x0, x1, z0, z1] = TERRACE;
    let [a0, _, b0, b1] = ARM;
    for (at, hedge) in [
        ([x0, x1, z0 - 0.3, z0], [x0 + 0.6, x1 - 0.6, z0, z0 + 0.8]),
        (
            [x0 - 0.3, x0, z0 - 0.3, b0],
            [x0, x0 + 0.8, z0 + 0.8, b0 - 0.4],
        ),
        ([a0, x0, b0 - 0.3, b0], [a0 + 0.8, x0 - 0.4, b0, b0 + 0.7]),
        (
            [a0 - 0.3, a0, b0 - 0.3, b1],
            [a0, a0 + 0.7, b0 + 0.7, b1 - 0.4],
        ),
        ([a0, x0, b1, b1 + 0.3], [a0 + 0.8, x0 - 1., b1 - 0.7, b1]),
    ] {
        plinth(s, LIMESTONE, at, DECK, 1.15);
        let [p, q, r, t] = hedge;
        let c = v((p + q) / 2., 0., (r + t) / 2.);
        plinth(s, TRIM, hedge, DECK, 0.4);
        let size = [c.x, c.z, q - p - 0.1, t - r - 0.1];
        s.taper(
            YEW,
            size,
            DECK + 0.4,
            DECK + 1.25,
            [q - p - 0.2, t - r - 0.2],
        );
        s.m.collide(c + Vec3::Y * (DECK + 0.8), v(q - p, 0.9, t - r));
    }
    plinth(s, LIMESTONE, [x0, x1, z1, z1 + 0.6], DECK, 1.15);
    for x in [x1, x1 + 0.4] {
        plinth(s, LIMESTONE, [x, x + 0.3, z0 - 0.3, z1], DECK, 1.15);
    }
}

/// A trellis of steel along the back with wisteria over it, and the bar under it.
fn pergola(s: &mut Site) {
    let [x0, _, _, z1] = TERRACE;
    let y = DECK;
    let (a, b) = (x0 + 1., -101.);
    for k in 0..=5 {
        let x = a + (b - a) * k as f32 / 5.;
        for z in [z1 - 3.6, z1 - 0.3] {
            solid_box(
                &mut s.m,
                STEEL,
                v(x - 0.07, y, z - 0.07),
                v(x + 0.07, y + 3.1, z + 0.07),
            );
        }
        deco_box(
            &mut s.m,
            STEEL,
            v(x - 0.07, y + 3.1, z1 - 4.),
            v(x + 0.07, y + 3.28, z1),
        );
    }
    let slats = s.steps(14, 7, 0);
    for k in 0..=slats {
        let z = z1 - 4. + 4. * k as f32 / slats as f32;
        deco_box(
            &mut s.m,
            TEAK,
            v(a - 0.4, y + 3.28, z - 0.04),
            v(b + 0.4, y + 3.4, z + 0.04),
        );
    }
    s.m.collide(v((a + b) / 2., y + 3.3, z1 - 2.), v(b - a + 0.8, 0.3, 4.));
    if s.full() {
        for k in 0..60 {
            let t = (k * 23 % 60) as f32 / 60.;
            let u = (k * 7 % 11) as f32 / 11.;
            let c = v(a + (b - a) * t, y + 3.45, z1 - 4. + 4. * u);
            let half = v(0.42, 0.12, 0.32) * (0.8 + 0.1 * (k % 4) as f32);
            let paint = [[84, 112, 62], [96, 122, 70], [74, 100, 56]][k % 3];
            crate::parts::block(s.m.part(paint), c - half, c + half);
            if k % 3 == 0 {
                let bloom = [(0.09, c.y - 0.1), (0.07, c.y - 0.35), (0.01, c.y - 0.55)];
                lathe_sides(s.m.round_part([138, 118, 160]), c.xz(), &bloom, 5, 0.);
            }
        }
    }
    plinth(s, POLISHED, [-114., -107., z1 - 1.9, z1 - 1.2], y, 1.05);
    plinth(s, TEAK, [-114.1, -106.9, z1 - 2., z1 - 1.1], y + 1.05, 0.06);
}

/// The house of the lift that comes up from the galleries.
fn lift(s: &mut Site) {
    let at = [-98.4, -89.7, -33., -27.6];
    plinth(s, LIMESTONE, at, DECK, 3.6);
    plinth(
        s,
        TRIM,
        [at[0] - 0.3, at[1], at[2] - 0.3, at[3]],
        DECK + 3.6,
        0.25,
    );
    let front = Wall::new([-94., at[2]], [0., -1.], s.lod);
    for u in [-2., 0.6] {
        let door = Opening::new(u, 2., DECK, DECK + 2.5, Head::Flat);
        s.window([PANE, BRONZE], front, door);
    }
}

fn furniture(s: &mut Site) {
    let y = DECK;
    for (x, z, long) in [
        (-118., -39., true),
        (-95., -40., false),
        (-104., -36.4, true),
        (-131., -32.4, true),
    ] {
        let (hx, hz) = if long { (1.1, 0.25) } else { (0.25, 1.1) };
        plinth(s, TEAK, [x - hx, x + hx, z - hz, z + hz], y + 0.36, 0.09);
        plinth(
            s,
            STEEL,
            [x - 0.8 * hx, x + 0.8 * hx, z - 0.6 * hz, z + 0.6 * hz],
            y,
            0.36,
        );
    }
    let n = s.steps(10, 6, 0);
    for (x, z) in [
        (-112., -33.4),
        (-116.6, -33.8),
        (-104.6, -32.8),
        (-134.4, -31.4),
    ] {
        // A table with its parasol up.
        let top = [(0.42, y + 0.72), (0.42, y + 0.76), (0.01, y + 0.77)];
        lathe_sides(s.m.round_part(POLISHED), v2(x, z), &top, n, 0.);
        wire(s.m.part(TEAK), v(x, y, z), v(x, y + 2.6, z), 0.03);
        let shade = [(1.35, y + 2.1), (0.05, y + 2.62)];
        lathe_sides(s.m.round_part([184, 176, 156]), v2(x, z), &shade, 8, 0.);
        let under = [(0.05, y + 2.58), (1.33, y + 2.08)];
        lathe_sides(s.m.round_part([150, 142, 124]), v2(x, z), &under, 8, 0.);
        s.m.collide(v(x, y + 0.4, z), v(0.7, 0.8, 0.7));
        s.m.collide(v(x, y + 2.35, z), v(1.9, 0.4, 1.9));
        for k in 0..3 {
            let d = Vec2::from_angle(TAU * k as f32 / 3. + x) * 0.8;
            let c = v(x + d.x, y, z + d.y);
            plinth(
                s,
                STEEL,
                [c.x - 0.2, c.x + 0.2, c.z - 0.2, c.z + 0.2],
                y + 0.42,
                0.04,
            );
            for (dx, dz) in [(-0.17, -0.17), (0.17, 0.17), (0.17, -0.17), (-0.17, 0.17)] {
                let p = c + v(dx, 0., dz);
                wire(s.m.part(STEEL), p, p + Vec3::Y * 0.42, 0.012);
            }
        }
    }
    for (k, (x, z)) in [
        (-120.4, -44.2),
        (-90.9, -44.4),
        (-90.9, -34.6),
        (-100.2, -28.6),
    ]
    .into_iter()
    .enumerate()
    {
        let pot = [(0.35, y), (0.5, y + 0.7), (0.4, y + 0.7), (0.05, y + 0.66)];
        lathe_sides(s.m.round_part([134, 92, 70]), v2(x, z), &pot, n, 0.);
        let crown = [
            (0.1, y + 0.7),
            (0.62, y + 1.2),
            (0.5, y + 1.8),
            (0.06, y + 2.2 + 0.1 * k as f32),
        ];
        lathe_sides(s.m.round_part([86, 114, 66]), v2(x, z), &crown, n, 0.);
        s.m.collide(v(x, y + 1., z), v(0.9, 2., 0.9));
    }
}

/// Loops of polished steel that lean on each other, 5 m high.
fn sculpture(s: &mut Site) {
    let c = v(-106.5, DECK, -40.6);
    plinth(
        s,
        STEEL,
        [c.x - 2.2, c.x + 2.2, c.z - 1.4, c.z + 1.4],
        DECK,
        0.08,
    );
    let parts = s.steps(28, 14, 7);
    for (k, (turn, lean, r, x)) in [
        (0.3, 0.12, 2.4, -0.5),
        (1.4, -0.2, 1.9, 0.6),
        (2.4, 0.3, 1.4, 0.1),
    ]
    .into_iter()
    .enumerate()
    {
        let way = point(Vec2::from_angle(turn), 0.);
        let up = (Vec3::Y + way.cross(Vec3::Y) * lean).normalize();
        let at = |i: usize| {
            let a = TAU * i as f32 / parts as f32;
            c + Vec3::X * x
                + Vec3::Y * 0.1
                + up * r * 1.02
                + (way * a.cos() * 0.85 + up * a.sin()) * r
        };
        let paint = if k == 1 { [172, 74, 52] } else { POLISHED };
        for i in 0..parts {
            // Each length runs a little into the next, or the bends would gape.
            let past = (at(i + 1) - at(i)) * 0.12;
            wire(s.m.part(paint), at(i) - past, at(i + 1) + past, 0.13);
            if i % 4 == 0 {
                s.m.collide(at(i), Vec3::splat(0.4));
            }
        }
    }
}
